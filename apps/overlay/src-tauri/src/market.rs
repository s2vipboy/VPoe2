// SPDX-License-Identifier: GPL-3.0-or-later
//! Cửa sổ Chợ: trang chính thức của GGG trong webview riêng. Người dùng tự đăng nhập/tìm/mua.
//! App không đọc cookie, không đọc DOM, không tiêm script, cửa sổ này không có quyền IPC (không nằm trong capabilities).

use crate::AppState;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "market";
const BASE: &str = "https://www.pathofexile.com/trade2";
const HOST: &str = "www.pathofexile.com";

/// Mã hoá phần đường dẫn (giữ chữ/số và `-._~`).
pub(crate) fn encode_segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.trim().bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// URL mặc định theo league (rỗng/None → trang chợ gốc).
pub fn default_url(league: Option<&str>) -> String {
    match league.map(str::trim).filter(|l| !l.is_empty()) {
        Some(l) => format!("{BASE}/search/poe2/{}", encode_segment(l)),
        None => BASE.to_owned(),
    }
}

/// Chỉ nhận https://www.pathofexile.com/trade2/...
pub fn validate_trade_url(url: &str) -> Result<Url, String> {
    let u = Url::parse(url.trim()).map_err(|_| "địa chỉ chợ không hợp lệ".to_owned())?;
    let path_ok = u.path() == "/trade2" || u.path().starts_with("/trade2/");
    if u.scheme() != "https" || u.host_str() != Some(HOST) || !path_ok {
        return Err("chỉ mở được trang https://www.pathofexile.com/trade2/...".into());
    }
    Ok(u)
}

/// Cửa sổ con được mở: https tới GGG, Epic, Steam hoặc Google (Epic cho đăng nhập bằng Google). App không đọc gì trong đó.
pub fn login_popup_allowed(u: &Url) -> bool {
    let Some(h) = u.host_str() else { return false };
    let ok = |d: &str| h == d || h.ends_with(&format!(".{d}"));
    u.scheme() == "https" && (ok("pathofexile.com") || ok("epicgames.com") || ok("steampowered.com") || ok("steamcommunity.com") || h == "accounts.google.com")
}

fn build(app: &AppHandle, url: Url) -> Result<tauri::WebviewWindow, String> {
    let on_top = app.state::<AppState>().config.lock().unwrap().always_on_top;
    let make = |with_dir: bool| -> Result<tauri::WebviewWindow, String> {
        let mut b = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(url.clone()))
            .title(crate::lang::t("VPoe2 - Chợ"))
            .inner_size(1200.0, 850.0)
            .decorations(true)
            .transparent(false)
            .always_on_top(on_top)
            .on_navigation(|u| u.scheme() == "https")
            // Đăng nhập bằng Epic/Steam mở cửa sổ con (OAuth): chỉ cho phép trang đăng nhập chính thức, còn lại chặn.
            .on_new_window(|u, _| if login_popup_allowed(&u) { NewWindowResponse::Allow } else { NewWindowResponse::Deny });
        if with_dir {
            if let Ok(dir) = app.path().app_local_data_dir() {
                b = b.data_directory(dir.join("market-webview"));
            }
        }
        b.build().map_err(|e| e.to_string())
    };
    match make(true) {
        Ok(w) => Ok(w),
        Err(e) => {
            crate::log_line(app, &format!("tạo cửa sổ Chợ với data_directory lỗi, thử lại: {e}"));
            make(false)
        }
    }
}

/// Tạo (nếu chưa có) hoặc điều hướng, rồi hiện + focus.
pub fn open(app: &AppHandle, url: Option<String>) -> Result<(), String> {
    let target = match url {
        Some(u) => Some(validate_trade_url(&u)?),
        None => None,
    };
    if let Some(w) = app.get_webview_window(LABEL) {
        if let Some(u) = target {
            w.navigate(u).map_err(|e| e.to_string())?;
        }
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        return Ok(());
    }
    let url = match target {
        Some(u) => u,
        None => {
            let league = app.state::<AppState>().config.lock().unwrap().market_league.clone();
            Url::parse(&default_url(league.as_deref())).map_err(|e| e.to_string())?
        }
    };
    let w = build(app, url)?;
    let _ = w.set_focus();
    Ok(())
}

pub fn toggle(app: &AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(LABEL) {
        if w.is_visible().unwrap_or(false) {
            let _ = w.hide();
            return Ok(());
        }
    }
    open(app, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_urls() {
        assert_eq!(default_url(None), "https://www.pathofexile.com/trade2");
        assert_eq!(default_url(Some("  ")), "https://www.pathofexile.com/trade2");
        assert_eq!(
            default_url(Some("Rise of the Abyssal")),
            "https://www.pathofexile.com/trade2/search/poe2/Rise%20of%20the%20Abyssal"
        );
    }

    #[test]
    fn login_popups() {
        let ok = |s: &str| login_popup_allowed(&Url::parse(s).unwrap());
        assert!(ok("https://www.epicgames.com/id/authorize?x=1"));
        assert!(ok("https://www.pathofexile.com/login"));
        assert!(ok("https://steamcommunity.com/openid/login"));
        assert!(!ok("http://www.epicgames.com/"));
        assert!(ok("https://accounts.google.com/o/oauth2/auth?x=1"));
        assert!(!ok("https://evil-epicgames.com/"));
        assert!(!ok("https://docs.google.com/"));
        assert!(!ok("https://example.com/"));
    }

    #[test]
    fn url_validation() {
        assert!(validate_trade_url("https://www.pathofexile.com/trade2/search/poe2/Standard/abc").is_ok());
        assert!(validate_trade_url("http://www.pathofexile.com/trade2/x").is_err());
        assert!(validate_trade_url("https://evil.com/trade2/x").is_err());
        assert!(validate_trade_url("https://www.pathofexile.com.evil.com/trade2").is_err());
        assert!(validate_trade_url("https://www.pathofexile.com/trade2evil").is_err());
        assert!(validate_trade_url("https://www.pathofexile.com/login").is_err());
    }
}
