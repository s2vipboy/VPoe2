// SPDX-License-Identifier: GPL-3.0-or-later
//! Thẻ "Phôi craft" (spec 31): món Normal/Magic này có đáng giữ để craft không, và craft tiếp thế nào.
//! Mod và tier từ `pob2 craft inspect`; lợi ích từng mod do PoB2 đo trên build đang chơi (`trade_eval_items`);
//! lộ trình từ `pob2 craft next-v2`. App chỉ áp luật kết luận, không tự nghĩ ra số.

use crate::check::{pob2_err, write_temp, SLOT};
use crate::craft::CraftTarget;
use crate::freecraft::{parse_plan, PlanView};
use crate::pob2svc;
use crate::upgrade::{parse_eval, rpc};
use crate::valuables::{BaseValue, Valuables};
use pob2_client::Pob2;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

/// Mod tính là "đẹp": tier 1 hoặc 2 của họ.
const GOOD_TIER: u32 = 2;
/// Lợi ích từ mức này (%DPS + %EHP) mới gọi là hợp build.
const USEFUL: f64 = 1.0;
/// Gợi ý tối đa mỗi bên prefix/suffix.
const TOP: usize = 3;
/// Mục tiêu craft: cho phép kém tier tốt nhất ngần này, để lộ trình không quá đắt.
pub(crate) const SLACK: u32 = 2;

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub struct Gain {
    pub dps: f64,
    pub ehp: f64,
}
impl Gain {
    fn sum(self) -> f64 {
        self.dps + self.ehp
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HaveMod {
    pub text: String,
    pub prefix: bool,
    pub family: String,
    /// None = pob2 không nhận ra mod.
    pub tier: Option<u32>,
    pub gain: Option<Gain>,
    /// Đẹp và hợp build: lộ trình craft phải giữ lại.
    pub keep: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WantMod {
    pub family: String,
    pub prefix: bool,
    /// Dòng mod ở tier tốt nhất món này roll được, còn khoảng số.
    pub text: String,
    pub best_tier: u32,
    /// Tier tối thiểu đem đi tìm lộ trình.
    pub target_tier: u32,
    /// Dòng mod ở `target_tier`, để tìm giá món mua sẵn.
    pub target_text: String,
    pub gain: Gain,
    /// Cơ hội một Exalted Orb ra mod này từ `target_tier` trở lên, trên món Rare còn trống (0..1).
    pub chance: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftBase {
    pub base: String,
    pub ilvl: u32,
    pub open_prefixes: u32,
    pub open_suffixes: u32,
    pub have: Vec<HaveMod>,
    /// Mod đáng có thêm nhất cho build, tốt trước.
    pub want: Vec<WantMod>,
    /// Độ tin của trọng số mod theo pob2 (như `ModsView::weights`).
    pub weights: Option<String>,
    /// Ô đồ đã đo; None = chưa đo được trên build.
    pub slot: Option<String>,
    pub measure_error: Option<String>,
    /// Họ mod có tier 1 chưa mở ở ilvl này.
    pub locked: usize,
    /// Build đang chơi dùng đúng base này.
    pub build_base: bool,
    /// Giá base trắng cùng loại (chỉ món Normal).
    pub white_ex: Option<f64>,
    /// Unique đáng giá trên base này (Orb of Chance; chỉ món Normal).
    pub chance: Vec<(String, f64)>,
    /// "keep" | "sell" | "skip"
    pub verdict: String,
    pub label: String,
    pub reasons: Vec<String>,
}

// ---------- pob2 → dữ liệu ----------

pub(crate) struct Family {
    id: String,
    pub(crate) prefix: bool,
    /// (tier, dòng mod), tốt trước.
    pub(crate) tiers: Vec<(u32, String)>,
    /// (tier, xác suất) của các tier pob2 có số.
    chances: Vec<(u32, f64)>,
}

pub(crate) fn families(v: &Value) -> Vec<Family> {
    v.pointer("/outcomesReport/outcomes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|o| {
            let tiers: Vec<(u32, String)> = o["tiers"]
                .as_array()?
                .iter()
                .filter_map(|t| Some((t["displayTier"].as_u64()? as u32, t["statText"].as_str()?.to_owned())))
                .collect();
            (!tiers.is_empty()).then_some(())?;
            let chances = o["tiers"].as_array()?.iter().filter_map(|t| Some((t["displayTier"].as_u64()? as u32, t["probability"].as_f64()?))).collect();
            Some(Family { id: o["familyId"].as_str()?.to_owned(), prefix: o["slot"] == "prefix", tiers, chances })
        })
        .collect()
}

fn have_mods(v: &Value) -> Vec<HaveMod> {
    let side = |k: &str, prefix: bool| -> Vec<HaveMod> {
        v[k].as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| {
                let ok = m["resolved"].as_bool().unwrap_or(false);
                Some(HaveMod {
                    text: m["rawText"].as_str()?.to_owned(),
                    prefix,
                    family: m["familyId"].as_str().unwrap_or("").to_owned(),
                    tier: m["displayTier"].as_u64().filter(|_| ok).map(|t| t as u32),
                    gain: None,
                    keep: false,
                })
            })
            .collect()
    };
    let mut out = side("prefixes", true);
    out.extend(side("suffixes", false));
    out
}

/// "Adds (12-19) to (22-32) Physical Damage" → số giữa khoảng, làm tròn xuống như game.
pub(crate) fn mid_roll(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find('(') {
        let Some(j) = rest[i..].find(')').map(|j| i + j) else { break };
        let pair = rest[i + 1..j].split_once('-').and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)));
        out.push_str(&rest[..i]);
        match pair {
            Some((a, b)) if a.fract() == 0.0 && b.fract() == 0.0 => out.push_str(&format!("{}", ((a + b) / 2.0).floor())),
            Some((a, b)) => out.push_str(&format!("{:.1}", (a + b) / 2.0)),
            None => out.push_str(&rest[i..=j]),
        }
        rest = &rest[j + 1..];
    }
    out.push_str(rest);
    out
}

/// Text món để đo: cùng base và implicit, thêm đúng các dòng `mods`.
fn probe(base: &str, ilvl: u32, implicits: &[String], mods: &[String]) -> String {
    let mut s = format!("Rarity: Rare\nProbe Item\n{base}\n--------\nItem Level: {ilvl}\n--------\n");
    for i in implicits {
        s.push_str(&format!("{i} (implicit)\n"));
    }
    s.push_str("--------\n");
    for m in mods {
        s.push_str(m);
        s.push('\n');
    }
    s
}

/// Đo %DPS, %EHP của từng dòng mod so với chính base đó không mod.
fn measure(pob: &Pob2, slot: &str, item: &item_text::ParsedItem, base: &str, lines: &[String]) -> Result<Vec<Option<Gain>>, String> {
    let ilvl = item.item_level.unwrap_or(1);
    let mut texts = vec![probe(base, ilvl, &item.implicits, &[])];
    texts.extend(lines.iter().map(|l| probe(base, ilvl, &item.implicits, std::slice::from_ref(l))));
    let items: Vec<Value> = texts.iter().enumerate().map(|(i, t)| json!({ "id": i.to_string(), "itemText": t })).collect();
    let v = rpc(pob, "trade_eval_items", json!({ "slotName": slot, "items": items }))?;
    let r = parse_eval(&v, texts.len());
    let get = |i: usize| r[i].as_ref().filter(|e| e.valid).and_then(|e| Some((e.dps?, e.ehp?)));
    let zero = get(0).ok_or("PoB2 không đo được base này trên build")?;
    Ok((1..texts.len()).map(|i| get(i).map(|(d, e)| Gain { dps: d - zero.0, ehp: e - zero.1 })).collect())
}

fn pick_wants(fams: &[Family], gains: &[Option<Gain>], have: &[HaveMod]) -> Vec<WantMod> {
    let mut all: Vec<WantMod> = fams
        .iter()
        .zip(gains)
        .filter(|(f, _)| !have.iter().any(|h| h.family == f.id))
        .filter_map(|(f, g)| {
            let gain = g.filter(|g| g.sum() >= USEFUL)?;
            let (best_tier, text) = f.tiers.first()?.clone();
            let (target_tier, target_text) = f.tiers.iter().rev().find(|t| t.0 <= best_tier + SLACK)?.clone();
            let hits: Vec<f64> = f.chances.iter().filter(|(t, _)| *t <= target_tier).map(|(_, p)| *p).collect();
            let chance = (!hits.is_empty()).then(|| hits.iter().sum());
            Some(WantMod { family: f.id.clone(), prefix: f.prefix, text, best_tier, target_tier, target_text, gain, chance })
        })
        .collect();
    all.sort_by(|a, b| b.gain.sum().total_cmp(&a.gain.sum()));
    let mut n = [0; 2];
    all.retain(|w| {
        n[w.prefix as usize] += 1;
        n[w.prefix as usize] <= TOP
    });
    all
}

// ---------- kết luận ----------

fn pct(g: Gain) -> String {
    let part = |k: &str, v: f64| (v.abs() >= 0.05).then(|| format!("{k} {v:+.1}%"));
    [part("DPS", g.dps), part("EHP", g.ehp)].into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// Luật kết luận. `item` cho rarity, ô rune, quality.
fn conclude(c: &mut CraftBase, item: &item_text::ParsedItem, min_ex: f64) {
    let normal = item.rarity.as_deref() == Some("Normal");
    for m in &mut c.have {
        m.keep = m.tier.is_some_and(|t| t <= GOOD_TIER) && m.gain.is_some_and(|g| g.sum() >= USEFUL);
    }
    let mut why = Vec::new();
    let set = |c: &mut CraftBase, v: &str, l: &str| {
        c.verdict = v.into();
        c.label = l.into();
    };
    let good: Vec<&HaveMod> = c.have.iter().filter(|m| m.tier.is_some_and(|t| t <= GOOD_TIER)).collect();
    let useful = good.iter().filter(|m| m.keep).filter_map(|m| Some((m, m.gain?))).max_by(|a, b| a.1.sum().total_cmp(&b.1.sum()));
    if let Some((m, g)) = useful {
        why.push(format!("{} là T{}, hợp build ({})", m.text, m.tier.unwrap_or(0), pct(g)));
        for (n, side) in [(c.open_prefixes, "Prefix"), (c.open_suffixes, "Suffix")] {
            if n > 0 {
                why.push(format!("Còn trống {n} {side}"));
            }
        }
        set(c, "keep", "Giữ để craft");
    } else if let Some(m) = good.first() {
        why.push(format!("{} là T{}{}", m.text, m.tier.unwrap_or(0), if m.gain.is_some() { ", nhưng không giúp build này" } else { "" }));
        why.push("Class khác có thể cần: xem giá trước khi bỏ".into());
        set(c, "sell", "Bán làm phôi");
    } else if let Some(x) = c.white_ex.filter(|x| normal && *x >= min_ex) {
        why.push(format!("Base trắng ilvl này bán khoảng {x:.0} Ex"));
        set(c, "sell", "Bán base trắng");
    } else if normal && !c.chance.is_empty() {
        set(c, "keep", "Giữ để thử Orb of Chance");
    } else if normal && c.build_base && !c.want.is_empty() {
        why.push("Cùng base với đồ trong build".into());
        set(c, "keep", "Craft được cho build");
    } else if normal && c.build_base && c.measure_error.is_some() {
        why.push("Cùng base với đồ trong build, nhưng chưa đo được mod nào có lợi".into());
        set(c, "keep", "Giữ, chưa đánh giá được");
    } else {
        if !c.have.is_empty() {
            why.push(format!("Không có mod nào từ T{GOOD_TIER} trở lên"));
        }
        let quality = item.quality.unwrap_or(0) > 0;
        why.push(match (item.sockets.is_some(), quality) {
            (true, _) => "Có ô rune: đem ra Salvage Bench thay vì bán".into(),
            (_, true) => "Có Quality: đem ra Salvage Bench thay vì bán".into(),
            _ => "Bán NPC lấy Gold".into(),
        });
        set(c, "skip", "Không đáng craft");
    }
    if let Some((n, x)) = c.chance.first() {
        why.push(format!("Orb of Chance có thể ra {n} (khoảng {x:.0} Ex), nhưng thường là mất món"));
    }
    if c.locked > 0 {
        why.push(format!("ilvl {}: {} loại mod chưa mở được T1", c.ilvl, c.locked));
    }
    c.reasons = why;
}

// ---------- lệnh ----------

/// `vals`: giá đã lưu (không gọi mạng). `text`: text món như copy trong game.
pub fn inspect_blocking(build: Option<&Path>, cache: &Path, text: &str, vals: Option<&Valuables>, bases: &[BaseValue], min_ex: f64) -> Result<CraftBase, String> {
    let plain = item_text::to_plain(text);
    let item = item_text::parse(&plain).map_err(|e| e.0)?;
    let normal = match item.rarity.as_deref() {
        Some("Normal") => true,
        Some("Magic") => false,
        _ => return Err("Chỉ đánh giá phôi Normal và Magic".into()),
    };
    if item.corrupted {
        return Err("Món Corrupted không craft tiếp được".into());
    }
    if item.unidentified {
        return Err("Nhận dạng món này trước đã".into());
    }
    let tmp = write_temp(cache, "phoi", &plain)?;
    let run = |args: &[&str]| pob2svc::with_pob(|p| p.run(args, Duration::from_secs(60)).map_err(pob2_err));
    let seen = run(&["craft", "inspect", "--file", &tmp.to_string_lossy()]);
    let _ = std::fs::remove_file(&tmp);
    let seen = seen?;
    let base = seen["baseType"].as_str().filter(|b| !b.is_empty()).ok_or("pob2 không nhận ra base này")?.to_owned();
    let ilvl = item.item_level.unwrap_or(1).clamp(1, 100);
    let pool = crate::patch101::fixed(run(&["craft", "inspect", "--base", &base, "--ilvl", &ilvl.to_string()])?);
    let fams = families(&pool);
    if fams.is_empty() {
        return Err(format!("pob2 không có danh sách mod của {base}"));
    }

    let mut c = CraftBase {
        base,
        ilvl,
        open_prefixes: seen["openPrefixes"].as_u64().unwrap_or(0) as u32,
        open_suffixes: seen["openSuffixes"].as_u64().unwrap_or(0) as u32,
        have: have_mods(&seen),
        weights: pool.pointer("/outcomesReport/weightConfidence").and_then(Value::as_str).map(str::to_owned),
        locked: fams.iter().filter(|f| f.tiers[0].0 > 1).count(),
        ..Default::default()
    };
    if normal {
        c.white_ex = bases.iter().filter(|b| b.base == c.base && b.ilvl <= ilvl).filter_map(|b| b.ex).fold(None, |a, x| Some(a.map_or(x, |a: f64| a.max(x))));
        c.chance = vals.map(|v| crate::valuables::chance_uniques(v, &c.base, min_ex)).unwrap_or_default();
    }
    c.build_base = build.and_then(crate::plan::pob_xml).is_some_and(|x| crate::valuables::build_bases(&x).contains(&c.base));
    match (build, item_text::slots_for(&item).first()) {
        (Some(dir), Some(&slot)) => {
            let lines: Vec<String> = fams.iter().map(|f| mid_roll(&f.tiers[0].1)).chain(c.have.iter().map(|m| m.text.clone())).collect();
            match pob2svc::with_build(dir, SLOT, |pob, _| measure(pob, slot, &item, &c.base, &lines)) {
                Ok(g) => {
                    let (fg, hg) = g.split_at(fams.len());
                    for (m, g) in c.have.iter_mut().zip(hg) {
                        m.gain = *g;
                    }
                    c.want = pick_wants(&fams, fg, &c.have);
                    c.slot = Some(slot.to_owned());
                }
                Err(e) => c.measure_error = Some(e),
            }
        }
        (None, _) => c.measure_error = Some("Chưa chọn build".into()),
        _ => c.measure_error = Some("Chưa hỗ trợ ô này".into()),
    }
    conclude(&mut c, &item, min_ex);
    Ok(c)
}

/// Lộ trình craft tiếp từ món này tới các mod đã chọn (`T3 FireResistance`…).
pub fn route_blocking(cache: &Path, text: &str, want: Vec<String>) -> Result<PlanView, String> {
    let ok = |w: &String| w.split_once(' ').is_some_and(|(t, f)| {
        t.strip_prefix('T').is_some_and(|n| n.parse::<u32>().is_ok()) && !f.is_empty() && f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    });
    if want.is_empty() || want.len() > 6 || !want.iter().all(ok) {
        return Err("Chọn từ 1 đến 6 mod".into());
    }
    let target = CraftTarget { want, ..Default::default() };
    crate::craft::next_blocking(cache, &target, &item_text::to_plain(text)).map(|v| parse_plan(&v))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(rarity: &str) -> item_text::ParsedItem {
        item_text::ParsedItem { rarity: Some(rarity.into()), ..Default::default() }
    }
    fn have(tier: Option<u32>, gain: Option<(f64, f64)>) -> HaveMod {
        HaveMod { text: "+95 to maximum Life".into(), prefix: true, family: "IncreasedLife".into(), tier, gain: gain.map(|(dps, ehp)| Gain { dps, ehp }), keep: false }
    }
    fn verdict(mut c: CraftBase, rarity: &str) -> (String, Vec<String>) {
        conclude(&mut c, &item(rarity), 5.0);
        (c.verdict, c.reasons)
    }

    #[test]
    fn rolls_to_middle() {
        assert_eq!(mid_roll("+(165-179) to maximum Mana"), "+172 to maximum Mana");
        assert_eq!(mid_roll("Adds (12-19) to (22-32) Physical Damage"), "Adds 15 to 27 Physical Damage");
        assert_eq!(mid_roll("(13.1-18) Life Regeneration per second"), "15.6 Life Regeneration per second");
        assert_eq!(mid_roll("Has 1 Socket"), "Has 1 Socket");
    }

    #[test]
    fn verdicts() {
        let with = |m: HaveMod| CraftBase { have: vec![m], open_suffixes: 1, ..Default::default() };
        let (v, why) = verdict(with(have(Some(2), Some((0.0, 4.2)))), "Magic");
        assert_eq!(v, "keep");
        assert!(why[0].contains("T2") && why[0].contains("EHP +4.2%") && why[1] == "Còn trống 1 Suffix");
        assert_eq!(verdict(with(have(Some(1), Some((0.0, 0.0)))), "Magic").0, "sell");
        assert_eq!(verdict(with(have(Some(1), None)), "Magic").0, "sell");
        assert_eq!(verdict(with(have(Some(5), Some((0.0, 9.0)))), "Magic").0, "skip");
        assert_eq!(verdict(with(have(None, None)), "Magic").0, "skip");
        assert_eq!(verdict(CraftBase { white_ex: Some(60.0), ..Default::default() }, "Normal").0, "sell");
        let want = WantMod { family: "x".into(), prefix: true, text: "x".into(), best_tier: 1, target_tier: 3, target_text: "x".into(), gain: Gain { dps: 9.0, ehp: 0.0 }, chance: None };
        assert_eq!(verdict(CraftBase { build_base: true, want: vec![want], ..Default::default() }, "Normal").0, "keep");
        assert_eq!(verdict(CraftBase { white_ex: Some(2.0), ..Default::default() }, "Normal").0, "skip");
        let (v, why) = verdict(CraftBase { chance: vec![("Headhunter".into(), 1e5)], ..Default::default() }, "Normal");
        assert!(v == "keep" && why[0].contains("Headhunter"));
    }

    #[test]
    fn wants_skip_owned_and_cap_each_side() {
        let f = |id: &str, prefix| Family { id: id.into(), prefix, tiers: vec![(1, "x".into()), (2, "y".into()), (4, "z".into())], chances: vec![(1, 0.25), (2, 0.5), (4, 0.125)] };
        let fams = [f("a", true), f("b", true), f("c", true), f("d", true), f("IncreasedLife", true), f("s", false), f("weak", false)];
        let g = |x| Some(Gain { dps: x, ehp: 0.0 });
        let w = pick_wants(&fams, &[g(5.0), g(9.0), g(3.0), g(2.0), g(50.0), g(4.0), g(0.2)], &[have(Some(2), None)]);
        assert_eq!(w.iter().map(|x| x.family.as_str()).collect::<Vec<_>>(), ["b", "a", "s", "c"]);
        assert_eq!((w[0].target_tier, w[0].target_text.as_str(), w[0].chance), (2, "y", Some(0.75)));
    }

    /// pob2 thật + build thật (~10 giây): `cargo test -p poe2-overlay craftbase::tests::live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let build = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/maa_eviscerate_lv65");
        let ring = "Item Class: Rings\nRarity: Magic\nVirile Sapphire Ring\n--------\nItem Level: 81\n--------\n{ Implicit Modifier }\n+26(20-30)% to Cold Resistance\n--------\n{ Prefix Modifier \"Virile\" (Tier: 2) \u{2014} Life }\n+95(85-99) to maximum Life\n";
        let sword = "Item Class: Two Hand Swords\nRarity: Normal\nMontante\n--------\nItem Level: 70\n";
        for t in [ring, sword] {
            let t0 = std::time::Instant::now();
            let c = inspect_blocking(Some(&build), &std::env::temp_dir(), t, None, &[], 5.0).unwrap();
            eprintln!("{} {:?}\n{:#?}", c.base, t0.elapsed(), c);
            assert!(c.slot.is_some() && !c.want.is_empty());
            let want = c.want.iter().filter(|w| !w.prefix).take(1).map(|w| format!("T{} {}", w.target_tier, w.family)).collect();
            let r = route_blocking(&std::env::temp_dir(), t, want).unwrap();
            eprintln!("lộ trình {:?}: {:?}", t0.elapsed(), r.routes.first().map(|r| (r.p50_ex, r.p80_ex, r.steps.iter().map(|s| (&s.action, &s.goal)).collect::<Vec<_>>())));
            assert!(r.feasible && !r.routes.is_empty());
        }
    }
}
