// SPDX-License-Identifier: GPL-3.0-or-later
//! T3: giá trị kho. Giá currency lấy từ chợ đổi (exchange) của GGG, tính bằng Exalted; chỉ gọi khi người dùng bấm
//! "Cập nhật giá" (đúng 1 request mỗi lần). Spec: docs/specs/10-t3-stash-value.md.

use crate::config::now_rfc3339;
use crate::market::encode_segment;
use crate::ninja::{self, fetch_overview_blocking, known_type, parse_overview, type_for, NinjaErr};
use crate::shop::LIMITER;
use crate::trade::{agent, finish, now_secs, resolve_league, wait_turn, Limiter, API, MAX_WAIT};
use advisor_core::Inventory;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

/// Số truy vấn tối đa mỗi lần bấm. GGG từ chối nhiều `want` trong 1 truy vấn ("Too many `want` items", đo 13/12: 20 bị từ chối)
/// và mỗi truy vấn chỉ trả ≤100 tin xếp theo giá tăng dần → gộp nhiều currency thì currency đắt (Divine) chỉ còn tin mồi.
/// Nên mỗi currency 1 truy vấn riêng; giới hạn exchange đo được 5/15 s, 10/90 s, 30/300 s → tối đa 4 truy vấn/lần bấm.
const MAX_WANTS: usize = 4;

// ---------- danh mục tĩnh ----------

struct Catalog {
    image_base: String,
    entries: Vec<(String, String, String)>, // (id, text, image)
    by_name: HashMap<String, usize>,
    by_id: HashMap<String, usize>,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../data/trade-static.json")).unwrap_or(Value::Null);
        let image_base = v.get("imageBase").and_then(Value::as_str).unwrap_or("").to_owned();
        let mut entries = Vec::new();
        let mut by_name = HashMap::new();
        let mut by_id = HashMap::new();
        if let Some(a) = v.get("entries").and_then(Value::as_array) {
            for e in a {
                let s = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
                let (id, text, image) = (s("id"), s("text"), s("image"));
                if id.is_empty() || text.is_empty() {
                    continue;
                }
                let i = entries.len();
                by_name.entry(text.to_lowercase()).or_insert(i);
                by_id.entry(id.clone()).or_insert(i);
                entries.push((id, text, image));
            }
        }
        Catalog { image_base, entries, by_name, by_id }
    })
}

pub fn id_for_name(name: &str) -> Option<&'static str> {
    let c = catalog();
    c.by_name.get(&name.trim().to_lowercase()).map(|&i| c.entries[i].0.as_str())
}

/// Id để tra giá: danh mục trang chợ trước, rồi món chỉ poe.ninja có.
pub fn price_id(name: &str) -> Option<&'static str> {
    id_for_name(name).or_else(|| ninja::id_for_name(name))
}

/// Trang chợ có nhận id này không (không thì đừng hỏi giá ở đó).
fn on_trade(id: &str) -> bool {
    catalog().by_id.contains_key(id)
}

pub fn image_for_id(id: &str) -> Option<String> {
    let c = catalog();
    let &i = c.by_id.get(id)?;
    let img = &c.entries[i].2;
    (!img.is_empty()).then(|| format!("{}{}", c.image_base, img))
}

// ---------- ước lượng ----------

fn median_sorted(v: &[f64]) -> f64 {
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

fn positive_sorted(ratios: &[f64]) -> Vec<f64> {
    let mut v: Vec<f64> = ratios.iter().copied().filter(|r| r.is_finite() && *r > 0.0).collect();
    v.sort_by(f64::total_cmp);
    v
}

/// Trung vị → bỏ tin mồi (< 0,5·m) → trung vị của ≤5 giá thấp nhất còn lại.
pub fn estimate(ratios: &[f64]) -> Option<f64> {
    let all = positive_sorted(ratios);
    if all.is_empty() {
        return None;
    }
    let m = median_sorted(&all);
    let kept: Vec<f64> = all.into_iter().filter(|r| *r >= 0.5 * m).take(5).collect();
    if kept.is_empty() {
        return None;
    }
    Some(median_sorted(&kept))
}

/// Giá từ tin rao đổi currency. Người chơi đổi bằng Currency Exchange trong game nên trang chợ hay chỉ còn vài tin, đa số là giá ảo
/// (25/12/2026, Greater Regal Orb: 5, 10, 10, 165, 5000, 5555, 5555, 99999999 Ex trong khi giá thật ≈ 2,5).
/// Lấy nhóm quanh giá thấp (½ đến 2 lần); nhóm chưa tới 3 tin hoặc chưa tới nửa số tin thì không ra giá.
pub fn estimate_offers(ratios: &[f64]) -> Option<f64> {
    let all = positive_sorted(ratios);
    let q = *all.get(all.len().checked_sub(1)? / 4)?;
    let near: Vec<f64> = all.iter().copied().filter(|r| (0.5 * q..=2.0 * q).contains(r)).collect();
    if near.len() < 3 || near.len() * 2 < all.len() {
        return None;
    }
    Some(median_sorted(&near[..near.len().min(5)]))
}

/// currency id → các tỉ lệ (Exalted / 1 đơn vị) từ phản hồi exchange.
pub fn parse_exchange(v: &Value) -> HashMap<String, Vec<f64>> {
    let mut out: HashMap<String, Vec<f64>> = HashMap::new();
    let Some(res) = v.get("result").and_then(Value::as_object) else {
        return out;
    };
    for row in res.values() {
        let Some(offers) = row.pointer("/listing/offers").and_then(Value::as_array) else {
            continue;
        };
        for o in offers {
            let ex = o.get("exchange");
            let it = o.get("item");
            let (Some(ex), Some(it)) = (ex, it) else { continue };
            if ex.get("currency").and_then(Value::as_str) != Some("exalted") {
                continue;
            }
            let (Some(ea), Some(ia)) = (
                ex.get("amount").and_then(Value::as_f64),
                it.get("amount").and_then(Value::as_f64),
            ) else {
                continue;
            };
            let Some(id) = it.get("currency").and_then(Value::as_str) else { continue };
            if ea > 0.0 && ia > 0.0 {
                out.entry(id.to_owned()).or_default().push(ea / ia);
            }
        }
    }
    out
}

/// Quy một giá về Exalted theo cache; loại tiền chưa có giá → None.
pub fn to_exalted(cache: &PriceCache, amount: f64, currency: &str) -> Option<f64> {
    if currency == "exalted" {
        return Some(amount);
    }
    cache.rates.get(currency).map(|r| r.exalted * amount)
}

// ---------- cache ----------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Rate {
    pub exalted: f64,
    pub samples: u32,
    pub at: String,
    /// "ninja" | "trade"
    #[serde(default = "trade_source")]
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change7: Option<f64>,
    /// Giá trị đã giao dịch theo poe.ninja (Exalted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
}

fn trade_source() -> String {
    "trade".to_owned()
}

impl Rate {
    pub fn trade(exalted: f64, samples: u32, at: String) -> Rate {
        Rate { exalted, samples, at, source: trade_source(), change7: None, volume: None }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PriceCache {
    #[serde(default)]
    pub league: String,
    #[serde(default)]
    pub rates: BTreeMap<String, Rate>,
    /// type poe.ninja → rfc3339 lần lấy gần nhất.
    #[serde(default)]
    pub ninja_at: BTreeMap<String, String>,
    /// currency id → rfc3339 lần hỏi chợ gần nhất mà không đủ tin để định giá.
    #[serde(default)]
    pub no_offer: BTreeMap<String, String>,
    #[serde(default)]
    pub version: u32,
}

/// 2: giá từ chợ của bản trước có thể là giá ảo, bỏ một lần khi đọc.
const CACHE_VERSION: u32 = 2;

/// Một lượt load-sửa-lưu cache giá tại một thời điểm.
static CACHE_WRITE: Mutex<()> = Mutex::new(());

pub fn load_cache(path: &Path) -> PriceCache {
    let mut c: PriceCache = std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    if c.version < CACHE_VERSION {
        c.rates.retain(|_, r| r.source != "trade");
        c.ninja_at.clear(); // lấy lại ngay những giá vừa bỏ
        c.version = CACHE_VERSION;
    }
    c
}

pub fn save_cache(path: &Path, cache: &PriceCache) -> Result<(), String> {
    let json = serde_json::to_string_pretty(cache).map_err(|e| e.to_string())?;
    crate::config::write_atomic(path, json)
}

// ---------- view ----------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewItem {
    pub name: String,
    pub id: Option<String>,
    pub image: Option<String>,
    pub count: u32,
    pub unit_exalted: Option<f64>,
    pub total_exalted: Option<f64>,
    pub source: Option<String>,
    pub change7: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceView {
    pub league: String,
    pub updated_at: Option<String>,
    pub rates: BTreeMap<String, Rate>,
    pub items: Vec<ViewItem>,
    pub total_exalted: f64,
    pub divine_exalted: Option<f64>,
    pub unpriced: Vec<String>,
    pub unknown: Vec<String>,
    /// Ghi chú sau lần cập nhật (dừng giữa chừng / còn loại chưa cập nhật).
    pub note: Option<String>,
    /// Số truy vấn đã gửi trong lần cập nhật (0 khi chỉ đọc cache).
    pub queried: usize,
    /// Mốc lấy poe.ninja mới nhất.
    pub ninja_at: Option<String>,
    /// Type poe.ninja đã gọi thành công lần này.
    pub ninja_types: Vec<String>,
    pub ninja_lines: usize,
    pub ninja_calls: usize,
}

pub fn view(inv: &Inventory, cache: &PriceCache) -> PriceView {
    let mut items = Vec::new();
    let mut total = 0.0;
    let (mut unpriced, mut unknown) = (Vec::new(), Vec::new());
    for c in &inv.currency {
        let id = price_id(&c.name);
        let unit = id.and_then(|i| if i == "exalted" { Some(1.0) } else { cache.rates.get(i).map(|r| r.exalted) });
        let rate = id.and_then(|i| cache.rates.get(i));
        let sum = unit.map(|u| u * c.count as f64);
        if let Some(s) = sum {
            total += s;
        }
        if id.is_none() {
            unknown.push(c.name.clone());
        }
        if unit.is_none() {
            unpriced.push(c.name.clone());
        }
        items.push(ViewItem {
            name: c.name.clone(),
            id: id.map(str::to_owned),
            image: id.and_then(image_for_id),
            count: c.count,
            unit_exalted: unit,
            total_exalted: sum,
            source: rate.filter(|_| id != Some("exalted")).map(|r| r.source.clone()),
            change7: rate.filter(|_| id != Some("exalted")).and_then(|r| r.change7),
        });
    }
    PriceView {
        league: cache.league.clone(),
        updated_at: cache.rates.values().map(|r| r.at.clone()).max(),
        rates: cache.rates.clone(),
        items,
        total_exalted: total,
        divine_exalted: cache.rates.get("divine").map(|r| r.exalted),
        unpriced,
        unknown,
        note: None,
        queried: 0,
        ninja_at: cache.ninja_at.values().max().cloned(),
        ninja_types: Vec::new(),
        ninja_lines: 0,
        ninja_calls: 0,
    }
}

/// Cache theo league: khác league → rỗng.
fn cache_for(path: &Path, league: &str) -> PriceCache {
    let c = load_cache(path);
    if c.league == league {
        c
    } else {
        PriceCache { league: league.to_owned(), version: CACHE_VERSION, ..Default::default() }
    }
}

/// Chỉ đọc cache (không mạng). Cache của league khác vẫn hiện nếu người dùng chưa cấu hình league: dùng league trong file.
pub fn cached_view(inv: &Inventory, path: &Path) -> PriceView {
    view(inv, &load_cache(path))
}

/// 1 POST exchange (have exalted, want `id`) qua bộ giới hạn.
fn query_one(agent: &ureq::Agent, league: &str, id: &str) -> Result<Value, String> {
    wait_turn(&LIMITER, MAX_WAIT)?;
    let body = json!({
        "query": { "status": { "option": "online" }, "have": ["exalted"], "want": [id] },
        "sort": { "have": "asc" },
        "engine": "new",
    });
    let res = agent
        .post(&format!("{API}/exchange/poe2/{}", encode_segment(league)))
        .set("Accept", "application/json")
        .send_json(body);
    finish(res, &LIMITER)
}

/// Ghi kết quả exchange vào cache.
fn apply_quote(cache: &mut PriceCache, id: &str, v: &Value, now: &str) {
    let now = now.to_owned();
    let ratios = parse_exchange(v).remove(id).unwrap_or_default();
    match estimate_offers(&ratios) {
        Some(p) => {
            cache.no_offer.remove(id);
            cache.rates.insert(id.to_owned(), Rate::trade(p, ratios.len() as u32, now));
        }
        // không đủ tin: ghi lại để lần sau hỏi currency khác trước; giá chợ cũ không còn căn cứ, giá poe.ninja thì giữ
        None => {
            if cache.rates.get(id).is_some_and(|r| r.source == "trade") {
                cache.rates.remove(id);
            }
            cache.no_offer.insert(id.to_owned(), now);
        }
    }
}

// ---------- T4d: giá đổi 1 currency ----------

const QUOTE_FRESH_SECS: u64 = 30 * 60;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyQuote {
    pub id: String,
    pub name: String,
    pub image: Option<String>,
    pub unit_exalted: Option<f64>,
    pub samples: u32,
    pub at: Option<String>,
    pub divine_exalted: Option<f64>,
    pub from_cache: bool,
    pub source: Option<String>,
    /// Loại này rất ít người đổi (dưới 1 Divine theo poe.ninja): giá dễ lệch.
    pub thin: bool,
}

fn is_fresh(at: &str, now: u64) -> bool {
    is_fresh_for(at, now, QUOTE_FRESH_SECS)
}

fn quote_from(id: &str, name: &str, cache: &PriceCache, from_cache: bool) -> CurrencyQuote {
    let rate = cache.rates.get(id);
    let divine = cache.rates.get("divine").map(|r| r.exalted);
    CurrencyQuote {
        id: id.to_owned(),
        name: name.trim().to_owned(),
        image: image_for_id(id),
        unit_exalted: if id == "exalted" { Some(1.0) } else { rate.map(|r| r.exalted) },
        samples: rate.map_or(0, |r| r.samples),
        at: rate.map(|r| r.at.clone()),
        divine_exalted: divine,
        from_cache,
        source: if id == "exalted" { None } else { rate.map(|r| r.source.clone()) },
        thin: rate.and_then(|r| r.volume).zip(divine).is_some_and(|(v, d)| v < d),
    }
}

/// Giá trong cache dùng luôn được: poe.ninja dưới 1 giờ (họ gom theo giờ), giá hoặc kết quả "không đủ tin" từ chợ dưới 30 phút.
fn quote_fresh(id: &str, cache: &PriceCache, now: u64) -> bool {
    match cache.rates.get(id) {
        Some(r) if r.source == "ninja" => is_fresh_for(&r.at, now, NINJA_FRESH_SECS),
        Some(r) => is_fresh(&r.at, now),
        None => cache.no_offer.get(id).is_some_and(|at| is_fresh(at, now)),
    }
}

/// Lõi của giá 1 currency: poe.ninja trước, chợ chỉ khi poe.ninja không có loại này.
fn quote_with(id: &str, name: &str, force: bool, league: &str, cache: &mut PriceCache, f: &impl Fetch, now: u64) -> Result<CurrencyQuote, String> {
    if !force && quote_fresh(id, cache, now) {
        return Ok(quote_from(id, name, cache, true));
    }
    let now_s = crate::config::format_rfc3339(now);
    let ty = type_for(id);
    let mut called = false;
    if force || !cache.ninja_at.get(ty).is_some_and(|a| is_fresh_for(a, now, NINJA_FRESH_SECS)) {
        called = true;
        match f.ninja(league, ty) {
            Ok(v) => {
                apply_overview(cache, ty, &v, &now_s);
            }
            // còn giá poe.ninja cũ thì hơn tin rao: giao diện ghi rõ giá lấy lúc nào
            Err(e) if cache.rates.get(id).is_some_and(|r| r.source == "ninja") => {
                return if force { Err(e.to_string()) } else { Ok(quote_from(id, name, cache, true)) };
            }
            Err(_) => {}
        }
    }
    if cache.rates.get(id).is_some_and(|r| r.source == "ninja") {
        return Ok(quote_from(id, name, cache, !called));
    }
    if !on_trade(id) {
        return Ok(quote_from(id, name, cache, !called));
    }
    let v = f.exchange(league, id)?;
    apply_quote(cache, id, &v, &now_s);
    Ok(quote_from(id, name, cache, false))
}

/// Giá còn mới (và không `force`) → 0 request; ngược lại 1 lượt poe.ninja, thêm 1 POST exchange nếu poe.ninja không có loại này.
pub fn currency_quote_blocking(
    name: &str,
    force: bool,
    configured_league: &str,
    cache_path: &Path,
    limiter: &Mutex<Limiter>,
) -> Result<CurrencyQuote, String> {
    let id = price_id(name).ok_or_else(|| "Không có trên chợ đổi".to_owned())?;
    let _write = CACHE_WRITE.lock().unwrap_or_else(|p| p.into_inner());
    let cached = load_cache(cache_path);
    if id == "exalted" {
        return Ok(quote_from(id, name, &cached, true));
    }
    let league_ok = configured_league.trim().is_empty() || cached.league == configured_league.trim();
    if !force && league_ok && quote_fresh(id, &cached, now_secs()) {
        return Ok(quote_from(id, name, &cached, true));
    }
    let agent = agent()?;
    let league = resolve_league(&agent, configured_league, limiter)?;
    let mut cache = cache_for(cache_path, &league);
    let q = quote_with(id, name, force, &league, &mut cache, &RealFetch { agent: &agent }, now_secs());
    cache.rates.insert("exalted".to_owned(), Rate::trade(1.0, 0, now_rfc3339()));
    save_cache(cache_path, &cache)?; // cả khi hỏi chợ lỗi: giá poe.ninja vừa lấy vẫn dùng được
    q
}

/// Mỗi lần bấm: tối đa MAX_WANTS truy vấn, mỗi truy vấn 1 currency (have exalted, want X), lần lượt; dừng khi bộ giới hạn báo chờ.
pub fn refresh_blocking(
    inv: &Inventory,
    configured_league: &str,
    cache_path: &Path,
    limiter: &Mutex<Limiter>,
) -> Result<PriceView, String> {
    let _write = CACHE_WRITE.lock().unwrap_or_else(|p| p.into_inner());
    let agent = agent()?;
    let league = resolve_league(&agent, configured_league, limiter)?;
    let mut cache = cache_for(cache_path, &league);
    let f = RealFetch { agent: &agent };
    let out = refresh_with(inv, &league, &mut cache, &f, now_secs());
    if let Some(e) = out.error {
        return Err(e);
    }
    save_cache(cache_path, &cache)?;
    let mut v = view(inv, &cache);
    v.note = out.note;
    v.queried = out.queried;
    v.ninja_types = out.ninja_types;
    v.ninja_lines = out.ninja_lines;
    v.ninja_calls = out.ninja_calls;
    Ok(v)
}

/// Nguồn mạng (thật hoặc giả trong test).
pub trait Fetch {
    fn ninja(&self, league: &str, ty: &str) -> Result<Value, NinjaErr>;
    fn exchange(&self, league: &str, id: &str) -> Result<Value, String>;
}

struct RealFetch<'a> {
    agent: &'a ureq::Agent,
}

impl Fetch for RealFetch<'_> {
    fn ninja(&self, league: &str, ty: &str) -> Result<Value, NinjaErr> {
        fetch_overview_blocking(self.agent, league, ty)
    }
    fn exchange(&self, league: &str, id: &str) -> Result<Value, String> {
        query_one(self.agent, league, id)
    }
}

#[derive(Debug, Default)]
pub struct RefreshOutcome {
    pub note: Option<String>,
    /// Số truy vấn GGG.
    pub queried: usize,
    pub ninja_types: Vec<String>,
    pub ninja_lines: usize,
    pub ninja_calls: usize,
    /// Lỗi chí mạng: không lấy được gì (truy vấn GGG đầu tiên lỗi và poe.ninja cũng không có gì).
    pub error: Option<String>,
}

/// Ghi một nhóm giá poe.ninja vào cache; trả số dòng.
fn apply_overview(cache: &mut PriceCache, ty: &str, v: &Value, now_s: &str) -> usize {
    let ov = parse_overview(v);
    if !ov.prices.is_empty() {
        // loại poe.ninja không còn liệt kê: bỏ giá cũ để hỏi chợ
        cache.rates.retain(|id, r| r.source != "ninja" || known_type(id) != Some(ty));
    }
    let rate = |exalted, change7, volume| Rate { exalted, samples: 0, at: now_s.to_owned(), source: "ninja".to_owned(), change7, volume };
    for p in &ov.prices {
        cache.rates.insert(p.id.clone(), rate(p.exalted, p.change7, p.volume));
    }
    if let Some(d) = ov.divine_exalted {
        let (change7, volume) = cache.rates.get("divine").map_or((None, None), |r| (r.change7, r.volume));
        cache.rates.insert("divine".to_owned(), rate(d, change7, volume));
    }
    cache.ninja_at.insert(ty.to_owned(), now_s.to_owned());
    ov.prices.len()
}

// ---------- tỉ giá tự cập nhật ----------

/// Lần thử gần nhất (giây Unix): lỗi mạng thì ít nhất 5 phút sau mới thử lại.
static RATES_TRIED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const RATES_RETRY_SECS: u64 = 300;

/// Tuổi tỉ giá (giây); None = chưa có, hoặc của league khác.
pub fn rates_age(cache: &PriceCache, league: &str, now: u64) -> Option<u64> {
    let league = league.trim();
    if !league.is_empty() && cache.league != league {
        return None;
    }
    crate::config::parse_rfc3339(cache.ninja_at.get("Currency")?).map(|t| now.saturating_sub(t))
}

/// Tỉ giá cũ hơn 1 giờ thì lấy lại ở nền (đúng 1 lượt poe.ninja), xong phát `rates-changed`. Gọi bao nhiêu lần cũng được.
pub fn ensure_rates(app: &tauri::AppHandle) {
    use std::sync::atomic::Ordering;
    use tauri::{Emitter, Manager};
    let st = app.state::<crate::AppState>();
    let (accepted, league) = {
        let c = st.config.lock().unwrap();
        (c.disclosure_accepted_at.is_some(), c.market_league.clone().unwrap_or_default())
    };
    let Ok(path) = crate::prices_path(app) else { return };
    let now = now_secs();
    let fresh = rates_age(&load_cache(&path), &league, now).is_some_and(|a| a < NINJA_FRESH_SECS);
    let tried = RATES_TRIED.load(Ordering::Relaxed);
    if !accepted || fresh || now.saturating_sub(tried) < RATES_RETRY_SECS {
        return;
    }
    if RATES_TRIED.compare_exchange(tried, now, Ordering::Relaxed, Ordering::Relaxed).is_err() {
        return; // luồng khác vừa nhận việc
    }
    let (app, limiter) = (app.clone(), st.trade_limiter.clone());
    tauri::async_runtime::spawn_blocking(move || match refresh_rates(&path, &league, &limiter) {
        Ok(()) => {
            let _ = app.emit("rates-changed", ());
        }
        Err(e) => crate::log_line(&app, &format!("tự cập nhật tỉ giá lỗi: {e}")),
    });
}

/// Tỉ giá không cũ quá 1 giờ, chờ lấy lại nếu cần: dùng khi con số quy đổi sẽ được lưu.
pub fn fresh_rates(path: &Path, league: &str, limiter: &Mutex<Limiter>) -> Result<BTreeMap<String, f64>, String> {
    if rates_age(&load_cache(path), league, now_secs()).is_none_or(|a| a >= NINJA_FRESH_SECS) {
        refresh_rates(path, league, limiter)?;
    }
    Ok(load_cache(path).rates.into_iter().map(|(k, r)| (k, r.exalted)).collect())
}

pub fn refresh_rates(path: &Path, league: &str, limiter: &Mutex<Limiter>) -> Result<(), String> {
    let agent = agent()?;
    let league = resolve_league(&agent, league, limiter)?;
    let v = fetch_overview_blocking(&agent, &league, "Currency").map_err(|e| e.to_string())?;
    let _write = CACHE_WRITE.lock().unwrap_or_else(|p| p.into_inner());
    let mut cache = cache_for(path, &league);
    if apply_overview(&mut cache, "Currency", &v, &now_rfc3339()) == 0 {
        return Err("poe.ninja chưa có giá cho league này".into());
    }
    save_cache(path, &cache)
}

/// Ghi một phản hồi poe.ninja đã lấy sẵn vào bảng giá kho.
pub fn store_overview(path: &Path, league: &str, ty: &str, v: &Value) -> Result<(), String> {
    let _write = CACHE_WRITE.lock().unwrap_or_else(|p| p.into_inner());
    let mut cache = cache_for(path, league);
    if apply_overview(&mut cache, ty, v, &now_rfc3339()) == 0 {
        return Ok(());
    }
    save_cache(path, &cache)
}

const NINJA_FRESH_SECS: u64 = 60 * 60;
const MAX_NINJA_TYPES: usize = 4;

/// Lõi của mỗi lần bấm: poe.ninja trước, rồi dự phòng chợ GGG cho món còn thiếu.
pub fn refresh_with(inv: &Inventory, league: &str, cache: &mut PriceCache, f: &impl Fetch, now: u64) -> RefreshOutcome {
    let mut out = RefreshOutcome::default();
    let now_s = crate::config::format_rfc3339(now);
    let ids: Vec<String> = inv.currency.iter().filter_map(|c| price_id(&c.name)).map(str::to_owned).collect();

    // (a) type cần gọi
    let mut types: Vec<&'static str> = vec!["Currency"];
    for id in &ids {
        let t = type_for(id);
        if !types.contains(&t) {
            types.push(t);
        }
    }
    types.retain(|t| {
        !cache.ninja_at.get(*t).is_some_and(|a| is_fresh_for(a, now, NINJA_FRESH_SECS))
    });
    types.truncate(MAX_NINJA_TYPES);

    // (b) poe.ninja
    let mut ninja_note: Option<String> = None;
    let mut ok_types: Vec<&str> = Vec::new();
    for ty in &types {
        out.ninja_calls += 1;
        match f.ninja(league, ty) {
            Ok(v) => {
                out.ninja_lines += apply_overview(cache, ty, &v, &now_s);
                ok_types.push(ty);
                out.ninja_types.push((*ty).to_owned());
            }
            Err(NinjaErr::Busy(secs)) => {
                ninja_note = Some(format!("poe.ninja bận, thử lại sau {} phút", secs.div_ceil(60).max(1)));
                break;
            }
            Err(NinjaErr::Other(e)) => {
                ninja_note = Some(format!("poe.ninja lỗi: {e}"));
                break;
            }
        }
    }

    // (c) dự phòng GGG
    let mut missing: Vec<String> = Vec::new();
    for id in &ids {
        if id == "exalted" || missing.contains(id) {
            continue;
        }
        let from_ninja = cache.rates.get(id).is_some_and(|r| r.source == "ninja");
        if !from_ninja && on_trade(id) && !quote_fresh(id, cache, now) {
            missing.push(id.clone());
        }
    }
    // chưa hỏi lần nào trước (khoá ""), rồi lần hỏi cũ nhất; ổn định theo thứ tự kho
    let asked_at = |id: &String| cache.rates.get(id).map(|r| r.at.as_str()).or_else(|| cache.no_offer.get(id).map(String::as_str)).unwrap_or("");
    missing.sort_by(|a, b| asked_at(a).cmp(asked_at(b)));
    let total_missing = missing.len();
    let need_divine = !cache.rates.contains_key("divine") && !missing.iter().any(|w| w == "divine");
    missing.truncate(MAX_WANTS);
    if need_divine {
        if missing.len() >= MAX_WANTS {
            missing.pop();
        }
        missing.insert(0, "divine".to_owned());
    }
    let mut done = 0usize;
    let mut stop: Option<String> = None;
    for id in &missing {
        match f.exchange(league, id) {
            Ok(v) => {
                done += 1;
                apply_quote(cache, id, &v, &now_s);
            }
            Err(e) if done == 0 && ok_types.is_empty() => {
                out.error = Some(e);
                return out;
            }
            Err(e) => {
                stop = Some(format!("Dừng giữa chừng: {e}"));
                break;
            }
        }
    }
    out.queried = done;

    // (d)
    cache.rates.insert("exalted".to_owned(), Rate::trade(1.0, 0, now_s.clone()));
    let left = total_missing.saturating_sub(done);
    let ggg_note = match (stop, left) {
        (Some(s), _) => Some(s),
        (None, 0) => None,
        (None, n) => Some(format!("Còn {n} loại chưa cập nhật lần này — bấm lại sau ~15 giây")),
    };
    out.note = match (ninja_note, ggg_note) {
        (Some(a), Some(b)) => Some(format!("{a}; {b}")),
        (a, b) => a.or(b),
    };
    out
}

fn is_fresh_for(at: &str, now: u64, secs: u64) -> bool {
    crate::config::parse_rfc3339(at).is_some_and(|t| now.saturating_sub(t) < secs)
}

/// Số currency trong `wants` đã có giá sau lần lấy (để ghi log).
pub fn count_priced(view: &PriceView) -> usize {
    view.items.iter().filter(|i| i.unit_exalted.is_some()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimate_divine_example() {
        let r = [1.0, 60.0, 65.0, 70.0, 75.0, 75.0, 90.0, 95.0, 100.0, 100.0, 175.0, 200.0];
        assert_eq!(estimate(&r), Some(70.0));
        assert_eq!(estimate(&[]), None);
        assert_eq!(estimate(&[42.0]), Some(42.0));
    }

    #[test]
    fn parse_exchange_collects() {
        let v = json!({"result": {
            "a": {"listing": {"offers": [
                {"exchange": {"currency": "exalted", "amount": 99}, "item": {"currency": "regal", "amount": 100, "stock": 5}},
                {"exchange": {"currency": "chaos", "amount": 5}, "item": {"currency": "regal", "amount": 1}},
                {"exchange": {"currency": "exalted", "amount": 0}, "item": {"currency": "regal", "amount": 1}}
            ]}},
            "b": {"listing": {"offers": [
                {"exchange": {"currency": "exalted", "amount": 70}, "item": {"currency": "divine", "amount": 1}}
            ]}}
        }});
        let m = parse_exchange(&v);
        assert_eq!(m.len(), 2);
        assert_eq!(m["regal"], vec![0.99]);
        assert_eq!(m["divine"], vec![70.0]);
    }

    #[test]
    fn rfc3339_and_freshness() {
        let t = crate::config::parse_rfc3339("2026-12-13T10:00:00Z").unwrap();
        assert_eq!(crate::config::format_rfc3339(t), "2026-12-13T10:00:00Z");
        assert!(is_fresh("2026-12-13T10:00:00Z", t + 1799));
        assert!(!is_fresh("2026-12-13T10:00:00Z", t + 1800));
        assert!(!is_fresh("bad", t));
    }

    #[test]
    fn rates_age_needs_same_league() {
        let mut c = PriceCache { league: "A".into(), ..Default::default() };
        assert_eq!(rates_age(&c, "", 100), None);
        c.ninja_at.insert("Currency".into(), crate::config::format_rfc3339(1_800_000_000));
        assert_eq!(rates_age(&c, "", 1_800_000_090), Some(90));
        assert_eq!(rates_age(&c, "A", 1_800_000_090), Some(90));
        assert_eq!(rates_age(&c, "B", 1_800_000_090), None);
    }

    #[test]
    fn quote_from_cache_view() {
        let mut cache = PriceCache::default();
        cache.rates.insert("divine".into(), Rate::trade(70.0, 5, "2026-12-13T10:00:00Z".into()));
        let q = quote_from("divine", " Divine Orb ", &cache, true);
        assert_eq!((q.unit_exalted, q.divine_exalted, q.samples), (Some(70.0), Some(70.0), 5));
        assert_eq!(q.name, "Divine Orb");
        let none = quote_from("chaos", "Chaos Orb", &cache, false);
        assert_eq!(none.unit_exalted, None);
        let err = currency_quote_blocking("nope nope", false, "", std::path::Path::new("x.json"), &Mutex::new(Limiter::default()));
        assert_eq!(err.unwrap_err(), "Không có trên chợ đổi");
    }

    // ---------- refresh_with ----------

    use std::cell::{Cell, RefCell};

    struct Fake {
        ninja: Result<Value, NinjaErr>,
        offers: usize,
        ninja_calls: Cell<usize>,
        asked: RefCell<Vec<String>>,
    }

    impl Fake {
        fn new(ninja: Result<Value, NinjaErr>) -> Fake {
            Fake { ninja, offers: 3, ninja_calls: Cell::new(0), asked: RefCell::new(Vec::new()) }
        }
    }

    impl Fetch for Fake {
        fn ninja(&self, _: &str, _: &str) -> Result<Value, NinjaErr> {
            self.ninja_calls.set(self.ninja_calls.get() + 1);
            self.ninja.clone()
        }
        fn exchange(&self, _: &str, id: &str) -> Result<Value, String> {
            self.asked.borrow_mut().push(id.to_owned());
            let offer = json!({"exchange": {"currency": "exalted", "amount": 50}, "item": {"currency": id, "amount": 100, "stock": 5}});
            Ok(json!({"result": {"a": {"listing": {"offers": vec![offer; self.offers]}}}}))
        }
    }

    /// Tin thật trên chợ 25/12/2026 cho Greater Regal Orb: app từng báo 5555 Ex.
    #[test]
    fn bait_offers_give_no_price() {
        assert_eq!(estimate_offers(&[5.0, 10.0, 10.0, 165.0, 5000.0, 5555.0, 5555.0, 99_999_999.0]), None);
        assert_eq!(estimate_offers(&[]), None);
        assert_eq!(estimate_offers(&[42.0, 42.0]), None);
        assert_eq!(estimate_offers(&[1.0, 60.0, 65.0, 70.0, 75.0, 75.0, 90.0, 95.0, 100.0, 100.0, 175.0, 200.0]), Some(70.0));
    }

    #[test]
    fn quote_prefers_ninja() {
        let f = Fake::new(Ok(sample()));
        let mut cache = PriceCache::default();
        let q = quote_with("chaos", "Chaos Orb", false, "L", &mut cache, &f, NOW).unwrap();
        assert_eq!((q.source.as_deref(), q.from_cache), (Some("ninja"), false));
        assert!(f.asked.borrow().is_empty());
        // trong 1 giờ không gọi lại, bấm Cập nhật giá thì gọi
        assert!(quote_with("chaos", "Chaos Orb", false, "L", &mut cache, &f, NOW + 3000).unwrap().from_cache);
        assert_eq!(f.ninja_calls.get(), 1);
        quote_with("chaos", "Chaos Orb", true, "L", &mut cache, &f, NOW + 3000).unwrap();
        assert_eq!((f.ninja_calls.get(), f.asked.borrow().len()), (2, 0));
        // poe.ninja bận: giữ giá cũ, không hỏi chợ; người dùng tự bấm thì báo lỗi
        let busy = Fake::new(Err(NinjaErr::Busy(300)));
        let old = quote_with("chaos", "Chaos Orb", false, "L", &mut cache, &busy, NOW + 9000).unwrap();
        assert_eq!((old.source.as_deref(), old.from_cache), (Some("ninja"), true));
        assert!(quote_with("chaos", "Chaos Orb", true, "L", &mut cache, &busy, NOW + 9000).is_err());
        assert!(busy.asked.borrow().is_empty());
    }

    #[test]
    fn delisted_by_ninja_is_dropped() {
        let mut cache = PriceCache::default();
        let old = Rate { source: "ninja".into(), ..Rate::trade(9.0, 0, crate::config::format_rfc3339(NOW)) };
        for id in ["aug", "essence-of-battle"] {
            cache.rates.insert(id.into(), old.clone());
        }
        apply_overview(&mut cache, "Currency", &sample(), "x");
        assert!(!cache.rates.contains_key("aug") && cache.rates.contains_key("essence-of-battle") && cache.rates.contains_key("chaos"));
        // phản hồi rỗng thì không xoá gì
        apply_overview(&mut cache, "Currency", &json!({}), "y");
        assert!(cache.rates.contains_key("chaos"));
    }

    #[test]
    fn unknown_id_survives_currency_refresh() {
        let mut cache = PriceCache::default();
        let v = json!({"core":{"primary":"divine","rates":{"exalted":300.0}},"items":[],"lines":[{"id":"mon-moi","primaryValue":2.0}]});
        apply_overview(&mut cache, "Idols", &v, "x");
        apply_overview(&mut cache, "Currency", &sample(), "x");
        assert_eq!(cache.rates["mon-moi"].exalted, 600.0);
    }

    /// Món trang chợ không có: chỉ lấy poe.ninja, không hỏi chợ bằng id lạ.
    #[test]
    fn ninja_only_item_never_asks_trade() {
        let id = price_id("Soul Core of Vizoma").unwrap();
        let v = json!({"core":{"primary":"divine","rates":{"exalted":300.0}},"items":[],"lines":[{"id":id,"primaryValue":0.5}]});
        let f = Fake::new(Ok(v));
        let q = quote_with(id, "Soul Core of Vizoma", false, "L", &mut PriceCache::default(), &f, NOW).unwrap();
        assert_eq!((q.source.as_deref(), q.unit_exalted), (Some("ninja"), Some(150.0)));
        let none = Fake::new(Ok(sample()));
        assert_eq!(quote_with(id, "Soul Core of Vizoma", false, "L", &mut PriceCache::default(), &none, NOW).unwrap().unit_exalted, None);
        refresh_with(&inv(&["Soul Core of Vizoma"]), "L", &mut PriceCache::default(), &none, NOW);
        assert!(f.asked.borrow().is_empty() && !none.asked.borrow().contains(&id.to_owned()));
    }

    #[test]
    fn quote_falls_back_to_offers() {
        let f = Fake::new(Ok(sample()));
        let mut cache = PriceCache::default();
        let q = quote_with("aug", "Orb of Augmentation", false, "L", &mut cache, &f, NOW).unwrap();
        assert_eq!((q.source.as_deref(), q.unit_exalted, q.samples), (Some("trade"), Some(0.5), 3));
        // chợ còn 1 tin: bỏ giá cũ, không đoán, 30 phút sau mới hỏi lại
        let few = Fake { offers: 1, ..Fake::new(Ok(sample())) };
        let q = quote_with("aug", "Orb of Augmentation", true, "L", &mut cache, &few, NOW + 60).unwrap();
        assert_eq!(q.unit_exalted, None);
        assert!(quote_with("aug", "Orb of Augmentation", false, "L", &mut cache, &few, NOW + 120).unwrap().from_cache);
        assert_eq!(few.asked.borrow().len(), 1);
    }

    #[test]
    fn old_cache_drops_offer_prices() {
        let p = std::env::temp_dir().join(format!("vpoe2-prices-{}.json", std::process::id()));
        std::fs::write(
            &p,
            r#"{"league":"L","rates":{"greater-regal-orb":{"exalted":5555.0,"samples":8,"at":"2026-12-25T00:00:00Z"},
                "chaos":{"exalted":12.5,"samples":0,"at":"2026-12-25T00:00:00Z","source":"ninja"}},"ninja_at":{"Currency":"2026-12-25T00:00:00Z"}}"#,
        )
        .unwrap();
        let c = load_cache(&p);
        assert!(!c.rates.contains_key("greater-regal-orb") && c.rates.contains_key("chaos") && c.ninja_at.is_empty());
        save_cache(&p, &PriceCache { ninja_at: BTreeMap::from([("Currency".into(), "x".into())]), ..c }).unwrap();
        assert_eq!(load_cache(&p).ninja_at.len(), 1);
        let _ = std::fs::remove_file(&p);
    }

    fn sample() -> Value {
        serde_json::from_str(include_str!("../data/ninja-sample.json")).unwrap()
    }

    fn inv(names: &[&str]) -> Inventory {
        let mut i = Inventory::default();
        for n in names {
            i.currency.push(advisor_core::CurrencyEntry { name: (*n).to_owned(), count: 3, ..Default::default() });
        }
        i
    }

    const NOW: u64 = 1_800_000_000;

    #[test]
    fn ninja_covers_all() {
        let f = Fake::new(Ok(sample()));
        let mut cache = PriceCache::default();
        let out = refresh_with(&inv(&["Chaos Orb", "Orb of Alchemy", "Divine Orb"]), "L", &mut cache, &f, NOW);
        assert!(f.asked.borrow().is_empty());
        assert_eq!((out.queried, out.ninja_calls, out.error.is_none()), (0, 1, true));
        assert_eq!(out.ninja_types, vec!["Currency"]);
        assert!(out.ninja_lines >= 6);
        let d = &cache.rates["divine"];
        assert_eq!((d.source.as_str(), (d.exalted - 145.3).abs() < 1e-9), ("ninja", true));
        assert_eq!(cache.rates["exalted"].exalted, 1.0);
        assert!(cache.ninja_at.contains_key("Currency"));
        let v = view(&inv(&["Chaos Orb"]), &cache);
        assert_eq!(v.items[0].source.as_deref(), Some("ninja"));
        assert!(v.ninja_at.is_some());
    }

    #[test]
    fn ninja_missing_two_falls_back() {
        let f = Fake::new(Ok(sample()));
        let mut cache = PriceCache::default();
        let out = refresh_with(&inv(&["Chaos Orb", "Orb of Augmentation", "Orb of Transmutation"]), "L", &mut cache, &f, NOW);
        assert_eq!(f.asked.borrow().len(), 2);
        assert_eq!(out.queried, 2);
        assert_eq!(cache.rates["aug"].source, "trade");
    }

    #[test]
    fn ninja_busy_falls_back() {
        let f = Fake::new(Err(NinjaErr::Busy(300)));
        let mut cache = PriceCache::default();
        let out = refresh_with(&inv(&["Chaos Orb"]), "L", &mut cache, &f, NOW);
        assert!(out.note.unwrap().contains("poe.ninja bận, thử lại sau 5 phút"));
        assert_eq!(f.ninja_calls.get(), 1);
        let asked = f.asked.borrow();
        assert!(asked.contains(&"chaos".to_owned()) && asked.contains(&"divine".to_owned()));
    }

    #[test]
    fn fresh_type_not_refetched() {
        let f = Fake::new(Ok(sample()));
        let mut cache = PriceCache::default();
        let items = inv(&["Chaos Orb"]);
        refresh_with(&items, "L", &mut cache, &f, NOW);
        let out = refresh_with(&items, "L", &mut cache, &f, NOW + 600);
        assert_eq!((f.ninja_calls.get(), out.ninja_calls, out.queried), (1, 0, 0));
        refresh_with(&items, "L", &mut cache, &f, NOW + 3700);
        assert_eq!(f.ninja_calls.get(), 2);
    }

    #[test]
    fn old_cache_without_source() {
        let c: PriceCache = serde_json::from_str(
            r#"{"league":"L","rates":{"divine":{"exalted":70.0,"samples":5,"at":"2026-12-13T10:00:00Z"}}}"#,
        )
        .unwrap();
        assert_eq!(c.rates["divine"].source, "trade");
        assert!(c.ninja_at.is_empty());
        assert_eq!(quote_from("divine", "Divine Orb", &c, true).source.as_deref(), Some("trade"));
    }

    /// Gọi thật poe.ninja. Chạy tay: `cargo test -p poe2-overlay prices::tests::live_quote -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_quote() {
        let agent = agent().unwrap();
        let (f, mut cache) = (RealFetch { agent: &agent }, PriceCache::default());
        for (id, name) in [("greater-regal-orb", "Greater Regal Orb"), ("perfect-regal-orb", "Perfect Regal Orb"), ("divine", "Divine Orb"), ("regal-shard", "Regal Shard"),
            ("sovereign-iron", "Sovereign Iron"), ("bat-idol", "Bat Idol"), ("soul-core-of-vizoma", "Soul Core of Vizoma")] {
            let q = quote_with(id, name, false, "Conquerors of Wraeclast", &mut cache, &f, now_secs()).unwrap();
            eprintln!("{name}: {:?} Ex, 1 Divine = {:.1} viên, thin={}, {:?}", q.unit_exalted, q.divine_exalted.unwrap() / q.unit_exalted.unwrap(), q.thin, q.source);
            assert_eq!(q.source.as_deref(), Some("ninja"));
        }
    }

    #[test]
    fn catalog_lookup() {
        assert_eq!(id_for_name("exalted orb"), Some("exalted"));
        assert_eq!(id_for_name("Divine Orb"), Some("divine"));
        assert_eq!(id_for_name("nope nope"), None);
    }
}
