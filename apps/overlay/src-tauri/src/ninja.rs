// SPDX-License-Identifier: GPL-3.0-or-later
//! Giá poe.ninja (trang công khai) cho giá trị kho. Spec: docs/specs/15-ninja-prices.md.

use crate::market::encode_segment;
use crate::trade::{now_secs, Gap};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const BASE: &str = "https://poe.ninja/poe2/api/economy/exchange/current/overview";
/// Giá món riêng lẻ (unique, tablet).
const BASE_ITEMS: &str = "https://poe.ninja/poe2/api/economy/stash/current/item/overview";
const GAP_MS: u64 = 2000;
const DEFAULT_RETRY_SECS: u64 = 300;

// ---------- bảng id → type ----------

struct Known {
    types: HashMap<String, String>,
    names: HashMap<String, String>,
}

fn known() -> &'static Known {
    static KNOWN: OnceLock<Known> = OnceLock::new();
    KNOWN.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../data/ninja-types.json")).unwrap_or(Value::Null);
        let map = |k: &str| {
            v.get(k)
                .and_then(Value::as_object)
                .map(|o| o.iter().filter_map(|(k, t)| Some((k.clone(), t.as_str()?.to_owned()))).collect())
                .unwrap_or_default()
        };
        Known { types: map("ids"), names: map("names") }
    })
}

/// Type poe.ninja của một id currency; None = chưa có trong bảng.
pub fn known_type(id: &str) -> Option<&'static str> {
    known().types.get(id).map(String::as_str)
}

/// Như trên; không biết thì `Currency`.
pub fn type_for(id: &str) -> &'static str {
    known_type(id).unwrap_or("Currency")
}

/// Id của món poe.ninja có giá mà danh mục trang chợ không có (Lineage Support Gem, Soul Core of Vizoma…).
pub fn id_for_name(name: &str) -> Option<&'static str> {
    known().names.get(&name.trim().to_lowercase()).map(String::as_str)
}

// ---------- parse ----------

#[derive(Debug, Clone, PartialEq)]
pub struct NinjaPrice {
    pub id: String,
    pub name: String,
    pub exalted: f64,
    /// % thay đổi 7 ngày (sparkline.totalChange), nếu có.
    pub change7: Option<f64>,
    /// Giá trị đã giao dịch, tính bằng Exalted; nhỏ thì giá dễ lệch.
    pub volume: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Overview {
    pub prices: Vec<NinjaPrice>,
    /// 1 Divine = bao nhiêu Exalted.
    pub divine_exalted: Option<f64>,
}

fn pos(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite() && *x > 0.0)
}

pub fn parse_overview(v: &Value) -> Overview {
    let core = v.get("core");
    let primary = core.and_then(|c| c.get("primary")).and_then(Value::as_str).unwrap_or("");
    let rate = |k: &str| pos(core.and_then(|c| c.get("rates")).and_then(|r| r.get(k)).and_then(Value::as_f64));
    let ex_per = if primary == "exalted" { Some(1.0) } else { rate("exalted") };
    let div_per = if primary == "divine" { Some(1.0) } else { rate("divine") };
    let Some(ex_per) = ex_per else {
        return Overview::default();
    };
    let names: HashMap<&str, &str> = v
        .get("items")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|i| Some((i.get("id")?.as_str()?, i.get("name")?.as_str()?))).collect())
        .unwrap_or_default();
    let mut prices = Vec::new();
    for l in v.get("lines").and_then(Value::as_array).into_iter().flatten() {
        let Some(id) = l.get("id").and_then(Value::as_str) else { continue };
        let Some(pv) = pos(l.get("primaryValue").and_then(Value::as_f64)) else { continue };
        let change7 = l
            .pointer("/sparkline/totalChange")
            .and_then(Value::as_f64)
            .filter(|x| x.is_finite());
        prices.push(NinjaPrice {
            id: id.to_owned(),
            name: names.get(id).copied().unwrap_or(id).to_owned(),
            exalted: pv * ex_per,
            change7,
            volume: l.get("volumePrimaryValue").and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= 0.0).map(|x| x * ex_per),
        });
    }
    let divine_exalted = match div_per {
        Some(d) => Some(ex_per / d),
        None => prices.iter().find(|p| p.id == "divine").map(|p| p.exalted),
    };
    Overview { prices, divine_exalted }
}

// ---------- mạng ----------

#[derive(Debug, Clone, PartialEq)]
pub enum NinjaErr {
    /// poe.ninja bận (429/5xx) hoặc đang bị chặn: thử lại sau ngần này giây.
    Busy(u64),
    Other(String),
}

impl std::fmt::Display for NinjaErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NinjaErr::Busy(s) => write!(f, "poe.ninja bận, thử lại sau {s} giây"),
            NinjaErr::Other(e) => f.write_str(e),
        }
    }
}

/// Khoảng cách giữa 2 lượt gọi.
static GAP: Gap = Gap::new(Duration::from_millis(GAP_MS));

/// Thời điểm (giây Unix) được gọi lại sau 429/5xx.
#[derive(Debug, Default)]
struct NinjaGate {
    blocked_until: u64,
}

static GATE: Mutex<NinjaGate> = Mutex::new(NinjaGate { blocked_until: 0 });

impl NinjaGate {
    /// Bị chặn → Err(giây còn lại).
    fn check(&self, now: u64) -> Result<(), u64> {
        if self.blocked_until > now {
            return Err(self.blocked_until - now);
        }
        Ok(())
    }

    fn block(&mut self, now: u64, secs: u64) {
        self.blocked_until = now + secs;
    }
}

pub fn fetch_overview_blocking(agent: &ureq::Agent, league: &str, ty: &str) -> Result<Value, NinjaErr> {
    fetch(agent, BASE, league, ty)
}

pub fn fetch_items_blocking(agent: &ureq::Agent, league: &str, ty: &str) -> Result<Value, NinjaErr> {
    fetch(agent, BASE_ITEMS, league, ty)
}

fn fetch(agent: &ureq::Agent, base: &str, league: &str, ty: &str) -> Result<Value, NinjaErr> {
    GATE.lock().unwrap().check(now_secs()).map_err(NinjaErr::Busy)?;
    GAP.wait();
    let url = format!("{base}?league={}&type={ty}", encode_segment(league));
    match agent.get(&url).set("Accept", "application/json").call() {
        Ok(r) => r.into_json::<Value>().map_err(|e| NinjaErr::Other(format!("phản hồi không đọc được: {e}"))),
        Err(ureq::Error::Status(code, r)) if code == 429 || code >= 500 => {
            let secs = r.header("Retry-After").and_then(|h| h.trim().parse::<u64>().ok()).unwrap_or(DEFAULT_RETRY_SECS);
            GATE.lock().unwrap().block(now_secs(), secs);
            Err(NinjaErr::Busy(secs))
        }
        Err(ureq::Error::Status(code, _)) => Err(NinjaErr::Other(format!("mã {code}"))),
        Err(e) => Err(NinjaErr::Other(format!("không kết nối được: {e}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Value {
        serde_json::from_str(include_str!("../data/ninja-sample.json")).unwrap()
    }

    #[test]
    fn parses_sample() {
        let o = parse_overview(&sample());
        assert!((o.divine_exalted.unwrap() - 145.3).abs() < 1e-9);
        let get = |id: &str| o.prices.iter().find(|p| p.id == id).unwrap();
        assert!((get("alch").exalted - 0.01141 * 145.3).abs() < 1e-3);
        assert!((get("exalted").exalted - 1.0).abs() < 0.05);
        assert_eq!(get("divine").name, "Divine Orb");
    }

    #[test]
    fn primary_exalted() {
        let v = json!({"core":{"primary":"exalted","rates":{"divine":0.01}},
            "lines":[{"id":"chaos","primaryValue":6.0}],"items":[]});
        let o = parse_overview(&v);
        assert_eq!(o.prices[0].exalted, 6.0);
        assert_eq!(o.prices[0].name, "chaos");
        assert!((o.divine_exalted.unwrap() - 100.0).abs() < 1e-9);
    }

    #[test]
    fn primary_chaos_and_bad_rows() {
        let v = json!({"core":{"primary":"chaos","rates":{"exalted":6.0,"divine":0.05}},
            "lines":[{"id":"a","primaryValue":2.0,"sparkline":{"totalChange":12.5}},{"id":"b"},{"id":"c","primaryValue":0}],
            "items":[{"id":"a","name":"Alpha"}]});
        let o = parse_overview(&v);
        assert_eq!(o.prices.len(), 1);
        assert_eq!(o.prices[0].exalted, 12.0);
        assert_eq!(o.prices[0].name, "Alpha");
        assert_eq!(o.prices[0].change7, Some(12.5));
        assert!((o.divine_exalted.unwrap() - 120.0).abs() < 1e-9);
        assert!(parse_overview(&json!({"core":{"primary":"chaos"},"lines":[]})).prices.is_empty());
    }

    #[test]
    fn types() {
        assert_eq!(type_for("alch"), "Currency");
        assert_eq!(type_for("essence-of-battle"), "Essences");
        assert_eq!(type_for("khong-biet"), "Currency");
        // nhóm và món thêm sau: hỏi nhầm nhóm thì mất giá, phải dùng tin rao trên chợ
        assert_eq!(type_for("sovereign-iron"), "Forgemarks");
        assert_eq!(type_for("bat-idol"), "Idols");
        assert_eq!(id_for_name("Soul Core of Vizoma").map(type_for), Some("SoulCores"));
        assert_eq!(id_for_name("Uul-Netol's Embrace").map(type_for), Some("LineageSupportGems"));
    }

    #[test]
    fn gate_spacing_and_block() {
        let mut g = NinjaGate::default();
        assert_eq!(g.check(10), Ok(()));
        g.block(11, 300);
        assert_eq!(g.check(12), Err(299));
        assert_eq!(g.check(311), Ok(()));
    }

    /// Gọi thật poe.ninja (1 lượt). Chạy tay: `cargo test -p poe2-overlay ninja::tests::live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let agent = crate::trade::agent().unwrap();
        let v = fetch_overview_blocking(&agent, "Conquerors of Wraeclast", "Currency").unwrap();
        let ov = parse_overview(&v);
        let d = ov.divine_exalted.unwrap();
        let ex = ov.prices.iter().find(|p| p.id == "exalted").unwrap().exalted;
        eprintln!("lines={} divine={d:.1} exalted={ex:.3}", ov.prices.len());
        assert!(ov.prices.len() > 20 && d > 1.0 && (ex - 1.0).abs() < 0.05);
    }
}
