// SPDX-License-Identifier: GPL-3.0-or-later
//! "Tôi đang mặc món này": thay một ô trong đồ thật bằng món đang soi, không phải xuất/nạp lại từ PoB2.
//! pob2 tự thay món trong daemon (`what-if equip --apply`) rồi xuất build; app chỉ lưu kết quả (`pobimport::save_current`).

use crate::check::{current_xml, pob2_err, write_temp, SLOT};
use crate::milestones::{attr, tags, unescape};
use crate::pobimport::{self, GearStatus};
use crate::{cache_dir, current_build_dir, log_line, pob2svc, AppState};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};

/// Ô → text món (định dạng PoB) của bộ đồ đang chọn trong PoB XML. Ô trống không có mặt.
pub fn worn_items(xml: &str) -> HashMap<String, String> {
    let (mut set, mut active) = (String::new(), None::<String>);
    let mut slots: Vec<(String, String)> = Vec::new();
    for (name, a) in tags(xml) {
        match name.as_str() {
            "Items" => active = attr(&a, "activeItemSet").map(str::to_owned),
            "ItemSet" => {
                set = attr(&a, "id").unwrap_or("").to_owned();
                active.get_or_insert_with(|| set.clone());
            }
            "Slot" if active.as_ref().is_none_or(|a| *a == set) => {
                if let (Some(n), Some(id)) = (attr(&a, "name"), attr(&a, "itemId").filter(|i| *i != "0")) {
                    slots.push((n.to_owned(), id.to_owned()));
                }
            }
            _ => {}
        }
    }
    let items = item_texts(xml);
    slots.into_iter().filter_map(|(n, id)| Some((n, items.get(&id)?.clone()))).collect()
}

/// id → text của mọi món trong PoB XML.
pub fn item_texts(xml: &str) -> HashMap<String, String> {
    let mut items = HashMap::new();
    for part in xml.split("<Item ").skip(1) {
        let Some((head, body)) = part.split_once('>') else { continue };
        let Some(id) = head.split("id=\"").nth(1).and_then(|s| s.split('"').next()) else { continue };
        let text = &body[..body.find('<').unwrap_or(body.len())];
        items.insert(id.to_owned(), unescape(text).lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n"));
    }
    items
}

/// Dòng tên trong text món của PoB (ngay sau `Rarity:`).
pub fn item_name(raw: &str) -> Option<&str> {
    let mut l = raw.lines().skip_while(|l| !l.starts_with("Rarity: "));
    l.next()?;
    l.next()
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct WearSlot {
    pub slot: String,
    /// Món đang ở ô đó theo build đang dùng.
    pub item: Option<String>,
}

/// Các ô món này mặc được; ô vũ khí của set khác chỉ có khi build đang dùng set đó.
fn slots_of(item: &item_text::ParsedItem, worn: &HashMap<String, String>) -> Vec<WearSlot> {
    let mut names: Vec<String> = item_text::slots_for(item).into_iter().map(str::to_owned).collect();
    let class = item.item_class.to_ascii_lowercase();
    if class.starts_with("one hand") || class == "claws" || class == "daggers" {
        names.push("Weapon 2".into());
    }
    if names.iter().any(|n| n == "Ring 1") && worn.contains_key("Ring 3") {
        names.push("Ring 3".into());
    }
    let other: Vec<String> = names
        .iter()
        .filter(|n| n.starts_with("Weapon"))
        .flat_map(|n| [format!("{n} Swap"), format!("{n} Set 3")])
        .filter(|n| worn.contains_key(n))
        .collect();
    names.extend(other);
    names.into_iter().map(|slot| WearSlot { item: worn.get(&slot).and_then(|r| item_name(r)).map(str::to_owned), slot }).collect()
}

/// Đồ đang mặc theo build đang dùng (đồ thật nếu có).
pub fn worn_in(dir: &Path) -> Result<(String, HashMap<String, String>), String> {
    let xml = std::fs::read_to_string(current_xml(dir)?.0).map_err(|e| e.to_string())?;
    let worn = worn_items(&xml);
    Ok((xml, worn))
}

fn slots_in(dir: &Path, text: &str) -> Result<Vec<WearSlot>, String> {
    let item = item_text::parse(&item_text::to_plain(text)).map_err(|e| format!("text không phải món đồ: {e}"))?;
    Ok(slots_of(&item, &worn_in(dir)?.1))
}

/// Thay `slot` bằng món `text` rồi đưa XML mới của build cho `save`. Món y hệt món đang ở ô đó thì XML giữ nguyên.
fn swap(dir: &Path, cache: &Path, text: &str, slot: &str, save: impl Fn(&str) -> Result<(), String>) -> Result<(), String> {
    if !slots_in(dir, text)?.iter().any(|s| s.slot == slot) {
        return Err(format!("Món này không mặc được ở ô {slot}"));
    }
    let tmp = write_temp(cache, "wear", &item_text::to_plain(text))?;
    let file = tmp.to_string_lossy().into_owned();
    let r = pob2svc::with_edit(dir, SLOT, |pob, key| {
        match pob.run(&["what-if", "equip", "--target", SLOT, "--slot", slot, "--item-file", &file, "--apply"], Duration::from_secs(60)) {
            Ok(v) if v.get("applied").and_then(Value::as_bool) == Some(true) => {}
            Ok(_) => return Err("pob2 không thay được món này".into()),
            Err(e) if e.code() == "POE2-NO-OP" => return save(&std::fs::read_to_string(&key.0).map_err(|e| e.to_string())?),
            Err(e) => return Err(pob2_err(e)),
        }
        let v = pob.run(&["export", "--format", "xml", "--target", SLOT], Duration::from_secs(60)).map_err(pob2_err)?;
        save(&pobimport::decode_code(v.get("code").and_then(Value::as_str).ok_or("pob2 không xuất được build")?)?)
    });
    let _ = std::fs::remove_file(&tmp);
    r
}

/// Đồ thật trước lần thay gần nhất, để Hoàn tác. Chỉ nhớ một bước, mất khi tắt app.
static UNDO: Mutex<Option<(PathBuf, pobimport::Current)>> = Mutex::new(None);

/// Vừa nạp hoặc bỏ cả nhân vật: bước thay món trước đó không còn nghĩa.
pub fn forget_undo() {
    *UNDO.lock().unwrap() = None;
}

pub fn wear_blocking(dir: &Path, cache: &Path, text: &str, slot: &str) -> Result<Option<GearStatus>, String> {
    let before = pobimport::read_current(dir);
    // Chưa nạp nhân vật: nền là build mẫu, nhớ ô nào đã là đồ thật để giao diện nói đúng.
    let worn = match &before {
        Some((_, None)) => None,
        Some((_, Some(w))) => Some(w.clone()),
        None => Some(Vec::new()),
    }
    .map(|mut w| {
        if !w.iter().any(|s| s == slot) {
            w.push(slot.to_owned());
        }
        w
    });
    swap(dir, cache, text, slot, |xml| {
        pobimport::keep_loaded_at(dir)?;
        pobimport::save_current(dir, xml, worn.as_deref())
    })?;
    *UNDO.lock().unwrap() = Some((dir.to_owned(), before));
    Ok(pobimport::status(dir))
}

#[tauri::command]
pub async fn wear_slots(text: String, state: State<'_, AppState>) -> Result<Vec<WearSlot>, String> {
    let dir = current_build_dir(&state)?;
    tauri::async_runtime::spawn_blocking(move || slots_in(&dir, &text)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn wear_item(text: String, slot: String, app: AppHandle, state: State<'_, AppState>) -> Result<Option<GearStatus>, String> {
    let dir = current_build_dir(&state)?;
    let cache = cache_dir(&app)?;
    let s = slot.clone();
    let r = tauri::async_runtime::spawn_blocking(move || wear_blocking(&dir, &cache, &text, &s)).await.map_err(|e| e.to_string())?;
    match &r {
        Ok(_) => {
            log_line(&app, &format!("wear_item slot={slot}"));
            let _ = app.emit("build-changed", ());
        }
        Err(e) => log_line(&app, &format!("wear_item slot={slot} lỗi: {e}")),
    }
    r
}

#[tauri::command]
pub async fn wear_undo(app: AppHandle, state: State<'_, AppState>) -> Result<Option<GearStatus>, String> {
    let dir = current_build_dir(&state)?;
    match UNDO.lock().unwrap().take() {
        Some((d, before)) if d == dir => pobimport::restore_current(&dir, before)?,
        _ => return Err("Không còn gì để hoàn tác".into()),
    }
    let _ = app.emit("build-changed", ());
    Ok(pobimport::status(&dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<PathOfBuilding2><Build level="80"/><Items activeItemSet="2">
<Item id="1">
	Rarity: RARE
Rage &amp; Track
Totemic Greaves
Implicits: 0
+10 to maximum Life
	<ModRange id="1" range="0.5"/>
</Item><Item id="2">
Rarity: UNIQUE
Old Sword
Sanctuary Sword
</Item>
<ItemSet id="1"><Slot itemId="2" name="Boots"/></ItemSet>
<ItemSet id="2"><Slot itemId="1" itemPbURL="" name="Boots"/><Slot itemId="0" name="Ring 1"/><Slot itemId="2" name="Weapon 1 Set 3"/></ItemSet></Items></PathOfBuilding2>"#;

    fn item(class: &str) -> item_text::ParsedItem {
        item_text::ParsedItem { item_class: class.into(), ..Default::default() }
    }

    #[test]
    fn reads_active_item_set() {
        let w = worn_items(XML);
        assert_eq!(w.len(), 2);
        assert_eq!(w["Boots"], "Rarity: RARE\nRage & Track\nTotemic Greaves\nImplicits: 0\n+10 to maximum Life");
        assert_eq!(item_name(&w["Weapon 1 Set 3"]), Some("Old Sword"));
        // Không ghi bộ đang chọn: lấy bộ đầu.
        assert_eq!(item_name(&worn_items(&XML.replace(" activeItemSet=\"2\"", ""))["Boots"]), Some("Old Sword"));
    }

    #[test]
    fn slots_offered() {
        let w = worn_items(XML);
        let names = |c: &str| slots_of(&item(c), &w).into_iter().map(|s| s.slot).collect::<Vec<_>>();
        assert_eq!(names("Boots"), ["Boots"]);
        assert_eq!(names("Rings"), ["Ring 1", "Ring 2"]);
        assert_eq!(names("Two Hand Swords"), ["Weapon 1", "Weapon 1 Set 3"]);
        assert_eq!(names("One Hand Swords"), ["Weapon 1", "Weapon 2", "Weapon 1 Set 3"]);
        assert!(names("Jewels").is_empty());
        assert_eq!(slots_of(&item("Boots"), &w)[0].item.as_deref(), Some("Rage & Track"));
    }

    /// pob2 thật, trên bản sao của build: thay 1 ô thì ô khác, cây và gem giữ nguyên; hoàn tác trả lại đúng.
    /// `cargo test -p poe2-overlay gear::tests::live_wear -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_wear() {
        pob2svc::accept_from_env();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/knight_cs");
        let d = std::env::temp_dir().join(format!("ovl-wear-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for f in ["plan.json", "step2_spirit.xml"] {
            std::fs::copy(src.join(f), d.join(f)).unwrap();
        }
        let read = || std::fs::read_to_string(current_xml(&d).unwrap().0).unwrap();
        let old = read();
        let ring = "Item Class: Rings\nRarity: Rare\nTest & Loop\nSapphire Ring\n--------\nItem Level: 80\n--------\n+25% to Cold Resistance (implicit)\n--------\n+100 to maximum Life\n";
        let t = std::time::Instant::now();
        let st = wear_blocking(&d, &d, ring, "Ring 2").unwrap().unwrap();
        eprintln!("thay một ô: {:?}", t.elapsed());
        assert_eq!(st.worn, Some(vec!["Ring 2".to_string()]));
        let (a, b) = (worn_items(&old), worn_items(&read()));
        assert_eq!(item_name(&b["Ring 2"]), Some("Test & Loop"));
        for (k, v) in a.iter().filter(|(k, _)| *k != "Ring 2") {
            assert_eq!(item_name(v), b.get(k).and_then(|r| item_name(r)), "{k}");
        }
        let nodes = |x: &str| crate::milestones::parse_milestone(x, 0).nodes;
        assert_eq!(nodes(&old), nodes(&read()));
        // Lần hai cùng món: không đổi gì, không lỗi, và không phải nạp lại build.
        let t = std::time::Instant::now();
        assert!(wear_blocking(&d, &d, ring, "Ring 2").is_ok());
        eprintln!("lần hai: {:?}", t.elapsed());
        assert!(t.elapsed() < Duration::from_secs(5));
        assert!(wear_blocking(&d, &d, ring, "Boots").is_err());
        // Đo lại: kiểm đồ đúng món vừa mặc thì ô đó không đổi chỉ số.
        let r = crate::check::check_item_blocking(&d, &d, ring).unwrap();
        let s = r.results.iter().find(|s| s.slot == "Ring 2").unwrap();
        assert_eq!(s.dps_before, s.dps_after);
        // Số đo trên bản trong daemon phải bằng số đo khi nạp lại từ file.
        let ehp = |r: &crate::check::CheckResult| r.results.iter().map(|s| (s.dps_before.round(), s.ehp_before.round())).collect::<Vec<_>>();
        pob2svc::lock().remove(SLOT);
        assert_eq!(ehp(&r), ehp(&crate::check::check_item_blocking(&d, &d, ring).unwrap()));
        let _ = std::fs::remove_dir_all(&d);
    }
}
