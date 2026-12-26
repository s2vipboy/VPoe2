// SPDX-License-Identifier: GPL-3.0-or-later
//! Hotkey kiểm đồ: tối đa 1 lần Ctrl+C và 1 lần đọc clipboard mỗi lần bấm (luật GGG, xem spec 05).

use serde::Serialize;
use std::time::Duration;
use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClassNameW, GetClientRect, GetForegroundWindow, GetWindowTextW, SetForegroundWindow,
};

const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;
const VK_LWIN: u16 = 0x5B;
const VK_RWIN: u16 = 0x5C;
const VK_C: u16 = 0x43;

/// Kết quả đọc clipboard cho UI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipRead {
    pub text: String,
    pub item: Option<item_text::ParsedItem>,
    pub error: Option<String>,
}

pub fn is_game_title(class: &str, title: &str) -> bool {
    class == "POEWindowClass" || title.starts_with("Path of Exile 2")
}

/// Cửa sổ foreground là game (class `POEWindowClass` hoặc tiêu đề `Path of Exile 2…`).
pub fn game_is_foreground() -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut cls = [0u16; 128];
        let n = GetClassNameW(hwnd, cls.as_mut_ptr(), cls.len() as i32).max(0) as usize;
        let class = String::from_utf16_lossy(&cls[..n]);
        let mut t = [0u16; 256];
        let m = GetWindowTextW(hwnd, t.as_mut_ptr(), t.len() as i32).max(0) as usize;
        let title = String::from_utf16_lossy(&t[..m]);
        is_game_title(&class, &title)
    }
}

pub fn game_window() -> HWND {
    let class: Vec<u16> = "POEWindowClass\0".encode_utf16().collect();
    unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) }
}

/// Vùng vẽ của game trên màn hình: trái, trên, phải, dưới (điểm ảnh thật). `None` = không có game hoặc đang thu nhỏ.
pub fn game_rect() -> Option<(i32, i32, i32, i32)> {
    let hwnd = game_window();
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut p = POINT { x: 0, y: 0 };
    // SAFETY: r, p hợp lệ trên stack; hwnd null hay đã đóng thì hai hàm trả 0.
    let ok = !hwnd.is_null() && unsafe { GetClientRect(hwnd, &mut r) != 0 && ClientToScreen(hwnd, &mut p) != 0 };
    (ok && r.right > 0 && r.bottom > 0).then_some((p.x, p.y, p.x + r.right, p.y + r.bottom))
}

/// Có cửa sổ game (class `POEWindowClass`) đang tồn tại.
pub fn game_is_running() -> bool {
    !game_window().is_null()
}

/// Đưa cửa sổ game lên foreground, chờ tối đa 300 ms. false = không có game hoặc Windows không cho.
pub fn focus_game() -> bool {
    let hwnd = game_window();
    if hwnd.is_null() {
        return false;
    }
    // SAFETY: hwnd vừa tìm được; cửa sổ đã đóng thì lời gọi chỉ thất bại.
    unsafe { SetForegroundWindow(hwnd) };
    for _ in 0..15 {
        if game_is_foreground() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    game_is_foreground()
}

fn key(vk: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send_inputs(inputs: &[INPUT]) -> bool {
    let n = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
    n as usize == inputs.len()
}

/// Nhả các phím trong `vks` mà người chơi còn giữ, đợi game xử lý.
pub(crate) fn release_held(vks: &[u16]) -> bool {
    let held: Vec<INPUT> =
        vks.iter().filter(|&&vk| unsafe { GetAsyncKeyState(vk as i32) } < 0).map(|&vk| key(vk, true)).collect();
    if held.is_empty() {
        return true;
    }
    if !send_inputs(&held) {
        return false;
    }
    std::thread::sleep(Duration::from_millis(30));
    true
}

/// Một tổ hợp phím: nhấn theo thứ tự, nhả ngược lại.
pub(crate) fn chord(vks: &[u16]) -> bool {
    let down = vks.iter().map(|&vk| key(vk, false));
    let up = vks.iter().rev().map(|&vk| key(vk, true));
    send_inputs(&down.chain(up).collect::<Vec<_>>())
}

/// Clipboard của người dùng, để trả lại sau khi app mượn. File đã copy thì không giữ được.
pub(crate) enum Held {
    Text(String),
    Image(arboard::ImageData<'static>),
    Nothing,
}

pub(crate) fn hold_clipboard() -> Held {
    let Ok(mut c) = arboard::Clipboard::new() else { return Held::Nothing };
    match c.get_text() {
        Ok(t) => Held::Text(t),
        Err(_) => c.get_image().map_or(Held::Nothing, Held::Image),
    }
}

pub(crate) fn return_clipboard(held: Held) {
    let Ok(mut c) = arboard::Clipboard::new() else { return };
    let _ = match held {
        Held::Text(t) => c.set_text(t),
        Held::Image(i) => c.set_image(i),
        Held::Nothing => Ok(()),
    };
}

pub(crate) fn set_clipboard_text(text: &str) -> bool {
    arboard::Clipboard::new().and_then(|mut c| c.set_text(text.to_owned())).is_ok()
}

/// Nhả Shift/Alt/Win đang bị giữ (hotkey Ctrl+Shift+…), rồi gửi đúng 1 tổ hợp: Ctrl+C hoặc Ctrl+Alt+C (advanced).
fn send_ctrl_c(advanced: bool) -> bool {
    // Nhả trước các phím bổ trợ người chơi còn giữ rồi mới gửi tổ hợp copy:
    // gửi chung một lượt thì game có thể vẫn thấy Shift đang giữ → Ctrl+Shift+(Alt+)C không copy.
    if !release_held(&[VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN]) {
        return false;
    }
    if advanced {
        chord(&[VK_CONTROL, VK_MENU, VK_C])
    } else {
        chord(&[VK_CONTROL, VK_C])
    }
}

const TICK: Duration = Duration::from_millis(20);

/// Chờ clipboard đổi (tối đa 1 giây) rồi đứng yên 60 ms: game ghi nhiều định dạng một lượt, đọc ngay thì món dài có thể thiếu chữ.
/// Chỉ xem số thứ tự, không đọc nội dung. false = game không copy gì.
fn wait_copied(before: u32, seq: impl Fn() -> u32, sleep: impl Fn()) -> bool {
    if !(0..50).any(|_| {
        let changed = seq() != before;
        if !changed {
            sleep();
        }
        changed
    }) {
        return false;
    }
    let (mut last, mut still) = (seq(), 0);
    for _ in 0..25 {
        if still == 3 {
            break;
        }
        sleep();
        let now = seq();
        still = if now == last { still + 1 } else { 0 };
        last = now;
    }
    true
}

/// Ctrl+C (hoặc Ctrl+Alt+C nếu `advanced`) trong game rồi đọc clipboard đúng 1 lần (luật GGG: một lần mỗi lần bấm phím).
/// Vì vậy không giữ hộ chữ người dùng đang copy: món nằm lại trong clipboard như khi tự bấm Ctrl+C. `Err(reason)`: `not-game` | `send-failed` | `timeout`.
pub fn copy_item_from_game(advanced: bool) -> Result<ClipRead, &'static str> {
    if !game_is_foreground() {
        return Err("not-game");
    }
    let before = unsafe { GetClipboardSequenceNumber() };
    if !send_ctrl_c(advanced) {
        return Err("send-failed");
    }
    if !wait_copied(before, || unsafe { GetClipboardSequenceNumber() }, || std::thread::sleep(TICK)) {
        return Err("timeout");
    }
    Ok(read_clipboard_once())
}

/// Đọc clipboard text đúng 1 lần và parse.
pub fn read_clipboard_once() -> ClipRead {
    let text = arboard::Clipboard::new().and_then(|mut c| c.get_text());
    match text {
        Err(e) => ClipRead { text: String::new(), item: None, error: Some(format!("không đọc được clipboard: {e}")) },
        Ok(text) => match item_text::parse(&text) {
            Ok(item) => ClipRead { text, item: Some(item), error: None },
            Err(_) => ClipRead { text, item: None, error: Some("Chữ trong clipboard không phải món đồ trong game.".into()) },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_until_the_copy_is_complete() {
        use std::cell::Cell;
        // Số thứ tự clipboard theo từng nhịp 20 ms: đổi ở nhịp 2, còn ghi thêm ở nhịp 4 và 5, rồi yên.
        let at = |seqs: &'static [u32]| {
            let t = Cell::new(0usize);
            let done = wait_copied(7, || seqs[t.get().min(seqs.len() - 1)], || t.set(t.get() + 1));
            (done, t.get())
        };
        assert_eq!(at(&[7, 7, 8, 8, 9, 10]), (true, 8));
        assert_eq!(at(&[8]), (true, 3));
        assert_eq!(at(&[7]), (false, 50));
    }

    #[test]
    fn game_window_detection() {
        assert!(is_game_title("POEWindowClass", "x"));
        assert!(is_game_title("Foo", "Path of Exile 2"));
        assert!(!is_game_title("Chrome_WidgetWin_1", "wiki - Chrome"));
        assert!(!is_game_title("Notepad", "notes.txt"));
    }

    /// Đụng clipboard thật rồi trả lại: `cargo test -p poe2-overlay live_image_comes_back -- --ignored`
    #[test]
    #[ignore]
    fn live_image_comes_back() {
        let mine = hold_clipboard();
        let shot = arboard::ImageData { width: 2, height: 1, bytes: vec![255u8, 0, 0, 255, 0, 0, 255, 255].into() };
        arboard::Clipboard::new().unwrap().set_image(shot.clone()).unwrap();
        let held = hold_clipboard();
        assert!(set_clipboard_text("món đồ"));
        return_clipboard(held);
        let back = arboard::Clipboard::new().unwrap().get_image();
        return_clipboard(mine);
        let back = back.unwrap();
        assert_eq!((back.width, back.height, back.bytes), (2, 1, shot.bytes));
    }
}
