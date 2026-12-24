// SPDX-License-Identifier: GPL-3.0-or-later
//! Hotkey toàn cục: bảng lệnh, đăng ký, xử lý, panic/paused.
//!
//! Đăng ký/gỡ phím chờ luồng chính → `sync` (giữ khoá `REGISTERED`) không được gọi từ handler phím/menu khay;
//! handler chỉ đọc config rồi đẩy việc sang luồng riêng.

use crate::config::validate_hotkey;
use crate::{log_line, panels, AppState};
use serde::Serialize;
use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

pub struct ActionDef {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub default: &'static str,
    /// Luôn còn đăng ký, kể cả khi paused hoặc ngoài game.
    pub always_on: bool,
}

const fn act(id: &'static str, label: &'static str, group: &'static str, default: &'static str) -> ActionDef {
    ActionDef { id, label, group, default, always_on: false }
}

pub const ACTIONS: [ActionDef; 18] = [
    act("price", "Kiểm giá", "Trong game", "Alt+E"),
    act("translate", "Dịch món", "Trong game", "Alt+D"),
    act("search", "Tìm nhanh", "Trong game", "Alt+F"),
    act("shop", "Chợ: tìm món, đổi currency", "Trong game", "Alt+M"),
    act("quest", "Nhiệm vụ", "Bảng", "Alt+1"),
    act("skills", "Skill & Passive", "Bảng", "Alt+2"),
    act("endgame", "Endgame", "Bảng", "Alt+3"),
    act("atlas", "Atlas", "Bảng", "Alt+4"),
    act("trade", "Trade", "Bảng", "Alt+T"),
    act("bar", "Thanh nút", "Bảng", ""),
    ActionDef { always_on: true, ..act("main", "Cửa sổ chính", "App", "Ctrl+Shift+O") },
    act("market", "Trang chợ GGG (web)", "App", "Ctrl+Shift+M"),
    act("levelSync", "Đọc lại Client.txt", "App", "Ctrl+Shift+L"),
    ActionDef { always_on: true, ..act("panic", "Ẩn / hiện lại tất cả", "App", "Ctrl+Shift+H") },
    act("cmdHideout", "Về hideout", "Lệnh chat", ""),
    act("cmdExit", "Thoát ra màn hình nhân vật", "Lệnh chat", ""),
    act("cmdReply", "Trả lời người nhắn cuối", "Lệnh chat", ""),
    act("cmdStashRegex", "Dán câu lọc vào ô tìm kho", "Lệnh chat", ""),
];

pub fn default_map() -> BTreeMap<String, String> {
    ACTIONS.iter().map(|a| (a.id.to_owned(), a.default.to_owned())).collect()
}

/// Hai chuỗi có phải cùng một tổ hợp phím (chuỗi rỗng/không hợp lệ thì không).
pub fn same_key(a: &str, b: &str) -> bool {
    matches!((Shortcut::from_str(a), Shortcut::from_str(b)), (Ok(x), Ok(y)) if x == y)
}

fn key_of<'a>(map: &'a BTreeMap<String, String>, id: &str) -> &'a str {
    map.get(id).map_or("", String::as_str)
}

/// Phím đang đăng ký với hệ thống.
static REGISTERED: Mutex<Vec<(Shortcut, &'static str)>> = Mutex::new(Vec::new());
/// Lỗi theo lệnh, hiện ở trang Phím tắt.
static ERRORS: Mutex<BTreeMap<&'static str, String>> = Mutex::new(BTreeMap::new());
/// Foreground không phải game/app (chỉ khi bật "phím chỉ chạy trong game").
static SUSPENDED: AtomicBool = AtomicBool::new(false);

/// Đăng ký/gỡ cho khớp config + paused + ngoài game; phím không đổi thì giữ nguyên.
pub fn sync(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut registered = REGISTERED.lock().unwrap();
    let map = state.config.lock().unwrap().hotkeys.clone();
    let off = *state.paused.lock().unwrap() || SUSPENDED.load(Ordering::SeqCst);

    let mut errors = ERRORS.lock().unwrap().clone();
    let mut want: Vec<(Shortcut, &'static str)> = Vec::new();
    for a in &ACTIONS {
        let text = key_of(&map, a.id);
        if text.is_empty() {
            errors.remove(a.id);
            continue;
        }
        if off && !a.always_on {
            continue;
        }
        errors.remove(a.id);
        match Shortcut::from_str(text) {
            Ok(sc) => match want.iter().find(|(s, _)| *s == sc) {
                Some((_, other)) => {
                    errors.insert(a.id, format!("phím '{text}' trùng với {other}"));
                }
                None => want.push((sc, a.id)),
            },
            Err(e) => {
                errors.insert(a.id, format!("phím '{text}' không hợp lệ ({e})"));
            }
        }
    }

    let gs = app.global_shortcut();
    registered.retain(|r| {
        let keep = want.contains(r);
        if !keep {
            let _ = gs.unregister(r.0);
        }
        keep
    });
    for (sc, id) in want {
        if registered.contains(&(sc, id)) {
            continue;
        }
        match gs.register(sc) {
            Ok(()) => registered.push((sc, id)),
            Err(e) => {
                errors.insert(id, format!("không đăng ký được '{}' ({e})", key_of(&map, id)));
            }
        }
    }
    *state.hotkey_errors.lock().unwrap() = errors.iter().map(|(id, e)| format!("{id}: {e}")).collect();
    *state.registered_hotkeys.lock().unwrap() = registered.iter().map(|(_, id)| (*id).to_owned()).collect();
    *ERRORS.lock().unwrap() = errors;
}

/// `sync` và ghi một dòng log (lúc khởi động, đổi phím, tạm dừng).
pub fn register_all(app: &AppHandle) {
    sync(app);
    let state = app.state::<AppState>();
    let ok = state.registered_hotkeys.lock().unwrap().clone();
    let errors = state.hotkey_errors.lock().unwrap().clone();
    let paused = *state.paused.lock().unwrap();
    log_line(app, &format!("đăng ký hotkey: ok={ok:?} lỗi={errors:?} paused={paused}"));
}

/// Luồng giám sát gọi mỗi nhịp; chỉ làm khi trạng thái đổi, không ghi log.
pub fn set_suspended(app: &AppHandle, on: bool) {
    if SUSPENDED.swap(on, Ordering::SeqCst) != on {
        sync(app);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyAction {
    id: &'static str,
    label: &'static str,
    group: &'static str,
    default: &'static str,
    always_on: bool,
    key: String,
    error: Option<String>,
}

fn list(app: &AppHandle) -> Vec<HotkeyAction> {
    let map = app.state::<AppState>().config.lock().unwrap().hotkeys.clone();
    let errors = ERRORS.lock().unwrap().clone();
    ACTIONS
        .iter()
        .map(|a| HotkeyAction {
            id: a.id,
            label: a.label,
            group: a.group,
            default: a.default,
            always_on: a.always_on,
            key: key_of(&map, a.id).to_owned(),
            error: errors.get(a.id).cloned(),
        })
        .collect()
}

#[tauri::command]
pub fn hotkey_actions(app: AppHandle) -> Vec<HotkeyAction> {
    list(&app)
}

#[tauri::command]
pub async fn set_hotkey(id: String, key: String, app: AppHandle) -> Result<Vec<HotkeyAction>, String> {
    let action = ACTIONS.iter().find(|a| a.id == id).ok_or_else(|| format!("lệnh '{id}' không tồn tại"))?;
    let key = key.trim().to_owned();
    if !key.is_empty() {
        validate_hotkey(&key)?;
    }
    {
        let state = app.state::<AppState>();
        let mut c = state.config.lock().unwrap();
        if let Some(other) = ACTIONS.iter().find(|a| a.id != action.id && same_key(key_of(&c.hotkeys, a.id), &key)) {
            return Err(format!("{key} đang dùng cho {}", other.label));
        }
        c.hotkeys.insert(id, key);
        c.save(&state.config_path)?;
    }
    register_all(&app);
    panels::emit_changed(&app);
    Ok(list(&app))
}

#[tauri::command]
pub async fn reset_hotkeys(app: AppHandle) -> Result<Vec<HotkeyAction>, String> {
    {
        let state = app.state::<AppState>();
        let mut c = state.config.lock().unwrap();
        c.hotkeys = default_map();
        c.save(&state.config_path)?;
    }
    register_all(&app);
    panels::emit_changed(&app);
    Ok(list(&app))
}

fn find_action(app: &AppHandle, shortcut: &Shortcut) -> Option<&'static str> {
    let map = app.state::<AppState>().config.lock().unwrap().hotkeys.clone();
    ACTIONS
        .iter()
        .find(|a| Shortcut::from_str(key_of(&map, a.id)).is_ok_and(|s| s == *shortcut))
        .map(|a| a.id)
}

pub fn show_overlay(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn hide_overlay(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        panels::hide_any(&w);
    }
}

/// Cửa sổ lớn đang hiện lúc bấm "Ẩn tất cả": bấm lại thì hiện lại đúng chúng.
static HIDDEN: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Bỏ paused (nếu có), đăng ký lại phím, hiện lại các bảng và cửa sổ lớn mà không giành focus của game.
/// Trả true nếu trước đó đang paused. Không gọi từ luồng chính.
pub fn resume(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let was_paused = std::mem::replace(&mut *state.paused.lock().unwrap(), false);
    if was_paused {
        register_all(app);
        panels::apply(app);
        for label in std::mem::take(&mut *HIDDEN.lock().unwrap()) {
            if let Some(w) = app.get_webview_window(label) {
                let _ = panels::show_inactive(&w);
            }
        }
    }
    was_paused
}

/// Ẩn tất cả và tạm dừng. Không gọi từ luồng chính.
fn pause(app: &AppHandle) {
    *app.state::<AppState>().paused.lock().unwrap() = true;
    let visible = |l: &&'static str| app.get_webview_window(l).and_then(|w| w.is_visible().ok()).unwrap_or(false);
    *HIDDEN.lock().unwrap() = ["main", "tree"].into_iter().filter(visible).collect();
    for label in ["main", "item", "tree", "search", "shop", crate::market::LABEL] {
        if let Some(w) = app.get_webview_window(label) {
            panels::hide_any(&w);
        }
    }
    register_all(app);
    panels::apply(app);
}

/// Phím "Ẩn tất cả" và menu khay "Tạm dừng": bấm lần nữa thì chạy lại.
pub fn toggle_pause(app: &AppHandle) {
    // Bấm nhanh hai lần chạy ở hai luồng: làm xong lần trước mới tới lần sau.
    static ONE: Mutex<()> = Mutex::new(());
    let _g = ONE.lock().unwrap_or_else(|p| p.into_inner());
    if !resume(app) {
        pause(app);
    }
}

/// Hiện/ẩn cửa sổ chính (hotkey main, icon khay). Đang paused thì bỏ paused và hiện. Không gọi từ luồng chính.
pub fn toggle(app: &AppHandle) {
    let resumed = resume(app);
    let visible = app.get_webview_window("main").and_then(|w| w.is_visible().ok()).unwrap_or(false);
    if !resumed && visible {
        hide_overlay(app);
    } else {
        show_overlay(app);
    }
}

/// Gọi từ handler của plugin (luồng chính), chỉ với `ShortcutState::Pressed`.
pub fn handle(app: &AppHandle, shortcut: &Shortcut) {
    let Some(id) = find_action(app, shortcut) else {
        return;
    };
    let app = app.clone();
    std::thread::spawn(move || run(&app, id));
}

fn run(app: &AppHandle, id: &'static str) {
    log_line(app, &format!("hotkey {id}"));
    let accepted = app.state::<AppState>().config.lock().unwrap().disclosure_accepted_at.is_some();
    match id {
        "main" => toggle(app),
        "panic" => toggle_pause(app),
        "market" => {
            if let Err(e) = crate::market::toggle(app) {
                log_line(app, &format!("mở Chợ lỗi: {e}"));
            }
        }
        "levelSync" => level_sync_hotkey(app),
        // Chưa chấp nhận disclosure: mở cửa sổ chính thay vì làm việc.
        _ if !accepted => show_overlay(app),
        "price" => check_item_hotkey(app, false),
        "translate" => check_item_hotkey(app, true),
        "cmdHideout" | "cmdExit" | "cmdReply" | "cmdStashRegex" => crate::chat::hotkey(app, id),
        panel => {
            if let Err(e) = panels::toggle(app, panel) {
                log_line(app, &format!("bảng {panel}: {e}"));
            }
        }
    }
    let _ = app.emit("hotkey", serde_json::json!({ "action": id }));
}

/// Đặt cửa sổ item cạnh con trỏ (x+24, y-40), kẹp trong màn hình chứa con trỏ.
fn place_item_near_cursor(app: &AppHandle, w: &tauri::WebviewWindow) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut pt) } == 0 {
        return;
    }
    let mons = app.available_monitors().unwrap_or_default();
    let mon = mons.iter().find(|m| {
        let (p, s) = (m.position(), m.size());
        pt.x >= p.x && pt.x < p.x + s.width as i32 && pt.y >= p.y && pt.y < p.y + s.height as i32
    });
    let scale = mon.map(|m| m.scale_factor()).unwrap_or(1.0);
    let (mut x, mut y) = (pt.x + (24.0 * scale) as i32, pt.y - (40.0 * scale) as i32);
    if let (Some(m), Ok(sz)) = (mon, w.outer_size()) {
        let (p, s) = (m.position(), m.size());
        x = x.min(p.x + s.width as i32 - sz.width as i32).max(p.x);
        y = y.min(p.y + s.height as i32 - sz.height as i32).max(p.y);
    }
    let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
}

/// Hotkey kiểm giá và dịch món (`translate`): 1 Ctrl+C / Ctrl+Alt+C + 1 lần đọc clipboard, chỉ khi game đang active. Log không chứa text món đồ.
fn check_item_hotkey(app: &AppHandle, translate: bool) {
    let mode = if translate { "translate" } else { "price" };
    let advanced = app.state::<AppState>().config.lock().unwrap().advanced_copy;
    // Bấm lại phím khi cửa sổ Kiểm đồ của app đang active: trả focus cho game rồi mới copy.
    if app.get_webview_window("item").is_some_and(|w| w.is_focused().unwrap_or(false)) {
        crate::copy::focus_game();
    }
    match crate::copy::copy_item_from_game(advanced) {
        Err(reason) => {
            log_line(app, &format!("copy skip: {reason} (advanced: {advanced})"));
            // Hiện cửa sổ Kiểm đồ (không lấy focus khỏi game) để người chơi thấy lý do.
            if let Some(w) = app.get_webview_window("item") {
                place_item_near_cursor(app, &w);
                let _ = panels::show_inactive(&w);
            }
            let _ = app.emit("item-copy-skipped", serde_json::json!({ "reason": reason, "mode": mode }));
        }
        Ok(clip) => {
            let class = clip.item.as_ref().map(|i| i.item_class.clone()).unwrap_or_default();
            log_line(
                app,
                &format!("copy ok (lớp: {class:?}, advanced: {advanced}, parse lỗi: {})", clip.error.is_some()),
            );
            let payload = serde_json::json!({ "text": clip.text, "item": clip.item, "error": clip.error, "mode": mode });
            let state = app.state::<AppState>();
            // Món chỉ để dịch thì không lưu: cửa sổ nạp lại sẽ mở nó ở chế độ kiểm giá và chạy pob2.
            if !translate {
                *state.last_item.lock().unwrap() = Some(clip);
            }
            let main_visible = app.get_webview_window("main").and_then(|w| w.is_visible().ok()).unwrap_or(false);
            if !translate && main_visible && state.route_craft.load(Ordering::Relaxed) {
                let _ = app.emit_to("main", "item-copied", payload);
            } else if let Some(w) = app.get_webview_window("item") {
                place_item_near_cursor(app, &w);
                let _ = w.show();
                let _ = w.set_focus();
                let _ = app.emit_to("item", "item-copied", payload);
            }
        }
    }
}

/// Hotkey levelSync: đọc Client.txt 1 lần rồi báo UI; đang ở campaign thì mở bảng Nhiệm vụ.
fn level_sync_hotkey(app: &AppHandle) {
    match crate::level_sync_impl(app) {
        Ok(ls) => {
            log_line(app, "level sync ok");
            let campaign = ls.state.area_code.as_deref().is_some_and(crate::clientlog::is_campaign_code);
            let _ = app.emit("level-sync", ls);
            if campaign {
                if let Err(e) = panels::open(app, "quest", None) {
                    log_line(app, &format!("bảng quest: {e}"));
                }
            }
        }
        Err(message) => {
            log_line(app, "level sync lỗi");
            let _ = app.emit("level-sync-error", serde_json::json!({ "message": message }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_parse_and_are_unique() {
        for (i, a) in ACTIONS.iter().enumerate() {
            if !a.default.is_empty() {
                assert!(validate_hotkey(a.default).is_ok(), "{}", a.id);
            }
            assert!(ACTIONS[i + 1..].iter().all(|b| !same_key(a.default, b.default)), "{}", a.id);
        }
        for k in ["Alt+1", "Alt+E", "Alt+D", "Alt+F", "Alt+M"] {
            assert!(Shortcut::from_str(k).is_ok(), "{k}");
        }
        assert!(same_key("Alt+1", "Alt+Digit1"));
        assert!(!same_key("", ""));
    }
}
