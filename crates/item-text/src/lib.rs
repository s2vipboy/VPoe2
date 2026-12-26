// SPDX-License-Identifier: GPL-3.0-or-later
//! Parser thuần cho text món đồ PoE2 (Ctrl+C / Ctrl+Alt+C). Không phụ thuộc Tauri.

use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedItem {
    pub item_class: String,
    pub rarity: Option<String>,
    pub name: Option<String>,
    pub base_type: Option<String>,
    pub item_level: Option<u32>,
    pub quality: Option<i32>,
    pub req_level: Option<u32>,
    pub req_str: Option<u32>,
    pub req_dex: Option<u32>,
    pub req_int: Option<u32>,
    pub stack_size: Option<(u32, u32)>,
    pub sockets: Option<String>,
    pub implicits: Vec<String>,
    pub runes: Vec<String>,
    pub enchants: Vec<String>,
    pub explicits: Vec<String>,
    pub crafted: Vec<String>,
    pub corrupted: bool,
    pub unidentified: bool,
    pub mods: Vec<ModLine>,
    pub properties: Vec<(String, String)>,
    pub advanced: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ModKind {
    Implicit,
    Rune,
    Enchant,
    Prefix,
    Suffix,
    Unique,
    Crafted,
    Desecrated,
    Fractured,
    Explicit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Prefix,
    Suffix,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RollRange {
    pub value: f64,
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModLine {
    pub kind: ModKind,
    /// Prefix hay Suffix, có cả ở mod Desecrated, Fractured, Crafted; None = không có trên text.
    pub side: Option<Side>,
    pub name: Option<String>,
    pub tier: Option<u32>,
    pub tags: Vec<String>,
    pub text: Vec<String>,
    pub ranges: Vec<RollRange>,
    pub roll_pct: Option<f64>,
}

impl ModLine {
    fn new(kind: ModKind) -> Self {
        ModLine { kind, side: None, name: None, tier: None, tags: vec![], text: vec![], ranges: vec![], roll_pct: None }
    }
}

/// Trung bình % roll của các range có max>min.
fn calc_roll_pct(ranges: &[RollRange]) -> Option<f64> {
    let v: Vec<f64> = ranges
        .iter()
        .filter(|r| r.max > r.min)
        .map(|r| ((r.value - r.min) / (r.max - r.min)).clamp(0.0, 1.0) * 100.0)
        .collect();
    if v.is_empty() {
        None
    } else {
        Some(v.iter().sum::<f64>() / v.len() as f64)
    }
}

/// Đọc số có dấu/thập phân từ ch[i..]; trả (giá trị, vị trí sau số).
fn read_num(ch: &[char], mut i: usize) -> Option<(f64, usize)> {
    let st = i;
    if i < ch.len() && (ch[i] == '+' || ch[i] == '-') {
        i += 1;
    }
    let ds = i;
    while i < ch.len() && ch[i].is_ascii_digit() {
        i += 1;
    }
    if i == ds {
        return None;
    }
    if i + 1 < ch.len() && ch[i] == '.' && ch[i + 1].is_ascii_digit() {
        i += 1;
        while i < ch.len() && ch[i].is_ascii_digit() {
            i += 1;
        }
    }
    let s: String = ch[st..i].iter().filter(|c| **c != '+').collect();
    s.parse().ok().map(|v| (v, i))
}

/// Thử đọc `(min-max)` bắt đầu tại ch[i]=='('; trả (min, max, vị trí sau ')').
fn read_range(ch: &[char], i: usize) -> Option<(f64, f64, usize)> {
    let (min, j) = read_num(ch, i + 1)?;
    if j >= ch.len() || !matches!(ch[j], '-' | '\u{2013}' | '\u{2014}') {
        return None;
    }
    let (max, k) = read_num(ch, j + 1)?;
    if k < ch.len() && ch[k] == ')' {
        Some((min, max, k + 1))
    } else {
        None
    }
}

/// Bỏ `(min-max)` ngay sau số; trả text sạch + các range.
pub fn strip_ranges(s: &str) -> (String, Vec<RollRange>) {
    let ch: Vec<char> = s.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(ch.len());
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == '(' && matches!(out.last(), Some(c) if c.is_ascii_digit()) {
            if let Some((min, max, end)) = read_range(&ch, i) {
                // số đứng ngay trước '('
                let mut st = out.len();
                while st > 0 && (out[st - 1].is_ascii_digit() || out[st - 1] == '.') {
                    st -= 1;
                }
                if st > 0
                    && (out[st - 1] == '+' || out[st - 1] == '-')
                    && (st < 2 || !out[st - 2].is_alphanumeric())
                {
                    st -= 1;
                }
                let txt: String = out[st..].iter().filter(|c| **c != '+').collect();
                if let Ok(value) = txt.parse::<f64>() {
                    ranges.push(RollRange { value, min, max });
                    i = end;
                    continue;
                }
            }
        }
        out.push(ch[i]);
        i += 1;
    }
    (out.into_iter().collect(), ranges)
}

fn is_header(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('{') && t.ends_with('}')
}

const KIND_TAGS: [(&str, ModKind); 6] = [
    ("(implicit)", ModKind::Implicit),
    ("(rune)", ModKind::Rune),
    ("(enchant)", ModKind::Enchant),
    ("(crafted)", ModKind::Crafted),
    ("(fractured)", ModKind::Fractured),
    ("(desecrated)", ModKind::Desecrated),
];

fn kind_tag(kind: ModKind) -> Option<&'static str> {
    KIND_TAGS.iter().find(|(_, k)| *k == kind).map(|(t, _)| *t)
}

/// Chuyển text copy nâng cao thành text Ctrl+C thường: bỏ dòng `{ ... }` và khoảng roll, ghi loại mod vào cuối dòng.
pub fn to_plain(text: &str) -> String {
    let norm = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(norm.len());
    // Bản copy nâng cao chỉ ghi loại mod ở dòng tiêu đề; bản thường ghi ở cuối dòng mod.
    let mut tag = None;
    for line in norm.lines() {
        if is_header(line) {
            tag = parse_header(line).and_then(|h| kind_tag(h.kind));
            continue;
        }
        let (plain, _) = strip_ranges(line);
        out.push_str(&plain);
        if line.trim().is_empty() || line.trim_start().starts_with("--------") {
            tag = None;
        } else if let Some(t) = tag.filter(|_| split_kind_tag(plain.trim()).1.is_none()) {
            out.push(' ');
            out.push_str(t);
        }
        out.push('\n');
    }
    out
}

/// `{ Prefix Modifier "Healthy" (Tier: 3) — Life, Defences }` -> ModLine chưa có text.
fn parse_header(line: &str) -> Option<ModLine> {
    let t = line.trim();
    let inner = t.strip_prefix('{')?.strip_suffix('}')?.trim();
    let (left, tags): (&str, Vec<String>) = match inner.split_once('\u{2014}') {
        Some((l, r)) => (
            l.trim(),
            r.split(',').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect(),
        ),
        None => (inner, Vec::new()),
    };
    let lower = left.to_ascii_lowercase();
    let kind = if lower.contains("implicit") {
        ModKind::Implicit
    } else if lower.contains("rune") {
        ModKind::Rune
    } else if lower.contains("enchant") {
        ModKind::Enchant
    } else if lower.contains("crafted") {
        ModKind::Crafted
    } else if lower.contains("desecrated") {
        ModKind::Desecrated
    } else if lower.contains("fractured") {
        ModKind::Fractured
    } else if lower.contains("unique") {
        ModKind::Unique
    } else if lower.contains("prefix") {
        ModKind::Prefix
    } else if lower.contains("suffix") {
        ModKind::Suffix
    } else {
        ModKind::Explicit
    };
    let mut m = ModLine::new(kind);
    m.tags = tags;
    m.side = [("prefix", Side::Prefix), ("suffix", Side::Suffix)].into_iter().find(|(k, _)| lower.contains(k)).map(|(_, s)| s);
    if let Some(a) = left.find('"') {
        if let Some(b) = left[a + 1..].find('"') {
            m.name = Some(left[a + 1..a + 1 + b].to_owned());
        }
    }
    if let Some(p) = lower.find("tier:") {
        m.tier = uint(left[p + 5..].split(')').next().unwrap_or(""));
    }
    Some(m)
}

fn flush_mod(item: &mut ParsedItem, pending: &mut Option<ModLine>) {
    if let Some(mut m) = pending.take() {
        m.roll_pct = calc_roll_pct(&m.ranges);
        item.mods.push(m);
    }
}

/// Bóc hậu tố loại mod ở cuối dòng thường: (dòng không hậu tố, kind).
fn split_kind_tag(line: &str) -> (&str, Option<ModKind>) {
    for (tag, k) in KIND_TAGS {
        if let Some(m) = strip_suffix(line, tag) {
            return (m, Some(k));
        }
    }
    (line, None)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

fn uint(s: &str) -> Option<u32> {
    let d: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    d.parse().ok()
}

/// Dòng dạng `Tên thuộc tính: giá trị` (không phải mod).
fn is_property(line: &str) -> bool {
    match line.split_once(':') {
        Some((k, _)) => {
            !k.is_empty() && k.chars().all(|c| c.is_ascii_alphabetic() || c == ' ' || c == '-' || c == '\'')
        }
        None => false,
    }
}

fn set_req(item: &mut ParsedItem, token: &str) {
    let t = token.trim();
    let lower = t.to_ascii_lowercase();
    let Some(n) = uint(t) else { return };
    if lower.starts_with("level") {
        item.req_level = Some(n);
    } else if lower.ends_with("str") {
        item.req_str = Some(n);
    } else if lower.ends_with("dex") {
        item.req_dex = Some(n);
    } else if lower.ends_with("int") {
        item.req_int = Some(n);
    }
}

/// Bóc hậu tố `(implicit)`... ở cuối dòng.
fn strip_suffix<'a>(line: &'a str, tag: &str) -> Option<&'a str> {
    line.strip_suffix(tag).map(str::trim_end)
}

pub fn parse(text: &str) -> Result<ParsedItem, ParseError> {
    let norm = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let mut sections: Vec<Vec<&str>> = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    for raw in norm.lines() {
        let line = raw.trim();
        if line.len() >= 4 && line.chars().all(|c| c == '-') {
            sections.push(std::mem::take(&mut cur));
        } else if !line.is_empty() {
            cur.push(line);
        }
    }
    sections.push(cur);
    sections.retain(|s| !s.is_empty());

    let first = sections.first().ok_or_else(|| ParseError("text rỗng".into()))?;
    let mut item = ParsedItem::default();
    let mut found_class = false;
    let mut names: Vec<&str> = Vec::new();
    for line in first {
        if let Some(v) = line.strip_prefix("Item Class:") {
            item.item_class = v.trim().to_owned();
            found_class = true;
        } else if let Some(v) = line.strip_prefix("Rarity:") {
            item.rarity = Some(v.trim().to_owned());
        } else {
            names.push(line);
        }
    }
    if !found_class {
        return Err(ParseError("không có dòng 'Item Class:'".into()));
    }
    let rarity = item.rarity.clone().unwrap_or_default().to_ascii_lowercase();
    match (rarity.as_str(), names.as_slice()) {
        ("rare" | "unique", [n, b, ..]) => {
            item.name = Some((*n).to_owned());
            item.base_type = Some((*b).to_owned());
        }
        (_, [b, ..]) => item.base_type = Some((*b).to_owned()),
        _ => {}
    }

    let last = sections
        .iter()
        .rposition(|s| s.iter().any(|l| *l != "Corrupted" && *l != "Unidentified"))
        .unwrap_or(0);
    for (idx, sec) in sections.iter().enumerate().skip(1) {
        // Section cuối của Unique không có số nào = flavour text.
        if rarity == "unique"
            && idx == last
            && !sec.iter().any(|l| l.chars().any(|c| c.is_ascii_digit()))
        {
            continue;
        }
        let mut in_req_block = false;
        let mut pending: Option<ModLine> = None;
        for line in sec {
            let line = *line;
            if line.starts_with('{') {
                if let Some(h) = parse_header(line) {
                    flush_mod(&mut item, &mut pending);
                    pending = Some(h);
                    item.advanced = true;
                }
                continue;
            }
            if line.starts_with('\u{2014}') {
                continue;
            }
            if line == "Requirements:" {
                in_req_block = true;
                continue;
            }
            if in_req_block {
                if let Some((k, v)) = line.split_once(':') {
                    let n = uint(v);
                    match (k.trim().to_ascii_lowercase().as_str(), n) {
                        ("level", Some(n)) => item.req_level = Some(n),
                        ("str", Some(n)) => item.req_str = Some(n),
                        ("dex", Some(n)) => item.req_dex = Some(n),
                        ("int", Some(n)) => item.req_int = Some(n),
                        _ => {}
                    }
                    continue;
                }
            }
            if let Some(v) = line.strip_prefix("Requires:") {
                for tok in v.split(',') {
                    set_req(&mut item, tok);
                }
            } else if let Some(v) = line.strip_prefix("Item Level:") {
                item.item_level = uint(v);
            } else if let Some(v) = line.strip_prefix("Quality:") {
                let t = v.trim().trim_start_matches('+');
                let digits: String = t
                    .chars()
                    .enumerate()
                    .take_while(|(i, c)| c.is_ascii_digit() || (*i == 0 && *c == '-'))
                    .map(|(_, c)| c)
                    .collect();
                item.quality = digits.parse().ok();
                item.properties.push(("Quality".into(), v.trim().to_owned()));
            } else if let Some(v) = line.strip_prefix("Stack Size:") {
                if let Some((a, b)) = v.split_once('/') {
                    if let (Some(a), Some(b)) = (uint(a), uint(b)) {
                        item.stack_size = Some((a, b));
                    }
                }
            } else if let Some(v) = line.strip_prefix("Sockets:") {
                item.sockets = Some(v.trim().to_owned());
                item.properties.push(("Sockets".into(), v.trim().to_owned()));
            } else if line == "Corrupted" {
                item.corrupted = true;
            } else if line == "Unidentified" {
                item.unidentified = true;
            } else if is_property(line) || item.stack_size.is_some() {
                // thuộc tính khác (Armour:, Attacks per Second:...) hoặc mô tả currency
                if let Some((k, v)) = line.split_once(':') {
                    if is_property(line) {
                        item.properties.push((k.trim().to_owned(), v.trim().to_owned()));
                    }
                }
            } else {
                let (body, tag) = split_kind_tag(line);
                let (plain, ranges) = strip_ranges(body);
                let kind = match &pending {
                    Some(p) => p.kind,
                    None => tag.unwrap_or(ModKind::Explicit),
                };
                match kind {
                    ModKind::Implicit => item.implicits.push(plain.clone()),
                    ModKind::Rune => item.runes.push(plain.clone()),
                    ModKind::Enchant => item.enchants.push(plain.clone()),
                    ModKind::Crafted => item.crafted.push(plain.clone()),
                    ModKind::Fractured if tag.is_some() => item.explicits.push(format!("{plain} (fractured)")),
                    ModKind::Desecrated if tag.is_some() => item.explicits.push(format!("{plain} (desecrated)")),
                    _ => item.explicits.push(plain.clone()),
                }
                match pending.as_mut() {
                    Some(p) => {
                        p.text.push(plain);
                        p.ranges.extend(ranges);
                    }
                    None => {
                        let mut m = ModLine::new(kind);
                        m.roll_pct = calc_roll_pct(&ranges);
                        m.text.push(plain);
                        m.ranges = ranges;
                        item.mods.push(m);
                    }
                }
            }
        }
        flush_mod(&mut item, &mut pending);
    }
    Ok(item)
}

pub fn slots_for(item: &ParsedItem) -> Vec<&'static str> {
    let c = item.item_class.to_ascii_lowercase();
    const WEAPONS: [&str; 15] = [
        "swords", "axes", "maces", "bows", "crossbows", "staves", "quarterstaves", "spears", "claws",
        "daggers", "wands", "sceptres", "flails", "talismans", "warstaves",
    ];
    if WEAPONS.iter().any(|w| c.ends_with(w)) {
        return vec!["Weapon 1"];
    }
    match c.as_str() {
        "bucklers" | "targes" | "foci" | "quivers" => vec!["Weapon 2"],
        // "Shields", "Crest Shields", "Tower Shields"
        s if s.ends_with("shields") => vec!["Weapon 2"],
        "helmets" => vec!["Helmet"],
        "body armours" => vec!["Body Armour"],
        "gloves" => vec!["Gloves"],
        "boots" => vec!["Boots"],
        "belts" => vec!["Belt"],
        "amulets" => vec!["Amulet"],
        "rings" => vec!["Ring 1", "Ring 2"],
        _ => vec![],
    }
}

pub fn is_currency(item: &ParsedItem) -> bool {
    item.item_class.contains("Currency") || item.stack_size.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_weapons_parse() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let mut n = 0;
        for e in std::fs::read_dir(&dir).expect("items dir") {
            let p = e.unwrap().path();
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            if !(name.contains("_weapon") && name.ends_with(".txt")) {
                continue;
            }
            let it = parse(&std::fs::read_to_string(&p).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(!it.item_class.is_empty(), "{name}");
            assert!(it.base_type.is_some(), "{name}");
            assert!(!it.explicits.is_empty(), "{name}");
            n += 1;
        }
        assert!(n >= 5, "chỉ thấy {n} file");
    }

    #[test]
    fn weapon_details() {
        let t = "Item Class: Two Hand Swords\nRarity: Rare\nAgony Slicer\nMontante\n--------\nQuality: +20% (augmented)\nCritical Hit Chance: 6.50%\n--------\nRequires: Level 56, 51 Str, 36 Dex\n--------\nSockets: S S\n--------\nItem Level: 59\n--------\n18% increased Physical Damage (rune)\n--------\n17% increased Area (implicit)\n--------\n109% increased Physical Damage\nAdds 21 to 54 Physical Damage (crafted)\n";
        let it = parse(t).unwrap();
        assert_eq!(it.name.as_deref(), Some("Agony Slicer"));
        assert_eq!(it.base_type.as_deref(), Some("Montante"));
        assert_eq!(it.quality, Some(20));
        assert_eq!((it.req_level, it.req_str, it.req_dex, it.req_int), (Some(56), Some(51), Some(36), None));
        assert_eq!(it.sockets.as_deref(), Some("S S"));
        assert_eq!(it.item_level, Some(59));
        assert_eq!(it.runes.len(), 1);
        assert_eq!(it.implicits, vec!["17% increased Area"]);
        assert_eq!(it.explicits, vec!["109% increased Physical Damage"]);
        assert_eq!(it.crafted, vec!["Adds 21 to 54 Physical Damage"]);
        assert_eq!(slots_for(&it), vec!["Weapon 1"]);
        assert!(!is_currency(&it));
    }

    #[test]
    fn currency_inline() {
        let t = "Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 1,012/20\n--------\nAugments a Rare item with a new random modifier\nRight click this item then left click a Rare item to apply it.\n";
        let it = parse(t).unwrap();
        assert_eq!(it.base_type.as_deref(), Some("Exalted Orb"));
        assert_eq!(it.stack_size, Some((1012, 20)));
        assert!(it.explicits.is_empty());
        assert!(is_currency(&it));
        assert!(slots_for(&it).is_empty());
    }

    #[test]
    fn ring_rare() {
        let t = "Item Class: Rings\nRarity: Rare\nDoom Loop\nGold Ring\n--------\nRequires: Level 30\n--------\nItem Level: 80\n--------\n+8% to Fire Resistance (implicit)\n--------\n+50 to maximum Life\n+20% to Cold Resistance (fractured)\n";
        let it = parse(t).unwrap();
        assert_eq!(slots_for(&it), vec!["Ring 1", "Ring 2"]);
        assert_eq!(it.req_level, Some(30));
        assert_eq!(it.explicits.len(), 2);
        assert_eq!(it.explicits[1], "+20% to Cold Resistance (fractured)");
        assert_eq!(it.implicits.len(), 1);
    }

    #[test]
    fn advanced_copy() {
        let t = "Item Class: Rings\nRarity: Rare\nDoom Loop\nGold Ring\n--------\nItem Level: 80\n--------\n{ Prefix Modifier \"Healthy\" (Tier: 3) }\n+50(40-59) to maximum Life\n{ Suffix Modifier \"of Ice\" (Tier: 2) \u{2014} Cold }\n+20(15-25)% to Cold Resistance\n";
        let it = parse(t).unwrap();
        assert_eq!(it.explicits, vec!["+50 to maximum Life", "+20% to Cold Resistance"]);
        assert!(it.advanced);
    }

    const ADV: &str = "Item Class: Body Armours\nRarity: Rare\nDoom Shell\nPlate Vest\n--------\nArmour: 120\nQuality: +20% (augmented)\n--------\nRequires: Level 30\n--------\nItem Level: 80\n--------\n{ Implicit Modifier \u{2014} Attack }\n+5(4-6)% to Fire Resistance (implicit)\n--------\n{ Prefix Modifier \"Healthy\" (Tier: 3) \u{2014} Life, Defences }\n+50(40-59) to maximum Life\n{ Suffix Modifier \"of Ice\" (Tier: 2) \u{2014} Cold, Resistance }\n-17(-40\u{2013}+40)% to Cold Resistance\n{ Prefix Modifier \"Sharp\" (Tier: 1) }\nAdds 5(4-6) to 10(9-12) Physical Damage\n+1.5(1.2-1.8) to Level\n{ Desecrated Prefix Modifier \"X\" (Tier: 4) }\n10(10-20)% increased Rarity\n";

    #[test]
    fn advanced_mods() {
        let it = parse(ADV).unwrap();
        assert!(it.advanced);
        assert_eq!(it.mods.len(), 5);
        assert_eq!(it.implicits, vec!["+5% to Fire Resistance"]);
        let life = &it.mods[1];
        assert_eq!(life.kind, ModKind::Prefix);
        assert_eq!(life.name.as_deref(), Some("Healthy"));
        assert_eq!(life.tier, Some(3));
        assert_eq!(life.tags, vec!["Life", "Defences"]);
        assert_eq!(life.text, vec!["+50 to maximum Life"]);
        assert_eq!(life.ranges, vec![RollRange { value: 50.0, min: 40.0, max: 59.0 }]);
        assert!((life.roll_pct.unwrap() - 52.6).abs() < 0.1);
        let cold = &it.mods[2];
        assert_eq!(cold.kind, ModKind::Suffix);
        assert_eq!(cold.ranges[0], RollRange { value: -17.0, min: -40.0, max: 40.0 });
        assert_eq!(cold.text, vec!["-17% to Cold Resistance"]);
        // mod 2 dòng
        let adds = &it.mods[3];
        assert_eq!(adds.text, vec!["Adds 5 to 10 Physical Damage", "+1.5 to Level"]);
        assert_eq!(adds.ranges.len(), 3);
        assert_eq!(adds.ranges[2], RollRange { value: 1.5, min: 1.2, max: 1.8 });
        assert_eq!((it.mods[4].kind, it.mods[4].side), (ModKind::Desecrated, Some(Side::Prefix)));
        assert_eq!((it.mods[0].side, it.mods[2].side), (None, Some(Side::Suffix)));
        assert_eq!(it.explicits.len(), 5);
        assert!(it.properties.contains(&("Armour".to_owned(), "120".to_owned())));
        assert!(it.properties.iter().any(|(k, v)| k == "Quality" && v.starts_with("+20%")));
        assert!(!it.properties.iter().any(|(k, _)| k == "Item Level" || k == "Requires"));
    }

    #[test]
    fn unique_header_and_plain() {
        let t = "Item Class: Amulets\nRarity: Unique\nStone\nJade Amulet\n--------\nItem Level: 80\n--------\n{ Unique Modifier \u{2014} Life }\n+30(20-40) to maximum Life\n";
        let it = parse(t).unwrap();
        assert_eq!(it.mods[0].kind, ModKind::Unique);
        assert_eq!(it.explicits, vec!["+30 to maximum Life"]);
        let p = to_plain(ADV);
        assert!(!p.contains('{') && !p.contains("(40-59)") && !p.contains('\u{2013}'));
        assert!(p.contains("+50 to maximum Life\n"));
        assert!(p.contains("(implicit)"));
        let it2 = parse(&p).unwrap();
        assert!(!it2.advanced);
        assert_eq!(it2.implicits.len(), 1);
    }

    /// Mẫu thật trong game không ghi "(implicit)" ở bản copy nâng cao: thiếu nhãn thì pob2 đếm implicit thành prefix.
    #[test]
    fn plain_text_keeps_mod_kind() {
        let t = "Item Class: Rings\nRarity: Rare\nDoom Loop\nSapphire Ring\n--------\nItem Level: 81\n--------\n{ Implicit Modifier \u{2014} Cold }\n+26(20-30)% to Cold Resistance\n--------\n{ Prefix Modifier \"Virile\" (Tier: 2) \u{2014} Life }\n+95(85-99) to maximum Life\n{ Desecrated Suffix Modifier \"of X\" (Tier: 1) }\n+30(28-30) to Dexterity\n";
        let p = to_plain(t);
        assert!(p.contains("+26% to Cold Resistance (implicit)\n--------\n+95 to maximum Life\n+30 to Dexterity (desecrated)\n"), "{p}");
        let it = parse(&p).unwrap();
        assert_eq!((it.implicits.len(), it.explicits.len()), (1, 2));
        assert_eq!(to_plain(&p), p);
    }

    #[test]
    fn every_shield_class_has_a_slot() {
        for c in ["Shields", "Crest Shields", "Tower Shields", "Targes", "Bucklers"] {
            assert_eq!(slots_for(&ParsedItem { item_class: c.into(), ..Default::default() }), ["Weapon 2"], "{c}");
        }
    }

    #[test]
    fn normal_copy_kinds() {
        let t = "Item Class: Rings\nRarity: Rare\nDoom Loop\nGold Ring\n--------\nItem Level: 80\n--------\n+8% to Fire Resistance (implicit)\n--------\n+50 to maximum Life\n+20% to Cold Resistance (fractured)\n10% increased Rarity (desecrated)\n";
        let it = parse(t).unwrap();
        assert!(!it.advanced);
        let kinds: Vec<_> = it.mods.iter().map(|m| m.kind).collect();
        assert_eq!(kinds, vec![ModKind::Implicit, ModKind::Explicit, ModKind::Fractured, ModKind::Desecrated]);
        assert_eq!(it.mods[2].text, vec!["+20% to Cold Resistance"]);
        assert!(it.mods[0].roll_pct.is_none());
        assert_eq!(serde_json::to_string(&it.mods[2].kind).unwrap(), "\"fractured\"");
    }

    #[test]
    fn legacy_requirements_and_crlf() {
        let t = "Item Class: Body Armours\r\nRarity: Unique\r\nTabula Rasa\r\nSimple Robe\r\n--------\r\nRequirements:\r\nLevel: 48\r\nStr: 10\r\nInt: 20 (unmet)\r\n--------\r\nItem Level: 70\r\n--------\r\n+10 to Strength\r\n--------\r\nOnly a flavour line here\r\n--------\r\nCorrupted\r\n";
        let it = parse(t).unwrap();
        assert_eq!((it.req_level, it.req_str, it.req_dex, it.req_int), (Some(48), Some(10), None, Some(20)));
        assert_eq!(it.explicits, vec!["+10 to Strength"]);
        assert!(it.corrupted);
        assert_eq!(slots_for(&it), vec!["Body Armour"]);
    }

    #[test]
    fn error_without_class() {
        assert!(parse("hello\n--------\nworld").is_err());
        assert!(parse("").is_err());
    }
}
