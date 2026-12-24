// SPDX-License-Identifier: GPL-3.0-or-later
//! Tra tên món theo danh mục chợ (`data/trade-items.json`): nhóm của base, base trong tên món Magic, loại món.

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

struct Db {
    group: HashMap<String, String>,
    /// Tên base, dài trước.
    bases: Vec<String>,
    uniques: HashSet<String>,
}

static DB: LazyLock<Db> = LazyLock::new(|| {
    let v: Value = serde_json::from_str(include_str!("../data/trade-items.json")).unwrap_or(Value::Null);
    let mut db = Db { group: HashMap::new(), bases: Vec::new(), uniques: HashSet::new() };
    for i in v["items"].as_array().into_iter().flatten() {
        let (Some(g), Some(base)) = (i[0].as_str(), i[1].as_str()) else { continue };
        db.group.insert(base.to_owned(), g.to_owned());
        if let Some(n) = i[2].as_str().filter(|n| !n.is_empty()) {
            db.uniques.insert(n.to_owned());
        }
    }
    db.bases = db.group.keys().cloned().collect();
    db.bases.sort_unstable_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    db
});

/// "weapon", "armour", "accessory", "jewel", "gem", "currency"…
pub fn group_of(base: &str) -> Option<&'static str> {
    DB.group.get(base).map(String::as_str)
}

pub fn is_gear(base: &str) -> bool {
    matches!(group_of(base), Some("weapon" | "armour" | "accessory"))
}

/// Base của "Virile Sapphire Ring of the Drake": tên base dài nhất đứng thành từ riêng trong tên.
pub fn base_in(name: &str) -> Option<&'static str> {
    let name = format!(" {name} ");
    DB.bases.iter().find(|b| name.contains(&format!(" {b} "))).map(String::as_str)
}

/// Loại món khi chỉ có tên (câu whisper, đồ boss rơi). Rare hay Magic là suy từ cách đặt tên của game:
/// Magic = tiền tố + base + "of …"; Rare = hai từ tên riêng rồi tới base.
pub fn kind_of(name: &str) -> Option<&'static str> {
    // "3 Divine Orb", "10x Regal Orb"
    let n = name.trim().trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | 'x' | ' '));
    if DB.uniques.contains(n) {
        return Some("unique");
    }
    if crate::prices::id_for_name(n).is_some() {
        return Some("currency");
    }
    let base = base_in(n)?;
    let (before, after) = n.split_once(base)?;
    let (before, after) = (before.trim(), after.trim());
    if DB.uniques.contains(before) {
        return Some("unique");
    }
    match group_of(base)? {
        "gem" => Some("gem"),
        "currency" => Some("currency"),
        _ if before.is_empty() && after.is_empty() => Some("normal"),
        _ if after.is_empty() && before.split(' ').count() >= 2 => Some("rare"),
        _ => Some("magic"),
    }
}

#[tauri::command]
pub fn item_kinds(names: Vec<String>) -> Vec<Option<&'static str>> {
    names.iter().take(500).map(|n| kind_of(n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_inside_magic_names() {
        assert_eq!(base_in("Virile Sapphire Ring of the Drake"), Some("Sapphire Ring"));
        assert_eq!(base_in("Heavy Belt"), Some("Heavy Belt"));
        assert_eq!(base_in("Nothing Here"), None);
        assert!(is_gear("Heavy Belt") && !is_gear("Ruby"));
    }

    #[test]
    fn kinds() {
        for (n, k) in [
            ("Headhunter Heavy Belt", Some("unique")),
            ("Headhunter", Some("unique")),
            ("3 Divine Orb", Some("currency")),
            ("Heavy Belt", Some("normal")),
            ("Virile Sapphire Ring of the Drake", Some("magic")),
            ("Virile Sapphire Ring", Some("magic")),
            ("Brood Lea Heavy Belt", Some("rare")),
            ("không phải món", None),
        ] {
            assert_eq!(kind_of(n), k, "{n}");
        }
    }
}
