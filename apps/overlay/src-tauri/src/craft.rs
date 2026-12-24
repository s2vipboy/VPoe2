// SPDX-License-Identifier: GPL-3.0-or-later
//! Hướng dẫn craft: `<build_dir>/craft/<id>.md` + `<id>.plan.json` (fit theo kho) + `<id>.target.json`.

use crate::check::{pob2_err, write_temp};
use crate::prices::{self, PriceCache};
use advisor_core::{FitReport, Inventory, PriceMap, Pricing, RouteOption};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CraftTarget {
    pub slot: String,
    pub base: String,
    pub ilvl: u32,
    pub want: Vec<String>,
    pub flex: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftGuide {
    pub id: String,
    pub title: String,
    pub markdown: String,
    pub fit: Option<FitReport>,
    pub fit_error: Option<String>,
    pub target: Option<CraftTarget>,
    pub pricing: Option<Pricing>,
}

fn read_json(p: &Path) -> Option<String> {
    std::fs::read_to_string(p).ok().map(|t| t.trim_start_matches('\u{feff}').to_owned())
}

pub fn title_of(md: &str, fallback: &str) -> String {
    md.lines()
        .find_map(|l| l.strip_prefix('#').map(|r| r.trim_start_matches('#').trim().to_owned()))
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

/// Giá poe.ninja/chợ đã cache (Ex mỗi đơn vị) cho các tên currency; tên không nhận ra hoặc chưa có giá thì bỏ qua.
pub fn price_map<'a>(cache: &PriceCache, names: impl Iterator<Item = &'a str>) -> PriceMap {
    let mut m = PriceMap::new();
    for n in names {
        let Some(id) = prices::id_for_name(n) else { continue };
        let unit = if id == "exalted" { Some(1.0) } else { cache.rates.get(id).map(|r| r.exalted) };
        if let Some(u) = unit.filter(|u| *u > 0.0) {
            m.insert(advisor_core::price_key(n), u);
        }
    }
    m
}

/// Quy đổi giá cho kế hoạch: bảng thiếu → Ex/Div, vốn toàn kho, phương án rẻ nhất theo P50.
fn pricing_for(plan: &advisor_core::CraftPlan, fit: &FitReport, inv: &Inventory, rate: Option<f64>, now: i64, cache: &PriceCache) -> Pricing {
    let mut options = Vec::new();
    let mut names: Vec<String> = inv.currency.iter().map(|c| c.name.clone()).collect();
    names.extend(fit.needs.iter().map(|n| n.name.clone()));
    let mut fits: Vec<FitReport> = Vec::new();
    for route in &plan.routes {
        if let Ok(r) = advisor_core::fit(plan, Some(&route.profile_id), inv, rate, now) {
            names.extend(r.needs.iter().map(|n| n.name.clone()));
            fits.push(r);
        }
    }
    let prices = price_map(cache, names.iter().map(String::as_str));
    for r in &fits {
        let (_, buy_ex, unpriced) = advisor_core::price_needs(r, &prices);
        options.push(RouteOption {
            profile_id: r.profile_id.clone(),
            p50_ex: r.p50_cost_ex.unwrap_or(r.expected_cost_ex),
            p80_ex: r.p80_cost_ex,
            buy_ex,
            buy_partial: !unpriced.is_empty(),
        });
    }
    let div_ex = cache.rates.get("divine").map(|r| r.exalted).filter(|d| *d > 0.0);
    advisor_core::price_report(fit, inv, &prices, div_ex, options)
}

pub fn list(build_dir: &Path, inv: &Inventory, rate: Option<f64>, now: i64, cache: &PriceCache) -> Result<Vec<CraftGuide>, String> {
    let dir = build_dir.join("craft");
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut guides = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let Some(id) = p.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else {
            continue;
        };
        let markdown = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let mut pricing = None;
        let (fit, fit_error) = match read_json(&dir.join(format!("{id}.plan.json"))) {
            None => (None, None),
            Some(t) => match advisor_core::parse_plan(&t)
                .and_then(|plan| advisor_core::fit(&plan, None, inv, rate, now).map(|r| (plan, r)))
            {
                Ok((plan, r)) => {
                    pricing = Some(pricing_for(&plan, &r, inv, rate, now, cache));
                    (Some(r), None)
                }
                Err(e) => (None, Some(e.0)),
            },
        };
        let target = read_json(&dir.join(format!("{id}.target.json"))).and_then(|t| serde_json::from_str(&t).ok());
        guides.push(CraftGuide { title: title_of(&markdown, &id), id, markdown, fit, fit_error, target, pricing });
    }
    guides.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(guides)
}

/// Chỉ cho id là tên file đơn giản (không có đường dẫn).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) && !id.contains("..")
}

/// `pob2 craft next-v2 --file <tmp> --want <w>... [--flex <f>...]` (+ `--json --compact` do pob2-client).
///
/// Đã chạy tay với `crates/item-text/tests/fixtures/knight_cs_1_weapon1.txt`: envelope `{ok, game, engine:"ssp_v2", patch, baseType,
/// baseSlug, ilvl, mustHaveTargets[], flexibleGoalsSummary[], feasible, infeasibleReason, recommendedProfile,
/// verdict (vd "stop_loss_restart"), routes[] (3 tuyến: profileId, profileLabel, expectedCostEx/Div, p50/p80/p95CostEx,
/// expectedClicks, expectedRestarts, gateTier, weightConfidence, policySteps[] {stepIndex, stage, action, omens, goal,
/// stepCostEx, hitProbability, onMiss, missBranches}, riskSummary), buyPriceEx, buyVsCraft, modelNotes, warnings, ...}`.
pub fn next_blocking(cache_dir: &Path, target: &CraftTarget, text: &str) -> Result<Value, String> {
    if target.want.is_empty() && target.flex.is_empty() {
        return Err("target không có want/flex".into());
    }
    let tmp = write_temp(cache_dir, "craft", text)?;
    let tmp_s = tmp.to_string_lossy().into_owned();
    let mut args: Vec<&str> = vec!["craft", "next-v2", "--file", &tmp_s];
    for w in &target.want {
        args.extend(["--want", w]);
    }
    for f in &target.flex {
        args.extend(["--flex", f]);
    }
    let r = crate::pob2svc::with_pob(|p| p.run(&args, Duration::from_secs(120)).map_err(pob2_err));
    let _ = std::fs::remove_file(&tmp);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_and_id() {
        assert_eq!(title_of("intro\n# Vũ khí 1\n## x", "id"), "Vũ khí 1");
        assert_eq!(title_of("no heading", "id"), "id");
        assert!(valid_id("weapon-1"));
        assert!(!valid_id("../x"));
        assert!(!valid_id(""));
    }

    #[test]
    fn lists_real_craft_dir() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/knight_cs");
        let inv = Inventory::default();
        let g = list(&root, &inv, Some(43.1), 1_800_000_000, &PriceCache::default()).unwrap();
        let w = g.iter().find(|g| g.id == "weapon-1").expect("weapon-1");
        assert!(!w.title.is_empty());
        assert_eq!(w.target.as_ref().map(|t| t.slot.as_str()), Some("Weapon 1"));
        assert!(w.fit.is_some() || w.fit_error.is_some());
    }
}
