//! Nhân vật đang chơi (spec 35): cả nhân vật nạp từ PoB2 là một bản chung của app (`character.xml` cạnh `config.json`),
//! không thuộc build nào. Chưa nạp mà mới thay vài ô trên build mẫu thì bản lai đó nằm ở `builds/<build>/current.xml`.
//! Không cookie, không chạm game.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::AppState;

const CURRENT: &str = "current.xml";
const MAX_XML: u64 = 32 * 1024 * 1024;

fn b64_val(c: u8) -> Option<u32> {
    Some(match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' | b'-' => 62,
        b'/' | b'_' => 63,
        _ => return None,
    } as u32)
}

/// Base64 (chuẩn hoặc url-safe, có/không padding, bỏ khoảng trắng).
fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = b64_val(c).ok_or("mã build có ký tự lạ")?;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

fn check_xml(xml: &str) -> Result<(), String> {
    if xml.contains("<PathOfBuilding") {
        Ok(())
    } else {
        Err("không phải build PoB2 (thiếu <PathOfBuilding2>)".into())
    }
}

/// Mã build PoB2 → XML.
pub fn decode_code(code: &str) -> Result<String, String> {
    let raw = b64_decode(code.trim())?;
    let mut xml = String::new();
    flate2::read::ZlibDecoder::new(&raw[..])
        .take(MAX_XML)
        .read_to_string(&mut xml)
        .map_err(|e| format!("không giải nén được mã build: {e}"))?;
    check_xml(&xml)?;
    Ok(xml)
}

fn read_plan(dir: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(dir.join("plan.json")).map_err(|e| format!("không đọc được plan.json: {e}"))?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("plan.json hỏng: {e}"))
}

fn write_plan(dir: &Path, v: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    crate::config::write_atomic(&dir.join("plan.json"), text + "\n")
}

/// Các ô đã thay bằng đồ thật khi nền vẫn là build mẫu (`wornSlots` trong plan.json).
const WORN: &str = "wornSlots";

static CHARACTER: OnceLock<PathBuf> = OnceLock::new();

/// Test không gọi `init`: file nằm ngay trong thư mục build của test.
fn character_path(dir: &Path) -> PathBuf {
    CHARACTER.get().cloned().unwrap_or_else(|| dir.join("character.xml"))
}

/// Link poe.ninja đã nạp, để bấm "Cập nhật" lần sau. Có tên nhân vật: chỉ nằm trên máy, không ghi log.
fn link_path(dir: &Path) -> PathBuf {
    character_path(dir).with_extension("link")
}

/// Gọi một lần lúc mở app. Bản trước 1.3 cất cả nhân vật trong thư mục build đang chọn: chuyển sang chỗ chung.
pub fn init(path: PathBuf, build_dir: Option<&Path>) {
    let _ = CHARACTER.set(path);
    if let Some(dir) = build_dir {
        let _ = adopt(dir);
    }
}

fn adopt(dir: &Path) -> Result<(), String> {
    let plan = read_plan(dir)?;
    let Some(name) = plan.get("currentXml").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) else { return Ok(()) };
    if plan.get(WORN).is_some() || character_path(dir).is_file() {
        return Ok(());
    }
    let xml = std::fs::read_to_string(dir.join(name)).map_err(|e| e.to_string())?;
    save_current(dir, &xml, None)
}

/// XML của nhân vật đang chơi: cả nhân vật, hoặc build mẫu đã thay vài ô. None = chưa có món thật nào.
pub fn current_file(dir: &Path) -> Option<PathBuf> {
    let whole = character_path(dir);
    if whole.is_file() {
        return Some(whole);
    }
    let plan = read_plan(dir).ok()?;
    plan.get(WORN)?;
    let p = dir.join(plan.get("currentXml")?.as_str().filter(|s| !s.trim().is_empty())?);
    p.is_file().then_some(p)
}

pub fn saved_link(dir: &Path) -> Option<String> {
    std::fs::read_to_string(link_path(dir)).ok().filter(|s| !s.is_empty())
}

pub fn save_link(dir: &Path, link: Option<&str>) -> Result<(), String> {
    match link {
        Some(l) => crate::config::write_atomic(&link_path(dir), l),
        None => remove(&link_path(dir)),
    }
}

fn loaded_path(dir: &Path) -> PathBuf {
    character_path(dir).with_extension("loaded")
}

/// Lúc nạp cả nhân vật. Đổi một món ghi lại file nhân vật nên `GearStatus::at` không còn là lúc nạp cây.
pub fn loaded_at(dir: &Path, at: u64) -> u64 {
    std::fs::read_to_string(loaded_path(dir)).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(at)
}

/// Gọi trước khi đổi món trên cả nhân vật.
pub fn keep_loaded_at(dir: &Path) -> Result<(), String> {
    match status(dir) {
        Some(GearStatus { at, worn: None }) => crate::config::write_atomic(&loaded_path(dir), loaded_at(dir, at).to_string()),
        _ => Ok(()),
    }
}

/// Nạp nhân vật mới hoặc bỏ nhân vật.
pub fn forget_loaded_at(dir: &Path) -> Result<(), String> {
    remove(&loaded_path(dir))
}

fn remove(p: &Path) -> Result<(), String> {
    match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// (XML đang dùng, ô đã thay nếu nền là build mẫu). None = chưa có đồ thật nào.
pub type Current = Option<(String, Option<Vec<String>>)>;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct GearStatus {
    /// Unix giây lúc nạp hoặc đổi món gần nhất.
    pub at: u64,
    /// None = đã nạp cả nhân vật thật. Có = build mẫu, chỉ các ô này là đồ thật.
    pub worn: Option<Vec<String>>,
}

pub fn read_current(dir: &Path) -> Current {
    let st = status(dir)?;
    Some((std::fs::read_to_string(current_file(dir)?).ok()?, st.worn))
}

pub fn restore_current(dir: &Path, before: Current) -> Result<(), String> {
    match before {
        Some((xml, worn)) => save_current(dir, &xml, worn.as_deref()),
        None => clear_current(dir),
    }
}

/// `worn`: xem `GearStatus::worn`.
pub fn save_current(dir: &Path, xml: &str, worn: Option<&[String]>) -> Result<(), String> {
    let Some(worn) = worn else {
        crate::config::write_atomic(&character_path(dir), xml)?;
        return clear_worn(dir);
    };
    remove(&character_path(dir))?;
    let mut plan = read_plan(dir)?;
    let obj = plan.as_object_mut().ok_or("plan.json không phải object")?;
    crate::config::write_atomic(&dir.join(CURRENT), xml)?;
    obj.insert("currentXml".into(), Value::String(CURRENT.into()));
    obj.insert(WORN.into(), Value::from(worn.to_vec()));
    write_plan(dir, &plan)
}

pub fn clear_current(dir: &Path) -> Result<(), String> {
    remove(&character_path(dir))?;
    forget_loaded_at(dir)?;
    save_link(dir, None)?;
    clear_worn(dir)
}

/// Bỏ bản lai trong thư mục build. Không có plan.json (chưa chọn build) thì không có gì để bỏ.
fn clear_worn(dir: &Path) -> Result<(), String> {
    if !dir.join("plan.json").is_file() {
        return Ok(());
    }
    let mut plan = read_plan(dir)?;
    if let Some(obj) = plan.as_object_mut() {
        let had = obj.remove(WORN).is_some();
        if obj.remove("currentXml").is_some() || had {
            write_plan(dir, &plan)?;
        }
    }
    remove(&dir.join(CURRENT))
}

/// Đang dùng đồ thật hay không; giờ lấy từ mtime của file.
pub fn status(dir: &Path) -> Option<GearStatus> {
    let file = current_file(dir)?;
    let at = std::fs::metadata(&file).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let worn = if file == character_path(dir) {
        None
    } else {
        let plan = read_plan(dir).ok()?;
        Some(plan.get(WORN)?.as_array()?.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect())
    };
    Some(GearStatus { at, worn })
}

#[tauri::command]
pub fn pob_current_status(state: State<AppState>) -> Result<Option<GearStatus>, String> {
    Ok(status(&crate::character::dir_of(&state)))
}

#[tauri::command]
pub fn pob_import_file(path: String, app: AppHandle, state: State<AppState>) -> Result<Option<GearStatus>, String> {
    let dir = crate::character::dir_of(&state);
    let p = Path::new(path.trim());
    let bytes = std::fs::read(p).map_err(|e| format!("không đọc được {}: {e}", p.display()))?;
    let xml = String::from_utf8(bytes).map_err(|_| "file không phải UTF-8".to_string())?;
    let xml = xml.trim_start_matches('\u{feff}');
    check_xml(xml)?;
    crate::character::replace(&dir, xml, None)?;
    let _ = app.emit("build-changed", ());
    Ok(status(&dir))
}

#[tauri::command]
pub fn pob_current_clear(app: AppHandle, state: State<AppState>) -> Result<Option<GearStatus>, String> {
    let dir = crate::character::dir_of(&state);
    clear_current(&dir)?;
    crate::gear::forget_undo();
    let _ = app.emit("build-changed", ());
    Ok(status(&dir))
}

/// Hộp thoại chọn file .xml (chủ = cửa sổ chính). Hủy → None.
#[tauri::command]
pub async fn pick_pob_xml(app: AppHandle) -> Result<Option<String>, String> {
    let owner = app
        .get_webview_window("main")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0);
    tauri::async_runtime::spawn_blocking(move || xml_dialog(owner)).await.map_err(|e| e.to_string())
}

#[cfg(windows)]
fn xml_dialog(owner: isize) -> Option<String> {
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
    let filter = wide("PoB2 build (*.xml)\0*.xml\0\0");
    let title = wide(&format!("{}\0", crate::lang::t("Chọn file build PoB2 (.xml)")));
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
fn xml_dialog(_owner: isize) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn encode(xml: &str, url_safe: bool) -> String {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(xml.as_bytes()).unwrap();
        let raw = z.finish().unwrap();
        let tbl = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut s = String::new();
        for ch in raw.chunks(3) {
            let n = (ch[0] as u32) << 16 | (*ch.get(1).unwrap_or(&0) as u32) << 8 | *ch.get(2).unwrap_or(&0) as u32;
            for i in 0..=ch.len() {
                s.push(tbl[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        if url_safe {
            s.replace('+', "-").replace('/', "_")
        } else {
            s
        }
    }

    #[test]
    fn decodes_roundtrip() {
        let xml = "<PathOfBuilding2><Build level=\"90\"/><Tree/><Items/></PathOfBuilding2>".repeat(20);
        for safe in [false, true] {
            let code = encode(&xml, safe);
            assert_eq!(decode_code(&format!("  {code}\n")).unwrap(), xml);
        }
        assert!(decode_code(&encode("<html/>", true)).is_err());
        assert!(decode_code("!!!").is_err());
    }

    #[test]
    fn save_and_clear_keep_other_fields() {
        let d = std::env::temp_dir().join(format!("ovl-imp-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("plan.json"), r#"{"name":"x","pobXml":"s.xml"}"#).unwrap();
        assert!(status(&d).is_none());
        save_current(&d, "<PathOfBuilding2/>", None).unwrap();
        assert!(status(&d).is_some());
        // Cả nhân vật: file chung, plan.json của build không bị đụng.
        assert!(read_plan(&d).unwrap().get("currentXml").is_none());
        save_link(&d, Some("https://poe.ninja/x")).unwrap();
        assert_eq!(saved_link(&d).as_deref(), Some("https://poe.ninja/x"));
        clear_current(&d).unwrap();
        assert!(saved_link(&d).is_none());
        assert!(status(&d).is_none() && !d.join(CURRENT).exists());
        // Thay vài ô trên build mẫu: chưa phải nhân vật thật; nạp cả nhân vật thì hết đánh dấu.
        let ring = ["Ring 1".to_string()];
        save_current(&d, "<PathOfBuilding2/>", Some(&ring)).unwrap();
        assert_eq!(status(&d).unwrap().worn.as_deref(), Some(&ring[..]));
        let v = read_plan(&d).unwrap();
        assert_eq!((&v["name"], &v["currentXml"]), (&Value::from("x"), &Value::from("current.xml")));
        let before = read_current(&d);
        save_current(&d, "<PathOfBuilding2><Build/></PathOfBuilding2>", None).unwrap();
        assert!(status(&d).unwrap().worn.is_none() && !d.join(CURRENT).exists());
        restore_current(&d, before).unwrap();
        assert!(status(&d).unwrap().worn.is_some());
        restore_current(&d, None).unwrap();
        assert!(status(&d).is_none() && read_plan(&d).unwrap().get(WORN).is_none());
        // Bản cũ cất cả nhân vật trong thư mục build: chuyển sang chỗ chung, không động khi đã có nhân vật.
        std::fs::write(d.join("plan.json"), r#"{"name":"x","pobXml":"s.xml","currentXml":"current.xml"}"#).unwrap();
        std::fs::write(d.join(CURRENT), "<PathOfBuilding2 old/>").unwrap();
        assert!(status(&d).is_none());
        adopt(&d).unwrap();
        assert_eq!(read_current(&d), Some(("<PathOfBuilding2 old/>".into(), None)));
        assert!(!d.join(CURRENT).exists() && read_plan(&d).unwrap().get("currentXml").is_none());
        adopt(&d).unwrap();
        assert!(status(&d).is_some());
        let _ = std::fs::remove_dir_all(&d);
    }
}
