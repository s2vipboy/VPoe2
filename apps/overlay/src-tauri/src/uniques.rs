//! Spec 14 + 18: so dòng explicit của một món unique với bản ghi ExileDB (`uniques.json`).
//! Thuần, không I/O: nhận bản ghi đã tra (`gamedata::lookup`) và các dòng explicit dạng thường (đã bỏ khoảng roll).
//!
//! Mẫu ExileDB ghi khoảng roll dạng `(15–30)% increased Movement Speed`, `+(-30–30)% to Fire Resistance`.
//! Mỗi dòng của món được khớp với một mẫu: khớp + trong khoảng → tính roll; khớp nhưng ngoài khoảng hoặc không khớp
//! mẫu nào → có thể là bản cũ (legacy) hoặc đã Corrupted.

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UniqueInfo {
    pub name: String,
    pub page: Option<String>,
    /// "Drops from …", "No longer obtainable", hoặc None (rơi thường).
    pub source: Option<String>,
    /// League ra mắt (vd "Dawn of the Hunt").
    pub league: Option<String>,
    /// ExileDB đánh dấu legacy (không còn rơi bản này).
    pub legacy: bool,
    /// Trung bình vị trí trong khoảng (0–100) của các dòng khớp và nằm trong khoảng; None nếu không có khoảng nào.
    pub roll_pct: Option<f64>,
    /// Số dòng của món khớp mẫu hiện tại.
    pub matched: u32,
    /// Dòng khớp mẫu nhưng giá trị ngoài khoảng hiện tại.
    pub out_of_range: Vec<String>,
    /// Dòng không khớp mẫu nào (chỉ xét khi bản ghi có danh sách explicit).
    pub unmatched: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum Seg {
    Lit(String),
    /// Khoảng (thấp, cao) theo thứ tự ExileDB ghi. Số trên món tự mang dấu (dấu "+" của mẫu đã bỏ ở `compile`).
    Range(f64, f64),
}

#[derive(Debug, Clone)]
struct Template {
    segs: Vec<Seg>,
    /// Bản đảo increased↔reduced của mẫu có khoảng âm: giá trị trên món đổi dấu trước khi tính.
    negate: bool,
}

fn parse_num(s: &str) -> Option<f64> {
    s.trim().replace('\u{2212}', "-").parse::<f64>().ok()
}

/// `(a–b)` → Range; phần còn lại giữ nguyên. Dấu "+" ngay trước khoảng bị bỏ (số trên món tự mang dấu).
fn compile(line: &str) -> Vec<Seg> {
    let mut segs = Vec::new();
    let mut lit = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('(') {
        let Some(close_rel) = rest[open..].find(')') else { break };
        let inner = &rest[open + 1..open + close_rel];
        let range = inner.split_once('\u{2013}').or_else(|| inner.split_once('—')).and_then(|(a, b)| Some((parse_num(a)?, parse_num(b)?)));
        match range {
            Some((a, b)) => {
                lit.push_str(&rest[..open]);
                if lit.ends_with('+') {
                    lit.pop();
                }
                if !lit.is_empty() {
                    segs.push(Seg::Lit(std::mem::take(&mut lit)));
                }
                segs.push(Seg::Range(a, b));
            }
            None => lit.push_str(&rest[..=open + close_rel]),
        }
        rest = &rest[open + close_rel + 1..];
    }
    lit.push_str(rest);
    if !lit.is_empty() {
        segs.push(Seg::Lit(lit));
    }
    segs
}

fn templates(lines: &[String]) -> Vec<Template> {
    let mut out = Vec::new();
    for l in lines.iter().flat_map(|l| l.split('\n')) {
        let segs = compile(l.trim());
        let has_neg = segs.iter().any(|s| matches!(s, Seg::Range(a, _) if *a < 0.0));
        let swap = l.contains("increased") || l.contains("reduced");
        if has_neg && swap {
            let flipped: Vec<Seg> = segs
                .iter()
                .map(|s| match s {
                    Seg::Lit(t) => Seg::Lit(t.replace("increased", "\u{0}").replace("reduced", "increased").replace('\u{0}', "reduced")),
                    r => r.clone(),
                })
                .collect();
            out.push(Template { segs: flipped, negate: true });
        }
        out.push(Template { segs, negate: false });
    }
    out
}

/// Đọc một số ở đầu `s` (cho phép dấu +/-, phần thập phân). Trả (giá trị, số byte đã đọc).
fn take_num(s: &str) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let start_digits = i;
    while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
        i += 1;
    }
    if i == start_digits {
        return None;
    }
    // Không nuốt dấu chấm cuối câu.
    let mut end = i;
    if b[end - 1] == b'.' {
        end -= 1;
    }
    s[..end].parse::<f64>().ok().map(|v| (v, end))
}

/// Khớp cả dòng; trả các giá trị đọc được theo thứ tự khoảng.
fn match_line(t: &Template, line: &str) -> Option<Vec<f64>> {
    let mut rest = line;
    let mut vals = Vec::new();
    for s in &t.segs {
        match s {
            Seg::Lit(l) => rest = rest.strip_prefix(l.as_str())?,
            Seg::Range(..) => {
                let (v, n) = take_num(rest)?;
                vals.push(if t.negate { -v } else { v });
                rest = &rest[n..];
            }
        }
    }
    rest.is_empty().then_some(vals)
}

fn ranges(t: &Template) -> impl Iterator<Item = (f64, f64)> + '_ {
    t.segs.iter().filter_map(|s| match s {
        Seg::Range(a, b) => Some((*a, *b)),
        Seg::Lit(_) => None,
    })
}

fn str_opt(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

fn str_list(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

/// Dòng mẫu explicit của bản ghi: `explicits` + các lựa chọn `choices[section=explicit]`.
fn record_lines(rec: &Value) -> Vec<String> {
    let mut lines = str_list(rec.get("explicits"));
    for c in rec.get("choices").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
        if c.get("section").and_then(Value::as_str).is_some_and(|s| s != "explicit") {
            continue;
        }
        for opt in c.get("options").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
            lines.extend(str_list(Some(opt)));
        }
    }
    lines
}

const EPS: f64 = 1e-6;

/// So `explicits` (dòng thường của món, không khoảng) với bản ghi ExileDB.
pub fn analyze(rec: &Value, explicits: &[String]) -> UniqueInfo {
    let tpl = templates(&record_lines(rec));
    let mut info = UniqueInfo {
        name: str_opt(rec, "name").unwrap_or_default(),
        page: str_opt(rec, "page"),
        source: str_opt(rec, "source"),
        league: str_opt(rec, "league"),
        legacy: rec.get("legacy").and_then(Value::as_bool).unwrap_or(false),
        roll_pct: None,
        matched: 0,
        out_of_range: Vec::new(),
        unmatched: Vec::new(),
    };
    let mut rolls: Vec<f64> = Vec::new();
    for line in explicits.iter().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        // Ưu tiên mẫu mà mọi giá trị nằm trong khoảng.
        let mut best: Option<(bool, Vec<f64>)> = None;
        for t in &tpl {
            let Some(vals) = match_line(t, line) else { continue };
            let rs: Vec<(f64, f64)> = ranges(t).collect();
            let in_range = vals.iter().zip(&rs).all(|(v, (a, b))| *v >= a.min(*b) - EPS && *v <= a.max(*b) + EPS);
            let r: Vec<f64> = vals
                .iter()
                .zip(&rs)
                .filter(|(_, (a, b))| (b - a).abs() > EPS)
                .map(|(v, (a, b))| ((v - a) / (b - a)).clamp(0.0, 1.0) * 100.0)
                .collect();
            if in_range {
                best = Some((true, r));
                break;
            }
            best.get_or_insert((false, r));
        }
        match best {
            Some((true, r)) => {
                info.matched += 1;
                rolls.extend(r);
            }
            Some((false, _)) => {
                info.matched += 1;
                info.out_of_range.push(line.to_string());
            }
            None if !tpl.is_empty() => info.unmatched.push(line.to_string()),
            None => {}
        }
    }
    if !rolls.is_empty() {
        info.roll_pct = Some(rolls.iter().sum::<f64>() / rolls.len() as f64);
    }
    info
}

/// "Drops from Arbiter of Ash in The Burning Monolith" → "Arbiter of Ash". Cắt ở " in " CUỐI vì tên boss có thể chứa
/// " in " ("The King in the Mists in Crux of Nothingness").
pub fn boss_of(source: &str) -> Option<&str> {
    let s = source.strip_prefix("Drops from ")?;
    Some(s.rsplit_once(" in ").map_or(s, |(b, _)| b).trim())
}

/// Không còn rơi: nguồn ExileDB ghi "No longer obtainable". (`legacy` thì khác: Beetlebite legacy vẫn có nguồn rơi.)
pub fn not_obtainable(u: &UniqueInfo) -> bool {
    u.source.as_deref().is_some_and(|s| s.starts_with("No longer obtainable"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rec() -> Value {
        json!({
            "name": "Ab Aeterno", "base": "Grand Cuisses",
            "explicits": [
                "(15\u{2013}30)% increased Movement Speed",
                "(200\u{2013}250)% increased Armour, Evasion and Energy Shield",
                "Dodge Roll avoids all Hits",
                "+(-30\u{2013}30)% to Fire Resistance",
                "(-20\u{2013}20)% reduced Charm Charges gained",
                "Adds (15\u{2013}23) to (28\u{2013}35) Fire Damage"
            ],
            "choices": [], "legacy": false,
            "source": "Drops from Arbiter of Ash in The Burning Monolith", "league": null,
            "page": "https://exiledb.com/uniques/ab-aeterno"
        })
    }
    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn roll_and_match() {
        let u = analyze(&rec(), &s(&["30% increased Movement Speed", "200% increased Armour, Evasion and Energy Shield", "Dodge Roll avoids all Hits"]));
        assert_eq!(u.matched, 3);
        assert!(u.unmatched.is_empty() && u.out_of_range.is_empty());
        assert_eq!(u.roll_pct, Some(50.0)); // 100% và 0%
        assert_eq!(boss_of(u.source.as_deref().unwrap()), Some("Arbiter of Ash"));
        assert_eq!(boss_of("Drops from The King in the Mists in Crux of Nothingness"), Some("The King in the Mists"));
        assert_eq!(boss_of("Drops from Kosis, The Revelation"), Some("Kosis, The Revelation"));
        assert!(!not_obtainable(&u));
    }

    #[test]
    fn signed_and_flipped_and_two_ranges() {
        let u = analyze(&rec(), &s(&["-12% to Fire Resistance", "+30% to Fire Resistance", "10% increased Charm Charges gained", "Adds 23 to 35 Fire Damage"]));
        assert_eq!(u.matched, 4, "{u:?}");
        assert!(u.out_of_range.is_empty());
        // -12 → 30%, +30 → 100%, reduced -10 → 25%, 23/35 → 100%, 100%
        let r = u.roll_pct.unwrap();
        assert!((r - (30.0 + 100.0 + 25.0 + 100.0 + 100.0) / 5.0).abs() < 1e-9, "{r}");
    }

    #[test]
    fn old_version_lines() {
        let u = analyze(&rec(), &s(&["40% increased Movement Speed", "+20 to Strength"]));
        assert_eq!(u.out_of_range, s(&["40% increased Movement Speed"]));
        assert_eq!(u.unmatched, s(&["+20 to Strength"]));
        assert_eq!(u.roll_pct, None);
    }

    #[test]
    fn choices_and_empty_record() {
        let r = json!({"name": "J", "explicits": null, "choices": [{"section": "explicit", "options": [["+(2\u{2013}4)% to Cold Resistance"]]}], "legacy": true, "source": null});
        let u = analyze(&r, &s(&["+3% to Cold Resistance"]));
        assert_eq!((u.matched, u.roll_pct), (1, Some(50.0)));
        assert!(u.legacy && !not_obtainable(&u));
        let gone = json!({"name": "G", "explicits": [], "source": "No longer obtainable"});
        assert!(not_obtainable(&analyze(&gone, &[])));
        let empty = json!({"name": "E", "explicits": null, "choices": []});
        let u = analyze(&empty, &s(&["anything"]));
        assert!(u.unmatched.is_empty() && u.matched == 0);
    }

    /// Chạy thật trên uniques.json của ExileDB: mỗi mẫu điền giá trị thấp phải khớp lại chính nó, roll = 0.
    /// `UNIQUES_JSON=<đường dẫn> cargo test -p poe2-overlay uniques::tests::live_self_match -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_self_match() {
        let p = std::env::var("UNIQUES_JSON").expect("UNIQUES_JSON");
        let d: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let (mut lines, mut bad) = (0, Vec::new());
        for r in d["records"].as_array().unwrap() {
            let fill: Vec<String> = str_list(r.get("explicits"))
                .iter()
                .flat_map(|l| l.split('\n').map(String::from).collect::<Vec<_>>())
                .map(|l| {
                    compile(&l)
                        .iter()
                        .map(|s| match s {
                            Seg::Lit(t) => t.clone(),
                            Seg::Range(a, _) if l.contains(&format!("+({a}")) && *a >= 0.0 => format!("+{a}"),
                            Seg::Range(a, _) => format!("{a}"),
                        })
                        .collect()
                })
                .collect();
            let u = analyze(r, &fill);
            lines += fill.len();
            if !u.unmatched.is_empty() || !u.out_of_range.is_empty() {
                bad.push(format!("{}: {:?} {:?}", u.name, u.unmatched, u.out_of_range));
            }
        }
        println!("{lines} dòng, {} unique lệch", bad.len());
        for b in bad.iter().take(15) {
            println!("  {b}");
        }
        assert!(bad.is_empty());
    }

    #[test]
    fn sentence_full_stop_kept_literal() {
        let r = json!({"name": "D", "explicits": ["Gain (5\u{2013}10) Life per Enemy Killed."]});
        let u = analyze(&r, &s(&["Gain 10 Life per Enemy Killed."]));
        assert_eq!((u.matched, u.roll_pct), (1, Some(100.0)));
    }
}
