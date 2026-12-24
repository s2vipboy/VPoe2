// SPDX-License-Identifier: GPL-3.0-or-later
//! Tạo regex ô tìm kiếm trong game bằng `pob2 regex` (offline, không cần daemon):
//! - vendor khi leveling: `pob2 regex starter --want k1,k2 [--max-level N]`;
//! - waystone: `pob2 regex waystone --avoid b1,b2 [--min-quant N] [--min-pack N]`.
//!
//! Giới hạn 50 ký tự của game do pob2 lo; mục không vừa nằm trong `omitted`.

use crate::check::pob2_err;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

/// Mục vendor pob2 nhận (đã thử từng khoá; khoá lạ pob2 trả regex rỗng).
pub const VENDOR_KEYS: &[&str] =
    &["movement_speed", "max_life", "elemental_res", "sockets", "spirit", "skill_level", "attack_speed", "cast_speed"];

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegexSpec {
    /// "vendor" | "waystone".
    pub kind: String,
    #[serde(default)]
    pub want: Vec<String>,
    pub max_level: Option<u32>,
    #[serde(default)]
    pub avoid: Vec<String>,
    pub min_quant: Option<u32>,
    pub min_pack: Option<u32>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RegexOut {
    pub regex: String,
    pub char_count: u32,
    pub max_chars: u32,
    pub truncated: bool,
    pub omitted: Vec<String>,
}

fn key_ok(k: &str) -> bool {
    !k.is_empty() && k.len() <= 40 && k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub fn args(spec: &RegexSpec) -> Result<Vec<String>, String> {
    let mut a = vec!["regex".to_owned()];
    match spec.kind.as_str() {
        "vendor" => {
            if spec.want.is_empty() {
                return Err("chưa chọn mục nào".into());
            }
            if let Some(k) = spec.want.iter().find(|k| !VENDOR_KEYS.contains(&k.as_str())) {
                return Err(format!("mục '{k}' không hỗ trợ"));
            }
            a.extend(["starter".into(), "--want".into(), spec.want.join(",")]);
            if let Some(n) = spec.max_level {
                a.extend(["--max-level".into(), n.clamp(1, 100).to_string()]);
            }
        }
        "waystone" => {
            if let Some(k) = spec.avoid.iter().find(|k| !key_ok(k)) {
                return Err(format!("mod '{k}' không hợp lệ"));
            }
            a.push("waystone".into());
            if !spec.avoid.is_empty() {
                a.extend(["--avoid".into(), spec.avoid.join(",")]);
            }
            if let Some(n) = spec.min_quant {
                a.extend(["--min-quant".into(), n.min(999).to_string()]);
            }
            if let Some(n) = spec.min_pack {
                a.extend(["--min-pack".into(), n.min(999).to_string()]);
            }
            if spec.avoid.is_empty() && spec.min_quant.is_none() && spec.min_pack.is_none() {
                return Err("chưa chọn mod cần tránh hay mức tối thiểu".into());
            }
        }
        k => return Err(format!("loại regex '{k}' không hỗ trợ")),
    }
    Ok(a)
}

pub fn parse(v: &Value) -> RegexOut {
    let strs = |k: &str| -> Vec<String> {
        v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default()
    };
    RegexOut {
        regex: v.get("regex").and_then(Value::as_str).unwrap_or("").to_owned(),
        char_count: v.get("charCount").and_then(Value::as_u64).unwrap_or(0) as u32,
        max_chars: v.get("maxChars").and_then(Value::as_u64).unwrap_or(50) as u32,
        truncated: v.get("truncated").and_then(Value::as_bool).unwrap_or(false),
        omitted: strs("omittedTargets"),
    }
}

pub fn make_blocking(spec: &RegexSpec) -> Result<RegexOut, String> {
    let a = args(spec)?;
    let refs: Vec<&str> = a.iter().map(String::as_str).collect();
    let v = crate::pob2svc::with_pob(|pob| pob.run(&refs, Duration::from_secs(30)).map_err(pob2_err))?;
    Ok(parse(&v))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(kind: &str) -> RegexSpec {
        RegexSpec { kind: kind.into(), want: vec![], max_level: None, avoid: vec![], min_quant: None, min_pack: None }
    }

    #[test]
    fn vendor_args() {
        let mut s = spec("vendor");
        assert!(args(&s).is_err());
        s.want = vec!["movement_speed".into(), "spirit".into()];
        s.max_level = Some(20);
        assert_eq!(args(&s).unwrap(), ["regex", "starter", "--want", "movement_speed,spirit", "--max-level", "20"]);
        s.want = vec!["--evil".into()];
        assert!(args(&s).is_err());
    }

    #[test]
    fn waystone_args() {
        let mut s = spec("waystone");
        assert!(args(&s).is_err());
        s.avoid = vec!["no_regen".into(), "minus_max_res".into()];
        s.min_quant = Some(50);
        assert_eq!(args(&s).unwrap(), ["regex", "waystone", "--avoid", "no_regen,minus_max_res", "--min-quant", "50"]);
        s.avoid = vec!["a,b".into()];
        assert!(args(&s).is_err());
    }

    #[test]
    fn parse_output() {
        let v: Value = serde_json::from_str(
            r#"{"regex":"\"!eg|m p\"","charCount":10,"maxChars":50,"truncated":false,"omittedTargets":["x"]}"#,
        )
        .unwrap();
        let o = parse(&v);
        assert_eq!(o.regex, "\"!eg|m p\"");
        assert_eq!(o.omitted, ["x"]);
    }
}
