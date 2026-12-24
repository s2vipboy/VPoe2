use crate::score::ScoreReport;
use crate::types::Candidate;

fn thousands(x: f64) -> String {
    let n = x.round() as i64;
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn num(x: Option<f64>) -> String {
    x.map_or("—".into(), thousands)
}

fn axis(x: Option<Option<f64>>) -> String {
    x.flatten().map_or("—".into(), |v| format!("{:.1}", v * 10.0))
}

fn cell(s: &str) -> String {
    s.replace('|', "/").replace('\n', " ")
}

pub fn render_markdown_vi(report: &ScoreReport, cands: &[Candidate]) -> String {
    let mut o = String::new();
    o.push_str("| Hạng | Build | Lớp/Ascendancy | Điểm | Sát thương boss | Độ trâu | Dọn map | Leo cấp | Dễ chơi | DPS (pob2) | EHP (pob2) | Ghi chú |\n");
    o.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let mut version: Option<String> = None;
    for (i, r) in report.ranked.iter().enumerate() {
        let c = cands.iter().find(|c| c.id == r.id);
        let m = c.and_then(|c| c.metrics.as_ref());
        if version.is_none() {
            version = m.and_then(|m| m.pob2_version.clone());
        }
        let cls = c
            .map(|c| format!("{} / {}", c.class, c.ascendancy))
            .unwrap_or_else(|| "—".into());
        let ax = |k: &str| axis(r.axes.get(k).copied());
        o.push_str(&format!(
            "| {} | {} | {} | {:.1} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            i + 1,
            cell(&r.name),
            cell(&cls),
            r.total,
            ax("boss_damage"),
            ax("survivability"),
            ax("clear_speed"),
            ax("league_start"),
            ax("simplicity"),
            num(m.and_then(|m| m.dps_conservative.or(m.dps))),
            num(m.and_then(|m| m.ehp_conservative.or(m.ehp))),
            cell(&r.flags.join("; ")),
        ));
    }
    if !report.excluded.is_empty() {
        o.push_str("\nBị loại:\n");
        for (id, why) in &report.excluded {
            let name = cands
                .iter()
                .find(|c| &c.id == id)
                .map_or(id.as_str(), |c| c.name.as_str());
            o.push_str(&format!("- {name} ({id}): {why}\n"));
        }
    }
    o.push_str(&format!(
        "\nSố liệu DPS/EHP lấy từ pob2 {}; Dọn map/Leo cấp/Dễ chơi do Claude chấm từ hướng dẫn.\n",
        version.as_deref().unwrap_or("—")
    ));
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousand_separators() {
        assert_eq!(thousands(8_164_197.4), "8,164,197");
        assert_eq!(thousands(999.0), "999");
        assert_eq!(thousands(1000.0), "1,000");
        assert_eq!(num(None), "—");
    }
}
