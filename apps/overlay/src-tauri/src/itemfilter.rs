//! ItemFilter NeverSink (PoE2): kiểm release mới nhất và ghi file `.filter` vào
//! `Documents\My Games\Path of Exile 2`. Chỉ ghi khi người dùng bấm hoặc bật "tự cập nhật".
use crate::autostrict::{self, Stage};
use crate::config::{FilterExtra, KeepBase};
use crate::filterextra::{self, Report};
use crate::valuables::{self, BaseValue};
use crate::AppState;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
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

/// AreaLevel của ba chặng tự chặt dần: Campaign, map tier 1–10, map tier 11+.
const STAGES: [(u32, Option<u32>); 3] = [(1, Some(64)), (65, Some(74)), (75, None)];

/// Luôn một tên: game giữ nguyên lựa chọn khi đổi mức hay style, chỉ cần tải lại.
const OUT_FILE: &str = "VPoe2.filter";

/// Mức, style và ba chặng có hợp lệ không.
fn check_pick(strictness: u8, style: &str, stages: Option<[u8; 3]>) -> Result<(), String> {
    filter_file_name(strictness, style)?;
    if stages.is_some_and(|l| l.iter().any(|s| usize::from(*s) >= STRICTNESS.len())) {
        return Err("strictness ngoài 0–6".into());
    }
    Ok(())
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
    /// File đã cài đúng với lựa chọn hiện tại.
    pub applied: bool,
    /// Filter đang chọn trong game (Options → Item Filter), theo file cấu hình của game.
    pub in_game: Option<String>,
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

struct Snapshot {
    strict: u8,
    style: String,
    installed_tag: Option<String>,
    stages: Option<[u8; 3]>,
    /// Mọi lựa chọn quyết định nội dung file, để biết bản đã cài còn đúng không.
    prefs: String,
}

fn config_snapshot(app: &AppHandle) -> Snapshot {
    let st = app.state::<AppState>();
    let c = st.config.lock().unwrap();
    let prefs = serde_json::to_string(&(c.filter_strictness, &c.filter_style, c.filter_stages, &c.filter_extra)).unwrap_or_default();
    Snapshot { strict: c.filter_strictness, style: c.filter_style.clone(), installed_tag: c.filter_installed_tag.clone(), stages: c.filter_stages, prefs }
}

/// Dòng `item_filter=` trong file cấu hình của game (chỉ đọc).
fn chosen_filter(ini: &str) -> Option<String> {
    ini.lines().find_map(|l| l.trim().strip_prefix("item_filter=")).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

fn build_status(app: &AppHandle, rel: Option<&ReleaseCache>) -> Result<FilterStatus, String> {
    let dir = game_dir(app)?;
    let Snapshot { installed_tag, prefs, .. } = config_snapshot(app);
    let mark = std::fs::read_to_string(local_file(app, MARK_FILE)?).unwrap_or_default();
    Ok(FilterStatus {
        latest_tag: rel.map(|r| r.tag.clone()),
        published_at: rel.map(|r| r.published_at.clone()),
        installed_tag,
        dir_exists: dir.is_dir(),
        dir: dir.to_string_lossy().into_owned(),
        installed_file: dir.join(OUT_FILE).is_file().then(|| OUT_FILE.to_owned()),
        applied: mark.lines().nth(1) == Some(prefs.as_str()),
        in_game: std::fs::read(dir.join(GAME_INI)).ok().and_then(|b| chosen_filter(&String::from_utf8_lossy(&b))),
        extra: load_report(app),
    })
}

fn status_blocking(app: &AppHandle, force: bool) -> Result<FilterStatus, String> {
    // Lỗi mạng không làm mất trạng thái thư mục: latest = None.
    let rel = latest_release(app, force).ok();
    build_status(app, rel.as_ref())
}

/// Dòng 1: dấu của file app ghi lần trước, để biết file đang có là của app hay của người chơi. Dòng 2: lựa chọn lúc đó.
const MARK_FILE: &str = "filter-installed.txt";
const GAME_INI: &str = "poe2_production_Config.ini";

fn mark_of(body: &[u8]) -> String {
    // FNV-1a: chỉ để so giống nhau, không cần chống giả.
    let h = body.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}

/// File cùng tên mà không phải bản app vừa ghi (người chơi tự tải hoặc đã sửa) → giữ lại thành `<tên>.bak`.
fn keep_edited(dir: &Path, name: &str, mark: &Path) {
    let Ok(old) = std::fs::read(dir.join(name)) else { return };
    if std::fs::read_to_string(mark).ok().as_deref().and_then(|t| t.lines().next()) != Some(mark_of(&old).as_str()) {
        let _ = std::fs::write(dir.join(format!("{name}.bak")), old);
    }
}

/// Ghi `<tên>.part` rồi đổi tên, để game không bao giờ đọc phải file dở.
fn write_filter(dir: &Path, name: &str, body: &[u8]) -> Result<(), String> {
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

fn download(tag: &str, strictness: u8, style: &str) -> Result<Vec<u8>, String> {
    let path = repo_path(strictness, style)?;
    let resp = agent()?.get(&raw_url(tag, &path)).call().map_err(|e| format!("không tải được filter: {e}"))?;
    let mut body = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(resp.into_reader(), MAX_BYTES), &mut body)
        .map_err(|e| format!("lỗi đọc dữ liệu: {e}"))?;
    if body.is_empty() {
        return Err("file tải về rỗng".into());
    }
    Ok(body)
}

/// Tải các mức khác nhau (mỗi mức một lần) rồi ghép theo AreaLevel.
fn download_merged(tag: &str, stages: [u8; 3], style: &str) -> Result<Vec<u8>, String> {
    let mut got = std::collections::BTreeMap::new();
    for s in stages {
        if let std::collections::btree_map::Entry::Vacant(slot) = got.entry(s) {
            slot.insert(String::from_utf8(download(tag, s, style)?).map_err(|_| "file filter tải về không đọc được")?);
        }
    }
    let parts: Vec<Stage> = stages.iter().zip(STAGES).map(|(s, (from, to))| Stage { src: &got[s], from, to }).collect();
    Ok(autostrict::merge(&parts)?.into_bytes())
}

/// Nút Cài và lượt tự cập nhật có thể trùng lúc: cùng ghi một file.
static INSTALL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn install_blocking(app: &AppHandle) -> Result<FilterStatus, String> {
    let _one = INSTALL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = game_dir(app)?;
    if !dir.is_dir() {
        return Err(format!("Không thấy thư mục {} — mở game một lần để tạo, rồi thử lại.", dir.display()));
    }
    let Snapshot { strict, style, stages, prefs, .. } = config_snapshot(app);
    let name = OUT_FILE;
    let rel = latest_release(app, true)?;
    let mut body = match stages {
        Some(s) => download_merged(&rel.tag, s, &style)?,
        None => download(&rel.tag, strict, &style)?,
    };
    let (extra, league, build_dir, limiter) = {
        let st = app.state::<AppState>();
        let c = st.config.lock().unwrap();
        (c.filter_extra.clone(), c.market_league.clone().unwrap_or_default(), c.build_dir.clone(), st.trade_limiter.clone())
    };
    let report = local_file(app, REPORT_FILE)?;
    let mark = local_file(app, MARK_FILE)?;
    keep_edited(&dir, name, &mark);
    if extra.on {
        let src = String::from_utf8(body).map_err(|_| "file filter tải về không đọc được")?;
        let (vals, price_error) = if extra.unique || extra.currency {
            match valuables::refresh_hourly(&local_file(app, VALUES_FILE)?, &league, &limiter) {
                Ok((v, warn)) => (Some(v), warn),
                Err(e) => (None, Some(e)),
            }
        } else {
            (None, None)
        };
        let build = build_dir.filter(|_| extra.build_bases).and_then(|d| crate::plan::pob_xml(Path::new(&d))).map(|x| valuables::build_bases(&x)).unwrap_or_default();
        let items = valuables::valued(&extra, vals.as_ref(), &valuables::base_values(&local_file(app, BASES_FILE)?), &build);
        let (out, rep) = filterextra::inject(&src, &items, &(&extra).into());
        body = out.into_bytes();
        let done = Installed { at: now_secs(), tag: rel.tag.clone(), min_ex: extra.min_ex, report: rep, price_error };
        write_filter(&dir, name, &body)?;
        crate::config::write_atomic(&report, serde_json::to_string(&done).map_err(|e| e.to_string())?)?;
    } else {
        write_filter(&dir, name, &body)?;
        let _ = std::fs::remove_file(&report);
    }
    let _ = crate::config::write_atomic(&mark, format!("{}\n{prefs}\n", mark_of(&body)));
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
pub fn set_filter_prefs(
    strictness: u8,
    style: String,
    auto_update: bool,
    mut extra: FilterExtra,
    stages: Option<[u8; 3]>,
    state: State<AppState>,
) -> Result<(), String> {
    check_pick(strictness, &style, stages)?;
    if [extra.min_ex, extra.base_min_ex].iter().any(|x| !x.is_finite() || *x < 0.1) {
        return Err("Ngưỡng phải từ 0.1 Exalted".into());
    }
    let mut c = state.config.lock().unwrap();
    c.filter_strictness = strictness;
    c.filter_style = style.to_ascii_uppercase();
    c.filter_auto_update = auto_update;
    c.filter_stages = stages;
    extra.skill_gem_min = extra.skill_gem_min.min(20);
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

/// Một món mẫu trong khung xem trước.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PreviewItem {
    pub label: String,
    pub show: bool,
    pub font_size: u32,
    /// "rgba(r, g, b, a)"
    pub text: String,
    pub background: String,
    pub border: String,
    /// Màu cột sáng, None = không có.
    pub beam: Option<String>,
}

/// Một loại món mẫu; chỉ ghi thuộc tính mà bộ lọc hỏi tới.
struct Sample {
    base: &'static str,
    class: &'static str,
    rarity: &'static str,
    /// Ô trong hành trang (rộng, cao).
    size: (u32, u32),
    /// Có Armour, Evasion, Energy Shield.
    defence: [u32; 3],
    gem: u32,
    stack: u32,
    /// Chỉ rơi ở map.
    map_only: bool,
    /// ilvl thấp nhất; thường bằng area.
    min_ilvl: u32,
}

const PLAIN: Sample =
    Sample { base: "", class: "Stackable Currency", rarity: "Normal", size: (1, 1), defence: [0; 3], gem: 0, stack: 1, map_only: false, min_ilvl: 0 };
const WAYSTONE: &str = "Waystone";

const SAMPLES: [Sample; 16] = [
    Sample { base: "Divine Orb", ..PLAIN },
    Sample { base: "Exalted Orb", ..PLAIN },
    Sample { base: "Chaos Orb", ..PLAIN },
    Sample { base: "Orb of Augmentation", ..PLAIN },
    Sample { base: "Desert Rune", class: "Augment", ..PLAIN },
    Sample { base: "Omen of Whittling", class: "Omen", ..PLAIN },
    Sample { base: "Uncut Skill Gem (Level 17)", class: "Uncut Skill Gems", gem: 17, ..PLAIN },
    Sample { base: "Uncut Skill Gem (Level 19)", class: "Uncut Skill Gems", gem: 19, ..PLAIN },
    Sample { base: "Heavy Belt", class: "Belts", rarity: "Unique", size: (2, 1), ..PLAIN },
    Sample { base: "Crude Bow", class: "Bows", rarity: "Rare", size: (2, 4), ..PLAIN },
    Sample { base: "Rusted Greathelm", class: "Helmets", rarity: "Rare", size: (2, 2), defence: [1, 0, 0], ..PLAIN },
    Sample { base: "Rusted Cuirass", class: "Body Armours", size: (2, 3), defence: [1, 0, 0], ..PLAIN },
    Sample { base: "Ancestral Tiara", class: "Helmets", size: (2, 2), defence: [0, 0, 1], map_only: true, min_ilvl: 82, ..PLAIN },
    Sample { base: WAYSTONE, class: "Waystones", map_only: true, ..PLAIN },
    Sample { base: "Gold", stack: 100, ..PLAIN },
    Sample { base: "Gold", stack: 2500, ..PLAIN },
];

/// "r g b [a]" → "rgba(r, g, b, a)".
fn rgba(v: &str) -> Option<String> {
    let n: Vec<u8> = v.split_whitespace().map_while(|x| x.parse().ok()).collect();
    let [r, g, b] = [*n.first()?, *n.get(1)?, *n.get(2)?];
    let a = f64::from(n.get(3).copied().unwrap_or(255)) / 255.0;
    Some(format!("rgba({r}, {g}, {b}, {})", (a * 100.0).round() / 100.0))
}

fn beam_color(name: &str) -> Option<&'static str> {
    Some(match name {
        "Red" => "#ff4040",
        "Green" => "#40d060",
        "Blue" => "#4a7dff",
        "Brown" => "#b07840",
        "White" => "#ffffff",
        "Yellow" => "#ffe040",
        "Cyan" => "#30e0e0",
        "Grey" => "#a0a0a0",
        "Orange" => "#ff9020",
        "Pink" => "#ff70c0",
        "Purple" => "#b060ff",
        _ => return None,
    })
}

/// Các món mẫu hiện ra sao với filter `src` ở `area`. Món bộ đọc không chắc thì không có trong kết quả.
fn preview(src: &str, area: u32) -> Vec<PreviewItem> {
    let filter = filterextra::Filter::read(src);
    SAMPLES
        .iter()
        .filter(|s| !s.map_only || area >= 65)
        .filter_map(|s| {
            let waystone = if s.base == WAYSTONE { area.saturating_sub(64).clamp(1, 16) } else { 0 };
            let base = if waystone > 0 { format!("Waystone (Tier {waystone})") } else { s.base.to_owned() };
            let probe = filterextra::Probe {
                base: &base,
                class: Some(s.class),
                rarity: s.rarity,
                ilvl: area.max(s.min_ilvl),
                area,
                gem: s.gem,
                stack: s.stack,
                waystone,
                size: s.size,
                defence: s.defence,
            };
            let (show, look) = filter.look_at(&probe)?;
            let value = |key: &str| look.iter().rev().find_map(|l| l.strip_prefix(key).filter(|r| r.starts_with(char::is_whitespace)).map(str::trim));
            // Màu mặc định của game theo loại món.
            let color = match (s.rarity, s.class) {
                ("Unique", _) => "175 96 37",
                ("Rare", _) => "255 255 119",
                (_, "Stackable Currency" | "Augment" | "Omen") => "170 158 130",
                (_, "Uncut Skill Gems") => "27 162 155",
                _ => "200 200 200",
            };
            let label = if s.base == "Gold" { format!("{} Gold", s.stack) } else { base.clone() };
            Some(PreviewItem {
                label,
                show,
                font_size: value("SetFontSize").and_then(|v| v.split_whitespace().next()?.parse().ok()).unwrap_or(32),
                text: value("SetTextColor").and_then(rgba).or_else(|| rgba(color))?,
                background: value("SetBackgroundColor").and_then(rgba).unwrap_or_else(|| "rgba(0, 0, 0, 0.9)".into()),
                border: value("SetBorderColor").and_then(rgba).unwrap_or_else(|| "rgba(0, 0, 0, 0)".into()),
                beam: value("PlayEffect").and_then(|v| beam_color(v.split_whitespace().next()?)).map(str::to_owned),
            })
        })
        .collect()
}

/// Ô giữ một bản NeverSink tải để xem trước.
type Slot = Arc<Mutex<Option<Arc<String>>>>;
/// Số bản tải thử giữ trong bộ nhớ, cũ nhất bỏ trước.
const PREVIEW_KEEP: usize = 4;
static SOURCES: Mutex<Vec<(String, Slot)>> = Mutex::new(Vec::new());

/// Mỗi khoá có khoá riêng: hai lượt trùng khoá chỉ tải một lần. Tải lỗi thì ô vẫn trống, lần sau thử lại.
fn cached(cache: &Mutex<Vec<(String, Slot)>>, key: String, fetch: impl FnOnce() -> Result<String, String>) -> Result<Arc<String>, String> {
    let slot = {
        let mut list = cache.lock().unwrap_or_else(|e| e.into_inner());
        match list.iter().find(|(k, _)| *k == key) {
            Some((_, s)) => s.clone(),
            None => {
                if list.len() >= PREVIEW_KEEP {
                    list.remove(0);
                }
                list.push((key, Slot::default()));
                list[list.len() - 1].1.clone()
            }
        }
    };
    let mut got = slot.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(src) = &*got {
        return Ok(src.clone());
    }
    let src = Arc::new(fetch()?);
    *got = Some(src.clone());
    Ok(src)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    /// true: đọc từ file đã cài; false: filter gốc tải thử, chưa gồm phần app thêm.
    pub installed: bool,
    pub items: Vec<PreviewItem>,
}

/// Xem các món mẫu hiện ra sao ở `area`. `installed`: mức, style, chặng đang chọn đúng là của bản đã cài.
#[tauri::command]
pub async fn filter_preview(area: u32, installed: bool, app: AppHandle) -> Result<Preview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Snapshot { strict, style, stages, .. } = config_snapshot(&app);
        let path = game_dir(&app)?.join(OUT_FILE);
        if installed && path.is_file() {
            let src = std::fs::read_to_string(&path).map_err(|e| format!("không đọc được filter đã cài: {e}"))?;
            return Ok(Preview { installed: true, items: preview(&src, area) });
        }
        let tag = latest_release(&app, false)?.tag;
        let level = stages.map_or_else(|| strict.to_string(), |s| format!("{s:?}"));
        let src = cached(&SOURCES, format!("{tag}|{level}|{style}"), || {
            let body = match stages {
                Some(s) => download_merged(&tag, s, &style)?,
                None => download(&tag, strict, &style)?,
            };
            String::from_utf8(body).map_err(|_| "file filter tải về không đọc được".into())
        })?;
        Ok(Preview { installed: false, items: preview(&src, area) })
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
    fn picks_and_game_config() {
        assert!(check_pick(3, "COBALT", Some([2, 3, 4])).is_ok());
        assert!(check_pick(3, "", Some([2, 7, 4])).is_err() && check_pick(9, "", None).is_err() && check_pick(3, "../x", None).is_err());
        let ini = "[UI]\r\nitem_filter_sound_volume2=29\r\nitem_filter=VPoe2.filter\r\nitem_filter_loaded_successfully=Old.filter\r\n";
        assert_eq!(chosen_filter(ini).as_deref(), Some("VPoe2.filter"));
        assert_eq!(chosen_filter("item_filter=\n"), None);
    }

    #[test]
    fn preview_source_is_fetched_once() {
        let cache = Mutex::new(Vec::new());
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let get = |key: &str, ok: bool| {
            cached(&cache, key.into(), || {
                calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                std::thread::sleep(std::time::Duration::from_millis(20));
                if ok { Ok(key.to_owned()) } else { Err("mạng".into()) }
            })
        };
        let n = || calls.load(std::sync::atomic::Ordering::SeqCst);
        assert!(get("a", false).is_err(), "lỗi không được giữ lại");
        std::thread::scope(|s| {
            s.spawn(|| get("a", true).unwrap());
            s.spawn(|| get("a", true).unwrap());
        });
        assert_eq!(n(), 2);
        for k in ["b", "c", "d", "e"] {
            get(k, true).unwrap();
        }
        assert_eq!(*get("e", true).unwrap(), "e");
        assert_eq!(n(), 6);
        get("a", true).unwrap();
        assert_eq!(n(), 7, "khoá cũ nhất đã bị bỏ");
    }

    #[test]
    fn preview_reads_the_filter() {
        let src = "Show # deco\n\tRarity Normal\n\tClass == \"Helmets\" \"Body Armours\"\n\tSetBorderColor 1 2 3\n\tContinue\n\n\
Show # divine\n\tAreaLevel >= 65\n\tBaseType == \"Divine Orb\"\n\tSetFontSize 45\n\tSetTextColor 255 0 0 255 # red\n\tPlayEffect Red Temp\n\n\
Hide # white\n\tRarity Normal\n\tClass == \"Body Armours\"\n\tSetFontSize 18\n\n\
Show # drop\n\tDropLevel < 8\n\tBaseType == \"Crude Bow\"\n";
        let at = |area| preview(src, area);
        let get = |l: &[PreviewItem], n: &str| l.iter().find(|i| i.label == n).cloned();
        let (low, high) = (at(40), at(80));
        let divine = get(&high, "Divine Orb").unwrap();
        assert_eq!((divine.font_size, divine.text.as_str(), divine.beam.as_deref()), (45, "rgba(255, 0, 0, 1)", Some("#ff4040")));
        assert_eq!(get(&low, "Divine Orb").unwrap().font_size, 32, "khối chỉ áp ở map");
        let body = get(&high, "Rusted Cuirass").unwrap();
        assert!(!body.show && body.font_size == 18 && body.border == "rgba(1, 2, 3, 1)", "{body:?}");
        // DropLevel chưa biết: không đoán.
        assert!(get(&high, "Crude Bow").is_none());
        assert!(get(&high, "Waystone (Tier 16)").is_some() && low.iter().all(|i| !i.label.starts_with("Waystone")));
        assert_eq!(high.len(), SAMPLES.len() - 1);
    }

    #[test]
    fn samples_are_real_items() {
        for s in SAMPLES.iter().filter(|s| s.class != "Stackable Currency" && s.class != "Omen" && s.class != "Augment" && s.gem == 0 && s.base != WAYSTONE) {
            assert!(crate::itemdb::group_of(s.base).is_some(), "{}", s.base);
        }
    }

    /// Món mẫu với filter thật: `NS_DIR` chứa các file NeverSink.
    #[test]
    #[ignore]
    fn preview_real() {
        let dir = std::path::PathBuf::from(std::env::var("NS_DIR").unwrap());
        let read = |n: &str| std::fs::read_to_string(dir.join(format!("{n}.filter"))).unwrap();
        let (a, b, c) = (read("2-SEMI-STRICT"), read("3-STRICT"), read("4-VERY-STRICT"));
        let srcs = [&a, &b, &c];
        let parts: Vec<Stage> = srcs.iter().zip(STAGES).map(|(s, (from, to))| Stage { src: s, from, to }).collect();
        let merged = autostrict::merge(&parts).unwrap();
        // Phần VPoe2 thêm vẫn chạy trên file đã ghép: rune đang ẩn ở map thành hiện.
        let rune = filterextra::Valued { kind: filterextra::Kind::Currency, base: "Desert Rune".into(), label: "Desert Rune".into(), ex: Some(50.0), ilvl: 0, mixed: false };
        let rules = filterextra::Rules { min_ex: 5.0, white_only: true, skill_gem_min: 19, high_tier: true };
        let (added, rep) = filterextra::inject(&merged, &[rune], &rules);
        assert!(rep.white_only && rep.hidden.len() == 1, "{rep:?}");
        for area in [70, 80] {
            assert!(preview(&added, area).iter().any(|i| i.label == "Desert Rune" && i.show));
        }
        for (area, one) in [(40, &a), (70, &b), (80, &c)] {
            assert_eq!(preview(&merged, area), preview(one, area));
            for i in preview(&merged, area) {
                println!("{area} {} {} {} {} {:?}", if i.show { "show" } else { "HIDE" }, i.label, i.font_size, i.text, i.beam);
            }
        }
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
        let (f, m) = (OUT_FILE, d.join("mark"));
        std::fs::write(d.join(f), "app").unwrap();
        std::fs::write(&m, format!("{}\n[2]\n", mark_of(b"app"))).unwrap();
        keep_edited(&d, f, &m);
        assert!(!d.join(format!("{f}.bak")).exists());
        std::fs::write(d.join(f), "sửa tay").unwrap();
        keep_edited(&d, f, &m);
        assert_eq!(std::fs::read_to_string(d.join(format!("{f}.bak"))).unwrap(), "sửa tay");
        assert!(write_filter(&d.join("nope"), f, b"x").is_err());
        write_filter(&d, f, b"x").unwrap();
        assert_eq!(std::fs::read(d.join(f)).unwrap(), b"x");
        assert!(!d.join(format!("{f}.part")).exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
