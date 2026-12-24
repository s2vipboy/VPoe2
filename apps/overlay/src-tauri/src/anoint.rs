//! D4: xếp hạng anoint (Amulet Instillation) theo build — PoB2 thêm `Allocates <notable>` vào amulet đang đeo rồi tính lại.

use crate::check::{current_xml, pob2_err, SLOT};
use crate::pob2svc;
use crate::upgrade::rpc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

/// Tối đa món mỗi lượt `trade_eval_items` (giới hạn kernel, kể cả mục base).
pub const BATCH: usize = 50;
const SLOT_NAME: &str = "Amulet";

#[derive(Deserialize)]
struct Catalog {
    list: Vec<Instill>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Instill {
    name: String,
    node_id: u64,
    recipe: Vec<String>,
}

fn catalog() -> Result<Vec<Instill>, String> {
    let c: Catalog = serde_json::from_str(include_str!("../../src/data/anoints.json")).map_err(|e| format!("anoints.json hỏng: {e}"))?;
    Ok(c.list)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnointRow {
    pub name: String,
    pub node_id: u64,
    pub recipe: Vec<String>,
    pub dps_pct: Option<f64>,
    pub ehp_pct: Option<f64>,
    pub score_delta: f64,
    pub valid: bool,
    pub reason: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AnointResult {
    pub equipped: String,
    pub current_anoint: Option<String>,
    pub stat: String,
    pub rows: Vec<AnointRow>,
    /// Số anoint thử.
    pub tried: usize,
    /// Số anoint hợp lệ nhưng delta = 0.
    pub zero: usize,
    /// Số anoint PoB2 báo không hợp lệ.
    pub invalid: usize,
}

// ---------- hàm thuần ----------

/// Đệ quy tìm trường chuỗi `raw` (dạng PoB raw: có dòng `Implicits:`).
pub fn find_raw(v: &Value) -> Option<String> {
    match v {
        Value::Object(m) => {
            if let Some(Value::String(s)) = m.get("raw") {
                if s.lines().any(|l| l.trim_start().starts_with("Implicits:")) {
                    return Some(s.clone());
                }
            }
            m.values().find_map(find_raw)
        }
        Value::Array(a) => a.iter().find_map(find_raw),
        _ => None,
    }
}

fn is_enchant_allocates(l: &str) -> bool {
    l.trim_start().starts_with("{enchant}") && l.contains("Allocates ")
}

/// Tên notable đang anoint trong raw (dòng `{enchant}Allocates X`).
pub fn current_anoint(raw: &str) -> Option<String> {
    raw.lines().find(|l| is_enchant_allocates(l)).and_then(|l| l.split_once("Allocates ")).map(|(_, n)| n.trim().to_owned())
}

/// Tên món: dòng ngay sau `Rarity:` (kèm base nếu có dòng kế tiếp).
pub fn item_title(raw: &str) -> String {
    let mut it = raw.lines();
    while let Some(l) = it.next() {
        if l.trim_start().starts_with("Rarity:") {
            let a = it.next().unwrap_or("").trim();
            let b = it.next().unwrap_or("").trim();
            let b_is_base = !b.is_empty() && !b.contains(':') && !b.starts_with('{');
            return if b_is_base { format!("{a} ({b})") } else { a.to_owned() };
        }
    }
    "Amulet".to_owned()
}

/// Chép raw và đặt anoint `name`: thay dòng `{enchant}Allocates …` có sẵn, hoặc tăng `Implicits` và chèn dòng mới ngay sau đó.
pub fn anoint_raw(raw: &str, name: &str) -> String {
    let new_line = format!("{{enchant}}Allocates {name}");
    let mut lines: Vec<String> = raw.lines().map(str::to_owned).collect();
    if let Some(i) = lines.iter().position(|l| is_enchant_allocates(l)) {
        lines[i] = new_line;
        return lines.join("\n");
    }
    let idx = match lines.iter().position(|l| l.trim_start().starts_with("Implicits:")) {
        Some(i) => {
            let n = lines[i].trim_start()["Implicits:".len()..].trim().parse::<u32>().unwrap_or(0);
            lines[i] = format!("Implicits: {}", n + 1);
            i
        }
        None => {
            // Thiếu dòng Implicits: thêm `Implicits: 1` sau LevelReq / Item Level cuối của khối đầu.
            let head_end = lines.iter().position(|l| l.trim().is_empty()).unwrap_or(lines.len());
            let at = lines[..head_end]
                .iter()
                .rposition(|l| {
                    let t = l.trim_start();
                    t.starts_with("LevelReq:") || t.starts_with("Item Level:")
                })
                .unwrap_or_else(|| head_end.saturating_sub(1).min(2));
            lines.insert(at + 1, "Implicits: 1".to_owned());
            at + 1
        }
    };
    lines.insert(idx + 1, new_line);
    lines.join("\n")
}

/// Một kết quả thô của PoB2 cho 1 món.
#[derive(Clone, Debug)]
pub struct Eval {
    pub valid: bool,
    pub reason: Option<String>,
    pub score: f64,
    pub dps: Option<f64>,
    pub ehp: Option<f64>,
}

/// `trade_eval_items` → map id → Eval.
pub fn parse_results(v: &Value) -> Vec<(String, Eval)> {
    let mut out = Vec::new();
    for r in v.get("results").and_then(Value::as_array).into_iter().flatten() {
        let id = match r.get("id") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(x)) => x.to_string(),
            _ => continue,
        };
        let f = |k: &str| r.get(k).and_then(Value::as_f64);
        out.push((
            id,
            Eval {
                valid: r.get("valid").and_then(Value::as_bool).unwrap_or(false),
                reason: r.get("reason").and_then(Value::as_str).map(str::to_owned),
                score: f("scoreDelta").unwrap_or(0.0),
                dps: f("dpsPct"),
                ehp: f("ehpPct"),
            },
        ));
    }
    out
}

/// Giữ hàng hợp lệ có |scoreDelta| > 1e-6, sắp giảm dần. Trả (hàng, số hợp lệ-delta 0, số không hợp lệ).
pub fn rank_rows(all: Vec<AnointRow>) -> (Vec<AnointRow>, usize, usize) {
    let invalid = all.iter().filter(|r| !r.valid).count();
    let zero = all.iter().filter(|r| r.valid && r.score_delta.abs() <= 1e-6).count();
    let mut rows: Vec<AnointRow> = all.into_iter().filter(|r| r.valid && r.score_delta.abs() > 1e-6).collect();
    rows.sort_by(|a, b| b.score_delta.partial_cmp(&a.score_delta).unwrap_or(std::cmp::Ordering::Equal));
    (rows, zero, invalid)
}

// ---------- chạy thật ----------

type Cache = Option<(PathBuf, SystemTime, AnointResult)>;
static CACHE: Mutex<Cache> = Mutex::new(None);

pub fn anoint_rank_blocking(build_dir: &Path, progress: &dyn Fn(usize, usize)) -> Result<AnointResult, String> {
    let key = current_xml(build_dir)?;
    if let Some((p, t, r)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if (p, t) == (&key.0, &key.1) {
            return Ok(r.clone());
        }
    }
    let cat = catalog()?;
    let (raw, loaded_key) = pob2svc::with_build(build_dir, SLOT, |pob, key| {
        let v = pob
            .run(&["items", "--slot", SLOT_NAME, "--include-raw", "--target", SLOT], Duration::from_secs(30))
            .map_err(pob2_err)?;
        Ok((find_raw(&v).ok_or("Build chưa đeo Amulet")?, key.clone()))
    })?;
    let total = cat.len();
    let mut all: Vec<AnointRow> = Vec::with_capacity(total);
    let mut stat = String::new();
    let mut done = 0usize;
    progress(0, total);
    for (bi, chunk) in cat.chunks(BATCH - 1).enumerate() {
        let mut items: Vec<Value> = Vec::with_capacity(BATCH);
        if bi == 0 {
            items.push(json!({ "id": "base", "itemText": raw }));
        }
        let first = bi * (BATCH - 1);
        for (j, ins) in chunk.iter().enumerate() {
            items.push(json!({ "id": (first + j).to_string(), "itemText": anoint_raw(&raw, &ins.name) }));
        }
        // Khoá theo từng lô để việc kiểm đồ chen vào được.
        let v = pob2svc::with_build(build_dir, SLOT, |pob, _| {
            rpc(pob, "trade_eval_items", json!({ "slotName": SLOT_NAME, "items": items }))
        })?;
        if stat.is_empty() {
            stat = v.get("stat").and_then(Value::as_str).unwrap_or("FullDPS").to_owned();
        }
        let evals = parse_results(&v);
        for (j, ins) in chunk.iter().enumerate() {
            let id = (first + j).to_string();
            let e = evals.iter().find(|(i, _)| *i == id).map(|(_, e)| e);
            all.push(match e {
                Some(e) => AnointRow {
                    name: ins.name.clone(),
                    node_id: ins.node_id,
                    recipe: ins.recipe.clone(),
                    dps_pct: e.dps,
                    ehp_pct: e.ehp,
                    score_delta: e.score,
                    valid: e.valid,
                    reason: e.reason.clone(),
                },
                None => AnointRow {
                    name: ins.name.clone(),
                    node_id: ins.node_id,
                    recipe: ins.recipe.clone(),
                    dps_pct: None,
                    ehp_pct: None,
                    score_delta: 0.0,
                    valid: false,
                    reason: Some("PoB2 không trả kết quả".to_owned()),
                },
            });
        }
        done += chunk.len();
        progress(done, total);
    }
    let (rows, zero, invalid) = rank_rows(all);
    let res = AnointResult {
        equipped: item_title(&raw),
        current_anoint: current_anoint(&raw),
        stat: if stat.is_empty() { "FullDPS".to_owned() } else { stat },
        rows,
        tried: total,
        zero,
        invalid,
    };
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((loaded_key.0, loaded_key.1, res.clone()));
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAW: &str = "Rarity: RARE\nDamnation Gorget\nJade Amulet\nUnique ID: abc\nItem Level: 75\nLevelReq: 60\nImplicits: 1\n+10 to Dexterity\n{fractured}36% increased Spell Damage";

    #[test]
    fn anoint_adds_line_and_bumps_implicits() {
        let s = anoint_raw(RAW, "Agile Succession");
        let l: Vec<&str> = s.lines().collect();
        let i = l.iter().position(|x| *x == "Implicits: 2").unwrap();
        assert_eq!(l[i + 1], "{enchant}Allocates Agile Succession");
        assert_eq!(l[i + 2], "+10 to Dexterity");
        assert_eq!(current_anoint(&s).as_deref(), Some("Agile Succession"));
    }

    #[test]
    fn anoint_replaces_existing() {
        let once = anoint_raw(RAW, "Agile Succession");
        let twice = anoint_raw(&once, "Adaptive Skin");
        assert_eq!(twice.matches("Allocates").count(), 1);
        assert!(twice.contains("Implicits: 2"));
        assert!(twice.contains("{enchant}Allocates Adaptive Skin"));
    }

    #[test]
    fn anoint_without_implicits_line() {
        let raw = "Rarity: RARE\nX\nJade Amulet\nItem Level: 75\nLevelReq: 60\n\n+5 to Dexterity";
        let s = anoint_raw(raw, "Foo");
        let l: Vec<&str> = s.lines().collect();
        assert_eq!(l[5], "Implicits: 1");
        assert_eq!(l[6], "{enchant}Allocates Foo");
    }

    #[test]
    fn find_raw_recursive() {
        let v = json!({ "slots": [ { "name": "Ring 1", "raw": "no implicits here" }, { "x": { "raw": RAW } } ] });
        assert_eq!(find_raw(&v).as_deref(), Some(RAW));
        assert!(find_raw(&json!({ "a": [1, 2] })).is_none());
        assert_eq!(item_title(RAW), "Damnation Gorget (Jade Amulet)");
    }

    fn row(name: &str, d: f64, valid: bool) -> AnointRow {
        AnointRow { name: name.into(), node_id: 0, recipe: vec![], dps_pct: None, ehp_pct: None, score_delta: d, valid, reason: None }
    }

    #[test]
    fn rank_sorts_and_filters() {
        let (rows, zero, invalid) = rank_rows(vec![row("a", 0.1, true), row("b", 0.0, true), row("c", 0.5, true), row("d", 9.0, false), row("e", -0.2, true)]);
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["c", "a", "e"]);
        assert_eq!((zero, invalid), (1, 1));
    }

    #[test]
    fn parse_results_ids() {
        let v = json!({ "results": [ { "id": "base", "valid": true, "scoreDelta": 0 }, { "id": 3, "valid": true, "scoreDelta": 0.064, "dpsPct": 5.25, "ehpPct": 2.33 } ] });
        let r = parse_results(&v);
        assert_eq!(r[0].0, "base");
        assert_eq!(r[1].0, "3");
        assert!((r[1].1.score - 0.064).abs() < 1e-9);
    }

    #[test]
    fn catalog_loads() {
        assert!(catalog().unwrap().len() >= 900);
    }

    /// Cần daemon pob2: `cargo test -p poe2-overlay -- --ignored anoint`.
    #[test]
    #[ignore]
    fn anoint_integration_knight_cs() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/knight_cs");
        let t = std::time::Instant::now();
        let r = anoint_rank_blocking(&dir, &|d, n| eprintln!("progress {d}/{n}")).unwrap();
        eprintln!("equipped={} anoint={:?} stat={} rows={} zero={} invalid={} tried={} secs={:.1}", r.equipped, r.current_anoint, r.stat, r.rows.len(), r.zero, r.invalid, r.tried, t.elapsed().as_secs_f64());
        for x in r.rows.iter().take(5) {
            eprintln!("TOP {} score={:.4} dps={:?} ehp={:?} {:?}", x.name, x.score_delta, x.dps_pct, x.ehp_pct, x.recipe);
        }
        assert!(r.rows.len() >= 100, "chỉ {} hàng hợp lệ", r.rows.len());
    }
}
