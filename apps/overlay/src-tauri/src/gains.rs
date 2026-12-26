// SPDX-License-Identifier: GPL-3.0-or-later
//! "Nên nâng gì trước" (spec 37 §4): thay riêng từng món của build mục tiêu vào nhân vật đang chơi, để pob2 đo DPS và EHP đổi bao nhiêu.

use crate::check::{current_xml, goal_xml, what_if_slot, write_temp, SLOT};
use crate::gear::worn_items;
use crate::{cache_dir, current_build_dir, log_line, pob2svc, AppState};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::SystemTime;
use tauri::{AppHandle, State};

const FILE: &str = "slot-gains.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Gain {
    /// % so với hiện tại.
    pub dps: f64,
    pub ehp: f64,
    pub warnings: Vec<String>,
}

/// Số đo chỉ đúng với một cặp file: nhân vật và build mục tiêu.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    key: String,
    gains: BTreeMap<String, Gain>,
}

fn key(dir: &Path) -> Result<String, String> {
    let one = |(p, t): (std::path::PathBuf, SystemTime)| format!("{}@{}", p.display(), t.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    Ok(format!("{}|{}", one(current_xml(dir)?), one(goal_xml(dir)?)))
}

fn load(cache: &Path, key: &str) -> Saved {
    std::fs::read_to_string(cache.join(FILE))
        .ok()
        .and_then(|t| serde_json::from_str::<Saved>(&t).ok())
        .filter(|s| s.key == key)
        .unwrap_or_else(|| Saved { key: key.to_owned(), ..Default::default() })
}

fn pct(before: f64, after: f64) -> f64 {
    if before == 0.0 { 0.0 } else { (after - before) / before.abs() * 100.0 }
}

/// Món mục tiêu ở `slot` thay vào nhân vật. Mỗi lượt đúng một phép thử của pob2.
fn gain_blocking(dir: &Path, cache: &Path, slot: &str) -> Result<Gain, String> {
    let k = key(dir)?;
    let xml = std::fs::read_to_string(goal_xml(dir)?.0).map_err(|e| format!("không đọc được build mục tiêu: {e}"))?;
    let text = worn_items(&xml).remove(slot).ok_or("Build mục tiêu không dùng ô này.")?;
    let tmp = write_temp(cache, "goal", &text)?;
    let r = pob2svc::with_build(dir, SLOT, |pob, _| what_if_slot(pob, slot, &tmp.to_string_lossy()));
    let _ = std::fs::remove_file(&tmp);
    let r = r?;
    let gain = Gain { dps: pct(r.dps_before, r.dps_after), ehp: pct(r.ehp_before, r.ehp_after), warnings: r.warnings };
    // Đổi đồ hoặc đổi build giữa chừng: số này của cặp file cũ, không lưu.
    if key(dir)? == k {
        let mut s = load(cache, &k);
        s.gains.insert(slot.to_owned(), gain.clone());
        if let Ok(t) = serde_json::to_string(&s) {
            let _ = crate::config::write_atomic(&cache.join(FILE), t);
        }
    }
    Ok(gain)
}

/// Các ô đã đo với đúng nhân vật và build mục tiêu hiện tại.
#[tauri::command]
pub fn slot_gains(app: AppHandle, state: State<AppState>) -> BTreeMap<String, Gain> {
    let Ok(k) = current_build_dir(&state).and_then(|d| key(&d)) else { return BTreeMap::new() };
    cache_dir(&app).map(|c| load(&c, &k).gains).unwrap_or_default()
}

#[tauri::command]
pub async fn slot_gain(slot: String, app: AppHandle, state: State<'_, AppState>) -> Result<Gain, String> {
    let dir = current_build_dir(&state)?;
    let cache = cache_dir(&app)?;
    let s = slot.clone();
    let r = tauri::async_runtime::spawn_blocking(move || gain_blocking(&dir, &cache, &s)).await.map_err(|e| e.to_string())?;
    if let Err(e) = &r {
        log_line(&app, &format!("slot_gain slot={slot} lỗi: {e}"));
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_and_cache_key() {
        assert_eq!((pct(200.0, 250.0), pct(0.0, 5.0), pct(100.0, 90.0)), (25.0, 0.0, -10.0));
        let d = std::env::temp_dir().join(format!("ovl-gains-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let g = Gain { dps: 1.5, ehp: 0.0, warnings: vec![] };
        let s = Saved { key: "a".into(), gains: BTreeMap::from([("Helmet".to_string(), g.clone())]) };
        std::fs::write(d.join(FILE), serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(load(&d, "a").gains.get("Helmet"), Some(&g));
        assert!(load(&d, "b").gains.is_empty(), "đổi file thì bỏ số cũ");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// `BUILD=<thư mục> cargo test -p poe2-overlay --lib gains::tests::live -- --ignored --nocapture`. Chỉ in ô, thời gian và %.
    #[test]
    #[ignore]
    fn live() {
        pob2svc::accept_from_env();
        let dir = std::path::PathBuf::from(std::env::var("BUILD").unwrap());
        let cache = std::env::temp_dir().join("ovl-gains-live");
        std::fs::create_dir_all(&cache).unwrap();
        let xml = std::fs::read_to_string(goal_xml(&dir).unwrap().0).unwrap();
        let mut slots: Vec<String> = worn_items(&xml).into_keys().collect();
        slots.sort();
        for s in slots {
            let t = std::time::Instant::now();
            match gain_blocking(&dir, &cache, &s) {
                Ok(g) => eprintln!("{s}: DPS {:+.1}% EHP {:+.1}% {} cảnh báo, {:.1}s", g.dps, g.ehp, g.warnings.len(), t.elapsed().as_secs_f64()),
                Err(e) => eprintln!("{s}: lỗi {e}"),
            }
        }
        assert!(!load(&cache, &key(&dir).unwrap()).gains.is_empty());
    }
}
