// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng Chợ (spec 29): danh mục tĩnh, tìm món, đổi currency. Mỗi lần bấm = 1 lượt, không đăng nhập.

use crate::market::encode_segment;
use crate::trade::{
    self, agent, finish, is_search_id, known_league, now_secs, resolve_league, wait_turn, Limiter, API, MAX_WAIT, SITE,
};
use crate::{log_line, AppState};
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::{LazyLock, Mutex, OnceLock};
use tauri::{AppHandle, State};

// ---------- danh mục tĩnh ----------

#[derive(Debug, Serialize)]
pub struct ShopStat {
    pub id: String,
    pub text: String,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Serialize)]
pub struct ShopCurrency {
    pub id: String,
    pub text: String,
    pub image: Option<String>,
    pub group: String,
}

#[derive(Debug, Serialize)]
pub struct ShopCatalog {
    /// [group, type, name?]
    pub items: Vec<Value>,
    pub stats: Vec<ShopStat>,
    pub currencies: Vec<ShopCurrency>,
}

/// Chợ có tên base/loại món này không.
pub(crate) fn is_item_type(name: &str) -> bool {
    static TYPES: LazyLock<std::collections::HashSet<&'static str>> =
        LazyLock::new(|| catalog().items.iter().filter_map(|r| r.get(1)?.as_str()).collect());
    TYPES.contains(name)
}

fn catalog() -> &'static ShopCatalog {
    static CATALOG: OnceLock<ShopCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let rows = |src: &str, key: &str| match serde_json::from_str::<Value>(src).unwrap_or(Value::Null)[key].take() {
            Value::Array(a) => a,
            _ => Vec::new(),
        };
        let s = |v: &Value| v.as_str().unwrap_or("").to_owned();
        ShopCatalog {
            items: rows(include_str!("../data/trade-items.json"), "items"),
            stats: rows(include_str!("../data/trade-stats.json"), "stats")
                .iter()
                .map(|r| ShopStat { id: s(&r[0]), text: s(&r[1]), kind: s(&r[2]) })
                .filter(|x| !x.id.is_empty())
                .collect(),
            currencies: rows(include_str!("../data/trade-static.json"), "entries")
                .iter()
                .map(|e| {
                    let id = s(&e["id"]);
                    let image = crate::prices::image_for_id(&id);
                    ShopCurrency { text: s(&e["text"]), group: s(&e["group"]), image, id }
                })
                .filter(|c| !c.id.is_empty() && !c.text.is_empty())
                .collect(),
        }
    })
}

#[tauri::command]
pub async fn shop_catalog() -> &'static ShopCatalog {
    catalog()
}

// ---------- tìm món ----------

#[tauri::command]
pub async fn shop_search(
    draft: trade::QueryDraft,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<trade::PriceResult, String> {
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        trade::search_blocking(draft, trade::Mode::Wide, league, &limiter, true)
    })
    .await
    .map_err(|e| e.to_string())?;
    match &res {
        Ok(r) => log_line(&app, &format!("shop_search league={} total={} cached={}", r.league, r.total, r.cached)),
        Err(e) => log_line(&app, &format!("shop_search lỗi: {e}")),
    }
    res
}

// ---------- đổi currency ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub id: String,
    /// Tên nhân vật.
    pub seller: String,
    /// "online" | "afk" | "offline"
    pub online: String,
    pub language: Option<String>,
    pub indexed: Option<String>,
    pub pay_currency: String,
    pub pay_amount: f64,
    pub get_currency: String,
    pub get_amount: f64,
    pub stock: u64,
    pub whisper: Option<String>,
    pub pay_whisper: Option<String>,
    pub get_whisper: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExchangeResult {
    pub league: String,
    pub total: u64,
    pub url: String,
    pub offers: Vec<Offer>,
    pub cached: bool,
}

const OFFERS_MAX: usize = 40;
const CACHE_TTL: u64 = 60;
const CACHE_MAX: usize = 30;

/// Trang đổi currency có hạn mức riêng (`trade-exchange-request-limit`), cập nhật theo header. prices.rs dùng chung.
pub(crate) static LIMITER: LazyLock<Mutex<Limiter>> = LazyLock::new(Default::default);
static CACHE: Mutex<Vec<(String, u64, ExchangeResult)>> = Mutex::new(Vec::new());

fn exchange_body(have: &[String], want: &[String], minimum: Option<u32>) -> Result<Value, String> {
    let known = |id: &String| catalog().currencies.iter().any(|c| &c.id == id);
    for side in [have, want] {
        if side.is_empty() || side.len() > 5 {
            return Err("Chọn 1 đến 5 loại tiền mỗi bên".into());
        }
        if !side.iter().all(known) {
            return Err("Loại tiền không có trong danh mục".into());
        }
    }
    let mut query = json!({ "status": { "option": "online" }, "have": have, "want": want });
    if let Some(n) = minimum {
        if n == 0 {
            return Err("Số lượng tối thiểu phải từ 1".into());
        }
        query["minimum"] = json!(n);
    }
    Ok(json!({ "query": query, "sort": { "have": "asc" }, "engine": "new" }))
}

fn parse_offer(row: &Value) -> Option<Offer> {
    let listing = row.get("listing")?;
    let offer = listing.pointer("/offers/0")?;
    let (pay, get) = (offer.get("exchange")?, offer.get("item")?);
    let text = |v: &Value, p: &str| v.pointer(p).and_then(Value::as_str).map(str::to_owned);
    let safe = |w: Option<String>| w.filter(|w| w.chars().count() <= 500 && !crate::chat::has_control(w));
    Some(Offer {
        id: text(row, "/id").unwrap_or_default(),
        seller: text(listing, "/account/lastCharacterName").unwrap_or_default(),
        online: trade::online_of(listing).to_owned(),
        language: text(listing, "/account/language"),
        indexed: text(listing, "/indexed"),
        pay_currency: text(pay, "/currency")?,
        pay_amount: pay.get("amount")?.as_f64()?,
        get_currency: text(get, "/currency")?,
        get_amount: get.get("amount")?.as_f64()?,
        stock: get.get("stock").and_then(Value::as_u64).unwrap_or(0),
        whisper: safe(text(listing, "/whisper")).filter(|w| w.starts_with('@')),
        pay_whisper: safe(text(pay, "/whisper")),
        get_whisper: safe(text(get, "/whisper")),
    })
}

fn parse_exchange(v: &Value, league: String) -> ExchangeResult {
    // `preserve_order` giữ đúng thứ tự API.
    let offers: Vec<Offer> = v
        .get("result")
        .and_then(Value::as_object)
        .map(|m| m.values().filter_map(parse_offer).take(OFFERS_MAX).collect())
        .unwrap_or_default();
    let mut url = format!("{SITE}/exchange/poe2/{}", encode_segment(&league));
    if let Some(id) = v.get("id").and_then(Value::as_str).filter(|id| is_search_id(id)) {
        url = format!("{url}/{id}");
    }
    ExchangeResult {
        total: v.get("total").and_then(Value::as_u64).unwrap_or(0),
        url,
        offers,
        league,
        cached: false,
    }
}

fn cached(key: &str) -> Option<ExchangeResult> {
    let now = now_secs();
    let list = CACHE.lock().unwrap();
    let (_, _, r) = list.iter().find(|(k, at, _)| k == key && now.saturating_sub(*at) < CACHE_TTL)?;
    Some(ExchangeResult { cached: true, ..r.clone() })
}

/// `league_limiter`: limiter của search, chỉ dùng khi phải hỏi tên league.
fn exchange_blocking(body: Value, configured: &str, league_limiter: &Mutex<Limiter>) -> Result<ExchangeResult, String> {
    let key_of = |league: &str| format!("{league}\n{body}");
    if let Some(r) = known_league(configured).and_then(|l| cached(&key_of(&l))) {
        return Ok(r);
    }
    let agent = agent()?;
    let league = resolve_league(&agent, configured, league_limiter)?;
    let key = key_of(&league);
    if let Some(r) = cached(&key) {
        return Ok(r);
    }
    wait_turn(&LIMITER, MAX_WAIT)?;
    let res = agent
        .post(&format!("{API}/exchange/poe2/{}", encode_segment(&league)))
        .set("Accept", "application/json")
        .send_json(body);
    let result = parse_exchange(&finish(res, &LIMITER)?, league);
    let mut list = CACHE.lock().unwrap();
    let now = now_secs();
    list.retain(|(k, at, _)| k != &key && now.saturating_sub(*at) < CACHE_TTL);
    list.push((key, now, result.clone()));
    if list.len() > CACHE_MAX {
        list.remove(0);
    }
    Ok(result)
}

#[tauri::command]
pub async fn exchange_search(
    have: Vec<String>,
    want: Vec<String>,
    minimum: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ExchangeResult, String> {
    let body = exchange_body(&have, &want, minimum)?;
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let res = tauri::async_runtime::spawn_blocking(move || exchange_blocking(body, &league, &limiter))
        .await
        .map_err(|e| e.to_string())?;
    match &res {
        Ok(r) => log_line(&app, &format!("exchange_search league={} total={} cached={}", r.league, r.total, r.cached)),
        Err(e) => log_line(&app, &format!("exchange_search lỗi: {e}")),
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads() {
        let c = catalog();
        assert!(c.items.len() > 1000 && c.stats.len() > 1000 && c.currencies.len() > 100);
        assert!(c.items.iter().any(|i| i[2].is_string()));
        let div = c.currencies.iter().find(|x| x.id == "divine").unwrap();
        assert!(div.image.as_deref().is_some_and(|i| i.starts_with("https://")) && !div.group.is_empty());
    }

    #[test]
    fn exchange_input_checked() {
        let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let (ex, div) = (ids(&["exalted"]), ids(&["divine"]));
        let b = exchange_body(&ex, &div, Some(3)).unwrap();
        assert_eq!(b["query"], json!({"status": {"option": "online"}, "have": ["exalted"], "want": ["divine"], "minimum": 3}));
        assert_eq!((b["sort"]["have"].as_str(), b["engine"].as_str()), (Some("asc"), Some("new")));
        assert!(exchange_body(&ex, &div, None).unwrap()["query"].get("minimum").is_none());
        assert!(exchange_body(&[], &div, None).is_err());
        assert!(exchange_body(&ex, &ids(&["divine"; 6]), None).is_err());
        assert!(exchange_body(&ex, &ids(&["nope"]), None).is_err());
        assert!(exchange_body(&ex, &div, Some(0)).is_err());
    }

    #[test]
    fn offers_parsed() {
        let row = |id: &str, whisper: Value, online: Value| {
            json!({"id": id, "listing": {"indexed": "2026-12-22T00:00:00Z",
                "account": {"name": "acc#1", "lastCharacterName": "Tester", "language": "ru_RU", "online": online},
                "offers": [{"exchange": {"currency": "exalted", "amount": 120, "whisper": "{0} exalted"},
                    "item": {"currency": "divine", "amount": 1, "stock": 7, "id": "x", "whisper": "{0} divine"}}],
                "whisper": whisper}})
        };
        let v = json!({"id": "Ab_1-", "total": 3, "result": {
            "zz": row("zz", json!("@Tester buy {0} for {1}"), json!({"league": "L"})),
            "aa": row("aa", Value::Null, json!({"status": "afk"})),
            "bb": row("bb", json!("/exit"), Value::Null),
        }});
        let r = parse_exchange(&v, "My League".into());
        assert_eq!(r.url, format!("{SITE}/exchange/poe2/My%20League/Ab_1-"));
        assert_eq!(r.offers.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["zz", "aa", "bb"]);
        let o = &r.offers[0];
        assert_eq!((o.seller.as_str(), o.online.as_str(), o.language.as_deref()), ("Tester", "online", Some("ru_RU")));
        assert_eq!((o.pay_currency.as_str(), o.pay_amount, o.get_currency.as_str(), o.get_amount, o.stock), ("exalted", 120.0, "divine", 1.0, 7));
        assert_eq!(o.whisper.as_deref(), Some("@Tester buy {0} for {1}"));
        assert_eq!((o.pay_whisper.as_deref(), o.get_whisper.as_deref()), (Some("{0} exalted"), Some("{0} divine")));
        assert_eq!((r.offers[1].whisper.as_deref(), r.offers[1].online.as_str()), (None, "afk"));
        assert_eq!((r.offers[2].whisper.as_deref(), r.offers[2].online.as_str()), (None, "offline"));
        assert!(!serde_json::to_string(&r).unwrap().contains("acc#1"));
    }
}
