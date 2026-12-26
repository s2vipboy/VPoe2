// SPDX-License-Identifier: GPL-3.0-or-later
//! Cổng duy nhất cho mọi lệnh pob2 của overlay: một khoá chung + nhớ build đã nạp theo từng slot, và quyền sở hữu daemon.
//! Mutex của std không reentrant: trong closure của `with_pob`/`with_build` không được gọi lại module này.

use crate::check::{current_xml, goal_xml, pob2_err};
use pob2_client::{BuildSource, Pob2};
use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, SystemTime};

/// (xml, mtime) đã nạp.
pub type Key = (PathBuf, SystemTime);
/// slot pob2 → build đã nạp.
pub type Loaded = HashMap<String, Key>;

static GATE: OnceLock<Mutex<Loaded>> = OnceLock::new();
/// true = lúc app gọi pob2 lần đầu chưa có `pob2.exe` nào chạy → daemon (nếu có) là của app.
static OWNED: OnceLock<bool> = OnceLock::new();

pub fn lock() -> MutexGuard<'static, Loaded> {
    GATE.get_or_init(Default::default).lock().unwrap_or_else(|p| p.into_inner())
}

// ---------- món đang soi ----------

/// Băm của món mới nhất ở cửa sổ Kiểm giá. Việc pob2 của món trước đó bỏ cuộc khi tới lượt, để món đang xem không phải chờ.
static CURRENT: AtomicU64 = AtomicU64::new(0);
thread_local! {
    /// Món mà luồng này đang tính cho; None = việc khác, không bao giờ bị bỏ.
    static JOB: Cell<Option<u64>> = const { Cell::new(None) };
}
/// Khoá red-text người chơi đã tự bấm xác nhận (config `redTextOk`). Chỉ những khoá này được gửi cho pob2.
static ACCEPTED: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn set_accepted(keys: Vec<String>) {
    *ACCEPTED.lock().unwrap_or_else(|p| p.into_inner()) = keys;
}

const STALE: &str = "Đã chuyển sang món khác";

/// Gọi ngay khi cửa sổ `label` xin tính cho món `text`, trước khi xếp hàng. Chỉ cửa sổ Kiểm giá mới bỏ việc cũ.
pub fn item_job(label: &str, text: &str) -> Option<u64> {
    (label == "item").then(|| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut h);
        CURRENT.store(h.finish(), Ordering::Relaxed);
        h.finish()
    })
}

/// Chạy `f` (trên luồng này) cho món `job`.
pub fn run_as<T>(job: Option<u64>, f: impl FnOnce() -> T) -> T {
    JOB.set(job);
    let r = f();
    JOB.set(None);
    r
}

/// Lỗi khi người chơi đã soi món khác. Gọi giữa các lượt pob2 của một việc dài.
pub fn still_wanted() -> Result<(), String> {
    match JOB.get() {
        Some(j) if j != CURRENT.load(Ordering::Relaxed) => Err(STALE.into()),
        _ => Ok(()),
    }
}

/// Test pob2 thật trên build mẫu: `POB2_TEST_ACCEPT=<khoá>,<khoá>` thay cho cú bấm của người chơi.
#[cfg(test)]
pub fn accept_from_env() {
    set_accepted(std::env::var("POB2_TEST_ACCEPT").unwrap_or_default().split(',').map(str::to_owned).collect());
}

/// Tìm pob2; gọi trước mọi lệnh pob2 để ghi nhận quyền sở hữu daemon.
pub fn locate() -> Result<Pob2, String> {
    let pob = Pob2::locate().map_err(pob2_err)?;
    OWNED.get_or_init(|| !process_running("pob2.exe"));
    Ok(pob.with_accepted(ACCEPTED.lock().unwrap_or_else(|p| p.into_inner()).clone()))
}

/// Lệnh pob2 không cần build.
pub fn with_pob<T>(f: impl FnOnce(&Pob2) -> Result<T, String>) -> Result<T, String> {
    let pob = locate()?;
    let _gate = lock();
    still_wanted()?;
    f(&pob)
}

/// Nạp nhân vật đang chơi (chưa có thì build mẫu) vào `slot` khi XML/mtime đổi, rồi chạy `f` dưới khoá. Daemon báo
/// `POE2-NO-BUILD` (vd. vừa khởi động lại) thì nạp lại và chạy `f` thêm đúng một lần.
pub fn with_build<T>(build_dir: &Path, slot: &str, f: impl FnMut(&Pob2, &Key) -> Result<T, String>) -> Result<T, String> {
    with_xml(slot, || current_xml(build_dir), f)
}

/// Như `with_build` nhưng luôn là build mẫu. Dùng slot riêng để không đẩy nhân vật ra khỏi daemon.
pub fn with_goal<T>(build_dir: &Path, slot: &str, f: impl FnMut(&Pob2, &Key) -> Result<T, String>) -> Result<T, String> {
    with_xml(slot, || goal_xml(build_dir), f)
}

fn with_xml<T>(slot: &str, key: impl Fn() -> Result<Key, String>, mut f: impl FnMut(&Pob2, &Key) -> Result<T, String>) -> Result<T, String> {
    let pob = locate()?;
    let mut loaded = lock();
    still_wanted()?;
    retry_no_build(&mut loaded, slot, |loaded| {
        let key = ensure_loaded(&pob, key()?, slot, loaded)?;
        f(&pob, &key)
    })
}

/// Cho việc sửa build ngay trong daemon. `f` sửa rồi tự lưu xuống đĩa, đều dưới khoá: xong thì bản trong daemon đúng bằng
/// file mới nên khỏi nạp lại (~10 giây); lỗi giữa chừng thì lần sau nạp lại bản sạch.
pub fn with_edit<T>(build_dir: &Path, slot: &str, mut f: impl FnMut(&Pob2, &Key) -> Result<T, String>) -> Result<T, String> {
    let pob = locate()?;
    let mut loaded = lock();
    retry_no_build(&mut loaded, slot, |loaded| {
        let key = ensure_loaded(&pob, current_xml(build_dir)?, slot, loaded)?;
        loaded.remove(slot);
        let r = f(&pob, &key)?;
        loaded.insert(slot.to_owned(), current_xml(build_dir)?);
        Ok(r)
    })
}

fn ensure_loaded(pob: &Pob2, key: Key, slot: &str, loaded: &mut Loaded) -> Result<Key, String> {
    if loaded.get(slot) != Some(&key) {
        loaded.remove(slot);
        pob.load(&BuildSource::File(key.0.clone()), slot).map_err(pob2_err)?;
        loaded.insert(slot.to_owned(), key.clone());
    }
    Ok(key)
}

fn retry_no_build<T>(
    loaded: &mut Loaded,
    slot: &str,
    mut attempt: impl FnMut(&mut Loaded) -> Result<T, String>,
) -> Result<T, String> {
    match attempt(loaded) {
        Err(e) if e.contains("POE2-NO-BUILD") => {
            loaded.remove(slot);
            attempt(loaded)
        }
        r => r,
    }
}

/// Khi app thoát: dừng daemon nếu do app khởi động. Không lấy khoá (việc dài có thể đang giữ).
pub fn shutdown() {
    if OWNED.get() == Some(&true) {
        if let Ok(pob) = Pob2::locate() {
            let _ = pob.run(&["stop"], Duration::from_secs(3));
        }
    }
}

#[cfg(windows)]
fn process_running(name: &str) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    // SAFETY: handle được kiểm và đóng tại chỗ; `e.dwSize` đặt đúng trước khi gọi.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return true; // không kiểm được → coi như của người khác, không dừng
        }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap, &mut e);
        let mut found = false;
        while ok != 0 && !found {
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            found = String::from_utf16_lossy(&e.szExeFile[..len]).eq_ignore_ascii_case(name);
            ok = Process32NextW(snap, &mut e);
        }
        CloseHandle(snap);
        found
    }
}

#[cfg(not(windows))]
fn process_running(_name: &str) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_no_build_exactly_once() {
        let mut loaded = Loaded::new();
        loaded.insert("s".into(), ("a.xml".into(), SystemTime::UNIX_EPOCH));
        let mut calls = 0;
        let r: Result<(), String> = retry_no_build(&mut loaded, "s", |l| {
            calls += 1;
            assert_eq!(l.contains_key("s"), calls == 1);
            Err("[POE2-NO-BUILD] x".into())
        });
        assert!(r.is_err());
        assert_eq!(calls, 2);
        calls = 0;
        let _: Result<(), String> = retry_no_build(&mut loaded, "s", |_| {
            calls += 1;
            Err("[TIMEOUT] x".into())
        });
        assert_eq!(calls, 1);
    }

    #[test]
    fn older_item_gives_up() {
        let a = item_job("item", "món A");
        assert!(run_as(a, still_wanted).is_ok());
        assert_eq!(item_job("main", "món B"), None);
        assert!(run_as(a, still_wanted).is_ok(), "cửa sổ khác không huỷ việc của Kiểm giá");
        let b = item_job("item", "món B");
        assert!(run_as(a, still_wanted).is_err());
        assert!(run_as(b, still_wanted).is_ok() && still_wanted().is_ok());
    }

    #[test]
    fn finds_own_process() {
        let me = std::env::current_exe().unwrap();
        assert!(process_running(me.file_name().unwrap().to_str().unwrap()));
        assert!(!process_running("khong-co-that-12345.exe"));
    }
}
