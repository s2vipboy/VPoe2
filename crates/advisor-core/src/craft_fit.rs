//! Reconcile a pob2 `craft plan-v2` route with the user's inventory. Quantities are estimates
//! derived from pob2 hit probabilities; nothing here simulates the game.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct FitError(pub String);

impl fmt::Display for FitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FitError {}

pub type Result<T> = std::result::Result<T, FitError>;

fn err<T>(s: impl Into<String>) -> Result<T> {
    Err(FitError(s.into()))
}

// ---------- plan (pob2 craft plan-v2 envelope) ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MissBranch {
    pub outcome_stage: String,
    pub probability: f64,
    pub recovery_action: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Step {
    pub step_index: u32,
    pub stage: String,
    pub action: String,
    pub omens: Vec<String>,
    pub goal: String,
    pub step_cost_ex: f64,
    pub hit_probability: f64,
    pub on_miss: String,
    pub miss_branches: Vec<MissBranch>,
    pub weight_confidence: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Route {
    pub profile_id: String,
    pub expected_cost_ex: f64,
    pub expected_cost_div: Option<f64>,
    #[serde(rename = "p50CostEx")]
    pub p50_cost_ex: Option<f64>,
    #[serde(rename = "p80CostEx")]
    pub p80_cost_ex: Option<f64>,
    #[serde(rename = "p95CostEx")]
    pub p95_cost_ex: Option<f64>,
    pub expected_clicks: f64,
    pub expected_restarts: f64,
    pub weight_confidence: String,
    pub policy_steps: Vec<Step>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CraftPlan {
    pub ok: bool,
    pub code: Option<String>,
    pub error: Option<String>,
    pub base_type: String,
    pub ilvl: u32,
    pub must_have_targets: Vec<String>,
    pub recommended_profile: Option<String>,
    pub verdict: Option<String>,
    pub feasible: bool,
    pub infeasible_reason: Option<String>,
    pub warnings: Vec<String>,
    pub routes: Vec<Route>,
}

/// Parse the first non-empty line of pob2's `--json --compact` output.
pub fn parse_plan(text: &str) -> Result<CraftPlan> {
    let line = text
        .trim_start_matches('\u{feff}')
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    serde_json::from_str(line).map_err(|e| FitError(format!("plan JSON: {e}")))
}

// ---------- inventory ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurrencyEntry {
    pub name: String,
    pub count: u32,
    pub source: String,
    pub read_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ItemEntry {
    pub text: String,
    pub note: Option<String>,
    pub source: String,
    pub read_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Inventory {
    pub league: Option<String>,
    pub updated_at: Option<String>,
    pub currency: Vec<CurrencyEntry>,
    pub items: Vec<ItemEntry>,
}

impl Inventory {
    pub fn from_json(s: &str) -> Result<Self> {
        serde_json::from_str(s.trim_start_matches('\u{feff}'))
            .map_err(|e| FitError(format!("inventory JSON: {e}")))
    }
}

// ---------- report ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepRow {
    pub index: u32,
    pub uses: Vec<String>,
    pub goal: String,
    pub probability: f64,
    pub on_miss: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeedRow {
    pub name: String,
    pub need_lucky: f64,
    pub need_expected: f64,
    pub have: u32,
    /// `enough` | `if_lucky` | `missing`
    pub status: String,
    /// ceil(need_expected) - have when status is `missing`, else 0
    pub missing: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FitReport {
    pub base_type: String,
    pub ilvl: u32,
    pub profile_id: String,
    pub targets: Vec<String>,
    pub expected_cost_ex: f64,
    pub expected_cost_div: Option<f64>,
    pub p50_cost_ex: Option<f64>,
    pub p80_cost_ex: Option<f64>,
    pub p95_cost_ex: Option<f64>,
    pub expected_clicks: f64,
    pub expected_restarts: f64,
    pub weight_confidence: String,
    pub rate_ex_per_div: Option<f64>,
    pub steps: Vec<StepRow>,
    pub needs: Vec<NeedRow>,
    pub have_ex_equivalent: f64,
    /// `p80` | `expected` | `short`
    pub wealth_verdict: String,
    pub shortfalls: Vec<(String, u32)>,
    pub warnings: Vec<String>,
}

// ---------- time ----------

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// RFC3339 (`Z` or `±HH:MM` offset, optional fraction) to unix seconds.
pub fn parse_rfc3339(s: &str) -> Option<i64> {
    let s = s.trim();
    let b = s.as_bytes();
    if b.len() < 20 || !s.is_ascii() {
        return None;
    }
    let num = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    if b[4] != b'-' || b[7] != b'-' || !(b[10] == b'T' || b[10] == b't' || b[10] == b' ') {
        return None;
    }
    if b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, sec) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || sec > 60 {
        return None;
    }
    let mut i = 19;
    if b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    let off = match b.get(i)? {
        b'Z' | b'z' if i + 1 == b.len() => 0,
        b'+' | b'-' if b.len() == i + 6 && b[i + 3] == b':' => {
            let oh = num(i + 1, i + 3)?;
            let om = num(i + 4, i + 6)?;
            let v = oh * 3600 + om * 60;
            if b[i] == b'+' {
                v
            } else {
                -v
            }
        }
        _ => return None,
    };
    Some(days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + sec - off)
}

// ---------- fit ----------

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| !c.is_ascii() && !c.is_alphabetic() || ('\u{4e00}'..='\u{9fff}').contains(&c))
}

fn split_items(s: &str) -> Vec<String> {
    s.split(" + ")
        .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|p| !p.is_empty())
        .collect()
}

struct Acc {
    rows: Vec<(String, f64, f64)>, // display name, lucky, expected
}

impl Acc {
    fn add(&mut self, name: &str, lucky: f64, expected: f64) {
        let key = norm(name);
        if let Some(r) = self.rows.iter_mut().find(|r| norm(&r.0) == key) {
            r.1 += lucky;
            r.2 += expected;
        } else {
            self.rows.push((name.to_owned(), lucky, expected));
        }
    }
}

const RESTART: &str = "止损重开";
const DETERMINISTIC: &str = "确定性推进";
const RESTART_VI: &str = "bỏ, làm lại với base trắng mới";
const DETERMINISTIC_VI: &str = "chắc chắn, không có nhánh trượt";

fn recovery_vi(r: &str) -> String {
    if r.contains(RESTART) {
        RESTART_VI.into()
    } else {
        r.to_owned()
    }
}

fn on_miss_vi(st: &Step) -> String {
    if st.on_miss.contains(DETERMINISTIC) {
        DETERMINISTIC_VI.into()
    } else if !st.miss_branches.is_empty() {
        st.miss_branches
            .iter()
            .map(|b| {
                format!(
                    "{} ({}%): {}",
                    b.outcome_stage,
                    fmt_pct(b.probability),
                    recovery_vi(&b.recovery_action)
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    } else if st.on_miss.contains(RESTART) {
        RESTART_VI.into()
    } else {
        st.on_miss.clone()
    }
}

fn fmt_pct(p: f64) -> String {
    let v = format!("{:.1}", p * 100.0);
    v.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn is_blank_base(text: &str, base: &str) -> bool {
    let t = text.to_lowercase();
    t.contains(&base.to_lowercase())
        && !t.contains("rarity: rare")
        && !t.contains("rarity: magic")
}

pub fn fit(
    plan: &CraftPlan,
    route_id: Option<&str>,
    inv: &Inventory,
    rate: Option<f64>,
    now: i64,
) -> Result<FitReport> {
    if !plan.ok {
        return err(format!(
            "{}: {}",
            plan.code.as_deref().unwrap_or("plan_error"),
            plan.error.as_deref().unwrap_or("pob2 trả về ok=false")
        ));
    }
    if !plan.feasible {
        return err(format!(
            "lộ trình không khả thi: {}",
            plan.infeasible_reason.as_deref().unwrap_or("không rõ lý do")
        ));
    }
    let wanted = route_id.or(plan.recommended_profile.as_deref());
    let route = match wanted {
        Some(id) => plan.routes.iter().find(|r| r.profile_id == id),
        None => plan.routes.first(),
    };
    let Some(route) = route else {
        let ids: Vec<&str> = plan.routes.iter().map(|r| r.profile_id.as_str()).collect();
        return err(format!(
            "không tìm thấy route `{}`; có: {}",
            wanted.unwrap_or("(không có)"),
            ids.join(", ")
        ));
    };

    let mut warnings: Vec<String> = plan.warnings.clone();
    let mut acc = Acc { rows: Vec::new() };
    let mut steps = Vec::new();
    // 1/p per step over-counts when a miss is salvaged instead of retried (min_clicks routes);
    // rescale so the total number of clicks matches pob2's expectedClicks.
    let mut raw_clicks = 0.0_f64;
    for st in &route.policy_steps {
        let mut uses = split_items(&st.action);
        for o in &st.omens {
            if !uses.iter().any(|u| norm(u) == norm(o)) {
                uses.push(o.clone());
            }
        }
        let attempts = if st.hit_probability > 0.0 {
            1.0 / st.hit_probability
        } else {
            warnings.push(format!(
                "bước {}: hitProbability <= 0, coi như 1 lần thử",
                st.step_index
            ));
            1.0
        };
        for u in &uses {
            acc.add(u, 1.0, attempts);
        }
        raw_clicks += attempts;
        for b in &st.miss_branches {
            if b.recovery_action.contains(RESTART) || has_cjk(&b.recovery_action) {
                continue;
            }
            let n = (attempts - 1.0) * b.probability;
            raw_clicks += n;
            for m in split_items(&b.recovery_action) {
                acc.add(&m, 0.0, n);
            }
        }
        steps.push(StepRow {
            index: st.step_index,
            uses,
            goal: st.goal.clone(),
            probability: st.hit_probability,
            on_miss: on_miss_vi(st),
        });
    }
    let base_name = format!("{} (base trắng)", plan.base_type);
    let base_have = inv
        .items
        .iter()
        .filter(|i| is_blank_base(&i.text, &plan.base_type))
        .count() as u32;
    let mut needs: Vec<NeedRow> = Vec::new();
    let mut push = |name: String, lucky: f64, expected: f64, have: u32| {
        let (status, missing) = if f64::from(have) >= expected - 1e-9 {
            ("enough", 0)
        } else if f64::from(have) >= lucky {
            ("if_lucky", 0)
        } else {
            ("missing", (expected.ceil() as u32).saturating_sub(have))
        };
        needs.push(NeedRow {
            name,
            need_lucky: lucky,
            need_expected: expected,
            have,
            status: status.into(),
            missing,
        });
    };
    push(base_name, 1.0, 1.0 + route.expected_restarts, base_have);
    let scale = if route.expected_clicks > 0.0 && raw_clicks > 0.0 {
        route.expected_clicks / raw_clicks
    } else {
        1.0
    };
    for (name, lucky, expected) in acc.rows {
        let expected = (expected * scale).max(lucky);
        let key = norm(&name);
        let have: u32 = inv
            .currency
            .iter()
            .filter(|c| norm(&c.name) == key)
            .map(|c| c.count)
            .sum();
        push(name, lucky, expected, have);
    }

    let count_of = |n: &str| -> f64 {
        inv.currency
            .iter()
            .filter(|c| norm(&c.name) == n)
            .map(|c| f64::from(c.count))
            .sum()
    };
    let rate = rate.filter(|r| *r > 0.0).or_else(|| match route.expected_cost_div {
        Some(d) if d > 0.0 && route.expected_cost_ex > 0.0 => Some(route.expected_cost_ex / d),
        _ => None,
    });
    let have_ex = count_of("exalted orb") + rate.map_or(0.0, |r| count_of("divine orb") * r);
    let wealth = if route.p80_cost_ex.is_some_and(|p| have_ex >= p) {
        "p80"
    } else if have_ex >= route.expected_cost_ex {
        "expected"
    } else {
        "short"
    };

    let mut stale: Vec<String> = Vec::new();
    let all = inv
        .currency
        .iter()
        .map(|c| (c.name.clone(), &c.read_at))
        .chain(
            inv.items
                .iter()
                .map(|i| (i.text.lines().find(|l| !l.starts_with("Item Class")).unwrap_or("item").trim().to_owned(), &i.read_at)),
        );
    for (name, read_at) in all {
        match parse_rfc3339(read_at) {
            Some(t) if now - t > 86_400 => stale.push(name),
            Some(_) => {}
            None => stale.push(format!("{name} (readAt không đọc được)")),
        }
    }
    if !stale.is_empty() {
        warnings.push(format!(
            "số liệu kho cũ, kiểm lại trong game: {}",
            stale.join(", ")
        ));
    }

    let shortfalls = needs
        .iter()
        .filter(|n| n.status == "missing")
        .map(|n| (n.name.clone(), n.missing))
        .collect();
    Ok(FitReport {
        base_type: plan.base_type.clone(),
        ilvl: plan.ilvl,
        profile_id: route.profile_id.clone(),
        targets: plan.must_have_targets.clone(),
        expected_cost_ex: route.expected_cost_ex,
        expected_cost_div: route
            .expected_cost_div
            .or_else(|| rate.map(|r| route.expected_cost_ex / r)),
        p50_cost_ex: route.p50_cost_ex,
        p80_cost_ex: route.p80_cost_ex,
        p95_cost_ex: route.p95_cost_ex,
        expected_clicks: route.expected_clicks,
        expected_restarts: route.expected_restarts,
        weight_confidence: route.weight_confidence.clone(),
        rate_ex_per_div: rate,
        steps,
        needs,
        have_ex_equivalent: have_ex,
        wealth_verdict: wealth.into(),
        shortfalls,
        warnings,
    })
}

// ---------- markdown ----------

fn cell(s: &str) -> String {
    s.replace('|', "/").replace('\n', " ")
}

fn n1(x: f64) -> String {
    let v = format!("{x:.1}");
    v.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub fn render_fit_markdown_vi(r: &FitReport) -> String {
    let mut o = String::new();
    o += &format!(
        "# Craft-fit: {} (ilvl {}) — lộ trình `{}`\n",
        r.base_type, r.ilvl, r.profile_id
    );
    o += &format!("Mục tiêu: {}\n", r.targets.join("; "));
    let opt = |l: &str, v: Option<f64>| v.map_or(String::new(), |v| format!(" · {l} {} Ex", n1(v)));
    let div = r
        .expected_cost_div
        .map_or(String::new(), |d| format!(" (~{} Div)", n1(d)));
    o += &format!(
        "Chi phí (pob2, xấp xỉ): kỳ vọng {} Ex{div}{}{}{} · ~{} lần bấm · ~{} lần làm lại\n",
        n1(r.expected_cost_ex),
        opt("P50", r.p50_cost_ex),
        opt("P80", r.p80_cost_ex),
        opt("P95", r.p95_cost_ex),
        n1(r.expected_clicks),
        n1(r.expected_restarts),
    );
    o += &format!(
        "Độ tin cậy trọng số: {} (unmeasured = 1.0 chưa có số chính thức)\n\n",
        r.weight_confidence
    );
    o += "| bước | dùng | mục tiêu | xác suất | nếu trượt |\n|---|---|---|---|---|\n";
    for s in &r.steps {
        o += &format!(
            "| {} | {} | {} | {}% | {} |\n",
            s.index,
            cell(&s.uses.join(" + ")),
            cell(&s.goal),
            fmt_pct(s.probability),
            cell(&s.on_miss)
        );
    }
    o += "\n| món | cần (may mắn) | cần (kỳ vọng) | đang có | trạng thái |\n|---|---|---|---|---|\n";
    for n in &r.needs {
        let st = match n.status.as_str() {
            "enough" => "đủ".to_owned(),
            "if_lucky" => "đủ nếu may".to_owned(),
            _ => format!("thiếu {}", n.missing),
        };
        o += &format!(
            "| {} | {} | {} | {} | {} |\n",
            cell(&n.name),
            n.need_lucky.ceil(),
            n.need_expected.ceil(),
            n.have,
            st
        );
    }
    let verdict = match r.wealth_verdict.as_str() {
        "p80" => "đủ tiền cho P80",
        "expected" => "đủ cho kỳ vọng, chưa đủ P80",
        _ => "chưa đủ",
    };
    let rate_note = match r.rate_ex_per_div {
        Some(v) => format!("Divine quy đổi theo tỷ giá {} Ex/Div", n1(v)),
        None => "không có tỷ giá nên không quy đổi Divine".into(),
    };
    o += &format!(
        "\nTiền: có ~{} Ex tương đương ({rate_note}; Chaos Orb bỏ qua vì không có tỷ giá) → {verdict}.\n",
        n1(r.have_ex_equivalent)
    );
    if r.shortfalls.is_empty() {
        o += "Phải mua thêm: không.\n";
    } else {
        let l: Vec<String> = r.shortfalls.iter().map(|(n, c)| format!("{n} ×{c}")).collect();
        o += &format!("Phải mua thêm: {}.\n", l.join(", "));
    }
    if r.warnings.is_empty() {
        o += "Cảnh báo: không.\n";
    } else {
        o += "Cảnh báo:\n";
        for w in &r.warnings {
            o += &format!("- {}\n", w.replace('\n', " "));
        }
    }
    o += "Ghi chú: số lượng là ước lượng từ xác suất của pob2 (chia lại cho khớp số lần bấm kỳ vọng của lộ trình), không phải con số chắc chắn. Base trắng đếm xấp xỉ: item trong kho có tên base và không phải Rare/Magic.\n";
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = include_str!("../tests/fixtures/craft_plan_v2.json");
    const INV: &str = include_str!("../tests/fixtures/inventory_sample.json");

    fn now() -> i64 {
        parse_rfc3339("2026-12-12T12:00:00Z").unwrap()
    }

    fn report() -> FitReport {
        let p = parse_plan(PLAN).unwrap();
        fit(&p, None, &Inventory::from_json(INV).unwrap(), None, now()).unwrap()
    }

    fn need<'a>(r: &'a FitReport, n: &str) -> &'a NeedRow {
        r.needs.iter().find(|x| x.name == n).unwrap()
    }

    #[test]
    fn rfc3339() {
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_rfc3339("1970-01-01T01:00:00+01:00"), Some(0));
        assert_eq!(parse_rfc3339("garbage"), None);
    }

    #[test]
    fn default_route_and_unknown_route() {
        let p = parse_plan(PLAN).unwrap();
        let inv = Inventory::from_json(INV).unwrap();
        assert_eq!(fit(&p, None, &inv, None, now()).unwrap().profile_id, "safe_steady");
        let e = fit(&p, Some("nope"), &inv, None, now()).unwrap_err().0;
        assert!(e.contains("safe_steady") && e.contains("min_cost"), "{e}");
    }

    #[test]
    fn quantities() {
        let r = report();
        // raw: 1/p transmutes + salvaged misses + 1 essence, rescaled to pob2's expectedClicks (21.4)
        let tr = 1.0 / 0.045455;
        let aug = (tr - 1.0) * 0.5682;
        let scale = 21.4 / (tr + aug + 1.0);
        let t = need(&r, "Greater Orb of Transmutation");
        assert!((t.need_expected - tr * scale).abs() < 0.01, "{}", t.need_expected);
        let a = need(&r, "Orb of Augmentation");
        assert!((a.need_expected - aug * scale).abs() < 0.01, "{}", a.need_expected);
        // never below the lucky path
        let e = need(&r, "Essence of Abrasion");
        assert!((e.need_expected - 1.0).abs() < 1e-9);
        let b = need(&r, "Dread Longsword (base trắng)");
        assert!((b.need_expected - 10.6).abs() < 1e-9);
    }

    #[test]
    fn statuses() {
        let r = report();
        assert_eq!(need(&r, "Greater Orb of Transmutation").status, "if_lucky");
        let e = need(&r, "Essence of Abrasion");
        assert_eq!((e.status.as_str(), e.missing), ("missing", 1));
        assert_eq!(need(&r, "Dread Longsword (base trắng)").have, 1);
    }

    #[test]
    fn wealth() {
        let r = report();
        let rate = 27.88 / 0.594;
        assert!((r.rate_ex_per_div.unwrap() - rate).abs() < 1e-9);
        assert!((r.have_ex_equivalent - (20.0 + rate)).abs() < 1e-6);
        // 20 + 46.9 = 66.9 >= P80 45.15
        assert_eq!(r.wealth_verdict, "p80");
    }

    #[test]
    fn errors_and_stale() {
        let mut p = parse_plan(PLAN).unwrap();
        let mut inv = Inventory::from_json(INV).unwrap();
        let ok = fit(&p, None, &inv, None, now()).unwrap();
        assert!(!ok.warnings.iter().any(|w| w.contains("kho cũ")));
        inv.currency[0].read_at = "2026-12-10T00:00:00Z".into();
        let r = fit(&p, None, &inv, None, now()).unwrap();
        assert!(r.warnings.iter().any(|w| w.contains("kho cũ")));
        p.ok = false;
        p.code = Some("bad".into());
        p.error = Some("boom".into());
        assert_eq!(fit(&p, None, &inv, None, now()).unwrap_err().0, "bad: boom");
        let q = parse_plan(r#"{"ok":false,"code":"x","error":"y"}"#).unwrap();
        assert!(fit(&q, None, &inv, None, now()).is_err());
    }

    #[test]
    fn markdown() {
        let md = render_fit_markdown_vi(&report());
        assert!(md.contains("| bước | dùng |"));
        assert!(md.contains("| món | cần (may mắn)"));
        assert!(md.contains("bỏ, làm lại với base trắng mới"));
        assert!(!md.contains("止损重开"));
        assert!(md.contains("thiếu 1"));
    }
}
