// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng rời trong game: tạo cửa sổ, luật hiện/ẩn, chuột xuyên, vị trí.
//!
//! Luồng giám sát ~100 ms chỉ đọc lớp/tiêu đề/process của cửa sổ foreground và toạ độ con trỏ, không đọc gì của game.
//!
//! Luồng: khoá `SHOWN` giữ trong lúc gọi API cửa sổ (API đó chờ luồng chính) → `apply` và mọi hàm gọi nó
//! KHÔNG được chạy trên luồng chính. Không giữ khoá config khi gọi API cửa sổ/emit.

use crate::config::{PanelCfg, Rect};
use crate::{hotkeys, log_line, AppState};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub struct PanelDef {
    pub id: &'static str,
    pub title: &'static str,
    pub w: f64,
    pub h: f64,
    pub min_w: f64,
    pub min_h: f64,
    pub focusable: bool,
    pub resizable: bool,
}

const fn def(id: &'static str, title: &'static str, w: f64, h: f64) -> PanelDef {
    // min_h 32 = thu gọn chỉ còn tiêu đề.
    PanelDef { id, title, w, h, min_w: 240.0, min_h: 32.0, focusable: false, resizable: true }
}

pub const DEFS: [PanelDef; 8] = [
    PanelDef { min_w: 40.0, min_h: 40.0, resizable: false, ..def("bar", "Thanh nút", 64.0, 440.0) },
    def("quest", "Nhiệm vụ", 400.0, 380.0),
    def("skills", "Skill & Passive", 420.0, 460.0),
    def("endgame", "Endgame", 520.0, 560.0),
    def("atlas", "Atlas", 720.0, 600.0),
    // Không đổi cỡ bằng tay: rộng cố định, cao vừa đúng số thẻ (giao diện tự co).
    PanelDef { resizable: false, ..def("trade", "Trade", 490.0, 140.0) },
    PanelDef { focusable: true, ..def("search", "Tìm nhanh", 560.0, 420.0) },
    PanelDef { focusable: true, min_w: 640.0, min_h: 420.0, ..def("shop", "Chợ", 1000.0, 700.0) },
];

pub const MAIN_SIZE: (f64, f64) = (900.0, 640.0);
const MAIN_MIN_W: f64 = 720.0;
/// Chiều cao thanh tiêu đề bảng (CSS px).
const HEADER_CSS_PX: f64 = 32.0;
/// Chuột đi xuyên qua cửa sổ (cùng cặp bit tao dùng).
const CLICK_THROUGH: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WS_EX_TRANSPARENT
    | windows_sys::Win32::UI::WindowsAndMessaging::WS_EX_LAYERED;
const DEBOUNCE: Duration = Duration::from_millis(400);

pub fn find(id: &str) -> Option<&'static PanelDef> {
    DEFS.iter().find(|d| d.id == id)
}

fn known(id: &str) -> Result<&'static PanelDef, String> {
    find(id).ok_or_else(|| format!("bảng '{id}' không tồn tại"))
}

/// Nhãn các bảng đang hiện thật (do `apply` đặt).
static SHOWN: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
/// Bảng tạo cửa sổ lỗi: không thử lại mỗi nhịp cho tới khi người dùng mở lại.
static FAILED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
static CONTEXT_OK: AtomicBool = AtomicBool::new(true);
static NAV: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
static HIT_RECTS: Mutex<BTreeMap<String, Vec<[f64; 4]>>> = Mutex::new(BTreeMap::new());
/// Cửa sổ vừa báo đã sẵn sàng nghe → phát lại `panel-mode`.
static RESEND_MODE: Mutex<Vec<String>> = Mutex::new(Vec::new());

// ---------- phần thuần ----------

/// Con trỏ (px vật lý) có nằm trong một vùng CSS px nào (đổi theo `scale`, gốc là `origin` vật lý).
pub fn in_rects(cursor: (i32, i32), origin: (i32, i32), scale: f64, rects: &[[f64; 4]]) -> bool {
    let (cx, cy) = ((cursor.0 - origin.0) as f64 / scale, (cursor.1 - origin.1) as f64 / scale);
    rects.iter().any(|r| cx >= r[0] && cx < r[0] + r[2] && cy >= r[1] && cy < r[1] + r[3])
}

/// Con trỏ (px vật lý) có nằm trong dải tiêu đề của cửa sổ không.
pub fn in_header(cursor: (i32, i32), win_pos: (i32, i32), win_w: u32, header_px: i32) -> bool {
    let (cx, cy) = cursor;
    let (x, y) = win_pos;
    cx >= x && cx < x + win_w as i32 && cy >= y && cy < y + header_px
}

/// Luật hiện của một bảng.
pub fn should_show(open: bool, paused: bool, pinned: bool, auto_hide: bool, context_ok: bool) -> bool {
    open && !paused && (pinned || !auto_hide || context_ok)
}

/// Trạng thái xấu phải giữ ≥ 400 ms mới tính; tốt lại thì tính ngay.
#[derive(Default)]
pub struct Debounce(Option<Instant>);

impl Debounce {
    pub fn update(&mut self, bad: bool, now: Instant) -> bool {
        if !bad {
            self.0 = None;
            return false;
        }
        now.duration_since(*self.0.get_or_insert(now)) >= DEBOUNCE
    }
}

/// Lúc mở app: chỉ bảng ghim (và thanh nút) được mở lại.
pub fn reset_open_on_start(panels: &mut BTreeMap<String, PanelCfg>) {
    for (id, p) in panels.iter_mut() {
        p.open = p.open && (p.pinned || id == "bar");
    }
}

/// Vị trí mặc định trên màn hình `mon`, lề 24 px; `size` là px vật lý.
pub fn default_pos(label: &str, mon: Rect, size: (u32, u32), scale: f64) -> (i32, i32) {
    let px = |v: f64| (v * scale).round() as i32;
    let (mw, mh, w, h) = (mon.w as i32, mon.h as i32, size.0 as i32, size.1 as i32);
    let m = px(24.0);
    let (center_x, center_y, right) = ((mw - w) / 2, (mh - h) / 2, mw - w - m);
    let (x, y) = match label {
        "main" => (right, m),
        "bar" => (right, center_y),
        // Chừa chỗ cho thanh nút ở mép phải.
        "quest" => (right - px(72.0), px(120.0)),
        "skills" => (m, center_y),
        "trade" => (m, px(160.0)),
        "search" => (center_x, mh * 18 / 100),
        _ => (center_x, center_y),
    };
    (mon.x + x.clamp(0, (mw - w).max(0)), mon.y + y.clamp(0, (mh - h).max(0)))
}

// ---------- cửa sổ ----------

fn monitor_rect(m: &tauri::Monitor) -> Rect {
    let (p, s) = (m.position(), m.size());
    Rect { x: p.x, y: p.y, w: s.width, h: s.height }
}

fn intersects(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w as i32 && a.x + a.w as i32 > b.x && a.y < b.y + b.h as i32 && a.y + a.h as i32 > b.y
}

fn def_size(label: &str) -> (f64, f64) {
    find(label).map_or(MAIN_SIZE, |d| (d.w, d.h))
}

fn place_default(app: &AppHandle, w: &WebviewWindow) {
    let Ok(Some(mon)) = app.primary_monitor() else {
        return;
    };
    let scale = mon.scale_factor();
    let (dw, dh) = def_size(w.label());
    let size = w.outer_size().map(|s| (s.width, s.height)).unwrap_or(((dw * scale) as u32, (dh * scale) as u32));
    let (x, y) = default_pos(w.label(), monitor_rect(&mon), size, scale);
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

/// Khôi phục vị trí đã lưu nếu còn giao với một màn hình, không thì đặt mặc định.
pub fn restore_window(app: &AppHandle, w: &WebviewWindow, rect: Option<Rect>) {
    let mons = app.available_monitors().unwrap_or_default();
    if let Some(r) = rect {
        let mon = mons.iter().find(|m| intersects(r, monitor_rect(m)));
        if let Some(m) = mon.filter(|_| r.w >= 32 && r.h >= 32) {
            let scale = m.scale_factor();
            // Cửa sổ chính bản cũ hẹp (460 px): nới lên cỡ mới, kẹp trong màn hình.
            if w.label() == "main" && (r.w as f64) < MAIN_MIN_W * scale {
                let area = monitor_rect(m);
                let nw = ((MAIN_SIZE.0 * scale) as u32).min(area.w);
                let nh = ((MAIN_SIZE.1 * scale) as u32).min(area.h);
                let x = r.x.clamp(area.x, area.x + (area.w - nw) as i32);
                let y = r.y.clamp(area.y, area.y + (area.h - nh) as i32);
                let _ = w.set_size(PhysicalSize::new(nw, nh));
                let _ = w.set_position(PhysicalPosition::new(x, y));
                return;
            }
            // Bản cũ cho kéo rộng bảng Trade: chỉ giữ vị trí, bề rộng về cỡ cố định.
            let width = if w.label() == "trade" { (def_size("trade").0 * scale).round() as u32 } else { r.w };
            let _ = w.set_size(PhysicalSize::new(width, r.h));
            let _ = w.set_position(PhysicalPosition::new(r.x, r.y));
            return;
        }
    }
    place_default(app, w);
}

/// Đưa `main` và mọi bảng đã tạo về cỡ, vị trí mặc định (thanh nút tự co nên giữ cỡ).
pub fn reset_positions(app: &AppHandle) {
    for label in std::iter::once("main").chain(DEFS.iter().map(|d| d.id)) {
        if let Some(w) = app.get_webview_window(label) {
            if label != "bar" {
                let (dw, dh) = def_size(label);
                let _ = w.set_size(tauri::LogicalSize::new(dw, dh));
            }
            place_default(app, &w);
        }
    }
}

/// Thế hệ debounce theo nhãn.
static SAVE_GEN: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

fn next_gen(label: &str) -> u64 {
    let mut g = SAVE_GEN.lock().unwrap();
    let n = g.entry(label.to_owned()).or_default();
    *n += 1;
    *n
}

/// Move/Resize của `main` và các bảng: debounce 500 ms rồi lưu vị trí + kích thước vào config.
pub fn schedule_save_rect(app: &AppHandle, label: &str) {
    if label != "main" && find(label).is_none() {
        return;
    }
    let my = next_gen(label);
    let (app, label) = (app.clone(), label.to_owned());
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        if SAVE_GEN.lock().unwrap().get(&label) != Some(&my) {
            return;
        }
        let Some(w) = app.get_webview_window(&label) else {
            return;
        };
        if w.is_minimized().unwrap_or(false) {
            return;
        }
        let (Ok(p), Ok(s)) = (w.outer_position(), w.outer_size()) else {
            return;
        };
        if s.width == 0 || s.height == 0 || p.x <= -30000 || p.y <= -30000 {
            return;
        }
        let rect = Rect { x: p.x, y: p.y, w: s.width, h: s.height };
        let state = app.state::<AppState>();
        let mut c = state.config.lock().unwrap();
        let slot = if label == "main" { &mut c.windows.main } else { &mut c.panels.entry(label).or_default().rect };
        if *slot != Some(rect) {
            *slot = Some(rect);
            let _ = c.save(&state.config_path);
        }
    });
}

// Bảng không nhận focus chỉ được điều khiển bằng các hàm Win32 dưới đây. KHÔNG gọi `show`, `hide`, `set_always_on_top`,
// `set_focusable`, `set_ignore_cursor_events` của tauri cho chúng: mỗi lần đổi cờ, tao gọi lại ShowWindow(SW_SHOW) và
// giật foreground khỏi game (đo bằng app thật 22/12/2026).

fn raw_hwnd(w: &WebviewWindow) -> Result<windows_sys::Win32::Foundation::HWND, String> {
    w.hwnd().map(|h| h.0 as _).map_err(|e| e.to_string())
}

/// Hiện cửa sổ mà không lấy foreground của game. Không gọi từ luồng chính.
pub fn show_inactive(w: &WebviewWindow) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
    let hwnd = raw_hwnd(w)?;
    // SAFETY: hwnd của cửa sổ do app tạo, chỉ đổi trạng thái hiện.
    unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
    Ok(())
}

/// Ẩn cửa sổ dù nó được hiện bằng tauri hay bằng `show_inactive` (tauri không biết lần hiện đó).
pub fn hide_any(w: &WebviewWindow) {
    if find(w.label()).is_none_or(|d| d.focusable) {
        let _ = w.hide();
    }
    hide_inactive(w);
}

/// Ẩn cửa sổ được hiện bằng `show_inactive` hay `show_at`.
pub fn hide_inactive(w: &WebviewWindow) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    if let Ok(hwnd) = raw_hwnd(w) {
        // SAFETY: như `show_inactive`.
        unsafe { ShowWindow(hwnd, SW_HIDE) };
    }
}

/// Đặt chỗ, cỡ và hiện trên cùng trong một lần gọi, không lấy foreground. Không gọi từ luồng chính.
pub fn show_at(w: &WebviewWindow, (x, y): (i32, i32), (width, height): (i32, i32)) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW};
    // SAFETY: hwnd của app; chỉ đổi chỗ, cỡ và trạng thái hiện.
    unsafe { SetWindowPos(raw_hwnd(w)?, HWND_TOPMOST, x, y, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW) };
    Ok(())
}

pub fn set_on_top(w: &WebviewWindow, on: bool) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    if find(w.label()).is_none_or(|d| d.focusable) {
        return w.set_always_on_top(on).map_err(|e| e.to_string());
    }
    let after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
    // SAFETY: hwnd của app; chỉ đổi thứ tự xếp.
    unsafe { SetWindowPos(raw_hwnd(w)?, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    Ok(())
}

/// Bật/tắt bit kiểu mở rộng mà không kích hoạt cửa sổ.
fn set_ex_style(w: &WebviewWindow, bits: u32, on: bool) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SWP_NOZORDER,
    };
    let hwnd = raw_hwnd(w)?;
    // SAFETY: hwnd của app; đọc và ghi kiểu cửa sổ của chính mình.
    unsafe {
        let old = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new = if on { old | bits as isize } else { old & !(bits as isize) };
        if new != old {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new);
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
            SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, 0, 0, flags);
        }
    }
    Ok(())
}

/// Khoá/mở việc cửa sổ nhận tiêu điểm khi bấm vào nó.
pub fn set_no_activate(w: &WebviewWindow, on: bool) -> Result<(), String> {
    set_ex_style(w, windows_sys::Win32::UI::WindowsAndMessaging::WS_EX_NOACTIVATE, on)
}

/// Cửa sổ không giành tiêu điểm của game: bảng không nhận focus, và Kiểm giá lúc đang chơi.
fn borrows_keyboard(app: &AppHandle, label: &str) -> bool {
    find(label).map_or_else(|| label == crate::itemwin::LABEL && crate::itemwin::passive(app), |d| !d.focusable)
}

/// Tạo cửa sổ của bảng nếu chưa có. Chỉ gọi khi đang giữ `SHOWN` (chống tạo hai lần), không gọi từ luồng chính.
fn ensure(app: &AppHandle, d: &PanelDef) -> Result<WebviewWindow, String> {
    if let Some(w) = app.get_webview_window(d.id) {
        return Ok(w);
    }
    let (on_top, rect) = {
        let st = app.state::<AppState>();
        let c = st.config.lock().unwrap();
        (c.always_on_top, c.panels.get(d.id).and_then(|p| p.rect))
    };
    let mut b = WebviewWindowBuilder::new(app, d.id, WebviewUrl::App("index.html".into()))
        .title(crate::lang::t(d.title))
        .inner_size(d.w, d.h)
        .transparent(true)
        .decorations(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .focused(false)
        // false = WS_EX_NOACTIVATE: bấm vào bảng không làm game mất foreground. Chỉ `set_keyboard` tạm bỏ.
        .focusable(d.focusable)
        .always_on_top(on_top)
        .resizable(d.resizable);
    if d.resizable {
        b = b.min_inner_size(d.min_w, d.min_h);
    }
    let w = b.build().map_err(|e| e.to_string())?;
    restore_window(app, &w, rect);
    Ok(w)
}

// ---------- trạng thái ----------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelView {
    pub id: &'static str,
    pub title: &'static str,
    pub hotkey: Option<String>,
    pub open: bool,
    pub visible: bool,
    pub pinned: bool,
    pub click_through: bool,
    pub text_mode: bool,
}

fn views(app: &AppHandle, shown: &HashSet<&'static str>) -> Vec<PanelView> {
    let st = app.state::<AppState>();
    let c = st.config.lock().unwrap();
    DEFS.iter()
        .map(|d| {
            let p = c.panels.get(d.id).cloned().unwrap_or_default();
            PanelView {
                id: d.id,
                title: d.title,
                hotkey: c.hotkeys.get(d.id).filter(|k| !k.is_empty()).cloned(),
                // Trade: nút sáng theo Bật/Tắt; bảng chỉ hiện khi có tin.
                open: if d.id == "trade" { c.trade_auto_open } else { p.open },
                visible: shown.contains(d.id),
                pinned: p.pinned,
                click_through: p.click_through,
                text_mode: p.text_mode,
            }
        })
        .collect()
}

fn current_views(app: &AppHandle) -> Vec<PanelView> {
    let shown = SHOWN.lock().unwrap().clone().unwrap_or_default();
    views(app, &shown)
}

pub fn emit_changed(app: &AppHandle) {
    let _ = app.emit("panels-changed", current_views(app));
}

/// Áp luật hiện cho mọi bảng; tạo cửa sổ khi lần đầu cần hiện. Không gọi từ luồng chính.
pub fn apply(app: &AppHandle) {
    let mut guard = SHOWN.lock().unwrap();
    let shown = guard.get_or_insert_with(HashSet::new);
    let st = app.state::<AppState>();
    let (panels, auto_hide, ready) = {
        let c = st.config.lock().unwrap();
        (c.panels.clone(), c.auto_hide_panels, c.disclosure_accepted_at.is_some() && c.setup_done)
    };
    let paused = *st.paused.lock().unwrap();
    let context_ok = CONTEXT_OK.load(Ordering::Relaxed);
    let mut changed = false;
    for d in &DEFS {
        let p = panels.get(d.id).cloned().unwrap_or_default();
        let open = p.open && (d.id != "bar" || ready);
        let want = should_show(open, paused, p.pinned, auto_hide, context_ok);
        if want == shown.contains(d.id) || (want && FAILED.lock().unwrap().contains(&d.id)) {
            continue;
        }
        if want {
            match ensure(app, d).and_then(|w| if d.focusable { w.show().map_err(|e| e.to_string()) } else { show_inactive(&w) }) {
                Ok(()) => {
                    shown.insert(d.id);
                    changed = true;
                }
                Err(e) => {
                    log_line(app, &format!("không mở được bảng {}: {e}", d.id));
                    FAILED.lock().unwrap().push(d.id);
                }
            }
        } else {
            if let Some(w) = app.get_webview_window(d.id) {
                hide_any(&w);
            }
            shown.remove(d.id);
            changed = true;
        }
    }
    if changed {
        let list = views(app, shown);
        drop(guard);
        let _ = app.emit("panels-changed", list);
    }
}

/// Sửa cấu hình một bảng, lưu, áp luật và báo giao diện.
fn update(app: &AppHandle, id: &str, f: impl FnOnce(&mut PanelCfg)) -> Result<(), String> {
    let d = known(id)?;
    {
        let st = app.state::<AppState>();
        let mut c = st.config.lock().unwrap();
        let p = c.panels.entry(d.id.to_owned()).or_default();
        let old = p.clone();
        f(p);
        if *p != old {
            c.save(&st.config_path)?;
        }
    }
    FAILED.lock().unwrap().retain(|x| *x != d.id);
    apply(app);
    emit_changed(app);
    Ok(())
}

pub fn open(app: &AppHandle, id: &str, view: Option<String>) -> Result<(), String> {
    let d = known(id)?;
    if let Some(v) = &view {
        NAV.lock().unwrap().insert(d.id.to_owned(), v.clone());
    }
    update(app, id, |p| p.open = true)?;
    if let Some(v) = view {
        let _ = app.emit_to(d.id, "panel-nav", serde_json::json!({ "view": v }));
    }
    if d.focusable {
        if let Some(w) = app.get_webview_window(d.id) {
            let _ = w.set_focus();
        }
    }
    Ok(())
}

pub fn close(app: &AppHandle, id: &str) -> Result<(), String> {
    update(app, id, |p| p.open = false)
}

pub fn toggle(app: &AppHandle, id: &str) -> Result<(), String> {
    if id == "trade" {
        return crate::tradelog::toggle_mode(app);
    }
    let open_now = {
        let st = app.state::<AppState>();
        let c = st.config.lock().unwrap();
        c.panels.get(id).is_some_and(|p| p.open)
    };
    if open_now {
        close(app, id)
    } else {
        open(app, id, None)
    }
}

/// Luật theo vùng cho bảng Nhiệm vụ; bảng ghim thì không đụng.
pub fn zone_quest(app: &AppHandle, show: bool) {
    let pinned = {
        let st = app.state::<AppState>();
        let c = st.config.lock().unwrap();
        c.panels.get("quest").is_some_and(|p| p.pinned)
    };
    if !pinned {
        if let Err(e) = update(app, "quest", |p| p.open = show) {
            log_line(app, &format!("bảng quest: {e}"));
        }
    }
}

/// `search` mất focus thì đóng. Gọi từ luồng chính → đẩy sang luồng riêng.
pub fn search_blurred(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        // Chờ qua các lần mất/được focus giữa cửa sổ và webview con.
        std::thread::sleep(Duration::from_millis(150));
        let Some(w) = app.get_webview_window("search") else { return };
        let focused = w.hwnd().is_ok_and(|h| h.0 as isize == foreground_hwnd() as isize);
        if !focused {
            let _ = close(&app, "search");
        }
    });
}

/// Bảng không nhận focus vẫn có ô nhập: người dùng bấm vào ô thì tạm cho bảng nhận bàn phím, xong thì khoá lại
/// và trả foreground cho game nếu bảng còn đang giữ. Không gọi từ luồng chính.
fn set_keyboard(app: &AppHandle, label: &str, on: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
    if !borrows_keyboard(app, label) {
        return;
    }
    let Some(w) = app.get_webview_window(label) else { return };
    if on {
        let _ = set_no_activate(&w, false);
        if let Ok(hwnd) = raw_hwnd(&w) {
            // SAFETY: hwnd của app, người dùng vừa bấm vào nó.
            if unsafe { SetForegroundWindow(hwnd) } == 0 {
                let _ = w.set_focus();
            }
        }
        return;
    }
    let holding = w.hwnd().is_ok_and(|h| h.0 as isize == foreground_hwnd() as isize);
    let _ = set_no_activate(&w, true);
    if holding {
        crate::copy::focus_game();
    }
}

/// Bảng mất focus theo cách nào cũng khoá lại (vd người dùng bấm thẳng vào game).
pub fn keyboard_lost(app: &AppHandle, label: &str) {
    if borrows_keyboard(app, label) {
        let (app, label) = (app.clone(), label.to_owned());
        std::thread::spawn(move || {
            // Chờ qua lần chuyển focus giữa cửa sổ và webview con.
            std::thread::sleep(Duration::from_millis(150));
            let still = app
                .get_webview_window(&label)
                .and_then(|w| w.hwnd().ok())
                .is_some_and(|h| h.0 as isize == foreground_hwnd() as isize);
            if !still {
                set_keyboard(&app, &label, false);
            }
        });
    }
}

// ---------- lệnh ----------

#[tauri::command]
pub async fn panel_keyboard(on: bool, window: tauri::Window) {
    set_keyboard(window.app_handle(), window.label(), on);
}

#[tauri::command]
pub async fn panels_state(app: AppHandle) -> Vec<PanelView> {
    current_views(&app)
}

#[tauri::command]
pub async fn panel_toggle(id: String, app: AppHandle) -> Result<(), String> {
    toggle(&app, &id)
}

#[tauri::command]
pub async fn panel_open(id: String, view: Option<String>, app: AppHandle) -> Result<(), String> {
    open(&app, &id, view)
}

#[tauri::command]
pub async fn panel_close(id: String, app: AppHandle) -> Result<(), String> {
    close(&app, &id)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelPatch {
    pinned: Option<bool>,
    click_through: Option<bool>,
    text_mode: Option<bool>,
}

#[tauri::command]
pub async fn panel_set(id: String, patch: PanelPatch, app: AppHandle) -> Result<(), String> {
    if id == "trade" && patch.pinned == Some(true) {
        crate::tradelog::set_mode(&app, true)?;
    }
    update(&app, &id, |p| {
        if let Some(v) = patch.pinned {
            p.pinned = v;
            p.open |= v;
        }
        p.click_through = patch.click_through.unwrap_or(p.click_through);
        p.text_mode = patch.text_mode.unwrap_or(p.text_mode);
    })
}

#[tauri::command]
pub fn panel_hit_rects(window: tauri::Window, rects: Vec<[f64; 4]>) {
    let clean: Vec<[f64; 4]> =
        rects.into_iter().filter(|r| r.iter().all(|v| v.is_finite()) && r[2] > 0.0 && r[3] > 0.0).take(8).collect();
    HIT_RECTS.lock().unwrap().insert(window.label().to_owned(), clean);
    RESEND_MODE.lock().unwrap().push(window.label().to_owned());
}

#[tauri::command]
pub fn panel_take_nav(window: tauri::Window) -> Option<String> {
    RESEND_MODE.lock().unwrap().push(window.label().to_owned());
    NAV.lock().unwrap().remove(window.label())
}

// ---------- giám sát ----------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fg {
    Game,
    App,
    Other,
}

pub fn foreground_hwnd() -> windows_sys::Win32::Foundation::HWND {
    // SAFETY: không tham số.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }
}

fn foreground() -> Fg {
    if crate::copy::game_is_foreground() {
        return Fg::Game;
    }
    let mut pid = 0u32;
    // SAFETY: pid là biến hợp lệ trên stack; hwnd null thì hàm trả 0.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(foreground_hwnd(), &mut pid) };
    if pid == std::process::id() {
        Fg::App
    } else {
        Fg::Other
    }
}

pub fn cursor_pos() -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT { x: 0, y: 0 };
    // SAFETY: con trỏ tới POINT hợp lệ trên stack.
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}

/// Chế độ chữ và chuột xuyên cho các bảng không nhận focus đang hiện; chỉ gọi API khi trạng thái đổi.
fn mouse(app: &AppHandle, game: bool, last_compact: &mut HashMap<&str, bool>, last_ignore: &mut HashMap<&str, bool>) {
    for label in std::mem::take(&mut *RESEND_MODE.lock().unwrap()) {
        last_compact.remove(label.as_str());
    }
    let shown = SHOWN.lock().unwrap().clone().unwrap_or_default();
    let panels = app.state::<AppState>().config.lock().unwrap().panels.clone();
    for d in DEFS.iter().filter(|d| !d.focusable && shown.contains(d.id)) {
        let Some(w) = app.get_webview_window(d.id) else { continue };
        let p = panels.get(d.id).cloned().unwrap_or_default();
        let compact = p.text_mode && game;
        if last_compact.get(d.id) != Some(&compact) {
            let _ = app.emit_to(d.id, "panel-mode", serde_json::json!({ "compact": compact }));
            last_compact.insert(d.id, compact);
        }
        let ignore = if !compact && !(p.click_through && game) {
            false
        } else {
            let (Ok(pos), Ok(size), Ok(inner), Ok(scale), Some(cur)) =
                (w.outer_position(), w.outer_size(), w.inner_position(), w.scale_factor(), cursor_pos())
            else {
                continue;
            };
            // Chế độ chữ: chỉ vùng giao diện gửi lên nhận chuột; còn lại thêm thanh tiêu đề.
            let header = if compact { 0 } else { (HEADER_CSS_PX * scale).round() as i32 };
            let rects = HIT_RECTS.lock().unwrap().get(d.id).cloned().unwrap_or_default();
            !in_header(cur, (pos.x, pos.y), size.width, header) && !in_rects(cur, (inner.x, inner.y), scale, &rects)
        };
        // Cửa sổ mới tạo đang nhận chuột → không cần gọi khi `ignore` = false.
        if last_ignore.get(d.id).copied().unwrap_or(false) != ignore && set_ex_style(&w, CLICK_THROUGH, ignore).is_ok() {
            last_ignore.insert(d.id, ignore);
        }
    }
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let (mut hide, mut keys) = (Debounce::default(), Debounce::default());
        let (mut last_compact, mut last_ignore) = (HashMap::new(), HashMap::new());
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let fg = foreground();
            let running = fg == Fg::Game || crate::copy::game_is_running();
            let now = Instant::now();
            CONTEXT_OK.store(!hide.update(running && fg == Fg::Other, now), Ordering::Relaxed);
            let only_in_game = app.state::<AppState>().config.lock().unwrap().hotkeys_only_in_game;
            hotkeys::set_suspended(&app, keys.update(fg == Fg::Other, now) && only_in_game);
            apply(&app);
            mouse(&app, fg == Fg::Game, &mut last_compact, &mut last_ignore);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_rects_in_css_px() {
        let r = [[10.0, 50.0, 100.0, 40.0]];
        assert!(in_rects((100 + 30, 200 + 120), (100, 200), 2.0, &r)); // css (15, 60)
        assert!(!in_rects((100 + 30, 200 + 200), (100, 200), 2.0, &r)); // css (15, 100)
        assert!(!in_rects((105, 205), (100, 200), 1.0, &[]));
    }

    #[test]
    fn header_strip_only() {
        assert!(in_header((110, 105), (100, 100), 320, 34));
        assert!(!in_header((110, 134), (100, 100), 320, 34));
        assert!(!in_header((99, 110), (100, 100), 320, 34));
        assert!(!in_header((420, 110), (100, 100), 320, 34));
    }

    #[test]
    fn show_rule_truth_table() {
        for n in 0..32u8 {
            let [open, paused, pinned, auto_hide, ok] = [0, 1, 2, 3, 4].map(|b| n & (1 << b) != 0);
            let want = match (open, paused) {
                (true, false) => pinned || !auto_hide || ok,
                _ => false,
            };
            assert_eq!(should_show(open, paused, pinned, auto_hide, ok), want, "{n:05b}");
        }
        assert!(should_show(true, false, false, true, true));
        assert!(!should_show(true, false, false, true, false));
        assert!(should_show(true, false, true, true, false));
        assert!(should_show(true, false, false, false, false));
        assert!(!should_show(true, true, true, false, true));
    }

    #[test]
    fn debounce_delays_only_bad() {
        let (mut d, t) = (Debounce::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        assert!(!d.update(true, at(0)));
        assert!(!d.update(true, at(399)));
        assert!(d.update(true, at(400)));
        assert!(!d.update(false, at(401)));
        assert!(!d.update(true, at(500)));
    }

    #[test]
    fn only_pinned_and_bar_reopen() {
        let p = |open, pinned| PanelCfg { open, pinned, ..Default::default() };
        let mut m: BTreeMap<String, PanelCfg> =
            [("bar", p(true, false)), ("quest", p(true, false)), ("atlas", p(true, true)), ("trade", p(false, true))]
                .map(|(k, v)| (k.to_owned(), v))
                .into();
        reset_open_on_start(&mut m);
        assert_eq!(["bar", "quest", "atlas", "trade"].map(|k| m[k].open), [true, false, true, false]);
    }

    #[test]
    fn default_positions_stay_on_screen() {
        let mon = Rect { x: 1920, y: 0, w: 1920, h: 1080 };
        assert_eq!(default_pos("main", mon, (900, 640), 1.0), (1920 + 1920 - 924, 24));
        assert_eq!(default_pos("quest", mon, (400, 380), 1.0), (1920 + 1920 - 496, 120));
        assert_eq!(default_pos("search", mon, (560, 420), 1.0), (1920 + 680, 194));
        assert_eq!(default_pos("shop", mon, (1000, 700), 1.0), (1920 + 460, 190));
        let shop = find("shop").unwrap();
        assert!(shop.focusable && (shop.w, shop.h, shop.min_w, shop.min_h) == (1000.0, 700.0, 640.0, 420.0));
        assert_eq!(default_pos("atlas", mon, (3000, 2000), 1.0), (1920, 0));
    }
}
