// SPDX-License-Identifier: GPL-3.0-or-later
//! Kho vật phẩm: một `inventory.json` cạnh `config.json`, dùng chung cho mọi build (kiểu `advisor_core::craft_fit::Inventory`).
//! Tới 1.4.2 mỗi build có một kho riêng: `merge_old` gộp chúng lại ở lần mở đầu, không sửa file cũ.

use advisor_core::{CurrencyEntry, Inventory, ItemEntry};
use std::path::{Path, PathBuf};

pub fn path(dir: &Path) -> PathBuf {
    dir.join("inventory.json")
}

/// Món xếp chồng (currency, omen, essence…): tên và số viên. Trang bị thì `None`.
fn stack_of(text: &str) -> Option<(String, u32)> {
    let it = item_text::parse(text).ok().filter(item_text::is_currency)?;
    let n = it.stack_size.map_or(1, |s| s.0);
    Some((it.base_type.or(it.name)?, n))
}

/// Bản 1.4.2 trở về trước ghi currency thêm từ Kiểm giá vào `items`: chuyển về đúng chỗ. Một loại có nhiều lần ghi
/// thì lấy lần mới nhất, vì người chơi bấm lại khi không thấy số đổi.
fn rescue_currency(inv: &mut Inventory) {
    let mut found: Vec<(String, u32, String)> = vec![];
    inv.items.retain(|i| {
        let Some((name, n)) = stack_of(&i.text) else { return true };
        found.retain(|f| f.0 != name);
        found.push((name, n, i.read_at.clone()));
        false
    });
    for (name, n, at) in found {
        let keep = inv.updated_at.take();
        let _ = apply_currency_to(inv, &name, n, "add", &at);
        inv.updated_at = keep;
    }
}

/// Không có file → kho rỗng với `league` đã cho.
pub fn load(dir: &Path, league: Option<String>) -> Result<Inventory, String> {
    let p = path(dir);
    if !p.is_file() {
        return Ok(Inventory { league, ..Inventory::default() });
    }
    let text = std::fs::read_to_string(&p).map_err(|e| format!("không đọc được {}: {e}", p.display()))?;
    let mut inv = Inventory::from_json(&text).map_err(|e| e.0)?;
    rescue_currency(&mut inv);
    Ok(inv)
}

/// Gộp kho riêng của từng build trong các thư mục `roots`: lấy kho sửa gần nhất làm gốc, rồi thêm loại currency và món đồ
/// chỉ có ở kho cũ hơn. Không cộng số của cùng một loại, vì các kho thường ghi lại cùng một chồng. Kho ghi league khác thì bỏ.
pub fn merge_old(roots: &[PathBuf]) -> Option<Inventory> {
    let mut old: Vec<Inventory> = roots
        .iter()
        .filter_map(|r| std::fs::read_dir(r).ok())
        .flatten()
        .filter_map(|e| load(&e.ok()?.path(), None).ok())
        .filter(|i| !i.currency.is_empty() || !i.items.is_empty())
        .collect();
    old.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    let mut old = old.into_iter();
    let mut inv = old.next()?;
    for o in old {
        if inv.league.is_some() && o.league.is_some() && inv.league != o.league {
            continue;
        }
        inv.league = inv.league.or(o.league);
        for c in o.currency {
            if c.count > 0 && !inv.currency.iter().any(|x| x.name.eq_ignore_ascii_case(&c.name)) {
                inv.currency.push(c);
            }
        }
        for i in o.items {
            if !inv.items.iter().any(|x| x.text == i.text) {
                inv.items.push(i);
            }
        }
    }
    Some(inv)
}

/// Ghi file tạm rồi rename.
pub fn save(dir: &Path, inv: &Inventory) -> Result<(), String> {
    let p = path(dir);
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

/// Currency thì cộng vào số lượng, món khác thì thêm vào danh sách đồ.
pub fn add_item_to(inv: &mut Inventory, text: &str, note: &str, now: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("text món đồ rỗng".into());
    }
    if let Some((name, n)) = stack_of(text) {
        return apply_currency_to(inv, &name, n, "add", now);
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

    fn stack(name: &str, n: &str) -> String {
        format!("Item Class: Stackable Currency\nRarity: Currency\n{name}\n--------\nStack Size: {n}/20\n--------\nAugments a Rare item with a new random modifier\n")
    }

    #[test]
    fn currency_text_is_counted_not_listed() {
        let mut inv = Inventory::default();
        add_item_to(&mut inv, &stack("Exalted Orb", "64"), "", "t1").unwrap();
        add_item_to(&mut inv, &stack("Exalted Orb", "1,012"), "", "t2").unwrap();
        add_item_to(&mut inv, "Item Class: Omen\nRarity: Currency\nOmen of Sinistral Annulment\n--------\nStack Size: 1/10\n", "", "t3").unwrap();
        assert!(inv.items.is_empty());
        let got: Vec<_> = inv.currency.iter().map(|c| (c.name.as_str(), c.count)).collect();
        assert_eq!(got, [("Exalted Orb", 1076), ("Omen of Sinistral Annulment", 1)]);
    }

    #[test]
    fn load_moves_misfiled_currency() {
        let dir = std::env::temp_dir().join(format!("ovl-inv-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let item = |text: String, at: &str| ItemEntry { text, note: None, source: "copied".into(), read_at: at.into() };
        let mut old = Inventory { updated_at: Some("t9".into()), ..Inventory::default() };
        apply_currency_to(&mut old, "Chaos Orb", 5, "set", "t0").unwrap();
        old.updated_at = Some("t9".into());
        old.items = vec![
            item(stack("Perfect Jeweller's Orb", "9"), "t1"),
            item("Item Class: Rings\nRarity: Rare\nDoom Loop\nGold Ring\n".into(), "t2"),
            item(stack("Chaos Orb", "185"), "t3"),
            item(stack("Perfect Jeweller's Orb", "11"), "t4"),
        ];
        save(&dir, &old).unwrap();
        let inv = load(&dir, None).unwrap();
        assert_eq!(inv.items.len(), 1);
        assert_eq!(inv.updated_at.as_deref(), Some("t9"));
        let got: Vec<_> = inv.currency.iter().map(|c| (c.name.as_str(), c.count, c.read_at.as_str())).collect();
        assert_eq!(got, [("Chaos Orb", 190, "t3"), ("Perfect Jeweller's Orb", 11, "t4")]);
        // Lưu rồi nạp lại không cộng thêm lần nữa.
        save(&dir, &inv).unwrap();
        assert_eq!(load(&dir, None).unwrap().currency[0].count, 190);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_build_stashes_merge_newest_first() {
        let root = std::env::temp_dir().join(format!("ovl-inv-merge-{}", std::process::id()));
        let put = |build: &str, league: Option<&str>, at: &str, cur: &[(&str, u32)], items: &[&str]| {
            let d = root.join(build);
            std::fs::create_dir_all(&d).unwrap();
            let mut i = Inventory { league: league.map(str::to_owned), ..Inventory::default() };
            for (n, c) in cur {
                apply_currency_to(&mut i, n, *c, "set", at).unwrap();
            }
            for t in items {
                add_item_to(&mut i, t, "", at).unwrap();
            }
            i.updated_at = Some(at.into());
            save(&d, &i).unwrap();
        };
        let ring = "Item Class: Rings\nRarity: Rare\nDoom Loop\nGold Ring\n";
        put("a", Some("Fate"), "2026-12-16T00:00:00Z", &[("Exalted Orb", 900), ("Regal Orb", 7), ("Vaal Orb", 0)], &[ring]);
        put("b", None, "2027-01-01T00:00:00Z", &[("Exalted Orb", 64)], &[ring]);
        put("c", Some("Standard"), "2026-12-20T00:00:00Z", &[("Divine Orb", 5)], &[]);
        std::fs::create_dir_all(root.join("d")).unwrap(); // build chưa có kho
        // "b" mới nhất nhưng không ghi league; "c" cho league Standard nên "a" (Fate) bị bỏ.
        let inv = merge_old(&[root.join("khong-co"), root.clone()]).unwrap();
        let got: Vec<_> = inv.currency.iter().map(|c| (c.name.as_str(), c.count)).collect();
        assert_eq!(got, [("Exalted Orb", 64), ("Divine Orb", 5)]);
        std::fs::remove_dir_all(root.join("c")).unwrap();
        let inv = merge_old(std::slice::from_ref(&root)).unwrap();
        let got: Vec<_> = inv.currency.iter().map(|c| (c.name.as_str(), c.count)).collect();
        assert_eq!(got, [("Exalted Orb", 64), ("Regal Orb", 7)]);
        assert_eq!((inv.items.len(), inv.league.as_deref()), (1, Some("Fate")));
        assert_eq!(inv.updated_at.as_deref(), Some("2027-01-01T00:00:00Z"));
        let _ = std::fs::remove_dir_all(&root);
        assert!(merge_old(&[root]).is_none());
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
