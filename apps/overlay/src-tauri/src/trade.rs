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
static TWINS: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();

/// Các mã khác có cùng loại và cùng chữ với `id` trên chợ. Chữ trên món không cho biết nó mang mã nào.
fn twins(id: &str) -> &'static [String] {
    TWINS
        .get_or_init(|| {
            let v: Value = serde_json::from_str(include_str!("../data/trade-stats.json")).unwrap_or(Value::Null);
            let mut same: HashMap<(&str, &str), Vec<&str>> = HashMap::new();
            for r in v.get("stats").and_then(Value::as_array).into_iter().flatten() {
                if let (Some(id), Some(text), Some(ty)) = (r[0].as_str(), r[1].as_str(), r[2].as_str()) {
                    same.entry((ty, text)).or_default().push(id);
                }
            }
            let mut m = HashMap::new();
            for ids in same.values().filter(|ids| ids.len() > 1) {
                for id in ids {
                    m.insert((*id).to_owned(), ids.iter().filter(|x| x != &id).map(|x| (*x).to_owned()).collect());
                }
            }
            m
        })
        .get(id)
        .map_or(&[], Vec::as_slice)
}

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
    /// Dòng "reduced"/"less" tìm bằng mã "increased"/"more" với số âm.
    pub reduced: bool,
}

/// Chỉ số cộng thẳng vào món, chợ để riêng mã "(Local)": Accuracy, Attack Speed của vũ khí; phòng thủ của giáp; Block của khiên.
/// Ngoài ra là chỉ số của nhân vật: Attack Speed trên găng dùng mã thường.
fn is_local(norm: &str, category: &str) -> bool {
    let n = norm.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| n.contains(w));
    let shield = matches!(category, "armour.shield" | "armour.buckler");
    (category.starts_with("weapon.") && has(&["accuracy rating", "attack speed", "culling strike"]))
        || (category.starts_with("armour.") && category != "armour.quiver" && has(&["armour", "evasion rating", "energy shield"]))
        || (shield && has(&["block chance"]))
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

/// `category`: loại đồ trên chợ (`armour.gloves`), rỗng nếu không rõ.
pub fn match_line(line: &str, kind: ModKind, category: &str) -> Option<StatFilter> {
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
    let mut hit = lookup(&norm, kind, is_local(&norm, category));
    let mut reduced = false;
    if hit.is_none() {
        let alt = norm.replace("reduced", "increased").replace(" less ", " more ");
        if alt != norm {
            hit = lookup(&alt, kind, is_local(&alt, category));
            if hit.is_some() {
                reduced = true;
                value = value.map(|v| -v.abs());
            }
        }
    }
    let (id, ty) = hit?;
    let (id, option) = split_option(&id);
    Some(StatFilter { id, option, value, text: line.to_owned(), ty, reduced })
}

/// `explicit.stat_1|7` → mã và lựa chọn của nó.
fn split_option(id: &str) -> (String, Option<Value>) {
    match id.split_once('|') {
        Some((i, o)) => (i.to_owned(), Some(o.parse::<i64>().map_or_else(|_| json!(o), Value::from))),
        None => (id.to_owned(), None),
    }
}

/// Thay lần lượt từng số trong dòng, giữ dấu + của dòng gốc.
fn with_numbers(line: &str, nums: &[f64]) -> String {
    let norm = scan(line).0;
    let plus = line.trim_start().starts_with('+');
    let mut out = String::new();
    let mut it = nums.iter();
    for c in norm.chars() {
        match (c, it.as_slice().first()) {
            ('#', Some(v)) => {
                if out.is_empty() && plus && *v >= 0.0 {
                    out.push('+');
                }
                out.push_str(&fmt_num(*v));
                it.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// Hai dòng cùng một chỉ số (mod lai và mod thường): chợ tính tổng, nên gộp thành một dòng.
fn merge_same(a: &mut StatFilter, b: &StatFilter) {
    let ((na, va), (nb, vb)) = (scan(&a.text), scan(&b.text));
    a.text = if na == nb && va.len() == vb.len() {
        with_numbers(&a.text, &va.iter().zip(&vb).map(|(x, y)| x + y).collect::<Vec<_>>())
    } else {
        format!("{} + {}", a.text, b.text)
    };
    a.value = a.value.zip(b.value).map(|(x, y)| x + y);
    a.reduced &= b.reduced;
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

fn min_for(value: Option<f64>, mode: Mode) -> Option<f64> {
    let v = value?;
    match mode {
        Mode::Exact => Some(v.floor()),
        Mode::Wide => Some(if v >= 0.0 { (v * 0.9).floor() } else { (v * 1.1).floor() }),
        Mode::BaseOnly => None,
    }
}

/// (min, max) mặc định. Dòng "reduced" lấy "giảm từ mức này trở lên", tức là một cận trên âm.
fn bounds_for(f: &StatFilter, mode: Mode) -> (Option<f64>, Option<f64>) {
    if !f.reduced {
        return (min_for(f.value, mode), None);
    }
    let max = f.value.and_then(|v| match mode {
        Mode::Exact => Some(v.ceil()),
        Mode::Wide => Some((v * 0.9).ceil()),
        Mode::BaseOnly => None,
    });
    (None, max)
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
const EMPTY_PREFIX: &str = "pseudo.pseudo_number_of_empty_prefix_mods";
const EMPTY_SUFFIX: &str = "pseudo.pseudo_number_of_empty_suffix_mods";

/// Số ô Prefix, Suffix còn trống; None = text không đủ để biết (không copy nâng cao, Unique, base đổi số mod tối đa).
fn empty_slots(item: &ParsedItem, category: Option<&str>) -> Option<(u32, u32)> {
    let c = category?;
    let gear = ["weapon.", "armour.", "accessory."].iter().any(|g| c.starts_with(g));
    let max: u32 = match item.rarity.as_deref()? {
        "Magic" if gear || c == "jewel" => 1,
        "Rare" if gear => 3,
        "Rare" if c == "jewel" => 2,
        _ => return None,
    };
    if !item.advanced || item.unidentified || item_lines(item).iter().any(|(_, l)| l.to_ascii_lowercase().contains("modifier allowed")) {
        return None;
    }
    let own = |m: &&item_text::ModLine| !matches!(m.kind, ModKind::Implicit | ModKind::Rune | ModKind::Enchant);
    // Có mod không rõ bên nào thì đếm sẽ sai.
    if item.mods.iter().filter(own).any(|m| m.side.is_none()) {
        return None;
    }
    let used = |s: item_text::Side| item.mods.iter().filter(own).filter(|m| m.side == Some(s)).count() as u32;
    Some((max.checked_sub(used(item_text::Side::Prefix))?, max.checked_sub(used(item_text::Side::Suffix))?))
}

/// Mã của dòng lọc theo số trên món (DPS, phòng thủ): gửi qua `equipment_filters`, không phải `stats`.
const EQUIP: &str = "equip.";

struct EquipRow {
    id: &'static str,
    label: &'static str,
    /// Số ở Quality 20%, cách chợ tính; bằng `now` khi món không lên Quality được nữa.
    best: f64,
    now: f64,
}

/// DPS của vũ khí, phòng thủ của giáp. Quality là hệ số nhân riêng (đối chiếu với chợ 25/12/2026: Armour 452 ở +3% → 527).
fn equip_rows(item: &ParsedItem, category: &str) -> Vec<EquipRow> {
    let prop = |names: &[&str]| -> Vec<f64> {
        item.properties.iter().filter(|(k, _)| names.iter().any(|n| k.eq_ignore_ascii_case(n))).flat_map(|(_, v)| scan(v).1).collect()
    };
    let q = f64::from(item.quality.unwrap_or(0));
    let up = if item.corrupted || q >= 20.0 { 1.0 } else { 120.0 / (100.0 + q) };
    let mut out = Vec::new();
    let mut add = |id, label, best: f64, now: f64| {
        if now > 0.0 {
            out.push(EquipRow { id, label, best, now });
        }
    };
    if category.starts_with("weapon.") {
        let aps = prop(&["Attacks per Second"]).first().copied().unwrap_or(0.0);
        // "48-72, 1-80": mỗi cặp là một đòn, lấy giữa rồi cộng.
        let dps = |names: &[&str]| prop(names).as_chunks::<2>().0.iter().map(|[a, b]| (a + b) / 2.0).sum::<f64>() * aps;
        let phys = dps(&["Physical Damage"]);
        let ele = dps(&["Elemental Damage", "Fire Damage", "Cold Damage", "Lightning Damage"]);
        let rest = ele + dps(&["Chaos Damage"]);
        add("pdps", "Physical DPS", phys * up, phys);
        add("edps", "Elemental DPS", ele, ele);
        if phys > 0.0 && rest > 0.0 {
            add("dps", "Total DPS", phys * up + rest, phys + rest);
        }
    } else if category.starts_with("armour.") {
        for (id, label, names) in [
            ("ar", "Armour", ["Armour", "Armour"]),
            ("ev", "Evasion Rating", ["Evasion Rating", "Evasion"]),
            ("es", "Energy Shield", ["Energy Shield", "Energy Shield"]),
        ] {
            let v = prop(&names).first().copied().unwrap_or(0.0);
            add(id, label, v * up, v);
        }
    }
    out
}

/// (số Augment Socket, mức thường của loại đồ). Nhiều hơn mức thường là đồ Exceptional hoặc Vaal ra thêm.
fn sockets_of(item: &ParsedItem, category: &str) -> Option<(usize, usize)> {
    let n = item.sockets.as_deref()?.matches('S').count();
    let normal = match category {
        "armour.chest" | "weapon.twosword" | "weapon.twoaxe" | "weapon.twomace" | "weapon.warstaff" | "weapon.talisman" | "weapon.bow"
        | "weapon.crossbow" | "weapon.staff" => 2,
        c if c.starts_with("armour.") || c.starts_with("weapon.") => 1,
        _ => 0,
    };
    (n > 0).then_some((n, normal))
}

/// Mod đã nằm trong DPS hoặc phòng thủ của món.
fn in_equip(norm: &str, category: &str) -> Option<&'static str> {
    let n = norm.to_ascii_lowercase();
    if category.starts_with("weapon.") {
        let dps = matches!(n.as_str(), "#% increased physical damage" | "#% increased attack speed")
            || ["physical", "fire", "cold", "lightning", "chaos"].iter().any(|e| n == format!("adds # to # {e} damage"));
        return dps.then_some("đã tính trong DPS");
    }
    if !category.starts_with("armour.") || category == "armour.quiver" {
        return None;
    }
    let parts = n.strip_prefix("#% increased ").or_else(|| n.strip_prefix("# to "))?;
    parts
        .replace(" and ", ", ")
        .split(", ")
        .all(|p| matches!(p, "armour" | "evasion" | "evasion rating" | "energy shield" | "maximum energy shield"))
        .then_some("đã tính trong phòng thủ")
}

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
        // Đồ trắng: giá là giá base, để "nonunique" thì chợ trả toàn đồ Rare.
        d.rarity = Some(if rarity == "normal" && category.is_some_and(|c| ["weapon.", "armour.", "accessory."].iter().any(|g| c.starts_with(g))) { "normal" } else { "nonunique" }.into());
    }

    // dòng đã ghép
    struct Line {
        kind: ModKind,
        f: StatFilter,
        norm: String,
        sum: bool,
    }
    let all_lines = item_lines(item);
    let total_lines = all_lines.len();
    let mut lines: Vec<Line> = Vec::new();
    for (kind, line) in all_lines {
        match match_line(&line, kind, category.unwrap_or("")) {
            Some(f) => match lines.iter_mut().find(|l| f.value.is_some() && l.f.id == f.id && l.f.option == f.option) {
                Some(l) => {
                    merge_same(&mut l.f, &f);
                    l.sum = true;
                }
                None => {
                    let norm = normalize(strip_suffix_tag(&line));
                    lines.push(Line { kind, f, norm, sum: false });
                }
            },
            None => d.unmatched.push(strip_suffix_tag(&line).to_owned()),
        }
    }

    let waystone = category == Some("map.waystone");
    // Chế độ "Chỉ base" và Waystone: không chọn sẵn dòng nào.
    let force_off = mode == Mode::BaseOnly || waystone;
    // min: chế độ base vẫn tính như "exact" để người dùng bật tay có giá trị sẵn
    let min_mode = if mode == Mode::BaseOnly { Mode::Exact } else { mode };
    let default_enabled = |kind: ModKind, rolled: bool| match kind {
        _ if force_off => false,
        // Dòng cố định bản nào cũng như nhau; chỉ dòng có khoảng roll mới phân biệt được món.
        _ if is_unique => total_lines <= 3 || rolled,
        // Rune, enchant người mua tự thay được; implicit đi theo base.
        ModKind::Rune | ModKind::Enchant | ModKind::Implicit => false,
        _ => true,
    };

    let mut rows: Vec<FilterRow> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let rolled = item.mods.iter().any(|m| m.roll_pct.is_some() && m.text.iter().any(|t| strip_suffix_tag(t) == l.f.text));
        let enabled = default_enabled(l.kind, rolled);
        let (min, max) = bounds_for(&l.f, min_mode);
        rows.push(FilterRow {
            key: format!("s{i}"),
            text: l.f.text.clone(),
            id: l.f.id.clone(),
            option: l.f.option.clone(),
            value: l.f.value,
            min,
            max,
            enabled,
            tag: if l.sum { "sum" } else { tag_for(l.kind) }.to_owned(),
            note: None,
        });
    }

    // pseudo (không áp cho unique: dòng cố định)
    let mut pseudo: Vec<FilterRow> = Vec::new();
    if !is_unique {
        let mk = |id: &str, text: String, total: f64| FilterRow {
            key: format!("p:{id}"),
            text,
            id: id.to_owned(),
            option: None,
            value: Some(total),
            min: min_for(Some(total), min_mode),
            max: None,
            enabled: !force_off,
            tag: "pseudo".into(),
            note: None,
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
    // DPS và phòng thủ đứng đầu; mod góp vào đó để trống, tìm cả hai là lọc trùng.
    let equip = equip_rows(item, category.unwrap_or(""));
    let mut counted = false;
    if !equip.is_empty() {
        for (l, row) in lines.iter().zip(&mut rows).filter(|(l, _)| !matches!(l.kind, ModKind::Implicit | ModKind::Rune | ModKind::Enchant)) {
            if let Some(note) = in_equip(&l.norm, category.unwrap_or("")) {
                counted = true;
                row.enabled = false;
                row.note = Some(note.into());
            }
        }
    }
    // Vũ khí lai: phần nhỏ hơn cũng đáng kể thì tìm theo tổng.
    let main = {
        let of = |id: &str| equip.iter().find(|e| e.id == id).map_or(0.0, |e| e.best);
        let (p, e) = (of("pdps"), of("edps"));
        if p.min(e) >= 0.25 * (p + e) { "dps" } else if p >= e { "pdps" } else { "edps" }
    };
    let head = equip.iter().map(|e| FilterRow {
        key: format!("q:{}", e.id),
        text: format!("{} {}", e.label, e.best.round()),
        id: format!("{EQUIP}{}", e.id),
        option: None,
        value: Some(e.best.round()),
        min: min_for(Some(e.best), min_mode),
        max: None,
        enabled: !force_off && !is_unique && counted && (!e.id.ends_with("dps") || e.id == main),
        tag: "equip".into(),
        note: (e.best.round() > e.now.round()).then(|| format!("ở Quality 20%, hiện tại {}", e.now.round())),
    });
    // Artificer's Orb chỉ thêm tới mức thường, nên chỉ socket vượt mức mới làm món đắt hơn.
    let sockets = sockets_of(item, category.unwrap_or("")).map(|(n, normal)| FilterRow {
        key: "q:rune_sockets".into(),
        text: format!("Sockets {n}"),
        id: format!("{EQUIP}rune_sockets"),
        option: None,
        value: Some(n as f64),
        min: Some(n as f64),
        max: None,
        enabled: n > normal,
        tag: "socket".into(),
        note: (n > normal).then(|| "nhiều hơn mức thường".into()),
    });
    pseudo.splice(0..0, head.chain(sockets));
    pseudo.extend(rows);
    // Định giá phôi: món còn đúng số ô trống như món này. Người dùng tự tick.
    if let Some((p, s)) = empty_slots(item, category) {
        for (id, n, text) in [(EMPTY_PREFIX, p, "Empty Prefix"), (EMPTY_SUFFIX, s, "Empty Suffix")] {
            if n > 0 {
                pseudo.push(FilterRow {
                    key: format!("e:{id}"),
                    text: format!("{n} {text}"),
                    id: id.into(),
                    option: None,
                    value: Some(f64::from(n)),
                    min: Some(f64::from(n)),
                    max: None,
                    enabled: false,
                    tag: "empty".into(),
                    note: None,
                });
            }
        }
    }
    d.rows = pseudo;

    d.ilvl = MiscFilter { on: false, min: item.item_level.map(f64::from), max: None };
    d.quality = MiscFilter { on: false, min: item.quality.map(f64::from), max: None };
    if category.is_some_and(|c| c.starts_with("gem.")) {
        d.gem_level = MiscFilter { on: true, min: gem_level_of(item), max: None };
        d.quality.on = item.quality.unwrap_or(0) > 0;
    }
    d.corrupted = item.corrupted.then_some(true);
    // Còn quá nhiều dòng so với mức chợ cho khách: bỏ tick từ cuối lên, giữ DPS, phòng thủ và dòng tổng.
    while complexity(&query_from_draft(&d)) > GUEST_COMPLEXITY {
        let Some(r) = d.rows.iter_mut().rev().find(|r| r.enabled && !matches!(r.tag.as_str(), "equip" | "socket" | "pseudo")) else { break };
        r.enabled = false;
        r.note = Some("chợ giới hạn số dòng lọc, muốn tick thì bỏ bớt dòng khác".into());
    }
    d
}

/// Chợ từ chối truy vấn phức tạp của người không đăng nhập ("Query is too complex"). Đo 30/12/2026 bằng 25 lượt tìm:
/// mọi lượt qua đều có `complexity` từ 10 trở xuống, mọi lượt bị từ chối đều trên 10.
const GUEST_COMPLEXITY: usize = 10;

/// Nhóm bắt buộc tốn 1 + số dòng, nhóm "ít nhất N" tốn 2 + số dòng; loại đồ, item level và mỗi lọc phòng thủ tốn 1.
/// Quality, misc và yêu cầu chưa đo, tính như item level. Giá, độ hiếm, gộp tin không tốn.
fn complexity(body: &Value) -> usize {
    let q = &body["query"];
    let stats: usize = q["stats"].as_array().into_iter().flatten().map(|g| 1 + usize::from(g["type"] == "count") + g["filters"].as_array().map_or(0, Vec::len)).sum();
    let filters: usize = q["filters"].as_object().into_iter().flatten().filter(|(k, _)| *k != "trade_filters")
        .map(|(_, g)| g["filters"].as_object().map_or(0, |m| m.keys().filter(|k| *k != "rarity").count())).sum();
    stats + filters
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
    let filter = |r: &FilterRow, id: &str, option: Option<&Value>| {
        let mut flt = json!({ "id": id, "disabled": false });
        let mut val = range_value(r.min, r.max);
        if let Some(o) = option {
            val.insert("option".into(), o.clone());
        }
        if !val.is_empty() {
            flt["value"] = Value::Object(val);
        }
        flt
    };
    let count = d.stat_mode == "count";
    let mut filters = Vec::new();
    // Dòng có nhiều mã cùng chữ: một nhóm "ít nhất một trong các mã".
    let mut either = Vec::new();
    for r in d.rows.iter().filter(|r| r.enabled) {
        if let Some(id) = r.id.strip_prefix(EQUIP) {
            let m = range_value(r.min, r.max);
            if !m.is_empty() && EXTRA_RANGE[0].1.contains(&id) {
                let g = groups.entry(EXTRA_RANGE[0].0).or_insert_with(|| json!({ "filters": {} }));
                g["filters"][id] = Value::Object(m);
            }
            continue;
        }
        let own = filter(r, &r.id, r.option.as_ref());
        let full = match r.option.as_ref() {
            Some(o) => format!("{}|{}", r.id, o.as_str().map_or_else(|| o.to_string(), str::to_owned)),
            None => r.id.clone(),
        };
        let others = twins(&full).iter().map(|t| split_option(t)).map(|(id, o)| filter(r, &id, o.as_ref()));
        let mut all: Vec<Value> = std::iter::once(own).chain(others).collect();
        if count || all.len() == 1 {
            filters.append(&mut all);
        } else {
            either.push(json!({ "type": "count", "value": { "min": 1 }, "filters": all }));
        }
    }
    query["stats"] = if count && !filters.is_empty() {
        json!([{ "type": "count", "value": { "min": d.stat_min.unwrap_or(1).max(1) }, "filters": filters }])
    } else {
        either.insert(0, json!({ "type": "and", "filters": filters }));
        Value::Array(either)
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
    let mut body = json!({ "query": query, "sort": { "price": "asc" } });
    if complexity(&body) > GUEST_COMPLEXITY {
        slim_down(&mut body["query"]);
    }
    body
}

/// Cùng kết quả nhưng ít tốn hơn. Các nhóm "một trong các mã trùng chữ" gộp với nhóm bắt buộc thành một nhóm "ít nhất N":
/// một món chỉ mang một trong các mã trùng chữ, nên khớp đủ N là khớp mọi dòng.
fn slim_down(q: &mut Value) {
    let groups = q["stats"].as_array().cloned().unwrap_or_default();
    if groups.len() > 1 {
        let need: usize = groups.iter().map(|g| if g["type"] == "count" { 1 } else { g["filters"].as_array().map_or(0, Vec::len) }).sum();
        let all: Vec<Value> = groups.iter().flat_map(|g| g["filters"].as_array().cloned().unwrap_or_default()).collect();
        q["stats"] = json!([{ "type": "count", "value": { "min": need }, "filters": all }]);
    }
    // Đã có tên base thì loại đồ là thừa.
    if q.get("type").is_some() {
        if let Some(t) = q.pointer_mut("/filters/type_filters/filters").and_then(Value::as_object_mut) {
            t.remove("category");
        }
    }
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
    /// DPS và phòng thủ do chợ tính ở Quality 20%, cùng tên với dòng của món đang xem.
    pub equip: Vec<(String, f64)>,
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
                Some(m) if m.contains("too complex") => "Chợ không nhận nhiều dòng lọc như vậy khi chưa đăng nhập. Bỏ tick bớt một hai dòng rồi tìm lại.".to_owned(),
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

pub(crate) fn remember_single(v: &Value) {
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

pub(crate) fn parse_listings(v: &Value) -> Vec<Listing> {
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
                equip: [("pdps", "Physical DPS"), ("edps", "Elemental DPS"), ("dps", "Total DPS"), ("ar", "Armour"), ("ev", "Evasion Rating"), ("es", "Energy Shield")]
                    .into_iter()
                    .filter_map(|(k, name)| Some((name.to_owned(), item.pointer(&format!("/extended/{k}"))?.as_f64().filter(|v| *v > 0.0)?.round())))
                    .collect(),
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
        let f = match_line("+92 to maximum Life", ModKind::Prefix, "").unwrap();
        assert!(f.id.starts_with("explicit.stat_"), "{}", f.id);
        assert_eq!(f.value, Some(92.0));
        assert_eq!(f.ty, "explicit");
    }

    #[test]
    fn local_preferred_on_equipment() {
        let loc = match_line("+50 to Armour", ModKind::Explicit, "armour.gloves").unwrap();
        assert_eq!(loc.id, "explicit.stat_3484657501");
        let glob = match_line("+50 to Armour", ModKind::Explicit, "").unwrap();
        assert_eq!(glob.id, "explicit.stat_809229260");
        let l2 = match_line("85% increased Armour", ModKind::Explicit, "armour.chest").unwrap();
        let g2 = match_line("85% increased Armour", ModKind::Explicit, "").unwrap();
        assert_ne!(l2.id, g2.id);
    }

    #[test]
    fn reduced_falls_back_to_increased() {
        let inc = match_line("10% increased Armour", ModKind::Explicit, "").unwrap();
        let red = match_line("10% reduced Armour", ModKind::Explicit, "").unwrap();
        assert_eq!(inc.id, red.id);
        assert_eq!((red.value, red.reduced, inc.reduced), (Some(-10.0), true, false));
    }

    #[test]
    fn adds_range_average() {
        let f = match_line("Adds 5 to 10 Fire Damage", ModKind::Explicit, "").unwrap();
        assert_eq!(f.value, Some(7.5));
    }

    #[test]
    fn option_stat() {
        let f = match_line("Allocates Abasement", ModKind::Enchant, "").unwrap();
        assert_eq!(f.id, "enchant.stat_2954116742");
        assert_eq!(f.option, Some(json!(7338)));
        assert_eq!(f.value, None);
        assert!(match_line("Totally made up line", ModKind::Explicit, "").is_none());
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

    fn ids_of(class: &str, line: &str) -> Vec<String> {
        let q = query_from_draft(&draft_from_item(&item_with("Rare", class, &[line]), Mode::Wide));
        let groups = q["query"]["stats"].as_array().unwrap();
        groups.iter().flat_map(|g| g["filters"].as_array().unwrap()).map(|f| f["id"].as_str().unwrap().to_owned()).collect()
    }

    /// Thử trên chợ 25/12/2026: găng có Accuracy, Attack Speed tìm bằng mã "(Local)" ra 0 tin.
    #[test]
    fn local_only_where_the_stat_is_local() {
        for (class, line, id) in [
            ("Gloves", "+300 to Accuracy Rating", "803737631"),
            ("Gloves", "12% increased Attack Speed", "681332047"),
            ("Quivers", "+300 to Accuracy Rating", "803737631"),
            ("Rings", "+300 to Accuracy Rating", "803737631"),
            ("Bows", "+300 to Accuracy Rating", "691932474"),
            ("Bows", "12% increased Attack Speed", "210067635"),
            ("Gloves", "+50 to Evasion Rating", "53045048"),
            ("Foci", "+50 to maximum Energy Shield", "4052037485"),
            ("Rings", "+50 to Evasion Rating", "2144192055"),
            ("Amulets", "+50 to maximum Energy Shield", "3489782002"),
            ("Two Hand Maces", "+50 to Armour", "809229260"),
            ("Shields", "20% increased Block chance", "2481353198"),
            ("Body Armours", "20% increased Block chance", "4147897060"),
        ] {
            assert_eq!(ids_of(class, line), [format!("explicit.stat_{id}")], "{class}: {line}");
        }
    }

    /// Cùng chữ mà chợ có nhiều mã: trên cung chỉ mã thứ hai có tin, nên tìm mã nào cũng được.
    #[test]
    fn same_text_searches_every_id() {
        let two = ["explicit.stat_587431675", "explicit.stat_2375316951"];
        assert_eq!(ids_of("Bows", "25% increased Critical Hit Chance"), two);
        let it = item_with("Rare", "Bows", &["25% increased Critical Hit Chance", "+3 to Level of all Projectile Skills"]);
        let mut d = draft_from_item(&it, Mode::Exact);
        let q = query_from_draft(&d);
        let g = q["query"]["stats"].as_array().unwrap();
        assert_eq!((g.len(), g[0]["type"].as_str(), g[1]["type"].as_str()), (2, Some("and"), Some("count")));
        assert_eq!((g[0]["filters"].as_array().unwrap().len(), g[1]["value"]["min"].as_u64()), (1, Some(1)));
        assert!(g[1]["filters"].as_array().unwrap().iter().all(|f| f["value"]["min"] == 25.0));
        // "Ít nhất N dòng": mỗi món chỉ mang một trong các mã, nên gộp chung một nhóm vẫn đếm đúng.
        d.stat_mode = "count".into();
        d.stat_min = Some(1);
        let q = query_from_draft(&d);
        assert_eq!(q["query"]["stats"].as_array().unwrap().len(), 1);
        assert_eq!(q["query"]["stats"][0]["filters"].as_array().unwrap().len(), 3);
        // Mã có lựa chọn giữ đúng lựa chọn của nó.
        let d = QueryDraft { rows: vec![FilterRow { enabled: true, ..blank_row("explicit.stat_1875158664") }], ..QueryDraft::default() };
        assert_eq!(query_from_draft(&d)["query"]["stats"][1]["filters"][1], json!({"id": "explicit.stat_3831171903", "disabled": false, "value": {"option": 2}}));
    }

    #[test]
    fn reduced_searches_up_to() {
        let b = |line: &str, mode| {
            let d = draft_from_item(&item_with("Rare", "Bows", &[line]), mode);
            (d.rows[0].min, d.rows[0].max)
        };
        assert_eq!(b("35% reduced Attribute Requirements", Mode::Exact), (None, Some(-35.0)));
        assert_eq!(b("35% reduced Attribute Requirements", Mode::Wide), (None, Some(-31.0)));
        assert_eq!(b("35% increased Attribute Requirements", Mode::Exact), (Some(35.0), None));
        // Số âm có sẵn trong dòng: cao hơn vẫn là tốt hơn.
        assert_eq!(b("-13% to Fire Resistance", Mode::Exact), (Some(-13.0), None));
    }

    fn weapon(quality: i32, corrupted: bool, props: &[(&str, &str)], mods: &[&str]) -> ParsedItem {
        ParsedItem {
            quality: Some(quality),
            corrupted,
            properties: props.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            ..item_with("Rare", "Two Hand Maces", mods)
        }
    }

    /// Số của tin thật trên chợ: 111-167 ở +7%, 48-72 và 1-80 nguyên tố, 1.16 đòn/giây → pdps 180.96, dps 297.54.
    #[test]
    fn weapon_dps_as_the_market_counts() {
        let props = [("Physical Damage", "111-167 (augmented)"), ("Elemental Damage", "48-72 (augmented), 1-80 (augmented)"), ("Attacks per Second", "1.16")];
        let mods = ["90% increased Physical Damage", "Adds 48 to 72 Fire Damage", "+4 to Level of all Melee Skills"];
        let d = draft_from_item(&weapon(7, false, &props, &mods), Mode::Exact);
        let near = |id: &str, v: f64| assert!((row(&d, id).value.unwrap() - v).abs() <= 1.0, "{id}: {:?}", row(&d, id).value);
        near("equip.pdps", 180.96);
        near("equip.edps", 116.58);
        near("equip.dps", 297.54);
        // Lai cả hai loại: tìm theo tổng. Mod đã nằm trong DPS thì để trống.
        let on: Vec<_> = d.rows.iter().filter(|r| r.enabled).map(|r| r.text.as_str()).collect();
        assert_eq!(on, ["Total DPS 297", "+4 to Level of all Melee Skills"]);
        assert_eq!(row(&d, "equip.pdps").note.as_deref(), Some("ở Quality 20%, hiện tại 161"));
        let q = query_from_draft(&d);
        assert_eq!(q["query"]["filters"]["equipment_filters"]["filters"], json!({"dps": {"min": 297.0}}));
        assert_eq!(q["query"]["stats"][0]["filters"].as_array().unwrap().len(), 1);
        // Corrupted: không lên Quality được nữa.
        let c = draft_from_item(&weapon(7, true, &props[..1], &mods), Mode::Exact);
        assert!(c.rows.iter().all(|r| r.tag != "equip"), "không có Attacks per Second thì không có DPS");
        let c = draft_from_item(&weapon(7, true, &[props[0], props[2]], &mods), Mode::Exact);
        assert_eq!((row(&c, "equip.pdps").value, row(&c, "equip.pdps").enabled, row(&c, "equip.pdps").note.clone()), (Some(161.0), true, None));
    }

    #[test]
    fn armour_defences_at_full_quality() {
        let boots = ParsedItem {
            quality: Some(5),
            properties: vec![("Armour".into(), "132 (augmented)".into()), ("Energy Shield".into(), "37 (augmented)".into())],
            ..item_with("Rare", "Boots", &["40% increased Armour and Energy Shield", "30% increased Movement Speed"])
        };
        let d = draft_from_item(&boots, Mode::Exact);
        assert_eq!((row(&d, "equip.ar").value, row(&d, "equip.es").value, row(&d, "equip.ar").enabled), (Some(151.0), Some(42.0), true));
        assert_eq!(d.rows[2].note.as_deref(), Some("đã tính trong phòng thủ"));
        assert!(!d.rows[2].enabled && d.rows[3].enabled);
        // Không có mod phòng thủ thì số Armour chỉ là số của base: hiện, không chọn.
        let plain = ParsedItem { explicits: vec!["30% increased Movement Speed".into()], ..boots };
        assert!(!row(&draft_from_item(&plain, Mode::Exact), "equip.ar").enabled);
    }

    #[test]
    fn unique_searches_rolled_lines() {
        let text = "Item Class: Boots\nRarity: Unique\nTest Walkers\nVaal Greaves\n--------\nItem Level: 80\n--------\n{ Unique Modifier }\n25(20-30)% increased Movement Speed\n{ Unique Modifier }\n+50 to maximum Life\n{ Unique Modifier }\n+10 to Strength\n{ Unique Modifier }\n+15(10-20) to Dexterity\n";
        let d = draft_for_text(text, Mode::Exact).unwrap();
        let on: Vec<_> = d.rows.iter().filter(|r| r.enabled).map(|r| r.text.as_str()).collect();
        assert_eq!(on, ["25% increased Movement Speed", "+15 to Dexterity"]);
    }

    #[test]
    fn same_stat_twice_is_one_row() {
        let d = draft_from_item(&item_with("Rare", "Gloves", &["+62 to maximum Life", "+22 to Strength", "+38 to maximum Life"]), Mode::Exact);
        let r: Vec<_> = d.rows.iter().map(|r| (r.text.as_str(), r.min, r.tag.as_str(), r.enabled)).collect();
        assert_eq!(r, [("+100 to maximum Life", Some(100.0), "sum", true), ("+22 to Strength", Some(22.0), "explicit", true)]);
        let d = draft_from_item(&item_with("Rare", "Gloves", &["Adds 5 to 10 Fire damage to Attacks", "Adds 1 to 4 Fire damage to Attacks"]), Mode::Exact);
        assert_eq!((d.rows.len(), d.rows[0].text.as_str(), d.rows[0].min), (1, "Adds 6 to 14 Fire damage to Attacks", Some(10.0)));
    }

    /// Tìm thật, mỗi món 1 search + 1 fetch: `cargo test -p poe2-overlay live_gear_has_listings -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_gear_has_listings() {
        let limiter = Mutex::new(Limiter::default());
        for (class, line) in [
            ("Gloves", "+100 to Accuracy Rating"),
            ("Gloves", "8% increased Attack Speed"),
            ("Bows", "20% increased Critical Hit Chance"),
            ("Bows", "+100 to Accuracy Rating"),
            ("Bows", "20% reduced Attribute Requirements"),
        ] {
            let d = draft_from_item(&item_with("Rare", class, &[line]), Mode::Wide);
            let r = search_blocking(QueryDraft { use_type: false, ..d }, Mode::Wide, String::new(), &limiter, false).unwrap();
            println!("{class}: {line} -> {} tin", r.total);
            assert!(r.total > 0, "{class}: {line}");
            std::thread::sleep(Duration::from_secs(5));
        }
    }

    /// Lỗi người dùng báo 30/12: 4 dòng + 3 mã "more Spell Damage" + Energy Shield, chợ trả 400 "Query is too complex".
    const FOCUS: &str = "Item Class: Foci\nRarity: Rare\nGolem Song\nLeyline Focus\n--------\nEnergy Shield: 155 (augmented)\n--------\nRequires: Level 70, 99 (unmet) Int\n--------\nSockets: S \n--------\nItem Level: 80\n--------\n{ Prefix Modifier \"Indomitable\" (Tier: 2) — Energy Shield }\n90(80-91)% increased Energy Shield\n{ Prefix Modifier \"Celestial\" (Tier: 3) — Mana, Energy Shield }\n29(27-32)% increased Energy Shield\n+22(21-26) to maximum Mana\n{ Prefix Modifier \"Occultist's\" (Tier: 1) }\n21(20-21)% more Spell Damage\n{ Suffix Modifier \"of the Philosopher\" (Tier: 4) — Attribute }\n+21(21-24) to Intelligence\n{ Suffix Modifier \"of the Polar Bear\" (Tier: 3) — Elemental, Cold, Resistance }\n+31(31-35)% to Cold Resistance\n";

    #[test]
    fn query_stays_under_guest_limit() {
        let d = draft_for_text(FOCUS, Mode::Wide).unwrap();
        assert_eq!(d.rows.iter().filter(|r| r.enabled).count(), 5, "không phải bỏ dòng nào");
        let b = query_from_draft(&d);
        assert!(complexity(&b) <= GUEST_COMPLEXITY, "{b}");
        let g = b["query"]["stats"].as_array().unwrap();
        assert_eq!((g.len(), &g[0]["type"], &g[0]["value"], g[0]["filters"].as_array().unwrap().len()), (1, &json!("count"), &json!({ "min": 4 }), 6));
        // Tick thêm dòng: vẫn tìm đủ mọi dòng, chỉ bỏ lọc loại đồ vì đã có tên base.
        let ilvl = QueryDraft { ilvl: MiscFilter { on: true, min: Some(80.0), max: None }, ..d };
        assert_eq!(query_from_draft(&ilvl).pointer("/query/filters/type_filters/filters/category"), None);
    }

    /// Các lượt đã hỏi chợ thật: (dòng bắt buộc, mã trong nhóm "ít nhất N", lọc phòng thủ, loại đồ + item level, chợ nhận).
    #[test]
    fn complexity_matches_measured() {
        for (and, count, equip, ty, ok) in [
            (3, 3, 1, 1, false), (3, 2, 1, 1, true), (4, 0, 1, 1, true), (1, 3, 1, 1, true), (0, 6, 1, 1, true), (0, 7, 1, 1, false), (0, 7, 0, 1, true),
            (0, 8, 1, 1, false), (7, 0, 1, 1, true), (8, 0, 1, 1, false), (8, 0, 0, 1, true), (9, 0, 1, 1, false), (4, 2, 1, 1, false), (5, 2, 1, 1, false),
            (7, 0, 1, 2, false), (8, 0, 1, 0, true),
        ] {
            let list = |n: usize| vec![json!({}); n];
            let mut stats = Vec::new();
            if and > 0 { stats.push(json!({ "type": "and", "filters": list(and) })); }
            if count > 0 { stats.push(json!({ "type": "count", "filters": list(count) })); }
            let mut t = json!({ "rarity": {} });
            for k in ["category", "ilvl"].iter().take(ty) { t[*k] = json!({}); }
            let mut e = json!({});
            if equip > 0 { e["es"] = json!({}); }
            let b = json!({ "query": { "stats": stats, "filters": { "type_filters": { "filters": t }, "equipment_filters": { "filters": e }, "trade_filters": { "filters": { "collapse": {} } } } } });
            assert_eq!(complexity(&b) <= GUEST_COMPLEXITY, ok, "{and} {count} {equip} {ty}");
        }
    }

    #[test]
    fn too_many_lines_are_unticked() {
        let lines = ["+50 to Accuracy Rating", "8% increased Attack Speed", "+20 to Strength", "+20 to Dexterity", "+20 to Intelligence", "+40 to maximum Mana", "10% increased Rarity of Items found", "Adds 5 to 10 Fire damage to Attacks", "Adds 5 to 10 Cold damage to Attacks", "+3 Life gained per Enemy Killed"];
        let d = draft_from_item(&item_with("Rare", "Gloves", &lines), Mode::Wide);
        assert!(complexity(&query_from_draft(&d)) <= GUEST_COMPLEXITY);
        assert!(d.rows.iter().filter(|r| r.enabled).count() >= 7);
        assert!(d.rows.iter().any(|r| r.note.as_deref().is_some_and(|n| n.starts_with("chợ giới hạn"))));
    }

    const SPEAR: &str = "Item Class: Spears\nRarity: Normal\nExceptional Orichalcum Spear\n--------\nPhysical Damage: 46-62\nCritical Hit Chance: 5.00%\nAttacks per Second: 1.60\n--------\nRequires: Level 67, 98 (augmented) Str, 250 (augmented) Dex\n--------\nSockets: S S \n--------\nItem Level: 80\n--------\nGrants Skill: Spear Throw\n";

    #[test]
    fn extra_sockets_are_searched() {
        for mode in [Mode::Exact, Mode::Wide, Mode::BaseOnly] {
            let d = draft_for_text(SPEAR, mode).unwrap();
            let r = row(&d, "equip.rune_sockets");
            assert_eq!((r.text.as_str(), r.min, r.enabled), ("Sockets 2", Some(2.0), true));
            let q = query_from_draft(&d);
            assert_eq!(q["query"]["type"], "Orichalcum Spear");
            assert_eq!(q["query"]["filters"]["equipment_filters"]["filters"], json!({ "rune_sockets": { "min": 2.0 } }));
        }
        // Đủ mức thường: có dòng để tự tick, không tick sẵn. Không có socket: không có dòng.
        let one = draft_for_text(&SPEAR.replace("S S", "S"), Mode::Wide).unwrap();
        assert!(!row(&one, "equip.rune_sockets").enabled);
        let chest = ParsedItem { sockets: Some("S S".into()), ..rare_chest() };
        assert!(!row(&draft_from_item(&chest, Mode::Wide), "equip.rune_sockets").enabled);
        let chest = ParsedItem { sockets: Some("S S S".into()), ..rare_chest() };
        assert!(row(&draft_from_item(&chest, Mode::Wide), "equip.rune_sockets").enabled);
        assert!(draft_from_item(&rare_chest(), Mode::Wide).rows.iter().all(|r| r.tag != "socket"));
    }

    /// Tìm thật cây thương trên, có và không lọc socket: `cargo test -p poe2-overlay --lib live_sockets -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_sockets() {
        let limiter = Mutex::new(Limiter::default());
        let two = draft_for_text(SPEAR, Mode::Wide).unwrap();
        let mut any = two.clone();
        any.rows.iter_mut().for_each(|r| r.enabled = false);
        let run = |d| {
            let r = search_blocking(d, Mode::Wide, String::new(), &limiter, false).unwrap();
            println!("{} tin, rẻ nhất {:?}, giữa {:?}", r.total, r.cheapest, r.median);
            r.total
        };
        let n = run(two);
        std::thread::sleep(Duration::from_secs(5));
        assert!(n > 0 && n < run(any));
    }

    /// Tìm thật món trên: `cargo test -p poe2-overlay --lib live_focus -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_focus() {
        let r = search_blocking(draft_for_text(FOCUS, Mode::Wide).unwrap(), Mode::Wide, String::new(), &Mutex::new(Limiter::default()), false).unwrap();
        println!("{} tin, rẻ nhất {:?}", r.total, r.cheapest);
        assert!(r.total > 0);
    }

    /// Tìm thật theo DPS, phòng thủ và dòng roll của Unique: `cargo test -p poe2-overlay --lib live_equip_search -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_equip_search() {
        let limiter = Mutex::new(Limiter::default());
        let mace = weapon(12, false, &[("Physical Damage", "159-236 (augmented)"), ("Attacks per Second", "1.10")], &["90% increased Physical Damage"]);
        let boots = ParsedItem { quality: Some(5), properties: vec![("Armour".into(), "132 (augmented)".into())], ..item_with("Rare", "Boots", &["40% increased Armour", "25% increased Movement Speed"]) };
        let unique = "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nItem Level: 80\n--------\n{ Unique Modifier }\n+50(40-60) to maximum Life\n";
        for (name, d) in [("mace", draft_from_item(&mace, Mode::Wide)), ("boots", draft_from_item(&boots, Mode::Wide)), ("unique", draft_for_text(unique, Mode::Wide).unwrap())] {
            let on: Vec<_> = d.rows.iter().filter(|r| r.enabled).map(|r| format!("{} >= {:?}", r.text, r.min)).collect();
            let use_type = d.name.is_some();
            let r = search_blocking(QueryDraft { use_type, ..d }, Mode::Wide, String::new(), &limiter, false).unwrap();
            println!("{name}: {on:?} -> {} tin, tin đầu {:?}", r.total, r.listings.first().map(|l| &l.equip));
            assert!(r.total > 0, "{name}");
            std::thread::sleep(Duration::from_secs(5));
        }
    }

    fn blank_row(id: &str) -> FilterRow {
        FilterRow { key: "k".into(), text: "t".into(), id: id.into(), option: None, value: None, min: None, max: None, enabled: false, tag: "explicit".into(), note: None }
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
    fn empty_slot_rows() {
        let text = |rarity: &str, class: &str, mods: &str| format!("Item Class: {class}\nRarity: {rarity}\nDoom Loop\nGold Ring\n--------\nItem Level: 80\n--------\n{mods}");
        let rows = |t: String| -> Vec<(String, Option<f64>, bool)> {
            draft_for_text(&t, Mode::Wide).unwrap().rows.into_iter().filter(|r| r.tag == "empty").map(|r| (r.text, r.min, r.enabled)).collect()
        };
        const P: &str = "{ Prefix Modifier \"Healthy\" (Tier: 3) }\n+50(40-59) to maximum Life\n";
        const S: &str = "{ Desecrated Suffix Modifier \"of X\" (Tier: 2) }\n+20(15-25)% to Cold Resistance\n";
        assert_eq!(rows(text("Rare", "Rings", &format!("{P}{S}"))), [("2 Empty Prefix".to_owned(), Some(2.0), false), ("2 Empty Suffix".into(), Some(2.0), false)]);
        assert_eq!(rows(text("Magic", "Rings", P)), [("1 Empty Suffix".to_owned(), Some(1.0), false)]);
        assert_eq!(rows(text("Rare", "Jewels", P)).len(), 2);
        // Không biết P/S, hoặc base đổi số mod tối đa: không đoán.
        assert!(rows(text("Rare", "Rings", "+50 to maximum Life\n")).is_empty());
        assert!(rows(text("Rare", "Rings", &format!("{{ Implicit Modifier }}\n+1 Prefix Modifier allowed (implicit)\n--------\n{P}"))).is_empty());
        assert!(rows(text("Unique", "Rings", P)).is_empty());
        for id in [EMPTY_PREFIX, EMPTY_SUFFIX] {
            assert!(stat_text(id).is_some(), "chợ không còn bộ lọc {id}");
        }
    }

    #[test]
    fn default_off_by_source() {
        let mut it = item_with("Rare", "Body Armours", &["+92 to maximum Life"]);
        it.implicits = vec!["+50 to Armour".into()];
        it.enchants = vec!["Allocates Abasement".into()];
        it.runes = vec!["+10% to Fire Resistance".into()];
        let d = draft_from_item(&it, Mode::Exact);
        let by_tag = |t: &str| d.rows.iter().find(|r| r.tag == t).unwrap();
        assert!(!by_tag("implicit").enabled);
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
                "extended": {"ar": 151, "es": 0, "pdps": 180.96},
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
        assert_eq!(l[0].equip, [("Physical DPS".to_owned(), 181.0), ("Armour".to_owned(), 151.0)]);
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
        assert_eq!(d.rarity.as_deref(), Some("normal"));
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
