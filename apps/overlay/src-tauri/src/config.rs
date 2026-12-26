// SPDX-License-Identifier: GPL-3.0-or-later
//! Config người dùng: `app_config_dir()/config.json`.

use crate::hotkeys::{default_map, same_key, ACTIONS};
use crate::panels::DEFS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

/// Vị trí/kích thước cửa sổ, đơn vị vật lý.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowRects {
    pub main: Option<Rect>,
    /// Bản cũ; `migrate` chuyển sang `panels.quest.rect`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guide: Option<Rect>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PanelCfg {
    pub open: bool,
    pub pinned: bool,
    pub click_through: bool,
    pub text_mode: bool,
    pub rect: Option<Rect>,
}

fn default_panel(id: &str) -> PanelCfg {
    PanelCfg { open: id == "bar", text_mode: id == "quest", ..PanelCfg::default() }
}

fn default_panels() -> BTreeMap<String, PanelCfg> {
    DEFS.iter().map(|d| (d.id.to_owned(), default_panel(d.id))).collect()
}

/// Id phím bản cũ → (id mới, mặc định cũ cần bỏ để nhận mặc định mới).
const OLD_HOTKEYS: [(&str, &str, &str); 4] = [
    ("toggle", "main", ""),
    ("checkItem", "price", "Ctrl+Shift+D"),
    ("guideToggle", "quest", "Ctrl+Shift+G"),
    ("marketToggle", "market", ""),
];

/// Chuyển config bản cũ và điền bảng/phím còn thiếu. Mặc định mới trùng phím đang dùng thì để trống.
pub fn migrate(c: &mut Config) {
    for (old, new, drop_default) in OLD_HOTKEYS {
        if let Some(v) = c.hotkeys.remove(old) {
            if v != drop_default {
                c.hotkeys.insert(new.to_owned(), v);
            }
        }
    }
    for a in &ACTIONS {
        if !c.hotkeys.contains_key(a.id) {
            let taken = c.hotkeys.values().any(|v| same_key(v, a.default));
            c.hotkeys.insert(a.id.to_owned(), if taken { String::new() } else { a.default.to_owned() });
        }
    }
    for d in &DEFS {
        c.panels.entry(d.id.to_owned()).or_insert_with(|| default_panel(d.id));
    }
    let (rect, through) = (c.windows.guide.take(), c.guide_click_through.take());
    let quest = c.panels.entry("quest".into()).or_default();
    quest.rect = quest.rect.or(rect);
    quest.click_through = through.unwrap_or(quest.click_through);
}

/// Kẹp zoom vào 0.5–2.0 (NaN → 1.0).
pub fn clamp_zoom(v: f32) -> f32 {
    if v.is_nan() {
        1.0
    } else {
        v.clamp(0.5, 2.0)
    }
}

/// Câu tiếng Anh của nút trade; `{item}` `{price}` được thay. Ngôn ngữ khác: `tradelang.rs`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TradeMessages {
    pub wait: String,
    pub thanks: String,
    pub sold: String,
    pub ask: String,
}

impl Default for TradeMessages {
    fn default() -> Self {
        Self {
            wait: "Hi, one moment please, I'm in a map.".into(),
            thanks: "Thanks for the trade, have a nice day!".into(),
            sold: "Sorry, {item} is already sold.".into(),
            ask: "Hi, I'm interested in your {item}. Is it still available?".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub version: u32,
    /// Ngôn ngữ giao diện: "vi" | "en".
    pub lang: String,
    /// RFC3339 UTC; `None` = chưa chấp nhận disclosure.
    pub disclosure_accepted_at: Option<String>,
    pub build_dir: Option<String>,
    /// id lệnh (`hotkeys::ACTIONS`) → tổ hợp phím, "" = không gán.
    pub hotkeys: BTreeMap<String, String>,
    pub panels: BTreeMap<String, PanelCfg>,
    pub auto_hide_panels: bool,
    pub hotkeys_only_in_game: bool,
    /// Độ đục nền, 0.6–1.0.
    pub opacity: f32,
    pub show_on_start: bool,
    /// Thư mục chứa nhiều build.
    pub builds_root: Option<String>,
    pub always_on_top: bool,
    /// Đường dẫn `Client.txt` của game (chỉ đọc khi bấm đồng bộ).
    pub client_log_path: Option<String>,
    /// Zoom CSS 0.5–2.0 cho cả 3 cửa sổ.
    pub zoom: f32,
    /// Gửi Ctrl+Alt+C thay Ctrl+C (có tier + khoảng roll).
    pub advanced_copy: bool,
    pub close_item_on_blur: bool,
    /// Alt+E mở mà không lấy tiêu điểm của game (`itemwin.rs`).
    pub item_keeps_focus: bool,
    /// Nút X của cửa sổ chính chỉ ẩn cửa sổ, app chạy tiếp ở khay; tắt thì X hỏi rồi thoát hẳn.
    pub close_to_tray: bool,
    /// Tự theo dõi Client.txt (đọc phần mới thêm mỗi 1 s).
    pub auto_follow: bool,
    pub guide_auto_show: bool,
    /// Bản cũ; `migrate` chuyển sang `panels.quest.clickThrough`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guide_click_through: Option<bool>,
    pub setup_done: bool,
    pub windows: WindowRects,
    /// League cho trang chợ mặc định; `None`/rỗng = trang chợ gốc.
    pub market_league: Option<String>,
    /// Tắt thì nút trade chỉ chép câu vào clipboard.
    pub chat_enabled: bool,
    /// Có thẻ trade mới thì mở bảng Trade.
    pub trade_auto_open: bool,
    pub trade_messages: TradeMessages,
    /// Nhắn bằng ngôn ngữ của người kia; tắt thì luôn tiếng Anh.
    pub trade_auto_lang: bool,
    /// Kêu một tiếng khi có khách trade mới; âm lượng 0–100.
    pub trade_sound: bool,
    pub trade_volume: u8,
    /// ItemFilter NeverSink: độ strict 0–6, style ("" = mặc định), tự cập nhật, tag đã cài.
    pub filter_strictness: u8,
    pub filter_style: String,
    pub filter_auto_update: bool,
    pub filter_installed_tag: Option<String>,
    /// Filter tự chặt dần: mức 0–6 cho Campaign, map tier 1–10, map tier 11+; None = một mức `filter_strictness`.
    pub filter_stages: Option<[u8; 3]>,
    /// Khoá red-text của pob2 mà người chơi đã tự bấm xác nhận (`update::pob2_gate_accept`).
    pub red_text_ok: Vec<String>,
    /// Phần VPoe2 thêm vào filter (spec 30).
    pub filter_extra: FilterExtra,
    /// File đang có nhưng lúc mở app không đọc/giữ lại được: `save` không ghi đè nó.
    #[serde(skip)]
    pub read_only: bool,
}

/// Món đáng giá giữ lại trong filter: ngưỡng Exalted và các mục đang bật.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FilterExtra {
    pub on: bool,
    pub min_ex: f64,
    pub unique: bool,
    pub currency: bool,
    /// Chỉ hiện base trắng từ `base_min_ex`, ẩn base trắng còn lại ở endgame.
    pub base: bool,
    pub base_min_ex: f64,
    /// Ẩn Uncut Skill Gem dưới level này ở endgame; 0 = giữ như filter gốc.
    pub skill_gem_min: u32,
    /// Magic, Rare chưa nhận dạng có mod tier cao.
    pub high_tier: bool,
    /// Base của đồ trong build đang chơi. Tới 1.1 tên là `build` và mặc định bật: đổi tên để ai cũng về tắt một lần.
    pub build_bases: bool,
    /// Base người dùng tự thêm.
    pub keep: Vec<KeepBase>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeepBase {
    pub base: String,
    pub ilvl: u32,
}

impl Default for FilterExtra {
    fn default() -> Self {
        Self {
            on: true, min_ex: 5.0, unique: true, currency: true, base: true, base_min_ex: 10.0, skill_gem_min: 19, high_tier: true, build_bases: false,
            keep: Vec::new(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            lang: crate::lang::system().into(),
            disclosure_accepted_at: None,
            build_dir: None,
            hotkeys: default_map(),
            panels: default_panels(),
            auto_hide_panels: true,
            hotkeys_only_in_game: true,
            opacity: 0.96,
            show_on_start: true,
            builds_root: None,
            always_on_top: true,
            client_log_path: None,
            zoom: 1.0,
            advanced_copy: true,
            close_item_on_blur: true,
            item_keeps_focus: true,
            close_to_tray: true,
            auto_follow: false,
            guide_auto_show: true,
            guide_click_through: None,
            setup_done: false,
            windows: WindowRects::default(),
            market_league: None,
            chat_enabled: true,
            trade_auto_open: true,
            trade_messages: TradeMessages::default(),
            trade_auto_lang: true,
            trade_sound: true,
            trade_volume: 60,
            filter_strictness: 2,
            filter_style: String::new(),
            filter_auto_update: false,
            filter_installed_tag: None,
            filter_stages: None,
            red_text_ok: Vec::new(),
            filter_extra: FilterExtra::default(),
            read_only: false,
        }
    }
}

/// Kẹp độ đục vào 0.6–1.0 (NaN → mặc định).
pub fn clamp_opacity(v: f32) -> f32 {
    if v.is_nan() {
        0.96
    } else {
        v.clamp(0.6, 1.0)
    }
}

impl Config {
    /// File không có → default. Đọc lỗi → thử lại, vẫn lỗi thì default và không cho `save` ghi đè.
    /// Parse lỗi → giữ bản `.bad-<giây>`, cứu từng trường còn hợp lệ.
    pub fn load(path: &Path) -> Config {
        let mut tries = 0;
        let bytes = loop {
            match std::fs::read(path) {
                Ok(b) => break b,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Config::default(),
                Err(_) if tries < 3 => {
                    tries += 1;
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                Err(_) => return Config { read_only: true, ..Config::default() },
            }
        };
        // File sửa bằng Notepad/PowerShell 5 có BOM: bỏ trước khi parse, đừng coi là hỏng.
        let text = String::from_utf8_lossy(&bytes);
        let text = text.trim_start_matches('\u{feff}');
        let mut c = serde_json::from_str::<Config>(text).unwrap_or_else(|_| {
            let kept = keep_bad(path, &bytes);
            Config { read_only: !kept, ..recover(text) }
        });
        migrate(&mut c);
        // Config có từ trước khi có tiếng Anh: giữ tiếng Việt, không đổi theo Windows.
        if text.contains("\"version\"") && !text.contains("\"lang\"") {
            c.lang = "vi".into();
        }
        // Bảng Trade chỉ hiện khi có tin: mở app thì đóng, trừ khi đang ghim.
        if let Some(p) = c.panels.get_mut("trade") {
            p.open = p.pinned && c.trade_auto_open;
        }
        c.opacity = clamp_opacity(c.opacity);
        c.zoom = clamp_zoom(c.zoom);
        c
    }

    /// Ghi file tạm rồi rename; bản tốt trước đó giữ ở `<path>.bak`.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if self.read_only {
            return Err("lúc mở app không đọc được config.json — không ghi đè, hãy khởi động lại app".into());
        }
        if let Ok(old) = std::fs::read_to_string(path) {
            if serde_json::from_str::<Config>(old.trim_start_matches('\u{feff}')).is_ok() {
                let _ = write_atomic(&suffixed(path, ".bak"), old);
            }
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        write_atomic(path, json)
    }
}

fn suffixed(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(suffix);
    p.into()
}

/// Chép file hỏng sang `<path>.bad-<giây>[-n]`, không đè bản cũ. false = không chép được.
fn keep_bad(path: &Path, bytes: &[u8]) -> bool {
    use std::io::Write;
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    (0..100).any(|n| {
        let tail = if n == 0 { format!(".bad-{secs}") } else { format!(".bad-{secs}-{n}") };
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(suffixed(path, &tail))
            .and_then(|mut f| f.write_all(bytes))
            .is_ok()
    })
}

/// Ghép từng trường cấp một còn hợp lệ vào default; trường hỏng bị bỏ.
fn recover(text: &str) -> Config {
    let mut good = Config::default();
    let Ok(serde_json::Value::Object(obj)) = serde_json::from_str(text) else {
        return good;
    };
    for (k, v) in obj {
        let Ok(mut trial) = serde_json::to_value(&good) else { break };
        trial[k.as_str()] = v;
        if let Ok(c) = serde_json::from_value::<Config>(trial) {
            good = c;
        }
    }
    good
}

/// Ghi file tạm (tên riêng cho mỗi lần), fsync rồi rename (tạo thư mục cha nếu thiếu).
pub(crate) fn write_atomic(path: &Path, bytes: impl AsRef<[u8]>) -> Result<(), String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = suffixed(path, &format!(".{}-{}.tmp", std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed)));
    let res = std::fs::File::create(&tmp)
        .and_then(|mut f| {
            f.write_all(bytes.as_ref())?;
            f.sync_all()
        })
        .and_then(|_| std::fs::rename(&tmp, path));
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res.map_err(|e| e.to_string())
}

/// Phải parse được và có ít nhất 1 modifier Ctrl/Alt/Shift; riêng F1–F12 được dùng một mình.
pub fn validate_hotkey(s: &str) -> Result<(), String> {
    let sc = Shortcut::from_str(s).map_err(|e| format!("phím '{s}' không hợp lệ: {e}"))?;
    use Code::*;
    let function_key = matches!(sc.key, F1 | F2 | F3 | F4 | F5 | F6 | F7 | F8 | F9 | F10 | F11 | F12);
    if sc.mods.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT) || (sc.mods.is_empty() && function_key) {
        Ok(())
    } else {
        Err(format!("phím '{s}' cần ít nhất một modifier (Ctrl/Alt/Shift)"))
    }
}

/// Thời điểm hiện tại dạng RFC3339 UTC.
pub fn now_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_rfc3339(secs)
}

pub fn format_rfc3339(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Civil-from-days (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// "YYYY-MM-DDTHH:MM:SSZ" → giây Unix (UTC), ngược `format_rfc3339`.
pub(crate) fn parse_rfc3339(s: &str) -> Option<u64> {
    let b = s.trim();
    if b.len() < 19 {
        return None;
    }
    let n = |r: std::ops::Range<usize>| b.get(r)?.parse::<i64>().ok();
    let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let (hh, mm, ss) = (n(11..13)?, n(14..16)?, n(17..19)?);
    // days-from-civil (Howard Hinnant)
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400 + hh * 3600 + mm * 60 + ss).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_roundtrip() {
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_rfc3339("bad"), None);
        for t in [0u64, 86_400, 1_765_000_000, 1_781_000_123] {
            assert_eq!(parse_rfc3339(&format_rfc3339(t)), Some(t));
        }
        let t = parse_rfc3339("2026-12-13T10:00:00Z").unwrap();
        assert_eq!(format_rfc3339(t), "2026-12-13T10:00:00Z");
    }

    fn tmpdir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("poe2ov-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn missing_file_gives_default() {
        let d = tmpdir("missing");
        let c = Config::load(&d.join("config.json"));
        assert_eq!(c, Config::default());
        assert_eq!(c.hotkeys["main"], "Ctrl+Shift+O");
    }

    fn bad_copies(d: &Path) -> Vec<String> {
        std::fs::read_dir(d)
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.starts_with("config.json.bad-"))
            .collect()
    }

    #[test]
    fn corrupt_file_kept_as_bad_copy() {
        let d = tmpdir("corrupt");
        let p = d.join("config.json");
        std::fs::write(&p, "{ not json").unwrap();
        let c = Config::load(&p);
        assert_eq!(c, Config::default());
        assert!(!c.read_only);
        assert_eq!(bad_copies(&d).len(), 1);
        Config::load(&p); // lần hai không đè bản đã giữ
        assert_eq!(bad_copies(&d).len(), 2);
    }

    #[test]
    fn invalid_field_dropped_rest_recovered() {
        let d = tmpdir("recover");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"buildDir":"X","zoom":"to","setupDone":true,"hotkeys":5}"#).unwrap();
        let c = Config::load(&p);
        assert_eq!(c.build_dir.as_deref(), Some("X"));
        assert!(c.setup_done);
        assert_eq!((c.zoom, c.hotkeys), (1.0, default_map()));
        assert_eq!(bad_copies(&d).len(), 1);
    }

    #[test]
    fn unreadable_is_not_overwritten_and_bak_kept() {
        let d = tmpdir("unreadable");
        let p = d.join("config.json");
        // Đường dẫn là thư mục → đọc lỗi nhưng không phải NotFound.
        std::fs::create_dir(&p).unwrap();
        let c = Config::load(&p);
        assert!(c.read_only && c.save(&p).is_err());
        std::fs::remove_dir(&p).unwrap();
        let mut c = Config { build_dir: Some("A".into()), ..Config::default() };
        c.save(&p).unwrap();
        c.build_dir = Some("B".into());
        c.save(&p).unwrap();
        assert_eq!(Config::load(&d.join("config.json.bak")).build_dir.as_deref(), Some("A"));
        assert!(std::fs::read_dir(&d).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".tmp")));
    }

    #[test]
    fn partial_fields_default() {
        let d = tmpdir("partial");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"buildDir":"X","hotkeys":{"toggle":"Alt+F1"}}"#).unwrap();
        let c = Config::load(&p);
        assert_eq!(c.build_dir.as_deref(), Some("X"));
        assert_eq!(c.hotkeys["main"], "Alt+F1");
        assert_eq!(c.hotkeys["panic"], "Ctrl+Shift+H");
        assert_eq!(c.version, 1);
    }

    #[test]
    fn bom_config_is_read_not_discarded() {
        let d = tmpdir("bom");
        let p = d.join("config.json");
        std::fs::write(&p, "\u{feff}{\"version\":1,\"disclosureAcceptedAt\":\"2026-01-01T00:00:00Z\",\"setupDone\":true}").unwrap();
        let c = Config::load(&p);
        assert_eq!(c.disclosure_accepted_at.as_deref(), Some("2026-01-01T00:00:00Z"));
        assert!(c.setup_done);
        assert!(p.exists() && bad_copies(&d).is_empty());
    }

    #[test]
    fn old_config_gets_new_defaults() {
        let d = tmpdir("old");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"version":1,"disclosureAcceptedAt":"2026-01-01T00:00:00Z","buildDir":null}"#).unwrap();
        let c = Config::load(&p);
        assert_eq!(c.opacity, 0.96);
        assert!(c.show_on_start);
        assert!(c.always_on_top);
        assert_eq!(c.builds_root, None);
        assert_eq!(c.hotkeys["quest"], "Alt+1");
        assert_eq!(c.zoom, 1.0);
        assert!(c.advanced_copy && c.close_item_on_blur && c.item_keeps_focus && c.close_to_tray && c.guide_auto_show);
        assert!(!c.auto_follow && !c.setup_done);
        assert!(c.auto_hide_panels && c.hotkeys_only_in_game);
        assert_eq!(c.panels, default_panels());
        assert_eq!(c.windows, WindowRects::default());
    }

    #[test]
    fn market_defaults_and_roundtrip() {
        let d = tmpdir("market");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"hotkeys":{"toggle":"Alt+F1"}}"#).unwrap();
        let c = Config::load(&p);
        assert_eq!(c.hotkeys["market"], "Ctrl+Shift+M");
        assert_eq!(c.market_league, None);
        std::fs::write(&p, r#"{"marketLeague":"Standard"}"#).unwrap();
        assert_eq!(Config::load(&p).market_league.as_deref(), Some("Standard"));
    }

    #[test]
    fn old_hotkeys_and_zoom_clamp() {
        let d = tmpdir("zoom");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"zoom":9,"hotkeys":{"toggle":"Alt+F1","checkItem":"Ctrl+Shift+D"},"windows":{"main":{"x":1,"y":2,"w":300,"h":400}}}"#).unwrap();
        let c = Config::load(&p);
        assert_eq!(c.zoom, 2.0);
        assert_eq!((c.hotkeys["price"].as_str(), c.hotkeys["quest"].as_str()), ("Alt+E", "Alt+1"));
        assert_eq!(c.windows.main, Some(Rect { x: 1, y: 2, w: 300, h: 400 }));
        assert_eq!(c.windows.guide, None);
        assert_eq!(clamp_zoom(0.1), 0.5);
    }

    #[test]
    fn trade_panel_starts_closed_unless_pinned() {
        let json = |pinned: bool, on: bool| {
            format!(r#"{{"tradeAutoOpen":{on},"panels":{{"trade":{{"open":true,"pinned":{pinned}}},"atlas":{{"open":true}}}}}}"#)
        };
        for (pinned, on, open) in [(false, true, false), (true, true, true), (true, false, false)] {
            let c = load_json("trade-start", &json(pinned, on));
            assert_eq!(c.panels["trade"].open, open, "pinned={pinned} on={on}");
            assert!(c.panels["atlas"].open);
        }
    }

    fn load_json(name: &str, json: &str) -> Config {
        let p = tmpdir(name).join("config.json");
        std::fs::write(&p, json).unwrap();
        let c = Config::load(&p);
        c.save(&p).unwrap();
        assert_eq!(Config::load(&p), c);
        c
    }

    #[test]
    fn old_custom_hotkeys_and_guide_moved() {
        let c = load_json(
            "migrate",
            r#"{"hotkeys":{"toggle":"Alt+F1","checkItem":"Ctrl+Alt+D","guideToggle":"F6","marketToggle":"Ctrl+Shift+M","panic":"Ctrl+Shift+P","foo":"Alt+Z"},
            "guideClickThrough":true,"windows":{"guide":{"x":1,"y":2,"w":300,"h":400}}}"#,
        );
        let got = ["main", "price", "quest", "market", "panic", "foo"].map(|k| c.hotkeys[k].as_str());
        assert_eq!(got, ["Alt+F1", "Ctrl+Alt+D", "F6", "Ctrl+Shift+M", "Ctrl+Shift+P", "Alt+Z"]);
        assert!(!c.hotkeys.contains_key("toggle") && !c.hotkeys.contains_key("checkItem"));
        let q = &c.panels["quest"];
        assert!(q.click_through && q.text_mode && !q.open);
        assert_eq!(q.rect, Some(Rect { x: 1, y: 2, w: 300, h: 400 }));
        assert_eq!((c.windows.guide, c.guide_click_through), (None, None));
    }

    #[test]
    fn new_default_colliding_with_user_key_left_empty() {
        let c = load_json("collide", r#"{"hotkeys":{"toggle":"Alt+E","levelSync":"Alt+Digit1"}}"#);
        assert_eq!((c.hotkeys["main"].as_str(), c.hotkeys["price"].as_str(), c.hotkeys["quest"].as_str()), ("Alt+E", "", ""));
        assert_eq!(c.hotkeys["search"], "Alt+F");
    }

    #[test]
    fn missing_panels_filled() {
        let c = load_json("panels", r#"{"panels":{"atlas":{"pinned":true}}}"#);
        assert!(c.panels["atlas"].pinned && c.panels["bar"].open && c.panels["quest"].text_mode);
        assert_eq!(c.panels.len(), DEFS.len());
    }

    #[test]
    fn old_config_stays_vietnamese() {
        assert_eq!(load_json("lang-old", r#"{"version":3,"setupDone":true}"#).lang, "vi");
        assert_eq!(load_json("lang-en", r#"{"version":3,"lang":"en"}"#).lang, "en");
    }

    #[test]
    fn opacity_clamped() {
        let d = tmpdir("opacity");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"opacity":0.1}"#).unwrap();
        assert_eq!(Config::load(&p).opacity, 0.6);
        std::fs::write(&p, r#"{"opacity":5.0}"#).unwrap();
        assert_eq!(Config::load(&p).opacity, 1.0);
        assert_eq!(clamp_opacity(0.8), 0.8);
    }

    #[test]
    fn save_roundtrip() {
        let d = tmpdir("save");
        let p = d.join("sub").join("config.json");
        let c = Config {
            disclosure_accepted_at: Some(now_rfc3339()),
            ..Config::default()
        };
        c.save(&p).unwrap();
        assert_eq!(Config::load(&p), c);
        assert!(!d.join("sub").join("config.json.tmp").exists());
    }

    #[test]
    fn hotkey_validation() {
        assert!(validate_hotkey("Ctrl+Shift+O").is_ok());
        assert!(validate_hotkey("Alt+F1").is_ok());
        assert!(validate_hotkey("F5").is_ok());
        assert!(validate_hotkey("F13").is_err());
        assert!(validate_hotkey("1").is_err());
        assert!(validate_hotkey("A").is_err());
        assert!(validate_hotkey("Ctrl+Nonsense+").is_err());
        assert!(validate_hotkey("").is_err());
    }

    #[test]
    fn rfc3339_format() {
        assert_eq!(format_rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_rfc3339(1_000_000_000), "2001-09-09T01:46:40Z");
        assert_eq!(format_rfc3339(1_781_222_400), "2026-06-12T00:00:00Z");
    }
}
