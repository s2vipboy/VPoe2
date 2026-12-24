// SPDX-License-Identifier: GPL-3.0-or-later
//! T2 "Xem giá": ghép mod → stat id của chợ GGG, dựng query, giới hạn tần suất, 1 search + 1 fetch mỗi lần bấm.
//! Không đăng nhập, không cookie. Xem docs/specs/09-t2-price-check.md.

use crate::market::encode_segment;
use item_text::{ModKind, ParsedItem};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(crate) const API: &str = "https://www.pathofexile.com/api/trade2";
pub(crate) const SITE: &str = "https://www.pathofexile.com/trade2";

// ---------- bảng stat ----------

type Table = HashMap<String, Vec<(String, String)>>;

static TABLE: OnceLock<Table> = OnceLock::new();
static TEXTS: OnceLock<HashMap<String, String>> = OnceLock::new();

/// Tra ngược id stat → text (dạng `# to maximum Life`); None nếu id lạ.
pub fn stat_text(id: &str) -> Option<&'static str> {
    TEXTS
        .get_or_init(|| {
            let v: Value = serde_json::from_str(include_str!("../data/trade-stats.json")).unwrap_or(Value::Null);
            let mut m = HashMap::new();
            if let Some(rows) = v.get("stats").and_then(Value::as_array) {
                for r in rows {
                    if let (Some(id), Some(text)) = (r.get(0).and_then(Value::as_str), r.get(1).and_then(Value::as_str)) {
                        m.insert(id.to_owned(), text.to_owned());
                    }
                }
            }
            m
        })
        .get(id)
        .map(String::as_str)
}

fn table() -> &'static Table {
    TABLE.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../data/trade-stats.json")).unwrap_or(Value::Null);
        let mut t: Table = HashMap::new();
        if let Some(rows) = v.get("stats").and_then(Value::as_array) {
            for r in rows {
                let (Some(id), Some(text), Some(ty)) = (
                    r.get(0).and_then(Value::as_str),
                    r.get(1).and_then(Value::as_str),
                    r.get(2).and_then(Value::as_str),
                ) else {
                    continue;
                };
                // Pseudo chỉ để người dùng tự chọn trong bảng Chợ; dòng mod của món thì không ghép vào đây.
                if ty == "pseudo" {
                    continue;
                }
                let key = scan(&text.replace("+#", "#")).0;
                t.entry(key).or_default().push((id.to_owned(), ty.to_owned()));
            }
        }
        t
    })
}

/// Thay mọi số (có dấu +/-) bằng `#`, gộp khoảng trắng. Trả thêm các số đã gặp (giá trị có dấu).
fn scan(line: &str) -> (String, Vec<f64>) {
    let ch: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut nums = Vec::new();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        let signed = (c == '+' || c == '-')
            && i + 1 < ch.len()
            && ch[i + 1].is_ascii_digit()
            && (i == 0 || !ch[i - 1].is_alphanumeric());
        if c.is_ascii_digit() || signed {
            let start = i;
            if signed {
                i += 1;
            }
            while i < ch.len() && ch[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < ch.len() && ch[i] == '.' && ch[i + 1].is_ascii_digit() {
                i += 1;
                while i < ch.len() && ch[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let s: String = ch[start..i].iter().collect();
            nums.push(s.parse::<f64>().unwrap_or(0.0));
            out.push('#');
        } else {
            out.push(c);
            i += 1;
        }
    }
    (out.split_whitespace().collect::<Vec<_>>().join(" "), nums)
}

pub fn normalize(line: &str) -> String {
    scan(line).0
}

#[derive(Debug, Clone, PartialEq)]
pub struct StatFilter {
    pub id: String,
    pub option: Option<Value>,
    pub value: Option<f64>,
    pub text: String,
    pub ty: String,
}

fn preferred(kind: ModKind) -> &'static [&'static str] {
    match kind {
        ModKind::Implicit => &["implicit"],
        ModKind::Rune => &["augment"],
        ModKind::Enchant => &["enchant"],
        ModKind::Prefix | ModKind::Suffix | ModKind::Explicit | ModKind::Unique => &["explicit"],
        ModKind::Desecrated => &["desecrated", "explicit"],
        ModKind::Fractured => &["fractured", "explicit"],
        ModKind::Crafted => &["crafted", "explicit"],
    }
}

fn lookup(norm: &str, kind: ModKind, local: bool) -> Option<(String, String)> {
    let t = table();
    let local_key = format!("{norm} (Local)");
    let keys: Vec<&str> = if local { vec![&local_key, norm] } else { vec![norm, &local_key] };
    for k in &keys {
        if let Some(c) = t.get(*k) {
            for ty in preferred(kind) {
                if let Some((id, ty)) = c.iter().find(|(_, t)| t == ty) {
                    return Some((id.clone(), ty.clone()));
                }
            }
        }
    }
    for k in &keys {
        if let Some((id, ty)) = t.get(*k).and_then(|c| c.first()) {
            return Some((id.clone(), ty.clone()));
        }
    }
    None
}

fn strip_suffix_tag(line: &str) -> &str {
    let l = line.trim();
    for tag in [" (implicit)", " (rune)", " (enchant)", " (crafted)", " (fractured)", " (desecrated)"] {
        if let Some(s) = l.strip_suffix(tag) {
            return s;
        }
    }
    l
}

pub fn match_line(line: &str, kind: ModKind, is_equipment: bool) -> Option<StatFilter> {
    let line = strip_suffix_tag(line);
    let (norm, nums) = scan(line);
    if norm.is_empty() {
        return None;
    }
    let mut value = if norm.contains("# to #") && nums.len() >= 2 {
        Some((nums[0].abs() + nums[1].abs()) / 2.0)
    } else {
        nums.first().copied()
    };
    let mut hit = lookup(&norm, kind, is_equipment);
    if hit.is_none() {
        let alt = norm.replace("reduced", "increased").replace(" less ", " more ");
        if alt != norm {
            hit = lookup(&alt, kind, is_equipment);
            if hit.is_some() {
                value = value.map(|v| -v.abs());
            }
        }
    }
    let (id, ty) = hit?;
    let (id, option) = match id.split_once('|') {
        Some((i, o)) => {
            let opt = o.parse::<i64>().map(Value::from).unwrap_or_else(|_| Value::String(o.to_owned()));
            (i.to_owned(), Some(opt))
        }
        None => (id, None),
    };
    Some(StatFilter { id, option, value, text: line.to_owned(), ty })
}

// ---------- query ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[serde(rename = "exact")]
    Exact,
    #[serde(rename = "wide")]
    Wide,
    #[serde(rename = "base")]
    BaseOnly,
}

impl Mode {
    pub fn parse(s: &str) -> Result<Mode, String> {
        match s {
            "exact" => Ok(Mode::Exact),
            "wide" => Ok(Mode::Wide),
            "base" => Ok(Mode::BaseOnly),
            _ => Err(format!("chế độ không hợp lệ: {s}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UsedFilter {
    pub text: String,
    pub id: String,
    pub min: Option<f64>,
}

const CATEGORIES: &[(&str, &str)] = &[
    ("helmets", "armour.helmet"),
    ("body armours", "armour.chest"),
    ("gloves", "armour.gloves"),
    ("boots", "armour.boots"),
    ("quivers", "armour.quiver"),
    ("shields", "armour.shield"),
    ("foci", "armour.focus"),
    ("bucklers", "armour.buckler"),
    ("amulets", "accessory.amulet"),
    ("belts", "accessory.belt"),
    ("rings", "accessory.ring"),
    ("claws", "weapon.claw"),
    ("daggers", "weapon.dagger"),
    ("one hand swords", "weapon.onesword"),
    ("one hand axes", "weapon.oneaxe"),
    ("one hand maces", "weapon.onemace"),
    ("spears", "weapon.spear"),
    ("flails", "weapon.flail"),
    ("two hand swords", "weapon.twosword"),
    ("two hand axes", "weapon.twoaxe"),
    ("two hand maces", "weapon.twomace"),
    ("quarterstaves", "weapon.warstaff"),
    ("talismans", "weapon.talisman"),
    ("bows", "weapon.bow"),
    ("crossbows", "weapon.crossbow"),
    ("wands", "weapon.wand"),
    ("sceptres", "weapon.sceptre"),
    ("staves", "weapon.staff"),
    ("traps", "weapon.trap"),
    ("jewels", "jewel"),
    ("life flasks", "flask.life"),
    ("mana flasks", "flask.mana"),
    ("charms", "flask.charm"),
    ("waystones", "map.waystone"),
    ("tablets", "map.tablet"),
    ("skill gems", "gem.activegem"),
    ("support gems", "gem.supportgem"),
    ("omen", "currency.omen"),
    ("runes", "currency.rune"),
    ("soul cores", "currency.soulcore"),
];

pub fn category_for(item_class: &str) -> Option<&'static str> {
    let c = item_class.trim().to_ascii_lowercase();
    CATEGORIES.iter().find(|(k, _)| *k == c).map(|(_, v)| *v)
}

fn item_lines(item: &ParsedItem) -> Vec<(ModKind, String)> {
    let mut v = Vec::new();
    if !item.mods.is_empty() {
        for m in &item.mods {
            for t in &m.text {
                v.push((m.kind, t.clone()));
            }
        }
        return v;
    }
    for (kind, list) in [
        (ModKind::Implicit, &item.implicits),
        (ModKind::Enchant, &item.enchants),
        (ModKind::Rune, &item.runes),
        (ModKind::Explicit, &item.explicits),
        (ModKind::Crafted, &item.crafted),
    ] {
        for t in list {
            v.push((kind, t.clone()));
        }
    }
    v
}

fn is_equipment(item: &ParsedItem) -> bool {
    let slots = item_text::slots_for(item);
    !slots.is_empty() && !matches!(slots[0], "Amulet" | "Ring 1" | "Belt")
}

fn min_for(value: Option<f64>, mode: Mode) -> Option<f64> {
    let v = value?;
    match mode {
        Mode::Exact => Some(v.floor()),
        Mode::Wide => Some(if v >= 0.0 { (v * 0.9).floor() } else { (v * 1.1).floor() }),
        Mode::BaseOnly => None,
    }
}

// ---------- bản nháp bộ lọc (T4) ----------
// Luật mặc định/pseudo phỏng theo Exiled-Exchange-2 (MIT, © 2020 Alexander Drozdov).

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterRow {
    pub key: String,
    pub text: String,
    pub id: String,
    #[serde(default)]
    pub option: Option<Value>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    pub enabled: bool,
    pub tag: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MiscFilter {
    pub on: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

/// Bộ lọc thêm của bảng Chợ; chỉ nhận id trong `EXTRA_RANGE` / `EXTRA_MISC`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtraFilter {
    pub group: String,
    pub id: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// "true" | "false" (misc_filters).
    pub option: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct QueryDraft {
    pub name: Option<String>,
    pub type_line: Option<String>,
    pub use_type: bool,
    pub category: Option<String>,
    pub rarity: Option<String>,
    pub rows: Vec<FilterRow>,
    pub ilvl: MiscFilter,
    pub quality: MiscFilter,
    pub gem_level: MiscFilter,
    pub corrupted: Option<bool>,
    pub unmatched: Vec<String>,
    /// Loại tin: một trong `STATUSES`.
    pub status: String,
    /// Đăng trong: một trong `LISTED`.
    pub listed: Option<String>,
    /// Một trong `PRICE_CURRENCIES`.
    pub price_currency: Option<String>,
    pub price: MiscFilter,
    /// Gộp tin cùng tài khoản.
    pub collapse: bool,
    pub extra: Vec<ExtraFilter>,
    /// "and" (đủ mọi dòng) | "count" (ít nhất `stat_min` dòng).
    pub stat_mode: String,
    pub stat_min: Option<u32>,
}

impl Default for QueryDraft {
    fn default() -> Self {
        Self {
            name: None,
            type_line: None,
            use_type: false,
            category: None,
            rarity: None,
            rows: Vec::new(),
            ilvl: MiscFilter::default(),
            quality: MiscFilter::default(),
            gem_level: MiscFilter::default(),
            corrupted: None,
            unmatched: Vec::new(),
            status: "available".into(),
            listed: None,
            price_currency: None,
            price: MiscFilter::default(),
            collapse: true,
            extra: Vec::new(),
            stat_mode: "and".into(),
            stat_min: None,
        }
    }
}

const STATUSES: [&str; 4] = ["available", "securable", "onlineleague", "any"];
const LISTED: [&str; 9] = ["1hour", "3hours", "12hours", "1day", "3days", "1week", "2weeks", "1month", "2months"];
const PRICE_CURRENCIES: [&str; 11] =
    ["exalted_divine", "exalted", "divine", "chaos", "aug", "transmute", "regal", "vaal", "alch", "annul", "mirror"];
const EXTRA_RANGE: [(&str, &[&str]); 3] = [
    ("equipment_filters", &["aps", "crit", "dps", "pdps", "edps", "ar", "ev", "es", "ward", "block", "spirit", "rune_sockets"]),
    ("req_filters", &["lvl", "str", "dex", "int"]),
    (
        "map_filters",
        &["map_tier", "map_packsize", "map_magic_monsters", "map_iir", "map_rare_monsters", "map_revives", "map_bonus"],
    ),
];
const EXTRA_MISC: [&str; 7] =
    ["identified", "mirrored", "fractured_item", "sanctified", "twice_corrupted", "desecrated", "crafted"];

const PSEUDO_ELE: &str = "pseudo.pseudo_total_elemental_resistance";
const PSEUDO_CHAOS: &str = "pseudo.pseudo_total_chaos_resistance";
const PSEUDO_LIFE: &str = "pseudo.pseudo_total_life";

fn tag_for(kind: ModKind) -> &'static str {
    match kind {
        ModKind::Implicit => "implicit",
        ModKind::Rune => "rune",
        ModKind::Enchant => "enchant",
        ModKind::Crafted => "crafted",
        ModKind::Fractured => "fractured",
        ModKind::Desecrated => "desecrated",
        _ => "explicit",
    }
}

/// (số nguyên tố, có chaos) mà một dòng kháng đã chuẩn hoá góp vào tổng; None nếu không phải dòng kháng.
fn resistance_share(norm: &str) -> Option<(u32, bool)> {
    match norm.to_ascii_lowercase().as_str() {
        "#% to fire resistance" | "#% to cold resistance" | "#% to lightning resistance" => Some((1, false)),
        "#% to fire and cold resistances"
        | "#% to fire and lightning resistances"
        | "#% to cold and lightning resistances" => Some((2, false)),
        "#% to all elemental resistances" => Some((3, false)),
        "#% to chaos resistance" => Some((0, true)),
        "#% to fire and chaos resistances"
        | "#% to cold and chaos resistances"
        | "#% to lightning and chaos resistances" => Some((1, true)),
        "#% to all resistances" => Some((3, true)),
        _ => None,
    }
}

fn is_life_line(norm: &str) -> bool {
    norm.eq_ignore_ascii_case("# to maximum Life")
}

fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.1}")
    }
}

fn gem_level_of(item: &ParsedItem) -> Option<f64> {
    let (_, v) = item.properties.iter().find(|(k, _)| k.trim().eq_ignore_ascii_case("level"))?;
    let digits: String = v.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<f64>().ok()
}

/// Tên base đúng như chợ biết: đủ tên, hoặc tên base dài nhất nằm trong dòng (bỏ "Superior"…). `None` = chợ không có.
fn market_base(line: &str) -> Option<String> {
    let known = |t: &str| crate::shop::is_item_type(t);
    if known(line) {
        return Some(line.to_owned());
    }
    let w: Vec<&str> = line.split_whitespace().collect();
    (1..w.len()).rev().flat_map(|n| w.windows(n)).map(|x| x.join(" ")).find(|t| known(t))
}

pub fn draft_from_item(item: &ParsedItem, mode: Mode) -> QueryDraft {
    let rarity = item.rarity.as_deref().unwrap_or("").to_ascii_lowercase();
    let category = category_for(&item.item_class);
    let base = item.base_type.clone().or_else(|| item.name.clone());
    let mut d = QueryDraft::default();

    let is_currency = item_text::is_currency(item);
    let is_unique = !is_currency && rarity == "unique";
    if is_currency {
        d.type_line = item.name.clone().or_else(|| item.base_type.clone());
        d.use_type = true;
        d.collapse = false;
        return d;
    } else if is_unique {
        d.name = item.name.clone();
        d.type_line = item.base_type.clone();
        d.use_type = true;
        d.rarity = Some("unique".into());
    } else if rarity == "magic" {
        d.category = category.map(str::to_owned);
        d.rarity = Some("magic".into());
    } else {
        let known = base.as_deref().and_then(market_base);
        // Base lạ thì chợ từ chối cả lượt tìm: chỉ lọc theo loại đồ, tên vẫn hiện để người dùng tự tick.
        d.use_type = known.is_some() || category.is_none();
        d.type_line = known.or(base);
        d.category = category.map(str::to_owned);
        d.rarity = Some("nonunique".into());
    }

    // dòng đã ghép
    struct Line {
        kind: ModKind,
        f: StatFilter,
        norm: String,
    }
    let eq = is_equipment(item);
    let all_lines = item_lines(item);
    let total_lines = all_lines.len();
    let mut lines: Vec<Line> = Vec::new();
    for (kind, line) in all_lines {
        match match_line(&line, kind, eq) {
            Some(f) => {
                let norm = normalize(strip_suffix_tag(&line));
                lines.push(Line { kind, f, norm });
            }
            None => d.unmatched.push(strip_suffix_tag(&line).to_owned()),
        }
    }

    let waystone = category == Some("map.waystone");
    let force_off: Option<&str> = if mode == Mode::BaseOnly {
        Some("")
    } else if waystone {
        Some("waystone: chỉ lọc theo base")
    } else {
        None
    };
    // min: chế độ base vẫn tính như "exact" để người dùng bật tay có giá trị sẵn
    let min_mode = if mode == Mode::BaseOnly { Mode::Exact } else { mode };
    let default_enabled = |kind: ModKind| -> (bool, Option<String>) {
        if let Some(n) = force_off {
            return (false, (!n.is_empty()).then(|| n.to_owned()));
        }
        if is_unique {
            return if total_lines <= 3 { (true, None) } else { (false, Some("unique: dòng cố định".into())) };
        }
        match kind {
            ModKind::Rune | ModKind::Enchant => (false, Some("rune/enchant: không lọc mặc định".into())),
            ModKind::Implicit => (false, Some("implicit: cố định theo base".into())),
            _ => (true, None),
        }
    };

    let mut rows: Vec<FilterRow> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let (enabled, note) = default_enabled(l.kind);
        rows.push(FilterRow {
            key: format!("s{i}"),
            text: l.f.text.clone(),
            id: l.f.id.clone(),
            option: l.f.option.clone(),
            value: l.f.value,
            min: min_for(l.f.value, min_mode),
            max: None,
            enabled,
            tag: tag_for(l.kind).to_owned(),
            note,
        });
    }

    // pseudo (không áp cho unique: dòng cố định)
    let mut pseudo: Vec<FilterRow> = Vec::new();
    if !is_unique {
        let pseudo_enabled = force_off.is_none();
        let pseudo_note = force_off.and_then(|n| (!n.is_empty()).then(|| n.to_owned()));
        let mk = |id: &str, text: String, total: f64| FilterRow {
            key: format!("p:{id}"),
            text,
            id: id.to_owned(),
            option: None,
            value: Some(total),
            min: min_for(Some(total), min_mode),
            max: None,
            enabled: pseudo_enabled,
            tag: "pseudo".into(),
            note: pseudo_note.clone(),
        };
        let merged = |row: &mut FilterRow| {
            row.enabled = false;
            row.note = Some("đã gộp vào tổng kháng".into());
        };
        let (mut ele_total, mut chaos_total) = (0.0, 0.0);
        let (mut ele_idx, mut chaos_idx) = (Vec::new(), Vec::new());
        for (i, l) in lines.iter().enumerate() {
            let (Some((n, chaos)), Some(v)) = (resistance_share(&l.norm), l.f.value) else { continue };
            if n > 0 {
                ele_total += v * n as f64;
                ele_idx.push(i);
            }
            if chaos {
                chaos_total += v;
                chaos_idx.push(i);
            }
        }
        if !ele_idx.is_empty() {
            for &i in &ele_idx {
                merged(&mut rows[i]);
            }
            pseudo.push(mk(PSEUDO_ELE, format!("+{}% total Elemental Resistance", fmt_num(ele_total)), ele_total));
        }
        if !chaos_idx.is_empty() {
            for &i in &chaos_idx {
                if rows[i].note.is_none() {
                    merged(&mut rows[i]);
                }
            }
            pseudo.push(mk(PSEUDO_CHAOS, format!("+{}% total Chaos Resistance", fmt_num(chaos_total)), chaos_total));
        }
        let life: Vec<usize> =
            lines.iter().enumerate().filter(|(_, l)| is_life_line(&l.norm) && l.f.value.is_some()).map(|(i, _)| i).collect();
        if life.len() >= 2 {
            let total: f64 = life.iter().filter_map(|&i| lines[i].f.value).sum();
            for &i in &life {
                rows[i].enabled = false;
                rows[i].note = Some("đã gộp vào tổng máu".into());
            }
            pseudo.push(mk(PSEUDO_LIFE, format!("+{} total maximum Life", fmt_num(total)), total));
        }
    }
    pseudo.extend(rows);
    d.rows = pseudo;

    d.ilvl = MiscFilter { on: false, min: item.item_level.map(f64::from), max: None };
    d.quality = MiscFilter { on: false, min: item.quality.map(f64::from), max: None };
    if category.is_some_and(|c| c.starts_with("gem.")) {
        d.gem_level = MiscFilter { on: true, min: gem_level_of(item), max: None };
        d.quality.on = item.quality.unwrap_or(0) > 0;
    }
    d.corrupted = item.corrupted.then_some(true);
    d
}

fn range_value(min: Option<f64>, max: Option<f64>) -> serde_json::Map<String, Value> {
    let mut m = serde_json::Map::new();
    if let Some(v) = min {
        m.insert("min".into(), json!(v));
    }
    if let Some(v) = max {
        m.insert("max".into(), json!(v));
    }
    m
}

pub fn query_from_draft(d: &QueryDraft) -> Value {
    let status = STATUSES.into_iter().find(|s| *s == d.status).unwrap_or("available");
    let mut query = json!({ "status": { "option": status } });
    if let Some(n) = &d.name {
        query["name"] = json!(n);
    }
    if d.use_type {
        if let Some(t) = &d.type_line {
            query["type"] = json!(t);
        }
    }
    let mut type_filters = serde_json::Map::new();
    if let Some(c) = &d.category {
        type_filters.insert("category".into(), json!({ "option": c }));
    }
    if let Some(r) = &d.rarity {
        type_filters.insert("rarity".into(), json!({ "option": r }));
    }
    for (key, f) in [("ilvl", &d.ilvl), ("quality", &d.quality)] {
        let m = range_value(f.min, f.max);
        if f.on && !m.is_empty() {
            type_filters.insert(key.into(), Value::Object(m));
        }
    }
    let mut misc = serde_json::Map::new();
    let m = range_value(d.gem_level.min, d.gem_level.max);
    if d.gem_level.on && !m.is_empty() {
        misc.insert("gem_level".into(), Value::Object(m));
    }
    if let Some(b) = d.corrupted {
        misc.insert("corrupted".into(), json!({ "option": if b { "true" } else { "false" } }));
    }
    let mut groups = serde_json::Map::new();
    for x in &d.extra {
        if x.group == "misc_filters" {
            if let Some(o) = x.option.as_deref().filter(|o| EXTRA_MISC.contains(&x.id.as_str()) && matches!(*o, "true" | "false")) {
                misc.insert(x.id.clone(), json!({ "option": o }));
            }
            continue;
        }
        let m = range_value(x.min, x.max);
        if !m.is_empty() && EXTRA_RANGE.iter().any(|(g, ids)| *g == x.group && ids.contains(&x.id.as_str())) {
            let g = groups.entry(x.group.clone()).or_insert_with(|| json!({ "filters": {} }));
            g["filters"][x.id.as_str()] = Value::Object(m);
        }
    }
    let mut filters = Vec::new();
    for r in d.rows.iter().filter(|r| r.enabled) {
        let mut flt = json!({ "id": r.id, "disabled": false });
        let mut val = range_value(r.min, r.max);
        if let Some(o) = &r.option {
            val.insert("option".into(), o.clone());
        }
        if !val.is_empty() {
            flt["value"] = Value::Object(val);
        }
        filters.push(flt);
    }
    query["stats"] = if d.stat_mode == "count" && !filters.is_empty() {
        json!([{ "type": "count", "value": { "min": d.stat_min.unwrap_or(1).max(1) }, "filters": filters }])
    } else {
        json!([{ "type": "and", "filters": filters }])
    };
    let mut trade_filters = serde_json::Map::new();
    if let Some(l) = d.listed.as_deref().filter(|l| LISTED.contains(l)) {
        trade_filters.insert("indexed".into(), json!({ "option": l }));
    }
    let mut price = if d.price.on { range_value(d.price.min, d.price.max) } else { serde_json::Map::new() };
    if let Some(c) = d.price_currency.as_deref().filter(|c| PRICE_CURRENCIES.contains(c)) {
        price.insert("option".into(), json!(c));
    }
    if !price.is_empty() {
        trade_filters.insert("price".into(), Value::Object(price));
    }
    if d.collapse {
        trade_filters.insert("collapse".into(), json!({ "option": "true" }));
    }
    let mut fg = groups;
    if !trade_filters.is_empty() {
        fg.insert("trade_filters".into(), json!({ "filters": Value::Object(trade_filters) }));
    }
    if !type_filters.is_empty() {
        fg.insert("type_filters".into(), json!({ "filters": Value::Object(type_filters) }));
    }
    if !misc.is_empty() {
        fg.insert("misc_filters".into(), json!({ "filters": Value::Object(misc) }));
    }
    if !fg.is_empty() {
        query["filters"] = Value::Object(fg);
    }
    json!({ "query": query, "sort": { "price": "asc" } })
}

fn used_from_draft(d: &QueryDraft) -> Vec<UsedFilter> {
    d.rows
        .iter()
        .filter(|r| r.enabled)
        .map(|r| UsedFilter { text: r.text.clone(), id: r.id.clone(), min: r.min })
        .collect()
}

/// Link chợ web với bộ lọc hiện tại (không tốn lượt tìm).
pub fn trade_link(league: &str, d: &QueryDraft) -> String {
    let body = serde_json::to_string(&query_from_draft(d)).unwrap_or_default();
    format!("{SITE}/search/poe2/{}?q={}", encode_segment(league), encode_segment(&body))
}


// ---------- giới hạn tần suất ----------

#[derive(Debug, Default)]
pub struct Limiter {
    blocked_until: u64,
}

fn header<'a>(h: &'a [(String, String)], name: &str) -> Option<&'a str> {
    h.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

fn triples(s: &str) -> Vec<(u64, u64, u64)> {
    s.split(',')
        .filter_map(|p| {
            let mut it = p.trim().split(':').map(|x| x.trim().parse::<u64>());
            Some((it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?))
        })
        .collect()
}

impl Limiter {
    /// Còn bị chặn → Err(số giây phải chờ).
    pub fn check(&self, now: u64) -> Result<(), u64> {
        if self.blocked_until > now {
            Err(self.blocked_until - now)
        } else {
            Ok(())
        }
    }

    /// `headers`: (tên, giá trị) của phản hồi.
    pub fn update(&mut self, now: u64, headers: &[(String, String)], status: u16) {
        let mut wait = 0u64;
        if status == 429 {
            wait = header(headers, "retry-after").and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(60);
        }
        if let Some(rules) = header(headers, "x-rate-limit-rules") {
            for r in rules.split(',').map(str::trim).filter(|r| !r.is_empty()) {
                let limits = header(headers, &format!("x-rate-limit-{r}")).map(triples).unwrap_or_default();
                let states = header(headers, &format!("x-rate-limit-{r}-state")).map(triples).unwrap_or_default();
                for (i, (cur, _period_s, restricted)) in states.iter().enumerate() {
                    if *restricted > 0 {
                        wait = wait.max(*restricted);
                    }
                    if let Some((max, period, _)) = limits.get(i) {
                        if *max > 0 && *cur + 1 >= *max {
                            wait = wait.max(*period);
                        }
                    }
                }
            }
        }
        if wait > 0 {
            self.blocked_until = self.blocked_until.max(now + wait);
        }
    }
}

/// Thời gian chờ tối đa (giây) mà ta chịu ngủ thay vì báo lỗi.
pub(crate) const MAX_WAIT: u64 = 15;

/// Chờ tới lượt gửi: cần chờ <= `max_wait` giây thì ngủ đúng số đó rồi kiểm lại (tối đa 3 lần);
/// lâu hơn thì lỗi "Chợ yêu cầu chờ N giây". Không giữ khoá khi ngủ.
pub(crate) fn wait_turn(limiter: &Mutex<Limiter>, max_wait: u64) -> Result<(), String> {
    wait_turn_with(limiter, max_wait, now_secs, |s| {
        eprintln!("limiter wait {s}s");
        std::thread::sleep(Duration::from_secs(s));
    })
}

fn wait_turn_with(
    limiter: &Mutex<Limiter>,
    max_wait: u64,
    now: impl Fn() -> u64,
    sleep: impl Fn(u64),
) -> Result<(), String> {
    for _ in 0..3 {
        let r = limiter.lock().unwrap().check(now());
        match r {
            Ok(()) => return Ok(()),
            Err(w) if w > max_wait => return Err(format!("Chợ yêu cầu chờ {w} giây")),
            Err(w) => sleep(w),
        }
    }
    let r = limiter.lock().unwrap().check(now());
    r.map_err(|w| format!("Chợ yêu cầu chờ {w} giây"))
}

pub(crate) fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------- league ----------

pub fn pick_league(leagues: &Value) -> String {
    leagues
        .get("result")
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter().find_map(|l| {
                let id = l.get("id")?.as_str()?;
                let realm_ok = l.get("realm").and_then(Value::as_str).is_none_or(|r| r == "poe2");
                (realm_ok && !id.starts_with("HC ") && id != "Hardcore" && id != "Standard").then(|| id.to_owned())
            })
        })
        .unwrap_or_else(|| "Standard".to_owned())
}

static LEAGUE: Mutex<Option<String>> = Mutex::new(None);

// ---------- mạng ----------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Price {
    pub amount: f64,
    pub currency: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub amount: f64,
    pub currency: String,
    pub ilvl: Option<u32>,
    pub indexed: Option<String>,
    pub name: String,
    pub id: String,
    /// Tên nhân vật (không đưa tên tài khoản ra giao diện).
    pub seller: String,
    /// "online" | "afk" | "offline"
    pub online: String,
    /// Mua ngay (có phí Gold).
    pub instant: bool,
    pub fee: Option<u64>,
    pub whisper: Option<String>,
    /// Ngôn ngữ của người bán, vd "ru_RU".
    pub language: Option<String>,
    pub corrupted: bool,
    pub rarity: Option<String>,
    /// Hình món trên CDN của GGG.
    pub icon: Option<String>,
    pub lines: Vec<ListingLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingLine {
    /// "property" | "enchant" | "rune" | "implicit" | "fractured" | "explicit" | "desecrated"
    pub kind: String,
    pub text: String,
    pub tier: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceResult {
    pub cached: bool,
    pub draft: QueryDraft,
    pub league: String,
    pub search_id: String,
    pub url: String,
    pub total: u64,
    pub listings: Vec<Listing>,
    /// Id mọi tin của lượt tìm (≤100) để "Xem thêm".
    pub ids: Vec<String>,
    pub cheapest: Option<Price>,
    pub median: Option<Price>,
    pub used: Vec<UsedFilter>,
    pub unmatched: Vec<String>,
    pub mode: Mode,
}

pub(crate) fn agent() -> Result<ureq::Agent, String> {
    agent_with_timeout(Duration::from_secs(15))
}

pub(crate) fn agent_with_timeout(t: Duration) -> Result<ureq::Agent, String> {
    let tls = native_tls::TlsConnector::new().map_err(|e| format!("Không khởi tạo được TLS: {e}"))?;
    Ok(ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .user_agent(concat!("poe2-build-advisor/", env!("CARGO_PKG_VERSION")))
        .timeout(t)
        .build())
}

/// Giãn cách tối thiểu giữa các lần gọi: đặt chỗ lượt kế dưới khoá, ngủ ngoài khoá.
pub(crate) struct Gap {
    last: Mutex<Option<std::time::Instant>>,
    gap: Duration,
}

impl Gap {
    pub(crate) const fn new(gap: Duration) -> Self {
        Gap { last: Mutex::new(None), gap }
    }

    /// Đặt chỗ lượt gọi, trả thời gian cần ngủ.
    fn reserve(&self, now: std::time::Instant) -> Duration {
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        let at = last.map_or(now, |l| (l + self.gap).max(now));
        *last = Some(at);
        at - now
    }

    pub(crate) fn wait(&self) {
        let d = self.reserve(std::time::Instant::now());
        if !d.is_zero() {
            std::thread::sleep(d);
        }
    }
}

/// Gửi xong thì cập nhật limiter (cả khi lỗi) và trả JSON.
pub(crate) fn finish(res: Result<ureq::Response, ureq::Error>, limiter: &Mutex<Limiter>) -> Result<Value, String> {
    let (status, headers, resp) = match res {
        Ok(r) => (r.status(), r.headers_names().into_iter().filter_map(|n| r.header(&n).map(|v| (n.clone(), v.to_owned()))).collect::<Vec<_>>(), Ok(r)),
        Err(ureq::Error::Status(code, r)) => {
            let h = r.headers_names().into_iter().filter_map(|n| r.header(&n).map(|v| (n.clone(), v.to_owned()))).collect::<Vec<_>>();
            (code, h, Err(r))
        }
        Err(e) => return Err(format!("Không kết nối được chợ: {e}")),
    };
    limiter.lock().unwrap().update(now_secs(), &headers, status);
    match resp {
        Ok(r) => r.into_json::<Value>().map_err(|e| format!("Phản hồi chợ không đọc được: {e}")),
        Err(_) if status == 429 => {
            let w = limiter.lock().unwrap().check(now_secs()).err().unwrap_or(60);
            Err(format!("Chợ yêu cầu chờ {w} giây"))
        }
        Err(r) => {
            // GGG trả {"error":{"code","message"}} khi truy vấn sai.
            let msg = r
                .into_json::<Value>()
                .ok()
                .and_then(|v| v.pointer("/error/message").and_then(Value::as_str).map(str::to_owned));
            Err(match msg {
                Some(m) => format!("Chợ trả lỗi {status}: {m}"),
                None => format!("Chợ trả lỗi {status}"),
            })
        }
    }
}

/// League cấu hình, hoặc league hiện tại của chợ (hỏi một lần, qua bộ giới hạn). Không biết thì báo lỗi:
/// âm thầm dùng "Standard" sẽ ra giá của một nền kinh tế khác.
pub(crate) fn resolve_league(agent: &ureq::Agent, configured: &str, limiter: &Mutex<Limiter>) -> Result<String, String> {
    if let Some(l) = known_league(configured) {
        return Ok(l);
    }
    wait_turn(limiter, MAX_WAIT)?;
    let v = finish(agent.get(&format!("{API}/data/leagues")).call(), limiter)
        .map_err(|e| format!("Chưa biết league đang chơi ({e}). Thử lại, hoặc đặt league ở Cài đặt → Game."))?;
    let l = pick_league(&v);
    *LEAGUE.lock().unwrap() = Some(l.clone());
    Ok(l)
}

/// Bỏ mã chữ của game: "[A|B]" → "B", "[A]" → "A".
fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some((before, after)) = rest.split_once('[') {
        let Some((code, tail)) = after.split_once(']') else { break };
        out.push_str(before);
        out.push_str(code.rsplit('|').next().unwrap_or(code));
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// Thuộc tính `{name, values: [[text, kiểu]]}` → một dòng.
fn property_line(p: &Value) -> Option<String> {
    let name = plain(p.get("name")?.as_str()?);
    let values: Vec<String> = p
        .get("values")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.get(0)?.as_str()).map(plain).collect())
        .unwrap_or_default();
    Some(if name.contains("{0}") {
        values.iter().enumerate().fold(name, |n, (i, v)| n.replace(&format!("{{{i}}}"), v))
    } else if values.is_empty() {
        name
    } else {
        format!("{name}: {}", values.join(", "))
    })
}

fn listing_lines(item: &Value) -> Vec<ListingLine> {
    let list = |k: &str| item.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let mut out: Vec<ListingLine> = list("properties")
        .iter()
        .filter_map(property_line)
        .map(|text| ListingLine { kind: "property".into(), text, tier: None })
        .collect();
    for kind in ["enchant", "rune", "implicit", "fractured", "explicit", "desecrated"] {
        for m in list(&format!("{kind}Mods")) {
            // Kiểu cũ: chuỗi. Kiểu mới: {description, mods: [{tier}]}.
            let Some(text) = m.as_str().or_else(|| m.get("description").and_then(Value::as_str)) else { continue };
            let tier = m.pointer("/mods/0/tier").and_then(|t| match t {
                Value::String(s) if !s.is_empty() => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            });
            out.push(ListingLine { kind: kind.into(), text: plain(text), tier });
        }
    }
    out
}

/// Chỉ hiện hình từ đây, không nạp địa chỉ lạ.
const ICON_CDN: &str = "https://web.poecdn.com/";

/// Bộ lọc chợ chỉ ra đúng một tin: người bán + base + item level + giá (kiểm với chợ thật 24/12/2026: ra 1 kết quả).
fn single_query(row: &Value) -> Option<Value> {
    let text = |p: &str| row.pointer(p).and_then(Value::as_str).filter(|s| !s.is_empty());
    let account = text("/listing/account/name")?;
    let amount = row.pointer("/listing/price/amount")?.as_f64()?;
    let mut query = json!({
        "status": { "option": "any" },
        "stats": [{ "type": "and", "filters": [] }],
        "filters": { "trade_filters": { "filters": {
            "account": { "input": account },
            "price": { "option": text("/listing/price/currency")?, "min": amount, "max": amount },
        } } },
    });
    if let Some(b) = text("/item/baseType") {
        query["type"] = json!(b);
    }
    if let Some(n) = row.pointer("/item/ilvl").and_then(Value::as_u64).filter(|n| *n > 0) {
        query["filters"]["type_filters"] = json!({ "filters": { "ilvl": { "min": n, "max": n } } });
    }
    Some(json!({ "query": query, "sort": { "price": "asc" } }))
}

/// id tin → bộ lọc của riêng nó. Giữ ở đây vì có tên tài khoản người bán, không đưa ra giao diện.
static SINGLE: Mutex<Vec<(String, Value)>> = Mutex::new(Vec::new());
const SINGLE_MAX: usize = 500;

fn remember_single(v: &Value) {
    let mut m = SINGLE.lock().unwrap();
    for row in v.get("result").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(id), Some(q)) = (row.get("id").and_then(Value::as_str), single_query(row)) {
            m.retain(|(k, _)| k != id);
            m.push((id.to_owned(), q));
        }
    }
    let extra = m.len().saturating_sub(SINGLE_MAX);
    m.drain(..extra);
}

/// Trang chợ chỉ có đúng tin này.
pub fn listing_url(configured: &str, id: &str) -> Result<String, String> {
    const OLD: &str = "Tin này đã cũ. Bấm Tìm lại rồi mở.";
    let league = known_league(configured).ok_or(OLD)?;
    let m = SINGLE.lock().unwrap();
    let (_, body) = m.iter().find(|(k, _)| k == id).ok_or(OLD)?;
    Ok(format!("{SITE}/search/poe2/{}?q={}", encode_segment(&league), encode_segment(&body.to_string())))
}

fn parse_listings(v: &Value) -> Vec<Listing> {
    let Some(rows) = v.get("result").and_then(Value::as_array) else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|r| {
            let listing = r.get("listing")?;
            let price = listing.get("price")?;
            let amount = price.get("amount")?.as_f64()?;
            let currency = price.get("currency")?.as_str()?.to_owned();
            let item = r.get("item").unwrap_or(&Value::Null);
            let s = |k: &str| item.get(k).and_then(Value::as_str).unwrap_or("").trim().to_owned();
            let name = [s("name"), s("typeLine")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
            let fee = listing.get("fee").and_then(Value::as_u64);
            Some(Listing {
                amount,
                currency,
                ilvl: item.get("ilvl").and_then(Value::as_u64).map(|n| n as u32),
                indexed: listing.get("indexed").and_then(Value::as_str).map(str::to_owned),
                name,
                id: r.get("id").and_then(Value::as_str).unwrap_or("").to_owned(),
                seller: listing.pointer("/account/lastCharacterName").and_then(Value::as_str).unwrap_or("").to_owned(),
                online: online_of(listing).to_owned(),
                instant: listing.get("fee").is_some_and(|f| !f.is_null()),
                fee,
                whisper: listing
                    .get("whisper")
                    .and_then(Value::as_str)
                    .filter(|w| w.starts_with('@') && w.chars().count() <= 500 && !crate::chat::has_control(w))
                    .map(str::to_owned),
                language: listing.pointer("/account/language").and_then(Value::as_str).map(str::to_owned),
                corrupted: item.get("corrupted").and_then(Value::as_bool).unwrap_or(false),
                rarity: item.get("rarity").and_then(Value::as_str).map(str::to_owned),
                icon: item.get("icon").and_then(Value::as_str).filter(|u| u.starts_with(ICON_CDN)).map(str::to_owned),
                lines: listing_lines(item),
            })
        })
        .collect()
}

/// "online" | "afk" | "offline" của người bán.
pub(crate) fn online_of(listing: &Value) -> &'static str {
    match listing.pointer("/account/online") {
        Some(o) if o.is_object() => if o["status"] == "afk" { "afk" } else { "online" },
        _ => "offline",
    }
}

/// Id/search id chỉ gồm chữ và số trước khi ghép vào URL.
fn is_token(s: &str) -> bool {
    !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Mã lượt tìm của chợ là base64url, dài vài trăm ký tự (thấy 22/12/2026).
pub(crate) fn is_search_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 2048 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Đúng 1 fetch cho ≤10 id của một lượt tìm.
fn fetch_listings(agent: &ureq::Agent, search_id: &str, ids: &[&str], limiter: &Mutex<Limiter>) -> Result<Vec<Listing>, String> {
    let url = format!("{API}/fetch/{}?query={}&realm=poe2", ids.join(","), encode_segment(search_id));
    wait_turn(limiter, MAX_WAIT)?;
    let v = finish(agent.get(&url).set("Accept", "application/json").call(), limiter)?;
    remember_single(&v);
    Ok(parse_listings(&v))
}

fn check_more<'a>(search_id: &str, ids: &'a [String]) -> Result<Vec<&'a str>, String> {
    if !is_search_id(search_id) || ids.is_empty() || ids.len() > 10 || !ids.iter().all(|i| is_token(i)) {
        return Err("Lượt tìm không còn dùng được. Bấm Tìm lại.".into());
    }
    Ok(ids.iter().map(String::as_str).collect())
}

pub fn price_more_blocking(search_id: &str, ids: &[String], limiter: &Mutex<Limiter>) -> Result<Vec<Listing>, String> {
    let ids = check_more(search_id, ids)?;
    fetch_listings(&agent()?, search_id, &ids, limiter)
}

/// Tin rẻ nhất (theo thứ tự API) và trung vị trong loại tiền phổ biến nhất.
pub fn summarize(listings: &[Listing]) -> (Option<Price>, Option<Price>) {
    let Some(first) = listings.first() else {
        return (None, None);
    };
    let cheapest = Price { amount: first.amount, currency: first.currency.clone() };
    let mut order: Vec<(&str, usize)> = Vec::new();
    for l in listings {
        match order.iter_mut().find(|(c, _)| *c == l.currency) {
            Some(e) => e.1 += 1,
            None => order.push((&l.currency, 1)),
        }
    }
    let mut best = order[0];
    for e in &order {
        if e.1 > best.1 {
            best = *e;
        }
    }
    let mut amounts: Vec<f64> = listings.iter().filter(|l| l.currency == best.0).map(|l| l.amount).collect();
    amounts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = amounts.len();
    let med = if n % 2 == 1 { amounts[n / 2] } else { (amounts[n / 2 - 1] + amounts[n / 2]) / 2.0 };
    (Some(cheapest), Some(Price { amount: med, currency: best.0.to_owned() }))
}

// ---------- cache kết quả (T4e) ----------

const CACHE_TTL: u64 = 180;
const CACHE_MAX: usize = 30;

type CacheList = Vec<(String, u64, PriceResult)>;

static CACHE: Mutex<CacheList> = Mutex::new(Vec::new());

fn cache_key(league: &str, body: &Value) -> String {
    format!("{league}\n{}", serde_json::to_string(body).unwrap_or_default())
}

fn cache_get(list: &CacheList, key: &str, now: u64) -> Option<PriceResult> {
    list.iter().find(|(k, at, _)| k == key && now.saturating_sub(*at) < CACHE_TTL).map(|(_, _, r)| {
        let mut r = r.clone();
        r.cached = true;
        r
    })
}

fn cache_put(list: &mut CacheList, key: String, now: u64, r: PriceResult) {
    list.retain(|(k, at, _)| *k != key && now.saturating_sub(*at) < CACHE_TTL);
    list.push((key, now, r));
    while list.len() > CACHE_MAX {
        list.remove(0);
    }
}

/// League đã biết mà không cần mạng: cấu hình hoặc league đã tra lần trước.
pub(crate) fn known_league(configured: &str) -> Option<String> {
    let c = configured.trim();
    if !c.is_empty() {
        return Some(c.to_owned());
    }
    LEAGUE.lock().unwrap().clone()
}

/// Dựng bản nháp từ text Ctrl+C (không mạng).
pub fn draft_for_text(text: &str, mode: Mode) -> Result<QueryDraft, String> {
    let item = item_text::parse(text).map_err(|e| format!("Không đọc được món đồ: {}", e.0))?;
    Ok(draft_from_item(&item, mode))
}

/// Link chợ cho bản nháp; chỉ tốn 1 GET league nếu chưa biết league.
pub fn trade_link_blocking(configured: &str, d: &QueryDraft, limiter: &Mutex<Limiter>) -> Result<String, String> {
    let league = resolve_league(&agent()?, configured, limiter)?;
    Ok(trade_link(&league, d))
}

/// Link chợ web cho một body query bất kỳ (T5); chỉ tốn 1 GET league nếu chưa biết league.
pub fn body_link_blocking(configured: &str, body: &Value, limiter: &Mutex<Limiter>) -> Result<String, String> {
    let league = resolve_league(&agent()?, configured, limiter)?;
    let s = serde_json::to_string(body).unwrap_or_default();
    Ok(format!("{SITE}/search/poe2/{}?q={}", encode_segment(&league), encode_segment(&s)))
}

/// `league`: league cấu hình (rỗng → tự lấy từ API). Đúng 1 search + (nếu có kết quả) 1 fetch; trúng cache → 0 request.
pub fn price_check_blocking(
    text: &str,
    mode: Mode,
    draft: Option<QueryDraft>,
    league: String,
    limiter: &Mutex<Limiter>,
) -> Result<PriceResult, String> {
    let item = item_text::parse(text).map_err(|e| format!("Không đọc được món đồ: {}", e.0))?;
    let draft = draft.unwrap_or_else(|| draft_from_item(&item, mode));
    search_blocking(draft, mode, league, limiter, true)
}

/// Tìm theo bản nháp. `use_cache` = false thì luôn hỏi chợ.
pub(crate) fn search_blocking(
    draft: QueryDraft,
    mode: Mode,
    league: String,
    limiter: &Mutex<Limiter>,
    use_cache: bool,
) -> Result<PriceResult, String> {
    let body = query_from_draft(&draft);
    let used = used_from_draft(&draft);
    let unmatched = draft.unmatched.clone();
    if let Some(l) = known_league(&league).filter(|_| use_cache) {
        if let Some(r) = cache_get(&CACHE.lock().unwrap(), &cache_key(&l, &body), now_secs()) {
            return Ok(r);
        }
    }
    let agent = agent()?;
    let league = resolve_league(&agent, &league, limiter)?;
    let key = cache_key(&league, &body);
    if let Some(r) = cache_get(&CACHE.lock().unwrap(), &key, now_secs()).filter(|_| use_cache) {
        return Ok(r);
    }
    wait_turn(limiter, MAX_WAIT)?;
    let seg = encode_segment(&league);
    let res = agent
        .post(&format!("{API}/search/poe2/{seg}"))
        .set("Accept", "application/json")
        .send_json(body);
    let v = finish(res, limiter)?;
    let search_id = v.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
    let total = v.get("total").and_then(Value::as_u64).unwrap_or(0);
    let ids: Vec<String> = v
        .get("result")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).take(100).map(str::to_owned).collect())
        .unwrap_or_default();
    let hashes: Vec<&str> = ids.iter().take(10).map(String::as_str).collect();
    let mut listings = Vec::new();
    if !hashes.is_empty() && !search_id.is_empty() {
        listings = fetch_listings(&agent, &search_id, &hashes, limiter)?;
    }
    let (cheapest, median) = summarize(&listings);
    let result = PriceResult {
        cached: false,
        draft,
        url: format!("{SITE}/search/poe2/{seg}/{}", encode_segment(&search_id)),
        league,
        search_id,
        total,
        listings,
        ids,
        cheapest,
        median,
        used,
        unmatched,
        mode,
    };
    cache_put(&mut CACHE.lock().unwrap(), key, now_secs(), result.clone());
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_query(item: &ParsedItem, mode: Mode) -> (Value, Vec<UsedFilter>, Vec<String>) {
        let d = draft_from_item(item, mode);
        (query_from_draft(&d), used_from_draft(&d), d.unmatched.clone())
    }

    /// Món giả mà `ReadyPrice.vue` dựng từ các mod đang nhắm: chợ phải lọc được mọi dòng.
    #[test]
    fn target_item_filters_every_mod() {
        let text = "Item Class: Rings\nRarity: Rare\nTarget\nSapphire Ring\n--------\nItem Level: 81\n--------\n+95 to maximum Life\n+31% to Cold Resistance\nAdds 12 to 22 Physical Damage to Attacks";
        let d = draft_for_text(text, Mode::Exact).unwrap();
        assert!(d.unmatched.is_empty(), "{:?}", d.unmatched);
        assert_eq!(d.category.as_deref(), Some("accessory.ring"));
        // Giao diện chỉ dùng dòng gốc, bỏ dòng tổng.
        let on: Vec<_> = d.rows.iter().filter(|r| r.tag != "pseudo").map(|r| (r.text.as_str(), r.min)).collect();
        assert!(on.len() == 3 && on.iter().all(|r| r.1.is_some()), "{on:?}");
    }

    #[test]
    fn gap_reserves_spacing() {
        let g = Gap::new(Duration::from_millis(2000));
        let t0 = std::time::Instant::now();
        assert_eq!(g.reserve(t0), Duration::ZERO);
        assert_eq!(g.reserve(t0 + Duration::from_millis(500)), Duration::from_millis(1500));
        assert_eq!(g.reserve(t0 + Duration::from_secs(10)), Duration::ZERO);
    }

    fn h(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn normalize_numbers() {
        assert_eq!(normalize("+92 to maximum Life"), "# to maximum Life");
        assert_eq!(normalize("Adds 5 to 10  Fire Damage"), "Adds # to # Fire Damage");
        assert_eq!(normalize(" -10.5% reduced X "), "#% reduced X");
    }

    #[test]
    fn match_life() {
        let f = match_line("+92 to maximum Life", ModKind::Prefix, false).unwrap();
        assert!(f.id.starts_with("explicit.stat_"), "{}", f.id);
        assert_eq!(f.value, Some(92.0));
        assert_eq!(f.ty, "explicit");
    }

    #[test]
    fn local_preferred_on_equipment() {
        let loc = match_line("+50 to Armour", ModKind::Explicit, true).unwrap();
        assert_eq!(loc.id, "explicit.stat_3484657501");
        let glob = match_line("+50 to Armour", ModKind::Explicit, false).unwrap();
        assert_eq!(glob.id, "explicit.stat_809229260");
        let l2 = match_line("85% increased Armour", ModKind::Explicit, true).unwrap();
        let g2 = match_line("85% increased Armour", ModKind::Explicit, false).unwrap();
        assert_ne!(l2.id, g2.id);
    }

    #[test]
    fn reduced_falls_back_to_increased() {
        let inc = match_line("10% increased Armour", ModKind::Explicit, false).unwrap();
        let red = match_line("10% reduced Armour", ModKind::Explicit, false).unwrap();
        assert_eq!(inc.id, red.id);
        assert_eq!(red.value, Some(-10.0));
    }

    #[test]
    fn adds_range_average() {
        let f = match_line("Adds 5 to 10 Fire Damage", ModKind::Explicit, false).unwrap();
        assert_eq!(f.value, Some(7.5));
    }

    #[test]
    fn option_stat() {
        let f = match_line("Allocates Abasement", ModKind::Enchant, false).unwrap();
        assert_eq!(f.id, "enchant.stat_2954116742");
        assert_eq!(f.option, Some(json!(7338)));
        assert_eq!(f.value, None);
        assert!(match_line("Totally made up line", ModKind::Explicit, false).is_none());
    }

    fn rare_chest() -> ParsedItem {
        ParsedItem {
            item_class: "Body Armours".into(),
            rarity: Some("Rare".into()),
            name: Some("Doom Shell".into()),
            base_type: Some("Full Plate".into()),
            explicits: vec!["+92 to maximum Life".into(), "Nonsense line here".into()],
            ..Default::default()
        }
    }

    #[test]
    fn query_rare_modes() {
        let (q, used, un) = build_query(&rare_chest(), Mode::Wide);
        assert_eq!(q["query"]["type"], "Full Plate");
        assert_eq!(q["query"]["status"]["option"], "available");
        assert_eq!(q["sort"]["price"], "asc");
        let tf = &q["query"]["filters"]["type_filters"]["filters"];
        assert_eq!(tf["category"]["option"], "armour.chest");
        assert_eq!(tf["rarity"]["option"], "nonunique");
        assert_eq!(used.len(), 1);
        assert_eq!(used[0].min, Some(82.0));
        assert_eq!(un, vec!["Nonsense line here".to_owned()]);
        let f = &q["query"]["stats"][0]["filters"][0];
        assert_eq!(f["value"]["min"], 82.0);
        assert_eq!(f["disabled"], false);
        let (_, u2, _) = build_query(&rare_chest(), Mode::Exact);
        assert_eq!(u2[0].min, Some(92.0));
        let (q3, u3, _) = build_query(&rare_chest(), Mode::BaseOnly);
        assert!(u3.is_empty());
        assert_eq!(q3["query"]["stats"][0]["filters"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn query_unique_magic_currency() {
        let mut u = rare_chest();
        u.rarity = Some("Unique".into());
        let (q, used, _) = build_query(&u, Mode::Wide);
        assert_eq!(q["query"]["name"], "Doom Shell");
        assert_eq!(q["query"]["type"], "Full Plate");
        // spec 11: unique ≤3 dòng → bật hết (trước đây chỉ bật ở chế độ exact)
        assert_eq!(used.len(), 1);
        assert_eq!(q["query"]["filters"]["type_filters"]["filters"]["rarity"]["option"], "unique");
        let (_, used, _) = build_query(&u, Mode::Exact);
        assert_eq!(used.len(), 1);
        let (_, used, _) = build_query(&u, Mode::BaseOnly);
        assert!(used.is_empty());

        let mut m = rare_chest();
        m.rarity = Some("Magic".into());
        let (q, _, _) = build_query(&m, Mode::Wide);
        assert!(q["query"].get("type").is_none());
        assert_eq!(q["query"]["filters"]["type_filters"]["filters"]["rarity"]["option"], "magic");
        assert_eq!(q["query"]["filters"]["type_filters"]["filters"]["category"]["option"], "armour.chest");

        let c = ParsedItem {
            item_class: "Stackable Currency".into(),
            rarity: Some("Currency".into()),
            name: Some("Exalted Orb".into()),
            stack_size: Some((1, 20)),
            ..Default::default()
        };
        let (q, used, _) = build_query(&c, Mode::Exact);
        assert_eq!(q["query"]["type"], "Exalted Orb");
        assert!(used.is_empty());
        assert!(q["query"].get("filters").is_none());
    }

    fn item_with(rarity: &str, class: &str, explicits: &[&str]) -> ParsedItem {
        ParsedItem {
            item_class: class.into(),
            rarity: Some(rarity.into()),
            name: Some("Test Thing".into()),
            base_type: Some("Test Base".into()),
            explicits: explicits.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    fn row<'a>(d: &'a QueryDraft, id: &str) -> &'a FilterRow {
        d.rows.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("thiếu {id}"))
    }

    #[test]
    fn pseudo_elemental_sum() {
        let it = item_with(
            "Rare",
            "Body Armours",
            &["+30% to Fire Resistance", "+20% to Cold Resistance", "+10% to all Elemental Resistances"],
        );
        let d = draft_from_item(&it, Mode::Exact);
        assert_eq!(d.rows[0].id, PSEUDO_ELE);
        assert_eq!(d.rows[0].tag, "pseudo");
        assert_eq!(d.rows[0].value, Some(80.0));
        assert_eq!(d.rows[0].min, Some(80.0));
        assert!(d.rows[0].enabled);
        assert_eq!(d.rows[0].text, "+80% total Elemental Resistance");
        assert_eq!(d.rows.len(), 4);
        for r in &d.rows[1..] {
            assert!(!r.enabled);
            assert_eq!(r.note.as_deref(), Some("đã gộp vào tổng kháng"));
        }
        let q = query_from_draft(&d);
        let f = q["query"]["stats"][0]["filters"].as_array().unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0]["id"], PSEUDO_ELE);
    }

    #[test]
    fn pseudo_dual_and_chaos() {
        let it = item_with("Rare", "Body Armours", &["+15% to Fire and Cold Resistances", "+12% to Chaos Resistance"]);
        let d = draft_from_item(&it, Mode::Exact);
        assert_eq!(row(&d, PSEUDO_ELE).value, Some(30.0));
        assert_eq!(row(&d, PSEUDO_CHAOS).value, Some(12.0));
        assert!(d.rows.iter().filter(|r| r.tag != "pseudo").all(|r| !r.enabled));
        assert_eq!(resistance_share("#% to Fire and Chaos Resistances"), Some((1, true)));
        assert_eq!(resistance_share("#% to All Resistances"), Some((3, true)));
    }

    #[test]
    fn pseudo_life_needs_two_lines() {
        let one = item_with("Rare", "Body Armours", &["+92 to maximum Life"]);
        let d = draft_from_item(&one, Mode::Exact);
        assert!(d.rows.iter().all(|r| r.tag != "pseudo"));
        assert!(d.rows[0].enabled);
        let mut two = item_with("Rare", "Body Armours", &["+92 to maximum Life"]);
        two.implicits = vec!["+30 to maximum Life".into()];
        let d = draft_from_item(&two, Mode::Exact);
        assert_eq!(d.rows[0].id, PSEUDO_LIFE);
        assert_eq!(d.rows[0].value, Some(122.0));
        assert!(d.rows[1..].iter().all(|r| !r.enabled));
    }

    #[test]
    fn default_off_by_source() {
        let mut it = item_with("Rare", "Body Armours", &["+92 to maximum Life"]);
        it.implicits = vec!["+50 to Armour".into()];
        it.enchants = vec!["Allocates Abasement".into()];
        it.runes = vec!["+10% to Fire Resistance".into()];
        let d = draft_from_item(&it, Mode::Exact);
        let by_tag = |t: &str| d.rows.iter().find(|r| r.tag == t).unwrap();
        assert!(by_tag("implicit").note.is_some() && !by_tag("implicit").enabled);
        assert!(!by_tag("enchant").enabled);
        assert!(!by_tag("rune").enabled);
        assert!(by_tag("explicit").enabled);
    }

    #[test]
    fn unique_and_waystone_and_base() {
        let three = item_with("Unique", "Body Armours", &["+92 to maximum Life", "+50 to Armour", "+10 to Strength"]);
        assert!(draft_from_item(&three, Mode::Wide).rows.iter().all(|r| r.enabled));
        let four = item_with(
            "Unique",
            "Body Armours",
            &["+92 to maximum Life", "+50 to Armour", "+10 to Strength", "+10 to Dexterity"],
        );
        assert!(draft_from_item(&four, Mode::Wide).rows.iter().all(|r| !r.enabled));
        let way = item_with("Rare", "Waystones", &["+92 to maximum Life"]);
        let d = draft_from_item(&way, Mode::Exact);
        assert!(!d.rows.is_empty() && d.rows.iter().all(|r| !r.enabled));
        let d = draft_from_item(&rare_chest(), Mode::BaseOnly);
        assert_eq!(d.rows.len(), 1);
        assert!(!d.rows[0].enabled);
    }

    #[test]
    fn query_misc_groups() {
        let mut it = item_with("Rare", "Body Armours", &["+92 to maximum Life"]);
        it.item_level = Some(82);
        it.quality = Some(20);
        it.corrupted = true;
        let mut d = draft_from_item(&it, Mode::Exact);
        assert_eq!(d.ilvl, MiscFilter { on: false, min: Some(82.0), max: None });
        assert_eq!(d.corrupted, Some(true));
        let q = query_from_draft(&d);
        assert!(q["query"]["filters"]["type_filters"]["filters"].get("ilvl").is_none());
        assert_eq!(q["query"]["filters"]["misc_filters"]["filters"]["corrupted"]["option"], "true");
        d.ilvl.on = true;
        d.quality = MiscFilter { on: true, min: Some(10.0), max: Some(20.0) };
        d.gem_level = MiscFilter { on: true, min: Some(5.0), max: None };
        d.corrupted = Some(false);
        d.rows[0].enabled = false;
        let q = query_from_draft(&d);
        let tf = &q["query"]["filters"]["type_filters"]["filters"];
        assert_eq!(tf["ilvl"]["min"], 82.0);
        assert_eq!(tf["quality"]["max"], 20.0);
        let mf = &q["query"]["filters"]["misc_filters"]["filters"];
        assert_eq!(mf["gem_level"]["min"], 5.0);
        assert_eq!(mf["corrupted"]["option"], "false");
        assert_eq!(q["query"]["stats"][0]["filters"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn gem_draft_levels() {
        let mut g = item_with("Normal", "Skill Gems", &[]);
        g.quality = Some(5);
        g.properties = vec![("Level".into(), "20 (Max)".into())];
        let d = draft_from_item(&g, Mode::Exact);
        assert_eq!(d.gem_level, MiscFilter { on: true, min: Some(20.0), max: None });
        assert!(d.quality.on);
    }

    #[test]
    fn link_is_valid_trade_url() {
        let d = draft_from_item(&rare_chest(), Mode::Exact);
        let url = trade_link("Dawn of the Hunt", &d);
        assert!(url.starts_with("https://www.pathofexile.com/trade2/search/poe2/Dawn%20of%20the%20Hunt?q=%7B"), "{url}");
        assert!(!url[url.find("?q=").unwrap()..].contains(' '));
        let u = crate::market::validate_trade_url(&url).unwrap();
        assert!(u.query().unwrap().starts_with("q=%7B"));
    }

    #[test]
    fn result_cache_ttl_and_limit() {
        let mk = |t: u64| PriceResult {
            cached: false,
            draft: QueryDraft::default(),
            league: "L".into(),
            search_id: format!("s{t}"),
            url: String::new(),
            total: t,
            ids: Vec::new(),
            listings: vec![],
            cheapest: None,
            median: None,
            used: vec![],
            unmatched: vec![],
            mode: Mode::Exact,
        };
        let mut c: CacheList = Vec::new();
        cache_put(&mut c, "a".into(), 100, mk(1));
        let r = cache_get(&c, "a", 279).unwrap();
        assert!(r.cached && r.total == 1);
        assert!(cache_get(&c, "a", 280).is_none());
        assert!(cache_get(&c, "b", 150).is_none());
        for i in 0..40u64 {
            cache_put(&mut c, format!("k{i}"), 100 + i, mk(i));
        }
        assert_eq!(c.len(), CACHE_MAX);
        assert!(cache_get(&c, "k0", 140).is_none());
        assert!(cache_get(&c, "k39", 140).is_some());
    }

    #[test]
    fn limiter_headers() {
        let mut l = Limiter::default();
        assert!(l.check(100).is_ok());
        let hd = h(&[
            ("X-Rate-Limit-Rules", "Ip"),
            ("X-Rate-Limit-Ip", "5:10:60,15:60:120"),
            ("X-Rate-Limit-Ip-State", "1:10:0,1:60:0"),
        ]);
        l.update(100, &hd, 200);
        assert!(l.check(100).is_ok());
        let hd = h(&[
            ("x-rate-limit-rules", "Ip"),
            ("x-rate-limit-ip", "5:10:60,15:60:120"),
            ("x-rate-limit-ip-state", "4:10:0,4:60:0"),
        ]);
        l.update(100, &hd, 200);
        assert_eq!(l.check(103), Err(7));
        assert!(l.check(110).is_ok());
        let hd = h(&[
            ("x-rate-limit-rules", "Ip"),
            ("x-rate-limit-ip", "5:10:60"),
            ("x-rate-limit-ip-state", "6:10:60"),
        ]);
        let mut l2 = Limiter::default();
        l2.update(0, &hd, 200);
        assert_eq!(l2.check(0), Err(60));
        let mut l3 = Limiter::default();
        l3.update(0, &h(&[("Retry-After", "30")]), 429);
        assert_eq!(l3.check(0), Err(30));
        let mut l4 = Limiter::default();
        l4.update(0, &[], 429);
        assert_eq!(l4.check(0), Err(60));
    }

    #[test]
    fn limiter_real_policy_headers() {
        let rules = ("X-Rate-Limit-Rules", "Ip");
        let lim = ("X-Rate-Limit-Ip", "5:10:60,15:60:300,30:300:1800,600:21600:3600");
        let mut l = Limiter::default();
        l.update(0, &h(&[rules, lim, ("X-Rate-Limit-Ip-State", "2:10:0,6:60:0,6:300:0,6:21600:0")]), 200);
        assert!(l.check(0).is_ok());
        // cửa sổ 60s gần đầy (14/15, chừa 1) và 10s còn chỗ -> chờ = chu kỳ cửa sổ đầy nhất
        let mut l = Limiter::default();
        l.update(0, &h(&[rules, lim, ("X-Rate-Limit-Ip-State", "2:10:0,14:60:0,6:300:0,6:21600:0")]), 200);
        assert_eq!(l.check(0), Err(60));
        // nhiều cửa sổ đầy: lấy max
        let mut l = Limiter::default();
        l.update(0, &h(&[rules, lim, ("X-Rate-Limit-Ip-State", "4:10:0,14:60:0,6:300:0,6:21600:0")]), 200);
        assert_eq!(l.check(0), Err(60));
        // đang bị phạt
        let mut l = Limiter::default();
        l.update(0, &h(&[rules, lim, ("X-Rate-Limit-Ip-State", "6:10:12,6:60:0,6:300:0,6:21600:0")]), 200);
        assert_eq!(l.check(0), Err(12));
    }

    #[test]
    fn wait_turn_sleeps_or_errors() {
        use std::cell::Cell;
        let clock = Cell::new(100u64);
        let slept = Cell::new(0u64);
        let mut l = Limiter::default();
        l.update(100, &h(&[("Retry-After", "5")]), 429);
        let m = Mutex::new(l);
        let r = wait_turn_with(&m, 15, || clock.get(), |s| {
            slept.set(slept.get() + s);
            clock.set(clock.get() + s);
        });
        assert!(r.is_ok());
        assert_eq!(slept.get(), 5);
        // chờ dài -> lỗi, không ngủ
        let mut l = Limiter::default();
        l.update(100, &h(&[("Retry-After", "40")]), 429);
        let m = Mutex::new(l);
        slept.set(0);
        let r = wait_turn_with(&m, 15, || 100, |s| slept.set(s));
        assert_eq!(r, Err("Chợ yêu cầu chờ 40 giây".to_owned()));
        assert_eq!(slept.get(), 0);
    }

    #[test]
    fn league_picker() {
        let v = json!({"result":[
            {"id":"Conquerors of Wraeclast","realm":"poe2"},
            {"id":"HC Conquerors of Wraeclast","realm":"poe2"},
            {"id":"Standard","realm":"poe2"},{"id":"Hardcore","realm":"poe2"}]});
        assert_eq!(pick_league(&v), "Conquerors of Wraeclast");
        let v = json!({"result":[{"id":"HC X"},{"id":"Standard"},{"id":"Hardcore"}]});
        assert_eq!(pick_league(&v), "Standard");
        assert_eq!(pick_league(&json!({})), "Standard");
    }

    #[test]
    fn summary_median() {
        let mk = |a: f64, c: &str| Listing { amount: a, currency: c.into(), ilvl: None, indexed: None, name: String::new(), ..Listing::default() };
        let ls = [mk(1.0, "exalted"), mk(2.0, "divine"), mk(3.0, "exalted"), mk(5.0, "exalted")];
        let (c, m) = summarize(&ls);
        assert_eq!(c.unwrap().amount, 1.0);
        let m = m.unwrap();
        assert_eq!((m.amount, m.currency.as_str()), (3.0, "exalted"));
    }

    #[test]
    fn query_trade_filters() {
        let d = QueryDraft::default();
        let q = query_from_draft(&d);
        let tf = &q["query"]["filters"]["trade_filters"]["filters"];
        assert_eq!(tf["collapse"]["option"], "true");
        assert!(tf.get("indexed").is_none() && tf.get("price").is_none());
        let d = QueryDraft {
            status: "securable".into(),
            listed: Some("3days".into()),
            price_currency: Some("divine".into()),
            price: MiscFilter { on: true, min: Some(1.0), max: Some(5.0) },
            ..QueryDraft::default()
        };
        let q = query_from_draft(&d);
        assert_eq!(q["query"]["status"]["option"], "securable");
        let tf = &q["query"]["filters"]["trade_filters"]["filters"];
        assert_eq!(tf["indexed"]["option"], "3days");
        assert_eq!(tf["price"], json!({"option": "divine", "min": 1.0, "max": 5.0}));
        let d = QueryDraft {
            status: "x".into(),
            listed: Some("9y".into()),
            price_currency: Some("gold".into()),
            collapse: false,
            ..QueryDraft::default()
        };
        let q = query_from_draft(&d);
        assert_eq!(q["query"]["status"]["option"], "available");
        assert!(q["query"].get("filters").is_none());
        // bản nháp cũ (thiếu trường mới) nhận mặc định
        let old: QueryDraft = serde_json::from_value(json!({"useType": true})).unwrap();
        assert!(old.collapse && old.status == "available");
    }

    #[test]
    fn listing_shapes() {
        let v = json!({"result": [
            {"id": "abc1", "listing": {"indexed": "2026-12-20T00:00:00Z", "whisper": "@Tester Hi", "price": {"type": "~price", "amount": 4, "currency": "exalted"},
                "account": {"name": "acc#1", "language": "ru_RU", "lastCharacterName": "Tester", "online": {"league": "L"}}},
             "item": {"name": "Grim", "typeLine": "Ring", "ilvl": 80, "rarity": "Rare", "icon": "https://web.poecdn.com/gen/image/x/y.png",
                "properties": [{"name": "[Quality]", "values": [["+20%", 1]]}],
                "implicitMods": ["+[Resistances|Cold Resistance]"],
                "explicitMods": [{"description": "+10 to [Armour]", "mods": [{"name": "n", "tier": "S1", "level": 1}]}]}},
            {"id": "abc2", "listing": {"fee": 500, "price": {"amount": 1, "currency": "divine"},
                "account": {"online": {"status": "afk"}}}, "item": {"corrupted": true, "icon": "https://example.com/x.png"}},
            {"id": "abc3", "listing": {"whisper": "@Tester Hi\n/exit", "price": {"amount": 1, "currency": "divine"}, "account": {"online": null}}}
        ]});
        let l = parse_listings(&v);
        assert_eq!((l[0].id.as_str(), l[0].seller.as_str(), l[0].online.as_str()), ("abc1", "Tester", "online"));
        assert_eq!((l[0].icon.as_deref(), l[1].icon.as_deref()), (Some("https://web.poecdn.com/gen/image/x/y.png"), None));
        assert!(!l[0].instant && l[0].whisper.as_deref() == Some("@Tester Hi"));
        assert_eq!((l[0].language.as_deref(), l[1].language.as_deref()), (Some("ru_RU"), None));
        let lines: Vec<_> = l[0].lines.iter().map(|x| (x.kind.as_str(), x.text.as_str(), x.tier.as_deref())).collect();
        assert_eq!(lines, [("property", "Quality: +20%", None), ("implicit", "+Cold Resistance", None), ("explicit", "+10 to Armour", Some("S1"))]);
        assert!(!serde_json::to_string(&l).unwrap().contains("acc#1"));
        assert_eq!((l[1].instant, l[1].fee, l[1].online.as_str(), l[1].corrupted), (true, Some(500), "afk", true));
        assert_eq!((l[2].online.as_str(), l[2].whisper.as_deref()), ("offline", None));
    }

    #[test]
    fn single_listing_link() {
        let v = json!({"result": [
            {"id": "one1", "listing": {"price": {"amount": 2.5, "currency": "divine"}, "account": {"name": "acc#1"}},
             "item": {"typeLine": "Hale Ring of X", "baseType": "Ring", "ilvl": 80}},
            {"id": "two2", "listing": {"price": {"amount": 1, "currency": "exalted"}, "account": {}}, "item": {}}
        ]});
        remember_single(&v);
        let url = listing_url("Test League", "one1").unwrap();
        assert!(url.starts_with("https://www.pathofexile.com/trade2/search/poe2/Test%20League?q=%7B"), "{url}");
        let q = &single_query(&v["result"][0]).unwrap()["query"];
        assert_eq!((q["type"].as_str(), q["status"]["option"].as_str()), (Some("Ring"), Some("any")));
        assert_eq!(q["filters"]["trade_filters"]["filters"]["account"]["input"], "acc#1");
        assert_eq!(q["filters"]["trade_filters"]["filters"]["price"], json!({"option": "divine", "min": 2.5, "max": 2.5}));
        assert_eq!(q["filters"]["type_filters"]["filters"]["ilvl"], json!({"min": 80, "max": 80}));
        assert!(listing_url("Test League", "two2").is_err());
    }

    /// Log 23/12/2026: chợ trả 400 "Unknown item base type" khi dòng base có thêm chữ.
    #[test]
    fn base_type_known_to_market() {
        assert_eq!(market_base("Montante").as_deref(), Some("Montante"));
        assert_eq!(market_base("Superior Bastard Sword").as_deref(), Some("Bastard Sword"));
        assert_eq!(market_base("Runeforged Bastard Sword").as_deref(), Some("Runeforged Bastard Sword"));
        assert_eq!(market_base("No Such Thing"), None);
        let item = ParsedItem {
            item_class: "One Hand Swords".into(),
            rarity: Some("Normal".into()),
            base_type: Some("No Such Thing".into()),
            ..Default::default()
        };
        let d = draft_from_item(&item, Mode::Wide);
        assert!(!d.use_type && d.category.as_deref() == Some("weapon.onesword"));
    }

    #[test]
    fn query_extra_and_count() {
        let row = FilterRow {
            key: "k".into(), text: "t".into(), id: "explicit.stat_1".into(), option: None, value: None,
            min: Some(10.0), max: None, enabled: true, tag: "explicit".into(), note: None,
        };
        let x = |group: &str, id: &str, min: Option<f64>, option: Option<&str>| ExtraFilter {
            group: group.into(), id: id.into(), min, max: None, option: option.map(str::to_owned),
        };
        let d = QueryDraft {
            rows: vec![row],
            stat_mode: "count".into(),
            stat_min: Some(2),
            corrupted: Some(false),
            price_currency: Some("mirror".into()),
            extra: vec![
                x("equipment_filters", "pdps", Some(300.0), None),
                x("equipment_filters", "ar", Some(100.0), None),
                x("req_filters", "lvl", Some(60.0), None),
                x("map_filters", "map_tier", Some(15.0), None),
                x("misc_filters", "mirrored", None, Some("false")),
                x("misc_filters", "crafted", None, Some("maybe")),
                x("misc_filters", "corrupted", None, Some("true")),
                x("equipment_filters", "lvl", Some(1.0), None),
                x("trade_filters", "account", Some(1.0), None),
                x("req_filters", "dex", None, None),
            ],
            ..QueryDraft::default()
        };
        let q = query_from_draft(&d);
        assert_eq!(q["query"]["stats"][0]["type"], "count");
        assert_eq!(q["query"]["stats"][0]["value"]["min"], 2);
        assert_eq!(q["query"]["stats"][0]["filters"][0]["id"], "explicit.stat_1");
        let f = &q["query"]["filters"];
        assert_eq!(f["equipment_filters"]["filters"], json!({"pdps": {"min": 300.0}, "ar": {"min": 100.0}}));
        assert_eq!(f["req_filters"]["filters"], json!({"lvl": {"min": 60.0}}));
        assert_eq!(f["map_filters"]["filters"], json!({"map_tier": {"min": 15.0}}));
        assert_eq!(f["misc_filters"]["filters"], json!({"corrupted": {"option": "false"}, "mirrored": {"option": "false"}}));
        assert_eq!(f["trade_filters"]["filters"]["price"]["option"], "mirror");
        assert!(f["trade_filters"]["filters"].get("account").is_none());
        let old: QueryDraft = serde_json::from_value(json!({})).unwrap();
        assert!(old.extra.is_empty() && old.stat_mode == "and");
    }

    #[test]
    fn more_ids_checked() {
        let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(check_more("Ab12", &ids(&["f00", "ba4"])).is_ok());
        assert!(check_more(&format!("H4sI_-{}", "a".repeat(400)), &ids(&["f00"])).is_ok());
        assert!(check_more("a/b", &ids(&["f00"])).is_err());
        assert!(check_more("a", &ids(&["f00?x=1"])).is_err());
        assert!(check_more("a", &ids(&[])).is_err());
        assert!(check_more("a", &ids(&["a"; 11])).is_err());
    }
}
