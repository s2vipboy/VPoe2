// SPDX-License-Identifier: GPL-3.0-or-later
//! "Nên nâng ô nào trước": mỗi ô, pob2 thay món đang mặc bằng một món Rare cùng base có các mod hợp build nhất
//! rồi đo DPS/EHP. Ô nào tăng nhiều nhất thì còn chỗ để nâng nhất. Không gọi chợ, không tính giá.

use crate::check::{pob2_err, SLOT};
use crate::craftbase::{families, mid_roll, SLACK};
use crate::gear::{item_name, worn_in};
use crate::pob2svc;
use crate::upgrade::{parse_eval, rpc};
use pob2_client::Pob2;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

/// Món Rare có tối đa 3 Prefix và 3 Suffix.
const SIDE: usize = 3;
/// ilvl đủ mở mọi tier đang dùng để so; nhân vật cấp thấp hơn thì lấy theo cấp.
const TOP_ILVL: u32 = 82;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    pub slot: String,
    pub item: String,
    pub unique: bool,
    /// % thay đổi khi đổi sang món Rare mẫu.
    pub dps: f64,
    pub ehp: f64,
    /// Các dòng mod của món Rare mẫu.
    pub mods: Vec<String>,
}

/// Text món PoB đang mặc → (base, khung của món Rare mẫu). Khung giữ quality, ô rune, rune, enchant và implicit,
/// để chỉ so phần mod roll được.
fn frame(raw: &str) -> Option<(String, String)> {
    let lines: Vec<&str> = raw.lines().skip_while(|l| !l.starts_with("Rarity: ")).collect();
    let rarity = lines.first()?.strip_prefix("Rarity: ")?;
    let base = match rarity {
        "RARE" | "UNIQUE" => (*lines.get(2)?).to_owned(),
        _ => crate::itemdb::base_in(lines.get(1)?)?.to_owned(),
    };
    let mut out = format!("Rarity: RARE\nProbe Item\n{base}\n");
    const KEEP: [&str; 6] = ["Item Level: ", "Quality: ", "Sockets: ", "Rune: ", "Catalyst: ", "CatalystQuality: "];
    let at = lines.iter().position(|l| l.starts_with("Implicits: "));
    for l in lines[..at.unwrap_or(lines.len())].iter().filter(|l| KEEP.iter().any(|k| l.starts_with(k))) {
        out.push_str(l);
        out.push('\n');
    }
    let n = at.and_then(|i| lines[i]["Implicits: ".len()..].trim().parse::<usize>().ok()).unwrap_or(0);
    out.push_str(&format!("Implicits: {n}\n"));
    for l in at.map(|i| &lines[(i + 1).min(lines.len())..]).unwrap_or(&[]).iter().take(n) {
        out.push_str(l);
        out.push('\n');
    }
    Some((base, out))
}

/// %DPS, %EHP so với món đang mặc.
fn eval(pob: &Pob2, slot: &str, texts: &[String]) -> Result<Vec<Option<(f64, f64)>>, String> {
    let items: Vec<Value> = texts.iter().enumerate().map(|(i, t)| json!({ "id": i.to_string(), "itemText": t })).collect();
    let v = rpc(pob, "trade_eval_items", json!({ "slotName": slot, "items": items }))?;
    Ok(parse_eval(&v, texts.len()).into_iter().map(|e| e.filter(|e| e.valid).and_then(|e| Some((e.dps?, e.ehp?)))).collect())
}

/// Tối đa 3 mod mỗi bên, lợi nhất trước; mod không giúp gì thì bỏ.
fn best_mods(gains: &[(bool, String, f64)]) -> Vec<String> {
    let mut all: Vec<_> = gains.iter().filter(|g| g.2 > 0.05).collect();
    all.sort_by(|a, b| b.2.total_cmp(&a.2));
    let mut n = [0; 2];
    all.retain(|g| {
        n[g.0 as usize] += 1;
        n[g.0 as usize] <= SIDE
    });
    all.into_iter().map(|g| g.1.clone()).collect()
}

pub fn room_blocking(build_dir: &Path, slot: &str) -> Result<Room, String> {
    let (xml, worn) = worn_in(build_dir)?;
    let raw = worn.get(slot).ok_or("Ô này đang trống")?;
    let (base, frame) = frame(raw).ok_or("Không đọc được món đang mặc")?;
    let ilvl = crate::milestones::build_level(&xml).unwrap_or(TOP_ILVL).clamp(1, TOP_ILVL);
    let pool = pob2svc::with_pob(|p| p.run(&["craft", "inspect", "--base", &base, "--ilvl", &ilvl.to_string()], Duration::from_secs(60)).map_err(pob2_err))?;
    let pool = crate::patch101::fixed(pool);
    // (prefix, dòng mod): kém tier tốt nhất vài bậc, giá trị giữa khoảng.
    let lines: Vec<(bool, String)> = families(&pool)
        .iter()
        .filter_map(|f| {
            let best = f.tiers.first()?.0;
            Some((f.prefix, mid_roll(&f.tiers.iter().rev().find(|t| t.0 <= best + SLACK)?.1)))
        })
        .collect();
    if lines.is_empty() {
        return Err(format!("pob2 không có danh sách mod của {base}"));
    }
    let with = |mods: &[String]| mods.iter().fold(frame.clone(), |s, m| s + m + "\n");
    pob2svc::with_build(build_dir, SLOT, |pob, _| {
        let mut texts = vec![with(&[])];
        texts.extend(lines.iter().map(|(_, l)| with(std::slice::from_ref(l))));
        let r = eval(pob, slot, &texts)?;
        let zero = r[0].ok_or("PoB2 không đo được base này trên build")?;
        let gains: Vec<_> = lines
            .iter()
            .zip(&r[1..])
            .filter_map(|((p, l), g)| g.map(|(d, e)| (*p, l.clone(), d - zero.0 + e - zero.1)))
            .collect();
        let mods = best_mods(&gains);
        let (dps, ehp) = eval(pob, slot, &[with(&mods)])?[0].ok_or("PoB2 không đo được món mẫu")?;
        Ok(Room { slot: slot.to_owned(), item: item_name(raw).unwrap_or(&base).to_owned(), unique: raw.contains("Rarity: UNIQUE"), dps, ehp, mods })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_keeps_runes_and_drops_rolls() {
        let raw = "Rarity: UNIQUE\nOld Sword\nSanctuary Sword\nUnique ID: x\nItem Level: 81\nQuality: 20\nSockets: S\nRune: None\nLevelReq: 10\nImplicits: 2\n{enchant}{rune}5% increased Movement Speed\nGrants Skill: X\n+99 to maximum Life";
        let (base, f) = frame(raw).unwrap();
        assert_eq!(base, "Sanctuary Sword");
        assert_eq!(f, "Rarity: RARE\nProbe Item\nSanctuary Sword\nItem Level: 81\nQuality: 20\nSockets: S\nRune: None\nImplicits: 2\n{enchant}{rune}5% increased Movement Speed\nGrants Skill: X\n");
        assert_eq!(frame("Rarity: MAGIC\nVirile Sapphire Ring of the Drake\nItem Level: 5").unwrap().0, "Sapphire Ring");
        assert!(frame("Rarity: RARE\nA").is_none());
    }

    #[test]
    fn best_mods_three_per_side() {
        let g = |p, l: &str, v| (p, l.to_string(), v);
        let v = [g(true, "a", 1.0), g(true, "b", 4.0), g(true, "c", 3.0), g(true, "d", 2.0), g(false, "e", 9.0), g(false, "f", 0.0), g(false, "h", -3.0)];
        assert_eq!(best_mods(&v), ["e", "b", "c", "d"]);
    }

    /// pob2 thật: đo thời gian và kết quả từng ô.
    /// `cargo test -p poe2-overlay room::tests::live_room -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_room() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/sunderstorm_maa");
        let t0 = std::time::Instant::now();
        for slot in crate::upgrade::upgrade_slots_blocking(&dir).unwrap() {
            let t = std::time::Instant::now();
            match room_blocking(&dir, &slot) {
                Ok(r) => eprintln!("{slot:12} {:4.1}s DPS {:+.1}% EHP {:+.1}% {} {:?}", t.elapsed().as_secs_f64(), r.dps, r.ehp, r.item, r.mods),
                Err(e) => eprintln!("{slot:12} {:4.1}s LỖI {e}", t.elapsed().as_secs_f64()),
            }
        }
        eprintln!("tổng {:?}", t0.elapsed());
    }
}
