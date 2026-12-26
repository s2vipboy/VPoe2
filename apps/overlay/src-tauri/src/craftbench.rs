// SPDX-License-Identifier: GPL-3.0-or-later
//! Bàn craft từng bước (spec 39 §2b): đọc món, hỏi pob2 orb này ra được mod gì trên đúng món đó.
//! Luật (đủ mod, đã Fractured, omen sai loại đồ) và tỉ lệ đều của `pob2 craft odds`; app không tự đặt số.

use crate::check::{pob2_err, write_temp};
use crate::freecraft::check_base;
use crate::patch101;
use crate::pob2svc;
use crate::valuables;
use crate::AppState;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, State};

const WAIT: Duration = Duration::from_secs(30);
/// Nhóm poe.ninja có giá của thứ dùng để craft.
const PRICE_TYPES: [&str; 9] = ["Currency", "Essences", "Abyss", "Ritual", "Delirium", "Breach", "Runes", "SoulCores", "Idols"];

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BenchMod {
    pub text: String,
    pub prefix: bool,
    /// Rỗng khi pob2 không nhận ra mod.
    pub family: String,
    pub mod_id: String,
    pub tier: Option<u32>,
    /// Level mod, dùng cho Omen of Whittling.
    pub level: u32,
    pub fractured: bool,
    pub desecrated: bool,
    pub crafted: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BenchRead {
    pub base: String,
    pub ilvl: u32,
    pub max_prefixes: u32,
    pub max_suffixes: u32,
    pub mods: Vec<BenchMod>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BenchTier {
    pub tier: u32,
    pub text: String,
    pub level: u32,
    pub mod_id: String,
    pub chance: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BenchOut {
    pub family: String,
    pub prefix: bool,
    /// "normal" | "desecrated" | "essence" | "perfect_essence"
    pub pool: String,
    pub chance: f64,
    pub tiers: Vec<BenchTier>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BenchLook {
    pub weights: Option<String>,
    pub outcomes: Vec<BenchOut>,
}

fn str_of(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_owned()
}
fn num(v: &Value, k: &str, or: u32) -> u32 {
    v[k].as_u64().map_or(or, |n| n as u32)
}

pub fn parse_read(v: &Value) -> BenchRead {
    let side = |k: &str, prefix: bool| -> Vec<BenchMod> {
        v[k].as_array()
            .into_iter()
            .flatten()
            .map(|m| {
                let ok = m["resolved"].as_bool().unwrap_or(false);
                BenchMod {
                    text: str_of(m, "rawText"),
                    prefix,
                    family: if ok { str_of(m, "familyId") } else { String::new() },
                    mod_id: if ok { str_of(m, "modId") } else { String::new() },
                    tier: m["displayTier"].as_u64().filter(|_| ok).map(|t| t as u32),
                    level: num(m, "requiredLevel", 0),
                    fractured: m["fractured"].as_bool().unwrap_or(false),
                    desecrated: m["isDesecrated"].as_bool().unwrap_or(false),
                    crafted: m["isCrafted"].as_bool().unwrap_or(false),
                }
            })
            .collect()
    };
    let mut mods = side("prefixes", true);
    mods.extend(side("suffixes", false));
    BenchRead { base: str_of(v, "baseType"), ilvl: num(v, "ilvl", 0), max_prefixes: num(v, "maxPrefixes", 3), max_suffixes: num(v, "maxSuffixes", 3), mods }
}

pub fn parse_look(v: &Value) -> BenchLook {
    let outcomes = v["outcomes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|o| BenchOut {
            family: str_of(o, "familyId"),
            prefix: o["slot"] == "prefix",
            pool: str_of(o, "sourcePool"),
            chance: o["probability"].as_f64().unwrap_or(0.0),
            tiers: o["tiers"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|t| BenchTier {
                    tier: num(t, "displayTier", 1),
                    text: str_of(t, "statText"),
                    level: num(t, "ilvlReq", 0),
                    mod_id: str_of(t, "modId"),
                    chance: t["probability"].as_f64().unwrap_or(0.0),
                })
                .collect(),
        })
        .filter(|o: &BenchOut| !o.tiers.is_empty())
        .collect();
    BenchLook { weights: v["weightConfidence"].as_str().map(str::to_owned), outcomes }
}

/// Tên orb, essence, omen: chữ, dấu cách, nháy; không cho thành cờ lệnh.
fn check_name(n: &str) -> Result<(), String> {
    let ok = !n.is_empty() && n.len() <= 60 && n.chars().all(|c| c.is_ascii_alphanumeric() || " '’-".contains(c)) && !n.starts_with('-');
    if ok { Ok(()) } else { Err("tên currency không hợp lệ".into()) }
}

/// File tạm chứa món; tự xoá khi xong.
struct TempItem(PathBuf);
impl TempItem {
    fn new(text: &str) -> Result<TempItem, String> {
        if text.len() > 20_000 {
            return Err("món quá dài".into());
        }
        write_temp(&std::env::temp_dir(), "vpoe2-bench", text).map(TempItem)
    }
    fn path(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}
impl Drop for TempItem {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub fn read_blocking(text: &str) -> Result<BenchRead, String> {
    let file = TempItem::new(text)?;
    let v = pob2svc::with_pob(|pob| pob.run(&["craft", "inspect", "--file", &file.path()], WAIT).map_err(pob2_err))?;
    Ok(parse_read(&v))
}

pub fn look_blocking(text: &str, base: &str, ilvl: u32, lever: &str, omens: &[String]) -> Result<BenchLook, String> {
    check_base(base)?;
    check_name(lever)?;
    omens.iter().try_for_each(|o| check_name(o))?;
    let file = TempItem::new(text)?;
    let (path, level) = (file.path(), ilvl.clamp(1, 100).to_string());
    let mut args = vec!["craft", "odds", "--base", base.trim(), "--ilvl", &level, "--file", &path, "--lever", lever, "--outcomes"];
    for o in omens {
        args.extend(["--omen", o]);
    }
    let v = pob2svc::with_pob(|pob| pob.run(&args, WAIT).map_err(pob2_err))?;
    Ok(parse_look(&patch101::fixed(v)))
}

#[tauri::command]
pub async fn craft_read(text: String) -> Result<BenchRead, String> {
    tauri::async_runtime::spawn_blocking(move || read_blocking(&text)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn craft_look(text: String, base: String, ilvl: u32, lever: String, omens: Vec<String>) -> Result<BenchLook, String> {
    tauri::async_runtime::spawn_blocking(move || look_blocking(&text, &base, ilvl, &lever, &omens)).await.map_err(|e| e.to_string())?
}

/// Tên → giá Exalted theo poe.ninja. `fetch` = false: chỉ đọc giá đã lưu, không gọi mạng.
#[tauri::command]
pub async fn craft_prices(fetch: bool, app: AppHandle, state: State<'_, AppState>) -> Result<BTreeMap<String, f64>, String> {
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let path = crate::itemfilter::values_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let saved = if fetch { Some(valuables::refresh(&path, &league, &limiter, &PRICE_TYPES)?.0) } else { valuables::load(&path) };
        let mut out: BTreeMap<String, f64> = saved.iter().flat_map(|v| v.stacks()).cloned().collect();
        out.insert("Exalted Orb".into(), 1.0);
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_sides_flags_and_unknown_mods() {
        let v = json!({ "baseType": "Utility Wraps", "ilvl": 81, "maxPrefixes": 3, "maxSuffixes": 3,
            "prefixes": [{ "rawText": "88% increased Evasion and Energy Shield", "familyId": "DefencesPercent", "modId": "E6", "displayTier": 2, "requiredLevel": 60, "resolved": true, "fractured": true }],
            "suffixes": [{ "rawText": "lạ", "familyId": "x", "modId": "x", "displayTier": 1, "resolved": false }] });
        let r = parse_read(&v);
        assert_eq!((r.base.as_str(), r.ilvl, r.mods.len()), ("Utility Wraps", 81, 2));
        assert!(r.mods[0].prefix && r.mods[0].fractured && r.mods[0].tier == Some(2));
        assert_eq!((r.mods[1].tier, r.mods[1].family.as_str()), (None, ""));
    }

    #[test]
    fn looks_up_outcomes_with_tiers() {
        let v = json!({ "weightConfidence": "verified_community", "outcomes": [
            { "familyId": "ColdResistance", "slot": "suffix", "sourcePool": "normal", "probability": 0.08, "tiers": [{ "displayTier": 1, "statText": "+(41-45)% to Cold Resistance", "ilvlReq": 82, "modId": "ColdResist8", "probability": 0.017 }] },
            { "familyId": "Empty", "slot": "suffix", "tiers": [] }] });
        let l = parse_look(&v);
        assert_eq!(l.outcomes.len(), 1);
        assert!(!l.outcomes[0].prefix && l.outcomes[0].tiers[0].level == 82);
    }

    #[test]
    fn names_cannot_become_flags() {
        assert!(check_name("Greater Exalted Orb").is_ok() && check_name("Uul-Netol's Catalyst").is_ok());
        assert!(check_name("--file").is_err() && check_name("a;b").is_err() && check_name("").is_err());
    }

    /// pob2 thật: món do app viết ra (rune, Instill, Quality) phải được tính. Chạy với daemon thử riêng.
    #[test]
    #[ignore = "cần pob2"]
    fn live_measures_what_the_bench_writes() {
        pob2svc::accept_from_env();
        let build = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/maa_eviscerate_lv65");
        let measure = |t: &str| crate::check::check_item_blocking(&build, &std::env::temp_dir(), t).unwrap().results.remove(0);
        let life = |t: &str| measure(t).life_after;
        let glove = |x: &str| format!("Item Class: Gloves\nRarity: Rare\nVortex Grip\nUtility Wraps\n--------\nSockets: S\n--------\nItem Level: 81\n--------\n{x}+24% to Fire Resistance\n");
        assert!(life(&glove("+60 to maximum Life (rune)\n--------\n")) > life(&glove("")));
        let scrap = |q: &str| measure(&format!("Item Class: Body Armours\nRarity: Rare\nVortex Coat\nWarlord Cuirass\n--------\n{q}Item Level: 81\n--------\n80% increased Armour\n")).ehp_after;
        assert!(scrap("Quality: +20% (augmented)\n--------\n") > scrap(""), "Quality");
        let amulet = |x: &str| format!("Item Class: Amulets\nRarity: Rare\nDusk Charm\nGold Amulet\n--------\nItem Level: 80\n--------\n{x}+100 to maximum Life\n");
        assert!(life(&amulet("Allocates Behemoth (enchant)\n--------\n")) > life(&amulet("")), "Instill");
    }

    /// pob2 thật: nhẫn ra khoảng roll của 1.0.1, và món viết theo khoảng đó pob2 vẫn đọc đúng tier.
    #[test]
    #[ignore = "cần pob2"]
    fn live_ring_follows_1_0_1() {
        let ring = |x: &str| format!("Item Class: Rings\nRarity: Rare\nGale Loop\nSapphire Ring\n--------\nItem Level: 80\n--------\n{x}");
        let l = look_blocking(&ring("{ Suffix Modifier \"of Talent\" (Tier: 5) }\n9(9-12)% increased Cast Speed\n"), "Sapphire Ring", 80, "Exalted Orb", &[]).unwrap();
        let fire = l.outcomes.iter().find(|o| o.family == "FireDamagePercentage").unwrap();
        let low = fire.tiers.last().unwrap();
        assert_eq!((low.tier, low.text.as_str()), (6, "(12-14)% increased Fire Damage"));
        let total: f64 = l.outcomes.iter().map(|o| o.chance).sum();
        assert!((total - 1.0).abs() < 1e-3, "{total}");
        let back = read_blocking(&ring("{ Prefix Modifier \"Searing\" (Tier: 6) }\n14(12-14)% increased Fire Damage\n")).unwrap();
        assert_eq!((back.mods[0].tier, back.mods[0].family.as_str()), (Some(6), "FireDamagePercentage"));
    }

    /// pob2 thật: găng giả đủ 4 mod, hỏi Greater Exalted Orb và Perfect Chaos Orb.
    #[test]
    #[ignore = "cần pob2"]
    fn live_glove() {
        let text = "Item Class: Gloves\nRarity: Rare\nVortex Grip\nUtility Wraps\n--------\nItem Level: 81\n--------\n36% increased Evasion and Energy Shield\n+38 to maximum Life\n88% increased Evasion and Energy Shield\n+24% to Fire Resistance\n9% increased Attack Speed\n";
        let r = read_blocking(text).unwrap();
        assert_eq!(r.mods.iter().filter(|m| m.prefix).count(), 2, "{r:?}");
        assert!(r.mods.iter().all(|m| m.tier.is_some()));
        let ex = look_blocking(text, "Utility Wraps", 81, "Greater Exalted Orb", &[]).unwrap();
        assert!(ex.outcomes.iter().all(|o| o.tiers.iter().all(|t| t.level >= 35)));
        assert!(!ex.outcomes.iter().any(|o| o.family == "FireResistance"), "mod đã có thì không ra nữa");
        let side = look_blocking(text, "Utility Wraps", 81, "Exalted Orb", &["Omen of Sinistral Exaltation".into()]).unwrap();
        assert!(!side.outcomes.is_empty() && side.outcomes.iter().all(|o| o.prefix));
        assert!(look_blocking(text, "Utility Wraps", 81, "Regal Orb", &[]).is_err(), "món đã Rare");
    }
}
