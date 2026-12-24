// SPDX-License-Identifier: GPL-3.0-or-later
//! Theo dõi giá (spec 27 §5). Chỉ tìm khi người dùng bấm, không quét nền.

use crate::config::{now_rfc3339, write_atomic};
use crate::prices::{load_cache, to_exalted};
use crate::trade::{self, QueryDraft};
use crate::{log_line, AppState};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

const MAX_POINTS: usize = 30;
const MAX_LABEL: usize = 100;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WatchPoint {
    pub at: String,
    /// Tin rẻ nhất; None = không có tin nào.
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub exalted: Option<f64>,
    pub total: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Watch {
    pub id: String,
    pub label: String,
    pub draft: QueryDraft,
    pub league: String,
    pub history: Vec<WatchPoint>,
}

/// Một lượt đọc-sửa-ghi file tại một thời điểm.
static FILE: Mutex<()> = Mutex::new(());

/// Không có file → rỗng. File hỏng → đổi tên thành `.bad-<giây>`; không giữ được thì lỗi (không ghi đè).
fn load(path: &Path) -> Result<Vec<Watch>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => String::new(),
        Err(e) => return Err(format!("Không đọc được danh sách theo dõi: {e}")),
    };
    match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
        Ok(v) => Ok(v),
        Err(_) => {
            let mut bad = path.as_os_str().to_owned();
            bad.push(format!(".bad-{}", trade::now_secs()));
            std::fs::rename(path, bad).map_err(|e| format!("Danh sách theo dõi bị hỏng và không sao lưu được: {e}"))?;
            Ok(Vec::new())
        }
    }
}

fn save(path: &Path, list: &[Watch]) -> Result<(), String> {
    write_atomic(path, serde_json::to_string_pretty(list).map_err(|e| e.to_string())?)
}

fn edit(path: &Path, f: impl FnOnce(&mut Vec<Watch>) -> Result<(), String>) -> Result<Vec<Watch>, String> {
    let _g = FILE.lock().unwrap_or_else(|p| p.into_inner());
    let mut list = load(path)?;
    f(&mut list)?;
    save(path, &list)?;
    Ok(list)
}

fn push_point(w: &mut Watch, p: WatchPoint) {
    w.history.push(p);
    let extra = w.history.len().saturating_sub(MAX_POINTS);
    w.history.drain(..extra);
}

fn clean_label(label: &str) -> Result<String, String> {
    let l = label.trim();
    if l.is_empty() || l.chars().count() > MAX_LABEL {
        return Err("Nhập tên dài 1–100 ký tự.".into());
    }
    Ok(l.to_owned())
}

fn file(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("watchlist.json"))
}

const GONE: &str = "Mục theo dõi không còn.";

#[tauri::command]
pub async fn watch_list(app: AppHandle) -> Result<Vec<Watch>, String> {
    let path = file(&app)?;
    let _g = FILE.lock().unwrap_or_else(|p| p.into_inner());
    load(&path)
}

#[tauri::command]
pub async fn watch_add(label: String, draft: QueryDraft, league: String, app: AppHandle) -> Result<Vec<Watch>, String> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let label = clean_label(&label)?;
    let id = format!("w{}-{}", trade::now_secs(), SEQ.fetch_add(1, Ordering::Relaxed));
    edit(&file(&app)?, |l| {
        l.push(Watch { id, label, draft, league: league.trim().to_owned(), history: Vec::new() });
        Ok(())
    })
}

#[tauri::command]
pub async fn watch_remove(id: String, app: AppHandle) -> Result<Vec<Watch>, String> {
    edit(&file(&app)?, |l| {
        l.retain(|w| w.id != id);
        Ok(())
    })
}

#[tauri::command]
pub async fn watch_rename(id: String, label: String, app: AppHandle) -> Result<Vec<Watch>, String> {
    let label = clean_label(&label)?;
    edit(&file(&app)?, |l| {
        l.iter_mut().find(|w| w.id == id).ok_or(GONE)?.label = label;
        Ok(())
    })
}

/// Đúng 1 search + ≤1 fetch (không dùng cache kết quả).
#[tauri::command]
pub async fn watch_refresh(id: String, app: AppHandle) -> Result<Watch, String> {
    let path = file(&app)?;
    let watch = {
        let _g = FILE.lock().unwrap_or_else(|p| p.into_inner());
        load(&path)?.into_iter().find(|w| w.id == id).ok_or(GONE)?
    };
    let (configured, limiter) = {
        let st = app.state::<AppState>();
        let league = st.config.lock().unwrap().market_league.clone().unwrap_or_default();
        (league, st.trade_limiter.clone())
    };
    let league = if watch.league.is_empty() { configured } else { watch.league.clone() };
    let draft = watch.draft;
    let res = tauri::async_runtime::spawn_blocking(move || {
        trade::search_blocking(draft, trade::Mode::Exact, league, &limiter, false)
    })
    .await
    .map_err(|e| e.to_string())?;
    let r = res.inspect_err(|e| log_line(&app, &format!("watch_refresh lỗi: {e}")))?;
    log_line(&app, &format!("watch_refresh total={}", r.total));
    let cache = crate::prices_path(&app).map(|p| load_cache(&p)).unwrap_or_default();
    let cheapest = r.cheapest;
    let point = WatchPoint {
        at: now_rfc3339(),
        exalted: cheapest.as_ref().and_then(|p| to_exalted(&cache, p.amount, &p.currency)),
        amount: cheapest.as_ref().map(|p| p.amount),
        currency: cheapest.map(|p| p.currency),
        total: r.total,
    };
    let list = edit(&path, |l| {
        push_point(l.iter_mut().find(|w| w.id == id).ok_or(GONE)?, point);
        Ok(())
    })?;
    list.into_iter().find(|w| w.id == id).ok_or_else(|| GONE.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_cap_and_corrupt_kept() {
        let dir = std::env::temp_dir().join(format!("vpoe2-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("watchlist.json");
        assert!(load(&path).unwrap().is_empty());
        let list = edit(&path, |l| {
            let mut w = Watch { id: "w1".into(), label: "Ring".into(), ..Watch::default() };
            for i in 0..35 {
                push_point(&mut w, WatchPoint { total: i, ..WatchPoint::default() });
            }
            l.push(w);
            Ok(())
        })
        .unwrap();
        assert_eq!(list[0].history.len(), MAX_POINTS);
        assert_eq!(load(&path).unwrap()[0].history[0].total, 5);
        std::fs::write(&path, "{ hỏng").unwrap();
        assert!(load(&path).unwrap().is_empty());
        let bad = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).find(|e| e.file_name().to_string_lossy().contains(".bad-"));
        assert_eq!(std::fs::read_to_string(bad.unwrap().path()).unwrap(), "{ hỏng");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
