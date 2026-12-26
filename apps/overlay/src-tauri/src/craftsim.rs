// SPDX-License-Identifier: GPL-3.0-or-later
//! Thử craft hàng nghìn lần (spec 36 §7): dựng các cách craft thường dùng rồi để `pob2 craft verify-playbook` chơi thử.

use crate::check::{pob2_err, write_temp};
use crate::freecraft::{check_base, no_cjk, pick_arg, FreeSpec};
use crate::pob2svc;
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

const SIMS: u32 = 300;
const ESSENCE_PREFIX: &str = "essence:";
/// Họ mod → đuôi tên "Greater Essence of …".
const ESSENCES: &[(&str, &str)] = &[
    ("IncreasedLife", "the Body"),
    ("IncreasedMana", "the Mind"),
    ("DefencesPercent", "Enhancement"),
    ("FireResistance", "Insulation"),
    ("ColdResistance", "Thawing"),
    ("LightningResistance", "Grounding"),
    ("ChaosResistance", "Ruin"),
    ("IncreasedAccuracy", "Battle"),
    ("IncreasedAttackSpeed", "Haste"),
    ("IncreasedCastSpeed", "Alacrity"),
    ("PhysicalDamage", "Abrasion"),
    ("FireDamage", "Flames"),
    ("ColdDamage", "Ice"),
    ("LightningDamage", "Electricity"),
    ("CriticalStrikeChanceIncrease", "Seeking"),
    ("SpellCriticalStrikeChanceIncrease", "Seeking"),
    ("WeaponCasterDamagePrefix", "Sorcery"),
    ("AllDamage", "Command"),
    ("ItemFoundRarityIncrease", "Opulence"),
    ("Strength", "the Infinite"),
    ("Dexterity", "the Infinite"),
    ("Intelligence", "the Infinite"),
];

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MethodStep {
    /// Tên currency/essence.
    pub lever: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Method {
    pub id: String,
    pub label: String,
    pub steps: Vec<MethodStep>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TrySpend {
    pub lever: String,
    /// Trung bình bấm mấy lần cho một món đạt.
    pub clicks: f64,
    pub cost_ex: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TryResult {
    pub id: String,
    /// Số món đạt đã đếm được.
    pub hits: u32,
    /// Số base trắng đã thử (làm tròn).
    pub tried: u64,
    /// Trung bình mấy base trắng ra một món đạt.
    pub one_in: f64,
    /// Chi phí trung bình cho một món đạt, gồm cả base.
    pub cost_ex: f64,
    pub p50_ex: Option<f64>,
    pub p80_ex: Option<f64>,
    /// Phần base bỏ ngay khi còn Magic (0..1).
    pub drop_magic: f64,
    /// Phần base đã lên Rare, đầy mod mà vẫn thiếu (0..1).
    pub drop_full: f64,
    pub spend: Vec<TrySpend>,
}

/// Tên essence pob2 có thể ép ra một họ mod.
fn essence_for(family: &str) -> Option<String> {
    ESSENCES.iter().find(|(f, _)| *f == family).map(|(_, e)| format!("Greater Essence of {e}"))
}

fn targets(spec: &FreeSpec) -> Result<Vec<String>, String> {
    check_base(&spec.base)?;
    if spec.want.is_empty() {
        return Err("Chọn ít nhất một mod phải có.".into());
    }
    spec.want.iter().map(pick_arg).collect()
}

/// Bốn orb của một cách: Transmutation, Augmentation, Regal, Exalted.
fn orbs(prefix: &str) -> [String; 4] {
    ["Orb of Transmutation", "Orb of Augmentation", "Regal Orb", "Exalted Orb"].map(|o| format!("{prefix}{o}"))
}

fn essence_of(id: &str) -> Option<&str> {
    let name = id.strip_prefix(ESSENCE_PREFIX)?;
    ESSENCES.iter().any(|(_, e)| name.strip_prefix("Greater Essence of ") == Some(*e)).then_some(name)
}

/// Cách `id` để hiện lên giao diện; None khi không có cách đó.
fn method(id: &str) -> Option<Method> {
    let step = |lever: &str, note: &str| MethodStep { lever: lever.to_owned(), note: note.to_owned() };
    let full = "Exalt tới khi đầy. Đủ mod thì xong, đầy mà vẫn thiếu thì lấy base mới";
    let (label, prefix, essence) = match id {
        "normal" => ("Orb thường".to_owned(), "", None),
        "greater" => ("Greater Orb".to_owned(), "Greater ", None),
        "perfect" => ("Perfect Orb".to_owned(), "Perfect ", None),
        "alchemy" => {
            return Some(Method {
                id: id.to_owned(),
                label: "Alchemy rồi Exalted".into(),
                steps: vec![step("Orb of Alchemy", "Biến base trắng thành Rare luôn"), step("Exalted Orb", full)],
            })
        }
        _ => {
            let e = essence_of(id)?;
            (e.to_owned(), "", Some(e))
        }
    };
    let [tr, au, rg, ex] = orbs(prefix);
    let third = match essence {
        Some(e) => step(e, "Lên Rare, chắc chắn ra mod của Essence"),
        None => step(&rg, "Lên Rare, thêm một mod"),
    };
    Some(Method {
        id: id.to_owned(),
        label,
        steps: vec![
            step(&tr, "Lên Magic với một mod"),
            step(&au, "Thêm mod thứ hai. Không có mod nào cần thì bỏ, lấy base mới"),
            third,
            step(&ex, full),
        ],
    })
}

/// Playbook cho `pob2 craft verify-playbook`.
fn playbook(spec: &FreeSpec, id: &str, base_ex: f64) -> Result<Value, String> {
    let t = targets(spec)?;
    method(id).ok_or("cách craft không hợp lệ")?;
    let step = |sid: &str, lever: &str, hit: &str, miss: &str| {
        json!({ "id": sid, "lever": lever, "targetMods": t, "onHit": hit, "onMiss": miss })
    };
    let exalt = |lever: &str| {
        let mut s = step("ex", lever, "ex", "loop");
        s["maxAttempts"] = json!(9);
        s
    };
    let steps = if id == "alchemy" {
        vec![step("al", "Orb of Alchemy", "ex", "ex"), exalt("Exalted Orb")]
    } else {
        let prefix = match id {
            "greater" => "Greater ",
            "perfect" => "Perfect ",
            _ => "",
        };
        let [tr, au, rg, ex] = orbs(prefix);
        vec![
            step("tr", &tr, "au2", "au1"),
            step("au1", &au, "rg", "restart"),
            step("au2", &au, "rg", "rg"),
            step("rg", essence_of(id).unwrap_or(&rg), "ex", "ex"),
            exalt(&ex),
        ]
    };
    Ok(json!({
        "base": spec.base.trim(),
        "ilvl": spec.ilvl.clamp(1, 100),
        "baseCostEx": base_ex,
        "goalTargets": t,
        "steps": steps,
    }))
}

/// Đầu ra verify-playbook → số cho một món đạt. Số của pob2 là trung bình mỗi lượt, lượt bị cắt ở 2000 bước.
fn parse_try(v: &Value, id: &str, base_ex: f64) -> Result<TryResult, String> {
    let issues: Vec<&Value> = v.get("legalityIssues").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
    if !issues.is_empty() || v.get("valid").and_then(Value::as_bool) == Some(false) {
        let text: Vec<String> = issues
            .iter()
            .map(|i| no_cjk(i.as_str().or_else(|| i.get("message").and_then(Value::as_str)).unwrap_or("")))
            .filter(|s| !s.is_empty())
            .collect();
        return Err(if text.is_empty() { "pob2 báo cách này không hợp lệ.".into() } else { text.join("; ") });
    }
    let num = |k: &str| v.get(k).and_then(Value::as_f64);
    let (Some(completion), Some(restarts)) = (num("completionRate"), num("expectedRestarts")) else {
        return Err("pob2 không trả kết quả mô phỏng".into());
    };
    let bases = 1.0 + restarts;
    let tried = (f64::from(SIMS) * bases).round() as u64;
    if completion <= 0.0 {
        return Err(format!("Quá khó: thử {tried} base trắng mà chưa ra món nào."));
    }
    let one_in = bases / completion;
    let mut spend: Vec<TrySpend> = Vec::new();
    let mut run_cost = base_ex * bases;
    let mut regal_clicks = 0.0;
    for s in v.get("perStepAttribution").and_then(Value::as_array).into_iter().flatten() {
        let lever = s.get("lever").and_then(Value::as_str).unwrap_or("");
        let clicks = s.get("avgClicks").and_then(Value::as_f64).unwrap_or(0.0);
        let cost = s.get("avgCostEx").and_then(Value::as_f64).unwrap_or(0.0);
        run_cost += cost;
        if s.get("stepId").and_then(Value::as_str) == Some("rg") {
            regal_clicks = clicks;
        }
        match spend.iter_mut().find(|x| x.lever == lever) {
            Some(x) => {
                x.clicks += clicks / completion;
                x.cost_ex += cost / completion;
            }
            None => spend.push(TrySpend { lever: lever.to_owned(), clicks: clicks / completion, cost_ex: cost / completion }),
        }
    }
    let drop_magic = if id == "alchemy" { 0.0 } else { (1.0 - regal_clicks / bases).clamp(0.0, 1.0) };
    let percentile = |k: &str| num(k).filter(|_| completion >= 0.98);
    Ok(TryResult {
        id: id.to_owned(),
        hits: (f64::from(SIMS) * completion).round() as u32,
        tried,
        one_in,
        cost_ex: run_cost / completion,
        p50_ex: percentile("p50CostEx"),
        p80_ex: percentile("p80CostEx"),
        drop_magic,
        drop_full: (1.0 - drop_magic - 1.0 / one_in).clamp(0.0, 1.0),
        spend,
    })
}

/// pob2 có essence này cho base và nó ép đúng họ mod đang cần không.
fn essence_fits(spec: &FreeSpec, essence: &str, family: &str) -> bool {
    let ilvl = spec.ilvl.clamp(1, 100).to_string();
    let base = spec.base.trim();
    let text = format!(
        "Item Class: {}\nRarity: Magic\n{base}\n--------\nItem Level: {ilvl}",
        spec.slot_key.replace('_', " ")
    );
    let args = ["craft", "odds", "--base", base, "--ilvl", &ilvl, "--outcomes", "--lever", essence, "--text", &text];
    pob2svc::with_pob(|pob| pob.run(&args, Duration::from_secs(60)).map_err(pob2_err)).is_ok_and(|v| {
        v.get("outcomes")
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().any(|o| o.get("familyId").and_then(Value::as_str) == Some(family)))
    })
}

fn methods_blocking(spec: &FreeSpec) -> Result<Vec<Method>, String> {
    targets(spec)?;
    let mut ids: Vec<String> = ["normal", "greater", "perfect", "alchemy"].map(String::from).to_vec();
    for pick in &spec.want {
        let Some(essence) = essence_for(&pick.family) else { continue };
        let id = format!("{ESSENCE_PREFIX}{essence}");
        if !ids.contains(&id) && essence_fits(spec, &essence, &pick.family) {
            ids.push(id);
        }
    }
    Ok(ids.iter().filter_map(|id| method(id)).collect())
}

fn try_blocking(spec: &FreeSpec, id: &str, base_ex: f64) -> Result<TryResult, String> {
    if !base_ex.is_finite() || base_ex < 0.0 {
        return Err("giá base trắng không hợp lệ".into());
    }
    let book = playbook(spec, id, base_ex)?.to_string();
    let file = write_temp(&std::env::temp_dir().join("vpoe2"), "playbook", &book)?;
    let path = file.to_string_lossy().into_owned();
    let sims = SIMS.to_string();
    let args = ["craft", "verify-playbook", "--file", &path, "--sims", &sims, "--seed", "42"];
    let out = pob2svc::with_pob(|pob| pob.run(&args, Duration::from_secs(120)).map_err(pob2_err));
    let _ = std::fs::remove_file(&file);
    parse_try(&out?, id, base_ex)
}

#[tauri::command]
pub async fn craft_methods(spec: FreeSpec) -> Result<Vec<Method>, String> {
    tauri::async_runtime::spawn_blocking(move || methods_blocking(&spec)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn craft_try(spec: FreeSpec, id: String, base_ex: f64) -> Result<TryResult, String> {
    tauri::async_runtime::spawn_blocking(move || try_blocking(&spec, &id, base_ex)).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::freecraft::ModPick;

    fn spec(want: &[(&str, u32)]) -> FreeSpec {
        FreeSpec {
            slot_key: "Rings".into(),
            base: "Sapphire Ring".into(),
            ilvl: 82,
            want: want.iter().map(|(f, t)| ModPick { family: (*f).into(), tier: *t }).collect(),
            flex: vec![],
            auto: false,
        }
    }

    fn ring() -> FreeSpec {
        spec(&[("IncreasedLife", 4), ("FireResistance", 4)])
    }

    #[test]
    fn builds_playbooks() {
        let b = playbook(&ring(), "greater", 1.0).unwrap();
        assert_eq!(b["goalTargets"], json!(["T4 IncreasedLife", "T4 FireResistance"]));
        assert_eq!(b["steps"].as_array().unwrap().len(), 5);
        assert_eq!(b["steps"][0]["lever"], "Greater Orb of Transmutation");
        assert_eq!(b["steps"][1]["onMiss"], "restart");
        assert_eq!(b["steps"][4]["maxAttempts"], 9);
        assert!(b["steps"][3].get("maxAttempts").is_none());
        let e = playbook(&ring(), "essence:Greater Essence of Insulation", 1.0).unwrap();
        assert_eq!(e["steps"][0]["lever"], "Orb of Transmutation");
        assert_eq!(e["steps"][3]["lever"], "Greater Essence of Insulation");
        assert_eq!(playbook(&ring(), "alchemy", 1.0).unwrap()["steps"].as_array().unwrap().len(), 2);
        assert!(playbook(&ring(), "essence:Orb of Chance", 1.0).is_err());
        assert!(playbook(&spec(&[]), "normal", 1.0).is_err());
    }

    fn sample(completion: f64) -> Value {
        json!({
            "valid": true, "legalityIssues": [], "completionRate": completion, "expectedRestarts": 9.0,
            "p50CostEx": 30.0, "p80CostEx": 60.0,
            "perStepAttribution": [
                { "stepId": "tr", "lever": "Orb of Transmutation", "avgClicks": 10.0, "avgCostEx": 1.0 },
                { "stepId": "au1", "lever": "Orb of Augmentation", "avgClicks": 8.0, "avgCostEx": 2.0 },
                { "stepId": "au2", "lever": "Orb of Augmentation", "avgClicks": 2.0, "avgCostEx": 0.5 },
                { "stepId": "rg", "lever": "Regal Orb", "avgClicks": 4.0, "avgCostEx": 6.5 },
            ],
        })
    }

    #[test]
    fn computes_per_item_numbers() {
        let r = parse_try(&sample(1.0), "normal", 1.0).unwrap();
        assert_eq!((r.hits, r.tried, r.one_in, r.cost_ex), (300, 3000, 10.0, 20.0));
        assert_eq!((r.p50_ex, r.p80_ex), (Some(30.0), Some(60.0)));
        assert!((r.drop_magic - 0.6).abs() < 1e-9 && (r.drop_full - 0.3).abs() < 1e-9);
        assert_eq!(r.spend.len(), 3);
        assert_eq!(r.spend[1], TrySpend { lever: "Orb of Augmentation".into(), clicks: 10.0, cost_ex: 2.5 });

        let half = parse_try(&sample(0.5), "normal", 1.0).unwrap();
        assert_eq!((half.hits, half.one_in, half.cost_ex, half.p50_ex), (150, 20.0, 40.0, None));
        assert_eq!(half.spend[0].clicks, 20.0);

        assert!(parse_try(&sample(0.0), "normal", 1.0).unwrap_err().contains("3000 base"));
        let bad = json!({ "valid": false, "legalityIssues": ["错误"] });
        assert_eq!(parse_try(&bad, "normal", 1.0).unwrap_err(), "pob2 báo cách này không hợp lệ.");
    }

    /// Cần pob2 thật: `cargo test -p poe2-overlay --lib craftsim:: -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let s = ring();
        let ids: Vec<String> = methods_blocking(&s).unwrap().into_iter().map(|m| m.id).collect();
        println!("{ids:?}");
        let ess = "essence:Greater Essence of Insulation";
        assert!(ids.iter().any(|i| i == ess));
        let expect = [("normal", 79.0, 194.0), ("greater", 27.0, 264.0), (ess, 16.0, 37.0), ("alchemy", 47.0, 528.0)];
        for id in &ids {
            let t0 = std::time::Instant::now();
            let r = try_blocking(&s, id, 1.0);
            println!("{id} {:?}: {r:?}", t0.elapsed());
            if let Some((_, one_in, cost)) = expect.iter().find(|e| e.0 == id) {
                let r = r.unwrap();
                assert!((r.one_in / one_in - 1.0).abs() < 0.25, "{id} one_in {}", r.one_in);
                assert!((r.cost_ex / cost - 1.0).abs() < 0.25, "{id} cost {}", r.cost_ex);
            }
        }
    }
}
