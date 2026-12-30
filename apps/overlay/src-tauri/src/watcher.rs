// SPDX-License-Identifier: GPL-3.0-or-later
//! Tự theo dõi Client.txt (chỉ khi người dùng bật `autoFollow`): mỗi 1 s đọc phần mới thêm của file, không làm gì khác.

use crate::clientlog::{self, LogParser, LogState, LogTailer};
use std::collections::BTreeMap;
use crate::AppState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;
use tauri::{AppHandle, Manager};

pub struct WatcherHandle {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl WatcherHandle {
    fn is_running(&self) -> bool {
        !self.thread.is_finished()
    }
}

pub fn is_running(state: &AppState) -> bool {
    state.watcher.lock().unwrap().as_ref().is_some_and(WatcherHandle::is_running)
}

/// Dừng watcher cũ (nếu có) rồi chạy lại nếu `autoFollow` bật và đã có đường dẫn Client.txt.
pub fn restart(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Some(old) = state.watcher.lock().unwrap().take() {
        old.stop.store(true, Ordering::SeqCst);
    }
    let (follow, path) = {
        let c = state.config.lock().unwrap();
        (c.auto_follow, c.client_log_path.clone())
    };
    let Some(path) = path.filter(|_| follow) else {
        crate::log_line(app, "watcher: tắt");
        return;
    };
    let stop = Arc::new(AtomicBool::new(false));
    let (app2, stop2) = (app.clone(), stop.clone());
    let thread = std::thread::spawn(move || run(&app2, &path, &stop2));
    *state.watcher.lock().unwrap() = Some(WatcherHandle { stop, thread });
    crate::log_line(app, "watcher: bật");
}

/// Thay đổi đáng báo UI: vùng, mã vùng, level nhân vật, số lần chết, node passive, điểm nhận được.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChangeKey {
    zone: Option<String>,
    area_code: Option<String>,
    char_level: Option<u32>,
    deaths: u32,
    allocated: Vec<String>,
    passive_last: BTreeMap<String, String>,
    atlas_allocated: Vec<String>,
    points: BTreeMap<String, u32>,
}

pub fn change_key(st: &LogState, deaths: u32) -> ChangeKey {
    ChangeKey {
        zone: st.zone.clone(),
        area_code: st.area_code.clone(),
        char_level: st.char_level,
        deaths,
        allocated: st.allocated.clone(),
        passive_last: st.passive_last.clone(),
        atlas_allocated: st.atlas_allocated.clone(),
        points: st.points_received.clone(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideAction {
    Show,
    Hide,
    None,
}

/// Mã vùng campaign → hiện guide; Hideout/Map → ẩn; còn lại giữ nguyên.
pub fn guide_action(area_code: Option<&str>) -> GuideAction {
    match area_code {
        Some(c) if clientlog::is_campaign_code(c) => GuideAction::Show,
        Some(c) if clientlog::is_hideout_or_map(c) => GuideAction::Hide,
        _ => GuideAction::None,
    }
}

fn run(app: &AppHandle, path: &str, stop: &AtomicBool) {
    let mut tailer = LogTailer::new(path);
    let mut parser = LogParser::new();
    let mut last: Option<ChangeKey> = None;
    let mut last_code: Option<String> = None;
    while !stop.load(Ordering::SeqCst) {
        if let Ok(poll) = tailer.poll() {
            if poll.reset {
                parser = clientlog::parser_with_history(path.as_ref(), poll.start);
            }
            for l in &poll.lines {
                parser.feed_line(l);
            }
            crate::tradelog::on_lines(app, &poll.lines);
            let key = change_key(&parser.state, parser.session.deaths);
            if last.as_ref() != Some(&key) {
                let state = app.state::<AppState>();
                let stage = crate::stage_index_for(&state, &parser.state);
                crate::publish_snapshot(app, &parser.state, &parser.session, stage, path, true);
                if last_code != key.area_code {
                    guide_auto(app, key.area_code.as_deref());
                    last_code = key.area_code.clone();
                }
                last = Some(key);
            }
        }
        for _ in 0..10 {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

fn guide_auto(app: &AppHandle, code: Option<&str>) {
    let on = app.state::<AppState>().config.lock().unwrap().guide_auto_show;
    if !on {
        return;
    }
    match guide_action(code) {
        GuideAction::Show => crate::panels::zone_quest(app, true),
        GuideAction::Hide => crate::panels::zone_quest(app, false),
        GuideAction::None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_actions() {
        assert_eq!(guide_action(Some("G1_2")), GuideAction::Show);
        assert_eq!(guide_action(Some("Hideout_x")), GuideAction::Hide);
        assert_eq!(guide_action(Some("MapAugury")), GuideAction::Hide);
        assert_eq!(guide_action(Some("C_G2_1")), GuideAction::None);
        assert_eq!(guide_action(None), GuideAction::None);
    }

    #[test]
    fn change_key_detects() {
        let mut st = LogState::default();
        let a = change_key(&st, 0);
        st.char_level = Some(3);
        assert_ne!(a, change_key(&st, 0));
        assert_ne!(change_key(&st, 0), change_key(&st, 1));
        assert_eq!(change_key(&st, 1), change_key(&st.clone(), 1));
    }
}
