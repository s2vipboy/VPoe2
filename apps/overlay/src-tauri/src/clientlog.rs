// SPDX-License-Identifier: GPL-3.0-or-later
//! Đọc `Client.txt` (bấm đồng bộ hoặc bật tự theo dõi): vùng hiện tại, act, level nhân vật, node passive đã cộng.

use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

pub const TAIL_BYTES: u64 = 512 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogState {
    pub zone: Option<String>,
    pub zone_at: Option<String>,
    pub area_code: Option<String>,
    pub area_level: Option<u32>,
    pub act: Option<u32>,
    pub char_name: Option<String>,
    pub char_class: Option<String>,
    pub char_level: Option<u32>,
    pub level_at: Option<String>,
    /// Id node passive đang cộng (phát lại từ dòng allocate/unallocate), không gồm Atlas và cây Genesis.
    pub allocated: Vec<String>,
    /// Id node → lần cộng (`+`) hay hoàn (`-`) gần nhất kèm giờ máy, vd `-2026/12/28 17:05:59`. Game không ghi dòng nào khi
    /// người chơi huỷ thao tác, nên chỉ dùng để cập nhật nhân vật bằng những lần sau lúc nạp.
    pub passive_last: BTreeMap<String, String>,
    pub atlas_allocated: Vec<String>,
    /// Loại điểm ("Passive", "Atlas"…) → tổng đã nhận.
    pub points_received: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSync {
    pub state: LogState,
    pub session: SessionStats,
    pub stage_index: Option<usize>,
    pub path: String,
}

pub fn timestamp(line: &str) -> Option<String> {
    let t: String = line.chars().take(19).collect();
    let b = t.as_bytes();
    let ok = b.len() == 19
        && b[4] == b'/'
        && b[7] == b'/'
        && b[10] == b' '
        && b[13] == b':'
        && b[16] == b':'
        && b.iter().enumerate().all(|(i, c)| matches!(i, 4 | 7 | 10 | 13 | 16) || c.is_ascii_digit());
    ok.then_some(t)
}

/// Một dòng log: `body` là phần sau `[LEVEL Client N] `.
pub struct LogLine<'a> {
    pub ts: String,
    pub body: &'a str,
}

pub fn split_line(raw: &str) -> Option<LogLine<'_>> {
    let line = raw.trim_end();
    let ts = timestamp(line)?;
    let (head, body) = line[line.find('[')? + 1..].split_once("] ")?;
    let mut p = head.split(' ');
    let (_level, client, pid) = (p.next()?, p.next()?, p.next()?);
    let ok = client == "Client" && !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit()) && p.next().is_none();
    ok.then_some(LogLine { ts, body })
}

pub const OPENING: &str = "***** LOG FILE OPENING *****";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AreaKind {
    Map,
    /// Hideout, town, campaign: rời map.
    Outside,
    /// Vùng phụ trong map (Abyss_* …): map vẫn đang chạy.
    Sub,
}

pub fn area_kind(code: &str) -> AreaKind {
    let town = code.to_ascii_lowercase().ends_with("_town");
    if code.starts_with("Hideout") || town || act_of(code).is_some() || code.starts_with("C_G") {
        AreaKind::Outside
    } else if code.starts_with("Map") {
        AreaKind::Map
    } else {
        AreaKind::Sub
    }
}

/// Phần sau `Generating level `: `71 area "MapSpring_" with seed 1928525942` → (level, mã vùng, seed).
pub fn generated_area(rest: &str) -> Option<(u32, &str, u64)> {
    let lvl: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let (code, tail) = rest.split_once("area \"").and_then(|(_, r)| r.split_once('"'))?;
    let seed = tail.rsplit(' ').next().and_then(|s| s.parse().ok()).unwrap_or(0);
    Some((lvl.parse().ok()?, code, seed))
}

/// `[SCENE] Set Source [X]` mà X không phải tên vùng (đang tải, màn đăng nhập, bản đồ/atlas).
fn is_zone_name(s: &str) -> bool {
    !matches!(s, "" | "(null)" | "(unknown)" | "Atlas")
        && !s.strip_prefix("Act ").is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
}

/// `G1_2` → 1, `G3_10` → 3; không khớp → None.
pub fn act_of(code: &str) -> Option<u32> {
    let rest = code.strip_prefix('G')?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() || !rest[digits.len()..].starts_with('_') {
        return None;
    }
    digits.parse().ok()
}

/// Giây epoch từ `YYYY/MM/DD HH:MM:SS` (giờ địa phương coi như UTC; chỉ dùng để lấy hiệu).
pub fn ts_secs(ts: &str) -> Option<i64> {
    let n = |r: std::ops::Range<usize>| ts.get(r)?.parse::<i64>().ok();
    let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let (hh, mm, ss) = (n(11..13)?, n(14..16)?, n(17..19)?);
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hh * 3600 + mm * 60 + ss)
}

const MAX_RECENT_ZONES: usize = 30;
const MAX_MAPS: usize = 20;
const MAX_EVENTS: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoneVisit {
    pub name: String,
    pub code: Option<String>,
    pub level: Option<u32>,
    pub at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapRun {
    pub name: String,
    pub code: String,
    pub level: Option<u32>,
    pub entered_at: String,
    pub seconds: Option<i64>,
    #[serde(skip)]
    pub seed: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStats {
    pub started_at: Option<String>,
    pub zones_entered: u32,
    pub deaths: u32,
    pub level_ups: u32,
    pub recent_zones: Vec<ZoneVisit>,
    pub maps: Vec<MapRun>,
    pub maps_count: u32,
    pub avg_map_seconds: Option<f64>,
    pub events: Vec<SessionEvent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Zone,
    Map,
    Town,
    Death,
    Level,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionEvent {
    pub kind: EventKind,
    pub at: Option<String>,
    pub label: String,
    pub code: Option<String>,
    pub level: Option<u32>,
}

#[derive(Debug, Clone)]
struct Area {
    code: String,
    level: u32,
    seed: u64,
}

/// Parser tăng dần: đưa từng dòng Client.txt vào, giữ `LogState` + `SessionStats`.
#[derive(Debug, Clone, Default)]
pub struct LogParser {
    pub state: LogState,
    pub session: SessionStats,
    /// Vùng vừa `Generating`, đang chờ tên vùng.
    pending_area: Option<Area>,
    /// (mã, seed, giây bắt đầu) của map đang chạy.
    open_map: Option<(String, u64, i64)>,
    seen_maps: HashSet<(String, u64)>,
    /// Đã qua màn đăng nhập/chọn nhân vật kể từ dòng lên level gần nhất của mình.
    relogged: bool,
    map_secs_total: i64,
    map_secs_n: u32,
}

impl LogParser {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed_text(&mut self, text: &str) {
        for l in text.lines() {
            self.feed_line(l);
        }
    }

    pub fn feed_line(&mut self, raw: &str) {
        let Some(LogLine { ts, body }) = split_line(raw) else {
            // Dòng mở file không có phần `[.. Client N]`.
            if let Some(ts) = timestamp(raw).filter(|_| raw.contains(OPENING)) {
                self.reset_session(Some(ts));
            }
            return;
        };
        if body.starts_with(OPENING) {
            self.reset_session(Some(ts));
            return;
        }
        if self.session.started_at.is_none() {
            self.session.started_at = Some(ts.clone());
        }
        if let Some(rest) = body.strip_prefix("Generating level ") {
            self.generating(rest, &ts);
        } else if let Some(name) = body.strip_prefix("[SCENE] Set Source [").and_then(|r| r.strip_suffix(']')) {
            if name == "(unknown)" {
                self.relogged = true;
            } else if is_zone_name(name) {
                if let Some(area) = self.pending_area.take() {
                    self.enter_zone(name, Some(area), &ts);
                }
            }
        } else if let Some(msg) = body.strip_prefix(": ") {
            self.system_message(msg, &ts);
        } else if let Some(rest) = body.strip_prefix("Successfully ") {
            self.passive(rest, &ts);
        }
    }

    fn reset_session(&mut self, ts: Option<String>) {
        self.session = SessionStats { started_at: ts, ..SessionStats::default() };
        self.pending_area = None;
        self.open_map = None;
        self.seen_maps.clear();
        self.map_secs_total = 0;
        self.map_secs_n = 0;
    }

    fn generating(&mut self, rest: &str, ts: &str) {
        let Some((level, code, seed)) = generated_area(rest) else { return };
        // Vùng trước không có tên nào: vẫn ghi nhận bằng mã.
        if let Some(prev) = self.pending_area.take() {
            let code = prev.code.clone();
            self.record_zone(&code, Some(prev), ts);
        }
        let st = &mut self.state;
        st.area_level = Some(level);
        st.area_code = Some(code.to_owned());
        st.act = act_of(code);
        st.zone = None;
        st.zone_at = Some(ts.to_owned());
        match area_kind(code) {
            AreaKind::Map => {
                if !self.open_map.as_ref().is_some_and(|(c, s, _)| c == code && *s == seed) {
                    self.close_map(ts);
                    self.open_run(code, seed, level, ts);
                }
            }
            AreaKind::Outside => self.close_map(ts),
            AreaKind::Sub => {}
        }
        self.pending_area = Some(Area { code: code.to_owned(), level, seed });
    }

    fn open_run(&mut self, code: &str, seed: u64, level: u32, ts: &str) {
        let Some(now) = ts_secs(ts) else { return };
        self.open_map = Some((code.to_owned(), seed, now));
        let maps = &mut self.session.maps;
        if let Some(i) = maps.iter().position(|m| m.code == code && m.seed == seed) {
            let run = maps.remove(i);
            maps.insert(0, run);
        } else if self.seen_maps.insert((code.to_owned(), seed)) {
            let run = MapRun {
                name: code.to_owned(),
                code: code.to_owned(),
                level: Some(level),
                entered_at: ts.to_owned(),
                seconds: None,
                seed,
            };
            maps.insert(0, run);
            maps.truncate(MAX_MAPS);
            self.session.maps_count += 1;
        }
    }

    fn close_map(&mut self, ts: &str) {
        let Some((code, seed, since)) = self.open_map.take() else { return };
        let Some(now) = ts_secs(ts) else { return };
        if let Some(m) = self.session.maps.iter_mut().find(|m| m.code == code && m.seed == seed) {
            let d = (now - since).max(0);
            if m.seconds.is_none() {
                self.map_secs_n += 1;
            }
            m.seconds = Some(m.seconds.unwrap_or(0) + d);
            self.map_secs_total += d;
        }
        self.session.avg_map_seconds =
            (self.map_secs_n > 0).then(|| self.map_secs_total as f64 / self.map_secs_n as f64);
    }

    fn enter_zone(&mut self, name: &str, area: Option<Area>, ts: &str) {
        self.state.zone = Some(name.to_owned());
        self.state.zone_at = Some(ts.to_owned());
        if let Some(a) = &area {
            if let Some(m) = self.session.maps.iter_mut().find(|m| m.code == a.code && m.seed == a.seed) {
                if m.name == m.code {
                    m.name = name.to_owned();
                }
            }
        }
        self.record_zone(name, area, ts);
    }

    fn record_zone(&mut self, name: &str, area: Option<Area>, ts: &str) {
        let (code, level) = match area {
            Some(a) => (Some(a.code), Some(a.level)),
            None => (None, None),
        };
        let lower = code.as_deref().unwrap_or("").to_ascii_lowercase();
        let kind = if lower.starts_with("map") {
            EventKind::Map
        } else if lower.starts_with("hideout")
            || lower.ends_with("_town")
            || name.ends_with("Encampment")
            || name.ends_with("Town")
        {
            EventKind::Town
        } else {
            EventKind::Zone
        };
        let at = Some(ts.to_owned());
        self.session.zones_entered += 1;
        self.push_event(SessionEvent { kind, at: at.clone(), label: name.to_owned(), code: code.clone(), level });
        self.session.recent_zones.insert(0, ZoneVisit { name: name.to_owned(), code, level, at });
        self.session.recent_zones.truncate(MAX_RECENT_ZONES);
    }

    /// Dòng hệ thống (sau `: `). Chat không bắt đầu bằng `: ` nên không giả được.
    fn system_message(&mut self, msg: &str, ts: &str) {
        if let Some(z) = msg.strip_prefix("You have entered ") {
            // Log cũ (trước 1.0).
            let z = z.trim_end_matches('.').trim();
            if !z.is_empty() {
                let area = self.pending_area.take();
                if area.is_none() {
                    self.close_map(ts);
                }
                self.enter_zone(z, area, ts);
            }
        } else if let Some(rest) = msg.strip_prefix("You have received ") {
            self.points(rest);
        } else if let Some((who, lvl)) = msg.split_once(" is now level ") {
            self.level_up(who, lvl, ts);
        } else if let Some(name) = msg.strip_suffix(" has been slain.") {
            if self.state.char_name.as_deref() == Some(name) {
                self.session.deaths += 1;
                let e = SessionEvent { kind: EventKind::Death, at: Some(ts.to_owned()), label: name.to_owned(), code: None, level: None };
                self.push_event(e);
            }
        }
    }

    /// `who` = `Tên (Class)`. Tên khác (đồng đội) bị bỏ qua, trừ khi vừa qua màn chọn nhân vật.
    fn level_up(&mut self, who: &str, lvl: &str, ts: &str) {
        let lvl: String = lvl.chars().take_while(char::is_ascii_digit).collect();
        let parsed = who.strip_suffix(')').and_then(|w| w.split_once(" ("));
        let (Ok(level), Some((name, class))) = (lvl.parse::<u32>(), parsed) else { return };
        let st = &mut self.state;
        if st.char_name.as_deref().is_some_and(|old| old != name) {
            if !self.relogged {
                return;
            }
            st.allocated.clear();
            st.passive_last.clear();
            // Atlas và cây Genesis dùng chung cả league, điểm còn lại là của từng nhân vật.
            st.points_received.retain(|k, _| k.starts_with("Atlas") || k.starts_with("Genesis"));
        }
        self.relogged = false;
        st.char_name = Some(name.to_owned());
        st.char_class = Some(class.to_owned());
        st.char_level = Some(level);
        st.level_at = Some(ts.to_owned());
        self.session.level_ups += 1;
        let label = format!("{name} level {level}");
        self.push_event(SessionEvent { kind: EventKind::Level, at: Some(ts.to_owned()), label, code: None, level: Some(level) });
    }

    /// `2 Passive Skill Points.` / `a Weapon Set Passive Skill Point.`
    fn points(&mut self, rest: &str) {
        let rest = rest.trim_end_matches('.');
        let Some((count, rest)) = rest.split_once(' ') else { return };
        let n = if matches!(count, "a" | "an") { Some(1) } else { count.parse::<u32>().ok() };
        let kind = rest.strip_suffix(" Skill Points").or_else(|| rest.strip_suffix(" Skill Point"));
        if let (Some(n), Some(kind)) = (n, kind) {
            *self.state.points_received.entry(kind.to_owned()).or_default() += n;
        }
    }

    /// `allocated passive skill id: X, name: Y` / `unallocated passive skill id: …`
    fn passive(&mut self, rest: &str, ts: &str) {
        let (on, rest) = if let Some(r) = rest.strip_prefix("allocated passive skill id: ") {
            (true, r)
        } else if let Some(r) = rest.strip_prefix("unallocated passive skill id: ") {
            (false, r)
        } else {
            return;
        };
        let id = rest.split(',').next().unwrap_or("").trim();
        if id.is_empty() || id.starts_with("BrequelTree") {
            return;
        }
        let st = &mut self.state;
        let atlas = id.starts_with("Atlas");
        if !atlas {
            st.passive_last.insert(id.to_owned(), format!("{}{ts}", if on { '+' } else { '-' }));
        }
        let list = if atlas { &mut st.atlas_allocated } else { &mut st.allocated };
        list.retain(|x| x != id);
        if on {
            list.push(id.to_owned());
        }
    }

    fn push_event(&mut self, e: SessionEvent) {
        self.session.events.insert(0, e);
        self.session.events.truncate(MAX_EVENTS);
    }
}

/// Parser đã nạp lịch sử `[0, end)` của file (node passive, điểm, nhân vật); thống kê phiên để trống.
/// Đọc một lượt cả file (~8 MB): gọi ngoài luồng giao diện.
pub fn parser_with_history(path: &Path, end: u64) -> LogParser {
    let mut p = LogParser::new();
    let Ok(f) = std::fs::File::open(path) else { return p };
    let mut r = BufReader::new(f.take(end));
    let mut buf = Vec::new();
    while r.read_until(b'\n', &mut buf).is_ok_and(|n| n > 0) {
        let line = String::from_utf8_lossy(&buf);
        if ["passive skill id:", "is now level", "Skill Point", "(unknown)"].iter().any(|k| line.contains(k)) {
            p.feed_line(&line);
        }
        buf.clear();
    }
    p.reset_session(None);
    p
}

/// Đọc 1 lần cho nút/hotkey đồng bộ: lịch sử cả file + ≤512 KiB cuối.
pub fn read_log(path: &Path) -> Result<(LogState, SessionStats), String> {
    let poll = LogTailer::new(path).poll()?;
    let mut p = parser_with_history(path, poll.start);
    for l in &poll.lines {
        p.feed_line(l);
    }
    Ok((p.state, p.session))
}

/// Lấy lần xuất hiện cuối của mỗi loại dòng.
#[cfg(test)]
fn parse_client_log(tail: &str) -> LogState {
    parse_with_session(tail).0
}

#[cfg(test)]
fn parse_with_session(tail: &str) -> (LogState, SessionStats) {
    let mut p = LogParser::new();
    p.feed_text(tail);
    (p.state, p.session)
}

/// Snapshot Client.txt gửi cho UI (`get_log_snapshot`, sự kiện `log-state`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogSnapshot {
    pub state: LogState,
    pub session: SessionStats,
    pub stage_index: Option<usize>,
    pub path: String,
    pub read_at: String,
    pub live: bool,
}

/// Đọc tăng dần phần mới thêm của file. Lần đầu: ≤512 KiB cuối; mỗi lần ≤1 MiB; file co lại → đọc lại từ đuôi.
pub struct LogTailer {
    path: std::path::PathBuf,
    offset: Option<u64>,
    partial: Vec<u8>,
    /// Vài byte đầu file: đổi nghĩa là file đã bị xoay/thay (kể cả khi dài hơn).
    head: Vec<u8>,
}

pub struct TailPoll {
    pub lines: Vec<String>,
    /// true = lần đầu hoặc file bị cắt ngắn/thay: parser phải tạo mới.
    pub reset: bool,
    /// Vị trí trong file của dòng đầu tiên trong `lines` khi `reset`.
    pub start: u64,
}

pub const TICK_MAX_BYTES: u64 = 1024 * 1024;

impl LogTailer {
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self { path: path.into(), offset: None, partial: Vec::new(), head: Vec::new() }
    }

    pub fn poll(&mut self) -> Result<TailPoll, String> {
        let mut f = std::fs::File::open(&self.path).map_err(|e| format!("không mở được {}: {e}", self.path.display()))?;
        let len = f.metadata().map_err(|e| e.to_string())?.len();
        let mut reset = false;
        let mut drop_first = false;
        let mut head = Vec::new();
        (&mut f).take(64).read_to_end(&mut head).map_err(|e| e.to_string())?;
        let same_file = head.starts_with(&self.head);
        self.head = head;
        let start = match self.offset {
            Some(o) if o <= len && same_file => o,
            _ => {
                reset = true;
                self.partial.clear();
                let s = len.saturating_sub(TAIL_BYTES);
                drop_first = s > 0;
                s
            }
        };
        let end = len.min(start + if reset { TAIL_BYTES } else { TICK_MAX_BYTES });
        f.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
        let mut buf = Vec::with_capacity((end - start) as usize);
        f.take(end - start).read_to_end(&mut buf).map_err(|e| e.to_string())?;
        self.offset = Some(start + buf.len() as u64);
        let mut data = std::mem::take(&mut self.partial);
        data.extend_from_slice(&buf);
        let mut lines = Vec::new();
        let mut from = 0;
        while let Some(p) = data[from..].iter().position(|b| *b == b'\n') {
            lines.push(String::from_utf8_lossy(&data[from..from + p]).trim_end_matches('\r').to_owned());
            from += p + 1;
        }
        self.partial = data[from..].to_vec();
        let mut first = start;
        if drop_first && !lines.is_empty() {
            lines.remove(0); // dòng đầu có thể bị cắt giữa chừng
            first += data.iter().position(|b| *b == b'\n').map_or(0, |p| p as u64 + 1);
        }
        Ok(TailPoll { lines, reset, start: first })
    }
}

/// Timestamp của dòng cuối (trong 4 KiB cuối file).
pub fn last_line_at(path: &Path) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(4096))).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    String::from_utf8_lossy(&buf).lines().rev().find_map(timestamp)
}

/// Mã vùng campaign (`G<số>_...`).
pub fn is_campaign_code(code: &str) -> bool {
    act_of(code).is_some()
}

/// `Hideout*` / `Map*` → ẩn guide.
pub fn is_hideout_or_map(code: &str) -> bool {
    code.starts_with("Hideout") || code.starts_with("Map")
}
/// Chọn stage chứa `level`; không có thì stage gần nhất. `bounds` = (levelFrom, levelTo) từng stage.
pub fn pick_stage(bounds: &[(Option<u32>, Option<u32>)], level: u32) -> Option<usize> {
    bounds
        .iter()
        .enumerate()
        .map(|(i, (f, t))| {
            let (f, t) = (f.unwrap_or(0), t.unwrap_or(u32::MAX));
            let dist = if level < f {
                f - level
            } else {
                level.saturating_sub(t)
            };
            (dist, i)
        })
        .min()
        .map(|(_, i)| i)
}

pub fn candidate_paths() -> Vec<String> {
    let mut v = Vec::new();
    for d in 'C'..='H' {
        for rest in [
            r"Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\Client.txt",
            r"Program Files\Grinding Gear Games\Path of Exile 2\logs\Client.txt",
            r"Program Files (x86)\Steam\steamapps\common\Path of Exile 2\logs\Client.txt",
            r"SteamLibrary\steamapps\common\Path of Exile 2\logs\Client.txt",
            r"Steam\steamapps\common\Path of Exile 2\logs\Client.txt",
        ] {
            v.push(format!(r"{d}:\{rest}"));
        }
    }
    v
}

pub fn find_client_logs() -> Vec<String> {
    let mut out: Vec<String> = candidate_paths().into_iter().filter(|p| Path::new(p).is_file()).collect();
    for dir in steam_install_dirs().into_iter().chain(epic_install_dirs()).chain(scan_game_dirs()) {
        let p = Path::new(&dir).join("logs").join("Client.txt");
        if p.is_file() {
            let s = p.to_string_lossy().into_owned();
            if !out.iter().any(|o| o.eq_ignore_ascii_case(&s)) {
                out.push(s);
            }
        }
    }
    out
}

/// Thư mục PoE2 trong mọi thư viện Steam (thư viện đặt sâu bao nhiêu cũng thấy).
fn steam_install_dirs() -> Vec<String> {
    let Some(steam) = crate::autostart::read_user(r"Software\Valve\Steam", "SteamPath") else { return Vec::new() };
    let text = std::fs::read_to_string(Path::new(&steam).join(r"steamapps\libraryfolders.vdf")).unwrap_or_default();
    std::iter::once(steam)
        .chain(steam_libraries(&text))
        .map(|d| Path::new(&d).join(r"steamapps\common\Path of Exile 2").to_string_lossy().replace('/', "\\"))
        .collect()
}

/// Thuần: các dòng `"path"  "D:\\Games\\SteamLibrary"` của libraryfolders.vdf.
fn steam_libraries(vdf: &str) -> Vec<String> {
    vdf.lines()
        .filter_map(|l| l.trim().strip_prefix("\"path\"")?.trim().strip_prefix('"')?.strip_suffix('"'))
        .map(|p| p.replace("\\\\", "\\"))
        .collect()
}

/// Thư mục cài game PoE2 qua Epic: đọc manifest `*.item` của Epic Launcher (JSON, `DisplayName` + `InstallLocation`).
pub fn epic_install_dirs() -> Vec<String> {
    let root = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    let dir = Path::new(&root).join(r"Epic\EpicGamesLauncher\Data\Manifests");
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    rd.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("item")))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|t| epic_manifest_dir(&t))
        .collect()
}

/// Thuần: manifest Epic → InstallLocation nếu là Path of Exile 2.
pub fn epic_manifest_dir(text: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let name = v.get("DisplayName").and_then(|x| x.as_str()).unwrap_or("");
    let loc = v.get("InstallLocation").and_then(|x| x.as_str())?;
    is_poe2_name(name).then(|| loc.to_owned()).or_else(|| is_poe2_name(loc.rsplit(['\\', '/']).next().unwrap_or("")).then(|| loc.to_owned()))
}

/// Tên thư mục/tên game là PoE2: "Path of Exile 2", "PathOfExile2", "path-of-exile-2"…
pub fn is_poe2_name(s: &str) -> bool {
    let n: String = s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    n == "pathofexile2"
}

/// Quét nông các ổ C–H (sâu 3 cấp, chỉ thư mục, tối đa ~4000 thư mục mỗi ổ) tìm thư mục tên PoE2.
pub fn scan_game_dirs() -> Vec<String> {
    const SKIP: [&str; 6] = ["windows", "$recycle.bin", "system volume information", "programdata", "users", "recovery"];
    let mut out = Vec::new();
    for d in 'C'..='H' {
        let root = format!(r"{d}:\");
        if !Path::new(&root).is_dir() {
            continue;
        }
        let mut level = vec![std::path::PathBuf::from(&root)];
        let mut seen = 0usize;
        for _depth in 0..3 {
            let mut next = Vec::new();
            for dir in &level {
                let Ok(rd) = std::fs::read_dir(dir) else { continue };
                for e in rd.flatten() {
                    seen += 1;
                    if seen > 4000 {
                        break;
                    }
                    if !e.file_type().is_ok_and(|t| t.is_dir()) {
                        continue;
                    }
                    let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                    if SKIP.contains(&name.as_str()) {
                        continue;
                    }
                    if is_poe2_name(&name) {
                        out.push(e.path().to_string_lossy().into_owned());
                    } else {
                        next.push(e.path());
                    }
                }
            }
            level = next;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "partial line cut off\r\n\
2026/12/10 10:00:00 111 aa [INFO Client 1234] Generating level 1 area \"G1_1\" with seed 5\r\n\
2026/12/10 10:00:01 112 ab [INFO Client 1234] : You have entered Clearfell Encampment.\r\n\
garbage line without anything\r\n\
2026/12/10 10:05:00 200 ac [INFO Client 1234] : Hero Name (Warrior) is now level 4\r\n\
2026/12/10 10:10:00 300 ad [INFO Client 1234] Generating level 11 area \"G1_2\" with seed 77\r\n\
2026/12/10 10:10:02 301 ae [INFO Client 1234] : You have entered The Grelwood.\r\n\
2026/12/10 10:20:00 400 af [INFO Client 1234] Generating level 33 area \"G3_10\" with seed 9\r\n\
2026/12/10 10:20:01 401 b0 [INFO Client 1234] : You have entered Sandswept Marsh.\r\n\
2026/12/10 10:30:00 500 b1 [INFO Client 1234] : Hero Name (Warrior) is now level 12\r\n\
2026/12/10 10:31:00 501 b2 [INFO Client 1234] Generating level 9 area \"Hideout_x\" with seed 1\r\n";

    #[test]
    fn poe2_names_and_epic_manifest() {
        assert!(is_poe2_name("PathOfExile2") && is_poe2_name("Path of Exile 2") && !is_poe2_name("Path of Exile"));
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Games\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(steam_libraries(vdf), [r"D:\Games\SteamLibrary"]);
        let m = r#"{"DisplayName":"Path of Exile 2","InstallLocation":"D:\\Games\\Epic\\PathOfExile2"}"#;
        assert_eq!(epic_manifest_dir(m).as_deref(), Some(r"D:\Games\Epic\PathOfExile2"));
        assert_eq!(epic_manifest_dir(r#"{"DisplayName":"Fortnite","InstallLocation":"D:\\Fortnite"}"#), None);
    }

    #[test]
    fn parses_last_occurrences() {
        let s = parse_client_log(LOG);
        // Vùng cuối chỉ có `Generating` → chưa có tên, UI dùng mã vùng.
        assert_eq!(s.zone, None);
        assert_eq!(s.zone_at.as_deref(), Some("2026/12/10 10:31:00"));
        assert_eq!(s.area_code.as_deref(), Some("Hideout_x"));
        assert_eq!(s.area_level, Some(9));
        assert_eq!(s.act, None);
        assert_eq!(s.char_name.as_deref(), Some("Hero Name"));
        assert_eq!(s.char_class.as_deref(), Some("Warrior"));
        assert_eq!(s.char_level, Some(12));
        assert_eq!(s.level_at.as_deref(), Some("2026/12/10 10:30:00"));
    }

    #[test]
    fn act_extraction() {
        assert_eq!(act_of("G1_2"), Some(1));
        assert_eq!(act_of("G3_10"), Some(3));
        assert_eq!(act_of("C_G2_1"), None);
        assert_eq!(act_of("Hideout"), None);
        let s = parse_client_log("2026/12/10 10:20:00 400 af [INFO Client 1] Generating level 33 area \"G3_10\" with seed 9\n");
        assert_eq!((s.act, s.area_level), (Some(3), Some(33)));
    }

    #[test]
    fn empty_log() {
        assert_eq!(parse_client_log("nothing\n"), LogState::default());
    }

    #[test]
    fn stage_picking() {
        let b = [(Some(1), Some(10)), (Some(11), Some(20)), (Some(31), None)];
        assert_eq!(pick_stage(&b, 5), Some(0));
        assert_eq!(pick_stage(&b, 11), Some(1));
        assert_eq!(pick_stage(&b, 25), Some(1));
        assert_eq!(pick_stage(&b, 28), Some(2));
        assert_eq!(pick_stage(&b, 90), Some(2));
        assert_eq!(pick_stage(&[], 5), None);
    }

    #[test]
    fn session_stats() {
        let log = "2026/12/10 09:00:00 1 a [INFO Client 1] ***** LOG FILE OPENING *****\n\
2026/12/10 10:00:00 1 a [INFO Client 1] Generating level 1 area \"G1_1\" with seed 5\n\
2026/12/10 10:00:01 1 a [INFO Client 1] : You have entered Clearfell.\n\
2026/12/10 10:01:00 1 a [INFO Client 1] : Hero (Warrior) is now level 2\n\
2026/12/10 10:02:00 1 a [INFO Client 1] : Hero has been slain.\n\
2026/12/10 10:02:30 1 a [INFO Client 1] : Other has been slain.\n\
2026/12/10 10:03:00 1 a [INFO Client 1] Generating level 65 area \"MapAugury\" with seed 5\n\
2026/12/10 10:03:05 1 a [INFO Client 1] : You have entered Augury.\n\
2026/12/10 10:05:05 1 a [INFO Client 1] Generating level 9 area \"Hideout_x\" with seed 1\n\
2026/12/10 10:05:06 1 a [INFO Client 1] : You have entered Hideout.\n";
        let (st, s) = parse_with_session(log);
        assert_eq!(s.started_at.as_deref(), Some("2026/12/10 09:00:00"));
        assert_eq!((s.zones_entered, s.deaths, s.level_ups), (3, 1, 1));
        assert_eq!(s.recent_zones[0].name, "Hideout");
        assert_eq!(s.recent_zones[2].code.as_deref(), Some("G1_1"));
        assert_eq!(s.recent_zones[2].level, Some(1));
        assert_eq!(s.maps.len(), 1);
        assert_eq!((s.maps[0].name.as_str(), s.maps[0].level, s.maps[0].seconds), ("Augury", Some(65), Some(125)));
        assert_eq!(s.maps_count, 1);
        assert_eq!(s.avg_map_seconds, Some(125.0));
        assert_eq!(st.zone.as_deref(), Some("Hideout"));
    }

    #[test]
    fn session_events_order_and_cap() {
        let log = "2026/12/10 10:00:00 1 a [INFO Client 1] Generating level 1 area \"Hideout_x\" with seed 1\n\
2026/12/10 10:00:01 1 a [INFO Client 1] : You have entered Hideout.\n\
2026/12/10 10:01:00 1 a [INFO Client 1] Generating level 1 area \"G1_1\" with seed 5\n\
2026/12/10 10:01:01 1 a [INFO Client 1] : You have entered Clearfell.\n\
2026/12/10 10:02:00 1 a [INFO Client 1] : Hero (Warrior) is now level 2\n\
2026/12/10 10:03:00 1 a [INFO Client 1] : Hero has been slain.\n\
2026/12/10 10:04:00 1 a [INFO Client 1] Generating level 65 area \"MapAugury\" with seed 5\n\
2026/12/10 10:04:05 1 a [INFO Client 1] : You have entered Augury.\n\
2026/12/10 10:06:00 1 a [INFO Client 1] : You have entered Clearfell Encampment.\n";
        let (_, s) = parse_with_session(log);
        let kinds: Vec<_> = s.events.iter().map(|e| e.kind).collect();
        use EventKind::*;
        assert_eq!(kinds, vec![Town, Map, Death, Level, Zone, Town]);
        assert_eq!(s.events[1].code.as_deref(), Some("MapAugury"));
        assert_eq!(s.events[1].level, Some(65));
        assert_eq!(s.events[2].label, "Hero");
        assert_eq!(s.events[3].label, "Hero level 2");
        assert_eq!(s.events[3].level, Some(2));
        assert_eq!(s.events[5].at.as_deref(), Some("2026/12/10 10:00:01"));

        let mut p = LogParser::new();
        for i in 0..250 {
            p.feed_line(&format!("2026/12/10 10:00:00 1 a [INFO Client 1] : You have entered Z{i}."));
        }
        assert_eq!(p.session.events.len(), MAX_EVENTS);
        assert_eq!(p.session.events[0].label, "Z249");
        p.feed_line("2026/12/10 11:00:00 1 a [INFO Client 1] ***** LOG FILE OPENING *****");
        assert!(p.session.events.is_empty());
    }

    #[test]
    fn opening_resets_and_no_char_no_death() {
        let mut p = LogParser::new();
        p.feed_line("2026/12/10 10:00:00 1 a [INFO Client 1] : Hero has been slain.");
        assert_eq!(p.session.deaths, 0);
        assert_eq!(p.session.started_at.as_deref(), Some("2026/12/10 10:00:00"));
        p.feed_line("2026/12/10 10:01:00 1 a [INFO Client 1] : Hero (Warrior) is now level 5");
        p.feed_line("2026/12/10 10:02:00 1 a [INFO Client 1] : Hero has been slain.");
        assert_eq!(p.session.deaths, 1);
        p.feed_line("2026/12/10 11:00:00 1 a [INFO Client 1] ***** LOG FILE OPENING *****");
        assert_eq!((p.session.deaths, p.session.level_ups), (0, 0));
        assert_eq!(p.session.started_at.as_deref(), Some("2026/12/10 11:00:00"));
        assert_eq!(p.state.char_level, Some(5));
    }

    /// Dòng theo định dạng thật của 1.0 (tên giả).
    fn line(at: &str, body: &str) -> String {
        format!("2026/12/22 {at} 14566000 2caa05ff [INFO Client 21472] {body}")
    }

    fn enter(p: &mut LogParser, at: &str, code: &str, seed: u32, name: &str) {
        p.feed_line(&line(at, &format!("Generating level 71 area \"{code}\" with seed {seed}")));
        p.feed_line(&line(at, "[SCENE] Set Source [(null)]"));
        p.feed_line(&line(at, &format!("[SCENE] Set Source [{name}]")));
    }

    #[test]
    fn real_format_zones_and_map_runs() {
        let mut p = LogParser::new();
        enter(&mut p, "03:00:00", "HideoutCanal", 1, "Canal Hideout");
        enter(&mut p, "03:01:00", "MapSpring_", 1928525942, "Spring");
        assert_eq!(p.state.zone.as_deref(), Some("Spring"));
        // Mở/đóng atlas: báo lại tên vùng, không sinh sự kiện.
        let n = p.session.events.len();
        for s in ["Atlas", "(null)", "Spring", "Act 1", "(null)", "Spring"] {
            p.feed_line(&line("03:01:30", &format!("[SCENE] Set Source [{s}]")));
        }
        assert_eq!((p.session.events.len(), p.state.zone.as_deref()), (n, Some("Spring")));
        enter(&mut p, "03:02:00", "Abyss_Depths2", 7, "Abyssal Depths");
        enter(&mut p, "03:03:00", "MapSpring_", 1928525942, "Spring");
        enter(&mut p, "03:04:00", "HideoutCanal", 1, "Canal Hideout"); // 180 s
        enter(&mut p, "03:10:00", "MapSpring_", 1928525942, "Spring");
        enter(&mut p, "03:11:00", "G1_town", 1, "Town"); // +60 s
        assert_eq!((p.session.maps_count, p.session.maps.len()), (1, 1));
        assert_eq!((p.session.maps[0].name.as_str(), p.session.maps[0].seconds), ("Spring", Some(240)));
        assert_eq!(p.session.avg_map_seconds, Some(240.0));
        enter(&mut p, "03:12:00", "MapSpring_", 2, "Spring");
        assert_eq!(p.session.maps_count, 2);
        // Không có tên vùng nào: state vẫn cập nhật theo mã.
        p.feed_line(&line("03:13:00", "Generating level 80 area \"MapCrypt\" with seed 3"));
        p.feed_line(&line("03:13:00", "[SCENE] Set Source [(null)]"));
        assert_eq!((p.state.zone.as_deref(), p.state.area_code.as_deref()), (None, Some("MapCrypt")));
    }

    #[test]
    fn chat_cannot_spoof() {
        let mut p = LogParser::new();
        p.feed_line(&line("03:00:00", ": Hero (Duelist) is now level 12"));
        for body in [
            "#Evil: : Hero has been slain.",
            "@From Evil: : You have entered Nowhere.",
            "$Evil: Generating level 99 area \"MapX\" with seed 1",
            "%Evil: [SCENE] Set Source [(unknown)]",
            "&Evil: : Evil (Monk) is now level 90",
            "Evil: Successfully allocated passive skill id: a1, name: b",
            "Evil: : You have received 9 Passive Skill Points.",
        ] {
            p.feed_line(&line("03:01:00", body));
        }
        assert_eq!((p.session.deaths, p.session.zones_entered, p.state.area_code.clone()), (0, 0, None));
        assert_eq!(p.state.char_level, Some(12));
        assert!(p.state.allocated.is_empty() && p.state.points_received.is_empty());
        p.feed_line(&line("03:02:00", ": Hero has been slain."));
        assert_eq!(p.session.deaths, 1);
    }

    #[test]
    fn passives_points_and_character_switch() {
        let mut p = LogParser::new();
        let alloc = |p: &mut LogParser, on: bool, id: &str| {
            let verb = if on { "allocated" } else { "unallocated" };
            p.feed_line(&line("03:00:00", &format!("Successfully {verb} passive skill id: {id}, name: X Y")));
        };
        p.feed_line(&line("03:00:00", ": Hero (Duelist) is now level 12"));
        for id in ["str1", "str2", "AtlasAbyssSmall5", "BrequelTree3"] {
            alloc(&mut p, true, id);
        }
        alloc(&mut p, false, "str1");
        p.feed_line(&line("03:00:00", ": You have received 2 Passive Skill Points."));
        p.feed_line(&line("03:00:00", ": You have received a Passive Skill Point."));
        p.feed_line(&line("03:00:00", ": You have received 2 Weapon Set Passive Skill Points."));
        assert_eq!(p.state.allocated, ["str2"]);
        // Lần gần nhất của từng node kèm giờ; node Atlas không lẫn vào đây.
        alloc(&mut p, false, "AtlasAbyssSmall9");
        let last: Vec<_> = p.state.passive_last.iter().map(|(k, v)| (k.as_str(), &v[..1], v.len())).collect();
        assert_eq!(last, [("str1", "-", 20), ("str2", "+", 20)]);
        assert_eq!(p.state.atlas_allocated, ["AtlasAbyssSmall5"]);
        assert_eq!(p.state.points_received.get("Passive"), Some(&3));
        assert_eq!(p.state.points_received.get("Weapon Set Passive"), Some(&2));
        // Đồng đội lên level: bỏ qua.
        p.feed_line(&line("03:01:00", ": Friend (Monk) is now level 40"));
        assert_eq!((p.state.char_name.as_deref(), p.state.char_level), (Some("Hero"), Some(12)));
        // Sau màn chọn nhân vật: đổi nhân vật, xoá cây cũ, giữ atlas.
        p.feed_line(&line("03:01:30", ": You have received 3 Atlas Passive Skill Points."));
        p.feed_line(&line("03:02:00", "[SCENE] Set Source [(unknown)]"));
        p.feed_line(&line("03:03:00", ": Alt (Witch) is now level 2"));
        assert_eq!(p.state.char_name.as_deref(), Some("Alt"));
        assert!(p.state.allocated.is_empty() && p.state.passive_last.is_empty());
        assert_eq!(p.state.atlas_allocated.len(), 1);
        assert_eq!(p.state.points_received, BTreeMap::from([("Atlas Passive".to_owned(), 3)]));
    }

    #[test]
    fn history_beyond_tail_is_replayed_once() {
        let path = std::env::temp_dir().join(format!("poe2ov-hist-{}.txt", std::process::id()));
        let mut text = line("03:00:00", "Successfully allocated passive skill id: str1, name: A") + "\r\n";
        text += &(line("03:00:00", ": You have received 2 Passive Skill Points.") + "\r\n");
        while (text.len() as u64) < TAIL_BYTES + 5000 {
            text += &(line("03:01:00", "#Someone: filler filler filler filler") + "\r\n");
        }
        text += &(line("03:02:00", "Successfully allocated passive skill id: str2, name: B") + "\r\n");
        std::fs::write(&path, &text).unwrap();
        let (st, s) = read_log(&path).unwrap();
        assert_eq!(st.allocated, ["str1", "str2"]);
        assert_eq!(st.points_received.get("Passive"), Some(&2));
        assert_eq!(s.level_ups, 0);
        let _ = std::fs::remove_file(&path);
    }

    /// Kiểm trên Client.txt thật (chỉ đọc), không in tên/chat: `CLIENT_TXT=... cargo test -p poe2-overlay real_client -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_client_log() {
        let path = std::env::var("CLIENT_TXT").expect("đặt CLIENT_TXT");
        let t = std::time::Instant::now();
        let (st, s) = read_log(Path::new(&path)).unwrap();
        let codes: std::collections::BTreeSet<_> = s.recent_zones.iter().filter_map(|z| z.code.clone()).collect();
        let named = s.recent_zones.iter().filter(|z| z.code.as_deref() != Some(z.name.as_str())).count();
        println!(
            "ms={} zones={} named={named}/{} maps={} deaths={} levelups={} level={:?} area={:?} allocated={} atlas={} points={:?} codes={codes:?}",
            t.elapsed().as_millis(), s.zones_entered, s.recent_zones.len(), s.maps_count, s.deaths, s.level_ups,
            st.char_level, st.area_code, st.allocated.len(), st.atlas_allocated.len(), st.points_received,
        );
    }

    #[test]
    fn tailer_incremental() {
        let p = std::env::temp_dir().join(format!("poe2ov-tail-{}.txt", std::process::id()));
        std::fs::write(&p, "old line\nsecond\npart").unwrap();
        let mut t = LogTailer::new(&p);
        let r = t.poll().unwrap();
        assert!(r.reset);
        assert_eq!(r.lines, vec!["old line", "second"]);
        let mut f = std::fs::OpenOptions::new().append(true).open(&p).unwrap();
        use std::io::Write;
        f.write_all(b"ial\r\nnew\n").unwrap();
        let r = t.poll().unwrap();
        assert!(!r.reset);
        assert_eq!(r.lines, vec!["partial", "new"]);
        assert!(t.poll().unwrap().lines.is_empty());
        std::fs::write(&p, "x\n").unwrap();
        let r = t.poll().unwrap();
        assert!(r.reset);
        assert_eq!(r.lines, vec!["x"]);
        // File bị thay bằng file khác dài hơn (xoay log).
        std::fs::write(&p, "other\nmore\n").unwrap();
        let r = t.poll().unwrap();
        assert!(r.reset);
        assert_eq!(r.lines, vec!["other", "more"]);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn area_kinds_and_ts() {
        assert!(is_campaign_code("G1_2") && !is_campaign_code("Hideout_x"));
        assert!(is_hideout_or_map("MapAugury") && is_hideout_or_map("Hideout_1") && !is_hideout_or_map("G1_1"));
        assert_eq!(ts_secs("1970/01/02 00:00:10"), Some(86_410));
    }
}