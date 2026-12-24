// SPDX-License-Identifier: GPL-3.0-or-later
//! Đọc trade từ Client.txt (spec 27 §3). `TradeBook` thuần để test; phần dưới nối với app.
//! Module này chỉ đọc log và giữ thẻ, không bao giờ tự gửi chat.

use crate::chat::{render, ChatLine};
use crate::clientlog::{split_line, ts_secs};
use crate::config::TradeMessages;
use crate::tradelang;
use crate::prices::{load_cache, to_exalted};
use crate::{log_line, panels, AppState};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

const RECENT_SECS: i64 = 600;
const IDLE_SECS: i64 = 30 * 60;
/// Thẻ tự thành `done` còn hiện thêm để bấm "Cảm ơn".
const DONE_SECS: i64 = 60;
const MAX_OPEN: usize = 12;
const MAX_MESSAGES: usize = 10;
const MAX_SEEN: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dir {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    New,
    Invited,
    Trading,
    Done,
    Cancelled,
    Ignored,
}

impl Status {
    fn is_open(self) -> bool {
        matches!(self, Status::New | Status::Invited | Status::Trading)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeCard {
    pub id: u64,
    pub dir: Dir,
    pub player: String,
    pub item: Option<String>,
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub exalted: Option<f64>,
    pub tab: Option<String>,
    pub x: Option<u32>,
    pub y: Option<u32>,
    pub raw: String,
    /// Giây Unix.
    pub at: i64,
    pub status: Status,
    pub messages: Vec<String>,
    pub in_area: bool,
    /// Đã bấm Xong và lời cảm ơn đã gửi: nút Xong đổi thành Rời party.
    pub thanked: bool,
    /// Ngôn ngữ dùng để nhắn người này (`tradelang::LANGS`).
    pub lang: &'static str,
    /// false = chưa có dấu hiệu nào, đang dùng tiếng Anh.
    pub lang_known: bool,
    /// Người dùng tự chọn: không đoán lại nữa.
    #[serde(skip)]
    lang_fixed: bool,
    #[serde(skip)]
    updated: i64,
    #[serde(skip)]
    auto_done: bool,
    /// Khoá chống ghi lịch sử hai lần khi đọc lại log.
    #[serde(skip)]
    key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub key: String,
    pub dir: Dir,
    pub player: String,
    pub item: Option<String>,
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub exalted: Option<f64>,
    pub at: i64,
}

/// Thông tin tin đăng mà app vừa whisper.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ListingInfo {
    pub seller: String,
    pub item: Option<String>,
    pub amount: Option<f64>,
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct Now {
    /// Giờ máy theo cách tính của `ts_secs` (để so với timestamp trong log).
    pub local: i64,
    pub unix: i64,
}

#[derive(Debug, Default, PartialEq)]
pub struct Effect {
    pub changed: bool,
    pub new_card: bool,
    /// Thẻ mới là khách hỏi mua đồ của mình.
    pub new_buyer: bool,
    /// Câu mua của thẻ còn mở được nhắn lại, từ khách hoặc từ mình (không tính thẻ đã Bỏ qua).
    pub again: bool,
    /// Id thẻ vừa thành `done`.
    pub done: Vec<u64>,
}

#[derive(Debug, PartialEq)]
struct Parsed {
    item: Option<String>,
    amount: Option<f64>,
    currency: Option<String>,
    tab: Option<String>,
    x: Option<u32>,
    y: Option<u32>,
}

fn price(s: &str) -> Option<(f64, String)> {
    let (n, cur) = s.trim().split_once(' ')?;
    let n: f64 = n.replace(',', ".").parse().ok()?;
    let cur = cur.trim();
    (n.is_finite() && !cur.is_empty()).then(|| (n, cur.to_owned()))
}

/// Mẫu tiếng Anh của chợ (thường và bulk).
fn parse_english(msg: &str) -> Option<Parsed> {
    if let Some(rest) = msg.strip_prefix("Hi, I would like to buy your ") {
        let (item, rest) = rest.split_once(" listed for ")?;
        let (cost, rest) = rest.split_once(" in ")?;
        let (amount, currency) = price(cost)?;
        let mut p = Parsed {
            item: Some(item.to_owned()),
            amount: Some(amount),
            currency: Some(currency),
            tab: None,
            x: None,
            y: None,
        };
        if let Some((_, r)) = rest.split_once(" (stash tab \"") {
            if let Some((tab, r)) = r.split_once("\"; position: left ") {
                p.tab = Some(tab.to_owned());
                if let Some((x, r)) = r.split_once(", top ") {
                    p.x = x.parse().ok();
                    p.y = r.split(')').next().and_then(|y| y.parse().ok());
                }
            }
        }
        return Some(p);
    }
    let rest = msg.strip_prefix("Hi, I'd like to buy your ")?;
    let (item, rest) = rest.split_once(" for my ")?;
    let (cost, _) = rest.split_once(" in ")?;
    let (amount, currency) = price(cost)?;
    Some(Parsed { item: Some(item.to_owned()), amount: Some(amount), currency: Some(currency), tab: None, x: None, y: None })
}

/// Ngôn ngữ khác: cần `<số> <mã currency>` và tên league.
fn parse_foreign(msg: &str, league: &str) -> Option<Parsed> {
    if league.is_empty() || !msg.contains(league) {
        return None;
    }
    let words: Vec<&str> = msg.split_whitespace().collect();
    words.windows(2).find_map(|w| {
        let n: f64 = w[0].trim_matches(|c: char| !c.is_ascii_digit()).parse().ok()?;
        let cur: String = w[1].chars().take_while(|c| c.is_ascii_alphabetic() || *c == '-').collect();
        if cur.is_empty() || crate::prices::image_for_id(&cur).is_none() {
            return None;
        }
        let item = tradelang::item_in(msg).map(str::to_owned);
        Some(Parsed { item, amount: Some(n), currency: Some(cur), tab: None, x: None, y: None })
    })
}

/// "[<guild> ]NAME" → NAME (một từ).
fn strip_guild(s: &str) -> Option<&str> {
    let name = if s.starts_with('<') { s.split_once("> ")?.1 } else { s };
    (!name.is_empty() && !name.contains(char::is_whitespace)).then_some(name)
}

/// "[<guild> ]NAME: nội dung".
fn split_whisper(rest: &str) -> Option<(&str, &str)> {
    let skip = if rest.starts_with('<') { rest.find("> ")? + 2 } else { 0 };
    let at = skip + rest[skip..].find(": ")?;
    Some((strip_guild(&rest[..at])?, &rest[at + 2..]))
}

#[derive(Debug, Default)]
pub struct TradeBook {
    cards: Vec<TradeCard>,
    pub last_whisper_from: Option<String>,
    /// Tin đăng vừa whisper từ app: (người nhận, nội dung, thông tin, lúc đăng ký).
    pending: Vec<(String, String, ListingInfo, i64)>,
    /// Dòng log đã xử lý (watcher đọc lại đuôi file khi bật lại).
    seen: VecDeque<String>,
    next_id: u64,
}

impl TradeBook {
    pub const fn new() -> Self {
        TradeBook { cards: Vec::new(), last_whisper_from: None, pending: Vec::new(), seen: VecDeque::new(), next_id: 0 }
    }

    pub fn feed_line(&mut self, raw: &str, now: Now, league: &str) -> Effect {
        let mut fx = Effect::default();
        let Some(line) = split_line(raw) else { return fx };
        let Some(ts) = ts_secs(&line.ts) else { return fx };
        let age = (now.local - ts).max(0);
        let body = line.body;
        // Chỉ dòng hệ thống (": ...") và whisper; chat local/global/party bắt đầu bằng tên hoặc ký hiệu kênh.
        let relevant = body.starts_with(": ") || body.starts_with("@From ") || body.starts_with("@To ");
        if !relevant || age > RECENT_SECS || self.seen.iter().any(|s| s == raw) {
            return fx;
        }
        self.seen.push_back(raw.to_owned());
        if self.seen.len() > MAX_SEEN {
            self.seen.pop_front();
        }
        let at = now.unix - age;
        if let Some(msg) = body.strip_prefix(": ") {
            self.system(msg.trim_end(), at, &mut fx);
        } else if let Some((name, msg)) = body.strip_prefix("@From ").and_then(split_whisper) {
            self.last_whisper_from = Some(name.to_owned());
            fx.changed = true;
            match parse_english(msg).or_else(|| parse_foreign(msg, league)) {
                Some(p) => self.upsert(Dir::In, name, msg, p, at, &line.ts, &mut fx),
                None => {
                    self.note(name, msg, at, true);
                }
            }
        } else if let Some((name, msg)) = body.strip_prefix("@To ").and_then(split_whisper) {
            let known = self.take_pending(name, msg);
            match known.or_else(|| parse_english(msg)).or_else(|| parse_foreign(msg, league)) {
                Some(p) => self.upsert(Dir::Out, name, msg, p, at, &line.ts, &mut fx),
                None => fx.changed = self.note(name, msg, at, false),
            }
        }
        fx
    }

    /// Câu không phải trade: ghi thêm vào thẻ của người đó. true = có thẻ đổi.
    fn note(&mut self, player: &str, msg: &str, at: i64, from_them: bool) -> bool {
        let mut hit = false;
        for c in self.cards.iter_mut().filter(|c| c.player == player && c.status != Status::Cancelled) {
            push_message(c, msg);
            c.updated = c.updated.max(at);
            if let Some(l) = tradelang::by_script(msg).filter(|_| from_them && !c.lang_fixed) {
                (c.lang, c.lang_known) = (l, true);
            }
            hit = true;
        }
        hit
    }

    fn system(&mut self, msg: &str, at: i64, fx: &mut Effect) {
        if msg == "Trade accepted." {
            let ids = |f: fn(&TradeCard) -> bool, cards: &[TradeCard]| -> Vec<u64> {
                cards.iter().filter(|c| f(c)).map(|c| c.id).collect()
            };
            let mut hit = ids(|c| c.status == Status::Trading, &self.cards);
            if hit.is_empty() {
                hit = ids(|c| c.status.is_open() && c.in_area, &self.cards);
            }
            // Nhiều hơn một thẻ khớp: không đoán.
            if let [id] = hit[..] {
                if let Some(c) = self.cards.iter_mut().find(|c| c.id == id) {
                    c.status = Status::Done;
                    c.auto_done = true;
                    c.updated = at;
                    fx.done.push(id);
                    fx.changed = true;
                }
            }
        } else if msg == "Trade cancelled." {
            for c in self.cards.iter_mut().filter(|c| c.status == Status::Trading) {
                c.status = Status::Invited;
                c.updated = at;
                fx.changed = true;
            }
        } else {
            let (name, inside) = if let Some(n) = msg.strip_suffix(" has joined the area.") {
                (n, true)
            } else if let Some(n) = msg.strip_suffix(" has left the area.") {
                (n, false)
            } else {
                return;
            };
            let Some(name) = strip_guild(name) else { return };
            for c in self.cards.iter_mut().filter(|c| c.player == name && c.in_area != inside) {
                c.in_area = inside;
                c.updated = at;
                fx.changed = true;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn upsert(&mut self, dir: Dir, player: &str, msg: &str, p: Parsed, at: i64, ts: &str, fx: &mut Effect) {
        fx.changed = true;
        let same = self.cards.iter_mut().find(|c| {
            c.dir == dir
                && c.player == player
                && c.item == p.item
                && (c.status.is_open() || c.status == Status::Ignored)
                && at - c.updated <= RECENT_SECS
        });
        if let Some(c) = same {
            c.amount = p.amount.or(c.amount);
            c.currency = p.currency.or_else(|| c.currency.take());
            c.tab = p.tab.or_else(|| c.tab.take());
            c.x = p.x.or(c.x);
            c.y = p.y.or(c.y);
            c.exalted = None;
            c.updated = at;
            push_message(c, msg);
            fx.again = c.status.is_open();
            return;
        }
        if self.cards.iter().filter(|c| c.status.is_open()).count() >= MAX_OPEN {
            let oldest = self.cards.iter().enumerate().filter(|(_, c)| c.status.is_open()).min_by_key(|(_, c)| c.updated);
            if let Some((i, _)) = oldest {
                self.cards.remove(i);
            }
        }
        self.next_id += 1;
        // Whisper mình gửi do chợ viết theo ngôn ngữ người bán; whisper khách gửi thì theo ngôn ngữ của mình, nên nhìn tên khách.
        let lang = if dir == Dir::Out { tradelang::of_whisper(msg) } else { tradelang::by_script(player) };
        self.cards.push(TradeCard {
            id: self.next_id,
            dir,
            player: player.to_owned(),
            item: p.item,
            amount: p.amount,
            currency: p.currency,
            exalted: None,
            tab: p.tab,
            x: p.x,
            y: p.y,
            raw: msg.to_owned(),
            at,
            status: Status::New,
            messages: vec![msg.to_owned()],
            in_area: false,
            lang: lang.unwrap_or("en"),
            lang_known: lang.is_some(),
            lang_fixed: false,
            updated: at,
            auto_done: false,
            thanked: false,
            key: format!("{ts}|{player}|{dir:?}"),
        });
        fx.new_card = true;
        fx.new_buyer |= dir == Dir::In;
    }

    /// Ghi nhớ tin đăng ứng với whisper "@NAME nội dung" sắp gửi.
    pub fn register(&mut self, line: &str, info: ListingInfo, now: i64) {
        let Some((name, msg)) = line.strip_prefix('@').and_then(|r| r.split_once(' ')) else { return };
        self.pending.retain(|p| now - p.3 <= RECENT_SECS && (p.0 != name || p.1 != msg));
        self.pending.push((name.to_owned(), msg.to_owned(), info, now));
    }

    fn take_pending(&mut self, name: &str, msg: &str) -> Option<Parsed> {
        let i = self.pending.iter().position(|p| p.0 == name && p.1 == msg)?;
        let info = self.pending.remove(i).2;
        // Giữ vị trí tab nếu whisper là tiếng Anh.
        let base = parse_english(msg);
        let (tab, x, y) = base.map_or((None, None, None), |b| (b.tab, b.x, b.y));
        Some(Parsed { item: info.item, amount: info.amount, currency: info.currency, tab, x, y })
    }

    /// Thẻ ra ngay sau khi gửi (khi không theo dõi log).
    pub fn sent_without_log(&mut self, line: &str, now: Now) -> Effect {
        let mut fx = Effect::default();
        let Some((name, msg)) = line.strip_prefix('@').and_then(|r| r.split_once(' ')) else { return fx };
        if let Some(p) = self.take_pending(name, msg) {
            self.upsert(Dir::Out, name, msg, p, now.unix, &now.local.to_string(), &mut fx);
        }
        fx
    }

    /// Bỏ thẻ hết hạn. true = có thẻ biến mất khỏi danh sách.
    pub fn prune(&mut self, unix: i64) -> bool {
        let before = self.cards.len();
        self.cards.retain(|c| {
            let idle = unix - c.updated;
            match c.status {
                Status::Done => idle <= if c.auto_done { DONE_SECS } else { RECENT_SECS },
                Status::Ignored | Status::Cancelled => idle <= RECENT_SECS,
                _ => idle <= IDLE_SECS,
            }
        });
        before != self.cards.len()
    }

    /// Thẻ hiện cho giao diện: đang mở, hoặc vừa tự `done`.
    pub fn visible(&self, unix: i64) -> Vec<TradeCard> {
        self.cards
            .iter()
            .filter(|c| c.status.is_open() || (c.status == Status::Done && c.auto_done && unix - c.updated <= DONE_SECS))
            .cloned()
            .collect()
    }

    fn card_mut(&mut self, id: u64) -> Option<&mut TradeCard> {
        self.cards.iter_mut().find(|c| c.id == id)
    }

    /// Người dùng đặt trạng thái. Trả true nếu thẻ vừa thành `done`.
    pub fn set_status(&mut self, id: u64, status: Status, unix: i64) -> Result<bool, String> {
        let c = self.card_mut(id).ok_or("Thẻ trade không còn.")?;
        let newly = status == Status::Done && c.status != Status::Done;
        c.status = status;
        c.auto_done = false;
        c.updated = unix;
        Ok(newly)
    }

    /// Sau khi gửi xong một nút trade. Trả true nếu thẻ vừa thành `done`.
    fn after_action(&mut self, action: &str, id: u64, unix: i64) -> bool {
        let Some(c) = self.card_mut(id) else { return false };
        c.updated = unix;
        match action {
            // Cảm ơn = xong. Thẻ còn hiện DONE_SECS để bấm tiếp Rời party (một lần bấm chỉ gửi một dòng).
            "thanks" => {
                let newly = c.status != Status::Done;
                (c.status, c.auto_done, c.thanked) = (Status::Done, true, true);
                return newly;
            }
            "leave" if c.thanked => c.auto_done = false,
            _ => {}
        }
        if c.status.is_open() {
            match action {
                // Mời người bán không đổi bước kế: vẫn là tới hideout.
                "invite" if c.dir == Dir::In => c.status = Status::Invited,
                "trade" => c.status = Status::Trading,
                _ => {}
            }
        }
        false
    }

    /// `english_only` = người dùng tắt nhắn theo ngôn ngữ.
    pub fn line_for(&self, action: &str, id: u64, msgs: &TradeMessages, own: Option<&str>, english_only: bool) -> Result<String, String> {
        let c = self.cards.iter().find(|c| c.id == id).ok_or("Thẻ trade không còn.")?;
        let command = |cmd: &str, name: &str| ChatLine::Command(format!("{cmd} {name}"));
        let template = || {
            let (t, it) = tradelang::template(action, if english_only { "en" } else { c.lang }, msgs)?;
            let cost = match (c.amount, &c.currency) {
                (Some(a), Some(cur)) => format!("{a} {cur}"),
                _ => String::new(),
            };
            // Tên món thay sau cùng để chữ trong tên không bị thay tiếp.
            let text = t.replace("{price}", &cost).replace("{item}", c.item.as_deref().unwrap_or(it));
            Some(ChatLine::Whisper { to: c.player.clone(), text })
        };
        render(match action {
            "invite" => command("/invite", &c.player),
            "trade" => command("/tradewith", &c.player),
            "kick" => command("/kick", &c.player),
            "hideout" => command("/hideout", &c.player),
            "leave" => command("/kick", own.ok_or("Chưa biết tên nhân vật. Bật theo dõi Client.txt.")?),
            "resend" if c.dir == Dir::Out => ChatLine::Raw(format!("@{} {}", c.player, c.raw)),
            _ => template().ok_or("Nút này không dùng được cho thẻ này.")?,
        })
    }
}

fn push_message(c: &mut TradeCard, msg: &str) {
    c.messages.push(msg.to_owned());
    if c.messages.len() > MAX_MESSAGES {
        c.messages.remove(0);
    }
}

// ---------- lịch sử ----------

static HISTORY: Mutex<()> = Mutex::new(());

/// Mới nhất trước; dòng hỏng thì bỏ qua.
pub fn read_history(path: &std::path::Path, limit: usize) -> Vec<HistoryEntry> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().rev().filter_map(|l| serde_json::from_str(l).ok()).take(limit).collect()
}

/// Thêm một dòng; trùng `key` thì bỏ.
pub fn append_history(path: &std::path::Path, e: &HistoryEntry) -> Result<(), String> {
    use std::io::Write;
    let _g = HISTORY.lock().unwrap_or_else(|p| p.into_inner());
    if read_history(path, usize::MAX).iter().any(|h| h.key == e.key) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string(e).map_err(|e| e.to_string())?;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).map_err(|e| e.to_string())?;
    writeln!(f, "{json}").map_err(|e| e.to_string())
}

// ---------- nối với app ----------

static BOOK: Mutex<TradeBook> = Mutex::new(TradeBook::new());

fn book() -> std::sync::MutexGuard<'static, TradeBook> {
    BOOK.lock().unwrap_or_else(|p| p.into_inner())
}

fn now() -> Now {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: SYSTEMTIME là struct số nguyên, GetLocalTime ghi đủ mọi trường.
    let t = unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    let ts = format!("{:04}/{:02}/{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    let unix = crate::trade::now_secs() as i64;
    Now { local: ts_secs(&ts).unwrap_or(unix), unix }
}

fn data_file(app: &AppHandle, name: &str) -> Result<std::path::PathBuf, String> {
    Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join(name))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TradesState {
    pub cards: Vec<TradeCard>,
    pub last_whisper_from: Option<String>,
}

fn snapshot() -> TradesState {
    let unix = now().unix;
    let b = book();
    TradesState { cards: b.visible(unix), last_whisper_from: b.last_whisper_from.clone() }
}

pub fn last_whisper_from() -> Option<String> {
    book().last_whisper_from.clone()
}

/// Quy Exalted theo cache giá (không mạng).
fn fill_exalted(app: &AppHandle) {
    let need = book().cards.iter().any(|c| c.exalted.is_none() && c.amount.is_some());
    let Some(path) = need.then(|| crate::prices_path(app).ok()).flatten() else { return };
    crate::prices::ensure_rates(app);
    let cache = load_cache(&path);
    for c in book().cards.iter_mut().filter(|c| c.exalted.is_none()) {
        if let (Some(a), Some(cur)) = (c.amount, &c.currency) {
            c.exalted = to_exalted(&cache, a, cur);
        }
    }
}

fn save_done(app: &AppHandle, ids: &[u64]) {
    if ids.is_empty() {
        return;
    }
    let entries: Vec<HistoryEntry> = {
        let at = now().unix;
        let b = book();
        b.cards
            .iter()
            .filter(|c| ids.contains(&c.id))
            .map(|c| HistoryEntry {
                key: c.key.clone(),
                dir: c.dir,
                player: c.player.clone(),
                item: c.item.clone(),
                amount: c.amount,
                currency: c.currency.clone(),
                exalted: c.exalted,
                at,
            })
            .collect()
    };
    let Ok(path) = data_file(app, "trades.jsonl") else { return };
    for e in &entries {
        if let Err(err) = append_history(&path, e) {
            log_line(app, &format!("ghi lịch sử trade lỗi: {err}"));
        }
    }
}

/// Số thẻ lần báo trước, để biết lúc nào vừa hết thẻ.
static LAST_COUNT: Mutex<usize> = Mutex::new(0);

/// Báo giao diện; vừa hết thẻ thì đóng bảng sau 5 s (bảng ghim giữ nguyên). Không gọi khi đang giữ khoá.
fn publish(app: &AppHandle) {
    fill_exalted(app);
    let state = snapshot();
    let n = state.cards.len();
    let _ = app.emit("trades-changed", state);
    let emptied = std::mem::replace(&mut *LAST_COUNT.lock().unwrap(), n) > 0 && n == 0;
    if !emptied {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let pinned = app.state::<AppState>().config.lock().unwrap().panels.get("trade").is_some_and(|p| p.pinned);
        if !pinned && snapshot().cards.is_empty() {
            if let Err(e) = panels::close(&app, "trade") {
                log_line(&app, &format!("bảng trade: {e}"));
            }
        }
    });
}

static MODE_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Bật/tắt Trade: bật thì bảng tự hiện khi có khách hoặc khi mình hỏi mua, tắt thì không bao giờ tự hiện.
pub(crate) fn set_mode(app: &AppHandle, on: bool) -> Result<(), String> {
    let cfg = {
        let st = app.state::<AppState>();
        let mut c = st.config.lock().unwrap();
        if c.trade_auto_open == on {
            return Ok(());
        }
        c.trade_auto_open = on;
        c.save(&st.config_path)?;
        c.clone()
    };
    let _ = app.emit("prefs-changed", &cfg);
    panels::emit_changed(app);
    Ok(())
}

/// Phím/nút Trade. Bảng hiện một lát để báo Bật/Tắt, rồi tự đóng nếu không có gì cần xem.
pub(crate) fn toggle_mode(app: &AppHandle) -> Result<(), String> {
    use std::sync::atomic::Ordering::SeqCst;
    let on = !app.state::<AppState>().config.lock().unwrap().trade_auto_open;
    set_mode(app, on)?;
    panels::open(app, "trade", None)?;
    let seq = MODE_SEQ.fetch_add(1, SeqCst) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(2500));
        if MODE_SEQ.load(SeqCst) != seq {
            return;
        }
        let st = app.state::<AppState>();
        let pinned = st.config.lock().unwrap().panels.get("trade").is_some_and(|p| p.pinned);
        // Chưa theo dõi Client.txt: để bảng lại cho người dùng bấm bật.
        let keep = on && (pinned || !snapshot().cards.is_empty() || !crate::watcher::is_running(&st));
        if !keep {
            if let Err(e) = panels::close(&app, "trade") {
                log_line(&app, &format!("bảng trade: {e}"));
            }
        }
    });
    Ok(())
}

fn open_panel(app: &AppHandle) {
    let on = {
        let st = app.state::<AppState>();
        let c = st.config.lock().unwrap();
        c.trade_auto_open && c.disclosure_accepted_at.is_some()
    };
    if on {
        if let Err(e) = panels::open(app, "trade", None) {
            log_line(app, &format!("bảng trade: {e}"));
        }
    }
}

fn apply_effect(app: &AppHandle, fx: Effect) {
    if !fx.changed {
        return;
    }
    fill_exalted(app);
    save_done(app, &fx.done);
    publish(app);
    if fx.new_buyer {
        let st = app.state::<AppState>();
        let (on, volume) = {
            let c = st.config.lock().unwrap();
            (c.trade_sound && c.disclosure_accepted_at.is_some(), c.trade_volume)
        };
        if on && !*st.paused.lock().unwrap() {
            crate::sound::ding(volume);
        }
    }
    if fx.new_card || fx.again {
        open_panel(app);
    }
}

/// Watcher gọi mỗi nhịp với các dòng mới (có thể rỗng).
pub fn on_lines(app: &AppHandle, lines: &[String]) {
    let pruned = book().prune(now().unix);
    let mut fx = Effect { changed: pruned, ..Effect::default() };
    if !lines.is_empty() {
        let configured = app.state::<AppState>().config.lock().unwrap().market_league.clone().unwrap_or_default();
        let league = crate::trade::known_league(&configured)
            .or_else(|| crate::prices_path(app).ok().map(|p| load_cache(&p).league))
            .unwrap_or_default();
        let t = now();
        let mut b = book();
        for l in lines {
            let e = b.feed_line(l, t, &league);
            fx.changed |= e.changed;
            fx.new_card |= e.new_card;
            fx.new_buyer |= e.new_buyer;
            fx.again |= e.again;
            fx.done.extend(e.done);
        }
    }
    apply_effect(app, fx);
}

pub(crate) fn register_listing(line: &str, info: ListingInfo) {
    let unix = now().unix;
    book().register(line, info, unix);
}

/// Whisper chợ đã gửi: không theo dõi log thì tạo thẻ ngay.
pub(crate) fn listing_sent(app: &AppHandle, line: &str) {
    if crate::watcher::is_running(&app.state::<AppState>()) {
        return;
    }
    let t = now();
    let fx = book().sent_without_log(line, t);
    apply_effect(app, fx);
}

pub(crate) fn action_line(app: &AppHandle, action: &str, id: u64) -> Result<String, String> {
    let (msgs, own, auto) = {
        let st = app.state::<AppState>();
        let (msgs, auto) = {
            let c = st.config.lock().unwrap();
            (c.trade_messages.clone(), c.trade_auto_lang)
        };
        let own = st.snapshot.lock().unwrap().as_ref().and_then(|s| s.state.char_name.clone());
        (msgs, own, auto)
    };
    book().line_for(action, id, &msgs, own.as_deref(), !auto)
}

pub(crate) fn action_sent(app: &AppHandle, action: &str, id: u64) {
    let unix = now().unix;
    if book().after_action(action, id, unix) {
        fill_exalted(app);
        save_done(app, &[id]);
    }
    publish(app);
}

// async: có thể đóng/mở cửa sổ và đọc file.
#[tauri::command]
pub async fn trades_state(app: AppHandle) -> TradesState {
    book().prune(now().unix);
    fill_exalted(&app);
    snapshot()
}

#[tauri::command]
pub async fn trade_set(id: u64, status: Status, app: AppHandle) -> Result<(), String> {
    let unix = now().unix;
    let done = book().set_status(id, status, unix)?;
    if done {
        fill_exalted(&app);
        save_done(&app, &[id]);
    }
    publish(&app);
    Ok(())
}

/// Người dùng chọn ngôn ngữ nhắn cho một thẻ.
#[tauri::command]
pub async fn trade_lang(id: u64, lang: String, app: AppHandle) -> Result<(), String> {
    let l = tradelang::known(&lang).ok_or("Chưa có câu nhắn cho ngôn ngữ này.")?;
    {
        let mut b = book();
        let c = b.card_mut(id).ok_or("Thẻ trade không còn.")?;
        (c.lang, c.lang_known, c.lang_fixed) = (l, true, true);
    }
    publish(&app);
    Ok(())
}

#[tauri::command]
pub async fn trade_history(limit: usize, app: AppHandle) -> Result<Vec<HistoryEntry>, String> {
    Ok(read_history(&data_file(&app, "trades.jsonl")?, limit))
}

#[tauri::command]
pub async fn trade_history_clear(app: AppHandle) -> Result<(), String> {
    let path = data_file(&app, "trades.jsonl")?;
    let _g = HISTORY.lock().unwrap_or_else(|p| p.into_inner());
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("Không xoá được lịch sử: {e}")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEAGUE: &str = "Conquerors of Wraeclast";

    /// Log thật của người dùng, chỉ in số đếm: `CLIENT_LOG=<đường dẫn> cargo test real_log -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_log_whispers_parse() {
        let bytes = std::fs::read(std::env::var("CLIENT_LOG").unwrap()).unwrap();
        for prefix in ["@From ", "@To "] {
            let (mut all, mut trade) = (0, 0);
            for raw in String::from_utf8_lossy(&bytes).lines() {
                let Some(l) = split_line(raw) else { continue };
                let Some((_, msg)) = l.body.strip_prefix(prefix).and_then(split_whisper) else { continue };
                all += 1;
                trade += usize::from(parse_english(msg).or_else(|| parse_foreign(msg, LEAGUE)).is_some());
            }
            println!("{prefix}: {all} dòng, {trade} câu mua bán nhận ra");
        }
    }

    fn line(body: &str) -> String {
        format!("2026/12/20 21:03:11 123456 abc [INFO Client 1234] {body}")
    }

    fn now_at(after: i64) -> Now {
        let t = ts_secs("2026/12/20 21:03:11").unwrap();
        Now { local: t + after, unix: 1_000_000 + after }
    }

    fn feed(b: &mut TradeBook, body: &str) -> Effect {
        b.feed_line(&line(body), now_at(1), LEAGUE)
    }

    fn buy(name: &str, item: &str, tab: &str) -> String {
        format!("@From {name}: Hi, I would like to buy your {item} listed for 4 exalted in {LEAGUE} (stash tab \"{tab}\"; position: left 11, top 1)")
    }

    fn first(b: &TradeBook) -> TradeCard {
        b.visible(1_000_001)[0].clone()
    }

    #[test]
    fn english_whisper_with_guild_and_odd_tab() {
        let mut b = TradeBook::new();
        let fx = feed(&mut b, &buy("<GLD X> Tester_Ünï", "Grim Ring", "a \"b\" (c): d"));
        assert!(fx.new_card && fx.new_buyer);
        let c = first(&b);
        assert_eq!((c.dir, c.player.as_str(), c.item.as_deref()), (Dir::In, "Tester_Ünï", Some("Grim Ring")));
        assert_eq!((c.amount, c.currency.as_deref()), (Some(4.0), Some("exalted")));
        assert_eq!((c.tab.as_deref(), c.x, c.y), (Some("a \"b\" (c): d"), Some(11), Some(1)));
        assert_eq!(c.at, 1_000_000);
        assert_eq!(b.last_whisper_from.as_deref(), Some("Tester_Ünï"));
    }

    #[test]
    fn bulk_foreign_and_plain() {
        let mut b = TradeBook::new();
        feed(&mut b, &format!("@From Tester: Hi, I'd like to buy your 10 Chaos Orb for my 3 divine in {LEAGUE}."));
        let c = first(&b);
        assert_eq!((c.item.as_deref(), c.amount, c.currency.as_deref()), (Some("10 Chaos Orb"), Some(3.0), Some("divine")));
        let mut b = TradeBook::new();
        feed(&mut b, &format!("@To Seller: 안녕하세요, {LEAGUE} 리그의 반지를 5 exalted 에 구매하고 싶습니다"));
        let c = first(&b);
        assert_eq!((c.dir, c.item, c.amount, c.currency.as_deref()), (Dir::Out, None, Some(5.0), Some("exalted")));
        let mut b = TradeBook::new();
        let fx = feed(&mut b, "@From Friend: got 5 exalted?");
        assert!(!fx.new_card && b.visible(1_000_001).is_empty());
        assert_eq!(b.last_whisper_from.as_deref(), Some("Friend"));
    }

    #[test]
    fn spoofed_system_lines_ignored_and_old_lines_dropped() {
        let mut b = TradeBook::new();
        feed(&mut b, &buy("Tester", "Grim Ring", "Sale"));
        for body in [
            "Evil: : Tester has joined the area.",
            "#Evil: : Trade accepted.",
            "$Evil: Tester has joined the area.",
            "%Evil: : Tester has joined the area.",
            "@From Evil: : Trade accepted.",
        ] {
            feed(&mut b, body);
        }
        let c = first(&b);
        assert!(!c.in_area && c.status == Status::New);
        let mut b = TradeBook::new();
        let fx = b.feed_line(&line(&buy("Tester", "Grim Ring", "Sale")), now_at(601), LEAGUE);
        assert_eq!(fx, Effect::default());
    }

    #[test]
    fn card_lifecycle() {
        let mut b = TradeBook::new();
        let msgs = TradeMessages::default();
        feed(&mut b, &buy("Tester", "Grim Ring", "Sale"));
        let id = first(&b).id;
        assert_eq!(b.line_for("invite", id, &msgs, None, false).unwrap(), "/invite Tester");
        assert_eq!(b.line_for("sold", id, &msgs, None, false).unwrap(), "@Tester Sorry, Grim Ring is already sold.");
        assert_eq!(b.line_for("leave", id, &msgs, Some("Me"), false).unwrap(), "/kick Me");
        assert!(b.line_for("leave", id, &msgs, None, false).is_err());
        assert!(b.line_for("resend", id, &msgs, None, false).is_err());
        b.after_action("invite", id, 1_000_002);
        assert_eq!(first(&b).status, Status::Invited);
        feed(&mut b, ": <GLD> Tester has joined the area.");
        assert!(first(&b).in_area);
        b.after_action("trade", id, 1_000_003);
        feed(&mut b, ": Trade cancelled.");
        assert_eq!(first(&b).status, Status::Invited);
        let fx = b.feed_line(&line(": Trade accepted."), now_at(2), LEAGUE);
        assert_eq!(fx.done, vec![id]);
        // đọc lại cùng dòng thì không làm gì
        assert_eq!(b.feed_line(&line(": Trade accepted."), now_at(3), LEAGUE), Effect::default());
        assert_eq!(first(&b).status, Status::Done);
        assert!(b.prune(1_000_100));
        assert!(b.visible(1_000_100).is_empty());
    }

    #[test]
    fn thanks_finishes_then_leave_closes() {
        let mut b = TradeBook::new();
        feed(&mut b, &buy("Tester", "Grim Ring", "Sale"));
        let id = first(&b).id;
        // Rời party khi chưa xong thì thẻ vẫn mở.
        assert!(!b.after_action("leave", id, 1_000_001));
        assert_eq!(first(&b).status, Status::New);
        assert!(b.after_action("thanks", id, 1_000_002));
        assert!(first(&b).thanked && first(&b).status == Status::Done);
        // Cảm ơn lại không ghi lịch sử lần hai.
        assert!(!b.after_action("thanks", id, 1_000_003));
        assert!(!b.after_action("leave", id, 1_000_004));
        assert!(b.visible(1_000_004).is_empty());
        // Trade accepted đã ghi rồi thì Xong không ghi nữa.
        feed(&mut b, &buy("Other", "Ring", "Sale"));
        let id = first(&b).id;
        b.after_action("trade", id, 1_000_005);
        assert_eq!(feed(&mut b, ": Trade accepted.").done, vec![id]);
        assert!(!b.after_action("thanks", id, 1_000_006));
    }

    #[test]
    fn accept_does_not_guess_and_limits() {
        let mut b = TradeBook::new();
        feed(&mut b, &buy("A", "Ring", "Sale"));
        feed(&mut b, &buy("B", "Ring", "Sale"));
        feed(&mut b, ": A has joined the area.");
        feed(&mut b, ": B has joined the area.");
        assert!(feed(&mut b, ": Trade accepted.").done.is_empty());
        // cùng người + cùng món: cập nhật thẻ cũ
        let again = buy("A", "Ring", "Sale").replace("left 11", "left 2");
        let fx = feed(&mut b, &again);
        assert!(!fx.new_card && fx.again);
        for i in 0..20 {
            feed(&mut b, &buy(&format!("P{i}"), "Ring", "Sale"));
        }
        assert_eq!(b.visible(1_000_001).len(), MAX_OPEN);
        b.prune(1_000_001 + IDLE_SECS + 1);
        assert!(b.visible(1_000_001 + IDLE_SECS + 1).is_empty());
    }

    #[test]
    fn app_whisper_keeps_listing_info() {
        let mut b = TradeBook::new();
        let msg = "Bonjour, je voudrais acheter votre anneau";
        let info = ListingInfo { seller: "Seller".into(), item: Some("Grim Ring".into()), amount: Some(2.0), currency: Some("divine".into()) };
        b.register(&format!("@Seller {msg}"), info.clone(), 1_000_000);
        feed(&mut b, &format!("@To Seller: {msg}"));
        let c = first(&b);
        assert_eq!((c.item.as_deref(), c.amount), (Some("Grim Ring"), Some(2.0)));
        assert_eq!(b.line_for("resend", c.id, &TradeMessages::default(), None, false).unwrap(), format!("@Seller {msg}"));
        // không theo dõi log: tạo thẻ ngay
        let mut b = TradeBook::new();
        b.register(&format!("@Seller {msg}"), info, 1_000_000);
        let fx = b.sent_without_log(&format!("@Seller {msg}"), now_at(0));
        assert!(fx.new_card && !fx.new_buyer, "mình hỏi mua thì không kêu");
    }

    #[test]
    fn messages_follow_the_other_player() {
        let msgs = TradeMessages::default();
        let say = |b: &TradeBook, a: &str, en: bool| b.line_for(a, first(b).id, &msgs, None, en).unwrap();
        // Mình hỏi mua: chợ viết bằng ngôn ngữ người bán.
        let mut b = TradeBook::new();
        feed(&mut b, "@To Seller: 你好，我想購買 Grim, Gold Ring 標價 5 exalted 在 Conquerors of Wraeclast (倉庫頁 \"a\"; 位置: 左 1, 上 2)");
        assert_eq!((first(&b).lang, first(&b).lang_known, first(&b).item.as_deref()), ("zh", true, Some("Grim, Gold Ring")));
        assert_eq!(say(&b, "ask", false), "@Seller 你好，我想買你的 Grim, Gold Ring，請問還在嗎？");
        assert!(say(&b, "ask", true).starts_with("@Seller Hi, I'm interested in your Grim, Gold Ring"));
        // Khách mua: chưa biết thì tiếng Anh, họ gõ tiếng Nga thì đổi theo.
        let mut b = TradeBook::new();
        feed(&mut b, &buy("Buyer", "Ring", "Sale"));
        assert!(!first(&b).lang_known && say(&b, "thanks", false).contains(&msgs.thanks));
        feed(&mut b, "@From Buyer: привет, можно?");
        assert_eq!((first(&b).lang, first(&b).lang_known), ("ru", true));
        // Câu mình gõ không làm đổi ngôn ngữ của khách.
        feed(&mut b, "@To Buyer: 안녕");
        assert_eq!(first(&b).lang, "ru");
        // Tên viết bằng chữ Hàn.
        let mut b = TradeBook::new();
        feed(&mut b, &buy("홍길동", "Ring", "Sale"));
        assert_eq!(first(&b).lang, "ko");
    }

    #[test]
    fn history_roundtrip() {
        let dir = std::env::temp_dir().join(format!("vpoe2-trades-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("trades.jsonl");
        let e = |key: &str| HistoryEntry {
            key: key.into(),
            dir: Dir::In,
            player: "Tester".into(),
            item: Some("Grim Ring".into()),
            amount: Some(4.0),
            currency: Some("exalted".into()),
            exalted: Some(4.0),
            at: 1,
        };
        for k in ["a", "b", "a"] {
            append_history(&path, &e(k)).unwrap();
        }
        let all = read_history(&path, 10);
        assert_eq!(all.iter().map(|h| h.key.as_str()).collect::<Vec<_>>(), ["b", "a"]);
        assert_eq!(read_history(&path, 1).len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
