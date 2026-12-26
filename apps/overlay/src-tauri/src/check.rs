// SPDX-License-Identifier: GPL-3.0-or-later
//! Kiểm đồ bằng `pob2 what-if equip` trên slot `ovl`.

use crate::pob2svc;
use pob2_client::Pob2Error;
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const SLOT: &str = "ovl";

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeltaRow {
    pub key: String,
    pub before: f64,
    pub after: f64,
    pub delta: f64,
    pub delta_pct: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SlotResult {
    pub slot: String,
    pub dps_key: String,
    pub dps_before: f64,
    pub dps_after: f64,
    pub ehp_before: f64,
    pub ehp_after: f64,
    pub life_before: f64,
    pub life_after: f64,
    pub deltas: Vec<DeltaRow>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub item: item_text::ParsedItem,
    pub results: Vec<SlotResult>,
}

pub fn pob2_err(e: Pob2Error) -> String {
    match e {
        Pob2Error::Gate { key, effects } => gate_err(&key, &effects),
        e => format!("[{}] {e}", e.code()),
    }
}

/// Giao diện đọc phần JSON để hỏi người chơi (`src/gate.ts`).
pub fn gate_err(key: &str, effects: &[String]) -> String {
    format!("[{}] {}", pob2_client::GATE_CODE, serde_json::json!({ "key": key, "effects": effects }))
}

fn num(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

/// Cảnh báo kỹ thuật của pob2 → câu dễ hiểu. Red-text gate: đã được người chơi xác nhận, nhưng vẫn báo
/// rằng build có hiệu ứng pob2 chưa mô phỏng nên số là ước tính.
const ESTIMATE: &str = "Build có hiệu ứng pob2 chưa mô phỏng (xem mục \"Chưa mô phỏng\") — số liệu là ước tính.";

fn friendly_warning(w: &str) -> String {
    if w.contains("RED-TEXT-GATE") {
        ESTIMATE.into()
    } else {
        w.to_owned()
    }
}

/// Envelope `pob2 what-if equip` → `SlotResult`.
pub fn parse_what_if(slot: &str, v: &Value) -> SlotResult {
    let null = Value::Null;
    let before = v.get("before").unwrap_or(&null);
    let after = v.get("after").unwrap_or(&null);
    let deltas = v
        .get("delta")
        .and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .map(|(k, d)| DeltaRow {
                    key: k.clone(),
                    before: num(d, "before"),
                    after: num(d, "after"),
                    delta: num(d, "delta"),
                    delta_pct: num(d, "deltaPct"),
                })
                .collect()
        })
        .unwrap_or_default();
    let mut warnings = v
        .get("warnings")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|w| w.as_str().map(str::to_owned).unwrap_or_else(|| w.to_string()))
                .map(|w| friendly_warning(&w))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    // pob2 mới không nhắc lại sau khi người chơi đã xác nhận; app vẫn phải nói.
    if v.pointer("/redTextGate/required").and_then(Value::as_bool) == Some(true) && !warnings.iter().any(|w| w == ESTIMATE) {
        warnings.push(ESTIMATE.into());
    }
    SlotResult {
        slot: slot.to_owned(),
        dps_key: before.get("primaryDpsKey").and_then(Value::as_str).unwrap_or("").to_owned(),
        dps_before: num(before, "primaryDps"),
        dps_after: num(after, "primaryDps"),
        ehp_before: num(before, "totalEhp"),
        ehp_after: num(after, "totalEhp"),
        life_before: num(before, "life"),
        life_after: num(after, "life"),
        deltas,
        warnings,
    }
}

/// XML của nhân vật đang chơi; chưa có đồ thật thì là build mẫu.
fn pob_xml_of(build_dir: &Path) -> Result<PathBuf, String> {
    match crate::pobimport::current_file(build_dir) {
        Some(p) => Ok(p),
        None => goal_file(build_dir),
    }
}

/// XML của build mẫu (mục tiêu), không bao giờ là đồ thật.
fn goal_file(build_dir: &Path) -> Result<PathBuf, String> {
    let text = std::fs::read_to_string(build_dir.join("plan.json")).map_err(|e| format!("không đọc được plan.json: {e}"))?;
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("plan.json hỏng: {e}"))?;
    let name = v
        .get("pobXml")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or("plan.json thiếu pobXml")?;
    let p = build_dir.join(name);
    if !p.is_file() {
        return Err(format!("không thấy file pobXml: {}", p.display()));
    }
    Ok(p)
}

pub fn write_temp(dir: &Path, prefix: &str, text: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let p = dir.join(format!("{prefix}-{}-{nanos}.txt", std::process::id()));
    std::fs::write(&p, text).map_err(|e| e.to_string())?;
    Ok(p)
}

/// mtime + đường XML đang chơi (không gọi pob2).
pub fn current_xml(build_dir: &Path) -> Result<(PathBuf, SystemTime), String> {
    stamped(pob_xml_of(build_dir)?)
}

/// Như trên, của build mẫu.
pub fn goal_xml(build_dir: &Path) -> Result<(PathBuf, SystemTime), String> {
    stamped(goal_file(build_dir)?)
}

fn stamped(xml: PathBuf) -> Result<(PathBuf, SystemTime), String> {
    let mtime = std::fs::metadata(&xml).and_then(|m| m.modified()).map_err(|e| e.to_string())?;
    Ok((xml, mtime))
}

pub fn check_item_blocking(build_dir: &Path, cache_dir: &Path, text: &str) -> Result<CheckResult, String> {
    let item = item_text::parse(text).map_err(|e| format!("text không phải món đồ: {e}"))?;
    let slots = item_text::slots_for(&item);
    // Waystone, Jewel, Flask, Charm, Tablet…: không có ô để so, không phải lỗi.
    if slots.is_empty() {
        return Ok(CheckResult { item, results: Vec::new() });
    }
    let tmp = write_temp(cache_dir, "item", text)?;
    let tmp_s = tmp.to_string_lossy().into_owned();
    let results = pob2svc::with_build(build_dir, SLOT, |pob, _| what_if_slots(pob, &slots, &tmp_s));
    let _ = std::fs::remove_file(&tmp);
    results.map(|results| CheckResult { item, results })
}

fn what_if_slots(pob: &pob2_client::Pob2, slots: &[&'static str], tmp_s: &str) -> Result<Vec<SlotResult>, String> {
    slots.iter().map(|slot| what_if_slot(pob, slot, tmp_s)).collect()
}

/// Thử thay món trong file vào một ô, không đổi build.
pub(crate) fn what_if_slot(pob: &pob2_client::Pob2, slot: &str, tmp_s: &str) -> Result<SlotResult, String> {
    pob2svc::still_wanted()?;
    let args = ["what-if", "equip", "--target", SLOT, "--slot", slot, "--item-file", tmp_s];
    match pob.run(&args, Duration::from_secs(60)) {
        Ok(v) => Ok(parse_what_if(slot, &v)),
        // Món giống hệt món đang mặc: không phải lỗi, chỉ là không đổi gì.
        Err(e) if e.code() == "POE2-NO-OP" => {
            let d = pob.diagnose(SLOT).unwrap_or_default();
            let (dps, ehp) = (d.dps.unwrap_or(0.0), d.ehp.unwrap_or(0.0));
            Ok(SlotResult {
                slot: slot.to_string(),
                dps_key: d.dps_key.unwrap_or_else(|| "CombinedDPS".into()),
                dps_before: dps,
                dps_after: dps,
                ehp_before: ehp,
                ehp_after: ehp,
                life_before: 0.0,
                life_after: 0.0,
                deltas: Vec::new(),
                warnings: vec!["Giống hệt món đang mặc ở ô này — không thay đổi.".into()],
            })
        }
        Err(e) => Err(pob2_err(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_envelope_in_order() {
        let v: Value = serde_json::from_str(
            r#"{"ok":true,"delta":{"CombinedDPS":{"before":11453.16,"after":10881.61,"delta":-571.55,"deltaPct":-4.99},"Life":{"before":100,"after":120,"delta":20,"deltaPct":20}},
            "before":{"primaryDpsKey":"CombinedDPS","primaryDps":11453.16,"totalEhp":9000,"life":100,"spirit":0},
            "after":{"primaryDpsKey":"CombinedDPS","primaryDps":10881.61,"totalEhp":9100,"life":120},"warnings":["w1"]}"#,
        )
        .unwrap();
        let r = parse_what_if("Weapon 1", &v);
        assert_eq!(r.dps_key, "CombinedDPS");
        assert_eq!(r.dps_after, 10881.61);
        assert_eq!((r.ehp_before, r.ehp_after, r.life_before, r.life_after), (9000.0, 9100.0, 100.0, 120.0));
        assert_eq!(r.deltas[0].key, "CombinedDPS");
        assert_eq!(r.deltas[1].key, "Life");
        assert_eq!(r.deltas[0].delta_pct, -4.99);
        assert_eq!(r.warnings, vec!["w1"]);
    }

    #[test]
    fn accepted_gate_still_says_estimate() {
        let r = parse_what_if("Helmet", &serde_json::json!({"ok": true, "redTextGate": {"required": true, "acknowledged": true}}));
        assert_eq!(r.warnings, [ESTIMATE]);
        let e = pob2_err(Pob2Error::Gate { key: "ab12".into(), effects: vec!["A \"b\"".into()] });
        assert_eq!(e, r#"[RED_TEXT_GATE_REQUIRED] {"key":"ab12","effects":["A \"b\""]}"#);
    }

    #[test]
    fn missing_fields_default() {
        let r = parse_what_if("Helmet", &serde_json::json!({"ok": true}));
        assert!(r.deltas.is_empty() && r.warnings.is_empty());
        assert_eq!(r.dps_before, 0.0);
    }

    #[test]
    fn unsupported_slot_and_missing_pobxml() {
        let dir = std::env::temp_dir();
        for class in ["Waystones", "Jewels", "Life Flasks", "Charms", "Tablet"] {
            let r = check_item_blocking(&dir, &dir, &format!("Item Class: {class}\nRarity: Rare\nA B\nRuby\n--------\nItem Level: 5\n")).unwrap();
            assert!(r.results.is_empty(), "{class}");
        }
        let d = std::env::temp_dir().join(format!("ovl-chk-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("plan.json"), "{}").unwrap();
        let e = check_item_blocking(&d, &d, "Item Class: Rings\nRarity: Rare\nA\nGold Ring\n--------\nItem Level: 5\n--------\n+5 to Life\n").unwrap_err();
        assert!(e.contains("thiếu pobXml"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn current_xml_preferred_then_falls_back() {
        let d = std::env::temp_dir().join(format!("ovl-cur-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("sample.xml"), "<PathOfBuilding2/>").unwrap();
        std::fs::write(d.join("plan.json"), r#"{"pobXml":"sample.xml","currentXml":"current.xml","wornSlots":["Belt"]}"#).unwrap();
        // current.xml chưa có → rơi về pobXml
        assert_eq!(pob_xml_of(&d).unwrap(), d.join("sample.xml"));
        std::fs::write(d.join("current.xml"), "<PathOfBuilding2/>").unwrap();
        assert_eq!(pob_xml_of(&d).unwrap(), d.join("current.xml"));
        assert_eq!(goal_file(&d).unwrap(), d.join("sample.xml"));
        std::fs::write(d.join("character.xml"), "<PathOfBuilding2/>").unwrap();
        assert_eq!(pob_xml_of(&d).unwrap(), d.join("character.xml"));
        assert_eq!(goal_file(&d).unwrap(), d.join("sample.xml"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// pob2 thật: soi 5 món liền thì các món giữa bỏ cuộc, món cuối chỉ chờ tối đa một món.
    /// `cargo test -p poe2-overlay check::tests::live_latest_item_wins -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_latest_item_wins() {
        pob2svc::accept_from_env();
        let build = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/maa_eviscerate_lv65");
        let item = |i: usize| format!("Item Class: Boots\nRarity: Rare\nVengeance Slippers\nIron Greaves\n--------\nItem Level: 20\n--------\n+{} to maximum Life\n", 20 + i);
        let check = |i| check_item_blocking(&build, &std::env::temp_dir(), &item(i));
        check(0).unwrap(); // nạp build trước
        let t = std::time::Instant::now();
        check(9).unwrap();
        let one = t.elapsed();
        let t = std::time::Instant::now();
        let r: Vec<_> = std::thread::scope(|s| {
            let jobs: Vec<_> = (1..=5)
                .map(|i| {
                    let job = pob2svc::item_job("item", &item(i));
                    let h = s.spawn(move || pob2svc::run_as(job, || check(i)).is_ok());
                    std::thread::sleep(Duration::from_millis(30));
                    h
                })
                .collect();
            jobs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        eprintln!("một món {one:?}, năm món {:?}: {r:?}", t.elapsed());
        assert!(r[4] && r[1..4].iter().all(|ok| !ok));
    }
}
