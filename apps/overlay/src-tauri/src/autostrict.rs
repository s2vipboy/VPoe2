// SPDX-License-Identifier: GPL-3.0-or-later
//! Filter tự chặt dần (spec 36 §6): ghép nhiều mức của NeverSink vào một file, chia theo AreaLevel. Thuần, không I/O.

/// Một chặng: file NeverSink và khoảng AreaLevel dùng nó (`to` = None: không giới hạn trên).
pub struct Stage<'a> {
    pub src: &'a str,
    pub from: u32,
    pub to: Option<u32>,
}

struct Raw<'a> {
    /// Chữ và comment đứng trước khối.
    pre: &'a str,
    /// Dòng `Show`/`Hide` và các dòng thân.
    text: &'a str,
    /// Khối bị tắt (cả khối bị comment).
    off: bool,
    /// Phần nhãn sau `Show`/`Hide`.
    key: &'a str,
}

/// `Show …`/`Hide …` (hoặc `#Show …`) → (bị tắt, nhãn). Comment thường (`# Show …`) không tính.
fn head(line: &str) -> Option<(bool, &str)> {
    let off = line.starts_with('#');
    let l = if off { &line[1..] } else { line };
    let rest = l.strip_prefix("Show").or_else(|| l.strip_prefix("Hide"))?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| (off, rest.trim()))
}

fn split(src: &str) -> (Vec<Raw<'_>>, &str) {
    let mut out = Vec::new();
    let (mut pre_at, mut at) = (0, 0);
    let mut lines = src.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        let start = at;
        at += line.len();
        let Some((off, key)) = head(line) else { continue };
        while let Some(l) = lines.peek() {
            let body = if off { l.starts_with("#\t") } else { l.starts_with(['\t', ' ']) || l.starts_with("#\t") };
            if !body || l.trim().is_empty() {
                break;
            }
            at += l.len();
            lines.next();
        }
        out.push(Raw { pre: &src[pre_at..start], text: &src[start..at], off, key });
        pre_at = at;
    }
    (out, &src[pre_at..])
}

/// Ghép các chặng thành một filter: khối giống nhau giữ nguyên, khối khác nhau chia theo `AreaLevel`.
pub fn merge(stages: &[Stage]) -> Result<String, String> {
    let changed = |why: String| format!("NeverSink đổi cấu trúc filter nên chưa ghép được các mức ({why}). Hãy chọn một mức lọc cố định.");
    let first = stages.first().ok_or("chưa chọn mức lọc")?;
    let nl = if first.src.contains("\r\n") { "\r\n" } else { "\n" };
    let parts: Vec<_> = stages.iter().map(|s| split(s.src)).collect();
    let (base, tail) = &parts[0];
    if base.is_empty() {
        return Err(changed("không thấy khối nào".into()));
    }
    for (other, _) in &parts[1..] {
        if other.len() != base.len() {
            return Err(changed(format!("số khối {} và {}", base.len(), other.len())));
        }
        if let Some((a, b)) = base.iter().zip(other).find(|(a, b)| a.key != b.key) {
            return Err(changed(format!("khối '{}' và '{}'", a.key, b.key)));
        }
    }
    let levels: Vec<String> = stages
        .iter()
        .map(|s| {
            let name = s.src.lines().find_map(|l| l.strip_prefix("# TYPE:")).map_or("?", str::trim);
            let range = s.to.map_or(format!("{}+", s.from), |to| format!("{}-{to}", s.from));
            format!("{name} (area {range})")
        })
        .collect();
    let mut out = format!("# [VPoe2] Merged NeverSink levels by AreaLevel: {}{nl}", levels.join(", "));
    for (i, raw) in base.iter().enumerate() {
        out.push_str(raw.pre);
        let variants: Vec<Option<&str>> = parts.iter().map(|p| (!p.0[i].off).then(|| p.0[i].text.trim_end())).collect();
        if parts.iter().all(|p| p.0[i].text.trim_end() == raw.text.trim_end()) {
            out.push_str(raw.text);
            continue;
        }
        let mut start = 0;
        let mut wrote = false;
        while start < stages.len() {
            let mut end = start;
            while end + 1 < stages.len() && variants[end + 1] == variants[start] {
                end += 1;
            }
            if let Some(text) = variants[start] {
                if wrote {
                    out.push_str(nl);
                }
                wrote = true;
                let mut lines = text.lines();
                out.push_str(lines.next().unwrap_or(""));
                out.push_str(nl);
                if stages[start].from > 1 {
                    out.push_str(&format!("\tAreaLevel >= {}{nl}", stages[start].from));
                }
                if let Some(to) = stages[end].to {
                    out.push_str(&format!("\tAreaLevel <= {to}{nl}"));
                }
                for l in lines {
                    out.push_str(l);
                    out.push_str(nl);
                }
            }
            start = end + 1;
        }
    }
    out.push_str(tail);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three(a: &str, b: &str, c: &str) -> Result<String, String> {
        merge(&[Stage { src: a, from: 1, to: Some(64) }, Stage { src: b, from: 65, to: Some(74) }, Stage { src: c, from: 75, to: None }])
    }

    const A: &str = "# TYPE: A\n\n# Show is a word in this comment\nShow # one !a\n\tSetFontSize 45\n\nShow # two !b\n\tRarity Normal\n\n#Show # three !c\n#\tSetFontSize 30\n\n# end\n";

    #[test]
    fn same_blocks_stay() {
        let out = three(A, A, A).unwrap();
        assert!(out.starts_with("# [VPoe2] Merged NeverSink levels by AreaLevel: A (area 1-64), A (area 65-74), A (area 75+)\n"));
        assert!(out.ends_with(A));
    }

    #[test]
    fn splits_by_area() {
        // Khối two: Show → Show → Hide. Khối three: tắt → bật → bật.
        let b = A.replace("#Show # three !c\n#\t", "Show # three !c\n\t");
        let c = b.replace("Show # two", "Hide # two");
        let out = three(A, &b, &c).unwrap();
        assert!(out.contains("Show # two !b\n\tAreaLevel <= 74\n\tRarity Normal\n\nHide # two !b\n\tAreaLevel >= 75\n\tRarity Normal\n"), "{out}");
        assert!(out.contains("Show # three !c\n\tAreaLevel >= 65\n\tSetFontSize 30\n\n# end\n"), "{out}");
        assert_eq!(out.matches("three").count(), 1);
        // Tắt ở chặng giữa: hai đoạn rời.
        let mid = b.replace("Show # three !c\n\t", "#Show # three !c\n#\t");
        let out = three(&b, &mid, &b).unwrap();
        assert!(out.contains("Show # three !c\n\tAreaLevel <= 64\n\tSetFontSize 30\n\nShow # three !c\n\tAreaLevel >= 75\n\tSetFontSize 30\n"), "{out}");
    }

    #[test]
    fn different_structure_is_an_error() {
        let renamed = A.replace("two !b", "other !b");
        assert!(three(A, &renamed, A).unwrap_err().contains("NeverSink đổi cấu trúc filter"));
        let fewer = A.replace("Show # one !a\n\tSetFontSize 45\n", "");
        assert!(three(A, A, &fewer).is_err());
        assert!(three("# trống\n", A, A).is_err());
    }

    #[test]
    fn keeps_crlf() {
        let a = A.replace('\n', "\r\n");
        let c = a.replace("Show # two", "Hide # two");
        let out = three(&a, &a, &c).unwrap();
        assert_eq!(out.matches('\n').count(), out.matches("\r\n").count());
        assert!(out.contains("Hide # two !b\r\n\tAreaLevel >= 75\r\n"));
    }

    /// Bộ đọc riêng của test: các khối đang bật bắt được ở `area`, bỏ dòng AreaLevel.
    fn active(src: &str, area: u32) -> Vec<String> {
        let mut blocks: Vec<Vec<&str>> = Vec::new();
        let mut open = false;
        for l in src.lines() {
            if l.starts_with("Show") || l.starts_with("Hide") {
                blocks.push(vec![l.trim_end()]);
                open = true;
            } else if open && l.starts_with('\t') {
                blocks.last_mut().unwrap().push(l.trim_end());
            } else {
                open = false;
            }
        }
        let holds = |l: &str| {
            let Some(rest) = l.trim().strip_prefix("AreaLevel ") else { return true };
            let mut w = rest.split_whitespace();
            let a = w.next().unwrap();
            let (op, n) = match a.parse::<u32>() {
                Ok(n) => ("=", n),
                Err(_) => (a, w.next().unwrap().parse().unwrap()),
            };
            match op {
                ">=" => area >= n,
                "<=" => area <= n,
                ">" => area > n,
                "<" => area < n,
                _ => area == n,
            }
        };
        blocks
            .into_iter()
            .filter(|b| b.iter().all(|l| holds(l)))
            .map(|b| b.into_iter().filter(|l| !l.trim().starts_with("AreaLevel ")).collect::<Vec<_>>().join("\n"))
            .collect()
    }

    /// File thật của NeverSink: `NS_DIR` chứa `1-REGULAR.filter`…`5-UBER-STRICT.filter`.
    #[test]
    #[ignore]
    fn real_files() {
        let dir = std::path::PathBuf::from(std::env::var("NS_DIR").unwrap());
        let files: Vec<String> = ["1-REGULAR", "2-SEMI-STRICT", "3-STRICT", "4-VERY-STRICT", "5-UBER-STRICT"]
            .iter()
            .map(|n| std::fs::read_to_string(dir.join(format!("{n}.filter"))).unwrap())
            .collect();
        for pick in [[1, 2, 3], [0, 2, 4], [4, 0, 1], [2, 2, 2]] {
            let [a, b, c] = pick.map(|i: usize| files[i].as_str());
            let out = three(a, b, c).unwrap();
            for area in 1..=100 {
                let want = if area <= 64 { a } else if area <= 74 { b } else { c };
                let (got, want) = (active(&out, area), active(want, area));
                assert!(!want.is_empty());
                assert_eq!(got, want, "mức {pick:?}, area {area}");
            }
            println!("mức {:?}: {} byte (một file gốc {} byte)", pick.map(|i| i + 1), out.len(), a.len());
        }
    }
}
