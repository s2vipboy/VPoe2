//! T5: tìm đồ nâng cấp cho build (spec 12). Trọng số + chấm điểm do chính PoB2 tính (RPC của daemon pob2),
//! overlay chỉ dựng query trade2 (1 search + ≤1 fetch mỗi lần bấm, qua `Limiter`).

use crate::check::{pob2_err, SLOT};
use crate::prices::{load_cache, PriceCache};
use crate::trade::{agent, finish, known_league, now_secs, resolve_league, stat_text, wait_turn, Limiter, API, MAX_WAIT, SITE};
use crate::market::encode_segment;
use crate::pob2svc;
use pob2_client::Pob2;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

// ---------- kiểu dữ liệu ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightRow {
    pub id: String,
    pub text: String,
    pub weight: f64,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeDraft {
    pub slot: String,
    pub stat: String,
    pub ehp_weight: f64,
    pub equipped_item: Option<String>,
    pub category: Option<String>,
    pub rarity: Option<String>,
    pub min_weight: f64,
    pub weights: Vec<WeightRow>,
    /// Nhánh `filters` (type/misc) do PoB2 sinh, giữ nguyên khi dựng query.
    pub extra: Value,
    /// Tìm trong app (khách, không đăng nhập): số mod tối thiểu phải có trong nhóm `count`. 0 → mặc định 2.
    #[serde(default)]
    pub count_min: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeListing {
    pub name: String,
    pub amount: f64,
    pub currency: String,
    pub ilvl: Option<u32>,
    pub indexed: Option<String>,
    /// None = chưa chấm (lỗi chấm hoặc không có daemon).
    pub valid: Option<bool>,
    pub reason: Option<String>,
    pub score_delta: Option<f64>,
    pub dps_pct: Option<f64>,
    pub ehp_pct: Option<f64>,
    pub price_ex: Option<f64>,
    /// scoreDelta / giá quy Exalted.
    pub ratio: Option<f64>,
    /// Text món đã dựng (đưa cho PoB2); UI hiện khi rê chuột.
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeResult {
    pub cached: bool,
    pub slot: String,
    pub stat: String,
    pub league: String,
    pub search_id: String,
    pub url: String,
    pub total: u64,
    pub evaluated: usize,
    pub warning: Option<String>,
    pub listings: Vec<UpgradeListing>,
}

// ---------- RPC tới daemon pob2 ----------

/// Envelope `{ok:true,result}` → result; `{ok:false,code,error}` → "[code] error".
pub fn parse_envelope(v: &Value) -> Result<Value, String> {
    if v.get("ok").and_then(Value::as_bool) == Some(true) {
        return Ok(v.get("result").cloned().unwrap_or(Value::Null));
    }
    let code = v.get("code").and_then(Value::as_str).unwrap_or("UNKNOWN");
    let err = v.get("error").and_then(Value::as_str).unwrap_or("phản hồi daemon không hợp lệ");
    Err(format!("[{code}] {err}"))
}

/// Gọi `rpc` của daemon pob2 trên slot `SLOT`. Token chỉ nằm trong header, không log, không trả ra ngoài.
pub fn rpc(pob: &Pob2, method: &str, params: Value) -> Result<Value, String> {
    let st = pob.run(&["status"], Duration::from_secs(20)).map_err(pob2_err)?;
    let state_file = st
        .get("stateFile")
        .and_then(Value::as_str)
        .ok_or("pob2 status không có stateFile")?;
    let text = std::fs::read_to_string(state_file).map_err(|e| format!("không đọc được state của daemon pob2: {e}"))?;
    let state: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("state daemon pob2 hỏng: {e}"))?;
    let port = state.get("port").and_then(Value::as_u64).ok_or("state daemon pob2 thiếu port")?;
    let token = state.get("token").and_then(Value::as_str).ok_or("state daemon pob2 thiếu token")?;
    let body = json!({ "method": "rpc", "params": { "target": SLOT, "method": method, "params": params } });
    let ag = ureq::AgentBuilder::new().timeout(Duration::from_secs(150)).build();
    let res = ag
        .post(&format!("http://127.0.0.1:{port}/rpc"))
        .set("X-PoB2-Token", token)
        .send_json(body);
    let v = match res {
        Ok(r) => r.into_json::<Value>().map_err(|e| format!("phản hồi daemon pob2 không đọc được: {e}"))?,
        Err(ureq::Error::Status(code, r)) => r
            .into_json::<Value>()
            .map_err(|_| format!("daemon pob2 trả lỗi HTTP {code}"))?,
        Err(e) => return Err(format!("không gọi được daemon pob2: {e}")),
    };
    parse_envelope(&v)
}

fn friendly_rpc_error(e: String) -> String {
    if e.contains("strfind") || e.contains("got table") {
        "pob2 0.2.0 có lỗi ở trade_generate_query — vào Cài đặt › Sửa lỗi › Vá pob2".to_owned()
    } else {
        e
    }
}

// ---------- nháp trọng số ----------

fn opt_at(v: &Value, ptr: &str) -> Option<String> {
    v.pointer(ptr).and_then(Value::as_str).map(str::to_owned)
}

/// Kết quả `trade_generate_query` → nháp. `queryJson` là chuỗi hoặc object; có bọc `query` hay không đều được.
pub fn draft_from_generated(slot: &str, v: &Value) -> Result<UpgradeDraft, String> {
    let qj = v.get("queryJson").ok_or("PoB2 không trả queryJson")?;
    let parsed: Value = match qj {
        Value::String(s) => serde_json::from_str(s).map_err(|e| format!("queryJson hỏng: {e}"))?,
        other => other.clone(),
    };
    let q = match parsed.get("query") {
        Some(inner) if inner.is_object() => inner.clone(),
        _ => parsed,
    };
    let group = q
        .get("stats")
        .and_then(Value::as_array)
        .and_then(|a| a.iter().find(|g| g.get("type").and_then(Value::as_str) == Some("weight")))
        .ok_or("PoB2 không trả nhóm trọng số cho ô này")?;
    let min_weight = group.pointer("/value/min").and_then(Value::as_f64).unwrap_or(0.0);
    let weights = group
        .get("filters")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|f| {
                    let id = f.get("id")?.as_str()?.to_owned();
                    let weight = f.pointer("/value/weight").and_then(Value::as_f64)?;
                    let text = stat_text(&id).map_or_else(|| id.clone(), str::to_owned);
                    Some(WeightRow { id, text, weight, enabled: true })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let extra = match q.get("filters") {
        Some(f) if f.is_object() => f.clone(),
        _ => json!({}),
    };
    Ok(UpgradeDraft {
        slot: slot.to_owned(),
        stat: v.get("stat").and_then(Value::as_str).unwrap_or("FullDPS").to_owned(),
        ehp_weight: v.get("ehpWeight").and_then(Value::as_f64).unwrap_or(0.5),
        equipped_item: opt_at(v, "/equippedItem"),
        category: opt_at(&extra, "/type_filters/filters/category/option"),
        rarity: opt_at(&extra, "/type_filters/filters/rarity/option"),
        min_weight,
        weights,
        extra,
        count_min: 0,
    })
}

/// Body search trade2 từ nháp. `budget` (Exalted) tuỳ chọn; `instant` → status `securable`.
/// Số mod tối đa trong nhóm `count` khi tìm không đăng nhập (đo 14/12: 6 mod qua; nhóm `weight` luôn bị từ chối
/// "Query is too complex … Logging in will increase this limit" kể cả 2 mod).
pub const GUEST_COUNT_MAX: usize = 6;

/// Query cho nút "Tìm trên chợ" trong app (khách): nhóm `count` gồm tối đa 6 dòng đang bật đầu tiên (PoB2 đã sắp theo
/// đóng góp giảm dần), cần ít nhất `count_min` dòng; sắp theo giá tăng dần. PoB2 chấm lại 10 tin đầu.
pub fn search_query_from_upgrade(d: &UpgradeDraft, budget: Option<f64>, instant: bool, max_level: Option<u32>) -> Value {
    let mut q = query_from_upgrade(d, budget, instant, max_level);
    let filters: Vec<Value> =
        d.weights.iter().filter(|w| w.enabled).take(GUEST_COUNT_MAX).map(|w| json!({ "id": w.id })).collect();
    let need = if d.count_min == 0 { 2 } else { d.count_min as usize };
    let need = need.clamp(1, filters.len().max(1));
    q["query"]["stats"] = json!([{ "type": "count", "value": { "min": need }, "filters": filters }]);
    q["sort"] = json!({ "price": "asc" });
    // PoB2 sinh `mirrored: false` (bool); trade2 dạng chuẩn là `{option:"false"}`.
    if let Some(m) = q["query"]["filters"].pointer_mut("/misc_filters/filters/mirrored") {
        if m.is_boolean() {
            *m = json!({ "option": m.as_bool().unwrap_or(false).to_string() });
        }
    }
    q
}

/// Đặt `extra[group].filters[key] = v`, tạo/thay các tầng không phải object.
fn set_filter(extra: &mut Value, group: &str, key: &str, v: Value) {
    let g = extra.as_object_mut().expect("object").entry(group).or_insert_with(|| json!({}));
    if !g.is_object() {
        *g = json!({});
    }
    let inner = g.as_object_mut().expect("object").entry("filters").or_insert_with(|| json!({}));
    if !inner.is_object() {
        *inner = json!({});
    }
    inner[key] = v;
}

/// Query trọng số đầy đủ (giống PoB2) — chỉ dùng cho link "Mở trên chợ" (trang chợ cần đăng nhập mới chạy được).
pub fn query_from_upgrade(d: &UpgradeDraft, budget: Option<f64>, instant: bool, max_level: Option<u32>) -> Value {
    let filters: Vec<Value> = d
        .weights
        .iter()
        .filter(|w| w.enabled)
        .map(|w| json!({ "id": w.id, "value": { "weight": w.weight } }))
        .collect();
    let mut extra = if d.extra.is_object() { d.extra.clone() } else { json!({}) };
    if let Some(b) = budget.filter(|b| *b > 0.0) {
        set_filter(&mut extra, "trade_filters", "price", json!({ "option": "exalted", "max": b }));
    }
    if let Some(n) = max_level {
        set_filter(&mut extra, "req_filters", "lvl", json!({ "max": n }));
    }
    let status = if instant { "securable" } else { "available" };
    json!({
        "query": {
            "status": { "option": status },
            "stats": [{ "type": "weight", "value": { "min": d.min_weight }, "filters": filters }],
            "filters": extra,
        },
        "sort": { "statgroup.0": "desc" },
    })
}

// ---------- text món từ listing ----------

/// `[A|B]` → `B`, `[A]` → `A` (markup của trade2).
fn strip_markup(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        let Some(j) = rest[i..].find(']') else { break };
        out.push_str(&rest[..i]);
        let inner = &rest[i + 1..i + j];
        out.push_str(inner.rsplit('|').next().unwrap_or(inner));
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out
}

fn mod_lines(item: &Value, key: &str, tag: &str) -> Vec<String> {
    item.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                // PoE2 1.0 trade2: mỗi mod là object `{description, domain, hash, mods}`; bản cũ là chuỗi.
                .filter_map(|m| m.as_str().or_else(|| m.get("description").and_then(Value::as_str)))
                .flat_map(|m| m.split('\n').map(str::to_owned).collect::<Vec<_>>())
                .map(|m| format!("{}{tag}", strip_markup(&m)))
                .collect()
        })
        .unwrap_or_default()
}

/// Dựng text dạng copy trong game từ `item` của trade2 để đưa cho `trade_eval_items`.
pub fn listing_item_text(item: &Value) -> String {
    let s = |k: &str| item.get(k).and_then(Value::as_str).unwrap_or("").trim().to_owned();
    let rarity = match item.get("rarity").and_then(Value::as_str) {
        Some(r) if !r.is_empty() => r.to_owned(),
        _ => match item.get("frameType").and_then(Value::as_u64) {
            Some(0) => "Normal",
            Some(1) => "Magic",
            Some(3) => "Unique",
            _ => "Rare",
        }
        .to_owned(),
    };
    let mut head = vec![format!("Rarity: {rarity}")];
    for n in [s("name"), s("typeLine")] {
        if !n.is_empty() {
            head.push(n);
        }
    }
    let mut sections: Vec<Vec<String>> = vec![head];
    if let Some(l) = item.get("ilvl").and_then(Value::as_u64) {
        sections.push(vec![format!("Item Level: {l}")]);
    }
    let mut base = mod_lines(item, "implicitMods", " (implicit)");
    base.extend(mod_lines(item, "runeMods", " (rune)"));
    base.extend(mod_lines(item, "enchantMods", " (enchant)"));
    sections.push(base);
    let mut explicit = mod_lines(item, "explicitMods", "");
    for k in ["fracturedMods", "desecratedMods", "craftedMods"] {
        explicit.extend(mod_lines(item, k, ""));
    }
    sections.push(explicit);
    if item.get("corrupted").and_then(Value::as_bool) == Some(true) {
        sections.push(vec!["Corrupted".to_owned()]);
    }
    sections
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(|s| s.join("\n"))
        .collect::<Vec<_>>()
        .join("\n--------\n")
}

// ---------- chấm điểm ----------

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Eval {
    pub valid: bool,
    reason: Option<String>,
    score: Option<f64>,
    pub dps: Option<f64>,
    pub ehp: Option<f64>,
}

/// `trade_eval_items` → kết quả theo thứ tự `n` món (id = chỉ số).
pub(crate) fn parse_eval(v: &Value, n: usize) -> Vec<Option<Eval>> {
    let mut out = vec![None; n];
    for r in v.get("results").and_then(Value::as_array).into_iter().flatten() {
        let idx = match r.get("id") {
            Some(Value::String(s)) => s.parse::<usize>().ok(),
            Some(Value::Number(x)) => x.as_u64().map(|x| x as usize),
            _ => None,
        };
        let Some(i) = idx.filter(|i| *i < n) else { continue };
        let f = |k: &str| r.get(k).and_then(Value::as_f64);
        out[i] = Some(Eval {
            valid: r.get("valid").and_then(Value::as_bool).unwrap_or(false),
            reason: r.get("reason").and_then(Value::as_str).map(str::to_owned),
            score: f("scoreDelta"),
            dps: f("dpsPct"),
            ehp: f("ehpPct"),
        });
    }
    out
}

fn price_in_exalted(cache: &PriceCache, amount: f64, currency: &str) -> Option<f64> {
    let unit = if currency == "exalted" { Some(1.0) } else { cache.rates.get(currency).map(|r| r.exalted) };
    unit.filter(|u| *u > 0.0).map(|u| u * amount)
}

fn evaluate(build_dir: &Path, slot: &str, texts: &[String]) -> Result<Vec<Option<Eval>>, String> {
    let items: Vec<Value> = texts.iter().enumerate().map(|(i, t)| json!({ "id": i.to_string(), "itemText": t })).collect();
    let v = pob2svc::with_build(build_dir, SLOT, |pob, _| {
        rpc(pob, "trade_eval_items", json!({ "slotName": slot, "items": items }))
    })?;
    Ok(parse_eval(&v, texts.len()))
}

// ---------- lệnh chính ----------

pub fn upgrade_slots_blocking(build_dir: &Path) -> Result<Vec<String>, String> {
    let v = pob2svc::with_build(build_dir, SLOT, |pob, _| {
        pob.run(&["items", "--target", SLOT], Duration::from_secs(30)).map_err(pob2_err)
    })?;
    Ok(v.get("slots")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter(|s| {
                    s.get("shown").and_then(Value::as_bool).unwrap_or(true)
                        && !s.get("isFlask").and_then(Value::as_bool).unwrap_or(false)
                        && !s.get("inactive").and_then(Value::as_bool).unwrap_or(false)
                        && s.get("selItemId").and_then(Value::as_u64).unwrap_or(0) > 0
                })
                .filter_map(|s| s.get("name").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default())
}

pub fn upgrade_draft_blocking(build_dir: &Path, slot: &str) -> Result<UpgradeDraft, String> {
    let v = pob2svc::with_build(build_dir, SLOT, |pob, _| rpc(pob, "trade_generate_query", json!({ "slotName": slot })))
        .map_err(friendly_rpc_error)?;
    draft_from_generated(slot, &v)
}

const CACHE_TTL: u64 = 180;
const CACHE_MAX: usize = 20;
type CacheList = Vec<(String, u64, UpgradeResult)>;
static CACHE: Mutex<CacheList> = Mutex::new(Vec::new());

fn cache_key(league: &str, body: &Value) -> String {
    format!("{league}\n{}", serde_json::to_string(body).unwrap_or_default())
}

fn cache_get(key: &str) -> Option<UpgradeResult> {
    let list = CACHE.lock().unwrap_or_else(|p| p.into_inner());
    let now = now_secs();
    list.iter().find(|(k, at, _)| k == key && now.saturating_sub(*at) < CACHE_TTL).map(|(_, _, r)| {
        let mut r = r.clone();
        r.cached = true;
        r
    })
}

fn cache_put(key: String, r: UpgradeResult) {
    let mut list = CACHE.lock().unwrap_or_else(|p| p.into_inner());
    let now = now_secs();
    list.retain(|(k, at, _)| *k != key && now.saturating_sub(*at) < CACHE_TTL);
    list.push((key, now, r));
    while list.len() > CACHE_MAX {
        list.remove(0);
    }
}

/// Đúng 1 search + (nếu có kết quả) 1 fetch ≤10 tin; chấm điểm chạy cục bộ trong pob2 (không gọi chợ).
#[allow(clippy::too_many_arguments)]
pub fn upgrade_search_blocking(
    build_dir: &Path,
    draft: &UpgradeDraft,
    budget: Option<f64>,
    instant: bool,
    max_level: Option<u32>,
    configured_league: &str,
    prices_path: &Path,
    limiter: &Mutex<Limiter>,
) -> Result<UpgradeResult, String> {
    if !draft.weights.iter().any(|w| w.enabled) {
        return Err("Chưa bật dòng trọng số nào".into());
    }
    let body = search_query_from_upgrade(draft, budget, instant, max_level);
    if let Some(l) = known_league(configured_league) {
        if let Some(r) = cache_get(&cache_key(&l, &body)) {
            return Ok(r);
        }
    }
    wait_turn(limiter, MAX_WAIT)?;
    let ag = agent()?;
    let league = resolve_league(&ag, configured_league, limiter)?;
    let key = cache_key(&league, &body);
    if let Some(r) = cache_get(&key) {
        return Ok(r);
    }
    wait_turn(limiter, MAX_WAIT)?;
    let seg = encode_segment(&league);
    let res = ag.post(&format!("{API}/search/poe2/{seg}")).set("Accept", "application/json").send_json(body);
    let v = finish(res, limiter)?;
    let search_id = v.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
    let total = v.get("total").and_then(Value::as_u64).unwrap_or(0);
    let hashes: Vec<&str> = v
        .get("result")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).take(10).collect())
        .unwrap_or_default();
    let mut rows: Vec<Value> = Vec::new();
    if !hashes.is_empty() && !search_id.is_empty() {
        let url = format!("{API}/fetch/{}?query={}&realm=poe2", hashes.join(","), encode_segment(&search_id));
        wait_turn(limiter, MAX_WAIT)?;
        let fv = finish(ag.get(&url).set("Accept", "application/json").call(), limiter)?;
        rows = fv.get("result").and_then(Value::as_array).cloned().unwrap_or_default();
    }
    let prices = load_cache(prices_path);
    let mut listings = Vec::new();
    let mut texts = Vec::new();
    for r in &rows {
        let Some(price) = r.pointer("/listing/price") else { continue };
        let (Some(amount), Some(currency)) = (
            price.get("amount").and_then(Value::as_f64),
            price.get("currency").and_then(Value::as_str),
        ) else {
            continue;
        };
        let item = r.get("item").cloned().unwrap_or(Value::Null);
        let s = |k: &str| item.get(k).and_then(Value::as_str).unwrap_or("").trim().to_owned();
        let name = [s("name"), s("typeLine")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
        let text = listing_item_text(&item);
        texts.push(text.clone());
        listings.push(UpgradeListing {
            text,
            name,
            amount,
            currency: currency.to_owned(),
            ilvl: item.get("ilvl").and_then(Value::as_u64).map(|n| n as u32),
            indexed: r.pointer("/listing/indexed").and_then(Value::as_str).map(str::to_owned),
            valid: None,
            reason: None,
            score_delta: None,
            dps_pct: None,
            ehp_pct: None,
            price_ex: price_in_exalted(&prices, amount, currency),
            ratio: None,
        });
    }
    let mut warning = None;
    let mut evaluated = 0;
    if !listings.is_empty() {
        match evaluate(build_dir, &draft.slot, &texts) {
            Ok(evals) => {
                for (l, e) in listings.iter_mut().zip(evals) {
                    let Some(e) = e else { continue };
                    l.valid = Some(e.valid);
                    l.reason = e.reason;
                    l.score_delta = e.score;
                    l.dps_pct = e.dps;
                    l.ehp_pct = e.ehp;
                    l.ratio = match (e.score, l.price_ex) {
                        (Some(s), Some(p)) if p > 0.0 => Some(s / p),
                        _ => None,
                    };
                    if e.valid && e.score.is_some() {
                        evaluated += 1;
                    }
                }
            }
            Err(e) => warning = Some(format!("Không chấm điểm được bằng pob2: {e}")),
        }
    }
    let result = UpgradeResult {
        cached: false,
        slot: draft.slot.clone(),
        stat: draft.stat.clone(),
        url: format!("{SITE}/search/poe2/{seg}/{}", encode_segment(&search_id)),
        league,
        search_id,
        total,
        evaluated,
        warning,
        listings,
    };
    cache_put(key, result.clone());
    Ok(result)
}

// ---------- vá pob2 ----------

const PATCH_ANCHOR: &str = "\tlocal query_tbl = captured_json and dkjson.decode(captured_json) or nil";
const PATCH_CHECK: &str = "type(captured_json) == \"table\"";

/// Chèn dòng vá trước dòng mốc. Trả "đã vá" / "đã có" / "không thấy dòng cần vá".
pub fn patch_kernel_file(path: &Path) -> Result<&'static str, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("không đọc được {}: {e}", path.display()))?;
    if text.contains(PATCH_CHECK) {
        return Ok("đã có");
    }
    let Some(pos) = text.find(PATCH_ANCHOR) else {
        return Ok("không thấy dòng cần vá");
    };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let ins = format!(
        "\t-- poe2adv patch: upstream PoB2 now passes a table to requesterCallback{eol}\tif {PATCH_CHECK} then captured_json = dkjson.encode(captured_json) end{eol}"
    );
    let mut bak = path.as_os_str().to_owned();
    bak.push(".bak");
    std::fs::copy(path, &bak).map_err(|e| format!("không lưu được bản .bak: {e}"))?;
    let mut out = String::with_capacity(text.len() + ins.len());
    out.push_str(&text[..pos]);
    out.push_str(&ins);
    out.push_str(&text[pos..]);
    std::fs::write(path, out).map_err(|e| format!("không ghi được {}: {e}", path.display()))?;
    Ok("đã vá")
}

/// Tìm `trade_kernel.lua` cạnh pob2.exe, vá, rồi `pob2 stop` + reset build đã nạp để daemon nạp lại.
pub fn patch_pob2_kernel() -> Result<String, String> {
    let pob = pob2svc::locate()?;
    let dir = pob.exe().parent().ok_or("không xác định được thư mục pob2")?;
    let file = dir.join("assets").join("ssot").join("lua").join("trade_kernel.lua");
    if !file.is_file() {
        return Err(format!("không thấy {}", file.display()));
    }
    let r = patch_kernel_file(&file)?;
    if r != "đã vá" {
        return Ok(r.to_owned());
    }
    let mut loaded = pob2svc::lock();
    let _ = pob.run(&["stop"], Duration::from_secs(30));
    loaded.clear();
    Ok("đã vá — đã dừng daemon pob2 để nạp lại (lần dùng sau sẽ tự nạp build)".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generated(wrapped: bool) -> Value {
        let q = json!({
            "filters": {
                "misc_filters": { "disabled": false, "filters": { "mirrored": false } },
                "type_filters": { "filters": { "category": { "option": "accessory.ring" }, "rarity": { "option": "nonunique" } } }
            },
            "stats": [
                { "filters": [
                    { "id": "explicit.stat_3299347043", "value": { "weight": 2.5 } },
                    { "id": "explicit.stat_nope", "value": { "weight": 1.0 } }
                ], "type": "weight", "value": { "min": 24.4 } },
                { "filters": [], "type": "and" }
            ],
            "status": { "option": "securable" }
        });
        let q = if wrapped { json!({ "query": q }) } else { q };
        json!({ "queryJson": serde_json::to_string(&q).unwrap(), "stat": "FullDPS", "ehpWeight": 0.5, "equippedItem": "Hate Coil" })
    }

    #[test]
    fn draft_wrapped_and_plain() {
        for w in [false, true] {
            let d = draft_from_generated("Ring 1", &generated(w)).unwrap();
            assert_eq!((d.slot.as_str(), d.stat.as_str(), d.min_weight), ("Ring 1", "FullDPS", 24.4));
            assert_eq!(d.category.as_deref(), Some("accessory.ring"));
            assert_eq!(d.rarity.as_deref(), Some("nonunique"));
            assert_eq!(d.equipped_item.as_deref(), Some("Hate Coil"));
            assert_eq!(d.weights.len(), 2);
            assert!(d.weights.iter().all(|r| r.enabled));
            assert_eq!(d.weights[1].text, "explicit.stat_nope");
            assert!(d.extra.pointer("/misc_filters/filters/mirrored").is_some());
        }
        assert!(draft_from_generated("Ring 1", &json!({ "queryJson": "{\"stats\":[]}" })).is_err());
    }

    #[test]
    fn query_max_level_filter() {
        let d = draft_from_generated("Ring 1", &generated(false)).unwrap();
        let q = query_from_upgrade(&d, None, false, Some(42));
        assert_eq!(q["query"]["filters"]["req_filters"]["filters"]["lvl"], json!({ "max": 42 }));
        let q = query_from_upgrade(&d, None, false, None);
        assert!(q["query"]["filters"].get("req_filters").is_none());
    }

    #[test]
    fn query_filters_budget_instant_sort() {
        let mut d = draft_from_generated("Ring 1", &generated(false)).unwrap();
        d.weights[1].enabled = false;
        let q = query_from_upgrade(&d, None, false, None);
        assert_eq!(q["sort"], json!({ "statgroup.0": "desc" }));
        assert_eq!(q["query"]["status"]["option"], "available");
        let g = &q["query"]["stats"][0];
        assert_eq!(g["type"], "weight");
        assert_eq!(g["value"]["min"], 24.4);
        assert_eq!(g["filters"].as_array().unwrap().len(), 1);
        assert!(q["query"]["filters"].get("trade_filters").is_none());
        let q = query_from_upgrade(&d, Some(50.0), true, None);
        assert_eq!(q["query"]["status"]["option"], "securable");
        assert_eq!(q["query"]["filters"]["trade_filters"]["filters"]["price"], json!({ "option": "exalted", "max": 50.0 }));
        assert!(q["query"]["filters"]["type_filters"].is_object());
    }

    #[test]
    fn item_text_from_object_mods() {
        let item = json!({
            "rarity": "Rare", "name": "Cataclysm Twirl", "typeLine": "Gold Ring", "ilvl": 52,
            "implicitMods": [{ "description": "9% increased [ItemRarity|Rarity of Items] found", "domain": "implicit" }],
            "explicitMods": [{ "description": "Adds 1 to 27 [Lightning] damage to [Attack|Attacks]", "domain": "explicit" }]
        });
        let t = listing_item_text(&item);
        assert!(t.contains("9% increased Rarity of Items found (implicit)"), "{t}");
        assert!(t.contains("Adds 1 to 27 Lightning damage to Attacks"), "{t}");
    }

    #[test]
    fn guest_search_uses_count_group() {
        let mut d = draft_from_generated("Ring 1", &generated(false)).unwrap();
        let row = d.weights[0].clone();
        for i in 0..8 {
            let mut r = row.clone();
            r.id = format!("explicit.stat_{i}");
            d.weights.push(r);
        }
        d.weights[1].enabled = false;
        let q = search_query_from_upgrade(&d, None, false, None);
        let g = &q["query"]["stats"][0];
        assert_eq!(g["type"], "count");
        assert_eq!(g["value"]["min"], 2);
        let f = g["filters"].as_array().unwrap();
        assert_eq!(f.len(), GUEST_COUNT_MAX);
        assert!(f.iter().all(|x| x.get("value").is_none()));
        assert_eq!(f[0]["id"], d.weights[0].id.as_str());
        assert_eq!(q["sort"], json!({ "price": "asc" }));
        d.count_min = 9;
        assert_eq!(search_query_from_upgrade(&d, None, false, None)["query"]["stats"][0]["value"]["min"], 6);
    }

    #[test]
    fn item_text_rare_with_everything() {
        let item = json!({
            "rarity": "Rare", "name": "Gale Loop", "typeLine": "Ruby Ring", "ilvl": 80, "corrupted": true,
            "implicitMods": ["+25% to [Resistances|Fire Resistance]"],
            "runeMods": ["+5% to [Lightning]"],
            "explicitMods": ["+80 to maximum Life"],
            "desecratedMods": ["+10 to Spirit"]
        });
        assert_eq!(
            listing_item_text(&item),
            "Rarity: Rare\nGale Loop\nRuby Ring\n--------\nItem Level: 80\n--------\n+25% to Fire Resistance (implicit)\n+5% to Lightning (rune)\n--------\n+80 to maximum Life\n+10 to Spirit\n--------\nCorrupted"
        );
        let magic = json!({ "frameType": 1, "typeLine": "Sturdy Ring", "ilvl": 3 });
        assert_eq!(listing_item_text(&magic), "Rarity: Magic\nSturdy Ring\n--------\nItem Level: 3");
    }

    #[test]
    fn envelope_ok_and_error() {
        let ok = parse_envelope(&json!({ "ok": true, "result": { "a": 1 } })).unwrap();
        assert_eq!(ok["a"], 1);
        let e = parse_envelope(&json!({ "ok": false, "code": "POE2-X", "error": "boom" })).unwrap_err();
        assert_eq!(e, "[POE2-X] boom");
        assert!(parse_envelope(&json!({})).is_err());
    }

    #[test]
    fn eval_parsing() {
        let v = json!({ "results": [
            { "id": "1", "valid": true, "scoreDelta": 0.098, "dpsPct": 3.36, "ehpPct": 12.9 },
            { "id": "0", "valid": false, "reason": "no" }
        ] });
        let r = parse_eval(&v, 3);
        assert_eq!(r[0].as_ref().unwrap().reason.as_deref(), Some("no"));
        assert_eq!(r[1].as_ref().unwrap().score, Some(0.098));
        assert!(r[2].is_none());
    }

    #[test]
    fn patch_once_then_already() {
        let dir = std::env::temp_dir().join(format!("ovl-patch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("trade_kernel.lua");
        let orig = format!("local x = 1\r\n{PATCH_ANCHOR}\r\nreturn x\r\n");
        std::fs::write(&f, &orig).unwrap();
        assert_eq!(patch_kernel_file(&f).unwrap(), "đã vá");
        let patched = std::fs::read_to_string(&f).unwrap();
        assert!(patched.contains("poe2adv patch") && patched.contains("dkjson.encode(captured_json) end\r\n\tlocal query_tbl"));
        assert_eq!(std::fs::read_to_string(dir.join("trade_kernel.lua.bak")).unwrap(), orig);
        assert_eq!(patch_kernel_file(&f).unwrap(), "đã có");
        std::fs::write(&f, "nothing here\n").unwrap();
        assert_eq!(patch_kernel_file(&f).unwrap(), "không thấy dòng cần vá");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Cần daemon pob2 đang chạy: `cargo test -p poe2-overlay -- --ignored upgrade`.
    #[test]
    #[ignore]
    fn upgrade_integration_ring1_draft() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/knight_cs");
        let d = upgrade_draft_blocking(&dir, "Ring 1").unwrap();
        assert!(d.weights.len() >= 5, "chỉ có {} weight", d.weights.len());
        assert!(d.min_weight > 0.0);
    }
}
