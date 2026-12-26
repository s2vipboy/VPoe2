// SPDX-License-Identifier: GPL-3.0-or-later
//! Tìm rune và unique theo hiệu ứng (spec 36 §5): ghép dữ liệu ExileDB đã tải với giá poe.ninja đã lưu.

use crate::valuables::{self, Valuables};
use crate::{gamedata, trade, AppState};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use tauri::{AppHandle, State};

/// Nhóm poe.ninja có giá của rune/soul core/idol… và unique.
const PRICE_TYPES: [&str; 13] = [
    "SoulCores", "Idols", "Runes", "Abyss", "Expedition", "UniqueWeapons", "UniqueArmours", "UniqueAccessories", "UniqueJewels",
    "UniqueFlasks", "UniqueCharms", "UniqueTablets", "UniqueSanctumRelics",
];
/// Nhóm dòng của các lựa chọn (`choices`) của unique.
const CHOICE: &str = "choice";
const NO_DATA: &str = "Chưa tải dữ liệu ExileDB. Vào Cài đặt → Dữ liệu để tải.";

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EffectGroup {
    /// "Martial Weapon" | "Wand or Staff" | "Armour" | …; unique: ô đồ.
    pub slot: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EffectItem {
    /// "Rune" | "Soul Core" | "Idol" | … | "Unique"
    pub kind: String,
    pub name: String,
    /// Base của unique.
    pub base: Option<String>,
    pub level: u32,
    pub effects: Vec<EffectGroup>,
    /// Giá poe.ninja đã lưu; None = chưa có giá.
    pub ex: Option<f64>,
    pub listings: Option<u64>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EffectCatalog {
    pub items: Vec<EffectItem>,
    /// Giây Unix của giá cũ nhất đang dùng; None = chưa có giá nào.
    pub prices_at: Option<u64>,
    /// Lấy giá thiếu nhóm nào.
    pub warning: Option<String>,
}

fn records(v: &Value) -> &[Value] {
    v.get("records").and_then(Value::as_array).or_else(|| v.as_array()).map(Vec::as_slice).unwrap_or(&[])
}

fn text(r: &Value, k: &str) -> Option<String> {
    r.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned)
}

fn level(r: &Value) -> u32 {
    r["level"].as_u64().and_then(|l| u32::try_from(l).ok()).unwrap_or(0)
}

fn strings(v: &Value) -> impl Iterator<Item = String> + '_ {
    v.as_array().into_iter().flatten().filter_map(|l| l.as_str().map(str::to_owned))
}

/// "SoulCore" → "Soul Core".
fn spaced(kind: &str) -> String {
    let mut out = String::new();
    for c in kind.chars() {
        if c.is_uppercase() && !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Thuần: ghép hai bộ dữ liệu ExileDB với giá đã lưu.
pub fn catalog(runes: &Value, uniques: &Value, prices: Option<&Valuables>) -> EffectCatalog {
    let parts = || prices.into_iter().flat_map(|v| v.parts.iter()).filter(|(k, _)| PRICE_TYPES.contains(&k.as_str())).map(|(_, p)| p);
    let stacks: HashMap<&str, f64> = parts().flat_map(|p| &p.stacks).map(|(n, ex)| (n.as_str(), *ex)).collect();
    let mut by_base = HashMap::new();
    let mut by_name = HashMap::new();
    for u in parts().flat_map(|p| &p.uniques) {
        by_base.insert((u.name.as_str(), u.base.as_str()), u);
        // Nhiều base cùng tên: lấy giá của bản nhiều người bán nhất.
        let best = by_name.entry(u.name.as_str()).or_insert(u);
        if u.listings > best.listings {
            *best = u;
        }
    }

    let mut items = Vec::new();
    for r in records(runes) {
        let Some(name) = text(r, "name") else { continue };
        let effects: Vec<EffectGroup> = r["effects"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| EffectGroup { slot: text(e, "slot").unwrap_or_default(), lines: strings(&e["lines"]).collect() })
            .filter(|g| !g.lines.is_empty())
            .collect();
        if effects.is_empty() {
            continue;
        }
        items.push(EffectItem {
            kind: spaced(&text(r, "kind").unwrap_or_else(|| "Rune".into())),
            ex: stacks.get(name.as_str()).copied(),
            name,
            base: None,
            level: level(r),
            effects,
            listings: None,
            source: None,
        });
    }
    for u in records(uniques) {
        let Some(name) = text(u, "name") else { continue };
        let source = text(u, "source");
        if u["legacy"].as_bool().unwrap_or(false) || source.as_deref() == Some("No longer obtainable") {
            continue;
        }
        let slot = text(u, "slot").unwrap_or_default();
        let lines: Vec<String> = strings(&u["implicits"]).chain(strings(&u["explicits"])).collect();
        let mut choices: Vec<String> = Vec::new();
        for option in u["choices"].as_array().into_iter().flatten().flat_map(|c| c["options"].as_array().into_iter().flatten()) {
            for line in strings(option) {
                if !choices.contains(&line) {
                    choices.push(line);
                }
            }
        }
        if lines.is_empty() && choices.is_empty() {
            continue;
        }
        // Nhóm đầu luôn mang ô đồ, kể cả khi mọi dòng đều nằm trong lựa chọn.
        let mut effects = vec![EffectGroup { slot, lines }];
        if !choices.is_empty() {
            effects.push(EffectGroup { slot: CHOICE.into(), lines: choices });
        }
        let base = text(u, "base");
        let price = base.as_deref().and_then(|b| by_base.get(&(name.as_str(), b))).or_else(|| by_name.get(name.as_str()));
        items.push(EffectItem {
            kind: "Unique".into(),
            ex: price.map(|p| p.ex),
            listings: price.map(|p| p.listings),
            name,
            base,
            level: level(u),
            effects,
            source,
        });
    }
    let prices_at = prices
        .into_iter()
        .flat_map(|v| v.parts.iter())
        .filter(|(k, p)| PRICE_TYPES.contains(&k.as_str()) && !(p.stacks.is_empty() && p.uniques.is_empty()))
        .map(|(_, p)| p.at)
        .min();
    EffectCatalog { items, prices_at, warning: None }
}

fn read_data(root: &Path) -> Result<(Value, Value), String> {
    let build = gamedata::load_state(root).current_build.ok_or(NO_DATA)?;
    let read = |file: &str| -> Result<Value, String> {
        let t = std::fs::read_to_string(root.join(&build).join(file)).map_err(|_| NO_DATA)?;
        serde_json::from_str(&t).map_err(|_| NO_DATA.into())
    };
    Ok((read("runes.json")?, read("uniques.json")?))
}

#[tauri::command]
pub async fn effect_catalog(app: AppHandle, state: State<'_, AppState>) -> Result<EffectCatalog, String> {
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let root = crate::gamedata_root(&app)?;
    let path = crate::itemfilter::values_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let (runes, uniques) = read_data(&root)?;
        // Không gọi mạng: chưa biết league đang chơi thì dùng bảng giá đã lưu.
        let known = trade::known_league(&league);
        let prices = valuables::load(&path).filter(|v| known.as_ref().is_none_or(|l| *l == v.league));
        Ok(catalog(&runes, &uniques, prices.as_ref()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn effect_prices(app: AppHandle, state: State<'_, AppState>) -> Result<EffectCatalog, String> {
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let root = crate::gamedata_root(&app)?;
    let path = crate::itemfilter::values_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let (runes, uniques) = read_data(&root)?;
        let (prices, warning) = valuables::refresh(&path, &league, &limiter, &PRICE_TYPES)?;
        Ok(EffectCatalog { warning, ..catalog(&runes, &uniques, Some(&prices)) })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::valuables::{Part, UniquePrice};
    use serde_json::json;

    fn prices() -> Valuables {
        let u = |name: &str, base: &str, ex: f64, listings| UniquePrice { name: name.into(), base: base.into(), ex, listings };
        let mut v = Valuables::default();
        v.parts.insert("Runes".into(), Part { at: 200, stacks: vec![("Test Rune".into(), 3.0)], ..Default::default() });
        v.parts.insert(
            "UniqueArmours".into(),
            Part { at: 100, uniques: vec![u("Twin", "Iron Hat", 5.0, 2), u("Twin", "Silk Hat", 9.0, 30)], ..Default::default() },
        );
        // Nhóm không dùng: không tính vào tuổi giá.
        v.parts.insert("Currency".into(), Part { at: 1, stacks: vec![("Other".into(), 1.0)], ..Default::default() });
        v
    }

    #[test]
    fn builds_catalog() {
        let runes = json!({"records": [
            {"name": "Test Rune", "kind": "SoulCore", "level": null, "effects": [
                {"slot": "Armour", "lines": ["+10% to Fire Resistance"]}, {"slot": "Wand", "lines": []}]},
            {"name": "Empty Rune", "kind": "Rune", "effects": [{"slot": "Armour", "lines": []}]},
        ]});
        let hat = |name: &str, base: &str| json!({"name": name, "base": base, "slot": "Helmet", "level": 5, "implicits": [], "explicits": ["a"]});
        let mut old = hat("Gone", "Iron Hat");
        old["legacy"] = json!(true);
        let mut lost = hat("Lost", "Iron Hat");
        lost["source"] = json!("No longer obtainable");
        let pick = json!({"name": "Picker", "base": "Gem", "slot": "Jewel", "explicits": null,
            "choices": [{"options": [["x", "y"], ["x"]]}]});
        let uniques = json!({"records": [hat("Twin", "Iron Hat"), hat("Twin", "Felt Hat"), old, lost, pick]});

        let c = catalog(&runes, &uniques, Some(&prices()));
        assert_eq!(c.prices_at, Some(100));
        let names: Vec<_> = c.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["Test Rune", "Twin", "Twin", "Picker"]);
        assert_eq!((c.items[0].kind.as_str(), c.items[0].level, c.items[0].ex, c.items[0].effects.len()), ("Soul Core", 0, Some(3.0), 1));
        assert_eq!((c.items[1].ex, c.items[2].ex), (Some(5.0), Some(9.0)));
        let p = &c.items[3];
        assert_eq!((p.ex, p.effects[0].slot.as_str(), p.effects[0].lines.len()), (None, "Jewel", 0));
        assert_eq!(p.effects[1], EffectGroup { slot: CHOICE.into(), lines: vec!["x".into(), "y".into()] });

        let none = catalog(&runes, &uniques, None);
        assert_eq!(none.prices_at, None);
        assert!(none.items.iter().all(|i| i.ex.is_none()));
    }

    /// Dữ liệu thật trên máy: chỉ in số lượng.
    #[test]
    #[ignore]
    fn live_catalog() {
        let env = |k: &str| std::path::PathBuf::from(std::env::var(k).unwrap()).join("dev.vietvh.poe2advisor");
        let (runes, uniques) = read_data(&env("APPDATA").join("gamedata")).unwrap();
        let prices = valuables::load(&env("LOCALAPPDATA").join("valuables.json"));
        let c = catalog(&runes, &uniques, prices.as_ref());
        let count = |unique: bool| {
            let l = c.items.iter().filter(|i| (i.kind == "Unique") == unique);
            (l.clone().count(), l.filter(|i| i.ex.is_some()).count())
        };
        println!("augment (tổng, có giá) {:?}; unique (tổng, có giá) {:?}", count(false), count(true));
    }
}
