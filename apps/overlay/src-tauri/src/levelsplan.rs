// SPDX-License-Identifier: GPL-3.0-or-later
//! Spec 24 G: thứ tự lấy passive theo từng level, tính bằng pob2 (logic ở `advisor_core::levels`), lưu `levels.json`.
//! Lệnh `build_levels` chỉ đọc; `compute_levels` chạy nền (vài phút), báo tiến độ qua event `levels-progress`.

use crate::{pob2svc, AppState};
use advisor_core::{Gain, LevelsFile, Plan, Pob2Scorer, Scorer};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, State};

static RUNNING: AtomicBool = AtomicBool::new(false);

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    level: u32,
    last: u32,
    done: bool,
    error: Option<String>,
}

fn build_dir(state: &State<AppState>) -> Result<PathBuf, String> {
    state
        .config
        .lock()
        .unwrap()
        .build_dir
        .clone()
        .map(PathBuf::from)
        .ok_or_else(|| "chưa đặt thư mục build".to_string())
}

/// `levels.json` hợp lệ (đủ level, khớp mốc + cây build hiện tại) hoặc `null`.
#[tauri::command]
pub fn build_levels(state: State<AppState>) -> Option<LevelsFile> {
    advisor_core::read_valid_levels(&build_dir(&state).ok()?)
}

/// Có tiến trình tính đang chạy không.
#[tauri::command]
pub fn levels_running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

/// Lấy khoá pob2 theo từng lệnh (không giữ cả mấy phút) để việc kiểm đồ chen vào được; planner dùng slot riêng.
struct Gated(Pob2Scorer);

impl Scorer for Gated {
    fn load(&mut self, xml: &str) -> Result<(), String> {
        let _gate = pob2svc::lock();
        self.0.load(xml)
    }

    fn probe(&mut self, node: u32) -> Result<Option<Gain>, String> {
        let _gate = pob2svc::lock();
        self.0.probe(node)
    }

    fn commit(&mut self, node: u32) -> Result<bool, String> {
        let _gate = pob2svc::lock();
        self.0.commit(node)
    }

    fn undo(&mut self, n: usize) -> Result<(), String> {
        let _gate = pob2svc::lock();
        self.0.undo(n)
    }

    fn totals(&mut self) -> Result<(Option<f64>, Option<f64>), String> {
        let _gate = pob2svc::lock();
        self.0.totals()
    }
}

fn run(app: &AppHandle, dir: &Path, tree_json: &str) -> Result<(), String> {
    let (stages, hash, graph) = advisor_core::prepare_levels(dir, tree_json)?;
    let quests = advisor_core::default_quest_points();
    let out = dir.join("levels.json");
    let resume = std::fs::read_to_string(&out).ok().and_then(|s| serde_json::from_str::<LevelsFile>(&s).ok());
    let plan = Plan { graph: &graph, stages: &stages, quests: &quests, build_hash: hash };
    let mut scorer = Gated(Pob2Scorer::new(pob2svc::locate()?));
    let write = |f: &LevelsFile| -> Result<(), String> {
        let tmp = out.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(f).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &out).map_err(|e| e.to_string())
    };
    let mut werr: Option<String> = None;
    let f = advisor_core::compute_levels(&plan, &mut scorer, resume, &mut |f, last| {
        if let Err(e) = write(f) {
            werr = Some(e);
        }
        let level = f.levels.last().map(|l| l.level).unwrap_or(0);
        let _ = app.emit("levels-progress", Progress { level, last, done: false, error: None });
    })?;
    write(&f)?;
    werr.map_or(Ok(()), Err)
}

/// Tính nền. `tree_json` = nội dung tree.json (cửa sổ đã tải sẵn). Tiếp tục từ levels.json dở dang nếu có.
#[tauri::command]
pub fn compute_levels(app: AppHandle, state: State<AppState>, tree_json: String) -> Result<(), String> {
    let dir = build_dir(&state)?;
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Err("đang tính".into());
    }
    std::thread::spawn(move || {
        let r = run(&app, &dir, &tree_json);
        RUNNING.store(false, Ordering::SeqCst);
        let _ = app.emit("levels-progress", Progress { level: 0, last: 0, done: true, error: r.err() });
    });
    Ok(())
}
