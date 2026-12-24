// SPDX-License-Identifier: GPL-3.0-or-later
//! Icon skill/gem thật (spec 13 Phase 3). Ảnh © GGG lấy từ repoe-fork dạng .webp, tải 1 lần rồi cache trên máy
//! (`<app_data>/icons/<path>.webp`); repo chỉ chứa đường dẫn. Lỗi → None, giao diện vẽ lục giác như cũ.

use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use crate::trade::Gap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const BASE: &str = "https://repoe-fork.github.io/poe2/";
const GAP_DUR: Duration = Duration::from_millis(200);
const MAX_BYTES: u64 = 512 * 1024;

/// Đường dẫn hợp lệ: bắt đầu "Art/", chỉ chữ/số/`_`/`-`/`/`/`.`, không có "..".
pub fn valid_path(p: &str) -> bool {
    p.starts_with("Art/")
        && p.len() < 200
        && !p.contains("..")
        && p.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'/' | b'.'))
}

pub fn cache_file(root: &Path, p: &str) -> PathBuf {
    let mut f = root.to_path_buf();
    for seg in p.split('/') {
        f.push(seg);
    }
    f.set_extension("webp");
    f
}

pub fn data_url(bytes: &[u8]) -> String {
    format!("data:image/webp;base64,{}", b64(bytes))
}

fn b64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

static GAP: Gap = Gap::new(GAP_DUR);
/// Agent dùng chung (None nếu không khởi tạo được TLS).
static AGENT: OnceLock<Option<ureq::Agent>> = OnceLock::new();
/// Đường dẫn đã lỗi trong phiên này: không hỏi lại.
static FAILED: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// Lỗi tải: `permanent` (404, không phải webp) thì nhớ trong phiên; lỗi mạng tạm thời thì lần sau thử lại.
struct DlErr {
    permanent: bool,
}

fn download(p: &str) -> Result<Vec<u8>, DlErr> {
    // giãn cách ≥ 200 ms giữa các lần tải
    GAP.wait();
    let agent = AGENT.get_or_init(|| crate::trade::agent().ok());
    let agent = agent.as_ref().ok_or(DlErr { permanent: false })?;
    let r = match agent.get(&format!("{BASE}{p}.webp")).call() {
        Ok(r) => r,
        Err(ureq::Error::Status(code, _)) => return Err(DlErr { permanent: (400..500).contains(&code) && code != 429 }),
        Err(_) => return Err(DlErr { permanent: false }),
    };
    let mut buf = Vec::new();
    r.into_reader().take(MAX_BYTES).read_to_end(&mut buf).map_err(|_| DlErr { permanent: false })?;
    if buf.len() < 12 || &buf[0..4] != b"RIFF" || &buf[8..12] != b"WEBP" {
        return Err(DlErr { permanent: true });
    }
    Ok(buf)
}

/// Cache có → đọc; chưa có → tải 1 lần rồi ghi. Trả data URL.
pub fn get_blocking(root: &Path, p: &str) -> Option<String> {
    if !valid_path(p) {
        return None;
    }
    let f = cache_file(root, p);
    if let Ok(b) = std::fs::read(&f) {
        return Some(data_url(&b));
    }
    if FAILED.lock().unwrap().as_ref().is_some_and(|s| s.contains(p)) {
        return None;
    }
    match download(p) {
        Ok(b) => {
            let _ = crate::config::write_atomic(&f, &b);
            Some(data_url(&b))
        }
        Err(e) => {
            if e.permanent {
                FAILED.lock().unwrap().get_or_insert_with(HashSet::new).insert(p.to_owned());
            }
            None
        }
    }
}

/// Xoá cache ảnh; trả số file đã xoá.
pub fn clear(root: &Path) -> usize {
    fn walk(d: &Path, n: &mut usize) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, n);
            } else if std::fs::remove_file(&p).is_ok() {
                *n += 1;
            }
        }
    }
    let mut n = 0;
    walk(root, &mut n);
    let _ = std::fs::remove_dir_all(root);
    *FAILED.lock().unwrap() = None;
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert!(valid_path("Art/2DArt/SkillIcons/4k/SorceressIceNova"));
        assert!(!valid_path("Art/../secret"));
        assert!(!valid_path("C:/Windows/x"));
        assert!(!valid_path("Art/a b"));
        assert!(!valid_path("Art/a?x=1"));
        let f = cache_file(Path::new("root"), "Art/2DArt/X");
        assert!(f.ends_with("Art/2DArt/X.webp"));
    }

    #[test]
    fn base64() {
        assert_eq!(b64(b""), "");
        assert_eq!(b64(b"f"), "Zg==");
        assert_eq!(b64(b"fo"), "Zm8=");
        assert_eq!(b64(b"foo"), "Zm9v");
        assert_eq!(b64(b"foobar"), "Zm9vYmFy");
    }

    /// Tải thật 1 icon. Chạy tay: `cargo test -p poe2-overlay icons::tests::live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let root = std::env::temp_dir().join(format!("icons-live-{}", std::process::id()));
        let a = get_blocking(&root, "Art/2DArt/SkillIcons/4k/SorceressIceNova").unwrap();
        let b = get_blocking(&root, "Art/2DArt/SkillIcons/4k/SorceressIceNova").unwrap();
        assert_eq!(a, b);
        assert!(a.starts_with("data:image/webp;base64,UklGR"));
        eprintln!("{} bytes", a.len());
        assert!(get_blocking(&root, "Art/2DArt/SkillIcons/4k/KhongCoAnhNay").is_none());
        clear(&root);
    }
}
