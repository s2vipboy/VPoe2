// SPDX-License-Identifier: GPL-3.0-or-later
//! Overlay: cửa sổ, hotkey, config, đọc thư mục build, kiểm đồ (clipboard 1 lần/hotkey), Client.txt (chỉ khi bấm đồng bộ),
//! kho và craft. Không đọc bộ nhớ game, không ghi vào thư mục game.

pub mod advisor;
pub mod autostart;
pub mod anoint;
pub mod power;
pub mod chat;
pub mod check;
pub mod clientlog;
pub mod config;
pub mod copy;
pub mod craft;
pub mod craftbase;
pub mod fitbuilds;
pub mod freecraft;
pub mod gamedata;
pub mod gear;
pub mod icons;
pub mod filterextra;
pub mod itemdb;
pub mod journal;
pub mod itemfilter;
pub mod hotkeys;
pub mod inventory;
pub mod lang;
pub mod levelsplan;
pub mod market;
pub mod milestones;
pub mod newbuild;
pub mod ninja;
pub mod panels;
pub mod plan;
pub mod pob2svc;
pub mod pobimport;
pub mod prices;
pub mod room;
mod sound;
pub mod stats;
pub mod trade;
mod tradelang;
pub mod tradelog;
pub mod watchlist;
pub mod regexgen;
pub mod shop;
pub mod uniques;
pub mod valuables;
pub mod upgrade;
pub mod watcher;
pub mod webguard;

use config::{now_rfc3339, Config};
use advisor_core::Inventory;
use plan::BuildView;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::ShortcutState;

pub struct AppState {
    pub config: Mutex<Config>,
    pub config_path: PathBuf,
    pub paused: Mutex<bool>,
    pub hotkey_errors: Mutex<Vec<String>>,
    /// Lần copy món đồ gần nhất (cửa sổ item lấy khi vừa mở).
    pub last_item: Mutex<Option<copy::ClipRead>>,
    pub snapshot: Mutex<Option<clientlog::LogSnapshot>>,
    /// Tab Craft của main đang mở và sẵn sàng nhận món đồ.
    pub route_craft: AtomicBool,
    pub item_pinned: AtomicBool,
    pub watcher: Mutex<Option<watcher::WatcherHandle>>,
    /// Tên hotkey đã đăng ký thành công (cho diagnostics).
    pub registered_hotkeys: Mutex<Vec<String>>,
    /// Bộ giới hạn tần suất của chợ (T2 Xem giá).
    pub trade_limiter: std::sync::Arc<Mutex<trade::Limiter>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StateView {
    config: Config,
    paused: bool,
    disclosure_needed: bool,
    hotkey_errors: Vec<String>,
}

#[tauri::command]
fn get_state(state: State<AppState>) -> Result<StateView, String> {
    let config = state.config.lock().unwrap().clone();
    Ok(StateView {
        disclosure_needed: config.disclosure_accepted_at.is_none(),
        config,
        paused: *state.paused.lock().unwrap(),
        hotkey_errors: state.hotkey_errors.lock().unwrap().clone(),
    })
}

#[tauri::command]
fn accept_disclosure(state: State<AppState>) -> Result<(), String> {
    let mut c = state.config.lock().unwrap();
    c.disclosure_accepted_at = Some(now_rfc3339());
    c.save(&state.config_path)
}

#[tauri::command]
fn set_build_dir(path: String, app: AppHandle, state: State<AppState>) -> Result<BuildView, String> {
    let dir = PathBuf::from(path.trim());
    if !dir.join("plan.json").is_file() {
        return Err(format!("không thấy plan.json trong {}", dir.display()));
    }
    let view = plan::load_build(&dir)?;
    let mut c = state.config.lock().unwrap();
    c.build_dir = Some(dir.to_string_lossy().into_owned());
    c.save(&state.config_path)?;
    drop(c);
    let _ = app.emit("build-changed", ());
    Ok(view)
}

#[tauri::command]
fn load_build(state: State<AppState>) -> Result<BuildView, String> {
    let dir = state
        .config
        .lock()
        .unwrap()
        .build_dir
        .clone()
        .ok_or_else(|| "chưa đặt thư mục build".to_string())?;
    plan::load_build(&PathBuf::from(dir))
}

#[tauri::command]
fn build_milestones(state: State<AppState>) -> Vec<milestones::Milestone> {
    let dir = state.config.lock().unwrap().build_dir.clone();
    dir.map(|d| milestones::load_milestones(&PathBuf::from(d))).unwrap_or_default()
}

#[tauri::command]
fn hide_overlay(app: AppHandle) -> Result<(), String> {
    hotkeys::hide_overlay(&app);
    Ok(())
}

#[tauri::command]
fn list_builds(root: String, state: State<AppState>) -> Result<Vec<plan::BuildSummary>, String> {
    let root = root.trim().to_string();
    let list = plan::list_builds(&PathBuf::from(&root))?;
    let mut c = state.config.lock().unwrap();
    c.builds_root = Some(root);
    c.save(&state.config_path)?;
    Ok(list)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct UiPrefs {
    opacity: f32,
    show_on_start: bool,
    always_on_top: bool,
    zoom: f32,
    advanced_copy: bool,
    close_item_on_blur: bool,
    close_to_tray: bool,
    auto_follow: bool,
    guide_auto_show: bool,
    auto_hide_panels: bool,
    hotkeys_only_in_game: bool,
    #[serde(default)]
    market_league: Option<String>,
}

/// Cửa sổ tạo lúc chạy (bảng, "market"): mọi chỗ dùng nhãn đều bỏ qua khi cửa sổ chưa tồn tại.
fn window_labels() -> impl Iterator<Item = &'static str> {
    ["main", "item", "tree", market::LABEL].into_iter().chain(panels::DEFS.iter().map(|d| d.id))
}

#[tauri::command]
fn set_ui_prefs(prefs: UiPrefs, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let (cfg, follow_changed) = {
        let mut c = state.config.lock().unwrap();
        let follow_changed = c.auto_follow != prefs.auto_follow;
        c.opacity = config::clamp_opacity(prefs.opacity);
        c.show_on_start = prefs.show_on_start;
        c.always_on_top = prefs.always_on_top;
        c.zoom = config::clamp_zoom(prefs.zoom);
        c.advanced_copy = prefs.advanced_copy;
        c.close_item_on_blur = prefs.close_item_on_blur;
        c.close_to_tray = prefs.close_to_tray;
        c.auto_follow = prefs.auto_follow;
        c.guide_auto_show = prefs.guide_auto_show;
        c.auto_hide_panels = prefs.auto_hide_panels;
        c.hotkeys_only_in_game = prefs.hotkeys_only_in_game;
        c.market_league = prefs.market_league.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        c.save(&state.config_path)?;
        (c.clone(), follow_changed)
    };
    for label in window_labels() {
        if let Some(w) = app.get_webview_window(label) {
            panels::set_on_top(&w, cfg.always_on_top)?;
        }
    }
    if follow_changed {
        watcher::restart(&app);
    }
    let _ = app.emit("prefs-changed", &cfg);
    Ok(())
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct TradePrefs {
    chat_enabled: bool,
    trade_messages: config::TradeMessages,
    trade_auto_lang: bool,
    trade_sound: bool,
    trade_volume: u8,
}

fn check_template(s: &str) -> Result<(), String> {
    if s.trim().is_empty() || s.chars().count() > 200 || chat::has_control(s) {
        return Err("Câu mẫu phải là một dòng, dài 1–200 ký tự.".into());
    }
    Ok(())
}

#[tauri::command]
fn set_trade_prefs(prefs: TradePrefs, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let m = &prefs.trade_messages;
    for s in [&m.wait, &m.thanks, &m.sold, &m.ask] {
        check_template(s)?;
    }
    let cfg = {
        let mut c = state.config.lock().unwrap();
        c.chat_enabled = prefs.chat_enabled;
        c.trade_messages = prefs.trade_messages;
        c.trade_auto_lang = prefs.trade_auto_lang;
        c.trade_sound = prefs.trade_sound;
        c.trade_volume = prefs.trade_volume.min(100);
        c.save(&state.config_path)?;
        c.clone()
    };
    let _ = app.emit("prefs-changed", &cfg);
    Ok(())
}

// async: `reset_positions` gọi API của nhiều cửa sổ.
#[tauri::command]
async fn reset_window_positions(app: AppHandle) -> Result<(), String> {
    {
        let state = app.state::<AppState>();
        let mut c = state.config.lock().unwrap();
        c.windows = config::WindowRects::default();
        c.panels.values_mut().for_each(|p| p.rect = None);
        c.save(&state.config_path)?;
    }
    panels::reset_positions(&app);
    Ok(())
}

#[tauri::command]
fn set_setup_done(done: bool, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let cfg = {
        let mut c = state.config.lock().unwrap();
        c.setup_done = done;
        c.save(&state.config_path)?;
        c.clone()
    };
    let _ = app.emit("prefs-changed", &cfg);
    Ok(())
}

#[tauri::command]
fn get_log_snapshot(state: State<AppState>) -> Option<clientlog::LogSnapshot> {
    state.snapshot.lock().unwrap().clone()
}

#[tauri::command]
fn get_last_item(state: State<AppState>) -> Option<copy::ClipRead> {
    state.last_item.lock().unwrap().clone()
}

// async: với nhãn bảng, hai lệnh này đi qua `panels` (tạo cửa sổ khi cần).
#[tauri::command]
async fn hide_window(label: String, app: AppHandle) -> Result<(), String> {
    if panels::find(&label).is_some() {
        return panels::close(&app, &label);
    }
    if !window_labels().any(|l| l == label) {
        return Err(format!("cửa sổ '{label}' không tồn tại"));
    }
    if let Some(w) = app.get_webview_window(&label) {
        panels::hide_any(&w);
    }
    Ok(())
}

/// Hiện + focus một cửa sổ (dùng cho cửa sổ cây passive cỡ lớn).
#[tauri::command]
async fn show_window(label: String, app: AppHandle) -> Result<(), String> {
    if panels::find(&label).is_some() {
        return panels::open(&app, &label, None);
    }
    if !window_labels().any(|l| l == label) {
        return Err(format!("cửa sổ '{label}' không tồn tại"));
    }
    if let Some(w) = app.get_webview_window(&label) {
        w.show().map_err(|e| e.to_string())?;
        let _ = w.set_focus();
    }
    Ok(())
}

#[tauri::command]
fn set_item_pinned(pinned: bool, state: State<AppState>) {
    state.item_pinned.store(pinned, Ordering::Relaxed);
}

#[tauri::command]
fn set_route_craft(on: bool, state: State<AppState>) {
    state.route_craft.store(on, Ordering::Relaxed);
}

// async: trên Windows tạo cửa sổ trong lệnh đồng bộ (chạy trên luồng chính) sẽ khoá chết app (AppHang, đã gặp 13/12).
#[tauri::command]
async fn open_market(url: Option<String>, app: AppHandle) -> Result<(), String> {
    market::open(&app, url)
}

/// Mở trang chợ chỉ có đúng tin này, để người chơi tự bấm mua.
#[tauri::command]
async fn open_listing(id: String, app: AppHandle) -> Result<(), String> {
    let league = app.state::<AppState>().config.lock().unwrap().market_league.clone().unwrap_or_default();
    market::open(&app, Some(trade::listing_url(&league, &id)?))
}

#[tauri::command]
fn show_main_tab(tab: String, app: AppHandle) {
    hotkeys::show_overlay(&app);
    let _ = app.emit_to("main", "open-tab", serde_json::json!({ "tab": tab }));
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut c| c.set_text(text))
        .map_err(|e| format!("không ghi được clipboard: {e}"))
}

/// N dòng cuối overlay.log (tối đa 200).
#[tauri::command]
fn read_log_tail(lines: u32, app: AppHandle) -> Result<Vec<String>, String> {
    use std::io::{Read, Seek, SeekFrom};
    let n = (lines as usize).min(200);
    let path = log_dir(&app)?.join("overlay.log");
    let Ok(mut f) = std::fs::File::open(&path) else {
        return Ok(vec![]);
    };
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    let start = len.saturating_sub(64 * 1024);
    f.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&buf);
    let all: Vec<&str> = text.lines().collect();
    let skip = all.len().saturating_sub(n);
    Ok(all[skip..].iter().map(|s| s.to_string()).collect())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClientLogInfo {
    path: Option<String>,
    exists: bool,
    size_bytes: Option<u64>,
    modified: Option<String>,
    last_line_at: Option<String>,
}

#[derive(Serialize)]
struct Pob2Info {
    found: bool,
    path: Option<String>,
    detail: Option<String>,
}

#[derive(Serialize)]
struct HotkeyInfo {
    registered: Vec<String>,
    errors: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Diagnostics {
    app_version: String,
    game_running: bool,
    game_foreground: bool,
    client_log: ClientLogInfo,
    pob2: Pob2Info,
    hotkeys: HotkeyInfo,
    auto_follow: bool,
    watcher_running: bool,
    config_file: String,
    log_file: String,
}

#[tauri::command]
fn diagnostics(app: AppHandle, state: State<AppState>) -> Result<Diagnostics, String> {
    let (log_path, auto_follow) = {
        let c = state.config.lock().unwrap();
        (c.client_log_path.clone(), c.auto_follow)
    };
    let meta = log_path.as_ref().and_then(|p| std::fs::metadata(p).ok());
    let client_log = ClientLogInfo {
        exists: meta.is_some(),
        size_bytes: meta.as_ref().map(|m| m.len()),
        modified: meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| config::format_rfc3339(d.as_secs())),
        last_line_at: log_path.as_ref().and_then(|p| clientlog::last_line_at(std::path::Path::new(p))),
        path: log_path,
    };
    let pob2 = match pob2_client::Pob2::locate() {
        Ok(p) => Pob2Info { found: true, path: Some(p.exe().to_string_lossy().into_owned()), detail: None },
        Err(e) => Pob2Info { found: false, path: None, detail: Some(e.to_string()) },
    };
    Ok(Diagnostics {
        app_version: app.package_info().version.to_string(),
        game_running: copy::game_is_running(),
        game_foreground: copy::game_is_foreground(),
        client_log,
        pob2,
        hotkeys: HotkeyInfo {
            registered: state.registered_hotkeys.lock().unwrap().clone(),
            errors: state.hotkey_errors.lock().unwrap().clone(),
        },
        auto_follow,
        watcher_running: watcher::is_running(&state),
        config_file: state.config_path.to_string_lossy().into_owned(),
        log_file: log_dir(&app)?.join("overlay.log").to_string_lossy().into_owned(),
    })
}

fn log_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_log_dir().map_err(|e| e.to_string())
}

#[tauri::command]
fn open_log_folder(app: AppHandle) -> Result<(), String> {
    let dir = log_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    shell_open(&dir.to_string_lossy()).map_err(|e| format!("không mở được thư mục log: {e}"))
}

/// Mở thư mục/link bằng chương trình mặc định. Không gọi `explorer <link>`: nó hiểu sai link có `?`, `=`, `,` và mở Documents.
#[cfg(windows)]
fn shell_open(target: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verb, file) = (wide("open"), wide(target));
    // SAFETY: hai chuỗi UTF-16 kết thúc bằng 0, sống tới khi hàm trả về; các con trỏ còn lại được phép null.
    let r = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
    // Theo tài liệu Windows: trên 32 là thành công.
    if r as isize > 32 { Ok(()) } else { Err(format!("ShellExecute {}", r as isize)) }
}

#[cfg(not(windows))]
fn shell_open(target: &str) -> Result<(), String> {
    std::process::Command::new("xdg-open").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Mở link ExileDB bằng trình duyệt mặc định (chỉ nhận https://exiledb.com/).
#[tauri::command]
fn open_exiledb(url: String) -> Result<(), String> {
    if !url.starts_with("https://exiledb.com/") || url.contains('"') || url.chars().any(char::is_whitespace) {
        return Err("Link không hợp lệ".into());
    }
    shell_open(&url).map_err(|e| format!("không mở được link: {e}"))
}

/// Link được phép mở: đúng một link trong `sources.json` hoặc `credits.json` (trang Bản quyền), hoặc trang PoE2DB.
fn link_allowed(url: &str) -> bool {
    const LISTS: [&str; 2] = [include_str!("../../src/data/endgame/sources.json"), include_str!("../../src/data/credits.json")];
    if url.contains('"') || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    url.starts_with("https://poe2db.tw/us/") || (url.starts_with("https://") && LISTS.iter().any(|l| l.contains(&format!("\"{url}\""))))
}

/// Mở trang nguồn bằng trình duyệt mặc định.
#[tauri::command]
fn open_link(url: String) -> Result<(), String> {
    if !link_allowed(&url) {
        return Err("Link không nằm trong danh sách nguồn".into());
    }
    shell_open(&url).map_err(|e| format!("không mở được link: {e}"))
}

#[cfg(test)]
mod link_tests {
    use super::link_allowed;

    #[test]
    fn links_only_from_sources() {
        assert!(link_allowed("https://pathofexile2.com/community/post/683"));
        assert!(link_allowed("https://poe2db.tw/us/Orb_of_Annulment"));
        assert!(link_allowed("https://github.com/tabler/tabler-icons") && !link_allowed("https://github.com/tabler"));
        for u in ["https://pathofexile2.com/community/post/6", "https://poe2db.tw.evil.test/us/", "http://poe2db.tw/us/", "https://", "file:///c:/x", "https://poe2db.tw/us/a b", "https://poe2db.tw/us/\"x"] {
            assert!(!link_allowed(u), "{u}");
        }
    }
}

// ---------- Craft of Exile (spec 22 phần 1) ----------

const COE_BASE: &str = "https://beta.craftofexile.com/?game=poe2";
const COE_MAX_URL: usize = 8000;

/// Link `eimport` của Craft of Exile cho text món đồ (text Ctrl+C thường). Quá dài → trang chính.
fn coe_url(text: &str) -> String {
    let plain = item_text::to_plain(text);
    let mut url = String::from(COE_BASE);
    url.push_str("&eimport=");
    for b in plain.trim().bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    if url.len() > COE_MAX_URL { COE_BASE.to_string() } else { url }
}

/// Mở món đồ trên Craft of Exile bằng trình duyệt mặc định. Không gửi gì khác.
#[tauri::command]
fn open_craftofexile(text: String) -> Result<(), String> {
    shell_open(&coe_url(&text)).map_err(|e| format!("không mở được link: {e}"))
}

#[cfg(test)]
mod coe_tests {
    use super::*;
    #[test]
    fn encodes_and_strips_headers() {
        let u = coe_url("Item Class: Rings\n{ Prefix Modifier \"X\" (Tier: 1) }\n+10% to Fire Resistance\n");
        assert!(u.starts_with("https://beta.craftofexile.com/?game=poe2&eimport=Item%20Class%3A%20Rings%0A"));
        assert!(u.ends_with("%2B10%25%20to%20Fire%20Resistance"));
        assert!(!u.contains("Prefix"));
    }
    #[test]
    fn too_long_falls_back() {
        assert_eq!(coe_url(&"a".repeat(9000)), COE_BASE);
    }
}

// ---------- icon skill/gem (spec 13 Phase 3) ----------

fn icons_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map(|d| d.join("icons")).map_err(|e| e.to_string())
}

/// Ảnh .webp của icon skill/gem (data URL), cache trên máy; lỗi → None.
#[tauri::command]
async fn gem_icon(app: AppHandle, path: String) -> Result<Option<String>, String> {
    let root = icons_root(&app)?;
    tauri::async_runtime::spawn_blocking(move || icons::get_blocking(&root, &path)).await.map_err(|e| e.to_string())
}

/// Xoá cache ảnh icon; trả số file đã xoá.
#[tauri::command]
fn clear_icon_cache(app: AppHandle) -> Result<usize, String> {
    let n = icons::clear(&icons_root(&app)?);
    log_line(&app, &format!("clear_icon_cache files={n}"));
    Ok(n)
}

// ---------- gamedata (spec 18) ----------

fn gamedata_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map(|d| d.join("gamedata")).map_err(|e| e.to_string())
}

#[tauri::command]
async fn gamedata_status(app: AppHandle) -> Result<gamedata::GamedataStatus, String> {
    let root = gamedata_root(&app)?;
    tauri::async_runtime::spawn_blocking(move || gamedata::status(&root)).await.map_err(|e| e.to_string())
}

/// Chạy kiểm (chặn) rồi emit `gamedata-updated` nếu có bản mới. Dùng cho lệnh tay và luồng nền.
/// Một lần kiểm tại một thời điểm (nút "Kiểm ngay" trùng lúc kiểm nền → bỏ qua lần sau).
static GAMEDATA_BUSY: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn gamedata_run(app: &AppHandle, force: bool) -> Result<gamedata::GamedataStatus, String> {
    let root = gamedata_root(app)?;
    let Ok(_guard) = GAMEDATA_BUSY.try_lock() else {
        return Ok(gamedata::status(&root));
    };
    let res = gamedata::check_blocking(&root, force);
    if matches!(&res, Ok(o) if o.updated) {
        gamedata_verify_now(app, &root);
    }
    let status = gamedata::status(&root);
    match &res {
        Ok(o) => {
            log_line(app, &format!("gamedata check requests={} updated={} changed={}", o.requests, o.updated, o.changed_count));
            if o.updated {
                let _ = app.emit("gamedata-updated", &status);
            }
        }
        Err(e) => log_line(app, &format!("gamedata check lỗi: {e}")),
    }
    Ok(status)
}

#[tauri::command]
async fn gamedata_check(app: AppHandle, force: bool) -> Result<gamedata::GamedataStatus, String> {
    tauri::async_runtime::spawn_blocking(move || gamedata_run(&app, force))
        .await
        .map_err(|e| e.to_string())?
}

/// Gem/unique của build đang mở (từ plan.json); không có → rỗng.
fn current_build_refs(app: &AppHandle) -> gamedata::BuildRefs {
    let state = app.state::<AppState>();
    current_build_dir(&state)
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join("plan.json")).ok())
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .map(|p| gamedata::build_refs(&p))
        .unwrap_or_default()
}

/// Đối chiếu ExileDB ↔ PoB2 cho build đang mở, lưu verify.json.
fn gamedata_verify_now(app: &AppHandle, root: &std::path::Path) {
    let st = gamedata::load_state(root);
    let refs = current_build_refs(app);
    let engine = gamedata::default_engine_dir();
    let lines = gamedata::verify(root, &st, engine.as_deref(), &refs);
    log_line(app, &format!("gamedata verify lines={}", lines.len()));
}

#[tauri::command]
async fn gamedata_verify(app: AppHandle) -> Result<gamedata::GamedataStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = gamedata_root(&app)?;
        gamedata_verify_now(&app, &root);
        Ok(gamedata::status(&root))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Level gem cao nhất mở được ở level nhân vật `char_level` + cost + trang ExileDB. Không có dữ liệu → [].
#[tauri::command]
async fn gamedata_gems_at(app: AppHandle, names: Vec<String>, char_level: u32) -> Result<Vec<gamedata::GemAt>, String> {
    let root = gamedata_root(&app)?;
    // Lần đầu phải đọc gems.json (~4 MB): chạy ngoài luồng giao diện.
    tauri::async_runtime::spawn_blocking(move || {
        let st = gamedata::load_state(&root);
        if st.current_build.is_none() {
            return Vec::new();
        }
        gamedata::gems_at(&root, &st, &names, char_level)
    })
    .await
    .map_err(|e| e.to_string())
}

/// Anoint lệch giữa ExileDB và anoints.json (PoB2) — màn Anoint gắn cờ theo tên. Không có dữ liệu → [].
#[tauri::command]
async fn gamedata_anoint_flags(app: AppHandle) -> Result<Vec<gamedata::AnointFlag>, String> {
    let root = gamedata_root(&app)?;
    tauri::async_runtime::spawn_blocking(move || gamedata::current_anoint_flags(&root, &gamedata::load_state(&root)))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn gamedata_changes(app: AppHandle) -> Result<Option<gamedata::ChangesView>, String> {
    let root = gamedata_root(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let changes = gamedata::load_changes(&root)?;
        let refs = current_build_refs(&app);
        let touched = gamedata::touches_build(&changes, &refs);
        Some(gamedata::ChangesView { changes, touched })
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn gamedata_mark_seen(app: AppHandle) -> Result<(), String> {
    gamedata::mark_seen(&gamedata_root(&app)?)
}

#[tauri::command]
fn gamedata_set_auto(app: AppHandle, on: bool) -> Result<(), String> {
    gamedata::set_auto(&gamedata_root(&app)?, on)
}

#[tauri::command]
async fn gamedata_lookup(app: AppHandle, kind: String, name: String) -> Result<Option<serde_json::Value>, String> {
    let root = gamedata_root(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let st = gamedata::load_state(&root);
        gamedata::lookup(&root, &st, &kind, &name)
    })
    .await
    .map_err(|e| e.to_string())
}

/// Kiểm nền sau 30 s kể từ lúc mở app (không popup, chỉ log).
fn spawn_gamedata_check(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(30));
        let accepted = app.state::<AppState>().config.lock().unwrap().disclosure_accepted_at.is_some();
        let Ok(root) = gamedata_root(&app) else { return };
        if !accepted || !gamedata::load_state(&root).auto_check {
            return;
        }
        let _ = gamedata_run(&app, false);
    });
}

#[tauri::command]
fn reset_disclosure(state: State<AppState>) -> Result<(), String> {
    let mut c = state.config.lock().unwrap();
    c.disclosure_accepted_at = None;
    c.save(&state.config_path)
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}


// ---------- 4b–4f ----------

fn current_build_dir(state: &AppState) -> Result<PathBuf, String> {
    state
        .config
        .lock()
        .unwrap()
        .build_dir
        .clone()
        .map(PathBuf::from)
        .ok_or_else(|| "chưa đặt thư mục build".to_string())
}

fn current_league(dir: &std::path::Path) -> Option<String> {
    plan::load_build(dir).ok().and_then(|b| b.league)
}

fn cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_cache_dir().map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_item(text: String, window: tauri::Window, app: AppHandle, state: State<'_, AppState>) -> Result<check::CheckResult, String> {
    let dir = current_build_dir(&state)?;
    let cache = cache_dir(&app)?;
    // pob2 chỉ nhận text Ctrl+C thường: bỏ header `{...}` và khoảng roll.
    let job = pob2svc::item_job(window.label(), &text);
    let text = item_text::to_plain(&text);
    tauri::async_runtime::spawn_blocking(move || pob2svc::run_as(job, || check::check_item_blocking(&dir, &cache, &text)))
        .await
        .map_err(|e| e.to_string())?
}

/// Spec 31: phôi Normal/Magic này có đáng giữ để craft không (pob2, không gọi mạng).
#[tauri::command]
async fn craft_base(text: String, window: tauri::Window, app: AppHandle, state: State<'_, AppState>) -> Result<craftbase::CraftBase, String> {
    let (build, min_ex) = {
        let c = state.config.lock().unwrap();
        (c.build_dir.clone().map(PathBuf::from), c.filter_extra.min_ex)
    };
    let cache = cache_dir(&app)?;
    let local = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    let job = pob2svc::item_job(window.label(), &text);
    tauri::async_runtime::spawn_blocking(move || {
        let vals = valuables::load(&local.join(itemfilter::VALUES_FILE));
        let bases = valuables::base_values(&local.join(itemfilter::BASES_FILE));
        pob2svc::run_as(job, || craftbase::inspect_blocking(build.as_deref(), &cache, &text, vals.as_ref(), &bases, min_ex))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Spec 31: lộ trình craft tiếp tới các mod đã chọn.
#[tauri::command]
async fn craft_base_route(text: String, want: Vec<String>, window: tauri::Window, app: AppHandle) -> Result<freecraft::PlanView, String> {
    let cache = cache_dir(&app)?;
    let job = pob2svc::item_job(window.label(), &text);
    tauri::async_runtime::spawn_blocking(move || pob2svc::run_as(job, || craftbase::route_blocking(&cache, &text, want))).await.map_err(|e| e.to_string())?
}

/// Spec 14 C: so món với các build đã lưu khác (pob2, không LLM).
#[tauri::command]
async fn builds_that_use(text: String, window: tauri::Window, app: AppHandle, state: State<'_, AppState>) -> Result<fitbuilds::FitResult, String> {
    let (root, cur) = {
        let c = state.config.lock().unwrap();
        (c.builds_root.clone(), c.build_dir.clone())
    };
    let cur = cur.map(PathBuf::from);
    let root = match root.map(PathBuf::from) {
        Some(r) => r,
        None => cur
            .as_deref()
            .and_then(|p| p.parent())
            .map(PathBuf::from)
            .ok_or_else(|| "chưa chọn thư mục build".to_string())?,
    };
    let cache = cache_dir(&app)?;
    let job = pob2svc::item_job(window.label(), &text);
    let text = item_text::to_plain(&text);
    let t0 = std::time::Instant::now();
    let r = tauri::async_runtime::spawn_blocking(move || pob2svc::run_as(job, || fitbuilds::builds_that_use_blocking(&root, cur.as_deref(), &cache, &text)))
        .await
        .map_err(|e| e.to_string())?;
    match &r {
        Ok(f) => log_line(&app, &format!("builds_that_use builds={} skipped={} {}ms", f.builds.len(), f.skipped, t0.elapsed().as_millis())),
        Err(e) => log_line(&app, &format!("builds_that_use lỗi: {e}")),
    }
    r
}

/// T4: bản nháp bộ lọc từ text món đồ (không mạng).
#[tauri::command]
fn price_draft(text: String, mode: String) -> Result<trade::QueryDraft, String> {
    trade::draft_for_text(&text, trade::Mode::parse(&mode)?)
}

/// T2/T4: đúng 1 search + ≤1 fetch mỗi lần bấm (xem trade.rs); trúng cache thì 0 request.
#[tauri::command]
async fn price_check(
    text: String,
    mode: String,
    draft: Option<trade::QueryDraft>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<trade::PriceResult, String> {
    let mode_v = trade::Mode::parse(&mode)?;
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        trade::price_check_blocking(&text, mode_v, draft, league, &limiter)
    })
    .await
    .map_err(|e| e.to_string())?;
    match &res {
        Ok(r) => log_line(
            &app,
            &format!("price_check mode={mode} league={} total={} cached={}", r.league, r.total, r.cached),
        ),
        Err(e) => log_line(&app, &format!("price_check mode={mode} lỗi: {e}")),
    }
    res
}

/// "Xem thêm": đúng 1 fetch cho tối đa 10 id của lượt tìm trước.
#[tauri::command]
async fn price_more(
    search_id: String,
    ids: Vec<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<trade::Listing>, String> {
    let limiter = state.trade_limiter.clone();
    let res = tauri::async_runtime::spawn_blocking(move || trade::price_more_blocking(&search_id, &ids, &limiter))
        .await
        .map_err(|e| e.to_string())?;
    if let Err(e) = &res {
        log_line(&app, &format!("price_more lỗi: {e}"));
    }
    res
}

/// T4b: link chợ web cho bản nháp (không tốn lượt tìm; tối đa 1 GET league nếu chưa biết).
#[tauri::command]
async fn trade_link(draft: trade::QueryDraft, state: State<'_, AppState>) -> Result<String, String> {
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    tauri::async_runtime::spawn_blocking(move || trade::trade_link_blocking(&league, &draft, &limiter))
        .await
        .map_err(|e| e.to_string())?
}

/// T5: danh sách ô đang có đồ (không gọi chợ).
#[tauri::command]
async fn upgrade_slots(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let dir = current_build_dir(&state)?;
    tauri::async_runtime::spawn_blocking(move || upgrade::upgrade_slots_blocking(&dir))
        .await
        .map_err(|e| e.to_string())?
}

/// D4: PoB2 thử từng anoint trên amulet đang đeo; tiến độ qua sự kiện `anoint-progress`.
#[tauri::command]
async fn anoint_rank(window: tauri::Window, app: AppHandle, state: State<'_, AppState>) -> Result<anoint::AnointResult, String> {
    let dir = current_build_dir(&state)?;
    let label = window.label().to_owned();
    let app2 = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        anoint::anoint_rank_blocking(&dir, &|done, total| {
            let _ = app2.emit_to(label.as_str(), "anoint-progress", serde_json::json!({ "done": done, "total": total }));
        })
    })
    .await
    .map_err(|e| e.to_string())?;
    match &res {
        Ok(r) => log_line(&app, &format!("anoint_rank rows={} zero={} invalid={}", r.rows.len(), r.zero, r.invalid)),
        Err(e) => log_line(&app, &format!("anoint_rank lỗi: {e}")),
    }
    res
}

/// 7a: sức mạnh từng node cây passive theo PoB2 (`stat` = "dps" | "ehp"), ~8 giây/lần, có cache.
#[tauri::command]
async fn node_power(stat: String, app: AppHandle, state: State<'_, AppState>) -> Result<power::PowerResult, String> {
    let dir = current_build_dir(&state)?;
    let res = tauri::async_runtime::spawn_blocking(move || power::node_power_blocking(&dir, &stat))
        .await
        .map_err(|e| e.to_string())?;
    match &res {
        Ok(r) => log_line(&app, &format!("node_power {} nodes={}", r.stat, r.nodes.len())),
        Err(e) => log_line(&app, &format!("node_power lỗi: {e}")),
    }
    res
}

/// Ô này còn tăng được bao nhiêu nếu đổi sang một món Rare hợp build (pob2, không gọi chợ).
#[tauri::command]
async fn upgrade_room(slot: String, app: AppHandle, state: State<'_, AppState>) -> Result<room::Room, String> {
    let dir = current_build_dir(&state)?;
    let s = slot.clone();
    let res = tauri::async_runtime::spawn_blocking(move || room::room_blocking(&dir, &s)).await.map_err(|e| e.to_string())?;
    if let Err(e) = &res {
        log_line(&app, &format!("upgrade_room slot={slot} lỗi: {e}"));
    }
    res
}

/// Nghe thử tiếng báo khách trade.
#[tauri::command]
fn trade_sound_test(volume: u8) {
    sound::ding(volume);
}

/// T5: PoB2 tính trọng số mod cho 1 ô (không gọi chợ).
#[tauri::command]
async fn upgrade_draft(slot: String, app: AppHandle, state: State<'_, AppState>) -> Result<upgrade::UpgradeDraft, String> {
    let dir = current_build_dir(&state)?;
    let s = slot.clone();
    let res = tauri::async_runtime::spawn_blocking(move || upgrade::upgrade_draft_blocking(&dir, &s))
        .await
        .map_err(|e| e.to_string())?;
    match &res {
        Ok(d) => log_line(&app, &format!("upgrade_draft slot={slot} weights={}", d.weights.len())),
        Err(e) => log_line(&app, &format!("upgrade_draft slot={slot} lỗi: {e}")),
    }
    res
}

/// T5: đúng 1 search + ≤1 fetch; chấm điểm chạy trong pob2 trên máy.
#[tauri::command]
async fn upgrade_search(
    draft: upgrade::UpgradeDraft,
    budget: Option<f64>,
    instant: bool,
    max_level: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<upgrade::UpgradeResult, String> {
    let dir = current_build_dir(&state)?;
    let path = prices_path(&app)?;
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        upgrade::upgrade_search_blocking(&dir, &draft, budget, instant, max_level, &league, &path, &limiter)
    })
    .await
    .map_err(|e| e.to_string())?;
    match &res {
        Ok(r) => log_line(
            &app,
            &format!("upgrade_search cached={} total={} evaluated={}", r.cached, r.total, r.evaluated),
        ),
        Err(e) => log_line(&app, &format!("upgrade_search lỗi: {e}")),
    }
    res
}

/// T5: link chợ web cho nháp trọng số (không tốn lượt tìm).
#[tauri::command]
async fn upgrade_trade_link(
    draft: upgrade::UpgradeDraft,
    budget: Option<f64>,
    instant: bool,
    max_level: Option<u32>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let body = upgrade::query_from_upgrade(&draft, budget, instant, max_level);
        trade::body_link_blocking(&league, &body, &limiter)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// T5: vá trade_kernel.lua của pob2 (xem upgrade::patch_pob2_kernel).
#[tauri::command]
async fn patch_pob2(app: AppHandle) -> Result<String, String> {
    let res = tauri::async_runtime::spawn_blocking(upgrade::patch_pob2_kernel)
        .await
        .map_err(|e| e.to_string())?;
    match &res {
        Ok(m) => log_line(&app, &format!("patch_pob2: {m}")),
        Err(e) => log_line(&app, &format!("patch_pob2 lỗi: {e}")),
    }
    res
}

/// T4d: giá đổi 1 currency (cache < 30 phút thì 0 request, ngược lại 1 POST exchange).
#[tauri::command]
async fn currency_quote(
    name: String,
    force: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<prices::CurrencyQuote, String> {
    let path = prices_path(&app)?;
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        prices::currency_quote_blocking(&name, force, &league, &path, &limiter)
    })
    .await
    .map_err(|e| e.to_string())?;
    match &res {
        Ok(q) => log_line(&app, &format!("currency_quote id={} force={force} cached={}", q.id, q.from_cache)),
        Err(e) => log_line(&app, &format!("currency_quote force={force} lỗi: {e}")),
    }
    res
}

#[tauri::command]
async fn measure_build(app: AppHandle, state: State<'_, AppState>) -> Result<stats::StatSheet, String> {
    let dir = current_build_dir(&state)?;
    let cache = cache_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || stats::measure_blocking(&dir, &cache))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_cached_stats(app: AppHandle, state: State<'_, AppState>) -> Result<Option<stats::StatSheet>, String> {
    let dir = current_build_dir(&state)?;
    let cache = cache_dir(&app)?;
    Ok(stats::cached_blocking(&dir, &cache))
}

#[tauri::command]
fn read_clipboard_once()-> copy::ClipRead {
    copy::read_clipboard_once()
}

/// Đọc Client.txt 1 lần (xem `clientlog::read_log`) và chọn stage theo level. Dùng cho hotkey và nút "Đồng bộ".
pub fn level_sync_impl(app: &AppHandle) -> Result<clientlog::LevelSync, String> {
    let state = app.state::<AppState>();
    let path = state
        .config
        .lock()
        .unwrap()
        .client_log_path
        .clone()
        .ok_or_else(|| "chưa đặt đường dẫn Client.txt (mở ⚙ → Game)".to_string())?;
    let (st, session) = clientlog::read_log(std::path::Path::new(&path))?;
    let stage_index = stage_index_for(&state, &st);
    publish_snapshot(app, &st, &session, stage_index, &path, false);
    Ok(clientlog::LevelSync { state: st, session, stage_index, path })
}

/// Chọn stage của build hiện tại theo level nhân vật (hoặc level vùng).
pub fn stage_index_for(state: &AppState, st: &clientlog::LogState) -> Option<usize> {
    match (current_build_dir(state), st.char_level.or(st.area_level)) {
        (Ok(dir), Some(level)) => plan::load_build(&dir).ok().and_then(|b| {
            let bounds: Vec<_> = b.stages.iter().map(|s| (s.level_from, s.level_to)).collect();
            clientlog::pick_stage(&bounds, level)
        }),
        _ => None,
    }
}

/// Lưu snapshot vào AppState và phát `log-state` tới mọi cửa sổ.
pub fn publish_snapshot(
    app: &AppHandle,
    st: &clientlog::LogState,
    session: &clientlog::SessionStats,
    stage_index: Option<usize>,
    path: &str,
    live: bool,
) {
    let snap = clientlog::LogSnapshot {
        state: st.clone(),
        session: session.clone(),
        stage_index,
        path: path.to_owned(),
        read_at: now_rfc3339(),
        live,
    };
    *app.state::<AppState>().snapshot.lock().unwrap() = Some(snap.clone());
    let _ = app.emit("log-state", snap);
}

#[tauri::command]
async fn level_sync(app: AppHandle) -> Result<clientlog::LevelSync, String> {
    tauri::async_runtime::spawn_blocking(move || level_sync_impl(&app))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn find_client_logs() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(clientlog::find_client_logs).await.map_err(|e| e.to_string())
}

/// Hộp thoại mở file của Windows để chọn Client.txt (chủ = cửa sổ chính để nổi trên overlay). Hủy → None.
#[tauri::command]
async fn pick_client_log(app: AppHandle) -> Result<Option<String>, String> {
    let owner = app
        .get_webview_window("main")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0);
    tauri::async_runtime::spawn_blocking(move || open_file_dialog(owner))
        .await
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
fn open_file_dialog(owner: isize) -> Option<String> {
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
    let filter = wide("Client.txt\0Client.txt\0Text (*.txt)\0*.txt\0\0");
    let title = wide(&format!("{}\0", lang::t("Chọn Client.txt (thư mục logs của game)")));
    let mut buf = vec![0u16; 1024];
    // SAFETY: các buffer sống tới hết lời gọi; struct khởi tạo đủ trường cần dùng, còn lại 0.
    let ok = unsafe {
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = owner as _;
        ofn.lpstrFilter = filter.as_ptr();
        ofn.lpstrFile = buf.as_mut_ptr();
        ofn.nMaxFile = buf.len() as u32;
        ofn.lpstrTitle = title.as_ptr();
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        GetOpenFileNameW(&mut ofn)
    };
    if ok == 0 {
        return None;
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..n]))
}

#[cfg(not(windows))]
fn open_file_dialog(_owner: isize) -> Option<String> {
    None
}

/// Hộp thoại chọn thư mục của Windows (chủ = cửa sổ chính). Hủy → None.
#[tauri::command]
async fn pick_folder(app: AppHandle) -> Result<Option<String>, String> {
    let owner = app
        .get_webview_window("main")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0);
    tauri::async_runtime::spawn_blocking(move || folder_dialog(owner))
        .await
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
fn folder_dialog(owner: isize) -> Option<String> {
    use windows_sys::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows_sys::Win32::UI::Shell::{
        SHBrowseForFolderW, SHGetPathFromIDListW, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW,
    };
    let title: Vec<u16> = lang::t("Chọn thư mục").encode_utf16().chain([0]).collect();
    let mut buf = vec![0u16; 1024];
    // SAFETY: COM khởi tạo trên luồng blocking riêng rồi gỡ; title/buf sống tới hết lời gọi;
    // PIDL trả về được giải phóng bằng CoTaskMemFree.
    let ok = unsafe {
        let hr = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as _);
        let mut bi: BROWSEINFOW = std::mem::zeroed();
        bi.hwndOwner = owner as _;
        bi.lpszTitle = title.as_ptr();
        bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
        let pidl = SHBrowseForFolderW(&bi);
        let ok = !pidl.is_null() && SHGetPathFromIDListW(pidl, buf.as_mut_ptr()) != 0;
        if !pidl.is_null() {
            CoTaskMemFree(pidl as _);
        }
        if hr >= 0 {
            CoUninitialize();
        }
        ok
    };
    if !ok {
        return None;
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..n]))
}

#[cfg(not(windows))]
fn folder_dialog(_owner: isize) -> Option<String> {
    None
}

#[tauri::command]
fn set_client_log_path(path: String, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let p = path.trim();
    if !std::path::Path::new(p).is_file() {
        return Err(format!("không thấy file {p}"));
    }
    {
        let mut c = state.config.lock().unwrap();
        c.client_log_path = Some(p.to_owned());
        c.save(&state.config_path)?;
    }
    watcher::restart(&app); // đường dẫn đổi → watcher đọc lại từ đầu
    Ok(())
}

#[tauri::command]
fn set_advisor_prefs(sell_threshold_ex: f64, keep_gain_pct: f64, state: State<AppState>) -> Result<(), String> {
    if !sell_threshold_ex.is_finite() || !keep_gain_pct.is_finite() {
        return Err("giá trị không hợp lệ".into());
    }
    let mut c = state.config.lock().unwrap();
    c.advisor.sell_threshold_ex = sell_threshold_ex.clamp(0.0, 1000.0);
    c.advisor.keep_gain_pct = keep_gain_pct.clamp(0.0, 100.0);
    c.save(&state.config_path)
}

/// Cố vấn tầng 0: luật cứng, không LLM, không request mạng.
#[tauri::command]
fn advise_item(input: advisor::AdviceInput, app: AppHandle, state: State<AppState>) -> Result<advisor::Advice, String> {
    let prefs = state.config.lock().unwrap().advisor.clone();
    let char_level = state.snapshot.lock().unwrap().as_ref().and_then(|s| s.state.char_level);
    prices::ensure_rates(&app);
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let cache = prices_path(&app).map(|p| prices::load_cache(&p)).unwrap_or_default();
    let age = prices::rates_age(&cache, &league, trade::now_secs());
    // Khác league thì tỉ giá không dùng được.
    let same = league.trim().is_empty() || cache.league == league.trim();
    let mut rates: std::collections::HashMap<String, f64> =
        cache.rates.into_iter().filter(|_| same).map(|(id, r)| (id, r.exalted)).collect();
    rates.insert("exalted".into(), 1.0);
    let rates_days = age.map(|a| a / 86_400).filter(|d| *d > 0);
    // Unique: so dòng explicit với ExileDB (uniques.json nhỏ, tra có cache). Chưa có dữ liệu → bỏ qua.
    let unique = match (input.rarity.as_deref(), input.name.as_deref()) {
        (Some(r), Some(n)) if r.eq_ignore_ascii_case("unique") => gamedata_root(&app).ok().and_then(|root| {
            let st = gamedata::load_state(&root);
            gamedata::lookup(&root, &st, "uniques", n).map(|rec| uniques::analyze(&rec, &input.explicits))
        }),
        _ => None,
    };
    let ctx = advisor::Ctx { char_level, sell_threshold_ex: prefs.sell_threshold_ex, keep_gain_pct: prefs.keep_gain_pct, rates, rates_days, unique };
    Ok(advisor::advise(&input, &ctx))
}

fn load_inventory(state: &AppState) -> Result<(PathBuf, Inventory), String> {
    let dir = current_build_dir(state)?;
    let inv = inventory::load(&dir, current_league(&dir))?;
    Ok((dir, inv))
}

#[tauri::command]
fn get_inventory(state: State<AppState>) -> Result<Inventory, String> {
    load_inventory(&state).map(|(_, i)| i)
}

fn prices_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("prices.json"))
}

/// T3: giá đã lưu (không mạng).
#[tauri::command]
fn get_stash_prices(app: AppHandle, state: State<AppState>) -> Result<prices::PriceView, String> {
    let (_, inv) = load_inventory(&state)?;
    prices::ensure_rates(&app);
    Ok(prices::cached_view(&inv, &prices_path(&app)?))
}

/// T3: đúng 1 POST exchange mỗi lần bấm (xem prices.rs).
#[tauri::command]
async fn refresh_stash_prices(app: AppHandle, state: State<'_, AppState>) -> Result<prices::PriceView, String> {
    let (_, inv) = load_inventory(&state)?;
    let path = prices_path(&app)?;
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let res = tauri::async_runtime::spawn_blocking(move || prices::refresh_blocking(&inv, &league, &path, &limiter))
        .await
        .map_err(|e| e.to_string())?;
    match &res {
        Ok(v) => log_line(
            &app,
            &format!(
                "refresh_stash_prices league={} queries={} priced={} ninja types={:?} lines={}",
                v.league,
                v.queried,
                prices::count_priced(v),
                v.ninja_types,
                v.ninja_lines
            ),
        ),
        Err(e) => log_line(&app, &format!("refresh_stash_prices lỗi: {e}")),
    }
    res
}

#[tauri::command]
fn save_inventory(inv: Inventory, state: State<AppState>) -> Result<(), String> {
    let dir = current_build_dir(&state)?;
    inventory::save(&dir, &inv)
}

#[tauri::command]
fn apply_currency(name: String, count: u32, mode: String, app: AppHandle, state: State<AppState>) -> Result<Inventory, String> {
    let (dir, mut inv) = load_inventory(&state)?;
    inventory::apply_currency_to(&mut inv, &name, count, &mode, &now_rfc3339())?;
    inventory::save(&dir, &inv)?;
    let _ = app.emit("inventory-changed", ());
    Ok(inv)
}

#[tauri::command]
fn add_item_text(text: String, note: String, app: AppHandle, state: State<AppState>) -> Result<Inventory, String> {
    let (dir, mut inv) = load_inventory(&state)?;
    inventory::add_item_to(&mut inv, &text, &note, &now_rfc3339())?;
    inventory::save(&dir, &inv)?;
    let _ = app.emit("inventory-changed", ());
    Ok(inv)
}

#[tauri::command]
fn list_crafts(app: AppHandle, state: State<AppState>) -> Result<Vec<craft::CraftGuide>, String> {
    let (dir, inv) = load_inventory(&state)?;
    prices::ensure_rates(&app);
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    // Chỉ đọc cache poe.ninja/chợ đã có (không mạng); khác league → coi như chưa có giá.
    let mut cache = prices_path(&app).map(|p| prices::load_cache(&p)).unwrap_or_default();
    if !league.is_empty() && cache.league != league {
        cache = prices::PriceCache::default();
    }
    let rate = cache.rates.get("divine").map(|r| r.exalted);
    craft::list(&dir, &inv, rate, trade::now_secs() as i64, &cache)
}

#[tauri::command]
async fn craft_next(id: String, text: String, app: AppHandle, state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    if !craft::valid_id(&id) {
        return Err("id craft không hợp lệ".into());
    }
    let dir = current_build_dir(&state)?;
    let tp = dir.join("craft").join(format!("{id}.target.json"));
    let raw = std::fs::read_to_string(&tp).map_err(|_| format!("hướng dẫn '{id}' chưa có target.json"))?;
    let target: craft::CraftTarget = serde_json::from_str(raw.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("target.json hỏng: {e}"))?;
    let cache = cache_dir(&app)?;
    let text = item_text::to_plain(&text);
    tauri::async_runtime::spawn_blocking(move || craft::next_blocking(&cache, &target, &text))
        .await
        .map_err(|e| e.to_string())?
}

// ---- Craft tự do (spec 22 phần 2) ----

#[tauri::command]
fn craft_slots() -> Vec<freecraft::SlotInfo> {
    freecraft::slot_infos()
}

#[tauri::command]
async fn craft_bases(slot: String) -> Result<freecraft::BaseList, String> {
    tauri::async_runtime::spawn_blocking(move || freecraft::bases_blocking(&slot)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn craft_mods(base: String, ilvl: u32) -> Result<freecraft::ModsView, String> {
    tauri::async_runtime::spawn_blocking(move || freecraft::mods_blocking(&base, ilvl)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn craft_plan_free(spec: freecraft::FreeSpec, state: State<'_, AppState>) -> Result<freecraft::PlanView, String> {
    let dir = if spec.auto { Some(current_build_dir(&state)?) } else { None };
    tauri::async_runtime::spawn_blocking(move || freecraft::plan_blocking(dir.as_deref(), &spec))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn regex_make(spec: regexgen::RegexSpec) -> Result<regexgen::RegexOut, String> {
    tauri::async_runtime::spawn_blocking(move || regexgen::make_blocking(&spec)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn craft_save(name: String, spec: freecraft::FreeSpec, plan: serde_json::Value, state: State<AppState>) -> Result<String, String> {
    let dir = current_build_dir(&state)?;
    freecraft::save_blocking(&dir, &name, &spec, &plan)
}

const LOG_MAX: u64 = 1 << 20;

/// Quá `max` byte → đổi tên thành `overlay.log.1` (đè bản cũ).
fn rotate_log(path: &std::path::Path, max: u64) {
    if std::fs::metadata(path).is_ok_and(|m| m.len() > max) {
        let _ = std::fs::rename(path, path.with_extension("log.1"));
    }
}

#[cfg(test)]
mod log_tests {
    #[test]
    fn rotates_only_when_too_big() {
        let d = std::env::temp_dir().join(format!("ovl-rot-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("overlay.log");
        std::fs::write(&p, "12345").unwrap();
        super::rotate_log(&p, 5);
        assert!(p.exists());
        super::rotate_log(&p, 4);
        assert!(!p.exists() && d.join("overlay.log.1").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// Ghi 1 dòng vào `app_log_dir()/overlay.log` (chỉ trạng thái app/hotkey, không ghi dữ liệu game).
pub fn log_line(app: &AppHandle, msg: &str) {
    use std::io::Write;
    let Ok(dir) = app.path().app_log_dir() else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("overlay.log");
    rotate_log(&path, LOG_MAX);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} {msg}", now_rfc3339());
    }
}

fn tray_menu(app: &impl Manager<tauri::Wry>) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem};
    let item = |id: &str, text| MenuItem::with_id(app, id, lang::t(text), true, None::<&str>);
    Menu::with_items(app, &[&item("toggle", "Hiện / ẩn cửa sổ chính")?, &item("bar", "Thanh nút")?, &item("pause", "Ẩn / hiện lại tất cả")?, &item("quit", "Thoát")?])
}

/// Icon khay: bấm trái = hiện/ẩn; menu chuột phải: cửa sổ chính, thanh nút, ẩn / hiện lại tất cả, thoát.
fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    let menu = tray_menu(app)?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("VPoe2")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "quit" => app.exit(0),
            id => tray_action(app, id),
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                tray_action(tray.app_handle(), "toggle");
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Handler khay chạy trên luồng chính → làm ở luồng riêng (tạo cửa sổ, đăng ký phím).
fn tray_action(app: &AppHandle, id: &str) {
    let (app, id) = (app.clone(), id.to_owned());
    std::thread::spawn(move || match id.as_str() {
        "toggle" => hotkeys::toggle(&app),
        "pause" => hotkeys::toggle_pause(&app),
        "bar" => {
            // Đang ẩn tất cả thì ý người dùng là gọi lại, không phải tắt thanh nút.
            let res = if hotkeys::resume(&app) { panels::open(&app, "bar", None) } else { panels::toggle(&app, "bar") };
            if let Err(e) = res {
                log_line(&app, &format!("bảng bar: {e}"));
            }
        }
        _ => {}
    });
}

pub fn run() {
    tauri::Builder::default()
        // Phải đứng đầu: mở exe lần 2 thì chỉ hiện cửa sổ của bản đang chạy.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            log_line(app, "mở lần 2 → hiện cửa sổ bản đang chạy");
            hotkeys::show_overlay(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        hotkeys::handle(app, shortcut);
                    }
                })
                .build(),
        )
        .plugin(webguard::app_plugin())
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            let config_path = dir.join("config.json");
            let mut config = Config::load(&config_path);
            lang::set(&config.lang);
            panels::reset_open_on_start(&mut config.panels);
            app.manage(AppState {
                config: Mutex::new(config),
                config_path,
                paused: Mutex::new(false),
                hotkey_errors: Mutex::new(Vec::new()),
                last_item: Mutex::new(None),
                snapshot: Mutex::new(None),
                route_craft: AtomicBool::new(false),
                item_pinned: AtomicBool::new(false),
                watcher: Mutex::new(None),
                registered_hotkeys: Mutex::new(Vec::new()),
                trade_limiter: std::sync::Arc::new(Mutex::new(trade::Limiter::default())),
            });
            log_line(app.handle(), "khởi động");
            let main_rect = app.state::<AppState>().config.lock().unwrap().windows.main;
            if let Some(w) = app.get_webview_window("main") {
                panels::restore_window(app.handle(), &w, main_rect);
            }
            hotkeys::register_all(app.handle());
            if let Err(e) = build_tray(app) {
                log_line(app.handle(), &format!("không tạo được icon khay: {e}"));
            }
            // Hiện ngay khi mở app (lần đầu là màn disclosure); hotkey dùng để ẩn/hiện sau đó.
            let (on_top, show) = {
                let st = app.state::<AppState>();
                let c = st.config.lock().unwrap();
                (c.always_on_top, c.show_on_start)
            };
            for label in window_labels() {
                if let Some(w) = app.get_webview_window(label) {
                    let _ = panels::set_on_top(&w, on_top);
                }
            }
            if show && !webguard::keep_main_hidden() {
                hotkeys::show_overlay(app.handle());
            }
            watcher::restart(app.handle());
            spawn_gamedata_check(app.handle().clone());
            prices::ensure_rates(app.handle());
            panels::spawn(app.handle().clone());
            itemfilter::spawn_auto_update(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            // Đóng cửa sổ = ẩn (thoát app qua menu khay / quit_app).
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if panels::find(window.label()).is_some() {
                    let (app, label) = (window.app_handle().clone(), window.label().to_owned());
                    std::thread::spawn(move || panels::close(&app, &label));
                } else if let Some(w) = window.app_handle().get_webview_window(window.label()) {
                    panels::hide_any(&w);
                }
                return;
            }
            if window.label() == "search" && matches!(event, tauri::WindowEvent::Focused(false)) {
                panels::search_blurred(window.app_handle());
            }
            if matches!(event, tauri::WindowEvent::Focused(false)) {
                panels::keyboard_lost(window.app_handle(), window.label());
            }
            if matches!(event, tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_)) {
                panels::schedule_save_rect(window.app_handle(), window.label());
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            lang::get_lang,
            lang::set_lang,
            accept_disclosure,
            set_build_dir,
            load_build,
            build_milestones,
            levelsplan::build_levels,
            levelsplan::compute_levels,
            levelsplan::levels_running,
            hide_overlay,
            list_builds,
            set_ui_prefs,
            open_log_folder,
            reset_disclosure,
            open_exiledb,
            open_craftofexile,
            gamedata_status,
            gamedata_check,
            gamedata_verify,
            gamedata_gems_at,
            gamedata_anoint_flags,
            gamedata_changes,
            gamedata_mark_seen,
            gamedata_set_auto,
            gamedata_lookup,
            gem_icon,
            clear_icon_cache,
            quit_app,
            check_item,
            panels::panels_state,
            panels::panel_toggle,
            panels::panel_open,
            panels::panel_close,
            panels::panel_set,
            panels::panel_hit_rects,
            panels::panel_keyboard,
            panels::panel_take_nav,
            pobimport::character_current,
            regex_make,
            builds_that_use,
            craft_base,
            craft_base_route,
            price_draft,
            price_check,
            price_more,
            shop::shop_catalog,
            shop::shop_search,
            shop::exchange_search,
            trade_link,
            set_trade_prefs,
            chat::chat_quick,
            chat::chat_trade,
            chat::chat_preview,
            chat::chat_whisper_listing,
            chat::paste_stash_search,
            chat::set_stash_regex,
            tradelog::trades_state,
            tradelog::trade_set,
            tradelog::trade_lang,
            tradelog::trade_history,
            tradelog::trade_history_clear,
            watchlist::watch_list,
            watchlist::watch_add,
            watchlist::watch_remove,
            watchlist::watch_rename,
            watchlist::watch_refresh,
            anoint_rank,
            node_power,
            upgrade_slots,
            upgrade_draft,
            upgrade_room,
            trade_sound_test,
            gear::wear_slots,
            gear::wear_item,
            gear::wear_undo,
            newbuild::new_build_read,
            newbuild::new_build_main,
            newbuild::new_build_create,
            upgrade_search,
            upgrade_trade_link,
            patch_pob2,
            currency_quote,
            measure_build,
            get_cached_stats,
            read_clipboard_once,
            level_sync,
            find_client_logs,
            set_client_log_path,
            itemfilter::filter_status,
            itemfilter::filter_install,
            itemfilter::set_filter_prefs,
            itemdb::item_kinds,
            itemfilter::filter_keep,
            itemfilter::filter_bases,
            valuables::unique_price,
            autostart::autostart_get,
            autostart::autostart_set,
            itemfilter::filter_base_measure,
            pick_client_log,
            pobimport::pob_current_status,
            pobimport::pob_import_code,
            pobimport::pob_import_file,
            pobimport::pob_current_clear,
            pobimport::pick_pob_xml,
            pick_folder,
            get_inventory,
            get_stash_prices,
            refresh_stash_prices,
            save_inventory,
            apply_currency,
            add_item_text,
            list_crafts,
            craft_next,
            craft_slots,
            craft_bases,
            craft_mods,
            craft_plan_free,
            craft_save,
            hotkeys::hotkey_actions,
            hotkeys::set_hotkey,
            hotkeys::reset_hotkeys,
            reset_window_positions,
            set_setup_done,
            get_log_snapshot,
            journal::map_journal,
            set_advisor_prefs,
            advise_item,
            diagnostics,
            read_log_tail,
            copy_text,
            get_last_item,
            hide_window,
            show_window,
            set_item_pinned,
            show_main_tab,
            set_route_craft,
            open_market,
            open_listing,
            open_link
        ])
        .build(tauri::generate_context!())
        .expect("lỗi khi chạy overlay")
        .run(|_app, event| {
            if let tauri::RunEvent::Exit = event {
                pob2svc::shutdown();
            }
        });
}
