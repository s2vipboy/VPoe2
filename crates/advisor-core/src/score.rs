use crate::types::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const AXES: [&str; 5] = [
    "boss_damage",
    "survivability",
    "clear_speed",
    "league_start",
    "simplicity",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ranked {
    pub id: String,
    pub name: String,
    /// 0-100, one decimal
    pub total: f64,
    pub axes: BTreeMap<String, Option<f64>>,
    /// (reason, factor) pairs applied to the weighted mean
    pub multipliers: Vec<(String, f64)>,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreReport {
    pub generated_at: String,
    pub requirements_digest: String,
    pub ranked: Vec<Ranked>,
    pub excluded: Vec<(String, String)>,
}

/// Current UTC time as RFC3339 (seconds precision).
pub fn now_rfc3339() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    rfc3339_from_unix(secs)
}

fn rfc3339_from_unix(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn digest(req: &Requirements) -> String {
    let s = serde_json::to_string(req).unwrap_or_default();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn eq_ci(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn log10_pos(x: Option<f64>) -> Option<f64> {
    x.filter(|v| *v > 0.0).map(f64::log10)
}

/// Min-max normalise `vals` (indexed like the input); `None` stays `None`; no spread -> 1.0.
fn normalise(vals: &[Option<f64>]) -> Vec<Option<f64>> {
    let present: Vec<f64> = vals.iter().flatten().copied().collect();
    let min = present.iter().copied().fold(f64::INFINITY, f64::min);
    let max = present.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    vals.iter()
        .map(|v| {
            v.map(|x| {
                if max - min > f64::EPSILON {
                    (x - min) / (max - min)
                } else {
                    1.0
                }
            })
        })
        .collect()
}

fn exclusion(req: &Requirements, c: &Candidate) -> Option<String> {
    if let Some(cl) = &req.classes {
        if cl
            .avoid
            .iter()
            .any(|a| eq_ci(a, &c.class) || eq_ci(a, &c.ascendancy))
        {
            return Some(format!(
                "lớp/ascendancy nằm trong danh sách tránh ({} / {})",
                c.class, c.ascendancy
            ));
        }
    }
    if !req.playstyle.contains(&Playstyle::Any)
        && !c.playstyle.iter().any(|p| req.playstyle.contains(p))
    {
        return Some("lối chơi không khớp yêu cầu".into());
    }
    if c.metrics.is_none() {
        return Some("chưa có số liệu pob2 (chạy `poe2adv collect`)".into());
    }
    None
}

pub fn score(req: &Requirements, cands: &[Candidate]) -> ScoreReport {
    let mut excluded = Vec::new();
    let mut elig: Vec<&Candidate> = Vec::new();
    for c in cands {
        match exclusion(req, c) {
            Some(r) => excluded.push((c.id.clone(), r)),
            None => elig.push(c),
        }
    }
    fn m(c: &Candidate) -> &Metrics {
        c.metrics.as_ref().expect("eligible has metrics")
    }

    let boss = normalise(
        &elig
            .iter()
            .map(|c| {
                let m = m(c);
                log10_pos(m.dps_conservative.or(m.dps))
            })
            .collect::<Vec<_>>(),
    );
    let ehp_n = normalise(
        &elig
            .iter()
            .map(|c| {
                let m = m(c);
                log10_pos(m.ehp_conservative.or(m.ehp))
            })
            .collect::<Vec<_>>(),
    );
    let hit_n = normalise(
        &elig
            .iter()
            .map(|c| {
                let m = m(c);
                let v = match (m.phys_max_hit, m.ele_max_hit) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                log10_pos(v)
            })
            .collect::<Vec<_>>(),
    );

    let mut ranked: Vec<Ranked> = Vec::new();
    for (i, c) in elig.iter().enumerate() {
        let met = m(c);
        let q = &c.qualitative;
        let mut flags: Vec<String> = Vec::new();
        let mut mults: Vec<(String, f64)> = Vec::new();

        let surv = {
            let parts: Vec<f64> = [ehp_n[i], hit_n[i]].into_iter().flatten().collect();
            if parts.is_empty() {
                None
            } else {
                let mut s = parts.iter().sum::<f64>() / parts.len() as f64;
                for r in [met.fire_res, met.cold_res, met.lightning_res]
                    .into_iter()
                    .flatten()
                {
                    if r < 75.0 {
                        s -= 0.1;
                    }
                }
                if met.chaos_res.is_some_and(|r| r < 0.0) {
                    s -= 0.05;
                }
                Some(s.clamp(0.0, 1.0))
            }
        };
        let mut ls = f64::from(q.league_start.min(5)) / 5.0;
        if req.budget.tier == Tier::Starter && !q.core_uniques.is_empty() {
            ls -= 0.2;
        }
        let mut axes: BTreeMap<String, Option<f64>> = BTreeMap::new();
        axes.insert("boss_damage".into(), boss[i]);
        axes.insert("survivability".into(), surv);
        axes.insert("clear_speed".into(), Some(f64::from(q.clear.min(5)) / 5.0));
        axes.insert("league_start".into(), Some(ls.clamp(0.0, 1.0)));
        axes.insert(
            "simplicity".into(),
            Some((1.0 - f64::from(q.buttons.saturating_sub(1)) / 5.0).clamp(0.0, 1.0)),
        );

        let (mut wsum, mut acc) = (0.0, 0.0);
        for a in AXES {
            let w = req.priorities.weight(a);
            match axes[a] {
                Some(v) => {
                    wsum += w;
                    acc += w * v;
                }
                None if w > 0.0 => flags.push(format!("missing: {a}")),
                None => {}
            }
        }
        let mut t = if wsum > 0.0 { acc / wsum } else { 0.0 };

        if let (Some(cap), Some(cost)) = (req.budget.divine, q.budget_divine) {
            if cost > 2.0 * cap {
                mults.push(("over 2x budget".into(), 0.6));
                flags.push("over budget".into());
            } else if cost > cap {
                mults.push(("over budget".into(), 0.85));
                flags.push("over budget".into());
            }
        } else if q.budget_divine.is_none() {
            flags.push("cost unknown".into());
        }
        if met.patch_mismatch {
            mults.push(("patch mismatch".into(), 0.9));
            flags.push("tree/patch older than 1.0 — numbers need review".into());
        }
        for (_, f) in &mults {
            t *= f;
        }
        if req.classes.as_ref().is_some_and(|cl| {
            cl.prefer
                .iter()
                .any(|p| eq_ci(p, &c.class) || eq_ci(p, &c.ascendancy))
        }) {
            t = (t + 0.05).min(1.0);
            flags.push("preferred class".into());
        }
        if met.red_text_required || met.red_text_core > 0 {
            flags.push(format!(
                "PoB2 cannot simulate {} core modifiers",
                met.red_text_core
            ));
        }
        if !q.unsimulated.is_empty() {
            flags.push(format!("unsimulated: {}", q.unsimulated.join(", ")));
        }
        if met.spirit_unreserved.is_some_and(|s| s < 0.0) {
            flags.push("negative unreserved Spirit".into());
        }

        ranked.push(Ranked {
            id: c.id.clone(),
            name: c.name.clone(),
            total: (t.clamp(0.0, 1.0) * 1000.0).round() / 10.0,
            axes,
            multipliers: mults,
            flags,
        });
    }
    ranked.sort_by(|a, b| {
        let bd = |r: &Ranked| r.axes.get("boss_damage").copied().flatten().unwrap_or(-1.0);
        b.total
            .total_cmp(&a.total)
            .then(bd(b).total_cmp(&bd(a)))
            .then(a.id.cmp(&b.id))
    });

    ScoreReport {
        generated_at: now_rfc3339(),
        requirements_digest: digest(req),
        ranked,
        excluded,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req() -> Requirements {
        Requirements::from_json(
            r#"{"league":{"mode":"softcore"},"playstyle":["melee"],
            "priorities":{"boss_damage":1,"survivability":1,"clear_speed":1,"league_start":1,"simplicity":1},
            "budget":{"tier":"mid","divine":10}}"#,
        )
        .unwrap()
    }

    fn cand(id: &str) -> Candidate {
        Candidate {
            id: id.into(),
            name: id.into(),
            class: "Warrior".into(),
            ascendancy: "Titan".into(),
            main_skill: "x".into(),
            playstyle: vec![Playstyle::Melee],
            guide_url: None,
            pob_source: "x".into(),
            qualitative: Qualitative {
                buttons: 1,
                league_start: 5,
                clear: 5,
                budget_divine: Some(1.0),
                core_uniques: vec![],
                unsimulated: vec![],
                notes: String::new(),
            },
            metrics: Some(Metrics {
                dps: Some(1000.0),
                ehp: Some(10_000.0),
                phys_max_hit: Some(5000.0),
                ele_max_hit: Some(5000.0),
                fire_res: Some(75.0),
                cold_res: Some(75.0),
                lightning_res: Some(75.0),
                chaos_res: Some(0.0),
                collected_at: "2026-01-01T00:00:00Z".into(),
                ..Metrics::default()
            }),
        }
    }

    fn only(req: &Requirements, c: Candidate) -> Ranked {
        score(req, &[c]).ranked.remove(0)
    }

    #[test]
    fn filter_avoid_playstyle_metrics() {
        let mut r = req();
        r.classes = Some(Classes { prefer: vec![], avoid: vec!["titan".into()] });
        let rep = score(&r, &[cand("a")]);
        assert!(rep.ranked.is_empty() && rep.excluded.len() == 1);

        let mut c = cand("b");
        c.playstyle = vec![Playstyle::Spell];
        assert_eq!(score(&req(), &[c.clone()]).excluded.len(), 1);
        let mut r2 = req();
        r2.playstyle = vec![Playstyle::Any];
        assert_eq!(score(&r2, &[c]).ranked.len(), 1);

        let mut c = cand("c");
        c.metrics = None;
        assert_eq!(score(&req(), &[c]).excluded.len(), 1);
    }

    #[test]
    fn single_candidate_boss_is_one() {
        let r = only(&req(), cand("a"));
        assert_eq!(r.axes["boss_damage"], Some(1.0));
        assert_eq!(r.axes["survivability"], Some(1.0));
        assert_eq!(r.total, 100.0);
    }

    #[test]
    fn boss_uses_conservative_and_normalises() {
        let mut a = cand("a");
        a.metrics.as_mut().unwrap().dps_conservative = Some(10.0);
        let mut b = cand("b");
        b.metrics.as_mut().unwrap().dps = Some(100_000.0);
        let rep = score(&req(), &[a, b]);
        let get = |id: &str| rep.ranked.iter().find(|r| r.id == id).unwrap().axes["boss_damage"];
        assert_eq!(get("a"), Some(0.0));
        assert_eq!(get("b"), Some(1.0));
    }

    #[test]
    fn survivability_penalties() {
        let mut c = cand("a");
        {
            let m = c.metrics.as_mut().unwrap();
            m.fire_res = Some(50.0);
            m.cold_res = Some(60.0);
            m.chaos_res = Some(-10.0);
        }
        let s = only(&req(), c).axes["survivability"].unwrap();
        assert!((s - (1.0 - 0.2 - 0.05)).abs() < 1e-9);
    }

    #[test]
    fn survivability_uses_min_of_phys_and_ele() {
        let a = cand("a");
        let mut b = cand("b");
        b.metrics.as_mut().unwrap().ele_max_hit = Some(500.0);
        let rep = score(&req(), &[a, b]);
        let s = |id: &str| rep.ranked.iter().find(|r| r.id == id).unwrap().axes["survivability"];
        assert_eq!(s("a"), Some(1.0));
        assert_eq!(s("b"), Some(0.5));
    }

    #[test]
    fn clear_simplicity_league_axes() {
        let mut c = cand("a");
        c.qualitative.clear = 3;
        c.qualitative.buttons = 4;
        c.qualitative.league_start = 4;
        let r = only(&req(), c.clone());
        assert!((r.axes["clear_speed"].unwrap() - 0.6).abs() < 1e-9);
        assert!((r.axes["simplicity"].unwrap() - 0.4).abs() < 1e-9);
        assert!((r.axes["league_start"].unwrap() - 0.8).abs() < 1e-9);
        let mut rq = req();
        rq.budget.tier = Tier::Starter;
        c.qualitative.core_uniques = vec!["Unique".into()];
        let r = only(&rq, c);
        assert!((r.axes["league_start"].unwrap() - 0.6).abs() < 1e-9);
    }

    #[test]
    fn missing_axis_redistributes() {
        let mut c = cand("a");
        {
            let m = c.metrics.as_mut().unwrap();
            m.dps = None;
        }
        c.qualitative.clear = 0;
        let r = only(&req(), c);
        assert_eq!(r.axes["boss_damage"], None);
        assert!(r.flags.contains(&"missing: boss_damage".to_string()));
        // remaining axes: surv 1, clear 0, league 1, simplicity 1 -> 0.75
        assert_eq!(r.total, 75.0);
    }

    #[test]
    fn budget_multipliers() {
        let mut c = cand("a");
        c.qualitative.budget_divine = Some(15.0);
        let r = only(&req(), c.clone());
        assert_eq!(r.total, 85.0);
        assert!(r.flags.contains(&"over budget".to_string()));
        c.qualitative.budget_divine = Some(25.0);
        assert_eq!(only(&req(), c.clone()).total, 60.0);
        c.qualitative.budget_divine = None;
        let r = only(&req(), c);
        assert!(r.flags.contains(&"cost unknown".to_string()));
        assert_eq!(r.total, 100.0);
    }

    #[test]
    fn preferred_class_bonus_clamped() {
        let mut rq = req();
        rq.classes = Some(Classes { prefer: vec!["Titan".into()], avoid: vec![] });
        let mut c = cand("a");
        c.qualitative.clear = 0; // weighted mean 0.8
        let r = only(&rq, c);
        assert_eq!(r.total, 85.0);
        assert!(r.flags.contains(&"preferred class".to_string()));
        assert_eq!(only(&rq, cand("b")).total, 100.0);
    }

    #[test]
    fn patch_mismatch_and_flags() {
        let mut c = cand("a");
        {
            let m = c.metrics.as_mut().unwrap();
            m.patch_mismatch = true;
            m.red_text_core = 2;
            m.spirit_unreserved = Some(-5.0);
        }
        c.qualitative.unsimulated = vec!["aura".into()];
        let r = only(&req(), c);
        assert_eq!(r.total, 90.0);
        assert!(r.flags.iter().any(|f| f.contains("older than 1.0")));
        assert!(r.flags.contains(&"PoB2 cannot simulate 2 core modifiers".to_string()));
        assert!(r.flags.iter().any(|f| f.starts_with("unsimulated: aura")));
        assert!(r.flags.contains(&"negative unreserved Spirit".to_string()));
    }

    #[test]
    fn tie_break_boss_then_id() {
        let mut rq = req();
        rq.priorities = Priorities { clear_speed: Some(1), ..Priorities::default() };
        let mut a = cand("b");
        a.metrics.as_mut().unwrap().dps = Some(10.0);
        let mut b = cand("a");
        b.metrics.as_mut().unwrap().dps = Some(10.0);
        let mut c = cand("c");
        c.metrics.as_mut().unwrap().dps = Some(1_000_000.0);
        let rep = score(&rq, &[a, b, c]);
        let ids: Vec<_> = rep.ranked.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["c", "a", "b"]);
    }

    #[test]
    fn rfc3339_epoch() {
        assert_eq!(rfc3339_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_from_unix(1_709_210_096), "2024-02-29T12:34:56Z");
    }
}
