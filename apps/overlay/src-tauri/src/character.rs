// SPDX-License-Identifier: GPL-3.0-or-later
//! Trang Bây giờ (spec 35): nhân vật đang chơi đọc từ PoB XML đã nạp, gồm đồ, skill, cây. Cùng bộ đọc món dùng cho đồ của build mẫu.

use crate::gear::worn_items;
use crate::milestones::{attr, build_level, tags};
use crate::plan::{parse_skills, parse_specs, SkillGroup, TreeSpec};
use crate::pobimport;
use crate::{log_line, newbuild, AppState};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, State};

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct GearMod {
    /// "rune" | "enchant" | "implicit" | "fractured" | "desecrated" | "crafted" | "explicit"
    pub kind: &'static str,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GearItem {
    /// Tên ô trong PoB: "Ring 1", "Weapon 1 Swap", "Weapon 1 Set 3", "Jewel 19598".
    pub slot: String,
    /// Node của ô jewel trên cây.
    pub node: Option<u32>,
    pub rarity: String,
    /// Rare, Unique: tên riêng. Magic, Normal: cả dòng tên, base nằm trong đó.
    pub name: String,
    pub base: Option<String>,
    pub item_level: Option<u32>,
    pub quality: Option<u32>,
    pub req_level: Option<u32>,
    pub sockets: u32,
    pub runes: Vec<String>,
    /// Armour, Evasion… như PoB ghi.
    pub props: Vec<(String, String)>,
    pub mods: Vec<GearMod>,
    pub corrupted: bool,
}

const PROPS: &[&str] = &["Armour", "Evasion", "Evasion Rating", "Energy Shield", "Ward", "Runic Ward", "Spirit", "Radius", "Limited to"];

/// `{enchant}{rune}+36% to Cold Resistance` → (["enchant", "rune"], phần còn lại).
fn braces(mut line: &str) -> (Vec<&str>, &str) {
    let mut out = Vec::new();
    while let Some((tag, rest)) = line.strip_prefix('{').and_then(|r| r.split_once('}')) {
        out.push(tag);
        line = rest;
    }
    (out, line.trim())
}

/// "Quality: 20" → ("Quality", "20"). Tên khoá chỉ gồm chữ và khoảng trắng, để không nhầm với dòng mod.
fn header(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once(':')?;
    (!k.is_empty() && k.len() <= 24 && k.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')).then_some((k, v.trim()))
}

/// Một món theo định dạng của PoB.
fn parse_item(slot: &str, text: &str) -> Option<GearItem> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty()).skip_while(|l| !l.starts_with("Rarity: "));
    let rarity = lines.next()?.strip_prefix("Rarity: ")?.to_ascii_lowercase();
    let mut it = GearItem {
        slot: slot.to_owned(),
        rarity: match rarity.as_str() {
            "rare" => "Rare",
            "magic" => "Magic",
            "normal" => "Normal",
            _ => "Unique",
        }
        .into(),
        name: lines.next()?.to_owned(),
        ..Default::default()
    };
    if matches!(it.rarity.as_str(), "Rare" | "Unique") {
        it.base = lines.next().map(str::to_owned);
    }
    let mut implicits: Option<usize> = None;
    let mut variant: Option<&str> = None;
    for line in lines {
        if implicits.is_none() {
            if let Some((k, v)) = header(line) {
                match k {
                    "Implicits" => implicits = Some(v.parse().unwrap_or(0)),
                    "Item Level" => it.item_level = v.parse().ok(),
                    "Quality" => it.quality = v.parse().ok().filter(|q| *q > 0),
                    "LevelReq" => it.req_level = v.parse().ok().filter(|l| *l > 0),
                    "Sockets" => it.sockets = v.split_whitespace().count() as u32,
                    "Rune" if v != "None" => it.runes.push(v.to_owned()),
                    "Selected Variant" => variant = Some(v),
                    _ if PROPS.contains(&k) => it.props.push((k.to_owned(), v.to_owned())),
                    _ => {}
                }
                continue;
            }
        }
        match line {
            "Corrupted" | "Twice Corrupted" => {
                it.corrupted = true;
                continue;
            }
            "Mirrored" | "Sanctified" | "Split" | "Unidentified" => continue,
            _ => {}
        }
        let (tag, text) = braces(line);
        let implicit = implicits.as_mut().is_some_and(|n| {
            let yes = *n > 0;
            *n = n.saturating_sub(1);
            yes
        });
        let other = |t: &&str| t.strip_prefix("variant:").is_some_and(|v| variant.is_some_and(|s| !v.split(',').any(|x| x == s)));
        if text.is_empty() || tag.iter().any(other) {
            continue;
        }
        let kind = ["rune", "fractured", "desecrated", "crafted", "enchant"].into_iter().find(|k| tag.contains(k));
        it.mods.push(GearMod { kind: kind.unwrap_or(if implicit { "implicit" } else { "explicit" }), text: text.to_owned() });
    }
    Some(it)
}

/// Số thứ tự (từ 0) của cây đang chọn trong `<Tree activeSpec>`.
fn active_spec(xml: &str) -> usize {
    tags(xml)
        .iter()
        .find(|(n, _)| n == "Tree")
        .and_then(|(_, a)| attr(a, "activeSpec")?.parse::<usize>().ok())
        .unwrap_or(1)
        .saturating_sub(1)
}

/// Đồ của bộ đang chọn, kể cả jewel trên cây đang chọn. Sắp theo tên ô.
pub fn gear_of(xml: &str) -> Vec<GearItem> {
    let mut out: Vec<GearItem> = worn_items(xml).iter().filter(|(s, _)| !s.starts_with("Jewel ")).filter_map(|(s, t)| parse_item(s, t)).collect();
    let texts: HashMap<String, String> = crate::gear::item_texts(xml);
    let (want, mut spec) = (active_spec(xml) + 1, 0);
    for (name, a) in tags(xml) {
        match name.as_str() {
            "Spec" => spec += 1,
            "Socket" if spec == want => {
                let Some(node) = attr(&a, "nodeId").and_then(|n| n.parse::<u32>().ok()) else { continue };
                let Some(text) = attr(&a, "itemId").and_then(|i| texts.get(i)) else { continue };
                out.extend(parse_item(&format!("Jewel {node}"), text).map(|i| GearItem { node: Some(node), ..i }));
            }
            _ => {}
        }
    }
    out.sort_by(|a, b| a.slot.cmp(&b.slot));
    out
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CharacterView {
    pub at: u64,
    /// None = cả nhân vật. Có = mới có đồ ở các ô này, cây và gem chưa biết.
    pub worn: Option<Vec<String>>,
    pub level: Option<u32>,
    pub class: Option<String>,
    pub ascendancy: Option<String>,
    pub gear: Vec<GearItem>,
    pub skills: Vec<SkillGroup>,
    pub tree: Option<TreeSpec>,
    /// Có link đã nạp: bấm Cập nhật là đủ, không phải dán lại.
    pub has_link: bool,
}

pub fn view_of(dir: &Path) -> Option<CharacterView> {
    let st = pobimport::status(dir)?;
    let (xml, _) = pobimport::read_current(dir)?;
    let mut gear = gear_of(&xml);
    if let Some(w) = &st.worn {
        // Phần còn lại là của build mẫu, không phải của người chơi.
        gear.retain(|g| w.contains(&g.slot));
        return Some(CharacterView { at: st.at, worn: st.worn, level: None, class: None, ascendancy: None, gear, skills: vec![], tree: None, has_link: false });
    }
    let build = tags(&xml).into_iter().find(|(n, _)| n == "Build").map(|(_, a)| a).unwrap_or_default();
    let text = |k: &str| attr(&build, k).filter(|s| !s.is_empty() && *s != "None").map(str::to_owned);
    Some(CharacterView {
        at: st.at,
        worn: None,
        level: build_level(&xml),
        class: text("className"),
        ascendancy: text("ascendClassName"),
        gear,
        skills: parse_skills(&xml),
        tree: parse_specs(&xml).into_iter().nth(active_spec(&xml)),
        has_link: pobimport::saved_link(dir).is_some(),
    })
}

/// Thay cả nhân vật đang chơi.
pub fn replace(dir: &Path, xml: &str, link: Option<&str>) -> Result<(), String> {
    pobimport::save_current(dir, xml, None)?;
    pobimport::save_link(dir, link)?;
    crate::gear::forget_undo();
    Ok(())
}

/// Thư mục build đang chọn; chưa chọn thì trống, vì nhân vật không cần build.
pub fn dir_of(state: &AppState) -> PathBuf {
    state.config.lock().unwrap().build_dir.clone().map(PathBuf::from).unwrap_or_default()
}

#[tauri::command]
pub fn character_view(state: State<AppState>) -> Option<CharacterView> {
    view_of(&dir_of(&state))
}

/// `source`: link poe.ninja/pobb.in hoặc mã PoB2; None = nạp lại link lần trước. Mỗi lần bấm nạp đúng một nhân vật.
#[tauri::command]
pub async fn character_import(source: Option<String>, app: AppHandle, state: State<'_, AppState>) -> Result<Option<CharacterView>, String> {
    let dir = dir_of(&state);
    let d = dir.clone();
    let r = tauri::async_runtime::spawn_blocking(move || {
        let src = source.or_else(|| pobimport::saved_link(&d)).ok_or("Chưa có link nào để cập nhật. Dán link hoặc mã trước.")?;
        let (xml, link) = newbuild::fetch_xml(&src)?;
        replace(&d, &xml, link.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?;
    log_line(&app, &format!("character_import ok={}", r.is_ok()));
    r?;
    let _ = app.emit("build-changed", ());
    Ok(view_of(&dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<PathOfBuilding2><Build level="91" className="Duelist" ascendClassName="Master at Arms" mainSocketGroup="2"/>
<Tree activeSpec="2"><Spec nodes="1"><Sockets><Socket itemId="1" nodeId="5"/></Sockets></Spec>
<Spec title="b" nodes="1,2"><Sockets><Socket itemId="3" nodeId="7"/><Socket itemId="0" nodeId="8"/></Sockets></Spec></Tree>
<Skills activeSkillSet="1"><SkillSet id="1"><Skill enabled="true"></Skill><Skill enabled="true"><Gem nameSpec="Cyclone" gemId="g"/></Skill></SkillSet></Skills>
<Items activeItemSet="1">
<Item id="1">
	Rarity: RARE
Vortex &amp; Veil
Abyssal Cuirass
Armour: 1376
Unique ID: 71b
Item Level: 76
Quality: 20
Sockets: S S
Rune: Greater Glacial Rune
Rune: None
LevelReq: 73
Implicits: 2
{enchant}{rune}Bonded: +40 to maximum Life
+5% to Fire Resistance
{fractured}+273 to Armour
{range:0.5}{tags:life}+188 to maximum Life
Corrupted
	<ModRange id="4" range="0.5"/>
</Item><Item id="2">
Rarity: MAGIC
Clinician's Silver Charm of the Wide
Item Level: 60
Implicits: 0
23% increased Duration
</Item><Item id="3">
Rarity: UNIQUE
Old Jewel
Ruby
Variant: One
Variant: Two
Selected Variant: 2
Radius: Small
Implicits: 0
{variant:1}10% increased Damage
{variant:1,2}20% increased Damage
</Item>
<ItemSet id="1"><Slot itemId="1" name="Body Armour"/><Slot itemId="2" name="Charm 1"/><Slot itemId="0" name="Belt"/></ItemSet></Items></PathOfBuilding2>"#;

    #[test]
    fn reads_items_of_active_set_and_tree() {
        let g = gear_of(XML);
        assert_eq!(g.iter().map(|i| i.slot.as_str()).collect::<Vec<_>>(), ["Body Armour", "Charm 1", "Jewel 7"]);
        let b = &g[0];
        assert_eq!((b.rarity.as_str(), b.name.as_str(), b.base.as_deref()), ("Rare", "Vortex & Veil", Some("Abyssal Cuirass")));
        assert_eq!((b.item_level, b.quality, b.req_level, b.sockets, b.corrupted), (Some(76), Some(20), Some(73), 2, true));
        assert_eq!(b.runes, ["Greater Glacial Rune"]);
        assert_eq!(b.props, [("Armour".to_string(), "1376".to_string())]);
        assert_eq!(b.mods.iter().map(|m| (m.kind, m.text.as_str())).collect::<Vec<_>>(), [
            ("rune", "Bonded: +40 to maximum Life"), ("implicit", "+5% to Fire Resistance"), ("fractured", "+273 to Armour"), ("explicit", "+188 to maximum Life"),
        ]);
        assert_eq!((g[1].name.as_str(), g[1].base.as_deref(), g[1].mods.len()), ("Clinician's Silver Charm of the Wide", None, 1));
        assert_eq!((g[2].node, g[2].mods.len(), g[2].mods[0].text.as_str()), (Some(7), 1, "20% increased Damage"));
    }

    #[test]
    fn view_whole_or_partial() {
        let d = std::env::temp_dir().join(format!("ovl-char-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("plan.json"), r#"{"pobXml":"s.xml"}"#).unwrap();
        assert!(view_of(&d).is_none());
        pobimport::save_current(&d, XML, Some(&["Charm 1".to_string()])).unwrap();
        let v = view_of(&d).unwrap();
        assert_eq!(v.gear.iter().map(|g| g.slot.as_str()).collect::<Vec<_>>(), ["Charm 1"]);
        assert!(v.tree.is_none() && v.skills.is_empty() && v.level.is_none());
        replace(&d, XML, Some("https://poe.ninja/x")).unwrap();
        let v = view_of(&d).unwrap();
        assert_eq!((v.level, v.ascendancy.as_deref(), v.gear.len(), v.has_link), (Some(91), Some("Master at Arms"), 3, true));
        assert_eq!(v.tree.unwrap().nodes, [1, 2]);
        assert!(v.skills.len() == 1 && v.skills[0].main, "nhóm trống vẫn được đếm khi tìm skill chính");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Build thật trên máy: đủ đồ ở cả hai phía, đo được cả nhân vật lẫn mục tiêu mà không lẫn nhau.
    /// `BUILD=<thư mục> cargo test -p poe2-overlay --lib character::tests::live_build -- --ignored --nocapture`. Chỉ in số lượng.
    #[test]
    #[ignore]
    fn live_build() {
        crate::pob2svc::accept_from_env();
        let dir = PathBuf::from(std::env::var("BUILD").unwrap());
        let cache = std::env::temp_dir().join("ovl-char-live");
        let v = view_of(&dir).expect("chưa có đồ thật");
        let goal = crate::plan::load_build(&dir).unwrap();
        let empty = |g: &[GearItem]| g.iter().filter(|i| i.mods.is_empty()).map(|i| i.slot.clone()).collect::<Vec<_>>();
        eprintln!("nhân vật: {} món (không mod: {:?}), {} gem; mục tiêu: {} món (không mod: {:?})", v.gear.len(), empty(&v.gear), v.skills.len(), goal.gear.len(), empty(&goal.gear));
        for g in [false, true] {
            let s = crate::stats::measure_blocking(&dir, &cache, g).unwrap();
            eprintln!("mục tiêu={g}: có DPS={} EHP={:?}", s.dps.is_some(), s.ehp.map(f64::round));
            assert!(crate::stats::cached_blocking(&dir, &cache, g).is_some());
        }
    }

    /// Link hoặc mã thật: `CHAR=<link|mã> cargo test -p poe2-overlay --lib character::tests::live -- --ignored --nocapture`.
    /// Chỉ in số lượng, không in tên.
    #[test]
    #[ignore]
    fn live() {
        let (xml, link) = newbuild::fetch_xml(&std::env::var("CHAR").unwrap()).unwrap();
        let g = gear_of(&xml);
        eprintln!("link={} đồ={} nhóm gem={} node={}", link.is_some(), g.len(), parse_skills(&xml).len(), parse_specs(&xml)[0].nodes.len());
        assert!(g.len() > 8);
    }
}
