// SPDX-License-Identifier: GPL-3.0-or-later
//! Đo build bằng `pob2 diagnose` → `StatSheet` cho thẻ chỉ số.

use crate::check::{current_xml, goal_xml, pob2_err, SLOT};
use crate::pob2svc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Quad {
    pub fire: Option<f64>,
    pub cold: Option<f64>,
    pub lightning: Option<f64>,
    pub chaos: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct MaxHit {
    pub phys: Option<f64>,
    pub fire: Option<f64>,
    pub cold: Option<f64>,
    pub lightning: Option<f64>,
    pub chaos: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct StatSheet {
    pub level: Option<f64>,
    pub class_name: Option<String>,
    pub ascend_class_name: Option<String>,
    pub points_used: Option<f64>,
    pub points_total: Option<f64>,
    pub asc_used: Option<f64>,
    pub asc_total: Option<f64>,
    pub dps: Option<f64>,
    pub dps_key: Option<String>,
    pub total_dps: Option<f64>,
    pub dot_dps: Option<f64>,
    pub average_damage: Option<f64>,
    pub speed: Option<f64>,
    pub crit_chance: Option<f64>,
    pub crit_multiplier: Option<f64>,
    pub hit_chance: Option<f64>,
    pub mana_cost: Option<f64>,
    pub ehp: Option<f64>,
    pub life: Option<f64>,
    pub life_unreserved: Option<f64>,
    pub mana: Option<f64>,
    pub mana_unreserved: Option<f64>,
    pub energy_shield: Option<f64>,
    pub armour: Option<f64>,
    pub evasion: Option<f64>,
    pub evade_chance: Option<f64>,
    pub deflect_chance: Option<f64>,
    pub block_chance: Option<f64>,
    pub spirit: Option<f64>,
    pub spirit_unreserved: Option<f64>,
    pub max_hit: MaxHit,
    pub resists: Quad,
    pub overcap: Quad,
    pub life_regen: Option<f64>,
    pub mana_regen: Option<f64>,
    pub warnings: Vec<String>,
    pub pob2_version: Option<String>,
    pub game_patch: Option<String>,
    /// RFC3339 UTC (vd "2026-12-13T08:30:00Z").
    pub measured_at: Option<String>,
    pub xml_path: Option<String>,
    /// Unix ms của mtime file XML.
    pub xml_mtime: Option<f64>,
}

fn f(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64().filter(|x| x.is_finite()),
        Value::String(s) => s.trim().parse::<f64>().ok().filter(|x| x.is_finite()),
        _ => None,
    }
}

fn s(v: &Value) -> Option<String> {
    match v {
        Value::String(x) if !x.is_empty() => Some(x.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Tìm số theo khoá trong danh sách object (ưu tiên trước).
fn pick(objs: &[&Value], key: &str) -> Option<f64> {
    objs.iter().find_map(|o| o.get(key).and_then(f))
}

fn warning_text(w: &Value) -> Option<String> {
    match w {
        Value::String(x) => Some(x.clone()),
        Value::Object(o) => ["message", "text", "msg", "warning", "detail", "code"]
            .iter()
            .find_map(|k| o.get(*k).and_then(Value::as_str))
            .map(str::to_owned)
            .or_else(|| Some(w.to_string())),
        Value::Null => None,
        other => Some(other.to_string()),
    }
}

pub fn parse_sheet(v: &Value) -> StatSheet {
    let null = Value::Null;
    // Chịu được JSON bọc ở `data`.
    let root = match v.get("data") {
        Some(d) if d.is_object() => d,
        _ => v,
    };
    let summary = root.get("summary").unwrap_or(&null);
    let core = summary.get("coreStats").unwrap_or(&null);
    let def = summary.get("defence").unwrap_or(&null);
    let off = summary.get("offence").unwrap_or(&null);
    let build = summary.get("build").unwrap_or(&null);
    let points = build.get("points").unwrap_or(&null);
    let objs = [core, def, off];
    let g = |k: &str| pick(&objs, k);
    let top = |k: &str| root.get(k).or_else(|| summary.get(k)).and_then(s);

    let warnings = summary
        .get("warnings")
        .or_else(|| root.get("warnings"))
        .map(|w| match w {
            Value::Array(a) => a.iter().filter_map(warning_text).collect(),
            Value::Object(o) => o.values().filter_map(warning_text).collect(),
            other => warning_text(other).into_iter().collect(),
        })
        .unwrap_or_default();

    StatSheet {
        level: build.get("level").and_then(f),
        class_name: build.get("className").and_then(s),
        ascend_class_name: build.get("ascendClassName").and_then(s),
        points_used: points.get("used").and_then(f),
        points_total: points.get("total").and_then(f),
        asc_used: points.get("ascendancyUsed").or_else(|| points.get("ascUsed")).and_then(f),
        asc_total: points.get("ascendancyTotal").or_else(|| points.get("ascTotal")).and_then(f),
        dps: summary.get("primaryDps").and_then(f).or_else(|| g("CombinedDPS")),
        dps_key: summary.get("primaryDpsKey").and_then(s),
        total_dps: g("TotalDPS"),
        dot_dps: g("TotalDotDPS"),
        average_damage: g("AverageDamage"),
        speed: g("Speed"),
        crit_chance: g("CritChance"),
        crit_multiplier: g("CritMultiplier"),
        hit_chance: g("HitChance"),
        mana_cost: g("ManaCost"),
        ehp: summary.get("totalEhp").and_then(f).or_else(|| g("TotalEHP")),
        life: g("Life").or_else(|| summary.get("life").and_then(f)),
        life_unreserved: g("LifeUnreserved"),
        mana: g("Mana"),
        mana_unreserved: g("ManaUnreserved"),
        energy_shield: g("EnergyShield"),
        armour: g("Armour"),
        evasion: g("Evasion"),
        evade_chance: g("EvadeChance"),
        deflect_chance: g("DeflectChance"),
        block_chance: g("EffectiveBlockChance"),
        spirit: g("Spirit").or_else(|| summary.get("spirit").and_then(f)),
        spirit_unreserved: g("SpiritUnreserved"),
        max_hit: MaxHit {
            phys: g("PhysicalMaximumHitTaken"),
            fire: g("FireMaximumHitTaken"),
            cold: g("ColdMaximumHitTaken"),
            lightning: g("LightningMaximumHitTaken"),
            chaos: g("ChaosMaximumHitTaken"),
        },
        resists: Quad {
            fire: g("FireResist"),
            cold: g("ColdResist"),
            lightning: g("LightningResist"),
            chaos: g("ChaosResist"),
        },
        overcap: Quad {
            fire: g("FireResistOverCap"),
            cold: g("ColdResistOverCap"),
            lightning: g("LightningResistOverCap"),
            chaos: g("ChaosResistOverCap"),
        },
        life_regen: g("LifeRegenRecovery"),
        mana_regen: g("ManaRegenRecovery"),
        warnings,
        pob2_version: top("pob2Version"),
        game_patch: top("gamePatch"),
        measured_at: None,
        xml_path: None,
        xml_mtime: None,
    }
}

fn mtime_ms(t: SystemTime) -> f64 {
    t.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}

/// Unix giây → RFC3339 UTC (thuật toán civil-from-days của Howard Hinnant).
fn rfc3339(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// File lưu số đo: của nhân vật đang chơi, hoặc của build mẫu (`goal`).
fn cache_file(goal: bool) -> &'static str {
    if goal { "stats-goal.json" } else { "stats-cache.json" }
}

pub fn measure_blocking(build_dir: &Path, cache_dir: &Path, goal: bool) -> Result<StatSheet, String> {
    let t = Duration::from_secs(120);
    let slot = if goal { "ovlgoal" } else { SLOT };
    let run = |pob: &pob2_client::Pob2, key: &pob2svc::Key| {
        let v = match pob.run(&["diagnose", "--target", slot, "--fields", "summary"], t) {
            Ok(v) => v,
            Err(_) => pob.run(&["diagnose", "--target", slot], t).map_err(pob2_err)?,
        };
        Ok((v, key.clone()))
    };
    let (v, (xml, mtime)) = if goal { pob2svc::with_goal(build_dir, slot, run)? } else { pob2svc::with_build(build_dir, slot, run)? };
    let mut sheet = parse_sheet(&v);
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    sheet.measured_at = Some(rfc3339(now));
    sheet.xml_path = Some(xml.to_string_lossy().into_owned());
    sheet.xml_mtime = Some(mtime_ms(mtime));
    if std::fs::create_dir_all(cache_dir).is_ok() {
        if let Ok(text) = serde_json::to_string(&sheet) {
            let _ = std::fs::write(cache_dir.join(cache_file(goal)), text);
        }
    }
    Ok(sheet)
}

pub fn cached_blocking(build_dir: &Path, cache_dir: &Path, goal: bool) -> Option<StatSheet> {
    let (xml, mtime) = if goal { goal_xml(build_dir) } else { current_xml(build_dir) }.ok()?;
    let text = std::fs::read_to_string(cache_dir.join(cache_file(goal))).ok()?;
    let sheet: StatSheet = serde_json::from_str(&text).ok()?;
    let same = sheet.xml_path.as_deref() == Some(xml.to_string_lossy().as_ref())
        && sheet.xml_mtime == Some(mtime_ms(mtime));
    same.then_some(sheet)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = include_str!("../../../../crates/pob2-client/tests/fixtures/diagnose_full.json");

    #[test]
    fn parses_fixture() {
        let v: Value = serde_json::from_str(FULL.trim_start_matches('\u{feff}')).unwrap();
        let s = parse_sheet(&v);
        assert_eq!(s.class_name.as_deref(), Some("Warrior"));
        assert_eq!(s.ascend_class_name.as_deref(), Some("Titan"));
        assert_eq!(s.level, Some(100.0));
        assert_eq!(s.life, Some(1774.0));
        assert_eq!(s.spirit, Some(202.0));
        assert_eq!(s.spirit_unreserved, Some(-76.0));
        assert_eq!(s.resists.fire, Some(53.0));
        assert_eq!(s.dps_key.as_deref(), Some("CombinedDPS"));
        assert_eq!(s.asc_total, Some(8.0));
        assert_eq!(s.warnings.len(), 2);
        assert_eq!(s.pob2_version.as_deref(), Some("0.25.0"));
        assert!(s.max_hit.phys.is_some());
    }

    /// Đo thật bằng pob2 (cần pob2 cài sẵn): `cargo test -p poe2-overlay live_measure -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_measure() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/knight_cs");
        let cache = std::env::temp_dir().join("poe2-stats-live");
        let s = measure_blocking(&dir, &cache, false).unwrap();
        let mh = &s.max_hit;
        let low = [mh.phys, mh.fire, mh.cold, mh.lightning, mh.chaos].into_iter().flatten().fold(f64::INFINITY, f64::min);
        println!("life={:?} spirit={:?} spiritUnres={:?} lowestMaxHit={low} dps={:?}", s.life, s.spirit, s.spirit_unreserved, s.dps);
        assert!(cached_blocking(&dir, &cache, false).is_some());
    }

    #[test]
    fn empty_is_all_none() {
        let s = parse_sheet(&serde_json::json!({}));
        assert_eq!(s, StatSheet::default());
        assert!(s.life.is_none() && s.dps.is_none() && s.resists.fire.is_none());
    }

    #[test]
    fn rfc3339_known() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_700_000_000), "2023-11-14T22:13:20Z");
    }
}
