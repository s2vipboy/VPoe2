//! Convert a craft-fit report into Exalted/Divine prices from a caller-supplied price table
//! (poe.ninja cache). Pure: no I/O. Items without a price are listed, never guessed.

use crate::craft_fit::{FitReport, Inventory};
use serde::Serialize;
use std::collections::HashMap;

/// Price table: `price_key(name)` -> Exalted per unit.
pub type PriceMap = HashMap<String, f64>;

/// Normalised lookup key (trim, collapse spaces, lowercase).
pub fn price_key(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NeedPrice {
    pub name: String,
    pub missing: u32,
    pub unit_ex: Option<f64>,
    pub cost_ex: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteOption {
    pub profile_id: String,
    /// P50, or the expected cost when pob2 gave no P50.
    pub p50_ex: f64,
    pub p80_ex: Option<f64>,
    pub buy_ex: f64,
    /// Some missing items have no price, so `buy_ex` is a lower bound.
    pub buy_partial: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pricing {
    pub div_ex: Option<f64>,
    pub rows: Vec<NeedPrice>,
    pub buy_ex: f64,
    pub buy_div: Option<f64>,
    pub unpriced: Vec<String>,
    pub capital_ex: f64,
    pub capital_unpriced: Vec<String>,
    pub capital_verdict: String,
    pub short_ex: Option<f64>,
    pub options: Vec<RouteOption>,
    pub cheapest: Option<String>,
    pub conclusion: Option<String>,
}

/// Cost of what is still missing for one route.
pub fn price_needs(r: &FitReport, prices: &PriceMap) -> (Vec<NeedPrice>, f64, Vec<String>) {
    let mut rows = Vec::new();
    let mut total = 0.0;
    let mut unpriced = Vec::new();
    for n in r.needs.iter().filter(|n| n.missing > 0) {
        let unit = prices.get(&price_key(&n.name)).copied().filter(|p| *p > 0.0);
        let cost = unit.map(|u| u * f64::from(n.missing));
        match cost {
            Some(c) => total += c,
            None => unpriced.push(n.name.clone()),
        }
        rows.push(NeedPrice { name: n.name.clone(), missing: n.missing, unit_ex: unit, cost_ex: cost });
    }
    (rows, total, unpriced)
}

/// Whole-inventory currency valued at the price table. Exalted is 1 even when absent from the table.
pub fn capital_ex(inv: &Inventory, prices: &PriceMap) -> (f64, Vec<String>) {
    let mut sum = 0.0;
    let mut unpriced = Vec::new();
    for c in inv.currency.iter().filter(|c| c.count > 0) {
        let key = price_key(&c.name);
        let unit = if key == "exalted orb" { Some(1.0) } else { prices.get(&key).copied().filter(|p| *p > 0.0) };
        match unit {
            Some(u) => sum += u * f64::from(c.count),
            None => unpriced.push(c.name.clone()),
        }
    }
    (sum, unpriced)
}

/// Capital against one route's cost: (verdict, shortfall in Ex).
pub fn capital_verdict(capital: f64, p50: f64, p80: Option<f64>) -> (&'static str, Option<f64>) {
    if p80.is_some_and(|p| capital >= p) {
        ("enough", None)
    } else if capital >= p50 {
        ("if_lucky", None)
    } else {
        ("short", Some(p50 - capital))
    }
}

/// Index of the cheapest option by P50 (ties: first).
pub fn cheapest(opts: &[RouteOption]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, o) in opts.iter().enumerate() {
        if best.is_none_or(|b| o.p50_ex < opts[b].p50_ex) {
            best = Some(i);
        }
    }
    best
}

fn n1(x: f64) -> String {
    let v = format!("{x:.1}");
    v.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub fn conclusion(o: &RouteOption, div_ex: Option<f64>) -> String {
    let buy = if o.buy_ex <= 0.0 && !o.buy_partial {
        "không cần mua thêm".to_owned()
    } else {
        let div = div_ex.filter(|d| *d > 0.0).map_or(String::new(), |d| format!(" (≈ {:.2} Div)", o.buy_ex / d));
        let lb = if o.buy_partial { ", chưa tính món chưa có giá" } else { "" };
        format!("mua thêm ≈ {} Ex{div}{lb}", n1(o.buy_ex))
    };
    let p80 = o.p80_ex.map_or(String::new(), |p| format!(", P80 {} Ex", n1(p)));
    format!("Rẻ nhất: craft lộ trình {}, {buy} (P50 {} Ex{p80})", o.profile_id, n1(o.p50_ex))
}

/// Build the pricing block for the chosen route `r` (a fit of the cheapest/recommended route)
/// and the alternatives `options` (one per feasible route).
pub fn price_report(
    r: &FitReport,
    inv: &Inventory,
    prices: &PriceMap,
    div_ex: Option<f64>,
    options: Vec<RouteOption>,
) -> Pricing {
    let (rows, buy_ex, unpriced) = price_needs(r, prices);
    let (capital, capital_unpriced) = capital_ex(inv, prices);
    let p50 = r.p50_cost_ex.unwrap_or(r.expected_cost_ex);
    let (verdict, short) = capital_verdict(capital, p50, r.p80_cost_ex);
    let best = cheapest(&options);
    Pricing {
        div_ex,
        rows,
        buy_ex,
        buy_div: div_ex.filter(|d| *d > 0.0).map(|d| buy_ex / d),
        unpriced,
        capital_ex: capital,
        capital_unpriced,
        capital_verdict: verdict.into(),
        short_ex: short,
        cheapest: best.map(|i| options[i].profile_id.clone()),
        conclusion: best.map(|i| conclusion(&options[i], div_ex)),
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft_fit::{CurrencyEntry, NeedRow};

    fn need(name: &str, missing: u32) -> NeedRow {
        NeedRow {
            name: name.into(),
            need_lucky: 1.0,
            need_expected: f64::from(missing),
            have: 0,
            status: if missing > 0 { "missing".into() } else { "enough".into() },
            missing,
        }
    }

    fn report(needs: Vec<NeedRow>) -> FitReport {
        FitReport {
            base_type: "Ring".into(),
            ilvl: 82,
            profile_id: "a".into(),
            targets: vec![],
            expected_cost_ex: 20.0,
            expected_cost_div: None,
            p50_cost_ex: Some(15.0),
            p80_cost_ex: Some(30.0),
            p95_cost_ex: None,
            expected_clicks: 10.0,
            expected_restarts: 0.0,
            weight_confidence: String::new(),
            rate_ex_per_div: None,
            steps: vec![],
            needs,
            have_ex_equivalent: 0.0,
            wealth_verdict: "short".into(),
            shortfalls: vec![],
            warnings: vec![],
        }
    }

    fn table() -> PriceMap {
        let mut m = PriceMap::new();
        m.insert(price_key("Chaos Orb"), 0.5);
        m.insert(price_key("Divine Orb"), 100.0);
        m
    }

    fn inv(items: &[(&str, u32)]) -> Inventory {
        Inventory {
            currency: items
                .iter()
                .map(|(n, c)| CurrencyEntry { name: (*n).into(), count: *c, ..Default::default() })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn missing_to_ex_with_and_without_price() {
        let r = report(vec![need("Chaos  Orb", 10), need("Omen of Light", 2), need("Divine Orb", 0)]);
        let (rows, total, unpriced) = price_needs(&r, &table());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].cost_ex, Some(5.0));
        assert_eq!(rows[1].cost_ex, None);
        assert_eq!(total, 5.0);
        assert_eq!(unpriced, vec!["Omen of Light".to_owned()]);
    }

    #[test]
    fn div_rate_conversion_and_missing_rate() {
        let r = report(vec![need("Chaos Orb", 100)]);
        let p = price_report(&r, &inv(&[]), &table(), Some(100.0), vec![]);
        assert_eq!(p.buy_ex, 50.0);
        assert_eq!(p.buy_div, Some(0.5));
        let p = price_report(&r, &inv(&[]), &table(), None, vec![]);
        assert_eq!(p.buy_div, None);
    }

    #[test]
    fn capital_counts_whole_inventory() {
        let i = inv(&[("Exalted Orb", 5), ("Divine Orb", 1), ("Chaos Orb", 20), ("Mystery Shard", 3)]);
        let (c, un) = capital_ex(&i, &table());
        assert_eq!(c, 5.0 + 100.0 + 10.0);
        assert_eq!(un, vec!["Mystery Shard".to_owned()]);
    }

    #[test]
    fn capital_verdicts() {
        assert_eq!(capital_verdict(40.0, 15.0, Some(30.0)), ("enough", None));
        assert_eq!(capital_verdict(20.0, 15.0, Some(30.0)), ("if_lucky", None));
        assert_eq!(capital_verdict(10.0, 15.0, Some(30.0)), ("short", Some(5.0)));
        assert_eq!(capital_verdict(20.0, 15.0, None), ("if_lucky", None));
    }

    fn opt(id: &str, p50: f64, buy: f64) -> RouteOption {
        RouteOption { profile_id: id.into(), p50_ex: p50, p80_ex: Some(p50 * 2.0), buy_ex: buy, buy_partial: false }
    }

    #[test]
    fn cheapest_route_and_conclusion() {
        let opts = vec![opt("a", 20.0, 14.0), opt("b", 12.0, 9.0), opt("c", 12.0, 1.0)];
        assert_eq!(cheapest(&opts), Some(1));
        assert_eq!(cheapest(&[]), None);
        let c = conclusion(&opts[1], Some(3.0));
        assert!(c.contains("lộ trình b") && c.contains("≈ 9 Ex") && c.contains("≈ 3.00 Div") && c.contains("P80 24 Ex"), "{c}");
        let mut p = opt("z", 5.0, 0.0);
        assert!(conclusion(&p, None).contains("không cần mua thêm"));
        p.buy_partial = true;
        assert!(conclusion(&p, None).contains("chưa có giá"));
    }

    #[test]
    fn report_picks_cheapest() {
        let r = report(vec![need("Chaos Orb", 10)]);
        let p = price_report(&r, &inv(&[("Exalted Orb", 1)]), &table(), None, vec![opt("a", 20.0, 5.0), opt("b", 10.0, 3.0)]);
        assert_eq!(p.cheapest.as_deref(), Some("b"));
        assert_eq!(p.capital_verdict, "short");
        assert_eq!(p.short_ex, Some(14.0));
        assert!(p.conclusion.unwrap().starts_with("Rẻ nhất: craft lộ trình b"));
    }
}
