//! Cố vấn tầng 0 (spec 14): luật cứng, không LLM, không mạng. Lõi thuần `advise` để test bảng ca.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::uniques::{self, UniqueInfo};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Impact {
    pub slot: String,
    pub dps_pct: f64,
    pub ehp_pct: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Amount {
    pub amount: f64,
    pub currency: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceIn {
    pub cheapest: Option<Amount>,
    pub median: Option<Amount>,
    pub total: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdviceInput {
    pub rarity: Option<String>,
    pub item_class: String,
    pub currency: bool,
    pub corrupted: bool,
    pub req_level: Option<u32>,
    pub impact: Option<Impact>,
    pub price: Option<PriceIn>,
    pub stack_value_ex: Option<f64>,
    /// Tên món (unique: tra ExileDB).
    #[serde(default)]
    pub name: Option<String>,
    /// Dòng explicit dạng thường (không khoảng roll).
    #[serde(default)]
    pub explicits: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Advice {
    pub verdict: String,
    pub label: String,
    pub tone: String,
    pub price_low_ex: Option<f64>,
    pub price_high_ex: Option<f64>,
    pub reasons: Vec<String>,
    /// Món unique đã tra được trong ExileDB.
    pub unique: Option<UniqueInfo>,
}

pub struct Ctx {
    pub char_level: Option<u32>,
    pub sell_threshold_ex: f64,
    pub keep_gain_pct: f64,
    /// Currency id → Exalted; "exalted" = 1.
    pub rates: HashMap<String, f64>,
    /// Tỉ giá cũ từ 1 ngày trở lên: số ngày.
    pub rates_days: Option<u64>,
    /// Kết quả so món unique với ExileDB (lib.rs tra trước khi gọi `advise`).
    pub unique: Option<UniqueInfo>,
}

/// < 10 → 1 chữ số thập phân, ≥ 10 → làm tròn.
fn fmt_ex(x: f64) -> String {
    if x > 0.0 && x < 1.0 {
        // 2 chữ số có nghĩa (0.45, 0.050)
        let dec = (1 - x.log10().floor() as i32).clamp(2, 6) as usize;
        format!("{x:.dec$}")
    } else if x < 10.0 {
        format!("{x:.1}")
    } else {
        format!("{x:.0}")
    }
}

/// Loại đồ có ô để so với build (Waystone, Jewel, Flask… thì không).
fn comparable(item_class: &str) -> bool {
    !item_text::slots_for(&item_text::ParsedItem { item_class: item_class.into(), ..Default::default() }).is_empty()
}

fn finish(
    verdict: &str,
    label: String,
    tone: &str,
    range: Option<(f64, f64)>,
    mut reasons: Vec<String>,
    input: &AdviceInput,
) -> Advice {
    if input.impact.is_none() && !input.currency && comparable(&input.item_class) && reasons.len() < 3 {
        reasons.push("Chưa so với build".into());
    }
    if input.corrupted && reasons.len() < 3 {
        reasons.push("Corrupted — không craft thêm được".into());
    }
    reasons.truncate(3);
    Advice {
        verdict: verdict.into(),
        label,
        tone: tone.into(),
        price_low_ex: range.map(|r| r.0),
        price_high_ex: range.map(|r| r.1),
        reasons,
        unique: None,
    }
}

struct PriceRes {
    range: Option<(f64, f64)>,
    reasons: Vec<String>,
}

/// Đổi giá sang Ex; thiếu tỉ giá → bỏ giá đó và ghi lý do.
fn price_range(input: &AdviceInput, ctx: &Ctx) -> PriceRes {
    let mut reasons = Vec::new();
    let Some(p) = &input.price else {
        return PriceRes { range: None, reasons };
    };
    let mut conv = |a: &Option<Amount>| -> Option<f64> {
        let a = a.as_ref()?;
        match ctx.rates.get(&a.currency) {
            Some(r) if r.is_finite() && *r > 0.0 => Some(a.amount * r),
            _ => {
                reasons.push(format!("Chưa có tỉ giá {}", a.currency));
                None
            }
        }
    };
    let cheapest = conv(&p.cheapest);
    let median = conv(&p.median);
    let (low, high) = match (cheapest, median) {
        (None, None) => return PriceRes { range: None, reasons },
        (Some(c), Some(m)) => (c, m),
        (Some(x), None) | (None, Some(x)) => (x, x),
    };
    let (low, high) = if low <= high { (low, high) } else { (high, low) };
    if let Some(d) = ctx.rates_days.filter(|_| [&p.cheapest, &p.median].into_iter().flatten().any(|a| a.currency != "exalted")) {
        reasons.push(format!("Tỉ giá cũ {d} ngày: giá quy đổi có thể sai"));
    }
    PriceRes { range: Some((low, high)), reasons }
}

/// Bước 3: quyết định theo giá. `prefix` = lý do đã có (từ bước impact).
fn by_price(input: &AdviceInput, ctx: &Ctx, mut reasons: Vec<String>) -> Advice {
    let pr = price_range(input, ctx);
    reasons.extend(pr.reasons);
    let Some((low, high)) = pr.range else {
        // Đã so với build mà không hơn: nói luôn, giá chỉ để biết bán hay bỏ.
        let label = if input.impact.is_some() { "Không hơn đồ đang mặc" } else { "Cần giá" };
        reasons.retain(|r| !r.starts_with("Không lợi cho build"));
        return finish("need_price", label.into(), "dim", None, reasons, input);
    };
    if high < ctx.sell_threshold_ex {
        reasons.push(format!("Giá chợ ≈ {} Ex < ngưỡng {} Ex", fmt_ex(high), fmt_ex(ctx.sell_threshold_ex)));
        return finish("vendor", "Bán NPC".into(), "dim", Some((low, high)), reasons, input);
    }
    if input.price.as_ref().is_some_and(|p| p.total < 3) {
        reasons.push(format!("Chỉ {} tin — giá chỉ ước", input.price.as_ref().map_or(0, |p| p.total)));
    }
    let label = if fmt_ex(low) == fmt_ex(high) {
        format!("Bán ~{} Ex", fmt_ex(low))
    } else {
        format!("Bán ~{}–{} Ex", fmt_ex(low), fmt_ex(high))
    };
    finish("sell", label, "gold", Some((low, high)), reasons, input)
}

/// Cảnh báo bản cũ: dòng không khớp mẫu hiện tại, hoặc ngoài khoảng (Corrupted có thể làm lệch khoảng).
fn unique_warning(u: &UniqueInfo, corrupted: bool) -> Option<String> {
    // Không dòng nào khớp → nghi tra nhầm bản ghi/định dạng lạ hơn là bản cũ: không cảnh báo.
    if u.matched == 0 {
        return None;
    }
    let odd = u.unmatched.len() + u.out_of_range.len();
    if !u.unmatched.is_empty() || (!u.out_of_range.is_empty() && !corrupted) {
        Some(format!("{odd} dòng khác bản hiện tại — có thể là bản cũ, giá chợ có thể lệch"))
    } else if !u.out_of_range.is_empty() {
        Some(format!("{odd} dòng ngoài khoảng hiện tại (do Corrupted?)"))
    } else {
        None
    }
}

/// "Unique: roll 82% · rơi từ Arbiter of Ash".
fn unique_summary(u: &UniqueInfo) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(r) = u.roll_pct {
        parts.push(format!("roll {r:.0}%"));
    }
    if uniques::not_obtainable(u) {
        parts.push("không còn rơi".to_string());
    } else if let Some(b) = u.source.as_deref().and_then(uniques::boss_of) {
        parts.push(format!("rơi từ {b}"));
    }
    if u.legacy {
        parts.push("legacy".to_string());
    }
    (!parts.is_empty()).then(|| format!("Unique: {}", parts.join(" · ")))
}

pub fn advise(input: &AdviceInput, ctx: &Ctx) -> Advice {
    let mut a = advise_core(input, ctx);
    if let Some(u) = &ctx.unique {
        // Cảnh báo bản cũ lên đầu; tóm tắt sau lý do chính. Vẫn tối đa 3 dòng.
        if let Some(sum) = unique_summary(u) {
            let at = a.reasons.len().min(1);
            a.reasons.insert(at, sum);
        }
        if let Some(w) = unique_warning(u, input.corrupted) {
            a.reasons.insert(0, w);
        }
        a.reasons.truncate(3);
        a.unique = Some(u.clone());
    }
    a
}

fn advise_core(input: &AdviceInput, ctx: &Ctx) -> Advice {
    // 1. Currency: luôn giữ.
    if input.currency {
        let mut reasons = Vec::new();
        if let Some(x) = input.stack_value_ex {
            reasons.push(format!("≈ {} Ex", fmt_ex(x)));
        }
        return finish("keep", "Giữ".into(), "dim", None, reasons, input);
    }
    // 2. So với build.
    if let Some(im) = &input.impact {
        let gain = im.dps_pct.max(im.ehp_pct);
        let loss = im.dps_pct.min(im.ehp_pct);
        // > 0.5 %: cùng ngưỡng "Ngang" của cửa sổ Kiểm đồ, để ngưỡng 0 không biến món ngang thành "Mặc ngay".
        if gain >= ctx.keep_gain_pct && gain > 0.5 {
            let mut reasons = Vec::new();
            if loss >= -0.5 {
                return match (input.req_level, ctx.char_level) {
                    (Some(req), Some(cl)) if req > cl => {
                        finish("wear_later", format!("Giữ — mặc ở lv {req}"), "ok", None, reasons, input)
                    }
                    _ => finish("wear", "Mặc ngay".into(), "ok", None, reasons, input),
                };
            }
            // Có tăng nhưng cũng có giảm: cân nhắc, kèm khoảng giá.
            let pr = price_range(input, ctx);
            reasons.extend(pr.reasons);
            if let Some((l, h)) = pr.range {
                reasons.push(format!("Giá chợ ≈ {}–{} Ex", fmt_ex(l), fmt_ex(h)));
            }
            return finish("consider", "Cân nhắc".into(), "amber", pr.range, reasons, input);
        }
        return by_price(input, ctx, vec![format!("Không lợi cho build ({})", im.slot)]);
    }
    by_price(input, ctx, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uq(roll: Option<f64>, source: Option<&str>, legacy: bool, unmatched: usize, oor: usize) -> UniqueInfo {
        UniqueInfo {
            name: "U".into(),
            page: None,
            source: source.map(String::from),
            league: None,
            legacy,
            roll_pct: roll,
            matched: 3,
            out_of_range: vec!["x".into(); oor],
            unmatched: vec!["y".into(); unmatched],
        }
    }

    #[test]
    fn unique_reason_after_main_reason() {
        let mut c = ctx();
        c.unique = Some(uq(Some(82.4), Some("Drops from Arbiter of Ash in The Burning Monolith"), false, 0, 0));
        let i = AdviceInput { rarity: Some("Unique".into()), price: pr(3.0, 5.0, "exalted", 10), ..base() };
        let a = advise(&i, &c);
        assert_eq!(a.verdict, "sell");
        assert!(a.reasons.contains(&"Unique: roll 82% · rơi từ Arbiter of Ash".to_string()), "{:?}", a.reasons);
        assert!(a.reasons.len() <= 3);
        assert!(a.unique.is_some());
    }

    #[test]
    fn unique_old_version_and_legacy() {
        let mut c = ctx();
        c.unique = Some(uq(None, Some("No longer obtainable"), true, 1, 1));
        let a = advise(&AdviceInput { rarity: Some("Unique".into()), ..base() }, &c);
        assert_eq!(a.reasons[0], "2 dòng khác bản hiện tại — có thể là bản cũ, giá chợ có thể lệch");
        assert!(a.reasons.contains(&"Unique: không còn rơi · legacy".to_string()), "{:?}", a.reasons);
        let mut none = uq(None, None, false, 2, 0);
        none.matched = 0;
        c.unique = Some(none);
        let a = advise(&AdviceInput { rarity: Some("Unique".into()), ..base() }, &c);
        assert!(!a.reasons.iter().any(|r| r.contains("bản cũ")), "{:?}", a.reasons);
        c.unique = Some(uq(Some(50.0), None, false, 0, 1));
        let a = advise(&AdviceInput { rarity: Some("Unique".into()), corrupted: true, ..base() }, &c);
        assert!(a.reasons.iter().any(|r| r.contains("(do Corrupted?)")), "{:?}", a.reasons);
        // Không có unique → không đổi.
        let a = advise(&base(), &ctx());
        assert!(a.unique.is_none() && !a.reasons.iter().any(|r| r.starts_with("Unique")));
    }

    #[test]
    fn fmt_ex_digits() {
        assert_eq!(fmt_ex(0.45), "0.45");
        assert_eq!(fmt_ex(0.05), "0.050");
        assert_eq!(fmt_ex(0.0), "0.0");
        assert_eq!(fmt_ex(3.27), "3.3");
        assert_eq!(fmt_ex(12.6), "13");
    }

    fn ctx() -> Ctx {
        let mut rates = HashMap::new();
        rates.insert("exalted".to_string(), 1.0);
        rates.insert("divine".to_string(), 40.0);
        Ctx { char_level: Some(30), sell_threshold_ex: 1.0, keep_gain_pct: 1.0, rates, rates_days: None, unique: None }
    }

    fn base() -> AdviceInput {
        AdviceInput {
            rarity: Some("Rare".into()),
            item_class: "Rings".into(),
            currency: false,
            corrupted: false,
            req_level: None,
            impact: None,
            price: None,
            stack_value_ex: None,
            name: None,
            explicits: vec![],
        }
    }

    fn im(dps: f64, ehp: f64) -> Option<Impact> {
        Some(Impact { slot: "Ring 1".into(), dps_pct: dps, ehp_pct: ehp })
    }

    fn pr(low: f64, med: f64, cur: &str, total: u64) -> Option<PriceIn> {
        let a = |x| Some(Amount { amount: x, currency: cur.into() });
        Some(PriceIn { cheapest: a(low), median: a(med), total })
    }

    fn check_end(a: &Advice) {
        assert!(a.reasons.len() <= 3);
    }

    #[test]
    fn currency_keep() {
        let mut i = base();
        i.currency = true;
        i.stack_value_ex = Some(12.4);
        let a = advise(&i, &ctx());
        assert_eq!((a.verdict.as_str(), a.tone.as_str()), ("keep", "dim"));
        assert_eq!(a.reasons, vec!["≈ 12 Ex"]);
    }

    #[test]
    fn wear_now() {
        let mut i = base();
        i.impact = im(5.0, 2.0);
        i.req_level = Some(20);
        let a = advise(&i, &ctx());
        assert_eq!(a.verdict, "wear");
        assert_eq!(a.label, "Mặc ngay");
        assert!(a.reasons.is_empty(), "giao diện đã hiện DPS/EHP: {:?}", a.reasons);
        check_end(&a);
    }

    #[test]
    fn wear_later() {
        let mut i = base();
        i.impact = im(5.0, 0.0);
        i.req_level = Some(45);
        let a = advise(&i, &ctx());
        assert_eq!(a.verdict, "wear_later");
        assert_eq!(a.label, "Giữ — mặc ở lv 45");
        check_end(&a);
    }

    #[test]
    fn consider_mixed() {
        let mut i = base();
        i.impact = im(6.0, -3.0);
        i.price = pr(2.0, 3.0, "exalted", 10);
        let a = advise(&i, &ctx());
        assert_eq!(a.verdict, "consider");
        assert_eq!(a.tone, "amber");
        assert_eq!(a.price_low_ex, Some(2.0));
        assert_eq!(a.reasons, vec!["Giá chợ ≈ 2.0–3.0 Ex"]);
        check_end(&a);
    }

    #[test]
    fn sell_range_and_single() {
        let mut i = base();
        i.impact = im(0.0, 0.0);
        i.price = pr(2.0, 4.0, "exalted", 10);
        let a = advise(&i, &ctx());
        assert_eq!(a.verdict, "sell");
        assert_eq!(a.label, "Bán ~2.0–4.0 Ex");
        assert_eq!(a.tone, "gold");
        assert_eq!(a.reasons[0], "Không lợi cho build (Ring 1)");
        i.price = pr(50.0, 50.0, "exalted", 10);
        assert_eq!(advise(&i, &ctx()).label, "Bán ~50 Ex");
        i.price = pr(0.5, 0.25, "divine", 10); // 20–10 Ex, đảm bảo low ≤ high
        let a = advise(&i, &ctx());
        assert_eq!((a.price_low_ex, a.price_high_ex), (Some(10.0), Some(20.0)));
    }

    #[test]
    fn vendor_below_threshold() {
        let mut i = base();
        i.price = pr(0.2, 0.5, "exalted", 10);
        let a = advise(&i, &ctx());
        assert_eq!(a.verdict, "vendor");
        assert_eq!(a.label, "Bán NPC");
        assert!(a.reasons[0].contains("< ngưỡng 1.0 Ex"));
        check_end(&a);
    }

    #[test]
    fn need_price() {
        let a = advise(&base(), &ctx());
        assert_eq!(a.verdict, "need_price");
        assert_eq!(a.reasons, vec!["Chưa so với build"]);
        assert!(advise(&AdviceInput { item_class: "Waystones".into(), ..base() }, &ctx()).reasons.is_empty());
    }

    #[test]
    fn missing_rate() {
        let mut i = base();
        i.price = pr(1.0, 2.0, "chaos", 10);
        let a = advise(&i, &ctx());
        assert_eq!(a.verdict, "need_price");
        assert!(a.reasons[0].starts_with("Chưa có tỉ giá chaos"));
        check_end(&a);
    }

    #[test]
    fn old_rates_are_flagged_only_when_used() {
        let mut c = ctx();
        c.rates_days = Some(3);
        let old = |cur| advise(&AdviceInput { price: pr(1.0, 2.0, cur, 10), ..base() }, &c).reasons.iter().any(|r| r.contains("cũ 3 ngày"));
        assert!(old("divine") && !old("exalted"));
    }

    #[test]
    fn few_listings() {
        let mut i = base();
        i.price = pr(5.0, 6.0, "exalted", 2);
        let a = advise(&i, &ctx());
        assert_eq!(a.verdict, "sell");
        assert!(a.reasons.contains(&"Chỉ 2 tin — giá chỉ ước".to_string()));
    }

    #[test]
    fn corrupted_reason_and_cap() {
        let mut i = base();
        i.corrupted = true;
        i.price = pr(5.0, 6.0, "exalted", 10);
        let a = advise(&i, &ctx());
        assert_eq!(a.reasons.last().unwrap(), "Corrupted — không craft thêm được");
        // consider có nhiều lý do → vẫn tối đa 3
        i.impact = im(6.0, -3.0);
        check_end(&advise(&i, &ctx()));
    }

    #[test]
    fn neutral_not_wear_with_zero_threshold() {
        let mut i = base();
        i.impact = im(0.0, 0.0);
        let mut c = ctx();
        c.keep_gain_pct = 0.0;
        let a = advise(&i, &c);
        assert_eq!(a.verdict, "need_price");
    }
}
