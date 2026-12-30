// SPDX-License-Identifier: GPL-3.0-or-later
//! Phần VPoe2 thêm vào filter NeverSink (spec 30): món từ N Ex trở lên mà NeverSink ẩn hoặc làm quá mờ.
//! Thuần, không I/O. Cách làm: đọc các khối của filter, hỏi "món này rơi vào khối nào", chỉ thêm khi khối đó
//! ẩn hoặc nổi kém hơn mức giá đáng được. Nhờ vậy phần đẹp sẵn của NeverSink giữ nguyên.
//! Hai luật ẩn thêm ở endgame: base trắng dưới ngưỡng và Uncut Skill Gem level thấp.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Từ mức này (× ngưỡng) thì dùng kiểu nổi nhất.
const TOP: f64 = 20.0;
/// Map tier thấp và cao: filter tự chặt dần có thể ẩn món ở một nơi mà hiện ở nơi kia, lấy nơi chìm hơn.
const AREAS: [u32; 2] = [70, 80];
const MARK: &str = "# [VPoe2]";
pub const SKILL_GEM: &str = "Uncut Skill Gem";
/// Khối base trắng đầu tiên của NeverSink (tên phần sau đổi theo bản). Đồ hiếm lạ, đồ thừa socket/quality và base để chance nằm trước nó.
const WHITE_AT: &str = "$type->endgame->normalcraft->";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Unique,
    Currency,
    /// Base trắng (Normal), có thể kèm ilvl tối thiểu.
    Base,
    /// Base người dùng tự thêm hoặc base của build: Normal và Magic.
    Keep,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Valued {
    pub kind: Kind,
    /// Tên base đúng như trong filter (`BaseType`).
    pub base: String,
    /// Tên hiện cho người xem, vd tên unique.
    pub label: String,
    pub ex: Option<f64>,
    pub ilvl: u32,
    /// Unique: base này còn unique rẻ hơn ngưỡng, nhặt lên mới biết.
    pub mixed: bool,
}

// ---------- đọc filter ----------

#[derive(Debug, Default)]
struct Block<'a> {
    show: bool,
    cont: bool,
    /// Tên kiểu NeverSink ghi ở dòng `Show`/`Hide`, vd `uniques_a`; giống nhau ở mọi style.
    tag: &'a str,
    conds: Vec<(&'a str, &'a str, Vec<&'a str>)>,
    /// Các dòng màu, âm thanh, icon.
    look: Vec<&'a str>,
}

/// `>= 5` → (">=", ["5"]); `== "A B" "C"` → ("==", ["A B", "C"]); không có toán tử → "=".
fn operands(rest: &str) -> (&str, Vec<&str>) {
    let n = rest.bytes().take_while(|b| b"<>=!".contains(b)).count();
    let (op, mut s) = rest.split_at(n);
    let mut out = Vec::new();
    loop {
        s = s.trim_start();
        if let Some(q) = s.strip_prefix('"') {
            let Some(end) = q.find('"') else { break };
            out.push(&q[..end]);
            s = &q[end + 1..];
        } else if s.is_empty() || s.starts_with('#') {
            break;
        } else {
            let end = s.find(char::is_whitespace).unwrap_or(s.len());
            out.push(&s[..end]);
            s = &s[end..];
        }
    }
    (if op.is_empty() { "=" } else { op }, out)
}

fn blocks(src: &str) -> Vec<Block<'_>> {
    let mut out: Vec<Block> = Vec::new();
    for line in src.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        if key == "Show" || key == "Hide" {
            let tag = rest.split_whitespace().find_map(|w| w.strip_prefix('!')).unwrap_or("");
            out.push(Block { show: key == "Show", tag, ..Default::default() });
            continue;
        }
        let Some(b) = out.last_mut() else { continue };
        match key {
            "Continue" => b.cont = true,
            _ if ["Set", "Play", "Custom", "Minimap", "DisableDropSound"].iter().any(|k| key.starts_with(k)) => b.look.push(line),
            _ => {
                let (op, v) = operands(rest.trim());
                b.conds.push((key, op, v));
            }
        }
    }
    out
}

/// Tên base có mặt trong filter: game báo lỗi cả file nếu gặp `BaseType` lạ, nên chỉ ghi tên thuộc danh sách này.
fn known_bases<'a>(bs: &[Block<'a>]) -> HashSet<&'a str> {
    bs.iter().flat_map(|b| &b.conds).filter(|c| c.0 == "BaseType").flat_map(|c| c.2.iter().copied()).collect()
}

/// "Uncut Spirit Gem (Level 15)" → ("Uncut Spirit Gem", 15).
pub fn gem_level(name: &str) -> Option<(&str, u32)> {
    let (base, rest) = name.split_once(" (Level ")?;
    base.starts_with("Uncut ").then_some(())?;
    Some((base, rest.strip_suffix(')')?.parse().ok()?))
}

fn cmp(op: &str, have: u32, want: &str) -> bool {
    let Ok(w) = want.parse::<u32>() else { return false };
    match op {
        ">=" => have >= w,
        "<=" => have <= w,
        ">" => have > w,
        "<" => have < w,
        _ => have == w,
    }
}

/// Một món đem hỏi filter.
pub struct Probe<'a> {
    pub base: &'a str,
    /// None = không biết Class.
    pub class: Option<&'a str>,
    pub rarity: &'a str,
    pub ilvl: u32,
    pub area: u32,
    pub gem: u32,
    pub stack: u32,
    pub waystone: u32,
    pub size: (u32, u32),
    /// Có Armour, Evasion, Energy Shield.
    pub defence: [u32; 3],
}

/// Mọi điều kiện của khối có đúng với món không.
fn holds(b: &Block, p: &Probe) -> bool {
    let named = b.conds.iter().any(|c| c.0 == "BaseType");
    b.conds.iter().all(|(k, op, vals)| {
        let first = vals.first().copied().unwrap_or("");
        match *k {
            "BaseType" if *op == "==" => vals.contains(&p.base),
            "BaseType" => vals.iter().any(|x| p.base.contains(x)),
            "Rarity" => vals.contains(&p.rarity),
            "ItemLevel" => cmp(op, p.ilvl, first),
            "AreaLevel" => cmp(op, p.area, first),
            "GemLevel" => cmp(op, p.gem, first),
            "StackSize" => cmp(op, p.stack, first),
            "WaystoneTier" => cmp(op, p.waystone, first),
            "Width" => cmp(op, p.size.0, first),
            "Height" => cmp(op, p.size.1, first),
            "BaseArmour" => cmp(op, p.defence[0], first),
            "BaseEvasion" => cmp(op, p.defence[1], first),
            "BaseEnergyShield" => cmp(op, p.defence[2], first),
            "Class" => match p.class {
                Some(c) if *op == "==" => vals.contains(&c),
                Some(c) => vals.iter().any(|x| c.contains(x)),
                // Khối chỉ nêu Class: là lớp ẩn/hiện chung cho mọi trang bị; khối có nêu base thì Class đi kèm.
                // (Khối ngoại lệ theo Class như "Rings" cho Unique cũng rơi vào đây nhưng không ẩn gì.)
                None => named || vals.len() > 10,
            },
            // Không biết DropLevel của món mẫu: coi là hợp để `look_at` nhận ra và bỏ món.
            "DropLevel" if p.class.is_some() => true,
            "Mirrored" | "Corrupted" | "Identified" | "TwiceCorrupted" | "AnyEnchantment" | "IsVaalUnique" | "HasVaalUniqueMod"
            | "AlwaysShow" => first == "False",
            "HasExplicitMod" => false,
            // Sockets, Quality, UnidentifiedItemTier…: món thường, giá trị 0.
            _ => cmp(op, 0, first),
        }
    })
}

/// Khối đầu tiên bắt món ở `area` (bỏ khối `Continue`); None = không khối nào nêu đích danh.
fn caught<'a, 'b>(bs: &'b [Block<'a>], v: &Valued, rarity: &str, area: u32) -> Option<&'b Block<'a>> {
    let gem = gem_level(&v.base).map_or(0, |(_, l)| l);
    // Món không phải trang bị: không biết Class nên chỉ tin khối có nêu tên base.
    let gear = v.kind != Kind::Currency;
    // Cỡ ô, giáp và waystone để 0: món định giá không cần tới.
    let p = Probe { base: &v.base, class: None, rarity, ilvl: v.ilvl.max(65), area, gem, stack: 1, waystone: 0, size: (0, 0), defence: [0; 3] };
    bs.iter().filter(|b| !b.cont).find(|b| (gear || b.conds.iter().any(|c| c.0 == "BaseType")) && holds(b, &p))
}

/// Filter đã đọc, để hỏi nhiều món.
pub struct Filter<'a>(Vec<Block<'a>>);

impl<'a> Filter<'a> {
    pub fn read(src: &'a str) -> Self {
        Filter(blocks(src))
    }

    /// (hiện hay ẩn, các dòng màu theo thứ tự áp: dòng sau đè dòng trước). Khối `Continue` cộng dồn như trong game.
    /// None = gặp điều kiện DropLevel nên không chắc.
    pub fn look_at(&self, p: &Probe) -> Option<(bool, Vec<&'a str>)> {
        let mut look = Vec::new();
        for b in self.0.iter().filter(|b| holds(b, p)) {
            if b.conds.iter().any(|c| c.0 == "DropLevel") {
                return None;
            }
            look.extend_from_slice(&b.look);
            if !b.cont {
                return Some((b.show, look));
            }
        }
        Some((true, look))
    }
}

/// Mức nổi theo tên kiểu (cỡ chữ không dùng được: style MYTHIC để gần hết ở 45). 0 = ẩn hoặc chìm, 1 = rõ, 2 = nổi nhất.
fn loud(b: Option<&Block>) -> u8 {
    // Không khối nào nêu tên: NeverSink có khối "món lạ" luôn hiện rất nổi.
    let Some(b) = b else { return 2 };
    if !b.show {
        return 0;
    }
    match b.tag {
        "apex_stier" | "uniques_a" | "uniques_exceptional" | "currency_a" | "fragments_a" | "itemproperty_aecocraft"
        | "itemproperty_achancing" | "exotics_artifacthigh" | "utility_unknownitem" => 2,
        "uniques_b" | "uniques_x" | "uniques_xbossdrop" | "currency_b" | "currency_c" | "fragments_b" | "fragments_c" | "typebased_gems1"
        | "typebased_gems2" | "itemproperty_becocraft" | "exotics_btier" | "exotics_ctier" => 1,
        _ => 0,
    }
}

// ---------- viết phần thêm ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// Món đã thêm vì NeverSink ẩn hẳn.
    pub hidden: Vec<Valued>,
    /// Món đã làm nổi hơn.
    pub raised: Vec<Valued>,
    /// Base không có trong filter gốc nên không dám ghi.
    pub skipped: Vec<String>,
    /// Đã ẩn base trắng ngoài danh sách.
    #[serde(default)]
    pub white_only: bool,
    /// Khối "Magic/Rare chưa nhận dạng, mod tier cao" đã được bật.
    pub high_tier: bool,
}

/// Kiểu của chính file filter đang dùng, để phần thêm trông và kêu giống style người chơi đã chọn.
fn look<'a>(bs: &[Block<'a>], tag: &str) -> Vec<&'a str> {
    bs.iter()
        .find(|b| b.tag == tag && !b.cont && !b.look.is_empty())
        .map(|b| b.look.clone())
        .unwrap_or_else(|| vec!["SetFontSize 45", "SetBorderColor 224 166 61 255"])
}

fn style(kind: Kind, top: bool) -> &'static str {
    match kind {
        Kind::Unique | Kind::Currency if top => "apex_stier",
        Kind::Unique => "uniques_a",
        Kind::Currency => "currency_b",
        Kind::Base => "itemproperty_aecocraft",
        Kind::Keep => "itemproperty_becocraft",
    }
}

const GEAR: &str = r#""Body Armours" "Boots" "Bows" "Bucklers" "Crest Shields" "Crossbows" "Daggers" "Foci" "Gloves" "Helmets" "One Hand Maces" "One Hand Swords" "Quarterstaves" "Quivers" "Sceptres" "Spears" "Staves" "Talismans" "Targes" "Tower Shields" "Traps" "Two Hand Maces" "Two Hand Swords" "Wands""#;
const WHITE_HIDE: &str = "Hide # [VPoe2] white bases not in the list above";
const GEM_HIDE: &str = "Hide # [VPoe2] low level skill gems";
const JEWELLERY: &str = r#""Amulets" "Belts" "Rings""#;

fn block(out: &mut String, bs: &[Block], tag: &str, conds: &[String]) {
    out.push_str(&format!("Show {MARK} !{tag}\n"));
    for l in conds.iter().map(String::as_str).chain(look(bs, tag)) {
        out.push('\t');
        out.push_str(l);
        out.push('\n');
    }
    out.push('\n');
}

#[derive(Debug, Clone, Default)]
pub struct Rules {
    pub min_ex: f64,
    /// Hiện Magic/Rare chưa nhận dạng có mod tier cao.
    pub high_tier: bool,
    /// Ẩn mọi trang bị trắng ở endgame trừ base trong danh sách.
    pub white_only: bool,
    /// Ẩn Uncut Skill Gem dưới level này ở endgame; 0 = không ẩn.
    pub skill_gem_min: u32,
}
impl From<&crate::config::FilterExtra> for Rules {
    fn from(e: &crate::config::FilterExtra) -> Self {
        Rules { min_ex: e.min_ex, high_tier: e.high_tier, white_only: e.base, skill_gem_min: e.skill_gem_min }
    }
}

/// Vị trí đầu dòng của khối `Show`/`Hide` đầu tiên có `tag` (rỗng = khối đầu tiên).
fn block_at(src: &str, tag: &str) -> Option<usize> {
    let mut at = 0;
    src.split_inclusive('\n').find_map(|l| {
        let here = at;
        at += l.len();
        ((l.starts_with("Show") || l.starts_with("Hide")) && l.contains(tag)).then_some(here)
    })
}

/// Chèn phần của VPoe2 lên trước khối đầu tiên của `src`.
pub fn inject(src: &str, items: &[Valued], rules: &Rules) -> (String, Report) {
    let min_ex = rules.min_ex;
    let nl = if src.contains("\r\n") { "\r\n" } else { "\n" };
    let bs = blocks(src);
    let known = known_bases(&bs);
    // Đã có luật ẩn của lần chèn trước thì thôi.
    let white_at = if rules.white_only && !src.contains(WHITE_HIDE) { block_at(src, WHITE_AT) } else { None };
    let mut rep = Report { white_only: rules.white_only && src.contains(WHITE_AT), ..Default::default() };
    // (loại, chưa phải nhóm đắt nhất, ilvl, gem level) → base
    let mut groups: BTreeMap<(Kind, bool, u32, u32), Vec<&str>> = BTreeMap::new();
    for v in items {
        let (base, gem) = gem_level(&v.base).map_or((v.base.as_str(), 0), |(b, l)| (b, l));
        if !known.contains(base) {
            rep.skipped.push(v.base.clone());
            continue;
        }
        // Base tự chọn áp cho cả Normal và Magic: lấy loại đang chìm hơn.
        let rarities: &[&str] = match v.kind {
            Kind::Unique => &["Unique"],
            Kind::Keep => &["Normal", "Magic"],
            Kind::Currency | Kind::Base => &["Normal"],
        };
        let Some(hit) = rarities.iter().flat_map(|r| AREAS.map(|a| caught(&bs, v, r, a))).min_by_key(|b| (loud(*b), b.is_none_or(|b| b.show))) else { continue };
        let top = v.ex.is_some_and(|x| x >= min_ex * TOP) && !v.mixed && v.kind != Kind::Keep;
        let fine = loud(hit) >= if top { 2 } else { 1 };
        // Base trắng NeverSink đã hiện rõ vẫn phải ghi: luật ẩn bên dưới đứng trước khối của NeverSink.
        if fine && !(white_at.is_some() && matches!(v.kind, Kind::Base | Kind::Keep)) {
            continue;
        }
        if !fine {
            if hit.is_some_and(|b| !b.show) { &mut rep.hidden } else { &mut rep.raised }.push(v.clone());
        }
        let names = groups.entry((v.kind, !top, v.ilvl, gem)).or_default();
        if !names.contains(&base) {
            names.push(base);
        }
    }

    let mut add = String::new();
    if rules.skill_gem_min > 1 && !src.contains(GEM_HIDE) {
        add += &format!("{GEM_HIDE}\n\tBaseType \"{SKILL_GEM}\"\n\tGemLevel <= {}\n\tAreaLevel >= 65\n\tSetFontSize 18\n\n", rules.skill_gem_min - 1);
    }
    for ((kind, not_top, ilvl, gem), mut names) in groups {
        names.sort_unstable();
        // Tên thật của gem là "Uncut Skill Gem (Level 17)": so đúng y (`==`) thì không bao giờ khớp, NeverSink cũng so một phần tên.
        let op = if gem > 0 { "" } else { "== " };
        let mut c = vec![format!("BaseType {op}\"{}\"", names.join("\" \""))];
        match kind {
            Kind::Unique => c.insert(0, "Rarity Unique".into()),
            Kind::Base => c.splice(0..0, ["Corrupted False".to_owned(), "Rarity Normal".into()]).for_each(drop),
            Kind::Keep => c.splice(0..0, ["Corrupted False".to_owned(), "Rarity Normal Magic".into()]).for_each(drop),
            Kind::Currency => {}
        }
        if ilvl > 0 {
            c.push(format!("ItemLevel >= {ilvl}"));
        }
        if gem > 0 {
            c.push(format!("GemLevel {gem}"));
        }
        block(&mut add, &bs, style(kind, !not_top), &c);
    }
    if rules.high_tier && !shows_high_tier(&bs) {
        rep.high_tier = true;
        for (tier, class) in [(5, GEAR), (4, JEWELLERY)] {
            let c = [
                format!("UnidentifiedItemTier >= {tier}"), "Rarity Magic Rare".into(), format!("Class == {class}"), "AreaLevel >= 65".into(),
            ];
            block(&mut add, &bs, "exotics_ctier", &c);
        }
    }
    if add.is_empty() && white_at.is_none() {
        return (src.to_owned(), rep);
    }
    let at = block_at(src, "").unwrap_or(src.len());
    let white_at = white_at.unwrap_or(at);
    let hide = if white_at > at {
        format!("{WHITE_HIDE}\n\tRarity Normal\n\tClass == {GEAR} {JEWELLERY}\n\tAreaLevel >= 65\n\tSetFontSize 18\n\n").replace('\n', nl)
    } else {
        String::new()
    };
    let head = format!(
        "{MARK} Added by VPoe2: items worth {min_ex} Exalted or more that the rules below hide or make small, and a few extra Hide rules.\n\
         {MARK} Prices: poe.ninja and the official trade site. Everything without this mark is NeverSink's filter, unchanged.\n\n"
    );
    let add = format!("{head}{add}{MARK} End\n\n").replace('\n', nl);
    (format!("{}{add}{}{hide}{}", &src[..at], &src[at..white_at], &src[white_at..]), rep)
}

/// Filter gốc có đang hiện Magic/Rare mod tier cao của mọi loại đồ không (mức lọc 6 thì ẩn).
fn shows_high_tier(bs: &[Block]) -> bool {
    ["Magic", "Rare"].iter().all(|r| {
        bs.iter()
            .filter(|b| !b.cont)
            .find(|b| {
                b.conds.iter().all(|(k, op, vals)| match *k {
                    "BaseType" => false,
                    "Rarity" => vals.contains(r),
                    "Class" => vals.contains(&"Two Hand Maces"),
                    "UnidentifiedItemTier" => cmp(op, 5, vals.first().unwrap_or(&"")),
                    "AreaLevel" | "ItemLevel" => cmp(op, 80, vals.first().unwrap_or(&"")),
                    "Mirrored" | "Corrupted" | "Identified" | "TwiceCorrupted" | "AnyEnchantment" | "AlwaysShow" => vals == &["False"],
                    "HasExplicitMod" => false,
                    _ => cmp(op, 0, vals.first().unwrap_or(&"")),
                })
            })
            .is_some_and(|b| b.show)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "# header\n\nShow # deco !gear_unstyled\n\tRarity Normal\n\tSetFontSize 45\n\tContinue\n\n\
Show # gem20 !apex_stier\n\tGemLevel >= 20\n\tBaseType \"Uncut Spirit Gem\"\n\tSetFontSize 45\n\tPlayAlertSound 6 300\n\n\
Hide # gems !typebased_gems2\n\tBaseType \"Uncut Spirit Gem\"\n\tSetFontSize 45\n\n\
Show # t1 !uniques_a\n\tRarity Unique\n\tBaseType == \"Heavy Belt\"\n\tSetFontSize 45\n\tCustomAlertSound \"3uniques.mp3\" 300\n\n\
Hide # t3 !uniques_b\n\tRarity Unique\n\tBaseType == \"Leather Vest\" \"Fur Plate\"\n\tSetFontSize 45\n\n\
Show # eco !gear_unstyled\n\tCorrupted False\n\tItemLevel >= 82\n\tRarity Normal\n\tBaseType == \"Ancestral Tiara\" \"Heavy Belt\"\n\tSetFontSize 45\n\n\
Hide # rune !currency_supply2\n\tClass == \"Augment\"\n\tBaseType == \"Iron Rune\"\n\tSetFontSize 38\n\n\
Hide # layer\n\tRarity Normal Magic Rare\n\tClass == \"A\" \"B\" \"C\" \"D\" \"E\" \"F\" \"G\" \"H\" \"I\" \"J\" \"Two Hand Maces\"\n\tAreaLevel >= 65\n";

    fn v(kind: Kind, base: &str, ex: f64, ilvl: u32) -> Valued {
        Valued { kind, base: base.into(), label: base.into(), ex: Some(ex), ilvl, mixed: false }
    }

    fn only(min_ex: f64) -> Rules {
        Rules { min_ex, ..Default::default() }
    }
    fn high(min_ex: f64) -> Rules {
        Rules { high_tier: true, ..only(min_ex) }
    }

    #[test]
    fn hides_cheap_white_bases_and_low_gems() {
        let src = SRC.replace("Show # eco !gear_unstyled", "Show # $type->endgame->normalcraft->economy $tier->t1 !itemproperty_aecocraft");
        let rules = Rules { white_only: true, skill_gem_min: 19, ..only(5.0) };
        let (out, rep) = inject(&src, &[v(Kind::Base, "Ancestral Tiara", 60.0, 82)], &rules);
        // Heavy Belt không có trong danh sách: luật ẩn đứng trước khối economy của NeverSink, sau khối Show của Tiara.
        let at = |s: &str| out.find(s).unwrap_or_else(|| panic!("thiếu {s}"));
        assert!(at("Rarity Normal\n\tBaseType == \"Ancestral Tiara\"\n\tItemLevel >= 82") < at(WHITE_HIDE) && at(WHITE_HIDE) < at(WHITE_AT));
        // Khối đứng trước (unique) không bị chặn, và luật ẩn chỉ đụng đồ trắng ở endgame.
        assert!(at("!uniques_a") < at(WHITE_HIDE));
        assert!(out.contains("Rarity Normal\n\tClass == \"Body Armours\"") && out.contains("\"Rings\"\n\tAreaLevel >= 65"));
        assert!(out.contains("BaseType \"Uncut Skill Gem\"\n\tGemLevel <= 18\n\tAreaLevel >= 65"));
        assert!(at(GEM_HIDE) < at("Show # [VPoe2]"));
        assert!(rep.white_only && rep.hidden.is_empty() && rep.raised.is_empty(), "NeverSink đã hiện rõ: {rep:?}");
        // Tắt cả hai thì giữ nguyên file.
        assert_eq!(inject(&src, &[v(Kind::Base, "Ancestral Tiara", 60.0, 82)], &only(5.0)).0, src);
    }

    /// Gem rơi ra có tên kèm level: hỏi filter bằng đúng tên đó.
    #[test]
    fn low_gems_are_hidden_by_their_real_name() {
        let src = "Show # gem18 !typebased_gems2\n\tGemLevel 18\n\tBaseType \"Uncut Skill Gem\"\n\nShow # gem19 !typebased_gems1\n\tGemLevel 19\n\tBaseType \"Uncut Skill Gem\"\n";
        let (out, _) = inject(src, &[], &Rules { skill_gem_min: 19, ..only(5.0) });
        let shown = |gem: u32, area| {
            let base = format!("{SKILL_GEM} (Level {gem})");
            let p = Probe { base: &base, class: Some("Uncut Skill Gems"), rarity: "Normal", ilvl: area, area, gem, stack: 1, waystone: 0, size: (1, 1), defence: [0; 3] };
            Filter::read(&out).look_at(&p).unwrap().0
        };
        assert_eq!([17, 18, 19].map(|g| shown(g, 79)), [false, false, true]);
        assert!(shown(18, 60), "Campaign vẫn hiện");
    }

    #[test]
    fn adds_only_what_is_hidden_or_small() {
        let items = [
            v(Kind::Unique, "Leather Vest", 957.0, 0),
            v(Kind::Unique, "Fur Plate", 22.0, 0),
            v(Kind::Unique, "Heavy Belt", 100_000.0, 0),
            v(Kind::Base, "Ancestral Tiara", 60.0, 82),
            v(Kind::Currency, "Iron Rune", 18.0, 0),
            v(Kind::Currency, "Uncut Spirit Gem (Level 20)", 800.0, 0),
            v(Kind::Currency, "Uncut Spirit Gem (Level 15)", 53.0, 0),
            v(Kind::Unique, "Maji Platemail", 8000.0, 0),
        ];
        let (out, rep) = inject(SRC, &items, &high(5.0));
        let names = |l: &[Valued]| l.iter().map(|x| x.base.clone()).collect::<Vec<_>>();
        assert_eq!(names(&rep.hidden), ["Leather Vest", "Fur Plate", "Iron Rune", "Uncut Spirit Gem (Level 15)"]);
        assert_eq!(names(&rep.raised), ["Ancestral Tiara"]);
        assert_eq!(rep.skipped, ["Maji Platemail"]);
        assert!(rep.high_tier);
        // Phần gốc còn nguyên, phần thêm nằm trước khối đầu tiên.
        assert!(out.starts_with("# header\n\n# [VPoe2] Added"));
        assert!(out.ends_with(&SRC[SRC.find("Show # deco").unwrap()..]));
        // Kiểu lấy từ chính file: món đắt nhất dùng apex_stier, unique thường dùng uniques_a (kể cả âm thanh riêng).
        assert!(out.contains("!apex_stier\n\tRarity Unique\n\tBaseType == \"Leather Vest\"\n\tSetFontSize 45\n\tPlayAlertSound 6 300\n"));
        assert!(out.contains("BaseType == \"Fur Plate\"\n\tSetFontSize 45\n\tCustomAlertSound \"3uniques.mp3\" 300\n"));
        assert!(out.contains("BaseType \"Uncut Spirit Gem\"\n\tGemLevel 15\n"));
        assert!(!out.contains("Maji Platemail"));
        // Chèn xong thì không còn gì phải thêm.
        let (again, rep2) = inject(&out, &items, &high(5.0));
        assert!(rep2.hidden.is_empty() && rep2.raised.is_empty() && !rep2.high_tier, "{rep2:?}");
        assert_eq!(again, out);
    }

    #[test]
    fn keep_covers_magic_when_only_normal_is_shown() {
        // Heavy Belt trắng đã nổi sẵn, Heavy Belt Magic rơi vào lớp ẩn.
        let src = SRC.replace("eco !gear_unstyled", "eco !itemproperty_achancing");
        let (out, rep) = inject(&src, &[v(Kind::Keep, "Heavy Belt", 0.0, 82)], &only(5.0));
        assert_eq!(rep.hidden.len(), 1);
        assert!(out.contains("Rarity Normal Magic\n\tBaseType == \"Heavy Belt\"\n\tItemLevel >= 82"));
    }

    #[test]
    fn keeps_line_endings() {
        let crlf = SRC.replace('\n', "\r\n");
        let (out, _) = inject(&crlf, &[v(Kind::Unique, "Fur Plate", 22.0, 0)], &only(5.0));
        assert_eq!(out.matches('\n').count(), out.matches("\r\n").count());
    }

    #[test]
    fn every_area_line_counts() {
        let src = "Hide # map\n\tAreaLevel >= 65\n\tAreaLevel <= 74\n\tBaseType == \"Iron Rune\"\n\nShow # top !currency_b\n\tAreaLevel >= 75\n\tBaseType == \"Iron Rune\"\n";
        let bs = blocks(src);
        let x = v(Kind::Currency, "Iron Rune", 9.0, 0);
        assert!(!caught(&bs, &x, "Normal", 70).unwrap().show);
        assert!(caught(&bs, &x, "Normal", 80).unwrap().show);
        assert!(caught(&bs, &x, "Normal", 40).is_none());
        // Chỉ bị ẩn ở map tier thấp cũng phải được giữ lại.
        let rules = Rules { min_ex: 5.0, ..Default::default() };
        assert_eq!(inject(src, &[x], &rules).1.hidden.len(), 1);
    }

    #[test]
    fn mixed_unique_never_uses_top_style() {
        let mut x = v(Kind::Unique, "Leather Vest", 9000.0, 0);
        x.mixed = true;
        let (out, _) = inject(SRC, &[x], &only(5.0));
        assert!(out.contains("[VPoe2] !uniques_a") && !out.contains("[VPoe2] !apex_stier"));
    }

    /// Filter thật: `FILTER_DIR` chứa `0.filter`…`6.filter`. Mọi từ khoá, màu, hình ta dùng phải có trong file gốc.
    #[test]
    #[ignore]
    fn real_filters() {
        let dir = std::path::PathBuf::from(std::env::var("FILTER_DIR").unwrap());
        for n in ["0", "2", "3", "4", "5", "6", "m4", "c2"] {
            let src = std::fs::read_to_string(dir.join(format!("{n}.filter"))).unwrap();
            let items = [
                v(Kind::Unique, "Leather Vest", 957.0, 0),
                v(Kind::Unique, "Knight Armour", 110.0, 0),
                v(Kind::Unique, "Heavy Belt", 1e5, 0),
                v(Kind::Currency, "Divine Orb", 300.0, 0),
                v(Kind::Currency, "Iron Rune", 18.0, 0),
                v(Kind::Currency, "Uncut Spirit Gem (Level 15)", 53.0, 0),
                v(Kind::Base, "Ancestral Tiara", 60.0, 82),
                v(Kind::Keep, "Anvil Maul", 6.0, 75),
            ];
            let (out, rep) = inject(&src, &items, &high(5.0));
            println!("{n}: ẩn {:?} | mờ {:?} | tier cao {}", rep.hidden.iter().map(|x| &x.base).collect::<Vec<_>>(), rep.raised.iter().map(|x| &x.base).collect::<Vec<_>>(), rep.high_tier);
            assert!(rep.skipped.is_empty(), "{:?}", rep.skipped);
            assert!(inject(&out, &items, &high(5.0)).1.hidden.is_empty());
            let words = |s: &str, k: &str| -> HashSet<String> {
                s.lines().map(|l| l.trim().trim_start_matches('#').trim()).filter(|l| l.starts_with(k)).map(str::to_owned).collect()
            };
            for k in ["PlayEffect ", "MinimapIcon ", "PlayAlertSound ", "CustomAlertSound ", "SetTextColor "] {
                let extra: Vec<_> = words(&out, k).difference(&words(&src, k)).cloned().collect();
                assert!(extra.is_empty(), "{extra:?}");
            }
            let strict = Rules { white_only: true, skill_gem_min: 19, ..high(5.0) };
            let (out, rep) = inject(&src, &items, &strict);
            assert!(rep.white_only && out.matches(WHITE_HIDE).count() == 1 && out.matches(GEM_HIDE).count() == 1);
            assert_eq!(inject(&out, &items, &strict).0.matches("Hide # [VPoe2]").count(), 2);
        }
    }
}
