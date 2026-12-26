// SPDX-License-Identifier: GPL-3.0-or-later
//! Sửa kết quả craft của pob2 cho đúng patch 1.0.1: bảng mod của pob2 (0.2.24) còn là 1.0.0.
//! Khoảng roll: dữ liệu game 1.0.1.2.2 do RePoE trích, so cả bảng ngày 25/12/2026, pool craft thường lệch đúng 22 tier.
//! Tần suất: patch notes 1.0.1 (Cast Speed +25%, Life Regeneration −20% trên Ring và Amulet; damage trên Ring khoảng +50%).
//! Chỉ đổi khi pob2 còn trả đúng số cũ, nên pob2 cập nhật dữ liệu là phần này tự ngưng.

use serde_json::{json, Value};

const RING: [&str; 4] = ["FireDamagePercent", "ColdDamagePercent", "LightningDamagePercent", "ChaosDamagePercent"];
/// (cũ, mới), từ tier thấp nhất.
const RING_ROLLS: [([u32; 2], [u32; 2]); 4] = [([8, 12], [12, 14]), ([13, 17], [15, 18]), ([18, 22], [19, 23]), ([23, 28], [24, 28])];
const AMULET_ROLLS: [([u32; 2], [u32; 2]); 6] =
    [([9, 14], [14, 18]), ([15, 20], [19, 23]), ([21, 26], [24, 28]), ([27, 32], [29, 34]), ([33, 38], [35, 41]), ([39, 45], [42, 48])];
/// (loại đồ, họ mod, trọng số một tier của 1.0.0, hệ số).
const WEIGHTS: [(&str, &str, u64, f64); 8] = [
    ("Rings", "FireDamagePercentage", 500, 1.5),
    ("Rings", "ColdDamagePercentage", 500, 1.5),
    ("Rings", "LightningDamagePercentage", 500, 1.5),
    ("Rings", "IncreasedChaosDamage", 500, 1.5),
    ("Rings", "LifeRegeneration", 1000, 0.8),
    ("Amulets", "LifeRegeneration", 1000, 0.8),
    ("Rings", "IncreasedCastSpeed", 1000, 1.25),
    ("Amulets", "IncreasedCastSpeed", 800, 1.25),
];

fn new_roll(mod_id: &str) -> Option<([u32; 2], [u32; 2])> {
    let at = mod_id.find(|c: char| c.is_ascii_digit())?;
    let (stem, n) = (&mod_id[..at], mod_id[at..].parse::<usize>().ok()?.checked_sub(1)?);
    if RING.contains(&stem) {
        RING_ROLLS.get(n).copied()
    } else {
        AMULET_ROLLS.get(n).copied().filter(|_| stem == "SpellDamage")
    }
}

fn fix_tier(t: &mut Value) {
    let Some((old, new)) = t["modId"].as_str().and_then(new_roll) else { return };
    let was = format!("({}-{})", old[0], old[1]);
    if let Some(s) = t["statText"].as_str().filter(|s| s.contains(&was)) {
        t["statText"] = json!(s.replace(&was, &format!("({}-{})", new[0], new[1])));
        t["valueRange"] = json!(new);
    }
}

/// Nhân xác suất và trọng số của một họ (hay một tier) với `k`. Trọng số giữ là số nguyên như pob2.
fn scale(v: &mut Value, k: f64) {
    if let Some(p) = v["probability"].as_f64() {
        v["probability"] = json!(p * k);
    }
    if let Some(w) = v["weight"].as_f64() {
        v["weight"] = json!((w * k).round() as u64);
    }
}

/// Nhận kết quả `craft odds --outcomes` hoặc `craft inspect --base`.
pub fn fixed(mut v: Value) -> Value {
    let report = if v["outcomesReport"].is_object() { &mut v["outcomesReport"] } else { &mut v };
    let slug = report["baseSlug"].as_str().unwrap_or("").to_owned();
    if slug != "Rings" && slug != "Amulets" {
        return v;
    }
    let Some(outs) = report["outcomes"].as_array_mut() else { return v };
    let sum = |outs: &[Value]| outs.iter().filter_map(|o| o["probability"].as_f64()).sum::<f64>();
    let before = sum(outs);
    for o in outs.iter_mut() {
        let family = o["familyId"].as_str().unwrap_or("").to_owned();
        let Some(tiers) = o["tiers"].as_array_mut() else { continue };
        tiers.iter_mut().for_each(fix_tier);
        let k = WEIGHTS.iter().find(|w| w.0 == slug && w.1 == family && tiers.iter().all(|t| t["weight"].as_u64() == Some(w.2))).map(|w| w.3);
        if let Some(k) = k {
            tiers.iter_mut().for_each(|t| scale(t, k));
            scale(o, k);
        }
    }
    let after = sum(outs);
    if after > 0.0 && (after - before).abs() > 1e-9 {
        let k = before / after;
        for o in outs.iter_mut() {
            let all = |x: &mut Value| {
                if let Some(p) = x["probability"].as_f64() {
                    x["probability"] = json!(p * k);
                }
            };
            all(o);
            o["tiers"].as_array_mut().into_iter().flatten().for_each(all);
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family(id: &str, mod_id: &str, text: &str, weight: u32, p: f64) -> Value {
        json!({ "familyId": id, "weight": weight, "probability": p, "tiers": [{ "modId": mod_id, "statText": text, "weight": weight, "probability": p }] })
    }

    #[test]
    fn ring_gets_the_new_rolls_and_rates() {
        let v = json!({ "baseSlug": "Rings", "outcomes": [
            family("FireDamagePercentage", "FireDamagePercent1", "(8-12)% increased Fire Damage", 500, 0.25),
            family("LifeRegeneration", "LifeRegeneration7", "(1-2) Life Regeneration per second", 1000, 0.5),
            family("IncreasedMana", "IncreasedMana1", "+(10-14) to maximum Mana", 500, 0.25)] });
        let f = fixed(v);
        let o = f["outcomes"].as_array().unwrap();
        assert_eq!(o[0]["tiers"][0]["statText"], "(12-14)% increased Fire Damage");
        assert_eq!(o[2]["tiers"][0]["statText"], "+(10-14) to maximum Mana");
        let p: Vec<f64> = o.iter().map(|x| x["probability"].as_f64().unwrap()).collect();
        assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-9, "tổng vẫn là 100%: {p:?}");
        assert!((p[0] / p[2] - 1.5).abs() < 1e-9 && (p[1] / p[2] - 1.6).abs() < 1e-9, "{p:?}");
        assert_eq!(o[0]["probability"], o[0]["tiers"][0]["probability"]);
    }

    #[test]
    fn leaves_other_items_and_newer_pob2_data_alone() {
        let gloves = json!({ "baseSlug": "Gloves", "outcomes": [family("LifeRegeneration", "LifeRegeneration7", "x", 1000, 1.0)] });
        assert_eq!(fixed(gloves.clone()), gloves);
        let new = json!({ "baseSlug": "Rings", "outcomes": [family("FireDamagePercentage", "FireDamagePercent1", "(12-14)% increased Fire Damage", 750, 1.0)] });
        assert_eq!(fixed(new.clone()), new);
    }

    #[test]
    fn knows_every_changed_tier() {
        assert_eq!(new_roll("SpellDamage6"), Some(([39, 45], [42, 48])));
        assert_eq!(new_roll("ChaosDamagePercent4"), Some(([23, 28], [24, 28])));
        for same in ["FireDamagePercent5", "SpellDamageOnWeapon1", "SpellDamage", "IncreasedMana1"] {
            assert_eq!(new_roll(same), None, "{same}");
        }
    }
}
