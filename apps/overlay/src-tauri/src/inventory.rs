// SPDX-License-Identifier: GPL-3.0-or-later
//! Kho vật phẩm: `<build_dir>/inventory.json` (kiểu `advisor_core::craft_fit::Inventory`).

use advisor_core::{CurrencyEntry, Inventory, ItemEntry};
use std::path::{Path, PathBuf};

pub fn path(build_dir: &Path) -> PathBuf {
    build_dir.join("inventory.json")
}

/// Không có file → kho rỗng với `league` = league của plan.
pub fn load(build_dir: &Path, league: Option<String>) -> Result<Inventory, String> {
    let p = path(build_dir);
    if !p.is_file() {
        return Ok(Inventory { league, ..Inventory::default() });
    }
    let text = std::fs::read_to_string(&p).map_err(|e| format!("không đọc được {}: {e}", p.display()))?;
    Inventory::from_json(&text).map_err(|e| e.0)
}

/// Ghi file tạm rồi rename.
pub fn save(build_dir: &Path, inv: &Inventory) -> Result<(), String> {
    let p = path(build_dir);
    let json = serde_json::to_string_pretty(inv).map_err(|e| e.to_string())?;
    crate::config::write_atomic(&p, json)
}

pub fn apply_currency_to(inv: &mut Inventory, name: &str, count: u32, mode: &str, now: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("tên currency rỗng".into());
    }
    if mode != "set" && mode != "add" {
        return Err(format!("mode '{mode}' không hợp lệ (set|add)"));
    }
    match inv.currency.iter_mut().find(|c| c.name.eq_ignore_ascii_case(name)) {
        Some(c) => {
            c.count = if mode == "add" { c.count.saturating_add(count) } else { count };
            c.source = "copied".into();
            c.read_at = now.to_owned();
        }
        None => inv.currency.push(CurrencyEntry {
            name: name.to_owned(),
            count,
            source: "copied".into(),
            read_at: now.to_owned(),
        }),
    }
    inv.updated_at = Some(now.to_owned());
    Ok(())
}

pub fn add_item_to(inv: &mut Inventory, text: &str, note: &str, now: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("text món đồ rỗng".into());
    }
    let note = note.trim();
    inv.items.push(ItemEntry {
        text: text.to_owned(),
        note: (!note.is_empty()).then(|| note.to_owned()),
        source: "copied".into(),
        read_at: now.to_owned(),
    });
    inv.updated_at = Some(now.to_owned());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currency_set_add_case_insensitive() {
        let mut inv = Inventory::default();
        apply_currency_to(&mut inv, "Exalted Orb", 12, "set", "t1").unwrap();
        apply_currency_to(&mut inv, "exalted orb", 3, "add", "t2").unwrap();
        assert_eq!(inv.currency.len(), 1);
        assert_eq!(inv.currency[0].count, 15);
        assert_eq!(inv.currency[0].read_at, "t2");
        apply_currency_to(&mut inv, "EXALTED ORB", 4, "set", "t3").unwrap();
        assert_eq!(inv.currency[0].count, 4);
        assert!(apply_currency_to(&mut inv, "x", 1, "bogus", "t").is_err());
    }

    #[test]
    fn add_item_and_roundtrip() {
        let dir = std::env::temp_dir().join(format!("ovl-inv-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut inv = load(&dir, Some("Fate".into())).unwrap();
        assert_eq!(inv.league.as_deref(), Some("Fate"));
        add_item_to(&mut inv, "Item Class: Rings", "  ghi chú ", "t").unwrap();
        assert!(add_item_to(&mut inv, "  ", "", "t").is_err());
        save(&dir, &inv).unwrap();
        let back = load(&dir, None).unwrap();
        assert_eq!(back.items.len(), 1);
        assert_eq!(back.items[0].note.as_deref(), Some("ghi chú"));
        assert!(!dir.join("inventory.json.tmp").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
