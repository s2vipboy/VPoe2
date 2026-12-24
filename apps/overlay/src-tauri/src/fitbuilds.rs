// SPDX-License-Identifier: GPL-3.0-or-later
//! "Món này dùng cho build nào?": so một món với các build đã lưu bằng `pob2 what-if equip` (target `fit<i>`).

use crate::check::{self, SlotResult};
use crate::plan::{list_builds, BuildSummary};
use crate::pob2svc;
use pob2_client::Pob2;
use serde::Serialize;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const MAX_BUILDS: usize = 4;
const MAX_SHOWN: usize = 3;
const CACHE_CAP: usize = 16;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BuildFit {
    pub dir: String,
    pub name: String,
    pub ascendancy: Option<String>,
    pub main_skill: Option<String>,
    pub best_slot: Option<String>,
    pub dps_pct: f64,
    pub ehp_pct: f64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FitResult {
    pub builds: Vec<BuildFit>,
    /// Số build vượt giới hạn nên bị bỏ.
    pub skipped: usize,
}

/// Cache kết quả theo (hash món + danh sách build/mtime); ≤ CACHE_CAP mục.
static CACHE: Mutex<Vec<(String, FitResult)>> = Mutex::new(Vec::new());

fn pct_of(before: f64, after: f64) -> f64 {
    if before > 0.0 {
        (after / before - 1.0) * 100.0
    } else {
        0.0
    }
}

fn slot_scores(s: &SlotResult) -> (f64, f64) {
    (pct_of(s.dps_before, s.dps_after), pct_of(s.ehp_before, s.ehp_after))
}

/// Xếp hạng: lỗi xuống cuối, còn lại theo điểm giảm dần; tối đa 3 build không lỗi.
pub fn rank(results: Vec<(BuildSummary, Result<Vec<SlotResult>, String>)>) -> Vec<BuildFit> {
    let mut ok: Vec<(f64, BuildFit)> = Vec::new();
    let mut bad: Vec<BuildFit> = Vec::new();
    for (b, r) in results {
        let mut fit = BuildFit {
            dir: b.dir,
            name: b.name,
            ascendancy: b.ascendancy,
            main_skill: b.main_skill,
            best_slot: None,
            dps_pct: 0.0,
            ehp_pct: 0.0,
            error: None,
        };
        match r {
            Err(e) => {
                fit.error = Some(e);
                bad.push(fit);
            }
            Ok(slots) => {
                let mut best: Option<(f64, &SlotResult, f64, f64)> = None;
                for s in &slots {
                    let (d, e) = slot_scores(s);
                    if best.as_ref().is_none_or(|b| d + e > b.0) {
                        best = Some((d + e, s, d, e));
                    }
                }
                let score = match best {
                    Some((sc, s, d, e)) => {
                        fit.best_slot = Some(s.slot.clone());
                        fit.dps_pct = d;
                        fit.ehp_pct = e;
                        sc
                    }
                    None => 0.0,
                };
                ok.push((score, fit));
            }
        }
    }
    ok.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    ok.truncate(MAX_SHOWN);
    let mut out: Vec<BuildFit> = ok.into_iter().map(|(_, f)| f).collect();
    out.extend(bad);
    out
}

fn same_dir(a: &str, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => Path::new(a) == b,
    }
}

/// Các build ứng viên (bỏ build hiện tại, tối đa 4) + số build bị bỏ vì vượt giới hạn.
pub fn select_builds(root: &Path, current: Option<&Path>) -> Result<(Vec<BuildSummary>, usize), String> {
    let mut all = list_builds(root)?;
    if let Some(c) = current {
        all.retain(|b| !same_dir(&b.dir, c));
    }
    let skipped = all.len().saturating_sub(MAX_BUILDS);
    all.truncate(MAX_BUILDS);
    Ok((all, skipped))
}

fn hash_text(text: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

fn cache_key(text: &str, builds: &[BuildSummary]) -> String {
    let mut k = format!("{:x}", hash_text(text));
    for b in builds {
        let m = check::current_xml(Path::new(&b.dir))
            .map(|(_, t)| format!("{:?}", t))
            .unwrap_or_else(|e| format!("err:{e}"));
        k.push_str(&format!("|{}@{m}", b.dir));
    }
    k
}

/// Mỗi build có danh sách hiệu ứng riêng, nên phải xác nhận ở chính build đó.
const GATED: &str = "Có hiệu ứng pob2 chưa mô phỏng. Chọn build này rồi soi một món để xác nhận.";

fn run_build(
    idx: usize,
    dir: &Path,
    slots: &[&'static str],
    tmp_s: &str,
) -> Result<Vec<SlotResult>, String> {
    let target = format!("fit{idx}");
    pob2svc::with_build(dir, &target, |pob, _| what_if_build(pob, &target, slots, tmp_s))
}

fn what_if_build(pob: &Pob2, target: &str, slots: &[&'static str], tmp_s: &str) -> Result<Vec<SlotResult>, String> {
    let mut out = Vec::new();
    for slot in slots {
        pob2svc::still_wanted()?;
        let args = ["what-if", "equip", "--target", target, "--slot", slot, "--item-file", tmp_s];
        match pob.run(&args, Duration::from_secs(60)) {
            Ok(v) => out.push(check::parse_what_if(slot, &v)),
            Err(e) if e.code() == "POE2-NO-OP" => out.push(SlotResult {
                slot: slot.to_string(),
                dps_key: String::new(),
                dps_before: 0.0,
                dps_after: 0.0,
                ehp_before: 0.0,
                ehp_after: 0.0,
                life_before: 0.0,
                life_after: 0.0,
                deltas: Vec::new(),
                warnings: Vec::new(),
            }),
            Err(pob2_client::Pob2Error::Gate { .. }) => return Err(GATED.into()),
            Err(e) => return Err(check::pob2_err(e)),
        }
    }
    Ok(out)
}

pub fn builds_that_use_blocking(
    root: &Path,
    current: Option<&Path>,
    cache_dir: &Path,
    text: &str,
) -> Result<FitResult, String> {
    let item = item_text::parse(text).map_err(|e| format!("text không phải món đồ: {e}"))?;
    let slots = item_text::slots_for(&item);
    if slots.is_empty() {
        return Err(format!("chưa hỗ trợ ô này (Item Class: {})", item.item_class));
    }
    let (builds, skipped) = select_builds(root, current)?;
    if builds.is_empty() {
        return Ok(FitResult { builds: Vec::new(), skipped });
    }
    let key = cache_key(text, &builds);
    if let Some((_, r)) = CACHE.lock().unwrap_or_else(|p| p.into_inner()).iter().find(|(k, _)| *k == key) {
        return Ok(r.clone());
    }
    // Khoá pob2 lấy theo từng build để việc kiểm đồ chen vào được.
    pob2svc::locate()?;
    let tmp = check::write_temp(cache_dir, "fit", text)?;
    let tmp_s = tmp.to_string_lossy().into_owned();
    let results: Vec<_> = builds
        .into_iter()
        .enumerate()
        .map(|(i, b)| {
            let r = run_build(i, Path::new(&b.dir), &slots, &tmp_s);
            (b, r)
        })
        .collect();
    let _ = std::fs::remove_file(&tmp);
    pob2svc::still_wanted()?;
    let res = FitResult { builds: rank(results), skipped };
    if res.builds.iter().any(|b| b.error.as_deref() == Some(GATED)) {
        return Ok(res); // xác nhận xong là phải tính lại
    }
    let mut c = CACHE.lock().unwrap_or_else(|p| p.into_inner());
    if c.len() >= CACHE_CAP {
        c.remove(0);
    }
    c.push((key, res.clone()));
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bs(name: &str) -> BuildSummary {
        BuildSummary { dir: format!("/b/{name}"), name: name.into(), class: None, ascendancy: None, main_skill: None }
    }
    fn slot(name: &str, db: f64, da: f64, eb: f64, ea: f64) -> SlotResult {
        SlotResult {
            slot: name.into(),
            dps_key: String::new(),
            dps_before: db,
            dps_after: da,
            ehp_before: eb,
            ehp_after: ea,
            life_before: 0.0,
            life_after: 0.0,
            deltas: Vec::new(),
            warnings: Vec::new(),
        }
    }

    #[test]
    fn picks_best_slot() {
        let r = rank(vec![(bs("a"), Ok(vec![slot("Ring 1", 100.0, 110.0, 100.0, 100.0), slot("Ring 2", 100.0, 130.0, 100.0, 90.0)]))]);
        assert_eq!(r[0].best_slot.as_deref(), Some("Ring 2"));
        assert!((r[0].dps_pct - 30.0).abs() < 1e-9);
        assert!((r[0].ehp_pct + 10.0).abs() < 1e-9);
    }

    #[test]
    fn zero_before_gives_zero() {
        let r = rank(vec![(bs("a"), Ok(vec![slot("Helmet", 0.0, 50.0, 0.0, 9.0)]))]);
        assert_eq!(r[0].dps_pct, 0.0);
        assert_eq!(r[0].ehp_pct, 0.0);
    }

    #[test]
    fn errors_last_and_cut_to_three() {
        let ok = |n: &str, up: f64| (bs(n), Ok(vec![slot("Helmet", 100.0, 100.0 + up, 100.0, 100.0)]));
        let r = rank(vec![
            (bs("bad"), Err("lỗi".into())),
            ok("a", 5.0),
            ok("b", 20.0),
            ok("c", 10.0),
            ok("d", -3.0),
        ]);
        let names: Vec<_> = r.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["b", "c", "a", "bad"]);
        assert_eq!(r[3].error.as_deref(), Some("lỗi"));
    }

    #[test]
    fn excludes_current_build() {
        let root = std::env::temp_dir().join(format!("fitb-{}", std::process::id()));
        for n in ["a", "b", "c", "d", "e", "f"] {
            let d = root.join(n);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("plan.json"), format!("{{\"name\":\"{n}\"}}")).unwrap();
        }
        let cur = root.join("a");
        let (b, skipped) = select_builds(&root, Some(&cur)).unwrap();
        assert_eq!(b.len(), 4);
        assert_eq!(skipped, 1);
        assert!(b.iter().all(|x| x.name != "a"));
        let (b2, s2) = select_builds(&root, None).unwrap();
        assert_eq!((b2.len(), s2), (4, 2));
        let _ = std::fs::remove_dir_all(&root);
    }
}
