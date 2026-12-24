//! 7a: "power" của từng node cây passive theo PoB2 Power Report (RPC `node_power`).

use crate::check::{current_xml, pob2_err, SLOT};
use crate::pob2svc;
use crate::upgrade::rpc;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PowerNode {
    pub id: String,
    pub power: f64,
    pub pct: f64,
    pub allocated: bool,
    pub path_dist: Option<u32>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PowerResult {
    pub stat: String,
    pub base: f64,
    pub nodes: Vec<PowerNode>,
}

fn num(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// Tìm mảng hàng (mỗi hàng là object có `id`) trong kết quả RPC.
fn rows_of(v: &Value) -> &[Value] {
    match v {
        Value::Array(a) => a,
        Value::Object(m) => {
            for key in ["nodes", "rows", "list", "report", "result"] {
                if let Some(a) = m.get(key).map(rows_of).filter(|a| !a.is_empty()) {
                    return a;
                }
            }
            m.values().map(rows_of).find(|a| a.first().is_some_and(|r| r.get("id").is_some())).unwrap_or(&[])
        }
        _ => &[],
    }
}

/// Base trong kết quả RPC nếu có (trường `base`/`baseValue`).
pub fn base_in_result(v: &Value) -> Option<f64> {
    ["base", "baseValue", "baseStat"].iter().find_map(|k| num(v.get(*k))).filter(|b| *b > 0.0)
}

/// Hàm thuần: kết quả RPC → các node có |power| > 0, `pct = power / base * 100`, id → chuỗi.
pub fn parse_nodes(v: &Value, base: f64) -> Vec<PowerNode> {
    if base <= 0.0 {
        return Vec::new();
    }
    rows_of(v)
        .iter()
        .filter_map(|r| {
            let power = num(r.get("power"))?;
            if !power.is_finite() || power == 0.0 {
                return None;
            }
            let id = match r.get("id")? {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                _ => return None,
            };
            Some(PowerNode {
                id,
                power,
                pct: power / base * 100.0,
                allocated: r.get("allocated").and_then(Value::as_bool).unwrap_or(false),
                path_dist: num(r.get("pathDist")).filter(|d| *d >= 0.0).map(|d| d as u32),
            })
        })
        .collect()
}

type Key = (PathBuf, SystemTime, String);
static CACHE: Mutex<Option<HashMap<Key, PowerResult>>> = Mutex::new(None);

pub fn node_power_blocking(build_dir: &Path, stat: &str) -> Result<PowerResult, String> {
    let (rpc_stat, name) = match stat {
        "dps" => ("", "dps"),
        "ehp" => ("TotalEHP", "ehp"),
        other => return Err(format!("stat không hợp lệ: {other}")),
    };
    let xml = current_xml(build_dir)?;
    let key: Key = (xml.0, xml.1, name.to_owned());
    if let Some(r) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&key)) {
        return Ok(r.clone());
    }
    let (v, base_diag) = pob2svc::with_build(build_dir, SLOT, |pob, _| {
        let v = rpc(pob, "node_power", json!({ "stat": rpc_stat }))?;
        let d = if base_in_result(&v).is_some() { None } else { Some(pob.diagnose(SLOT).map_err(pob2_err)?) };
        Ok((v, d))
    })?;
    let base = base_in_result(&v)
        .or_else(|| base_diag.and_then(|d| if name == "dps" { d.dps } else { d.ehp }))
        .filter(|b| *b > 0.0)
        .ok_or("PoB2 không trả chỉ số gốc để quy %")?;
    let res = PowerResult { stat: name.to_owned(), base, nodes: parse_nodes(&v, base) };
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let m = c.get_or_insert_with(HashMap::new);
    m.retain(|k, _| k.0 == key.0 && k.1 == key.1); // đổi build/XML → xoá dữ liệu cũ
    m.insert(key, res.clone());
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_filters_zero_and_computes_pct() {
        let v = json!([
            { "id": 100, "name": "A", "type": "Notable", "allocated": false, "power": 200.0, "pathDist": 3 },
            { "id": "101", "power": 0 },
            { "id": 102, "allocated": true, "power": -50.0 },
            { "name": "no id", "power": 5 }
        ]);
        let n = parse_nodes(&v, 1000.0);
        assert_eq!(n.len(), 2);
        assert_eq!(n[0], PowerNode { id: "100".into(), power: 200.0, pct: 20.0, allocated: false, path_dist: Some(3) });
        assert_eq!(n[1].id, "102");
        assert!(n[1].allocated && (n[1].pct + 5.0).abs() < 1e-9 && n[1].path_dist.is_none());
        assert!(parse_nodes(&v, 0.0).is_empty());
    }

    #[test]
    fn parse_wrapped_rows_and_base() {
        let v = json!({ "base": 500.0, "nodes": [ { "id": 1, "power": 50 } ] });
        assert_eq!(base_in_result(&v), Some(500.0));
        assert_eq!(parse_nodes(&v, 500.0)[0].pct, 10.0);
    }

    /// Cần daemon pob2: `cargo test -p poe2-overlay -- --ignored node_power`.
    #[test]
    #[ignore]
    fn node_power_integration_knight_cs() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/knight_cs");
        let r = node_power_blocking(&dir, "dps").unwrap();
        let mut top = r.nodes.clone();
        top.sort_by(|a, b| b.pct.total_cmp(&a.pct));
        eprintln!("base={} nodes={}", r.base, r.nodes.len());
        for n in top.iter().take(3) {
            eprintln!("TOP id={} pct={:.1} allocated={} dist={:?}", n.id, n.pct, n.allocated, n.path_dist);
        }
        assert!(r.nodes.len() > 300, "chỉ {} node", r.nodes.len());
    }
}
