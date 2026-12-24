// SPDX-License-Identifier: GPL-3.0-or-later
//! WebView2 sập thì app vẫn chạy nhưng mọi cửa sổ trong suốt, trông như không hiện. Gặp thật 23/12/2026: RivaTuner
//! Statistics Server chèn RTSSHooks64.dll vào WebView2 và làm nó sập lúc game khởi động.
//!
//! Tiến trình chính sập → mở lại app (tối đa `MAX_RESTARTS` lần trong `WINDOW_SECS`). Tiến trình của một trang sập → nạp lại
//! trang đó. App không đụng vào RivaTuner.

use crate::{copy, log_line, market};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Runtime, Webview};

/// Biến môi trường truyền sang bản mở lại: "<số lần>:<giây unix của lần đầu>".
const ENV: &str = "VPOE2_WEBVIEW_RESTARTS";
const MAX_RESTARTS: u32 = 3;
const WINDOW_SECS: u64 = 600;
const MAX_RELOADS: u32 = 5;

/// Giá trị `ENV` cho lần mở lại này; `None` = đã mở lại quá nhiều.
fn next_restart(prev: Option<&str>, now: u64) -> Option<String> {
    let parsed = prev.and_then(|v| v.split_once(':')).and_then(|(n, t)| Some((n.parse::<u32>().ok()?, t.parse::<u64>().ok()?)));
    match parsed {
        Some((n, first)) if now.saturating_sub(first) < WINDOW_SECS => (n < MAX_RESTARTS).then(|| format!("{}:{first}", n + 1)),
        _ => Some(format!("1:{now}")),
    }
}

/// App này do `webguard` mở lại.
pub fn restarted() -> bool {
    std::env::var_os(ENV).is_some()
}

/// Mở lại sau sự cố lúc đang chơi thì không bật cửa sổ chính (nó giành focus của game).
pub fn keep_main_hidden() -> bool {
    restarted() && copy::game_is_running()
}

fn browser_died<R: Runtime>(app: &AppHandle<R>, log: fn(&AppHandle<R>, &str)) {
    // Mọi cửa sổ cùng báo một lần sập.
    static ONCE: AtomicBool = AtomicBool::new(false);
    if ONCE.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(v) = next_restart(std::env::var(ENV).ok().as_deref(), crate::trade::now_secs()) else {
            log(&app, "WebView2 sập liên tục: thôi không mở lại nữa");
            give_up();
            app.exit(1);
            return;
        };
        log(&app, &format!("WebView2 sập → mở lại app (lần {v})"));
        // Chờ thư mục dữ liệu WebView2 được nhả và game qua đoạn khởi động.
        std::thread::sleep(Duration::from_millis(1500));
        std::env::set_var(ENV, v);
        app.request_restart();
    });
}

/// Hộp báo của Windows: lúc này app không vẽ được giao diện nào.
fn give_up() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_OK};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let text = wide(crate::lang::t(
        "VPoe2 không vẽ được giao diện vì WebView2 bị sập nhiều lần.\n\nThường do RivaTuner Statistics Server (đi kèm MSI Afterburner). \
         Trong RivaTuner, thêm msedgewebview2.exe và đặt Application detection level là None, rồi mở lại VPoe2.",
    ));
    // SAFETY: hai chuỗi UTF-16 kết thúc bằng 0, sống tới khi hàm trả về.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), wide("VPoe2").as_ptr(), MB_OK | MB_ICONWARNING) };
}

fn watch<R: Runtime>(webview: Webview<R>, log: fn(&AppHandle<R>, &str)) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
    };
    let (app, label) = (webview.app_handle().clone(), webview.label().to_owned());
    let failed = app.clone();
    let reloads = AtomicU32::new(0);
    let res = webview.with_webview(move |w| {
        let handler = webview2_com::ProcessFailedEventHandler::create(Box::new(move |sender, args| {
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            if let Some(a) = &args {
                // SAFETY: COM trên luồng giao diện, đối tượng do WebView2 đưa vào.
                unsafe { a.ProcessFailedKind(&mut kind)? };
            }
            if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                if label == market::LABEL {
                    // Chợ web dùng WebView2 riêng: bỏ cửa sổ hỏng, lần sau mở thì tạo mới.
                    log(&app, "WebView2 của trang chợ sập");
                    if let Some(w) = app.get_webview_window(&label) {
                        let _ = w.destroy();
                    }
                } else {
                    browser_died(&app, log);
                }
            } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                && reloads.fetch_add(1, Ordering::SeqCst) < MAX_RELOADS
            {
                log(&app, &format!("trang {label} sập → nạp lại"));
                if let Some(s) = sender {
                    // SAFETY: như trên.
                    unsafe { s.Reload()? };
                }
            }
            Ok(())
        }));
        let mut token = 0;
        // SAFETY: `with_webview` chạy trên luồng giao diện, controller còn sống.
        let _ = unsafe { w.controller().CoreWebView2().and_then(|c| c.add_ProcessFailed(&handler, &mut token)) };
    });
    if let Err(e) = res {
        log(&failed, &format!("không theo dõi được WebView2: {e}"));
    }
}

pub fn plugin<R: Runtime>(log: fn(&AppHandle<R>, &str)) -> TauriPlugin<R> {
    tauri::plugin::Builder::new("webguard").on_webview_ready(move |w| watch(w, log)).build()
}

/// Bản dùng trong app: ghi vào overlay.log.
pub fn app_plugin() -> TauriPlugin<tauri::Wry> {
    plugin(log_line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_budget() {
        assert_eq!(next_restart(None, 1000).as_deref(), Some("1:1000"));
        assert_eq!(next_restart(Some("1:1000"), 1010).as_deref(), Some("2:1000"));
        assert_eq!(next_restart(Some("3:1000"), 1010), None);
        // Đã yên đủ lâu thì đếm lại; giá trị hỏng coi như lần đầu.
        assert_eq!(next_restart(Some("3:1000"), 1600).as_deref(), Some("1:1600"));
        assert_eq!(next_restart(Some("x"), 5).as_deref(), Some("1:5"));
    }
}
