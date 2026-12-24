// SPDX-License-Identifier: GPL-3.0-or-later
//! Phần VPoe2 thêm vào filter NeverSink (spec 30): món từ N Ex trở lên mà NeverSink ẩn hoặc làm quá mờ.
//! Thuần, không I/O. Cách làm: đọc các khối của filter, hỏi "món này rơi vào khối nào", chỉ thêm khi khối đó
//! ẩn hoặc nổi kém hơn mức giá đáng được. Nhờ vậy phần đẹp sẵn của NeverSink giữ nguyên.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Từ mức này (× ngưỡng) thì dùng kiểu nổi nhất.
const TOP: f64 = 20.0;
const MARK: &str = "# [VPoe2]";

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
fn gem_level(name: &str) -> Option<(&str, u32)> {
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

/// Khối đầu tiên bắt món ở vùng endgame (bỏ khối `Continue`); None = không khối nào nêu đích danh.
fn caught<'a, 'b>(bs: &'b [Block<'a>], v: &Valued, rarity: &str) -> Option<&'b Block<'a>> {
    let (base, gem) = gem_level(&v.base).map_or((v.base.as_str(), 0), |(b, l)| (b, l));
    // Món không phải trang bị: không biết Class nên chỉ tin khối có nêu tên base.
    let gear = v.kind != Kind::Currency;
    bs.iter().filter(|b| !b.cont).find(|b| {
        let named = b.conds.iter().any(|c| c.0 == "BaseType");
        (named || gear)
            && b.conds.iter().all(|(k, op, vals)| {
                let first = vals.first().copied().unwrap_or("");
                match *k {
                    "BaseType" if *op == "==" => vals.contains(&base),
                    "BaseType" => vals.iter().any(|x| base.contains(x)),
                    "Rarity" => vals.contains(&rarity),
                    "ItemLevel" => cmp(op, v.ilvl.max(65), first),
                    "AreaLevel" => cmp(op, 80, first),
                    "GemLevel" => cmp(op, gem, first),
                    "StackSize" => cmp(op, 1, first),
                    // Khối chỉ nêu Class: là lớp ẩn/hiện chung cho mọi trang bị; khối có nêu base thì Class đi kèm.
                    // (Khối ngoại lệ theo Class như "Rings" cho Unique cũng rơi vào đây nhưng không ẩn gì.)
                    "Class" => named || vals.len() > 10,
                    "Mirrored" | "Corrupted" | "Identified" | "TwiceCorrupted" | "AnyEnchantment" | "IsVaalUnique" | "HasVaalUniqueMod"
                    | "AlwaysShow" => first == "False",
                    "HasExplicitMod" => false,
                    // Sockets, Quality, UnidentifiedItemTier, Width…: món thường, giá trị 0.
                    _ => cmp(op, 0, first),
                }
            })
    })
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

/// Chèn phần của VPoe2 lên trước khối đầu tiên của `src`. `high_tier`: hiện Magic/Rare chưa nhận dạng có mod tier cao.
pub fn inject(src: &str, items: &[Valued], min_ex: f64, high_tier: bool) -> (String, Report) {
    let nl = if src.contains("\r\n") { "\r\n" } else { "\n" };
    let bs = blocks(src);
    let known = known_bases(&bs);
    let mut rep = Report::default();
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
        let Some(hit) = rarities.iter().map(|r| caught(&bs, v, r)).min_by_key(|b| loud(*b)) else { continue };
        let top = v.ex.is_some_and(|x| x >= min_ex * TOP) && !v.mixed && v.kind != Kind::Keep;
        if loud(hit) >= if top { 2 } else { 1 } {
            continue;
        }
        if hit.is_some_and(|b| !b.show) { &mut rep.hidden } else { &mut rep.raised }.push(v.clone());
        let names = groups.entry((v.kind, !top, v.ilvl, gem)).or_default();
        if !names.contains(&base) {
            names.push(base);
        }
    }

    let mut add = String::new();
    for ((kind, not_top, ilvl, gem), mut names) in groups {
        names.sort_unstable();
        let mut c = vec![format!("BaseType == \"{}\"", names.join("\" \""))];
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
    if high_tier && !shows_high_tier(&bs) {
        rep.high_tier = true;
        for (tier, class) in [(5, GEAR), (4, JEWELLERY)] {
            let c = [
                format!("UnidentifiedItemTier >= {tier}"), "Rarity Magic Rare".into(), format!("Class == {class}"), "AreaLevel >= 65".into(),
            ];
            block(&mut add, &bs, "exotics_ctier", &c);
        }
    }
    if add.is_empty() {
        return (src.to_owned(), rep);
    }
    let at = src
        .match_indices('\n')
        .map(|(i, _)| i + 1)
        .chain([0])
        .filter(|&i| src[i..].starts_with("Show") || src[i..].starts_with("Hide"))
        .min()
        .unwrap_or(src.len());
    let head = format!(
        "{MARK} Added by VPoe2: items worth {min_ex} Exalted or more that the rules below hide or make small.\n\
         {MARK} Prices: poe.ninja and the official trade site. Everything else is NeverSink's filter, unchanged.\n\n"
    );
    let add = format!("{head}{add}{MARK} End\n\n").replace('\n', nl);
    (format!("{}{add}{}", &src[..at], &src[at..]), rep)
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
        let (out, rep) = inject(SRC, &items, 5.0, true);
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
        assert!(out.contains("BaseType == \"Uncut Spirit Gem\"\n\tGemLevel 15\n"));
        assert!(!out.contains("Maji Platemail"));
        // Chèn xong thì không còn gì phải thêm.
        let (again, rep2) = inject(&out, &items, 5.0, true);
        assert!(rep2.hidden.is_empty() && rep2.raised.is_empty() && !rep2.high_tier, "{rep2:?}");
        assert_eq!(again, out);
    }

    #[test]
    fn keep_covers_magic_when_only_normal_is_shown() {
        // Heavy Belt trắng đã nổi sẵn, Heavy Belt Magic rơi vào lớp ẩn.
        let src = SRC.replace("eco !gear_unstyled", "eco !itemproperty_achancing");
        let (out, rep) = inject(&src, &[v(Kind::Keep, "Heavy Belt", 0.0, 82)], 5.0, false);
        assert_eq!(rep.hidden.len(), 1);
        assert!(out.contains("Rarity Normal Magic\n\tBaseType == \"Heavy Belt\"\n\tItemLevel >= 82"));
    }

    #[test]
    fn keeps_line_endings() {
        let crlf = SRC.replace('\n', "\r\n");
        let (out, _) = inject(&crlf, &[v(Kind::Unique, "Fur Plate", 22.0, 0)], 5.0, false);
        assert_eq!(out.matches('\n').count(), out.matches("\r\n").count());
    }

    #[test]
    fn mixed_unique_never_uses_top_style() {
        let mut x = v(Kind::Unique, "Leather Vest", 9000.0, 0);
        x.mixed = true;
        let (out, _) = inject(SRC, &[x], 5.0, false);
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
            let (out, rep) = inject(&src, &items, 5.0, true);
            println!("{n}: ẩn {:?} | mờ {:?} | tier cao {}", rep.hidden.iter().map(|x| &x.base).collect::<Vec<_>>(), rep.raised.iter().map(|x| &x.base).collect::<Vec<_>>(), rep.high_tier);
            assert!(rep.skipped.is_empty(), "{:?}", rep.skipped);
            assert!(inject(&out, &items, 5.0, true).1.hidden.is_empty());
            let words = |s: &str, k: &str| -> HashSet<String> {
                s.lines().map(|l| l.trim().trim_start_matches('#').trim()).filter(|l| l.starts_with(k)).map(str::to_owned).collect()
            };
            for k in ["PlayEffect ", "MinimapIcon ", "PlayAlertSound ", "CustomAlertSound ", "SetTextColor "] {
                let extra: Vec<_> = words(&out, k).difference(&words(&src, k)).cloned().collect();
                assert!(extra.is_empty(), "{extra:?}");
            }
        }
    }
}
