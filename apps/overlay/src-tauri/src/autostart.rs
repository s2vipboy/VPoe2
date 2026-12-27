// SPDX-License-Identifier: GPL-3.0-or-later
//! Chạy cùng Windows: một giá trị trong khoá Run của người dùng (HKCU), chỉ ghi khi người dùng bật. Tắt sẵn.
//! Tên giá trị trùng productName nên bộ gỡ cài của Tauri tự xoá nó.

use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows_sys::Win32::System::Registry::{RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "VPoe2";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn read(key: &str) -> Option<String> {
    read_user(key, NAME)
}

/// Một giá trị chữ trong HKCU.
pub(crate) fn read_user(key: &str, name: &str) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = std::mem::size_of_val(&buf) as u32;
    // SAFETY: chuỗi UTF-16 kết thúc bằng 0; `len` là cỡ `buf` tính bằng byte.
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut len)
    };
    (r == 0).then(|| String::from_utf16_lossy(&buf[..(len as usize / 2).saturating_sub(1)]))
}

fn write(key: &str, value: Option<&str>) -> Result<(), String> {
    // SAFETY: chuỗi UTF-16 kết thúc bằng 0; độ dài tính bằng byte, gồm cả ký tự kết thúc.
    let r = unsafe {
        match value {
            Some(v) => {
                let v = wide(v);
                RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(NAME).as_ptr(), REG_SZ, v.as_ptr().cast(), std::mem::size_of_val(&v[..]) as u32)
            }
            None => RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(NAME).as_ptr()),
        }
    };
    if r == 0 || (value.is_none() && r == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(format!("Windows không cho đổi (mã {r})"))
    }
}

/// Bỏ `\\?\` ở đầu: Tauri khởi động lại app bằng đường dẫn dạng đó, cùng một file mà khác chữ.
fn quoted(exe: &str) -> String {
    let plain = exe.strip_prefix(r"\\?\").filter(|p| !p.starts_with("UNC")).unwrap_or(exe);
    format!("\"{plain}\"")
}

fn command() -> Result<String, String> {
    Ok(quoted(&std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy()))
}

/// Đang bật cho đúng file exe này (bản ở chỗ khác coi như tắt).
#[tauri::command]
pub fn autostart_get() -> bool {
    command().is_ok_and(|c| read(RUN).is_some_and(|v| quoted(v.trim_matches('"')).eq_ignore_ascii_case(&c)))
}

#[tauri::command]
pub fn autostart_set(on: bool) -> Result<(), String> {
    write(RUN, on.then(command).transpose()?.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// App tự khởi động lại (webguard) thì đường dẫn exe có thêm `\\?\`: công tắc vẫn phải hiện đang bật.
    #[test]
    fn restarted_app_is_the_same_exe() {
        let run = r#""C:\Apps\VPoe2\poe2-overlay.exe""#;
        assert_eq!(quoted(r"\\?\C:\Apps\VPoe2\poe2-overlay.exe"), run);
        assert_eq!(quoted(r"C:\Apps\VPoe2\poe2-overlay.exe"), run);
        assert_eq!(quoted(r"\\?\UNC\may\o\a.exe"), r#""\\?\UNC\may\o\a.exe""#);
    }

    /// Khoá riêng của test, không đụng khoá Run thật.
    #[test]
    fn writes_reads_and_removes() {
        let key = r"Software\VPoe2-test";
        write(key, Some("\"C:\\Trò chơi\\a b.exe\"")).unwrap();
        assert_eq!(read(key).as_deref(), Some("\"C:\\Trò chơi\\a b.exe\""));
        write(key, None).unwrap();
        assert_eq!(read(key), None);
        write(key, None).unwrap();
        // SAFETY: khoá do test tạo, đã rỗng.
        unsafe { windows_sys::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, wide(key).as_ptr()) };
    }
}
