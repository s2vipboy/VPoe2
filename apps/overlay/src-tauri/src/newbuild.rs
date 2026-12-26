// SPDX-License-Identifier: GPL-3.0-or-later
//! "Tạo build mới" từ link poe.ninja hoặc mã PoB2: đọc (pob2 nạp vào slot riêng) → xem trước → ghi thư mục build mới.
//! Mỗi lần bấm nạp đúng một nhân vật. Link có thể chứa tên tài khoản và nhân vật: không ghi vào plan.json, log hay câu lỗi.

use crate::check::pob2_err;
use crate::plan::BuildView;
use crate::{log_line, plan, pob2svc, pobimport, AppState};
use pob2_client::{BuildSource, Pob2, Pob2Error};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

const SLOT: &str = "ovlnew";
const HOSTS: &[&str] = &["poe.ninja", "pobb.in", "poe2db.tw"];
const T: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SkillPick {
    /// Số thứ tự nhóm gem trong PoB2, từ 1.
    pub group: usize,
    pub name: String,
    pub supports: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub class: Option<String>,
    pub ascendancy: Option<String>,
    pub level: Option<u32>,
    pub skills: Vec<SkillPick>,
    pub main_group: usize,
    pub dps: f64,
    pub ehp: f64,
    /// Gem hoặc nhóm gem PoB2 không đọc được, để người chơi tự thêm trong PoB2.
    pub missing: Vec<String>,
    /// Có hiệu ứng pob2 chưa mô phỏng (red-text gate).
    pub red_text: bool,
    pub patch: Option<String>,
    #[serde(skip)]
    measured: Value,
    /// Link đã nạp, để nhân vật cập nhật được về sau.
    #[serde(skip)]
    link: Option<String>,
}

/// XML đang xem trước. Tạo xong thì bỏ.
static DRAFT: Mutex<Option<(String, Preview)>> = Mutex::new(None);

fn source_of(text: &str) -> Result<BuildSource, String> {
    let t = text.trim();
    if t.starts_with("http://") || t.starts_with("https://") || HOSTS.iter().any(|h| t.starts_with(h)) {
        let rest = t.trim_start_matches("https://").trim_start_matches("http://");
        let host = rest.split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host);
        if !HOSTS.contains(&host) || t.contains(char::is_whitespace) {
            return Err("Chỉ nhận link poe.ninja, pobb.in, poe2db.tw hoặc mã PoB2.".into());
        }
        return Ok(BuildSource::Url(format!("https://{rest}")));
    }
    pobimport::decode_code(t).map_err(|_| "Đây không phải link hay mã PoB2. Trên trang nhân vật poe.ninja, bấm \"Copy PoB Code\" rồi dán vào đây.".to_string())?;
    Ok(BuildSource::Code(t.to_owned()))
}

/// Lỗi nạp link của pob2 ghi cả tên tài khoản và nhân vật: thay bằng câu của app.
fn load_err(e: Pob2Error) -> String {
    match e {
        Pob2Error::Command { ref code, .. } if code != "POE2-NO-BUILD" => {
            "Không lấy được build từ link này. Trên trang nhân vật poe.ninja, bấm \"Copy PoB Code\" rồi dán mã vào đây.".into()
        }
        e => pob2_err(e),
    }
}

/// `pob2 skills` → (nhóm chọn làm skill chính được, thứ không đọc được). Nhóm do món đồ cho thì bỏ.
fn read_skills(v: &Value) -> (Vec<SkillPick>, Vec<String>) {
    let (mut picks, mut missing) = (Vec::new(), Vec::new());
    for g in v.get("groups").and_then(Value::as_array).into_iter().flatten() {
        if g.get("source").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let gems: Vec<&Value> = g.get("gems").and_then(Value::as_array).into_iter().flatten().collect();
        let name = |m: &Value| ["nameSpec", "name"].iter().find_map(|k| m.get(k)?.as_str()).unwrap_or("").to_owned();
        let known = |m: &Value| m.get("gemId").and_then(Value::as_str).is_some_and(|s| !s.is_empty());
        let support = |m: &Value| m.get("support").and_then(Value::as_bool) == Some(true);
        let unknown: Vec<String> = gems.iter().filter(|m| !known(m)).map(|m| name(m)).filter(|n| !n.is_empty()).collect();
        let main = gems.iter().find(|m| known(m) && !support(m));
        let supports: Vec<String> = gems.iter().filter(|m| known(m) && support(m)).map(|m| name(m)).collect();
        if main.is_none() && unknown.is_empty() {
            missing.push(if supports.is_empty() {
                "một nhóm gem trống".into()
            } else {
                format!("skill của nhóm có support {}", supports.join(", "))
            });
        }
        missing.extend(unknown);
        if let (Some(m), Some(i)) = (main, g.get("index").and_then(Value::as_u64)) {
            picks.push(SkillPick { group: i as usize, name: name(m), supports: supports.len() });
        }
    }
    (picks, missing)
}

fn str_at(v: &Value, p: &str) -> Option<String> {
    v.pointer(p).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned)
}

/// Đo build đang ở `SLOT`.
fn measure(pob: &Pob2) -> Result<Preview, String> {
    let sk = pob.run(&["skills", "--target", SLOT], T).map_err(pob2_err)?;
    let d = pob.run(&["diagnose", "--target", SLOT, "--fields", "summary"], Duration::from_secs(120)).map_err(pob2_err)?;
    let s = d.get("summary").ok_or("pob2 không trả số đo")?;
    let n = |p: &str| s.pointer(p).and_then(Value::as_f64);
    let (skills, missing) = read_skills(&sk);
    let red_text = d.pointer("/redTextGate/required").and_then(Value::as_bool).unwrap_or(false);
    let patch = str_at(s, "/versionStamp/gamePatch");
    let r = |k: &str| n(&format!("/defence/{k}Resist"));
    let level = n("/build/level").map(|l| l as u32);
    let measured = json!({
        "engine": str_at(s, "/versionStamp/pob2Version").map(|v| format!("pob2 {v}")),
        "level": level, "dps": n("/primaryDps"), "ehp": n("/totalEhp"),
        "life": n("/life"), "energyShield": n("/defence/EnergyShield"),
        "resists": { "fire": r("Fire"), "cold": r("Cold"), "lightning": r("Lightning"), "chaos": r("Chaos") },
        "spiritFree": n("/defence/SpiritUnreserved"),
    });
    let main = main_of(&sk);
    Ok(Preview {
        class: str_at(s, "/build/className"),
        ascendancy: str_at(s, "/build/ascendClassName").filter(|a| a != "None"),
        level,
        main_group: skills.iter().find(|p| p.group == main).or(skills.first()).map_or(main, |p| p.group),
        dps: n("/primaryDps").unwrap_or(0.0),
        ehp: n("/totalEhp").unwrap_or(0.0),
        skills,
        missing,
        red_text,
        patch,
        measured,
        link: None,
    })
}

fn main_of(skills: &Value) -> usize {
    skills.get("mainSocketGroup").and_then(Value::as_u64).unwrap_or(1) as usize
}

fn set_main(xml: &str, group: usize) -> Option<String> {
    let key = " mainSocketGroup=\"";
    let from = xml.find(key)? + key.len();
    let to = from + xml[from..].find('"')?;
    Some(format!("{}{group}{}", &xml[..from], &xml[to..]))
}

/// XML của một link hoặc mã, kèm link (nếu là link). Mã thì giải nén ngay, không cần pob2.
pub fn fetch_xml(text: &str) -> Result<(String, Option<String>), String> {
    let src = source_of(text)?;
    let BuildSource::Url(link) = &src else { return Ok((pobimport::decode_code(text.trim())?, None)) };
    let xml = pob2svc::with_pob(|pob| {
        pob.load(&src, SLOT).map_err(load_err)?;
        let v = pob.run(&["export", "--format", "xml", "--target", SLOT], T).map_err(pob2_err)?;
        pobimport::decode_code(v.get("code").and_then(Value::as_str).ok_or("pob2 không xuất được build")?)
    })?;
    Ok((xml, Some(link.clone())))
}

pub fn read_blocking(text: &str) -> Result<Preview, String> {
    let src = source_of(text)?;
    *DRAFT.lock().unwrap() = None;
    let link = if let BuildSource::Url(u) = &src { Some(u.clone()) } else { None };
    let (xml, mut p) = pob2svc::with_pob(|pob| {
        pob.load(&src, SLOT).map_err(load_err)?;
        let v = pob.run(&["export", "--format", "xml", "--target", SLOT], T).map_err(pob2_err)?;
        let xml = pobimport::decode_code(v.get("code").and_then(Value::as_str).ok_or("pob2 không xuất được build")?)?;
        Ok((xml, measure(pob)?))
    })?;
    p.link = link;
    *DRAFT.lock().unwrap() = Some((xml, p.clone()));
    Ok(p)
}

/// Đổi skill chính của bản xem trước rồi đo lại.
pub fn main_blocking(cache: &Path, group: usize) -> Result<Preview, String> {
    let (xml, old) = DRAFT.lock().unwrap().clone().ok_or("Đọc lại link hoặc mã trước.")?;
    let xml = set_main(&xml, group).ok_or("Build này không đổi được skill chính.")?;
    std::fs::create_dir_all(cache).map_err(|e| e.to_string())?;
    let tmp = cache.join("newbuild.xml");
    std::fs::write(&tmp, &xml).map_err(|e| e.to_string())?;
    let p = pob2svc::with_pob(|pob| {
        pob.load(&BuildSource::File(tmp.clone()), SLOT).map_err(load_err)?;
        // Skill không gây damage: pob2 tự chuyển sang nhóm khác, số đo khi đó không phải của skill vừa chọn.
        if main_of(&pob.run(&["skills", "--target", SLOT], T).map_err(pob2_err)?) != group {
            return Err("pob2 không tính được DPS của skill này. Chọn skill khác.".into());
        }
        measure(pob)
    });
    let _ = std::fs::remove_file(&tmp);
    let p = Preview { link: old.link, ..p? };
    *DRAFT.lock().unwrap() = Some((xml, p.clone()));
    Ok(p)
}

/// Tên thư mục từ tên build: chữ thường không dấu, còn lại thành `-`.
fn slug(name: &str) -> String {
    let mut s = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') {
            s.push('-');
        }
    }
    let s: String = s.trim_matches('-').chars().take(40).collect();
    if s.is_empty() { "build".into() } else { s }
}

/// Tạo thư mục mới trong `root`; tên đã có thì thêm số, không bao giờ ghi vào thư mục có sẵn.
fn new_dir(root: &Path, name: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(root).map_err(|e| format!("Không tạo được thư mục {}: {e}", root.display()))?;
    let base = slug(name);
    for i in 1..1000 {
        let d = root.join(if i == 1 { base.clone() } else { format!("{base}-{i}") });
        match std::fs::create_dir(&d) {
            Ok(()) => return Ok(d),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("Không tạo được thư mục {}: {e}", d.display())),
        }
    }
    Err("Có quá nhiều build trùng tên, đặt tên khác.".into())
}

fn create(root: &Path, name: &str, league: Option<&str>, mine: bool, xml: &str, p: &Preview) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Đặt tên cho build trước.".into());
    }
    let main = p.skills.iter().find(|s| s.group == p.main_group).map(|s| s.name.as_str());
    let plan = json!({
        "name": name, "league": league, "patch": p.patch, "class": p.class, "ascendancy": p.ascendancy, "mainSkill": main,
        "measured": p.measured, "stages": [], "pobXml": "pob.xml",
    });
    let dir = new_dir(root, name)?;
    let write = || -> Result<(), String> {
        crate::config::write_atomic(&dir.join("pob.xml"), xml)?;
        crate::config::write_atomic(&dir.join("plan.json"), serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())? + "\n")?;
        if mine {
            crate::character::replace(&dir, xml, p.link.as_deref())?;
        }
        Ok(())
    };
    write().inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&dir); // vừa tạo ở trên, chưa có gì của người chơi
    })?;
    Ok(dir)
}

#[tauri::command]
pub async fn new_build_read(source: String) -> Result<Preview, String> {
    tauri::async_runtime::spawn_blocking(move || read_blocking(&source)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn new_build_main(group: usize, app: AppHandle) -> Result<Preview, String> {
    let cache = crate::cache_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || main_blocking(&cache, group)).await.map_err(|e| e.to_string())?
}

/// Ghi build đang xem trước thành thư mục mới rồi chọn luôn. `mine`: dùng cả làm đồ thật.
#[tauri::command]
pub fn new_build_create(name: String, mine: bool, app: AppHandle, state: State<AppState>) -> Result<BuildView, String> {
    let (xml, p) = DRAFT.lock().unwrap().clone().ok_or("Đọc lại link hoặc mã trước.")?;
    let (root, league) = {
        let c = state.config.lock().unwrap();
        (c.builds_root.clone().filter(|r| !r.trim().is_empty()), c.market_league.clone())
    };
    let root = match root {
        Some(r) => PathBuf::from(r),
        None => app.path().app_data_dir().map_err(|e| e.to_string())?.join("builds"),
    };
    let dir = create(&root, &name, league.as_deref(), mine, &xml, &p)?;
    let view = plan::load_build(&dir)?;
    {
        let mut c = state.config.lock().unwrap();
        c.builds_root = Some(root.to_string_lossy().into_owned());
        c.build_dir = Some(dir.to_string_lossy().into_owned());
        c.save(&state.config_path)?;
    }
    *DRAFT.lock().unwrap() = None;
    log_line(&app, "new_build_create xong");
    let _ = app.emit("build-changed", ());
    Ok(view)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_known_sources() {
        assert!(matches!(source_of(" https://poe.ninja/poe2/pob/1 "), Ok(BuildSource::Url(u)) if u == "https://poe.ninja/poe2/pob/1"));
        assert!(matches!(source_of("poe.ninja/poe2/pob/1"), Ok(BuildSource::Url(u)) if u == "https://poe.ninja/poe2/pob/1"));
        for bad in ["https://example.com/x", "https://poe.ninja.evil.com/x", "--help", "@C:/x.xml", "", "poe.ninjax/1"] {
            assert!(source_of(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn link_error_hides_names() {
        let e = load_err(Pob2Error::Command { code: "POE2-IMPORT-ERROR".into(), error: "character 'TenGia' (account 'x-1')".into(), hint: None });
        assert!(!e.contains("TenGia") && e.contains("Copy PoB Code"));
    }

    #[test]
    fn finds_unreadable_gems() {
        let v = json!({"mainSocketGroup": 1, "groups": [
            {"index": 1, "source": true, "gems": [{"nameSpec": "Parry", "gemId": "a", "support": false}]},
            {"index": 2, "source": false, "gems": [{"nameSpec": "Stampede", "gemId": "a", "support": false}, {"nameSpec": "Heft", "gemId": "b", "support": true}]},
            {"index": 3, "source": false, "gems": []},
            {"index": 4, "source": false, "gems": [{"nameSpec": "Heft", "gemId": "b", "support": true}]},
            {"index": 5, "source": false, "gems": [{"nameSpec": "Gem Mới", "support": false}, {"nameSpec": "Heft", "gemId": "b", "support": true}]},
        ]});
        let (picks, missing) = read_skills(&v);
        assert_eq!(picks, vec![SkillPick { group: 2, name: "Stampede".into(), supports: 1 }]);
        assert_eq!(missing, ["một nhóm gem trống", "skill của nhóm có support Heft", "Gem Mới"]);
    }

    fn preview() -> Preview {
        Preview {
            class: Some("Duelist".into()), ascendancy: None, level: Some(80),
            skills: vec![SkillPick { group: 2, name: "Stampede".into(), supports: 5 }], main_group: 2,
            dps: 10.0, ehp: 20.0, missing: vec![], red_text: false, patch: Some("1.0.0".into()),
            measured: json!({"level": 80, "dps": 10.0}), link: None,
        }
    }

    #[test]
    fn creates_without_overwriting() {
        let root = std::env::temp_dir().join(format!("ovl-new-{}", std::process::id()));
        let xml = r#"<PathOfBuilding2><Build level="80" mainSocketGroup="1"/></PathOfBuilding2>"#;
        let xml = set_main(xml, 12).unwrap();
        assert!(xml.contains(r#"mainSocketGroup="12"/>"#));
        let a = create(&root, "Stampede Đấu Sĩ", None, false, &xml, &preview()).unwrap();
        let b = create(&root, "Stampede Đấu Sĩ", None, true, &xml, &preview()).unwrap();
        assert_ne!(a, b);
        let v = plan::load_build(&a).unwrap();
        assert_eq!((v.name.as_str(), v.main_skill.as_deref(), v.measured.level), ("Stampede Đấu Sĩ", Some("Stampede"), Some(80)));
        assert!(pobimport::status(&a).is_none() && pobimport::status(&b).is_some());
        assert_eq!(plan::list_builds(&root).unwrap().len(), 2);
        assert!(create(&root, "  ", None, false, &xml, &preview()).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn folder_names_are_plain() {
        assert_eq!(slug("Stampede / Master at Arms"), "stampede-master-at-arms");
        assert_eq!(slug("../.."), "build");
        assert_eq!(slug("鬼"), "build");
    }

    /// pob2 thật: `POB2_NEW=<link hoặc mã> cargo test live_new -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_new() {
        let p = read_blocking(&std::env::var("POB2_NEW").unwrap()).unwrap();
        println!("{p:#?}");
        let other = p.skills.iter().find(|s| s.name == "Stampede").or(p.skills.get(1)).unwrap().group;
        let q = main_blocking(&std::env::temp_dir(), other).unwrap();
        println!("{} → {}: DPS {} → {}", p.main_group, q.main_group, p.dps, q.dps);
        assert_eq!(q.main_group, other);
    }
}
