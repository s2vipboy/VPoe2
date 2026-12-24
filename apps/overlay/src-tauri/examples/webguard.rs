// SPDX-License-Identifier: GPL-3.0-or-later
//! Kiểm `webguard` với WebView2 thật mà không mở VPoe2: cửa sổ ẩn, tên app riêng, tự giết tiến trình WebView2 của chính nó.
//! `cargo run -p poe2-overlay --example webguard` → phải in "MỞ LẠI" rồi "ĐẠT".

use poe2_overlay_lib::webguard;
use std::time::Duration;
use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() {
    let mut ctx = tauri::generate_context!();
    ctx.config_mut().identifier = "dev.vietvh.webguardtest".into();
    ctx.config_mut().app.windows.clear();
    tauri::Builder::default()
        .plugin(webguard::plugin(|_, line| println!("log: {line}")))
        .setup(|app| {
            let dir = std::env::temp_dir().join("vpoe2-webguard-test");
            let w = WebviewWindowBuilder::new(app, "main", WebviewUrl::External("about:blank".parse().unwrap()))
                .visible(false)
                .focused(false)
                .data_directory(dir)
                .build()?;
            if webguard::restarted() {
                println!("MỞ LẠI");
            }
            let app = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(4));
                if webguard::restarted() {
                    println!("ĐẠT");
                    app.exit(0);
                    return;
                }
                let _ = w.with_webview(|p| {
                    let mut pid = 0u32;
                    // SAFETY: luồng giao diện, chỉ đọc PID của WebView2 thuộc chính app thử này.
                    let ok = unsafe { p.controller().CoreWebView2().and_then(|c| c.BrowserProcessId(&mut pid)) };
                    println!("giết WebView2 của app thử, pid {pid}: {ok:?}");
                    let _ = std::process::Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).output();
                });
                std::thread::sleep(Duration::from_secs(20));
                println!("HỎNG: không mở lại");
                app.exit(1);
            });
            Ok(())
        })
        .run(ctx)
        .unwrap();
}
