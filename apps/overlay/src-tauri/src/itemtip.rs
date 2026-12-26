// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng so một tin với món đang xem: cửa sổ nhỏ đứng cạnh Kiểm giá, không bao giờ đè lên nó và không lấy tiêu điểm.
//! Trang Kiểm giá gửi dữ liệu → cửa sổ này vẽ, tự đo rồi gọi `item_tip_place` → đặt chỗ và hiện.

use crate::itemwin::{self, inside, rect_of, Box4};
use crate::panels;
use serde::Serialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows_sys::Win32::Foundation::HWND;

pub const LABEL: &str = "itemtip";
/// Rời hàng: chờ chừng này để kịp đưa chuột sang bảng.
const LINGER: Duration = Duration::from_millis(250);
/// Khe giữa hai cửa sổ (px trang).
const GAP: f64 = 4.0;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TipView {
    seq: u64,
    data: serde_json::Value,
    /// Chỗ trống bên cạnh (px trang): bảng không được rộng hơn.
    room: f64,
}

struct Tip {
    /// Số của lần hiện hoặc ẩn mới nhất, do trang Kiểm giá đếm: các lệnh chạy song song nên có thể tới sai thứ tự.
    seq: u64,
    view: Option<TipView>,
    /// Đỉnh của hàng đang trỏ (px màn hình).
    row: i32,
    /// Đã rời hàng: tới giờ này thì ẩn.
    leave: Option<Instant>,
    watching: bool,
}
impl Tip {
    /// Lệnh số `seq` có còn mới không; còn thì ghi nhận.
    fn newest(&mut self, seq: u64) -> bool {
        let ok = seq > self.seq;
        self.seq = self.seq.max(seq);
        ok
    }
}
static TIP: Mutex<Tip> = Mutex::new(Tip { seq: 0, view: None, row: 0, leave: None, watching: false });

/// Bên còn nhiều chỗ hơn: (mép trái và mép phải của khoảng trống, bảng nằm bên trái).
fn free_side(item: Box4, screen: Box4, gap: i32) -> (i32, i32, bool) {
    let (left, right) = (item.0 - screen.0, screen.2 - item.2);
    if left > right {
        (screen.0, item.0 - gap, true)
    } else {
        (item.2 + gap, screen.2, false)
    }
}

/// Bảng sát cạnh Kiểm giá, đỉnh ngang hàng đang trỏ, kẹp trong màn hình.
fn spot(item: Box4, screen: Box4, gap: i32, row: i32, (w, h): (i32, i32)) -> (i32, i32) {
    let (from, to, left) = free_side(item, screen, gap);
    (if left { to - w } else { from }, row.min(screen.3 - h).max(screen.1))
}

/// Giờ ẩn mới: chuột còn trên bảng thì lùi lại. `None` = đang trỏ một hàng.
fn next_leave(leave: Option<Instant>, over: bool, now: Instant) -> Option<Instant> {
    leave.map(|t| if over { now + LINGER } else { t })
}

/// Khung Kiểm giá, màn hình chứa nó và tỉ lệ.
fn around(app: &AppHandle) -> Option<(Box4, Box4, f64)> {
    let w = app.get_webview_window(itemwin::LABEL)?;
    let m = w.current_monitor().ok()??;
    let (p, s) = (m.position(), m.size());
    let screen = (p.x, p.y, p.x + s.width as i32, p.y + s.height as i32);
    Some((rect_of(w.hwnd().ok()?.0 as HWND), screen, m.scale_factor()))
}

fn ensure(app: &AppHandle) -> Result<WebviewWindow, String> {
    static ONE: Mutex<()> = Mutex::new(());
    let _g = ONE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(w) = app.get_webview_window(LABEL) {
        return Ok(w);
    }
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("VPoe2 - Compare")
        .inner_size(440.0, 300.0)
        .transparent(true)
        .decorations(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .focused(false)
        .focusable(false)
        .always_on_top(true)
        .resizable(false)
        .build()
        .map_err(|e| e.to_string())
}

/// Có kết quả tìm: tạo sẵn cửa sổ để lần trỏ đầu tiên hiện ngay.
#[tauri::command]
pub async fn item_tip_warm(app: AppHandle) -> Result<(), String> {
    ensure(&app).map(|_| ())
}

/// `top`: đỉnh của hàng trong cửa sổ Kiểm giá (px cửa sổ).
#[tauri::command]
pub async fn item_tip_show(seq: u64, data: serde_json::Value, top: f64, app: AppHandle) -> Result<(), String> {
    let (item, screen, scale) = around(&app).ok_or("chưa có cửa sổ Kiểm giá")?;
    let (from, to, _) = free_side(item, screen, (GAP * scale) as i32);
    let view = {
        let mut t = TIP.lock().unwrap();
        if !t.newest(seq) {
            return Ok(());
        }
        t.row = item.1 + (top * scale) as i32;
        t.leave = None;
        let view = TipView { seq, data, room: f64::from(to - from) / scale };
        t.view = Some(view.clone());
        view
    };
    ensure(&app)?;
    app.emit_to(LABEL, "item-tip", view).map_err(|e| e.to_string())
}

// Mọi lệnh ở đây đều `async`: lệnh đồng bộ chạy trên luồng chính, chờ `TIP` lúc `item_tip_place` đang nhờ luồng chính
// đặt cửa sổ là khoá chết.

/// Trang vừa nạp xong: lấy bảng đang chờ hiện.
#[tauri::command]
pub async fn item_tip_take() -> Option<TipView> {
    TIP.lock().unwrap().view.clone()
}

/// Rời hàng: ẩn sau một nhịp, trừ khi chuột đang ở trên bảng.
#[tauri::command]
pub async fn item_tip_hide(seq: u64) {
    let mut t = TIP.lock().unwrap();
    if t.newest(seq) && t.leave.is_none() {
        t.leave = Some(Instant::now() + LINGER);
    }
}

/// Trang đã vẽ xong bảng `seq`, cỡ `w` × `h` (px cửa sổ): đặt chỗ rồi hiện.
#[tauri::command]
pub async fn item_tip_place(seq: u64, w: f64, h: f64, app: AppHandle) -> Result<(), String> {
    let (item, screen, scale) = around(&app).ok_or("chưa có cửa sổ Kiểm giá")?;
    let win = app.get_webview_window(LABEL).ok_or("chưa có bảng so")?;
    let mut t = TIP.lock().unwrap();
    if t.seq != seq || t.view.is_none() || !item_open(&app) {
        return Ok(()); // đã trỏ sang hàng khác hoặc đã rời đi
    }
    let size = ((w * scale).ceil() as i32, (h * scale).ceil() as i32);
    panels::show_at(&win, spot(item, screen, (GAP * scale) as i32, t.row, size), size)?;
    if !t.watching {
        t.watching = true;
        std::thread::spawn(move || watch(&app, &win));
    }
    Ok(())
}

fn item_open(app: &AppHandle) -> bool {
    app.get_webview_window(itemwin::LABEL).is_some_and(|w| w.is_visible().unwrap_or(false))
}

/// Ẩn khi đã rời hàng, hoặc khi Kiểm giá đóng hay bị kéo đi.
fn watch(app: &AppHandle, win: &WebviewWindow) {
    let start = around(app).map(|a| (a.0 .0, a.0 .1));
    loop {
        std::thread::sleep(Duration::from_millis(30));
        let now = Instant::now();
        let over = win.hwnd().is_ok_and(|h| panels::cursor_pos().is_some_and(|p| inside(p, rect_of(h.0 as HWND))));
        let moved = around(app).map(|a| (a.0 .0, a.0 .1)) != start;
        let open = item_open(app);
        let mut t = TIP.lock().unwrap();
        t.leave = next_leave(t.leave, over, now);
        if !open || moved || t.leave.is_some_and(|at| now >= at) {
            panels::hide_inactive(win);
            t.view = None;
            t.watching = false;
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCREEN: Box4 = (0, 0, 1920, 1080);

    #[test]
    fn stands_beside_the_price_window_never_on_it() {
        // Cạnh Inventory: bên trái rộng hơn. Cạnh Stash: bên phải.
        assert_eq!(spot((734, 200, 1254, 900), SCREEN, 4, 500, (440, 300)), (734 - 4 - 440, 500));
        assert_eq!(spot((666, 200, 1186, 900), SCREEN, 4, 500, (440, 300)), (1190, 500));
        // Hàng gần đáy màn hình: đẩy lên cho đủ chỗ.
        assert_eq!(spot((666, 200, 1186, 1070), SCREEN, 4, 1000, (440, 300)), (1190, 780));
        // Màn hình thứ hai.
        assert_eq!(spot((2654, 200, 3174, 900), (1920, 0, 3840, 1080), 4, 500, (440, 300)), (2654 - 444, 500));
        for x in (0..1400).step_by(50) {
            let item = (x, 200, x + 520, 900);
            let (from, to, _) = free_side(item, SCREEN, 4);
            let (tx, _) = spot(item, SCREEN, 4, 500, (440.min(to - from), 300));
            assert!(tx + 440 <= item.0 || tx >= item.2, "đè lên Kiểm giá khi x = {x}");
            assert!(tx >= 0 && tx + 440 <= 1920);
        }
    }

    #[test]
    fn a_late_show_does_not_undo_a_hide() {
        let mut t = Tip { seq: 0, view: None, row: 0, leave: None, watching: false };
        assert!(t.newest(5)); // hiện
        assert!(t.newest(7)); // ẩn, tới trước lần hiện số 6
        assert!(!t.newest(6));
        assert_eq!(t.seq, 7);
    }

    #[test]
    fn stays_while_the_mouse_is_on_it() {
        let now = Instant::now();
        assert_eq!(next_leave(None, false, now), None); // đang trỏ một hàng
        assert_eq!(next_leave(Some(now), false, now), Some(now));
        assert_eq!(next_leave(Some(now), true, now), Some(now + LINGER));
    }
}
