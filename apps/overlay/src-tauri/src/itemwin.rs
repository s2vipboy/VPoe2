// SPDX-License-Identifier: GPL-3.0-or-later
//! Cửa sổ Kiểm giá (Alt+E) khi đang chơi: hiện cạnh khung Inventory/Stash mà không lấy tiêu điểm của game,
//! rồi tự đóng khi người chơi bấm vào game, bấm Esc hoặc rời game. Chỉ xem trạng thái chuột, phím Esc lúc cửa sổ đang hiện;
//! không gửi gì vào game.

use crate::{panels, AppState};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, WebviewWindow};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, GetWindowRect, WindowFromPoint, GA_ROOT};

pub const LABEL: &str = "item";
/// Cửa sổ vừa đổi cỡ dưới chuột: cú bấm trong khoảng này là bấm hụt, không phải bấm ra ngoài.
const GRACE: Duration = Duration::from_secs(1);
/// Lượt theo dõi hiện tại; mở lại thì lượt cũ tự thôi.
static WATCH: AtomicU64 = AtomicU64::new(0);

pub type Box4 = (i32, i32, i32, i32); // trái, trên, phải, dưới

/// Khung Inventory và Stash của game rộng 370/600 chiều cao màn hình, sát mép phải và mép trái (số của LazyPoe2).
fn side_panel(height: i32) -> i32 {
    height * 370 / 600
}

/// Chỗ đặt cửa sổ `size` để không che món dưới con trỏ: trỏ vào khung bên nào thì đứng sát cạnh trong của khung đó.
/// `None` = con trỏ ở giữa màn hình, đặt cạnh con trỏ như thường.
fn beside(cursor: (i32, i32), game: Box4, width: i32) -> Option<i32> {
    let panel = side_panel(game.3 - game.1);
    if game.2 - game.0 < 2 * panel || !(game.0..game.2).contains(&cursor.0) {
        return None;
    }
    if cursor.0 >= game.2 - panel {
        Some((game.2 - panel - width).max(game.0))
    } else if cursor.0 < game.0 + panel {
        Some((game.0 + panel).min(game.2 - width))
    } else {
        None
    }
}

/// Đặt cửa sổ cạnh khung Inventory/Stash đang trỏ, không thì cạnh con trỏ (x+24, y-40); kẹp trong màn hình chứa con trỏ.
pub fn place(app: &AppHandle, w: &WebviewWindow) {
    let Some(cur) = panels::cursor_pos() else { return };
    let mons = app.available_monitors().unwrap_or_default();
    let mon = mons.iter().find(|m| {
        let (p, s) = (m.position(), m.size());
        inside(cur, (p.x, p.y, p.x + s.width as i32, p.y + s.height as i32))
    });
    let scale = mon.map_or(1.0, |m| m.scale_factor());
    let (mut x, mut y) = (cur.0 + (24.0 * scale) as i32, cur.1 - (40.0 * scale) as i32);
    if let (Some(m), Ok(size)) = (mon, w.outer_size()) {
        let (p, s) = (m.position(), m.size());
        let (width, height) = (size.width as i32, size.height as i32);
        x = crate::copy::game_rect().and_then(|g| beside(cur, g, width)).unwrap_or(x);
        x = x.min(p.x + s.width as i32 - width).max(p.x);
        y = y.min(p.y + s.height as i32 - height).max(p.y);
    }
    let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
}

/// Đang dùng kiểu không lấy tiêu điểm: người chơi bật trong Cài đặt và game đang chạy.
pub fn passive(app: &AppHandle) -> bool {
    app.state::<AppState>().config.lock().unwrap().item_keeps_focus && crate::copy::game_is_running()
}

/// Hiện cửa sổ. Không gọi từ luồng chính.
pub fn show(app: &AppHandle, w: &WebviewWindow) {
    if !passive(app) {
        let _ = panels::set_no_activate(w, false);
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = panels::set_no_activate(w, true);
    let _ = panels::show_inactive(w);
    watch(app.clone(), w.clone());
}

/// Báo copy hụt: không lấy tiêu điểm ở cả hai kiểu; đang chơi thì vẫn tự đóng như thường.
pub fn show_notice(app: &AppHandle, w: &WebviewWindow) {
    if passive(app) {
        show(app, w);
    } else {
        let _ = panels::show_inactive(w);
    }
}

/// Kiểu có tiêu điểm: mất tiêu điểm thì đóng (nếu bật trong Cài đặt). Gọi từ luồng chính → đẩy sang luồng riêng.
pub fn blurred(app: &AppHandle, label: &str) {
    if label != LABEL {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        // Chờ qua các lần chuyển tiêu điểm giữa cửa sổ và webview con.
        std::thread::sleep(Duration::from_millis(150));
        let Some(w) = app.get_webview_window(LABEL) else { return };
        let st = app.state::<AppState>();
        let on = st.config.lock().unwrap().close_item_on_blur && !st.item_pinned.load(Ordering::Relaxed);
        let focused = w.hwnd().is_ok_and(|h| h.0 as isize == panels::foreground_hwnd() as isize);
        if on && !focused && !passive(&app) {
            panels::hide_any(&w);
        }
    });
}

fn down(vk: u16) -> bool {
    // SAFETY: chỉ đọc trạng thái một phím.
    unsafe { GetAsyncKeyState(i32::from(vk)) as u16 & 0x8000 != 0 }
}

pub fn rect_of(hwnd: HWND) -> Box4 {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: r hợp lệ trên stack; cửa sổ đã đóng thì r giữ nguyên.
    unsafe { GetWindowRect(hwnd, &mut r) };
    (r.left, r.top, r.right, r.bottom)
}

pub fn inside(p: (i32, i32), r: Box4) -> bool {
    (r.0..r.2).contains(&p.0) && (r.1..r.3).contains(&p.1)
}

/// Cú bấm tại `p` có phải là bấm ra ngoài: nằm trên cửa sổ game và không phải bấm hụt vì cửa sổ vừa đổi cỡ.
fn is_outside(on_game: bool, p: (i32, i32), before: Option<(Box4, Duration)>) -> bool {
    on_game && !before.is_some_and(|(r, ago)| ago < GRACE && inside(p, r))
}

/// Rời game: tiêu điểm sang cửa sổ khác. `start` là cửa sổ đang giữ tiêu điểm lúc mở (có thể không phải game).
fn left_game(fg: isize, item: isize, game: isize, start: isize, had_focus: bool) -> bool {
    fg != 0 && fg != item && fg != game && (had_focus || fg != start)
}

fn watch(app: AppHandle, w: WebviewWindow) {
    let turn = WATCH.fetch_add(1, Ordering::Relaxed) + 1;
    std::thread::spawn(move || {
        let Ok(hwnd) = w.hwnd().map(|h| h.0 as HWND) else { return };
        let start = panels::foreground_hwnd() as isize;
        let (mut click, mut esc, mut had_focus) = (down(VK_LBUTTON), down(VK_ESCAPE), false);
        let mut away = panels::Debounce::default();
        let (mut rect, mut before) = (rect_of(hwnd), None::<(Box4, Instant)>);
        loop {
            std::thread::sleep(Duration::from_millis(10));
            if WATCH.load(Ordering::Relaxed) != turn || !w.is_visible().unwrap_or(false) {
                return;
            }
            let now = Instant::now();
            let r = rect_of(hwnd);
            if r != rect {
                before = Some((rect, now));
                rect = r;
            }
            let game = crate::copy::game_window();
            let fg = panels::foreground_hwnd();
            had_focus |= fg == hwnd;
            let (was_click, was_esc) = (click, esc);
            (click, esc) = (down(VK_LBUTTON), down(VK_ESCAPE));
            let st = app.state::<AppState>();
            if st.item_pinned.load(Ordering::Relaxed) {
                continue;
            }
            // Cửa sổ đang giữ bàn phím thì trang tự lo phím Esc.
            let mut close = esc && !was_esc && fg == game && !game.is_null();
            if st.config.lock().unwrap().close_item_on_blur {
                close |= away.update(left_game(fg as isize, hwnd as isize, game as isize, start, had_focus), now);
                if click && !was_click {
                    if let Some(p) = panels::cursor_pos() {
                        // SAFETY: chỉ hỏi cửa sổ nằm dưới một điểm.
                        let under = unsafe { GetAncestor(WindowFromPoint(POINT { x: p.0, y: p.1 }), GA_ROOT) };
                        close |= is_outside(under == game && !game.is_null(), p, before.map(|(r, t)| (r, now - t)));
                    }
                }
            }
            if close {
                panels::hide_any(&w);
                return;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    const GAME: Box4 = (0, 0, 1920, 1080); // khung bên rộng 666

    #[test]
    fn stands_beside_the_side_panels() {
        assert_eq!(beside((1500, 700), GAME, 480), Some(1254 - 480)); // Inventory
        assert_eq!(beside((300, 400), GAME, 480), Some(666)); // Stash
        assert_eq!(beside((960, 500), GAME, 480), None); // giữa màn hình
        assert_eq!(beside((2500, 500), GAME, 480), None); // màn hình khác
        // Cửa sổ rộng hơn chỗ trống: vẫn nằm trong game.
        assert_eq!(beside((1500, 700), GAME, 1400), Some(0));
        assert_eq!(beside((300, 400), GAME, 1400), Some(520));
        // Màn hình thứ hai và màn hình quá hẹp.
        assert_eq!(beside((3500, 700), (1920, 0, 3840, 1080), 480), Some(1920 + 1254 - 480));
        assert_eq!(beside((900, 700), (0, 0, 1280, 1080), 480), None);
    }

    #[test]
    fn a_click_on_the_game_closes_unless_the_window_just_shrank() {
        let old = (100, 100, 580, 900);
        assert!(is_outside(true, (300, 850), None));
        assert!(!is_outside(true, (300, 850), Some((old, Duration::from_millis(300)))));
        assert!(is_outside(true, (300, 850), Some((old, Duration::from_millis(1200)))));
        assert!(is_outside(true, (900, 850), Some((old, Duration::from_millis(300)))));
        assert!(!is_outside(false, (900, 850), None)); // bấm vào cửa sổ hay danh sách chọn của app
    }

    #[test]
    fn leaving_the_game_closes() {
        let (item, game, other, main) = (1, 2, 3, 4);
        assert!(!left_game(game, item, game, game, false));
        assert!(!left_game(item, item, game, game, true));
        assert!(!left_game(0, item, game, game, true)); // đang chuyển tiêu điểm
        assert!(left_game(other, item, game, game, false));
        // Mở lúc cửa sổ chính đang ở trước: chưa bấm vào Kiểm giá thì không đóng.
        assert!(!left_game(main, item, game, main, false));
        assert!(left_game(main, item, game, main, true));
    }
}
