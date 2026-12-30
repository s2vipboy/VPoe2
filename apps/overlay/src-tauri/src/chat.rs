// SPDX-License-Identifier: GPL-3.0-or-later
//! Gửi chat vào game (spec 27 §2).
//!
//! RÀNG BUỘC (luật GGG): chỉ được gọi từ lệnh Tauri do người dùng bấm hoặc handler phím lệnh nhanh.
//! 1 lần bấm = 1 dòng. Không bao giờ gọi theo log, theo giờ hay theo vòng lặp.
//! Log chỉ ghi loại lệnh, không ghi tên hay nội dung.

use crate::copy::{chord, focus_game, game_is_foreground, hold_clipboard, release_held, return_clipboard, set_clipboard_text};
use crate::{log_line, AppState};
use serde::Serialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

const VK_RETURN: u16 = 0x0D;
const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;
const VK_F: u16 = 0x46;
const VK_V: u16 = 0x56;
const VK_LWIN: u16 = 0x5B;
const VK_RWIN: u16 = 0x5C;

const MAX_LINE: usize = 500;
const MAX_STASH: usize = 250;
const MIN_GAP: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, PartialEq)]
pub enum ChatLine {
    /// Một trong các lệnh cho phép, ví dụ "/invite Ten".
    Command(String),
    Whisper { to: String, text: String },
    /// Whisper của chợ, gửi nguyên văn.
    Raw(String),
}

/// Ký tự làm vỡ dòng hoặc điều khiển.
pub(crate) fn has_control(s: &str) -> bool {
    s.chars().any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}')
}

fn valid_name(n: &str) -> bool {
    !n.is_empty() && !n.chars().any(|c| c.is_whitespace() || c.is_control())
}

pub fn render(line: ChatLine) -> Result<String, String> {
    let bad_name = || "Tên người chơi không hợp lệ.".to_owned();
    let out = match line {
        ChatLine::Command(c) => {
            let (cmd, arg) = match c.split_once(' ') {
                Some((cmd, arg)) => (cmd, Some(arg)),
                None => (c.as_str(), None),
            };
            match (cmd, arg) {
                ("/invite" | "/tradewith" | "/kick" | "/hideout" | "/whois", Some(n)) if valid_name(n) => {}
                ("/invite" | "/tradewith" | "/kick" | "/hideout" | "/whois", Some(_)) => return Err(bad_name()),
                ("/hideout" | "/exit" | "/reloaditemfilter", None) => {}
                _ => return Err("Lệnh chat không được phép.".into()),
            }
            c
        }
        ChatLine::Whisper { to, text } => {
            if !valid_name(&to) {
                return Err(bad_name());
            }
            if text.trim().is_empty() {
                return Err("Câu chat đang trống.".into());
            }
            format!("@{to} {text}")
        }
        ChatLine::Raw(s) => {
            let ok = s.strip_prefix('@').and_then(|r| r.split_once(' ')).is_some_and(|(n, t)| valid_name(n) && !t.trim().is_empty());
            if !ok {
                return Err("Whisper không hợp lệ.".into());
            }
            s
        }
    };
    if has_control(&out) {
        return Err("Câu chat có ký tự không gửi được.".into());
    }
    if out.chars().count() > MAX_LINE {
        return Err("Câu chat quá dài.".into());
    }
    Ok(out)
}

/// Một lượt gửi tại một thời điểm; giữ thời điểm xong lượt trước.
static TURN: Mutex<Option<Instant>> = Mutex::new(None);

fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Đặt clipboard rồi bấm lần lượt `steps`, kiểm game còn foreground trước mỗi bước. Trả clipboard cũ khi xong.
fn type_keys(text: &str, steps: &[&[u16]]) -> Result<(), String> {
    const BUSY: &str = "Vừa gửi xong, bấm lại sau giây lát.";
    let mut last = match TURN.try_lock() {
        Ok(g) => g,
        Err(std::sync::TryLockError::Poisoned(p)) => p.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => return Err(BUSY.into()),
    };
    if last.is_some_and(|t| t.elapsed() < MIN_GAP) {
        return Err(BUSY.into());
    }
    if !focus_game() {
        return Err("Mở game rồi thử lại.".into());
    }
    let previous = hold_clipboard();
    if !release_held(&[VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN]) || !set_clipboard_text(text) {
        return Err("Không gửi được phím, thử lại.".into());
    }
    let mut res = Ok(());
    for (i, keys) in steps.iter().enumerate() {
        if i > 0 {
            pause(40);
        }
        if !game_is_foreground() {
            res = Err("Game mất focus nên đã dừng. Bấm lại.".to_owned());
            break;
        }
        if !chord(keys) {
            res = Err("Không gửi được phím, thử lại.".to_owned());
            break;
        }
    }
    // Cho game kịp đọc clipboard rồi mới trả lại: sớm quá, lúc game giật, nó dán nhầm thứ người chơi đang giữ.
    pause(350);
    return_clipboard(previous);
    *last = Some(Instant::now());
    res
}

/// Gửi một dòng đã qua `render`: Enter, Ctrl+V, Enter.
/// Không cần xoá ô chat trước: game tự bỏ tiền tố kênh cũ khi câu bắt đầu bằng `/` hoặc `@` (EE2 cũng dựa vào điều này).
pub fn send(app: &AppHandle, text: &str) -> Result<(), String> {
    if has_control(text) || !(text.starts_with('/') || text.starts_with('@')) {
        return Err("Câu chat không hợp lệ.".into());
    }
    let kind = if text.starts_with('@') { "whisper" } else { text.split(' ').next().unwrap_or("/") };
    let res = type_keys(text, &[&[VK_RETURN], &[VK_CONTROL, VK_V], &[VK_RETURN]]);
    log_line(app, &format!("chat {kind}: {}", if res.is_ok() { "ok" } else { "lỗi" }));
    res
}

/// Dán vào ô tìm kho: Ctrl+F, Ctrl+V, Enter.
pub fn stash_search(app: &AppHandle, text: &str) -> Result<(), String> {
    check_stash(text)?;
    let res = type_keys(text, &[&[VK_CONTROL, VK_F], &[VK_CONTROL, VK_V], &[VK_RETURN]]);
    log_line(app, &format!("chat stash_search: {}", if res.is_ok() { "ok" } else { "lỗi" }));
    res
}

fn check_stash(text: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("Chưa có câu lọc để dán. Mở Đồ → Filter & lọc kho, chọn mục trước.".into());
    }
    if has_control(text) || text.chars().count() > MAX_STASH {
        return Err("Câu lọc quá dài hoặc có ký tự không dán được (tối đa 250).".into());
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatResult {
    pub sent: bool,
    pub text: String,
}

fn enabled(app: &AppHandle) -> bool {
    app.state::<AppState>().config.lock().unwrap().chat_enabled
}

fn copy_only(text: String) -> Result<ChatResult, String> {
    if !set_clipboard_text(&text) {
        return Err("Không chép được vào clipboard, thử lại.".into());
    }
    Ok(ChatResult { sent: false, text })
}

/// Gửi nếu `chatEnabled`, tắt thì chỉ chép câu vào clipboard.
pub(crate) fn deliver(app: &AppHandle, text: String) -> Result<ChatResult, String> {
    if !enabled(app) {
        return copy_only(text);
    }
    send(app, &text)?;
    Ok(ChatResult { sent: true, text })
}

/// Regex do giao diện đặt, chỉ giữ trong bộ nhớ.
static STASH_REGEX: Mutex<String> = Mutex::new(String::new());

/// Phím lệnh nhanh (và nút tương ứng).
fn quick(app: &AppHandle, id: &str) -> Result<ChatResult, String> {
    match id {
        "cmdHideout" => deliver(app, render(ChatLine::Command("/hideout".into()))?),
        "cmdReloadFilter" => deliver(app, render(ChatLine::Command("/reloaditemfilter".into()))?),
        "cmdExit" => deliver(app, render(ChatLine::Command("/exit".into()))?),
        "cmdReply" => {
            let name = crate::tradelog::last_whisper_from().ok_or("Chưa có ai nhắn. Bật theo dõi Client.txt.")?;
            if !valid_name(&name) {
                return Err("Tên người chơi không hợp lệ.".into());
            }
            let text = format!("@{name} ");
            if !enabled(app) {
                return copy_only(text);
            }
            // Mở chat và gõ tên, người chơi tự viết tiếp: không Enter cuối.
            let res = type_keys(&text, &[&[VK_RETURN], &[VK_CONTROL, VK_V]]);
            log_line(app, &format!("chat reply: {}", if res.is_ok() { "ok" } else { "lỗi" }));
            res.map(|_| ChatResult { sent: true, text })
        }
        "cmdStashRegex" => {
            let text = STASH_REGEX.lock().unwrap().clone();
            stash_search(app, &text)?;
            Ok(ChatResult { sent: true, text })
        }
        _ => Err("Lệnh không tồn tại.".into()),
    }
}

/// Handler phím: chỉ làm khi game đang foreground.
pub fn hotkey(app: &AppHandle, id: &str) {
    if !game_is_foreground() {
        log_line(app, &format!("{id} bỏ qua: game không ở foreground"));
        return;
    }
    if let Err(e) = quick(app, id) {
        log_line(app, &format!("{id}: {e}"));
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn chat_quick(id: String, app: AppHandle) -> Result<ChatResult, String> {
    blocking(move || quick(&app, &id)).await
}

#[tauri::command]
pub async fn paste_stash_search(text: String, app: AppHandle) -> Result<ChatResult, String> {
    blocking(move || {
        stash_search(&app, &text)?;
        Ok(ChatResult { sent: true, text })
    })
    .await
}

#[tauri::command]
pub fn set_stash_regex(text: String) {
    *STASH_REGEX.lock().unwrap() = text;
}

#[tauri::command]
pub async fn chat_whisper_listing(
    text: String,
    listing: crate::tradelog::ListingInfo,
    app: AppHandle,
) -> Result<ChatResult, String> {
    blocking(move || {
        let text = render(ChatLine::Raw(text))?;
        // Đăng ký trước để dòng "@To" trong log nhận đủ món và giá.
        crate::tradelog::register_listing(&text, listing);
        let res = deliver(&app, text)?;
        if res.sent {
            crate::tradelog::listing_sent(&app, &res.text);
        }
        Ok(res)
    })
    .await
}

#[tauri::command]
pub async fn chat_trade(action: String, card_id: u64, app: AppHandle) -> Result<ChatResult, String> {
    blocking(move || {
        let res = deliver(&app, crate::tradelog::action_line(&app, &action, card_id)?)?;
        if res.sent {
            crate::tradelog::action_sent(&app, &action, card_id);
        }
        Ok(res)
    })
    .await
}

#[tauri::command]
pub fn chat_preview(action: String, card_id: u64, app: AppHandle) -> Result<String, String> {
    crate::tradelog::action_line(&app, &action, card_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(s: &str) -> Result<String, String> {
        render(ChatLine::Command(s.into()))
    }

    fn whisper(to: &str, text: &str) -> Result<String, String> {
        render(ChatLine::Whisper { to: to.into(), text: text.into() })
    }

    #[test]
    fn allowed_lines() {
        for s in ["/invite Tester", "/tradewith Tester", "/kick Tester", "/hideout", "/hideout Tester", "/whois Tester", "/exit", "/reloaditemfilter"] {
            assert_eq!(cmd(s).unwrap(), s);
        }
        assert_eq!(whisper("Tester", "hi there").unwrap(), "@Tester hi there");
        assert!(render(ChatLine::Raw("@Tester Hi, I would like to buy".into())).is_ok());
    }

    #[test]
    fn rejected_lines() {
        for s in ["", "hello", "/destroy", "/exit now", "/invite", "/invite ", "/invite A B", "/kick A\nB", "/hideout \t"] {
            assert!(cmd(s).is_err(), "{s:?}");
        }
        for t in ["a\nb", "a\rb", "a\tb", "a\u{2028}b", "a\u{2029}b", "a\u{7}b", "  "] {
            assert!(whisper("Tester", t).is_err(), "{t:?}");
        }
        assert!(whisper("", "hi").is_err());
        assert!(whisper("A B", "hi").is_err());
        assert!(whisper("Tester", &"x".repeat(500)).is_err());
        for s in ["hi", "/invite x", "@ hi", "@Tester", "@Tester ", "@Tester hi\n/exit"] {
            assert!(render(ChatLine::Raw(s.into())).is_err(), "{s:?}");
        }
    }

    #[test]
    fn stash_text_limits() {
        assert!(check_stash("\"life|res\"").is_ok());
        assert!(check_stash("").is_err());
        assert!(check_stash("a\nb").is_err());
        assert!(check_stash(&"x".repeat(251)).is_err());
    }
}
