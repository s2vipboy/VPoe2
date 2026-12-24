// SPDX-License-Identifier: GPL-3.0-or-later
//! Cài pob2 và "Cập nhật tất cả" (Cài đặt → Dữ liệu). Chỉ chạy khi người chơi bấm. Việc nào lỗi thì ghi lỗi của việc đó rồi làm việc kế.

use crate::{gamedata, itemfilter, log_line, pob2svc, prices, trade, valuables, AppState};
use pob2_client::Pob2;
use serde::Serialize;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Bộ cài chính thức của pob4agents: tự kiểm chữ ký Ed25519 và SHA-256 của gói tải về.
const INSTALLER: &str = "https://raw.githubusercontent.com/Path-of-Agents/pob4agents/main/install-poe2.ps1";
/// Nơi pob2 công bố bản mới nhất (bộ cài cũng đọc file này).
const POB2_LATEST: &str = "https://raw.githubusercontent.com/Path-of-Agents/pob4agents/main/bucket/pob2.json";
const APP_LATEST: &str = "https://api.github.com/repos/s2vipboy/VPoe2/releases/latest";
/// Số bản của game mà RePoE đã đọc được, ví dụ `1.0.1.2.2`.
const GAME_VERSION: &str = "https://repoe-fork.github.io/poe2/version.txt";
pub const APP_RELEASES: &str = "https://github.com/s2vipboy/VPoe2/releases/latest";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Run,
    /// Đang là bản mới nhất.
    Ok,
    /// Vừa cập nhật xong.
    Done,
    /// Có bản mới, người chơi tự tải (chỉ dùng cho chính app).
    New,
    /// App đã có bản mới nhất của nguồn, nhưng nguồn chưa theo kịp game.
    Wait,
    Skip,
    Error,
}

/// Sự kiện `update-step`: trạng thái mới của một việc.
#[derive(Debug, Clone, Serialize)]
pub struct Step {
    pub id: &'static str,
    pub state: State,
    pub note: String,
}

type Res = Result<(State, String), String>;

fn emit(app: &AppHandle, id: &'static str, state: State, note: impl Into<String>) {
    let _ = app.emit("update-step", Step { id, state, note: note.into() });
}

/// `1.2.3`, `v1.2.3`, `poe2-v1.2.3`, `pob2 1.2.3 (poe2)` → (1, 2, 3).
pub fn version_of(s: &str) -> Option<(u32, u32, u32)> {
    let s = &s[s.char_indices().find(|(i, c)| c.is_ascii_digit() && (*i == 0 || !s.as_bytes()[i - 1].is_ascii_alphabetic() || s.as_bytes()[i - 1] == b'v'))?.0..];
    let mut n = s.split(|c: char| !c.is_ascii_digit()).map(str::parse::<u32>);
    Some((n.next()?.ok()?, n.next()?.ok()?, n.next()?.ok()?))
}

fn get(url: &str) -> Result<ureq::Response, Box<ureq::Error>> {
    let agent = trade::agent_with_timeout(Duration::from_secs(30)).map_err(|e| ureq::Error::from(std::io::Error::other(e)))?;
    Ok(agent.get(url).call()?)
}

fn get_json(url: &str) -> Result<Value, String> {
    get(url).map_err(|e| format!("không tải được: {e}"))?.into_json().map_err(|e| format!("phản hồi lỗi: {e}"))
}

fn installed_version(pob: &Pob2) -> Option<String> {
    let mut c = std::process::Command::new(pob.exe());
    c.arg("--version").stdin(std::process::Stdio::null());
    hide(&mut c);
    let s = String::from_utf8_lossy(&c.output().ok()?.stdout).trim().to_owned();
    version_of(&s).map(|(a, b, c)| format!("{a}.{b}.{c}"))
}

/// Không mở cửa sổ console: nó giành focus của game.
fn hide(c: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    let _ = c;
}

/// Dòng bộ cài in ra → câu cho người chơi; dòng khác bỏ qua.
fn progress(line: &str) -> Option<&'static str> {
    [
        ("Downloading pob4agents2", "Đang tải pob2, khoảng 45 MB…"),
        ("SHA256 verified", "Đã kiểm chữ ký, đang giải nén…"),
        ("Stopping existing", "Đang thay bản cũ…"),
    ]
    .into_iter()
    .find(|(k, _)| line.contains(k))
    .map(|(_, v)| v)
}

/// Tải bộ cài rồi chạy. Mọi dòng in ra ghi vào log; lỗi thì trả dòng lỗi cuối.
fn run_installer(app: &AppHandle) -> Result<(), String> {
    let script = get(INSTALLER).map_err(|e| format!("không tải được bộ cài pob2: {e}"))?.into_string().map_err(|e| e.to_string())?;
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    let file = crate::check::write_temp(&dir, "install-poe2", &script)?;
    let ps1 = file.with_extension("ps1");
    std::fs::rename(&file, &ps1).map_err(|e| e.to_string())?;
    let r = run_script(app, &ps1);
    let _ = std::fs::remove_file(&ps1);
    r
}

fn run_script(app: &AppHandle, ps1: &Path) -> Result<(), String> {
    use std::process::Stdio;
    let mut c = std::process::Command::new("powershell.exe");
    c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(ps1);
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    hide(&mut c);
    let mut child = c.spawn().map_err(|e| format!("không chạy được PowerShell: {e}"))?;
    let mut err = child.stderr.take().expect("piped stderr");
    let errs = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = err.read_to_end(&mut b);
        String::from_utf8_lossy(&b).into_owned()
    });
    // Bộ cài tự giới hạn thời gian từng lượt tải (1–5 phút). Cài xong nó còn in ghi chú bản mới rất dài: không ghi log.
    let mut notes = false;
    for line in BufReader::new(child.stdout.take().expect("piped stdout")).split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line);
        if let Some(p) = progress(&line) {
            emit(app, "pob2", State::Run, p);
        }
        notes |= line.contains("Next steps:");
        if !notes && !line.trim().is_empty() {
            log_line(app, &format!("cài pob2: {}", line.trim()));
        }
    }
    let ok = child.wait().map_err(|e| e.to_string())?.success();
    let errs = errs.join().unwrap_or_default();
    if ok {
        return Ok(());
    }
    log_line(app, &format!("cài pob2 lỗi: {}", errs.trim()));
    Err(errs.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("bộ cài pob2 dừng giữa chừng").to_owned())
}

/// Cài hoặc cập nhật pob2 và dữ liệu PoB2 của nó. Giữ khoá pob2 suốt lúc làm để không lệnh nào chạy vào bản đang thay.
fn pob2_step(app: &AppHandle) -> Res {
    emit(app, "pob2", State::Run, "Đang kiểm pob2…");
    let latest = get_json(POB2_LATEST)?.get("version").and_then(Value::as_str).map(str::to_owned).ok_or("không đọc được số bản mới của pob2")?;
    let have = Pob2::locate().ok().map(|p| installed_version(&p).unwrap_or_default());
    let old = have.as_deref().and_then(version_of);
    let need = old < version_of(&latest);
    let mut loaded = pob2svc::lock();
    if need {
        emit(app, "pob2", State::Run, "Đang tải pob2…");
        run_installer(app)?;
        loaded.clear();
    }
    let pob = pob2svc::locate()?;
    let now = installed_version(&pob).unwrap_or_default();
    if need && version_of(&now) < version_of(&latest) {
        return Err(format!("Đã cài pob2 {latest} nhưng máy vẫn dùng bản {now} ở {}", pob.exe().display()));
    }
    let stale = pob.run(&["update", "--check"], Duration::from_secs(60)).map_err(crate::check::pob2_err)?.get("updateAvailable").and_then(Value::as_bool) == Some(true);
    if stale {
        emit(app, "pob2", State::Run, "Đang cài dữ liệu PoB2…");
        let _ = pob.run(&["stop"], Duration::from_secs(30));
        loaded.clear();
        // Không dùng `bootstrap`: nó giữ nguyên dữ liệu cũ nếu máy đã có. `update` lo cả khi chưa có gì.
        pob.run(&["update"], Duration::from_secs(600)).map_err(crate::check::pob2_err)?;
    }
    drop(loaded);
    let engine = gamedata::default_engine_dir().and_then(|d| gamedata::engine_info(&d).pob_version);
    let engine = engine.map(|e| format!(" · PoB2 {}", e.split('+').next().unwrap_or(&e))).unwrap_or_default();
    if !need && !stale {
        return Ok((State::Ok, format!("{now}{engine}")));
    }
    // Số đo cũ là của bản cũ: bỏ để app đo lại.
    if let Ok(d) = app.path().app_cache_dir() {
        let _ = std::fs::remove_file(d.join("stats-cache.json"));
    }
    let _ = app.emit("build-changed", ());
    let from = have.filter(|h| !h.is_empty() && *h != now).map(|h| format!("{h} → ")).unwrap_or_default();
    Ok((State::Done, format!("{from}{now}{engine}")))
}

fn app_step(app: &AppHandle) -> Res {
    let mine = app.package_info().version.to_string();
    let tag = match get(APP_LATEST) {
        Ok(r) => r.into_json::<Value>().map_err(|e| e.to_string())?.get("tag_name").and_then(Value::as_str).unwrap_or("").to_owned(),
        // Chưa có bản nào được đăng công khai.
        Err(e) if matches!(*e, ureq::Error::Status(404, _)) => return Ok((State::Ok, mine)),
        Err(e) => return Err(format!("không kiểm được: {e}")),
    };
    Ok(if version_of(&tag) > version_of(&mine) { (State::New, format!("{mine} → {}", tag.trim_start_matches('v'))) } else { (State::Ok, mine) })
}

fn data_step(app: &AppHandle) -> Res {
    let before = gamedata::status(&crate::gamedata_root(app)?).build;
    let s = crate::gamedata_run(app, true)?;
    if let Some(e) = s.last_error {
        return Err(e);
    }
    let patch = s.patch.unwrap_or_default();
    let game = get(GAME_VERSION).ok().and_then(|r| r.into_string().ok());
    if let Some(game) = behind(&patch, game.as_deref()) {
        return Ok((State::Wait, format!("ExileDB mới có Patch {patch}, game đã {game}. Vài ngày sau bấm lại.")));
    }
    Ok((if s.build != before { State::Done } else { State::Ok }, format!("Patch {patch}")))
}

/// Patch của game nếu nguồn dữ liệu còn ở patch cũ hơn; không biết chắc thì None.
fn behind(source: &str, game: Option<&str>) -> Option<String> {
    let (s, g) = (version_of(source)?, version_of(game?.trim())?);
    (s < g).then(|| format!("{}.{}.{}", g.0, g.1, g.2))
}

fn prices_step(app: &AppHandle) -> Res {
    let (league, limiter) = {
        let st = app.state::<AppState>();
        let c = st.config.lock().unwrap();
        (c.market_league.clone().unwrap_or_default(), st.trade_limiter.clone())
    };
    prices::refresh_rates(&crate::prices_path(app)?, &league, &limiter)?;
    let _ = app.emit("rates-changed", ());
    let (v, warn) = valuables::refresh(&itemfilter::values_path(app)?, &league, &limiter, &valuables::all_types())?;
    match warn {
        Some(w) => Err(w),
        None => Ok((State::Done, v.league)),
    }
}

/// Mọi việc theo thứ tự. Dữ liệu game đi sau pob2 vì bước đối chiếu đọc dữ liệu PoB2.
fn all_blocking(app: &AppHandle) {
    type Work = fn(&AppHandle) -> Res;
    let steps: [(&'static str, Work, &str); 5] = [
        ("app", app_step, "Đang kiểm…"),
        ("pob2", pob2_step, "Đang kiểm pob2…"),
        ("data", data_step, "Đang kiểm gem, unique, base…"),
        ("prices", prices_step, "Đang lấy giá, có thể mất một phút…"),
        ("filter", itemfilter::update_step, "Đang kiểm bản mới…"),
    ];
    for (id, work, doing) in steps {
        emit(app, id, State::Run, doing);
        finish(app, id, work(app));
    }
}

fn finish(app: &AppHandle, id: &'static str, r: Res) {
    let (state, note) = r.unwrap_or_else(|e| (State::Error, e));
    log_line(app, &format!("cập nhật {id}: {state:?} {note}"));
    emit(app, id, state, note);
}

/// Hai nút (thiết lập, cài đặt) không chạy chồng nhau.
static BUSY: Mutex<()> = Mutex::new(());

async fn once(app: AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Ok(_one) = BUSY.try_lock() else { return Err("Đang cập nhật rồi, chờ xong đã.".to_owned()) };
        f(&app);
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn update_all(app: AppHandle) -> Result<(), String> {
    once(app, all_blocking).await
}

/// Nút "Cài pob2" ở màn thiết lập.
#[tauri::command]
pub async fn pob2_install(app: AppHandle) -> Result<(), String> {
    once(app, |app| finish(app, "pob2", pob2_step(app))).await
}

#[tauri::command]
pub fn open_app_release() -> Result<(), String> {
    crate::shell_open(APP_RELEASES)
}

/// Người chơi đã đọc danh sách hiệu ứng pob2 chưa mô phỏng và bấm đồng ý.
#[tauri::command]
pub fn pob2_gate_accept(key: String, state: tauri::State<AppState>) -> Result<(), String> {
    if key.is_empty() || key.len() > 64 || !key.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("mã xác nhận không hợp lệ".into());
    }
    let mut c = state.config.lock().unwrap();
    c.red_text_ok.retain(|k| *k != key);
    c.red_text_ok.push(key);
    let over = c.red_text_ok.len().saturating_sub(50);
    c.red_text_ok.drain(..over);
    pob2svc::set_accepted(c.red_text_ok.clone());
    c.save(&state.config_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        for (s, v) in [("pob2 0.2.24 (poe2)", (0, 2, 24)), ("poe2-v0.2.0", (0, 2, 0)), ("v1.0.1", (1, 0, 1)), ("1.0.0", (1, 0, 0)), ("0.27.0+dev.fe64", (0, 27, 0))] {
            assert_eq!(version_of(s), Some(v), "{s}");
        }
        assert_eq!(version_of("pob2"), None);
        assert_eq!(version_of(""), None);
        assert!(version_of("0.2.9") < version_of("0.2.24") && None < version_of("0.0.1"));
    }

    #[test]
    fn source_behind_the_game() {
        assert_eq!(behind("1.0.0", Some("1.0.1.2.2\n")).as_deref(), Some("1.0.1"));
        for (s, g) in [("1.0.1", Some("1.0.1.2.2")), ("1.0.2", Some("1.0.1.2.2")), ("1.0.0", None), ("", Some("1.0.1")), ("1.0.0", Some("<html>"))] {
            assert_eq!(behind(s, g), None, "{s} {g:?}");
        }
    }

    #[test]
    fn installer_lines() {
        assert!(progress("Downloading pob4agents2-0.2.24-windows-x64.zip ...").unwrap().contains("45 MB"));
        assert!(progress("SHA256 verified: ab").is_some() && progress("Next steps:").is_none());
    }
}
