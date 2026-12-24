// SPDX-License-Identifier: GPL-3.0-or-later
//! Nhật ký map (spec 32): đọc lại cả Client.txt, gom thành từng lượt chạy. Chỉ đọc, không lưu, không trả tên nhân vật.

use crate::clientlog::{area_kind, generated_area, split_line, timestamp, ts_secs, AreaKind, LogParser, OPENING};
use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Vùng dưới level này là đường campaign, không phải endgame.
const ENDGAME_LEVEL: u32 = 65;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub name: String,
    pub code: String,
    pub level: u32,
    /// false = Trial, điểm Conquerors… (không phải map).
    pub map: bool,
    pub at: String,
    /// Tổng thời gian ở bên trong, không tính lúc ra hideout.
    pub seconds: i64,
    pub deaths: u32,
    #[serde(skip)]
    seed: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeathAt {
    pub at: String,
    pub zone: String,
    pub level: Option<u32>,
    /// Chết ngoài mọi lượt chạy: lúc đi campaign.
    pub campaign: bool,
}

/// `runs`, `deaths`: mới nhất trước.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Journal {
    /// Dòng đầu tiên của log: nhật ký chỉ có từ đây.
    pub since: Option<String>,
    pub runs: Vec<Run>,
    pub deaths: Vec<DeathAt>,
}

#[derive(Default)]
struct Builder {
    parser: LogParser,
    out: Journal,
    /// (vị trí trong `out.runs`, giây bắt đầu ở bên trong).
    open: Option<(usize, i64)>,
    /// Lượt vừa mở, đang chờ tên vùng.
    unnamed: Option<usize>,
    last_ts: Option<String>,
}

impl Builder {
    fn feed(&mut self, raw: &str) {
        let Some(line) = split_line(raw) else {
            // Dòng mở file không có phần `[.. Client N]`. Phiên cũ kết thúc ở dòng log trước đó.
            if raw.contains(OPENING) && timestamp(raw).is_some() {
                self.leave_at_last();
                self.parser.feed_line(raw);
            }
            return;
        };
        if self.out.since.is_none() {
            self.out.since = Some(line.ts.clone());
        }
        if line.body.starts_with(OPENING) {
            self.leave_at_last();
        }
        let deaths = self.parser.session.deaths;
        self.parser.feed_line(raw);
        if self.parser.session.deaths > deaths {
            self.died(&line.ts);
        }
        if let Some((level, code, seed)) = line.body.strip_prefix("Generating level ").and_then(generated_area) {
            self.enter(level, code, seed, &line.ts);
        } else if line.body.starts_with("[SCENE] Set Source [") {
            if line.body.ends_with("[(unknown)]") {
                self.leave(&line.ts); // màn đăng nhập / chọn nhân vật
            } else if let (Some(i), Some(zone)) = (self.unnamed, &self.parser.state.zone) {
                self.out.runs[i].name = zone.clone();
                self.unnamed = None;
            }
        }
        self.last_ts = Some(line.ts);
    }

    fn died(&mut self, ts: &str) {
        if let Some((i, _)) = self.open {
            self.out.runs[i].deaths += 1;
        }
        let st = &self.parser.state;
        let zone = st.zone.clone().or_else(|| st.area_code.clone()).unwrap_or_default();
        self.out.deaths.push(DeathAt { at: ts.to_owned(), zone, level: st.area_level, campaign: self.open.is_none() });
    }

    fn enter(&mut self, level: u32, code: &str, seed: u64, ts: &str) {
        self.unnamed = None;
        let kind = area_kind(code);
        if kind == AreaKind::Outside || level < ENDGAME_LEVEL {
            self.leave(ts);
            return;
        }
        if let Some((i, _)) = self.open {
            let r = &self.out.runs[i];
            let same = r.code == code && r.seed == seed; // hồi sinh: game nạp lại đúng vùng đó
            let inside = kind == AreaKind::Sub && (r.map || same_group(&r.code, code));
            if same || inside {
                return;
            }
        }
        self.leave(ts);
        let Some(now) = ts_secs(ts) else { return };
        let i = self.out.runs.iter().rposition(|r| r.code == code && r.seed == seed).unwrap_or_else(|| {
            self.out.runs.push(Run {
                name: code.to_owned(),
                code: code.to_owned(),
                level,
                map: kind == AreaKind::Map,
                at: ts.to_owned(),
                seconds: 0,
                deaths: 0,
                seed,
            });
            self.unnamed = Some(self.out.runs.len() - 1);
            self.out.runs.len() - 1
        });
        self.open = Some((i, now));
    }

    fn leave(&mut self, ts: &str) {
        if let (Some((i, from)), Some(now)) = (self.open.take(), ts_secs(ts)) {
            self.out.runs[i].seconds += (now - from).max(0);
        }
    }

    fn leave_at_last(&mut self) {
        if let Some(ts) = self.last_ts.clone() {
            self.leave(&ts);
        }
    }

    fn finish(mut self) -> Journal {
        self.leave_at_last();
        self.out.runs.sort_by(|a, b| b.at.cmp(&a.at));
        self.out.deaths.reverse();
        self.out
    }
}

/// `Sanctum_1_Foyer_1`, `Sanctum_2_Foyer_3`: các tầng của cùng một Trial.
fn same_group(a: &str, b: &str) -> bool {
    a.starts_with("Sanctum_") && b.starts_with("Sanctum_")
}

/// Đọc cả file (~8 MB, khoảng 0,1 giây): gọi ngoài luồng giao diện.
pub fn read(path: &Path) -> Result<Journal, String> {
    let f = std::fs::File::open(path).map_err(|e| format!("không mở được {}: {e}", path.display()))?;
    let mut r = BufReader::new(f);
    let mut b = Builder::default();
    let mut buf = Vec::new();
    while r.read_until(b'\n', &mut buf).map_err(|e| e.to_string())? > 0 {
        b.feed(&String::from_utf8_lossy(&buf));
        buf.clear();
    }
    Ok(b.finish())
}

#[tauri::command]
pub async fn map_journal(state: tauri::State<'_, crate::AppState>) -> Result<Journal, String> {
    let path = state.config.lock().unwrap().client_log_path.clone().ok_or("chưa đặt đường dẫn Client.txt (mở ⚙ → Game)")?;
    tauri::async_runtime::spawn_blocking(move || read(Path::new(&path))).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(lines: &[(&str, &str)]) -> Journal {
        let mut b = Builder::default();
        for (t, body) in lines {
            let head = if body.starts_with("*****") { "" } else { "1 a [INFO Client 1] " };
            b.feed(&format!("2026/12/20 {t} {head}{body}\r\n"));
        }
        b.finish()
    }
    fn run<'a>(j: &'a Journal, name: &str) -> &'a Run {
        j.runs.iter().find(|r| r.name == name).unwrap()
    }
    const HERO: (&str, &str) = ("10:00:00", ": Hero (Mercenary) is now level 80");
    const HIDEOUT: &str = r#"Generating level 65 area "HideoutCanal" with seed 1"#;
    const HIVE: &str = r#"Generating level 71 area "MapHive" with seed 9"#;

    #[test]
    fn respawn_and_reenter_are_one_run() {
        let j = build(&[
            HERO,
            ("10:00:00", HIVE), ("10:00:01", "[SCENE] Set Source [(null)]"), ("10:00:01", "[SCENE] Set Source [Hive]"),
            ("10:02:00", ": Hero has been slain."), ("10:02:05", HIVE), ("10:02:06", "[SCENE] Set Source [Hive]"),
            ("10:03:00", ": Friend has been slain."),
            ("10:04:00", HIDEOUT), ("10:04:01", "[SCENE] Set Source [Canal Hideout]"),
            ("10:09:00", HIVE), ("10:09:01", "[SCENE] Set Source [Hive]"), ("10:10:00", ": Hero has been slain."),
            ("10:11:00", HIDEOUT),
        ]);
        assert_eq!(j.runs.len(), 1);
        let r = run(&j, "Hive");
        assert_eq!((r.seconds, r.deaths, r.level, r.map), (6 * 60, 2, 71, true));
        assert_eq!(r.at, "2026/12/20 10:00:00");
        assert_eq!(j.deaths.iter().map(|d| d.zone.as_str()).collect::<Vec<_>>(), ["Hive", "Hive"]);
        assert_eq!(j.since.as_deref(), Some("2026/12/20 10:00:00"));
    }

    #[test]
    fn sub_area_belongs_to_map() {
        let j = build(&[
            HERO,
            ("10:00:00", HIVE), ("10:00:01", "[SCENE] Set Source [Hive]"),
            ("10:05:00", r#"Generating level 71 area "Abyss_Depths2" with seed 4"#), ("10:05:01", "[SCENE] Set Source [Abyssal Depths]"),
            ("10:06:00", ": Hero has been slain."),
            ("10:07:00", HIVE), ("10:08:00", HIDEOUT),
        ]);
        assert_eq!(j.runs.len(), 1);
        assert_eq!((run(&j, "Hive").seconds, run(&j, "Hive").deaths), (8 * 60, 1));
        assert_eq!((j.deaths[0].zone.as_str(), j.deaths[0].campaign), ("Abyssal Depths", false));
    }

    #[test]
    fn trial_floors_are_one_run_and_not_a_map() {
        let j = build(&[
            ("10:00:00", r#"Generating level 71 area "Sanctum_1_Foyer_1" with seed 1"#), ("10:00:01", "[SCENE] Set Source [Trial of the Sekhemas]"),
            ("10:10:00", r#"Generating level 72 area "Sanctum_2_Foyer_3" with seed 2"#), ("10:10:01", "[SCENE] Set Source [Trial of the Sekhemas]"),
            ("10:20:00", HIVE), ("10:20:01", "[SCENE] Set Source [Hive]"),
            ("10:21:00", r#"Generating level 71 area "MapCreek" with seed 3"#), ("10:21:01", "[SCENE] Set Source [Creek]"),
            ("10:25:00", HIDEOUT),
        ]);
        assert_eq!(j.runs.iter().map(|r| (r.name.as_str(), r.seconds, r.map)).collect::<Vec<_>>(),
            [("Creek", 240, true), ("Hive", 60, true), ("Trial of the Sekhemas", 1200, false)]);
    }

    #[test]
    fn quitting_inside_a_map_stops_the_clock() {
        let j = build(&[
            HERO,
            ("10:00:00", HIVE), ("10:00:01", "[SCENE] Set Source [Hive]"), ("10:03:00", "[WINDOW] Lost focus"),
            ("18:00:00", "***** LOG FILE OPENING *****"),
            ("18:01:00", HIVE), ("18:01:01", "[SCENE] Set Source [Hive]"),
            ("18:02:00", "[SCENE] Set Source [(unknown)]"), ("18:30:00", "x"),
        ]);
        assert_eq!((j.runs.len(), run(&j, "Hive").seconds), (1, 4 * 60));
    }

    #[test]
    fn campaign_counts_deaths_only() {
        let j = build(&[
            HERO,
            ("10:00:00", r#"Generating level 44 area "Conquerors_Picts_Village" with seed 4"#), ("10:00:01", "[SCENE] Set Source [Foreboding Village]"),
            ("10:01:00", ": Hero has been slain."),
            ("10:02:00", r#"Generating level 66 area "G4_8" with seed 4"#), ("10:02:01", "[SCENE] Set Source [Somewhere]"),
        ]);
        assert!(j.runs.is_empty());
        assert_eq!((j.deaths[0].zone.as_str(), j.deaths[0].level, j.deaths[0].campaign), ("Foreboding Village", Some(44), true));
    }

    /// Log thật, không in tên nhân vật: `CLIENT_TXT=... cargo test -p poe2-overlay real_journal -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_journal() {
        let t = std::time::Instant::now();
        let j = read(Path::new(&std::env::var("CLIENT_TXT").expect("đặt CLIENT_TXT"))).unwrap();
        println!("ms={} since={:?} runs={} maps={} deaths={} campaign={}", t.elapsed().as_millis(), j.since, j.runs.len(), j.runs.iter().filter(|r| r.map).count(), j.deaths.len(), j.deaths.iter().filter(|d| d.campaign).count());
        for r in &j.runs {
            println!("{} {} lv{} {}:{:02} chết {} {}", r.at, r.name, r.level, r.seconds / 60, r.seconds % 60, r.deaths, if r.map { "" } else { &r.code });
        }
    }
}
