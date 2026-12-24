// SPDX-License-Identifier: GPL-3.0-or-later
//! Ngôn ngữ giao diện. Chuỗi Rust viết tiếng Việt; phần gửi sang giao diện dịch ở đó (`src/i18n.ts`).
//! Module này chỉ dịch chữ Windows tự vẽ: khay, tên cửa sổ, hộp chọn file.

use crate::{panels, AppState};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter, Manager, State};

static EN: AtomicBool = AtomicBool::new(false);

pub fn set(lang: &str) {
    EN.store(lang == "en", Ordering::Relaxed);
}

/// Chuỗi tiếng Việt → ngôn ngữ đang chọn.
pub fn t(vi: &'static str) -> &'static str {
    static DICT: OnceLock<HashMap<String, String>> = OnceLock::new();
    if !EN.load(Ordering::Relaxed) {
        return vi;
    }
    let d = DICT.get_or_init(|| serde_json::from_str(include_str!("../../src/i18n/rust.en.json")).unwrap_or_default());
    d.get(vi).map_or(vi, String::as_str)
}

/// Theo ngôn ngữ hiển thị của Windows: tiếng Việt → "vi", còn lại "en".
pub fn system() -> &'static str {
    #[cfg(windows)]
    {
        const LANG_VIETNAMESE: u16 = 0x2a;
        // SAFETY: hàm không tham số, chỉ trả mã ngôn ngữ.
        if unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3ff == LANG_VIETNAMESE {
            return "vi";
        }
    }
    "en"
}

#[tauri::command]
pub fn get_lang(state: State<AppState>) -> String {
    state.config.lock().unwrap().lang.clone()
}

/// Đổi ngôn ngữ: lưu, đổi chữ ở khay và tên cửa sổ, rồi báo mọi cửa sổ nạp lại.
#[tauri::command]
pub fn set_lang(lang: String, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let lang = if lang == "en" { "en" } else { "vi" };
    {
        let mut c = state.config.lock().unwrap();
        c.lang = lang.into();
        c.save(&state.config_path)?;
    }
    set(lang);
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("main"), crate::tray_menu(&app)) {
        let _ = tray.set_menu(Some(menu));
    }
    for d in panels::DEFS {
        if let Some(w) = app.get_webview_window(d.id) {
            let _ = w.set_title(t(d.title));
        }
    }
    let _ = app.emit("lang-changed", lang);
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn dictionary_is_valid() {
        let d: std::collections::HashMap<String, String> = serde_json::from_str(include_str!("../../src/i18n/rust.en.json")).unwrap();
        for k in ["Thoát", "Thanh nút", "Chọn thư mục", "Chọn file build PoB2 (.xml)", "VPoe2 - Chợ"] {
            assert!(d.contains_key(k), "{k}");
        }
    }
}
