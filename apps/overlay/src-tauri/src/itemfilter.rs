//! ItemFilter NeverSink (PoE2): kiểm release mới nhất và ghi file `.filter` vào
//! `Documents\My Games\Path of Exile 2`. Chỉ ghi khi người dùng bấm hoặc bật "tự cập nhật".
use crate::config::{FilterExtra, KeepBase};
use crate::filterextra::{self, Report};
use crate::valuables::{self, BaseValue};
use crate::AppState;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager, State};

const REPO: &str = "NeverSinkDev/NeverSink-Filter-for-PoE2";
const FILE_PREFIX: &str = "NeverSink's filter 2 - ";
const STRICTNESS: [&str; 7] = [
    "0-SOFT",
    "1-REGULAR",
    "2-SEMI-STRICT",
    "3-STRICT",
    "4-VERY-STRICT",
    "5-UBER-STRICT",
    "6-UBER-PLUS-STRICT",
];
pub const STYLES: [&str; 9] = ["AURA", "COBALT", "CUSTOMSOUNDS", "DARKMODE", "MYTHIC", "NEBULA", "SUNPRISM", "VAAL", "ZEN"];
const CACHE_SECS: i64 = 24 * 3600;
/// Tự cập nhật: phần thêm theo giá được làm lại sau ngần này.
const EXTRA_SECS: i64 = 24 * 3600;
const MAX_BYTES: u64 = 30 * 1024 * 1024;

/// Tên file filter (cũng là tên file ghi ra): `NeverSink's filter 2 - 2-SEMI-STRICT[ (style) ].filter`.
pub fn filter_file_name(strictness: u8, style: &str) -> Result<String, String> {
    let s = STRICTNESS.get(strictness as usize).ok_or("strictness ngoài 0–6")?;
    if style.is_empty() {
        return Ok(format!("{FILE_PREFIX}{s}.filter"));
    }
    let up = style.to_ascii_uppercase();
    if !STYLES.contains(&up.as_str()) {
        return Err(format!("style không hợp lệ: {style}"));
    }
    Ok(format!("{FILE_PREFIX}{s} ({}) .filter", up.to_ascii_lowercase()))
}

/// Đường dẫn trong repo: file gốc, hoặc `(STYLE) TÊN/<tên file>`.
pub fn repo_path(strictness: u8, style: &str) -> Result<String, String> {
    let name = filter_file_name(strictness, style)?;
    if style.is_empty() {
        Ok(name)
    } else {
        Ok(format!("(STYLE) {}/{name}", style.to_ascii_uppercase()))
    }
}

fn encode_path(p: &str) -> String {
    let mut out = String::new();
    for b in p.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn raw_url(tag: &str, path: &str) -> String {
    format!("https://raw.githubusercontent.com/{REPO}/{}/{}", encode_path(tag), encode_path(path))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReleaseCache {
    tag: String,
    published_at: String,
    checked_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterStatus {
    pub latest_tag: Option<String>,
    pub published_at: Option<String>,
    pub installed_tag: Option<String>,
    pub dir: String,
    pub dir_exists: bool,
    pub installed_file: Option<String>,
    pub extra: Option<Installed>,
}

/// Kết quả lần cài gần nhất, để giao diện nói rõ app đã thêm gì.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub at: i64,
    pub tag: String,
    pub min_ex: f64,
    #[serde(flatten)]
    pub report: Report,
    /// Lấy giá poe.ninja lỗi hoặc thiếu.
    pub price_error: Option<String>,
}

fn now_secs() -> i64 {
    crate::trade::now_secs() as i64
}

fn cache_path(app: &AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(d.join("itemfilter-release.json"))
}

fn local_file(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join(name))
}
pub const VALUES_FILE: &str = "valuables.json";
pub const BASES_FILE: &str = "base-values.json";
const REPORT_FILE: &str = "filter-report.json";

fn load_report(app: &AppHandle) -> Option<Installed> {
    serde_json::from_str(&std::fs::read_to_string(local_file(app, REPORT_FILE).ok()?).ok()?).ok()
}

fn game_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let docs = app.path().document_dir().map_err(|e| format!("không tìm thấy thư mục Documents: {e}"))?;
    Ok(docs.join("My Games").join("Path of Exile 2"))
}

/// ureq 2 bật `native-tls` nhưng không tự gắn connector: thiếu thì báo "no TLS backend is configured".
fn agent() -> Result<ureq::Agent, String> {
    crate::trade::agent_with_timeout(std::time::Duration::from_secs(30))
}

fn fetch_release() -> Result<ReleaseCache, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let v: serde_json::Value = agent()?
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("không kiểm được bản mới: {e}"))?
        .into_json()
        .map_err(|e| format!("phản hồi GitHub lỗi: {e}"))?;
    let tag = v["tag_name"].as_str().ok_or("thiếu tag_name")?.to_owned();
    let published_at = v["published_at"].as_str().unwrap_or("").to_owned();
    Ok(ReleaseCache { tag, published_at, checked_at: now_secs() })
}

fn latest_release(app: &AppHandle, force: bool) -> Result<ReleaseCache, String> {
    let path = cache_path(app)?;
    let cached: Option<ReleaseCache> = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok());
    if let Some(c) = &cached {
        if !force && now_secs() - c.checked_at < CACHE_SECS {
            return Ok(c.clone());
        }
    }
    match fetch_release() {
        Ok(r) => {
            if let Some(d) = path.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if let Ok(t) = serde_json::to_string(&r) {
                let _ = std::fs::write(&path, t);
            }
            Ok(r)
        }
        // Offline: dùng cache cũ nếu có.
        Err(e) => cached.ok_or(e),
    }
}

fn config_snapshot(app: &AppHandle) -> (u8, String, Option<String>) {
    let st = app.state::<AppState>();
    let c = st.config.lock().unwrap();
    (c.filter_strictness, c.filter_style.clone(), c.filter_installed_tag.clone())
}

fn build_status(app: &AppHandle, rel: Option<&ReleaseCache>) -> Result<FilterStatus, String> {
    let dir = game_dir(app)?;
    let (strict, style, installed_tag) = config_snapshot(app);
    let installed_file = filter_file_name(strict, &style).ok().filter(|n| dir.join(n).is_file());
    Ok(FilterStatus {
        latest_tag: rel.map(|r| r.tag.clone()),
        published_at: rel.map(|r| r.published_at.clone()),
        installed_tag,
        dir_exists: dir.is_dir(),
        dir: dir.to_string_lossy().into_owned(),
        installed_file,
        extra: load_report(app),
    })
}

fn status_blocking(app: &AppHandle, force: bool) -> Result<FilterStatus, String> {
    // Lỗi mạng không làm mất trạng thái thư mục: latest = None.
    let rel = latest_release(app, force).ok();
    build_status(app, rel.as_ref())
}

/// Dấu của file app ghi lần trước, để biết file đang có là của app hay của người chơi.
const MARK_FILE: &str = "filter-installed.txt";

fn mark_of(body: &[u8]) -> String {
    // FNV-1a: chỉ để so giống nhau, không cần chống giả.
    let h = body.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}

/// File cùng tên mà không phải bản app vừa ghi (người chơi tự tải hoặc đã sửa) → giữ lại thành `<tên>.bak`.
fn keep_edited(dir: &Path, name: &str, mark: &Path) {
    let Ok(old) = std::fs::read(dir.join(name)) else { return };
    if std::fs::read_to_string(mark).ok().as_deref().map(str::trim) != Some(mark_of(&old).as_str()) {
        let _ = std::fs::write(dir.join(format!("{name}.bak")), old);
    }
}

/// Ghi `<tên>.part` rồi đổi tên; chỉ nhận tên bắt đầu bằng `NeverSink's filter 2 - `.
fn write_filter(dir: &Path, name: &str, body: &[u8]) -> Result<(), String> {
    if !name.starts_with(FILE_PREFIX) || name.contains(['/', '\\']) {
        return Err("tên file không hợp lệ".into());
    }
    if !dir.is_dir() {
        return Err(format!("Không thấy thư mục {} — mở game một lần để tạo, rồi thử lại.", dir.display()));
    }
    let tmp = dir.join(format!("{name}.part"));
    std::fs::write(&tmp, body).map_err(|e| format!("không ghi được file tạm: {e}"))?;
    std::fs::rename(&tmp, dir.join(name)).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("không đổi tên file: {e}")
    })
}

/// Nút Cài và lượt tự cập nhật có thể trùng lúc: cùng ghi một file.
static INSTALL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn install_blocking(app: &AppHandle) -> Result<FilterStatus, String> {
    let _one = INSTALL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = game_dir(app)?;
    if !dir.is_dir() {
        return Err(format!("Không thấy thư mục {} — mở game một lần để tạo, rồi thử lại.", dir.display()));
    }
    let (strict, style, _) = config_snapshot(app);
    let name = filter_file_name(strict, &style)?;
    let path = repo_path(strict, &style)?;
    let rel = latest_release(app, true)?;
    let resp = agent()?.get(&raw_url(&rel.tag, &path)).call().map_err(|e| format!("không tải được filter: {e}"))?;
    let mut body = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(resp.into_reader(), MAX_BYTES), &mut body)
        .map_err(|e| format!("lỗi đọc dữ liệu: {e}"))?;
    if body.is_empty() {
        return Err("file tải về rỗng".into());
    }
    let (extra, league, build_dir, limiter) = {
        let st = app.state::<AppState>();
        let c = st.config.lock().unwrap();
        (c.filter_extra.clone(), c.market_league.clone().unwrap_or_default(), c.build_dir.clone(), st.trade_limiter.clone())
    };
    let report = local_file(app, REPORT_FILE)?;
    let mark = local_file(app, MARK_FILE)?;
    keep_edited(&dir, &name, &mark);
    if extra.on {
        let src = String::from_utf8(body).map_err(|_| "file filter tải về không đọc được")?;
        let (vals, price_error) = if extra.unique || extra.currency {
            match valuables::refresh(&local_file(app, VALUES_FILE)?, &league, &limiter, &valuables::all_types()) {
                Ok((v, warn)) => (Some(v), warn),
                Err(e) => (None, Some(e)),
            }
        } else {
            (None, None)
        };
        let build = build_dir.filter(|_| extra.build).and_then(|d| crate::plan::pob_xml(Path::new(&d))).map(|x| valuables::build_bases(&x)).unwrap_or_default();
        let items = valuables::valued(&extra, vals.as_ref(), &valuables::base_values(&local_file(app, BASES_FILE)?), &build);
        let (out, rep) = filterextra::inject(&src, &items, extra.min_ex, extra.high_tier);
        body = out.into_bytes();
        let done = Installed { at: now_secs(), tag: rel.tag.clone(), min_ex: extra.min_ex, report: rep, price_error };
        write_filter(&dir, &name, &body)?;
        crate::config::write_atomic(&report, serde_json::to_string(&done).map_err(|e| e.to_string())?)?;
    } else {
        write_filter(&dir, &name, &body)?;
        let _ = std::fs::remove_file(&report);
    }
    let _ = crate::config::write_atomic(&mark, mark_of(&body));
    {
        let st = app.state::<AppState>();
        let mut c = st.config.lock().unwrap();
        c.filter_installed_tag = Some(rel.tag.clone());
        c.save(&st.config_path)?;
    }
    crate::log_line(app, &format!("đã cài item filter {name} ({})", rel.tag));
    build_status(app, Some(&rel))
}

#[tauri::command]
pub async fn filter_status(force: bool, app: AppHandle) -> Result<FilterStatus, String> {
    tauri::async_runtime::spawn_blocking(move || status_blocking(&app, force))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn filter_install(app: AppHandle) -> Result<FilterStatus, String> {
    tauri::async_runtime::spawn_blocking(move || install_blocking(&app))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn set_filter_prefs(strictness: u8, style: String, auto_update: bool, mut extra: FilterExtra, state: State<AppState>) -> Result<(), String> {
    filter_file_name(strictness, &style)?;
    if !extra.min_ex.is_finite() || extra.min_ex < 0.1 {
        return Err("Ngưỡng phải từ 0.1 Exalted".into());
    }
    let mut c = state.config.lock().unwrap();
    c.filter_strictness = strictness;
    c.filter_style = style.to_ascii_uppercase();
    c.filter_auto_update = auto_update;
    // Danh sách tự thêm chỉ đổi qua `filter_keep`: trang Filter có thể đang giữ bản cũ.
    extra.keep = std::mem::take(&mut c.filter_extra.keep);
    c.filter_extra = extra;
    c.save(&state.config_path)
}

/// "Luôn hiện base này" từ cửa sổ kiểm giá. Có hiệu lực từ lần cài filter kế tiếp.
#[tauri::command]
pub fn filter_keep(base: String, ilvl: u32, on: bool, app: AppHandle, state: State<AppState>) -> Result<FilterExtra, String> {
    if crate::itemdb::group_of(&base).is_none() {
        return Err(format!("'{base}' không có trong danh mục chợ"));
    }
    let mut c = state.config.lock().unwrap();
    c.filter_extra.keep.retain(|k| k.base != base);
    if on {
        c.filter_extra.keep.push(KeepBase { base, ilvl: ilvl.min(100) });
    }
    c.save(&state.config_path)?;
    let cfg = c.clone();
    drop(c);
    let _ = app.emit("prefs-changed", &cfg);
    Ok(cfg.filter_extra)
}

/// Bảng giá base trắng (không mạng).
#[tauri::command]
pub fn filter_bases(app: AppHandle) -> Result<Vec<BaseValue>, String> {
    Ok(valuables::base_values(&local_file(&app, BASES_FILE)?))
}

/// Đo lại một base: đúng 1 lượt tìm trên chợ.
#[tauri::command]
pub async fn filter_base_measure(base: String, ilvl: u32, app: AppHandle, state: State<'_, AppState>) -> Result<BaseValue, String> {
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let path = local_file(&app, BASES_FILE)?;
    let prices = crate::prices_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let rates = crate::prices::fresh_rates(&prices, &league, &limiter)?;
        valuables::measure(&base, ilvl, league, &rates, &limiter, &path)
    })
    .await
    .map_err(|e| e.to_string())?
}

pub fn values_path(app: &AppHandle) -> Result<PathBuf, String> {
    local_file(app, VALUES_FILE)
}

/// Việc "Item filter" của Cập nhật tất cả: chỉ đụng filter mà người chơi đã cài từ app.
pub fn update_step(app: &AppHandle) -> Result<(crate::update::State, String), String> {
    use crate::update::State;
    let s = status_blocking(app, true)?;
    let Some(old) = s.installed_tag.filter(|_| s.installed_file.is_some()) else {
        return Ok((State::Skip, "Chưa cài filter từ app".into()));
    };
    let new = s.latest_tag.unwrap_or_else(|| old.clone());
    let extra_old = {
        let st = app.state::<AppState>();
        let on = st.config.lock().unwrap().filter_extra.on;
        on && load_report(app).is_none_or(|r| now_secs() - r.at > EXTRA_SECS)
    };
    if new == old && !extra_old {
        return Ok((State::Ok, format!("NeverSink {old}")));
    }
    install_blocking(app)?;
    Ok((State::Done, if new == old { format!("NeverSink {old}, giá mới") } else { format!("NeverSink {old} → {new}") }))
}

/// Khi mở app: nếu bật tự cập nhật, và có bản mới hoặc phần thêm theo giá đã cũ hơn 1 ngày, thì cài lại (nền, lỗi chỉ ghi log).
pub fn spawn_auto_update(app: AppHandle) {
    tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(std::time::Duration::from_secs(45));
        let old = load_report(&app).is_none_or(|r| now_secs() - r.at > EXTRA_SECS);
        let (auto, installed, stale) = {
            let st = app.state::<AppState>();
            let c = st.config.lock().unwrap();
            (c.filter_auto_update, c.filter_installed_tag.clone(), c.filter_extra.on && old)
        };
        if !auto {
            return;
        }
        match latest_release(&app, false) {
            Ok(r) if stale || installed.as_deref() != Some(r.tag.as_str()) => {
                if let Err(e) = install_blocking(&app) {
                    crate::log_line(&app, &format!("tự cập nhật item filter lỗi: {e}"));
                }
            }
            Ok(_) => {}
            Err(e) => crate::log_line(&app, &format!("kiểm item filter lỗi: {e}")),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(filter_file_name(2, "").unwrap(), "NeverSink's filter 2 - 2-SEMI-STRICT.filter");
        assert_eq!(filter_file_name(0, "").unwrap(), "NeverSink's filter 2 - 0-SOFT.filter");
        assert_eq!(
            filter_file_name(2, "DARKMODE").unwrap(),
            "NeverSink's filter 2 - 2-SEMI-STRICT (darkmode) .filter"
        );
        assert_eq!(
            filter_file_name(6, "zen").unwrap(),
            "NeverSink's filter 2 - 6-UBER-PLUS-STRICT (zen) .filter"
        );
        assert!(filter_file_name(7, "").is_err());
        assert!(filter_file_name(1, "../x").is_err());
    }

    #[test]
    fn paths_and_urls() {
        assert_eq!(repo_path(3, "").unwrap(), "NeverSink's filter 2 - 3-STRICT.filter");
        assert_eq!(
            repo_path(2, "DARKMODE").unwrap(),
            "(STYLE) DARKMODE/NeverSink's filter 2 - 2-SEMI-STRICT (darkmode) .filter"
        );
        assert_eq!(
            raw_url("1.0.0a", &repo_path(2, "").unwrap()),
            format!("https://raw.githubusercontent.com/{REPO}/1.0.0a/NeverSink%27s%20filter%202%20-%202-SEMI-STRICT.filter")
        );
        assert_eq!(
            raw_url("v1", &repo_path(2, "VAAL").unwrap()),
            format!("https://raw.githubusercontent.com/{REPO}/v1/%28STYLE%29%20VAAL/NeverSink%27s%20filter%202%20-%202-SEMI-STRICT%20%28vaal%29%20.filter")
        );
    }

    #[test]
    fn write_guard() {
        let d = std::env::temp_dir().join("vpoe2-itemfilter-test");
        let _ = std::fs::create_dir_all(&d);
        let (f, m) = ("NeverSink's filter 2 - 1-REGULAR.filter", d.join("mark"));
        std::fs::write(d.join(f), "app").unwrap();
        std::fs::write(&m, mark_of(b"app")).unwrap();
        keep_edited(&d, f, &m);
        assert!(!d.join(format!("{f}.bak")).exists());
        std::fs::write(d.join(f), "sửa tay").unwrap();
        keep_edited(&d, f, &m);
        assert_eq!(std::fs::read_to_string(d.join(format!("{f}.bak"))).unwrap(), "sửa tay");
        assert!(write_filter(&d, "evil.filter", b"x").is_err());
        assert!(write_filter(&d.join("nope"), "NeverSink's filter 2 - 0-SOFT.filter", b"x").is_err());
        write_filter(&d, "NeverSink's filter 2 - 0-SOFT.filter", b"x").unwrap();
        assert!(d.join("NeverSink's filter 2 - 0-SOFT.filter").is_file());
        assert!(!d.join("NeverSink's filter 2 - 0-SOFT.filter.part").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
