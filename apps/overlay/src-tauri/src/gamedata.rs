//! Dữ liệu game từ ExileDB (spec 18): tải về máy người dùng, tự cập nhật theo patch, so khác giữa hai bản.
//! Không đưa JSON vào repo/gói app — chỉ cache trong `app_data_dir()/gamedata`.

use crate::config::{format_rfc3339, parse_rfc3339, write_atomic};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

pub const INDEX_URL: &str = "https://exiledb.com/raw/index.json";
const DATA_BASE: &str = "https://exiledb.com/raw/";
pub const REQUIRED: [&str; 6] = ["gems", "uniques", "bases", "runes", "anoints", "gem-levels"];
/// Bộ có đưa vào `changes.json` (gem-levels bỏ qua).
const DIFF_SECTIONS: [&str; 5] = ["gems", "uniques", "bases", "runes", "anoints"];
pub const CHECK_EVERY_SECS: u64 = 24 * 3600;
pub const KEEP: usize = 2;
const MAX_VALUE_CHARS: usize = 160;

// ---------- kiểu dữ liệu ----------

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct DatasetMeta {
    pub etag: Option<String>,
    pub count: u64,
    pub url: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Manifest {
    pub patch: String,
    pub build: String,
    pub fetched_at: String,
    pub datasets: BTreeMap<String, DatasetMeta>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct State {
    pub last_check_at: Option<String>,
    pub current_build: Option<String>,
    pub auto_check: bool,
    pub changes_seen: bool,
    pub last_error: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        State { last_check_at: None, current_build: None, auto_check: true, changes_seen: false, last_error: None }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct FieldChange {
    pub field: String,
    pub before: String,
    pub after: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Changed {
    pub name: String,
    pub page: Option<String>,
    pub fields: Vec<FieldChange>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<Changed>,
}

impl Section {
    fn total(&self) -> usize {
        self.added.len() + self.removed.len() + self.changed.len()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Ver {
    pub patch: String,
    pub build: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Changes {
    pub from: Ver,
    pub to: Ver,
    pub at: String,
    pub sections: BTreeMap<String, Section>,
    /// Đối chiếu với pob2 — chưa làm, để trống.
    pub verify: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct CheckOutcome {
    pub requests: u32,
    pub updated: bool,
    pub changed_count: usize,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct DatasetCount {
    pub name: String,
    pub count: u64,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GamedataStatus {
    pub patch: Option<String>,
    pub build: Option<String>,
    pub fetched_at: Option<String>,
    pub last_check_at: Option<String>,
    pub auto_check: bool,
    pub datasets: Vec<DatasetCount>,
    pub has_changes: bool,
    pub changes_seen: bool,
    pub last_error: Option<String>,
    /// Dòng lệch giữa ExileDB và PoB2 (rỗng = khớp hoặc chưa đối chiếu).
    pub verify: Vec<String>,
    pub verified_at: Option<String>,
    pub engine_note: Option<String>,
    pub pob_version: Option<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Touched {
    pub section: String,
    pub name: String,
    pub page: Option<String>,
    /// "changed" hoặc "removed".
    pub status: String,
    pub fields: Vec<FieldChange>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ChangesView {
    #[serde(flatten)]
    pub changes: Changes,
    pub touched: Vec<Touched>,
}

#[derive(Default, Debug)]
pub struct BuildRefs {
    pub gems: HashSet<String>,
    pub uniques: HashSet<String>,
}

// ---------- HTTP ----------

pub struct HttpResp {
    pub status: u16,
    pub etag: Option<String>,
    pub body: Option<String>,
}

pub trait Http {
    fn get(&self, url: &str, etag: Option<&str>) -> Result<HttpResp, String>;
}

/// Bản thật: ureq, timeout 60 s, cách nhau ≥ 1 s giữa các GET.
pub struct RealHttp {
    agent: ureq::Agent,
    gap: crate::trade::Gap,
}

impl RealHttp {
    pub fn new() -> Result<Self, String> {
        let agent = crate::trade::agent_with_timeout(std::time::Duration::from_secs(60))?;
        Ok(RealHttp { agent, gap: crate::trade::Gap::new(std::time::Duration::from_secs(1)) })
    }
}

impl Http for RealHttp {
    fn get(&self, url: &str, etag: Option<&str>) -> Result<HttpResp, String> {
        self.gap.wait();
        let mut req = self.agent.get(url);
        if let Some(e) = etag {
            req = req.set("If-None-Match", e);
        }
        match req.call() {
            Ok(r) => {
                let status = r.status();
                let et = r.header("ETag").map(str::to_owned);
                if status == 304 {
                    return Ok(HttpResp { status, etag: et, body: None });
                }
                let mut body = String::new();
                std::io::Read::read_to_string(&mut std::io::Read::take(r.into_reader(), 64 << 20), &mut body)
                    .map_err(|e| format!("đọc {url}: {e}"))?;
                Ok(HttpResp { status, etag: et, body: Some(body) })
            }
            Err(ureq::Error::Status(304, r)) => Ok(HttpResp { status: 304, etag: r.header("ETag").map(str::to_owned), body: None }),
            Err(ureq::Error::Status(code, _)) => Err(format!("{url}: HTTP {code}")),
            Err(e) => Err(format!("{url}: {e}")),
        }
    }
}

// ---------- file ----------

/// Khoá đọc-sửa-ghi `state.json` (lượt kiểm chạy lâu song song với `mark_seen`/`set_auto`).
static STATE_WRITE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_state() -> std::sync::MutexGuard<'static, ()> {
    STATE_WRITE.lock().unwrap_or_else(|p| p.into_inner())
}

/// Lưu kết quả lượt kiểm, giữ các trường người dùng có thể đã đổi trong lúc kiểm.
fn save_after_check(root: &Path, st: &mut State, updated: bool) -> Result<(), String> {
    let _lock = lock_state();
    let cur = load_state(root);
    st.auto_check = cur.auto_check;
    if !updated {
        st.changes_seen = cur.changes_seen;
    }
    save_state(root, st)
}

pub fn load_state(root: &Path) -> State {
    std::fs::read_to_string(root.join("state.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_state(root: &Path, st: &State) -> Result<(), String> {
    write_atomic(&root.join("state.json"), &serde_json::to_string_pretty(st).map_err(|e| e.to_string())?)
}

pub fn load_manifest(root: &Path, build: &str) -> Option<Manifest> {
    std::fs::read_to_string(root.join(build).join("manifest.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
}

fn read_json(path: &Path) -> Option<Value> {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok())
}

fn safe_name(s: &str) -> bool {
    !s.is_empty() && s != "." && s != ".." && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

// ---------- diff ----------

fn records(v: &Value) -> &[Value] {
    v.get("records").and_then(Value::as_array).or_else(|| v.as_array()).map(Vec::as_slice).unwrap_or(&[])
}

fn str_of(r: &Value, k: &str) -> String {
    r.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn rec_key(section: &str, r: &Value) -> String {
    match section {
        "bases" => format!("{} | {}", str_of(r, "name"), str_of(r, "itemClass")),
        "gem-levels" => str_of(r, "skill"),
        _ => str_of(r, "name"),
    }
}

/// Khoá → bản ghi; trùng khoá thì thêm " #2", " #3"…
fn keyed<'a>(v: &'a Value, section: &str) -> BTreeMap<String, &'a Value> {
    let mut out = BTreeMap::new();
    for r in records(v) {
        let key = rec_key(section, r);
        let mut k = key.clone();
        let mut n = 2;
        while out.contains_key(&k) {
            k = format!("{key} #{n}");
            n += 1;
        }
        out.insert(k, r);
    }
    out
}

fn trunc(s: String) -> String {
    if s.chars().count() > MAX_VALUE_CHARS {
        let mut t: String = s.chars().take(MAX_VALUE_CHARS).collect();
        t.push('…');
        t
    } else {
        s
    }
}

fn vs(v: &Value, sep: &str) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(|x| vs(x, sep)).collect::<Vec<_>>().join(sep),
        other => other.to_string(),
    }
}

fn gem_level_fields(out: &mut Vec<(String, String)>, label: &str, lv: Option<&Value>) {
    let g = |k: &str, sep: &str| lv.and_then(|l| l.get(k)).map(|v| vs(v, sep)).unwrap_or_default();
    out.push((format!("requiredLevel {label}"), g("requiredLevel", ", ")));
    out.push((format!("cost {label}"), g("cost", ", ")));
    out.push((format!("lines {label}"), g("lines", " / ")));
}

fn fields_of(section: &str, r: &Value) -> Vec<(String, String)> {
    let g = |k: &str, sep: &str| r.get(k).map(|v| vs(v, sep)).unwrap_or_default();
    let mut out: Vec<(String, String)> = Vec::new();
    match section {
        "gems" => {
            out.push(("kind".into(), g("kind", ", ")));
            out.push(("tags".into(), g("tags", ", ")));
            let levels: &[Value] = r.get("levels").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
            let lvl = |l: &Value| l.get("level").and_then(Value::as_i64);
            let l1 = levels.iter().find(|l| lvl(l) == Some(1));
            let top = levels.iter().find(|l| lvl(l) == Some(20)).or_else(|| levels.iter().max_by_key(|l| lvl(l).unwrap_or(0)));
            gem_level_fields(&mut out, "lv1", l1);
            gem_level_fields(&mut out, "lv20", top);
        }
        "uniques" => {
            out.push(("base".into(), g("base", ", ")));
            out.push(("level".into(), g("level", ", ")));
            out.push(("implicits".into(), g("implicits", " / ")));
            out.push(("explicits".into(), g("explicits", " / ")));
            out.push(("legacy".into(), g("legacy", ", ")));
        }
        "bases" => {
            out.push(("level".into(), g("level", ", ")));
            out.push(("requires".into(), g("requires", ", ")));
            out.push(("implicits".into(), g("implicits", " / ")));
        }
        "runes" => {
            let effects = r
                .get("effects")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|e| format!("{}: {}", str_of(e, "slot"), e.get("lines").map(|l| vs(l, " / ")).unwrap_or_default()))
                        .collect::<Vec<_>>()
                        .join(" | ")
                })
                .unwrap_or_default();
            out.push(("effects".into(), effects));
        }
        "anoints" => out.push(("emotions".into(), g("emotions", ", "))),
        _ => {}
    }
    out.into_iter().map(|(k, v)| (k, trunc(v))).collect()
}

/// So hai bản của một bộ (object `{records:[…]}` hoặc mảng thẳng). Thuần.
pub fn diff(old: &Value, new: &Value, section: &str) -> Section {
    let (o, n) = (keyed(old, section), keyed(new, section));
    let mut s = Section::default();
    for (k, nr) in &n {
        match o.get(k) {
            None => s.added.push(k.clone()),
            Some(or) => {
                let fields: Vec<FieldChange> = fields_of(section, or)
                    .into_iter()
                    .zip(fields_of(section, nr))
                    .filter(|(a, b)| a.1 != b.1)
                    .map(|(a, b)| FieldChange { field: a.0, before: a.1, after: b.1 })
                    .collect();
                if !fields.is_empty() {
                    s.changed.push(Changed { name: k.clone(), page: nr.get("page").and_then(Value::as_str).map(str::to_owned), fields });
                }
            }
        }
    }
    for k in o.keys() {
        if !n.contains_key(k) {
            s.removed.push(k.clone());
        }
    }
    s
}

// ---------- gắn với build đang chơi ----------

fn collect_strings(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::String(s) if !s.trim().is_empty() => {
            out.insert(s.trim().to_string());
        }
        Value::Array(a) => a.iter().for_each(|x| collect_strings(x, out)),
        _ => {}
    }
}

pub fn build_refs(plan: &Value) -> BuildRefs {
    let mut refs = BuildRefs::default();
    if let Some(m) = plan.get("mainSkill") {
        collect_strings(m, &mut refs.gems);
    }
    if let Some(g) = plan.get("gems") {
        collect_strings(g, &mut refs.gems);
    }
    if let Some(xml) = plan.get("pobXml").and_then(Value::as_str) {
        let mut lines = xml.lines();
        while let Some(l) = lines.next() {
            if l.trim().eq_ignore_ascii_case("Rarity: UNIQUE") {
                if let Some(name) = lines.next() {
                    let name = name.trim();
                    if !name.is_empty() {
                        refs.uniques.insert(name.to_string());
                    }
                }
            }
        }
    }
    refs
}

/// Mục đổi/bị bỏ có trong build (gem trước, unique sau).
pub fn touches_build(ch: &Changes, refs: &BuildRefs) -> Vec<Touched> {
    let mut out = Vec::new();
    for (section, set) in [("gems", &refs.gems), ("uniques", &refs.uniques)] {
        let Some(sec) = ch.sections.get(section) else { continue };
        for c in &sec.changed {
            if set.contains(&c.name) {
                out.push(Touched { section: section.into(), name: c.name.clone(), page: c.page.clone(), status: "changed".into(), fields: c.fields.clone() });
            }
        }
        for name in &sec.removed {
            if set.contains(name) {
                out.push(Touched { section: section.into(), name: name.clone(), page: None, status: "removed".into(), fields: Vec::new() });
            }
        }
    }
    out
}

// ---------- kiểm / tải ----------

/// `before`: số dòng của bản đang dùng. Bản mới rỗng hay hụt quá nửa là file tải dở, không nhận.
fn parse_dataset(name: &str, body: &str, before: usize) -> Result<Value, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("{name}: JSON hỏng: {e}"))?;
    let n = v.get("records").and_then(Value::as_array).ok_or_else(|| format!("{name}: thiếu records"))?.len();
    if n == 0 || n * 2 < before {
        return Err(format!("{name}: chỉ có {n} dòng, bản đang dùng có {before}. Giữ bản cũ."));
    }
    Ok(v)
}

fn download_all(
    http: &impl Http,
    root: &Path,
    part: &Path,
    cur: Option<&(String, Manifest)>,
    counts: &BTreeMap<String, u64>,
    requests: &mut u32,
) -> Result<BTreeMap<String, DatasetMeta>, String> {
    let mut metas = BTreeMap::new();
    for name in REQUIRED {
        let url = format!("{DATA_BASE}{name}.json");
        let old_meta = cur.and_then(|(_, m)| m.datasets.get(name));
        let old_file = cur.map(|(b, _)| root.join(b).join(format!("{name}.json"))).filter(|p| p.exists());
        // Chỉ gửi etag khi còn file cũ để chép lại.
        let etag = old_meta.and_then(|m| m.etag.as_deref()).filter(|_| old_file.is_some());
        *requests += 1;
        let r = http.get(&url, etag)?;
        let dest = part.join(format!("{name}.json"));
        let unchanged = r.status == 304 || (etag.is_some() && r.etag.as_deref() == etag);
        let count = counts.get(name).copied().unwrap_or(0);
        if unchanged {
            let src = old_file.ok_or_else(|| format!("{name}: 304 nhưng không còn file cũ"))?;
            std::fs::copy(src, &dest).map_err(|e| format!("{name}: chép file cũ: {e}"))?;
            metas.insert(name.to_string(), DatasetMeta { etag: etag.map(str::to_owned), count, url });
        } else if r.status == 200 {
            let body = r.body.ok_or_else(|| format!("{name}: rỗng"))?;
            let before = old_file.as_deref().and_then(read_json).map_or(0, |v| records(&v).len());
            parse_dataset(name, &body, before)?;
            write_atomic(&dest, &body)?;
            metas.insert(name.to_string(), DatasetMeta { etag: r.etag, count, url });
        } else {
            return Err(format!("{name}: HTTP {}", r.status));
        }
    }
    Ok(metas)
}

fn run_check(root: &Path, http: &impl Http, now: u64, st: &mut State, requests: &mut u32) -> Result<(bool, usize), String> {
    *requests += 1;
    let r = http.get(INDEX_URL, None)?;
    if r.status != 200 {
        return Err(format!("index: HTTP {}", r.status));
    }
    let idx: Value = serde_json::from_str(r.body.as_deref().unwrap_or("")).map_err(|e| format!("index JSON hỏng: {e}"))?;
    let build = idx.get("build").and_then(Value::as_str).unwrap_or("").to_string();
    if !safe_name(&build) {
        return Err("index: build không hợp lệ".into());
    }
    let patch = str_of(&idx, "patch");
    let mut counts = BTreeMap::new();
    for name in REQUIRED {
        let c = idx
            .get("datasets")
            .and_then(Value::as_array)
            .and_then(|a| a.iter().find(|d| d.get("name").and_then(Value::as_str) == Some(name)))
            .and_then(|d| d.get("count").and_then(Value::as_u64))
            .ok_or_else(|| format!("index thiếu bộ {name}"))?;
        counts.insert(name.to_string(), c);
    }
    let cur = st
        .current_build
        .clone()
        .and_then(|b| load_manifest(root, &b).map(|m| (b, m)));
    let need = match &cur {
        None => true,
        Some((_, m)) => m.build != build || REQUIRED.iter().any(|n| m.datasets.get(*n).map(|d| d.count) != counts.get(*n).copied()),
    };
    if !need {
        return Ok((false, 0));
    }

    let part = root.join(format!("{build}.part"));
    if part.exists() {
        let _ = std::fs::remove_dir_all(&part);
    }
    std::fs::create_dir_all(&part).map_err(|e| e.to_string())?;
    let built = (|| -> Result<(BTreeMap<String, DatasetMeta>, Option<Changes>), String> {
        let metas = download_all(http, root, &part, cur.as_ref(), &counts, requests)?;
        let mut changes = None;
        if let Some((cb, cm)) = &cur {
            let mut ch = Changes {
                from: Ver { patch: cm.patch.clone(), build: cm.build.clone() },
                to: Ver { patch: patch.clone(), build: build.clone() },
                at: format_rfc3339(now),
                ..Default::default()
            };
            for sec in DIFF_SECTIONS {
                let (Some(o), Some(n)) = (read_json(&root.join(cb).join(format!("{sec}.json"))), read_json(&part.join(format!("{sec}.json")))) else {
                    continue;
                };
                let s = diff(&o, &n, sec);
                if s.total() > 0 {
                    ch.sections.insert(sec.to_string(), s);
                }
            }
            if !ch.sections.is_empty() {
                write_atomic(&part.join("changes.json"), &serde_json::to_string_pretty(&ch).map_err(|e| e.to_string())?)?;
                changes = Some(ch);
            }
        }
        let manifest = Manifest { patch: patch.clone(), build: build.clone(), fetched_at: format_rfc3339(now), datasets: metas.clone() };
        write_atomic(&part.join("manifest.json"), &serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?)?;
        Ok((metas, changes))
    })();
    let (_, changes) = match built {
        Ok(x) => x,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&part);
            return Err(e);
        }
    };
    let fin = root.join(&build);
    if fin.exists() {
        std::fs::remove_dir_all(&fin).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&part, &fin).map_err(|e| e.to_string())?;
    st.current_build = Some(build);
    let n = changes.as_ref().map(|c| c.sections.values().map(Section::total).sum()).unwrap_or(0);
    if changes.is_some() {
        st.changes_seen = false;
    }
    cleanup(root, KEEP);
    Ok((true, n))
}

/// Giữ `keep` thư mục build mới nhất (theo fetchedAt); xoá `.part`. Chỉ đụng thư mục con có manifest.json hoặc đuôi `.part`.
pub fn cleanup(root: &Path, keep: usize) {
    let Ok(rd) = std::fs::read_dir(root) else { return };
    let mut builds: Vec<(String, std::path::PathBuf)> = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if name.ends_with(".part") {
            let _ = std::fs::remove_dir_all(&p);
        } else if let Some(m) = std::fs::read_to_string(p.join("manifest.json")).ok().and_then(|t| serde_json::from_str::<Manifest>(&t).ok()) {
            builds.push((m.fetched_at, p));
        }
    }
    builds.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, p) in builds.into_iter().skip(keep) {
        let _ = std::fs::remove_dir_all(p);
    }
}

/// Kiểm và cập nhật. `force=false` thì tối đa 1 lần/24 h.
pub fn check_with(root: &Path, http: &impl Http, now: u64, force: bool) -> Result<CheckOutcome, String> {
    let mut st = load_state(root);
    if !force {
        if let Some(t) = st.last_check_at.as_deref().and_then(parse_rfc3339) {
            if now.saturating_sub(t) < CHECK_EVERY_SECS {
                return Ok(CheckOutcome::default());
            }
        }
    }
    let mut requests = 0;
    let res = run_check(root, http, now, &mut st, &mut requests);
    match res {
        Ok((updated, changed_count)) => {
            if updated {
                // File bộ dữ liệu có thể đã thay trong cùng thư mục build (count đổi, build giữ nguyên) → bỏ chỉ mục cũ.
                cache().lock().unwrap_or_else(|e| e.into_inner()).clear();
            }
            st.last_check_at = Some(format_rfc3339(now));
            st.last_error = None;
            save_after_check(root, &mut st, updated)?;
            Ok(CheckOutcome { requests, updated, changed_count })
        }
        Err(e) => {
            // Không cập nhật last_check_at: lần mở app sau thử lại.
            st.last_error = Some(e.clone());
            let _ = save_after_check(root, &mut st, false);
            Err(e)
        }
    }
}

/// Một lần kiểm tại một thời điểm do `GAMEDATA_BUSY` (lib.rs) bảo đảm.
pub fn check_blocking(root: &Path, force: bool) -> Result<CheckOutcome, String> {
    let http = RealHttp::new()?;
    check_with(root, &http, crate::trade::now_secs(), force)
}

// ---------- đọc ----------

pub fn status(root: &Path) -> GamedataStatus {
    let st = load_state(root);
    let m = st.current_build.as_deref().and_then(|b| load_manifest(root, b));
    let has_changes = st.current_build.as_deref().map(|b| root.join(b).join("changes.json").exists()).unwrap_or(false);
    let vf = st.current_build.as_deref().and_then(|b| read_json(&root.join(b).join("verify.json")));
    let verify: Vec<String> = vf
        .as_ref()
        .and_then(|v| v.get("lines"))
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let verified_at = vf.as_ref().and_then(|v| v.get("at")).and_then(Value::as_str).map(String::from);
    let info = cached_engine_info();
    let engine_note = m.as_ref().and_then(|m| engine_note(&m.patch, info.tree.as_deref()));
    GamedataStatus {
        verify,
        verified_at,
        engine_note,
        pob_version: info.pob_version,
        patch: m.as_ref().map(|m| m.patch.clone()),
        build: m.as_ref().map(|m| m.build.clone()),
        fetched_at: m.as_ref().map(|m| m.fetched_at.clone()),
        last_check_at: st.last_check_at.clone(),
        auto_check: st.auto_check,
        datasets: m
            .map(|m| m.datasets.iter().map(|(k, v)| DatasetCount { name: k.clone(), count: v.count }).collect())
            .unwrap_or_default(),
        has_changes,
        changes_seen: st.changes_seen,
        last_error: st.last_error,
    }
}

pub fn load_changes(root: &Path) -> Option<Changes> {
    let b = load_state(root).current_build?;
    let t = std::fs::read_to_string(root.join(b).join("changes.json")).ok()?;
    serde_json::from_str(&t).ok()
}

pub fn mark_seen(root: &Path) -> Result<(), String> {
    let _lock = lock_state();
    let mut st = load_state(root);
    st.changes_seen = true;
    save_state(root, &st)
}

pub fn set_auto(root: &Path, on: bool) -> Result<(), String> {
    let _lock = lock_state();
    let mut st = load_state(root);
    st.auto_check = on;
    save_state(root, &st)
}

type Index = Arc<HashMap<String, Value>>;
type Cache = Mutex<HashMap<(String, String), Index>>;

fn cache() -> &'static Cache {
    static C: OnceLock<Cache> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

fn dataset_for(kind: &str) -> Option<&'static str> {
    Some(match kind.trim().to_ascii_lowercase().as_str() {
        "gem" | "gems" => "gems",
        "unique" | "uniques" => "uniques",
        "base" | "bases" => "bases",
        "rune" | "runes" => "runes",
        "anoint" | "anoints" => "anoints",
        "gem-level" | "gem-levels" => "gem-levels",
        _ => return None,
    })
}

/// Tra một bản ghi (không phân biệt hoa/thường) từ bản đang dùng; cache theo build.
pub fn lookup(root: &Path, state: &State, kind: &str, name: &str) -> Option<Value> {
    let ds = dataset_for(kind)?;
    let build = state.current_build.clone()?;
    let idx = {
        let mut c = cache().lock().unwrap_or_else(|e| e.into_inner());
        c.retain(|(b, _), _| *b == build);
        match c.get(&(build.clone(), ds.to_string())) {
            Some(i) => i.clone(),
            None => {
                let v = read_json(&root.join(&build).join(format!("{ds}.json")))?;
                let mut map = HashMap::new();
                for (k, r) in keyed(&v, ds) {
                    if ds == "bases" {
                        map.entry(str_of(r, "name").to_lowercase()).or_insert_with(|| r.clone());
                    }
                    map.insert(k.to_lowercase(), r.clone());
                }
                let i = Arc::new(map);
                c.insert((build.clone(), ds.to_string()), i.clone());
                i
            }
        }
    };
    idx.get(&name.trim().to_lowercase()).cloned()
}

// ---------- đối chiếu với engine PoB2 (spec 18 phần 2) ----------

#[derive(Debug, Default, Clone, PartialEq)]
pub struct EngineInfo {
    pub pob_version: Option<String>,
    /// Cây mới nhất của engine, dạng "1.0".
    pub tree: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Lvl {
    pub required: u32,
    pub cost: Vec<(String, u32)>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct PobGem {
    pub lv1: Option<Lvl>,
    pub lv20: Option<Lvl>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GemAt {
    pub name: String,
    pub max_level: Option<u32>,
    pub cost: Option<String>,
    pub page: Option<String>,
}

/// `%LOCALAPPDATA%\pob4agents2\engine\PoE2`, nếu có.
pub fn default_engine_dir() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("pob4agents2").join("engine").join("PoE2");
    p.is_dir().then_some(p)
}

fn quoted(s: &str) -> Vec<String> {
    s.split('"').enumerate().filter(|(i, _)| i % 2 == 1).map(|(_, x)| x.to_string()).collect()
}

pub fn parse_manifest_version(xml: &str) -> Option<String> {
    let i = xml.find("<Version number=\"")? + "<Version number=\"".len();
    let r = &xml[i..];
    Some(r[..r.find('"')?].to_string()).filter(|s| !s.is_empty())
}

/// `treeVersionList = { "0_1", ..., "1_0" }` → phần tử cuối, "1_0" → "1.0".
pub fn parse_tree_version(lua: &str) -> Option<String> {
    let line = lua.lines().find(|l| l.trim_start().starts_with("treeVersionList"))?;
    quoted(line).last().map(|s| s.replace('_', "."))
}

pub fn engine_info(engine_dir: &Path) -> EngineInfo {
    let rd = |f: &str| std::fs::read_to_string(engine_dir.join(f)).ok();
    EngineInfo {
        pob_version: rd("manifest.xml").and_then(|t| parse_manifest_version(&t)),
        tree: rd("GameVersions.lua").and_then(|t| parse_tree_version(&t)),
    }
}

/// `engine_info` của engine mặc định, nhớ theo mtime của manifest.xml (đổi mới đọc lại).
fn cached_engine_info() -> EngineInfo {
    static C: Mutex<Option<(PathBuf, Option<std::time::SystemTime>, EngineInfo)>> = Mutex::new(None);
    let Some(dir) = default_engine_dir() else { return EngineInfo::default() };
    let mtime = std::fs::metadata(dir.join("manifest.xml")).and_then(|m| m.modified()).ok();
    let mut c = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((d, t, info)) = c.as_ref() {
        if *d == dir && *t == mtime {
            return info.clone();
        }
    }
    let info = engine_info(&dir);
    *c = Some((dir, mtime, info.clone()));
    info
}

fn major_minor(s: &str) -> Option<(u32, u32)> {
    let mut it = s.trim().split('.');
    let num = |p: Option<&str>| -> Option<u32> {
        let d: String = p?.chars().take_while(char::is_ascii_digit).collect();
        d.parse().ok()
    };
    Some((num(it.next())?, num(it.next())?))
}

/// ExileDB mới hơn cây của engine (so major.minor) → lời nhắc; bằng/cũ hơn → None.
pub fn engine_note(exiledb_patch: &str, tree: Option<&str>) -> Option<String> {
    let tree = tree?;
    if major_minor(exiledb_patch)? > major_minor(tree)? {
        Some(format!("Engine PoB2 (cây {tree}) có thể chưa có patch {exiledb_patch}. Bấm Cập nhật tất cả."))
    } else {
        None
    }
}

/// Giá trị chuỗi của `key = "..."` ở mức thụt 2 tab (không lấy bảng lồng bên trong).
fn lua_field(line: &str, key: &str) -> Option<String> {
    if !line.starts_with("\t\t") || line.starts_with("\t\t\t") {
        return None;
    }
    let r = line.trim().strip_prefix(key)?.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
    Some(r[..r.find('"')?].to_string())
}

/// Gems.lua → (tên gem viết thường → grantedEffectId).
pub fn parse_gems_lua(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let (mut name, mut id): (Option<String>, Option<String>) = (None, None);
    let mut flush = |name: &mut Option<String>, id: &mut Option<String>| {
        if let (Some(n), Some(i)) = (name.take(), id.take()) {
            out.entry(n.to_lowercase()).or_insert(i);
        }
        *name = None;
        *id = None;
    };
    for l in text.lines() {
        if l.starts_with("\t[\"") {
            flush(&mut name, &mut id);
        } else if let Some(n) = lua_field(l, "name") {
            name = Some(n);
        } else if let Some(i) = lua_field(l, "grantedEffectId") {
            id = Some(i);
        }
    }
    flush(&mut name, &mut id);
    out
}

fn lua_num(s: &str, key: &str) -> Option<u32> {
    let r = s[s.find(key)? + key.len()..].trim_start().strip_prefix('=')?.trim_start();
    let d: String = r.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    d.parse::<f64>().ok().map(|f| f.round() as u32)
}

fn parse_lua_cost(line: &str) -> Vec<(String, u32)> {
    let Some(i) = line.find("cost = {") else { return Vec::new() };
    let r = &line[i + "cost = {".len()..];
    let r = &r[..r.find('}').unwrap_or(r.len())];
    let mut v: Vec<(String, u32)> = r
        .split(',')
        .filter_map(|p| {
            let (k, n) = p.split_once('=')?;
            let (k, n) = (k.trim(), n.trim().parse::<f64>().ok()?.round() as u32);
            // PoB2 ghi cost theo phút ("ManaPerMinute = 438"), ExileDB theo giây ("7 Mana per second").
            Some(match k.strip_suffix("PerMinute") {
                Some(base) => (format!("{base} per second"), (f64::from(n) / 60.0).round() as u32),
                None => (k.to_string(), n),
            })
        })
        .collect();
    v.sort();
    v
}

/// Quét một file Data/Skills/*.lua: lv1 và lv20 của các skill trong `wanted`.
pub fn parse_skill_levels(text: &str, wanted: &HashSet<String>) -> HashMap<String, PobGem> {
    let mut out: HashMap<String, PobGem> = HashMap::new();
    let mut cur: Option<String> = None;
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("skills[\"") {
            cur = rest.find('"').map(|e| rest[..e].to_string()).filter(|id| wanted.contains(id));
            continue;
        }
        let Some(id) = &cur else { continue };
        let t = l.trim_start();
        if !t.starts_with('[') || !t.contains("levelRequirement") {
            continue;
        }
        let Some(n) = t[1..].find(']').and_then(|e| t[1..1 + e].trim().parse::<u32>().ok()) else { continue };
        if n != 1 && n != 20 {
            continue;
        }
        let lv = Lvl { required: lua_num(t, "levelRequirement").unwrap_or(0).max(1), cost: parse_lua_cost(t) };
        let g = out.entry(id.clone()).or_default();
        if n == 1 {
            g.lv1 = Some(lv);
        } else {
            g.lv20 = Some(lv);
        }
    }
    out
}

/// lv1/lv20 trong engine cho các gem theo tên (khoá kết quả = tên đã cho). Gem không thấy → không có khoá.
pub fn pob_gem_levels(engine_dir: &Path, names: &[String]) -> HashMap<String, PobGem> {
    let mut out = HashMap::new();
    let Ok(gems) = std::fs::read_to_string(engine_dir.join("Data").join("Gems.lua")) else { return out };
    let by_name = parse_gems_lua(&gems);
    let mut wanted: HashSet<String> = HashSet::new();
    for n in names {
        if let Some(id) = by_name.get(&n.trim().to_lowercase()) {
            wanted.insert(id.clone());
        }
    }
    if wanted.is_empty() {
        return out;
    }
    let mut found: HashMap<String, PobGem> = HashMap::new();
    if let Ok(rd) = std::fs::read_dir(engine_dir.join("Data").join("Skills")) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("lua") {
                continue;
            }
            if let Ok(t) = std::fs::read_to_string(&p) {
                found.extend(parse_skill_levels(&t, &wanted));
            }
        }
    }
    for n in names {
        if let Some(g) = by_name.get(&n.trim().to_lowercase()).and_then(|id| found.get(id)) {
            out.insert(n.clone(), g.clone());
        }
    }
    out
}

fn cost_of(v: Option<&Value>) -> Vec<(String, u32)> {
    let mut out: Vec<(String, u32)> = match v {
        Some(Value::String(s)) => s
            .split(',')
            .filter_map(|p| {
                let mut it = p.split_whitespace();
                let n = it.next()?.parse::<f64>().ok()?.round() as u32;
                let k = it.collect::<Vec<_>>().join(" ");
                (!k.is_empty()).then_some((k, n))
            })
            .collect(),
        Some(Value::Number(n)) => n.as_f64().map(|f| vec![("Mana".to_string(), f.round() as u32)]).unwrap_or_default(),
        _ => Vec::new(),
    };
    out.sort();
    out
}

fn fmt_cost(c: &[(String, u32)]) -> String {
    if c.is_empty() {
        "(không)".into()
    } else {
        c.iter().map(|(k, n)| format!("{n} {k}")).collect::<Vec<_>>().join(", ")
    }
}

fn level_entry(levels: &Value, lvl: u64) -> Option<&Value> {
    levels.as_array()?.iter().find(|l| l.get("level").and_then(Value::as_u64) == Some(lvl))
}

fn compare_gem(name: &str, exile_levels: &Value, pob: &PobGem, out: &mut Vec<String>) {
    for (lvl, p) in [(1u64, &pob.lv1), (20u64, &pob.lv20)] {
        let (Some(e), Some(p)) = (level_entry(exile_levels, lvl), p) else { continue };
        let req = e.get("requiredLevel").and_then(Value::as_u64).unwrap_or(0) as u32;
        if req != p.required {
            out.push(format!("{name} lv{lvl}: requiredLevel ExileDB {req} ≠ PoB2 {}", p.required));
        }
        let ec = cost_of(e.get("cost"));
        if ec != p.cost {
            out.push(format!("{name} lv{lvl}: cost ExileDB {} ≠ PoB2 {}", fmt_cost(&ec), fmt_cost(&p.cost)));
        }
    }
}

/// Số emotion của ExileDB → `short` của anoints.json. SUY RA bằng cách bỏ phiếu theo vị trí trên các anoint
/// có đúng một bản ghi ở mỗi bên (ExileDB không công bố ánh xạ). Chỉ dùng nếu ≥ 95 % phiếu nhất quán.
fn derive_emotion_map(ex: &BTreeMap<String, Vec<Vec<i64>>>, app: &BTreeMap<String, Vec<Vec<String>>>) -> Option<HashMap<i64, String>> {
    let mut votes: HashMap<i64, HashMap<String, u32>> = HashMap::new();
    let mut total = 0u32;
    for (k, e) in ex {
        let (Some(a), 1) = (app.get(k), e.len()) else { continue };
        if a.len() != 1 || a[0].len() != e[0].len() {
            continue;
        }
        for (n, s) in e[0].iter().zip(&a[0]) {
            *votes.entry(*n).or_default().entry(s.clone()).or_default() += 1;
            total += 1;
        }
    }
    if total == 0 {
        return None;
    }
    let mut agree = 0u32;
    let mut map = HashMap::new();
    for (n, v) in votes {
        let (best, c) = v.into_iter().max_by(|x, y| x.1.cmp(&y.1).then_with(|| y.0.cmp(&x.0)))?;
        agree += c;
        map.insert(n, best);
    }
    (f64::from(agree) / f64::from(total) >= 0.95).then_some(map)
}

/// Một anoint lệch giữa ExileDB và anoints.json (PoB2) của app.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnointFlag {
    pub name: String,
    /// "onlyExile" | "onlyPob" | "recipe"
    pub kind: &'static str,
    /// Công thức theo ExileDB (đã quy về tên emotion), chỉ có khi kind = "recipe".
    pub exile: Option<String>,
    /// Công thức theo PoB2, chỉ có khi kind = "recipe".
    pub pob: Option<String>,
}

impl AnointFlag {
    pub fn line(&self) -> String {
        let name = &self.name;
        match self.kind {
            "onlyExile" => format!("Anoint {name}: chỉ có ở ExileDB"),
            "onlyPob" => format!("Anoint {name}: chỉ có ở PoB2"),
            _ => format!(
                "Anoint {name}: công thức ExileDB {} ≠ PoB2 {}",
                self.exile.as_deref().unwrap_or("?"),
                self.pob.as_deref().unwrap_or("?")
            ),
        }
    }
}

/// So anoint ExileDB (`records[{name, emotions}]`) với anoints.json của app (`list[{name, recipe}]`).
/// Trả mọi dòng lệch (tên chỉ ở một bên, công thức khác).
pub fn anoint_diff(exile: &Value, app: &Value) -> Vec<String> {
    anoint_flags(exile, app).iter().map(AnointFlag::line).collect()
}

/// Như `anoint_diff` nhưng trả dạng có cấu trúc (màn Anoint gắn cờ theo tên).
pub fn anoint_flags(exile: &Value, app: &Value) -> Vec<AnointFlag> {
    let mut ex: BTreeMap<String, Vec<Vec<i64>>> = BTreeMap::new();
    let mut disp: BTreeMap<String, String> = BTreeMap::new();
    for r in records(exile) {
        let n = str_of(r, "name");
        let em: Vec<i64> = r.get("emotions").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
        disp.entry(n.to_lowercase()).or_insert_with(|| n.clone());
        ex.entry(n.to_lowercase()).or_default().push(em);
    }
    let mut ap: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
    for r in app.get("list").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
        let n = str_of(r, "name");
        let rec: Vec<String> = r.get("recipe").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        disp.entry(n.to_lowercase()).or_insert_with(|| n.clone());
        ap.entry(n.to_lowercase()).or_default().push(rec);
    }
    let map = derive_emotion_map(&ex, &ap);
    let mut out = Vec::new();
    let keys: BTreeSet<&String> = ex.keys().chain(ap.keys()).collect();
    for k in keys {
        let name = &disp[k];
        match (ex.get(k), ap.get(k)) {
            (Some(_), None) => out.push(AnointFlag { name: name.clone(), kind: "onlyExile", exile: None, pob: None }),
            (None, Some(_)) => out.push(AnointFlag { name: name.clone(), kind: "onlyPob", exile: None, pob: None }),
            (Some(e), Some(a)) => {
                let Some(map) = &map else { continue };
                let mut en: Vec<Vec<String>> = e
                    .iter()
                    .map(|r| {
                        let mut v: Vec<String> = r.iter().map(|n| map.get(n).cloned().unwrap_or_else(|| format!("#{n}"))).collect();
                        v.sort();
                        v
                    })
                    .collect();
                let mut an: Vec<Vec<String>> = a
                    .iter()
                    .map(|r| {
                        let mut v = r.clone();
                        v.sort();
                        v
                    })
                    .collect();
                en.sort();
                an.sort();
                if en != an {
                    let f = |x: &Vec<Vec<String>>| x.iter().map(|r| r.join("+")).collect::<Vec<_>>().join(" | ");
                    out.push(AnointFlag { name: name.clone(), kind: "recipe", exile: Some(f(&en)), pob: Some(f(&an)) });
                }
            }
            (None, None) => {}
        }
    }
    out
}

/// Cờ anoint của bản ExileDB đang dùng so với anoints.json gói trong app. Chưa có dữ liệu → [].
pub fn current_anoint_flags(root: &Path, state: &State) -> Vec<AnointFlag> {
    let Some(build) = state.current_build.as_deref() else { return Vec::new() };
    let Some(ex) = read_json(&root.join(build).join("anoints.json")) else { return Vec::new() };
    match serde_json::from_str::<Value>(include_str!("../../src/data/anoints.json")) {
        Ok(app) => anoint_flags(&ex, &app),
        Err(_) => Vec::new(),
    }
}

const MAX_VERIFY_GEMS: usize = 12;

/// Đối chiếu ExileDB (bản đang dùng) với engine PoB2 và anoints.json của app. Lưu `<build>/verify.json`.
pub fn verify(root: &Path, state: &State, engine_dir: Option<&Path>, refs: &BuildRefs) -> Vec<String> {
    let Some(build) = state.current_build.clone() else { return Vec::new() };
    let mut lines: Vec<String> = Vec::new();

    // (a) gem của build
    let mut names: Vec<String> = refs.gems.iter().cloned().collect();
    names.sort();
    names.truncate(MAX_VERIFY_GEMS);
    let pob = engine_dir.map(|d| pob_gem_levels(d, &names));
    if engine_dir.is_none() {
        lines.push("Không thấy engine PoB2".into());
    }
    for n in &names {
        let Some(g) = lookup(root, state, "gems", n) else {
            lines.push(format!("{n}: không có trong ExileDB"));
            continue;
        };
        let Some(pob) = &pob else { continue };
        match pob.get(n) {
            None => lines.push(format!("{n}: không có trong PoB2")),
            Some(p) => compare_gem(n, g.get("levels").unwrap_or(&Value::Null), p, &mut lines),
        }
    }

    // (b) anoint: chi tiết từng anoint đã có cờ ≠ ở màn Anoint → ở đây chỉ một dòng tóm tắt.
    let d = current_anoint_flags(root, state);
    if !d.is_empty() {
        let only_pob = d.iter().filter(|f| f.kind == "onlyPob").count();
        let only_ex = d.iter().filter(|f| f.kind == "onlyExile").count();
        let recipe = d.len() - only_pob - only_ex;
        let mut parts = Vec::new();
        for (n, what) in [(only_pob, "chỉ có ở PoB2"), (only_ex, "chỉ có ở ExileDB"), (recipe, "khác công thức")] {
            if n > 0 {
                parts.push(format!("{n} {what}"));
            }
        }
        lines.push(format!("Anoint: {} (cờ ≠ ở màn Anoint)", parts.join(", ")));
    }

    // (c) unique của build
    let mut us: Vec<&String> = refs.uniques.iter().collect();
    us.sort();
    for u in us {
        if lookup(root, state, "uniques", u).is_none() {
            lines.push(format!("Unique {u}: không có trong ExileDB"));
        }
    }

    let doc = serde_json::json!({"at": format_rfc3339(crate::trade::now_secs()), "lines": lines});
    let _ = write_atomic(&root.join(&build).join("verify.json"), serde_json::to_string_pretty(&doc).unwrap_or_default());
    lines
}

/// Với mỗi gem: level gem cao nhất có requiredLevel ≤ `char_level`, cost ở level đó, trang ExileDB.
pub fn gems_at(root: &Path, state: &State, names: &[String], char_level: u32) -> Vec<GemAt> {
    let char_level = char_level.max(1);
    names
        .iter()
        .map(|name| {
            let rec = lookup(root, state, "gems", name);
            let page = rec.as_ref().and_then(|r| r.get("page")).and_then(Value::as_str).map(String::from);
            let best = rec
                .as_ref()
                .and_then(|r| r.get("levels"))
                .and_then(Value::as_array)
                .and_then(|a| {
                    a.iter()
                        .filter(|l| l.get("requiredLevel").and_then(Value::as_u64).is_some_and(|q| q <= u64::from(char_level)))
                        .max_by_key(|l| l.get("level").and_then(Value::as_u64).unwrap_or(0))
                });
            let cost = best.map(|l| cost_of(l.get("cost"))).filter(|c| !c.is_empty()).map(|c| fmt_cost(&c));
            let max_level = best.and_then(|l| l.get("level")).and_then(Value::as_u64).map(|n| n as u32);
            GemAt { name: name.clone(), max_level, cost, page }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct Tmp(std::path::PathBuf);
    impl Tmp {
        fn new() -> Tmp {
            static N: AtomicU32 = AtomicU32::new(0);
            let p = std::env::temp_dir().join(format!("gd-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn gem(name: &str, tags: &[&str], cost20: i64) -> Value {
        json!({"name": name, "kind": "skill", "tags": tags, "page": format!("https://x/{name}"),
            "levels": [
                {"level": 1, "requiredLevel": 1, "cost": 10, "lines": ["a"]},
                {"level": 20, "requiredLevel": 50, "cost": cost20, "lines": ["b"]}]})
    }
    fn ds(recs: Vec<Value>) -> Value {
        json!({"count": recs.len(), "records": recs})
    }

    #[test]
    fn diff_gems() {
        let old = ds(vec![gem("A", &["x"], 10), gem("B", &["x"], 10), gem("C", &["x"], 10)]);
        let new = ds(vec![gem("A", &["x"], 12), gem("B", &["x", "y"], 10), gem("D", &["x"], 10)]);
        let s = diff(&old, &new, "gems");
        assert_eq!(s.added, vec!["D"]);
        assert_eq!(s.removed, vec!["C"]);
        assert_eq!(s.changed.len(), 2);
        let a = s.changed.iter().find(|c| c.name == "A").unwrap();
        assert_eq!(a.fields, vec![FieldChange { field: "cost lv20".into(), before: "10".into(), after: "12".into() }]);
        assert_eq!(a.page.as_deref(), Some("https://x/A"));
        let b = s.changed.iter().find(|c| c.name == "B").unwrap();
        assert_eq!(b.fields[0].field, "tags");
        assert_eq!(b.fields[0].after, "x, y");
    }

    #[test]
    fn diff_unique_explicits() {
        let u = |e: &str| json!({"name": "Mjolner", "base": "B", "level": 5, "implicits": [], "explicits": [e], "legacy": false});
        let s = diff(&ds(vec![u("10% fire")]), &ds(vec![u("15% fire")]), "uniques");
        assert_eq!(s.changed.len(), 1);
        assert_eq!(s.changed[0].fields[0].field, "explicits");
        assert_eq!(s.changed[0].fields[0].before, "10% fire");
    }

    #[test]
    fn diff_bases_same_name() {
        let b = |c: &str, lvl: i64| json!({"name": "Plate", "itemClass": c, "level": lvl, "requires": {"str": 5}, "implicits": []});
        let old = ds(vec![b("Body", 1), b("Shield", 1)]);
        let new = ds(vec![b("Body", 1), b("Shield", 2)]);
        let s = diff(&old, &new, "bases");
        assert!(s.added.is_empty() && s.removed.is_empty());
        assert_eq!(s.changed.len(), 1);
        assert_eq!(s.changed[0].name, "Plate | Shield");
    }

    #[test]
    fn diff_anoints_dup_name() {
        let a = |e: &str| json!({"name": "Dup", "emotions": [e]});
        let old = ds(vec![a("x"), a("y")]);
        let new = ds(vec![a("x"), a("z")]);
        let s = diff(&old, &new, "anoints");
        assert_eq!(s.changed.len(), 1);
        assert_eq!(s.changed[0].name, "Dup #2");
    }

    #[test]
    fn diff_empty_and_runes() {
        let e = diff(&json!({}), &json!({"records": []}), "gems");
        assert_eq!(e, Section::default());
        let r = |l: &str| json!({"name": "R", "effects": [{"slot": "weapon", "lines": [l]}]});
        let s = diff(&ds(vec![r("1")]), &ds(vec![r("2")]), "runes");
        assert_eq!(s.changed[0].fields[0].after, "weapon: 2");
        let long = "x".repeat(500);
        let s = diff(&ds(vec![r("1")]), &ds(vec![r(&long)]), "runes");
        assert!(s.changed[0].fields[0].after.chars().count() <= MAX_VALUE_CHARS + 1);
    }

    // ----- check_with -----

    struct Fake {
        build: String,
        data: BTreeMap<String, (String, String, u64)>, // name → (etag, body, count)
        fail: Option<String>,
        honor_304: bool,
        calls: RefCell<Vec<String>>,
    }

    fn hash(s: &str) -> String {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        s.hash(&mut h);
        format!("\"{:x}\"", h.finish())
    }

    /// `cost`: đổi giá trị này thì chỉ bộ gems đổi nội dung (và etag).
    fn fake(build: &str, cost: i64) -> Fake {
        let mut data = BTreeMap::new();
        for name in REQUIRED {
            let recs = match name {
                "gems" => vec![gem("Slash", &["a"], cost)],
                "uniques" => vec![json!({"name": "U1", "base": "B", "level": 1, "implicits": [], "explicits": ["e"], "legacy": false})],
                "gem-levels" => vec![json!({"skill": "Slash", "parts": [], "cost": []})],
                _ => vec![json!({"name": "N", "emotions": ["e"]})],
            };
            let body = ds(recs).to_string();
            data.insert(name.to_string(), (hash(&body), body, 1));
        }
        Fake { build: build.into(), data, fail: None, honor_304: false, calls: RefCell::new(Vec::new()) }
    }

    impl Http for Fake {
        fn get(&self, url: &str, etag: Option<&str>) -> Result<HttpResp, String> {
            self.calls.borrow_mut().push(url.to_string());
            if url == INDEX_URL {
                let datasets: Vec<Value> = self.data.iter().map(|(k, v)| json!({"name": k, "count": v.2})).collect();
                let body = json!({"patch": "1.0", "build": self.build, "datasets": datasets}).to_string();
                return Ok(HttpResp { status: 200, etag: None, body: Some(body) });
            }
            let name = url.trim_start_matches(DATA_BASE).trim_end_matches(".json");
            if self.fail.as_deref() == Some(name) {
                return Err("mạng lỗi".into());
            }
            let (e, body, _) = &self.data[name];
            if self.honor_304 && etag == Some(e.as_str()) {
                return Ok(HttpResp { status: 304, etag: Some(e.clone()), body: None });
            }
            Ok(HttpResp { status: 200, etag: Some(e.clone()), body: Some(body.clone()) })
        }
    }

    const T0: u64 = 1_780_000_000;

    #[test]
    fn first_download_then_same_build() {
        let t = Tmp::new();
        let f = fake("1.0.0.2", 10);
        let o = check_with(&t.0, &f, T0, false).unwrap();
        assert_eq!((o.requests, o.updated), (7, true));
        let st = load_state(&t.0);
        assert_eq!(st.current_build.as_deref(), Some("1.0.0.2"));
        for n in REQUIRED {
            assert!(t.0.join("1.0.0.2").join(format!("{n}.json")).exists());
        }
        assert_eq!(status(&t.0).datasets.len(), 6);
        // trong 24 h: 0 request
        let f2 = fake("1.0.0.2", 10);
        let o = check_with(&t.0, &f2, T0 + 3600, false).unwrap();
        assert_eq!(o.requests, 0);
        assert!(f2.calls.borrow().is_empty());
        // force: chỉ index
        let o = check_with(&t.0, &f2, T0 + 3600, true).unwrap();
        assert_eq!((o.requests, o.updated), (1, false));
        // quá 24 h: kiểm lại index
        let o = check_with(&t.0, &f2, T0 + 3600 + CHECK_EVERY_SECS + 1, false).unwrap();
        assert_eq!(o.requests, 1);
    }

    #[test]
    fn new_build_downloads_and_diffs() {
        let t = Tmp::new();
        check_with(&t.0, &fake("1.0.0.2", 10), T0, false).unwrap();
        let f = fake("1.0.0.3", 14);
        let o = check_with(&t.0, &f, T0 + 2 * CHECK_EVERY_SECS, false).unwrap();
        assert_eq!((o.requests, o.updated), (7, true));
        assert_eq!(o.changed_count, 1);
        let ch = load_changes(&t.0).unwrap();
        assert_eq!(ch.from.build, "1.0.0.2");
        assert_eq!(ch.to.build, "1.0.0.3");
        let g = &ch.sections["gems"];
        assert_eq!(g.changed[0].fields[0].field, "cost lv20");
        assert!(!ch.sections.contains_key("uniques"));
        // ETag trùng → file cũ được giữ (chép sang bản mới)
        assert!(t.0.join("1.0.0.3").join("uniques.json").exists());
        let s = status(&t.0);
        assert!(s.has_changes && !s.changes_seen);
        mark_seen(&t.0).unwrap();
        assert!(status(&t.0).changes_seen);
    }

    #[test]
    fn honors_304() {
        let t = Tmp::new();
        check_with(&t.0, &fake("1.0.0.2", 10), T0, false).unwrap();
        let mut f = fake("1.0.0.3", 10);
        f.honor_304 = true;
        let o = check_with(&t.0, &f, T0 + 2 * CHECK_EVERY_SECS, false).unwrap();
        assert!(o.updated);
        assert_eq!(o.changed_count, 0);
        assert!(!t.0.join("1.0.0.3").join("changes.json").exists());
        assert!(t.0.join("1.0.0.3").join("gems.json").exists());
    }

    #[test]
    fn short_file_is_refused() {
        let body = |n: usize| json!({ "records": vec![json!({ "name": "x" }); n] }).to_string();
        assert!(parse_dataset("gems", &body(0), 0).is_err());
        assert!(parse_dataset("gems", &body(4), 10).is_err());
        assert!(parse_dataset("gems", &body(5), 10).is_ok() && parse_dataset("gems", &body(1), 0).is_ok());
    }

    #[test]
    fn failure_keeps_old() {
        let t = Tmp::new();
        check_with(&t.0, &fake("1.0.0.2", 10), T0, false).unwrap();
        let mut f = fake("1.0.0.3", 14);
        f.fail = Some("bases".into());
        let e = check_with(&t.0, &f, T0 + 2 * CHECK_EVERY_SECS, false);
        assert!(e.is_err());
        let st = load_state(&t.0);
        assert_eq!(st.current_build.as_deref(), Some("1.0.0.2"));
        assert!(st.last_error.is_some());
        assert!(!t.0.join("1.0.0.3").exists() && !t.0.join("1.0.0.3.part").exists());
        assert!(t.0.join("1.0.0.2").join("gems.json").exists());
    }

    #[test]
    fn cleanup_keeps_two() {
        let t = Tmp::new();
        for (i, b) in ["1.0.0.1", "1.0.0.2", "1.0.0.3"].iter().enumerate() {
            check_with(&t.0, &fake(b, 10 + i as i64), T0 + (i as u64 + 1) * 2 * CHECK_EVERY_SECS, false).unwrap();
        }
        assert!(!t.0.join("1.0.0.1").exists());
        assert!(t.0.join("1.0.0.2").exists() && t.0.join("1.0.0.3").exists());
        assert!(t.0.join("state.json").exists());
    }

    #[test]
    fn lookup_works() {
        let t = Tmp::new();
        check_with(&t.0, &fake("1.0.0.2", 10), T0, false).unwrap();
        let st = load_state(&t.0);
        let g = lookup(&t.0, &st, "gem", "slash").unwrap();
        assert_eq!(g["name"], "Slash");
        assert!(lookup(&t.0, &st, "gem", "nope").is_none());
        assert!(lookup(&t.0, &st, "zzz", "x").is_none());
    }

    #[test]
    fn touches_build_gem_first() {
        let mut ch = Changes::default();
        let fc = vec![FieldChange { field: "cost lv20".into(), before: "1".into(), after: "2".into() }];
        ch.sections.insert(
            "uniques".into(),
            Section { changed: vec![Changed { name: "Mjolner".into(), page: None, fields: fc.clone() }], ..Default::default() },
        );
        ch.sections.insert(
            "gems".into(),
            Section {
                changed: vec![
                    Changed { name: "Other".into(), page: None, fields: fc.clone() },
                    Changed { name: "Slash".into(), page: None, fields: fc },
                ],
                removed: vec!["Gone".into()],
                ..Default::default()
            },
        );
        let plan = json!({"mainSkill": "Slash", "gems": [["Gone", "Zed"], ["Q"]],
            "pobXml": "Rarity: UNIQUE\nMjolner\nBase\nRarity: RARE\nFoo"});
        let refs = build_refs(&plan);
        assert!(refs.uniques.contains("Mjolner") && !refs.uniques.contains("Foo"));
        let t = touches_build(&ch, &refs);
        assert_eq!(t.len(), 3);
        assert_eq!((t[0].section.as_str(), t[0].name.as_str()), ("gems", "Slash"));
        assert_eq!(t[1].status, "removed");
        assert_eq!(t[2].section, "uniques");
    }

    const SKILL_LUA: &str = "skills[\"ChargedSlashPlayer\"] = {\n\tname = \"Charged Slash\",\n\tlevels = {\n\t\t[1] = { baseMultiplier = 0.65, levelRequirement = 0, cost = { Mana = 4, }, },\n\t\t[2] = { baseMultiplier = 0.71, levelRequirement = 3, cost = { Mana = 5, }, },\n\t\t[20] = { baseMultiplier = 2.03, levelRequirement = 90, cost = { Mana = 35, }, },\n\t},\n}\nskills[\"Other\"] = {\n\tlevels = {\n\t\t[1] = { levelRequirement = 1, },\n\t},\n}\n";
    const GEMS_LUA: &str = "return {\n\t[\"Metadata/Items/Gems/A\"] = {\n\t\tname = \"Charged Slash\",\n\t\tgrantedEffectId = \"ChargedSlashPlayer\",\n\t\ttags = {\n\t\t\tname = \"nested\",\n\t\t},\n\t},\n\t[\"Metadata/Items/Gems/B\"] = {\n\t\tname = \"Cold Snap\",\n\t\tgrantedEffectId = \"Other\",\n\t},\n}\n";

    fn engine_fixture(t: &Tmp) -> std::path::PathBuf {
        let e = t.0.join("engine");
        std::fs::create_dir_all(e.join("Data").join("Skills")).unwrap();
        std::fs::write(e.join("Data").join("Gems.lua"), GEMS_LUA).unwrap();
        std::fs::write(e.join("Data").join("Skills").join("act_str.lua"), SKILL_LUA).unwrap();
        e
    }

    fn lvls(c1: &str, r20: u64, c20: &str) -> Value {
        json!([{"level": 1, "requiredLevel": 1, "cost": c1}, {"level": 2, "requiredLevel": 3, "cost": "5 Mana"},
            {"level": 20, "requiredLevel": r20, "cost": c20}, {"level": 21, "requiredLevel": 90, "cost": "36 Mana"}])
    }

    fn verify_root(t: &Tmp, recs: Vec<Value>) -> (std::path::PathBuf, State) {
        // cache của `lookup` khoá theo tên build → mỗi lần gọi một tên build riêng
        static N: AtomicU32 = AtomicU32::new(0);
        let b = format!("vb{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst));
        let root = t.0.join("gd");
        std::fs::create_dir_all(root.join(&b)).unwrap();
        std::fs::write(root.join(&b).join("gems.json"), ds(recs).to_string()).unwrap();
        std::fs::write(root.join(&b).join("uniques.json"), ds(vec![json!({"name": "Mjolner"})]).to_string()).unwrap();
        (root, State { current_build: Some(b), ..State::default() })
    }

    #[test]
    fn engine_parsing() {
        assert_eq!(parse_manifest_version("<PoBVersion>\n\t<Version number=\"0.25.0\" />\n"), Some("0.25.0".into()));
        assert_eq!(parse_manifest_version("<x/>"), None);
        let lua = "treeVersionList = { \"0_1\", \"0_5\", \"1_0\" }\nlatestTreeVersion = treeVersionList[#treeVersionList]\n";
        assert_eq!(parse_tree_version(lua), Some("1.0".into()));
        let t = Tmp::new();
        std::fs::write(t.0.join("manifest.xml"), "<Version number=\"0.25.0\" />").unwrap();
        std::fs::write(t.0.join("GameVersions.lua"), lua).unwrap();
        assert_eq!(engine_info(&t.0), EngineInfo { pob_version: Some("0.25.0".into()), tree: Some("1.0".into()) });
        assert_eq!(engine_info(&t.0.join("nope")), EngineInfo::default());
    }

    #[test]
    fn engine_note_cases() {
        assert_eq!(engine_note("1.0.0", Some("1.0")), None);
        assert_eq!(engine_note("0.4.0", Some("1.0")), None);
        assert_eq!(engine_note("1.0.0", None), None);
        let n = engine_note("1.1.0", Some("1.0")).unwrap();
        assert!(n.contains("cây 1.0") && n.contains("patch 1.1.0") && n.contains("Cập nhật tất cả"));
    }

    #[test]
    fn parse_lua_levels() {
        let g = parse_gems_lua(GEMS_LUA);
        assert_eq!(g.get("charged slash").map(String::as_str), Some("ChargedSlashPlayer"));
        assert_eq!(g.get("cold snap").map(String::as_str), Some("Other"));
        assert!(g.len() == 2);
        let wanted: HashSet<String> = ["ChargedSlashPlayer".to_string(), "Other".to_string()].into();
        let s = parse_skill_levels(SKILL_LUA, &wanted);
        let c = &s["ChargedSlashPlayer"];
        assert_eq!(c.lv1, Some(Lvl { required: 1, cost: vec![("Mana".into(), 4)] }));
        assert_eq!(c.lv20, Some(Lvl { required: 90, cost: vec![("Mana".into(), 35)] }));
        assert_eq!(s["Other"].lv1, Some(Lvl { required: 1, cost: vec![] }));
        assert_eq!(s["Other"].lv20, None);
    }

    #[test]
    fn verify_gems_and_uniques() {
        let t = Tmp::new();
        let e = engine_fixture(&t);
        let rec = |n: &str, c1: &str, r20: u64, c20: &str| json!({"name": n, "page": "p", "levels": lvls(c1, r20, c20)});
        let (root, st) = verify_root(&t, vec![rec("Charged Slash", "4 Mana", 90, "33 Mana"), rec("Ghost", "1 Mana", 1, "2 Mana")]);
        let refs = BuildRefs { gems: ["Charged Slash", "Ghost", "Missing"].iter().map(|s| s.to_string()).collect(), uniques: ["Mjolner", "Nope"].iter().map(|s| s.to_string()).collect() };
        let v = verify(&root, &st, Some(&e), &refs);
        assert_eq!(
            v,
            vec![
                "Charged Slash lv20: cost ExileDB 33 Mana ≠ PoB2 35 Mana".to_string(),
                "Ghost: không có trong PoB2".to_string(),
                "Missing: không có trong ExileDB".to_string(),
                "Unique Nope: không có trong ExileDB".to_string(),
            ]
        );
        assert!(root.join(st.current_build.as_deref().unwrap()).join("verify.json").exists());
        // lệch requiredLevel
        let (root, st) = verify_root(&t, vec![rec("Charged Slash", "4 Mana", 80, "35 Mana")]);
        let refs = BuildRefs { gems: ["Charged Slash".to_string()].into(), ..Default::default() };
        assert_eq!(verify(&root, &st, Some(&e), &refs), vec!["Charged Slash lv20: requiredLevel ExileDB 80 ≠ PoB2 90".to_string()]);
    }

    #[test]
    fn verify_matching_is_empty_and_no_engine() {
        let t = Tmp::new();
        let e = engine_fixture(&t);
        let (root, st) = verify_root(&t, vec![json!({"name": "Charged Slash", "levels": lvls("4 Mana", 90, "35 Mana")})]);
        let refs = BuildRefs { gems: ["Charged Slash".to_string()].into(), uniques: ["Mjolner".to_string()].into() };
        assert!(verify(&root, &st, Some(&e), &refs).is_empty());
        assert_eq!(verify(&root, &st, None, &refs), vec!["Không thấy engine PoB2".to_string()]);
    }

    #[test]
    fn anoint_compare_and_mapping() {
        let mut al = vec![
            json!({"name": "A", "recipe": ["Ire", "Guilt", "Greed"]}),
            json!({"name": "B", "recipe": ["Ire", "Ire", "Ire"]}),
            json!({"name": "C", "recipe": ["Greed", "Guilt", "Ire"]}),
            json!({"name": "OnlyApp", "recipe": ["Ire", "Ire", "Guilt"]}),
        ];
        let mut el = vec![
            json!({"name": "A", "emotions": [9, 3, 4]}),
            json!({"name": "B", "emotions": [9, 9, 9]}),
            json!({"name": "C", "emotions": [4, 3, 9]}),
            json!({"name": "OnlyEx", "emotions": [1, 1, 1]}),
        ];
        for i in 0..40 {
            al.push(json!({"name": format!("X{i}"), "recipe": ["Ire", "Guilt", "Greed"]}));
            el.push(json!({"name": format!("X{i}"), "emotions": [9, 3, 4]}));
        }
        let app = json!({ "list": al });
        let ex = ds(el);
        let mut e = ex.clone();
        let (a, b) = (ap_map(&app), ex_map(&ex));
        let m = derive_emotion_map(&b, &a).unwrap();
        assert_eq!((m[&9].as_str(), m[&3].as_str(), m[&4].as_str()), ("Ire", "Guilt", "Greed"));
        let d = anoint_diff(&ex, &app);
        assert_eq!(d, vec!["Anoint OnlyApp: chỉ có ở PoB2".to_string(), "Anoint OnlyEx: chỉ có ở ExileDB".to_string()]);
        e["records"][0]["emotions"] = json!([9, 9, 4]);
        let d = anoint_diff(&e, &app);
        assert!(d.iter().any(|l| l.starts_with("Anoint A: công thức ExileDB Greed+Ire+Ire ≠ PoB2 Greed+Guilt+Ire")));
        let f = anoint_flags(&e, &app);
        let a = f.iter().find(|x| x.name == "A").unwrap();
        assert_eq!((a.kind, a.exile.as_deref(), a.pob.as_deref()), ("recipe", Some("Greed+Ire+Ire"), Some("Greed+Guilt+Ire")));
        assert_eq!(f.iter().find(|x| x.name == "OnlyApp").map(|x| x.kind), Some("onlyPob"));
        assert_eq!(f.iter().find(|x| x.name == "OnlyEx").map(|x| x.kind), Some("onlyExile"));
    }

    fn ap_map(app: &Value) -> BTreeMap<String, Vec<Vec<String>>> {
        let mut m: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
        for r in app["list"].as_array().unwrap() {
            let rec = r["recipe"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
            m.entry(r["name"].as_str().unwrap().to_lowercase()).or_default().push(rec);
        }
        m
    }

    fn ex_map(ex: &Value) -> BTreeMap<String, Vec<Vec<i64>>> {
        let mut m: BTreeMap<String, Vec<Vec<i64>>> = BTreeMap::new();
        for r in records(ex) {
            let rec = r["emotions"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
            m.entry(r["name"].as_str().unwrap().to_lowercase()).or_default().push(rec);
        }
        m
    }

    #[test]
    fn gems_at_levels() {
        let t = Tmp::new();
        let (root, st) = verify_root(&t, vec![json!({"name": "Charged Slash", "page": "https://x/cs", "levels": lvls("4 Mana", 90, "35 Mana")})]);
        let names = vec!["Charged Slash".to_string(), "Nope".to_string()];
        let r = gems_at(&root, &st, &names, 30);
        assert_eq!((r[0].max_level, r[0].cost.as_deref(), r[0].page.as_deref()), (Some(2), Some("5 Mana"), Some("https://x/cs")));
        assert_eq!((r[1].max_level, r[1].cost.clone(), r[1].page.clone()), (None, None, None));
        let r0 = gems_at(&root, &st, &names[..1], 0);
        assert_eq!((r0[0].max_level, r0[0].cost.as_deref()), (Some(1), Some("4 Mana")));
        let r1 = gems_at(&root, &st, &names[..1], 1);
        assert_eq!((r1[0].max_level, r1[0].cost.as_deref()), (Some(1), Some("4 Mana")));
        assert_eq!(gems_at(&root, &st, &names[..1], 95)[0].max_level, Some(21));
        let j = serde_json::to_value(&r[0]).unwrap();
        assert!(j.get("maxLevel").is_some());
    }

    #[test]
    #[ignore]
    fn live_engine() {
        let Some(d) = default_engine_dir() else {
            println!("Không thấy engine PoB2");
            return;
        };
        let info = engine_info(&d);
        println!("pob_version={:?} tree={:?}", info.pob_version, info.tree);
        let g = pob_gem_levels(&d, &["Charged Slash".to_string()]);
        println!("{:?}", g.get("Charged Slash"));
        assert!(g.contains_key("Charged Slash"));
    }

    #[test]
    #[ignore]
    fn live() {
        let http = RealHttp::new().unwrap();
        let r = http.get(INDEX_URL, None).unwrap();
        let v: Value = serde_json::from_str(&r.body.unwrap()).unwrap();
        assert!(!v["build"].as_str().unwrap_or("").is_empty());
    }

    /// Chạy thật cả quy trình vào thư mục tạm (tải 6 bộ ~5.6 MB một lần), rồi kiểm lại ngay → chỉ 1 request.
    /// Chạy tay: `cargo test -p poe2-overlay gamedata::tests::live_full -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_full() {
        let root = std::env::temp_dir().join(format!("gd-live-{}", std::process::id()));
        let http = RealHttp::new().unwrap();
        let now = crate::trade::now_secs();
        let a = check_with(&root, &http, now, true).unwrap();
        let b = check_with(&root, &http, now + 10, true).unwrap();
        let st = load_state(&root);
        eprintln!("first={a:?} second={b:?} build={:?}", st.current_build);
        let g = lookup(&root, &st, "gems", "Charged Slash");
        eprintln!("Charged Slash page={:?}", g.as_ref().and_then(|v| v.get("page")).and_then(|v| v.as_str()));
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(b.requests, 1);
        assert!(g.is_some());
    }

    /// Thật: tải ExileDB vào thư mục tạm + engine PoB2 trên máy + build knight_cs → in các dòng lệch và gems_at.
    /// Chạy tay: `cargo test -p poe2-overlay gamedata::tests::live_verify -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_verify() {
        let root = std::env::temp_dir().join(format!("gd-verify-{}", std::process::id()));
        let http = RealHttp::new().unwrap();
        check_with(&root, &http, crate::trade::now_secs(), true).unwrap();
        let st = load_state(&root);
        let plan: Value = serde_json::from_str(
            &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../builds/knight_cs/plan.json")).unwrap(),
        )
        .unwrap();
        let refs = build_refs(&plan);
        let eng = default_engine_dir();
        let lines = verify(&root, &st, eng.as_deref(), &refs);
        eprintln!("refs gems={} uniques={}", refs.gems.len(), refs.uniques.len());
        for l in &lines {
            eprintln!("VERIFY {l}");
        }
        let names: Vec<String> = vec!["Charged Slash".into(), "Elemental Focus".into(), "Rapid Attacks II".into()];
        for g in gems_at(&root, &st, &names, 30) {
            eprintln!("AT30 {} max={:?} cost={:?}", g.name, g.max_level, g.cost);
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pob_cost_per_minute() {
        let c = parse_lua_cost("[1] = { cost = { ManaPerMinute = 438, }, },");
        assert_eq!(c, cost_of(Some(&Value::String("7 Mana per second".into()))));
        assert_eq!(parse_lua_cost("[1] = { cost = { Mana = 4, }, },"), vec![("Mana".to_string(), 4)]);
    }
}
