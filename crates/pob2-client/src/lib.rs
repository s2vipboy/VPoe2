//! Thin client around the `pob2` CLI. All engine numbers come from its JSON output.

use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use wait_timeout::ChildExt;

/// pob2 refuses arguments longer than this (`POE2-INPUT-TOO-LARGE`).
pub const MAX_ARG_LEN: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum Pob2Error {
    #[error("pob2 not found (set POB2_EXE, add it to PATH, or install under %LOCALAPPDATA%\\pob4agents2\\bin)")]
    NotFound,
    #[error("pob2 {code}: {error}{}", hint.as_deref().map(|h| format!(" (hint: {h})")).unwrap_or_default())]
    Command {
        code: String,
        error: String,
        hint: Option<String>,
    },
    /// The build has effects pob2 does not simulate, and the player has not accepted `key` yet.
    #[error("pob2 does not simulate: {}", effects.join(" | "))]
    Gate { key: String, effects: Vec<String> },
    #[error("pob2 engine failure (exit 5): {stderr}. Hint: run `pob2 status` / `pob2 stop` / `pob2 bootstrap`")]
    Engine { stderr: String },
    #[error("pob2 timed out")]
    Timeout,
    #[error("pob2 printed non-JSON output: {snippet}")]
    BadOutput { snippet: String },
    #[error("argument longer than {MAX_ARG_LEN} characters")]
    ArgTooLong,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl Pob2Error {
    /// Short code for CLI output.
    pub fn code(&self) -> String {
        match self {
            Pob2Error::Command { code, .. } => code.clone(),
            Pob2Error::Gate { .. } => GATE_CODE.into(),
            Pob2Error::Engine { .. } => "ENGINE".into(),
            Pob2Error::Timeout => "TIMEOUT".into(),
            Pob2Error::BadOutput { .. } => "BAD-OUTPUT".into(),
            Pob2Error::NotFound => "NOT-FOUND".into(),
            Pob2Error::ArgTooLong => "ARG-TOO-LONG".into(),
            Pob2Error::Io(_) => "IO".into(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum BuildSource {
    Url(String),
    File(PathBuf),
    Code(String),
}

/// Typed subset of `pob2 diagnose`. Missing fields stay `None`, never 0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagnoseSummary {
    pub dps: Option<f64>,
    pub dps_key: Option<String>,
    pub dps_conservative: Option<f64>,
    pub ehp: Option<f64>,
    pub ehp_conservative: Option<f64>,
    pub phys_max_hit: Option<f64>,
    pub ele_max_hit: Option<f64>,
    pub chaos_max_hit: Option<f64>,
    pub fire_res: Option<f64>,
    pub cold_res: Option<f64>,
    pub lightning_res: Option<f64>,
    pub chaos_res: Option<f64>,
    pub spirit_unreserved: Option<f64>,
    pub level: Option<u32>,
    pub tree_version: Option<String>,
    pub game_patch: Option<String>,
    pub patch_mismatch: Option<bool>,
    pub pob2_version: Option<String>,
    pub red_text_core: Option<u32>,
    pub red_text_required: Option<bool>,
    pub warnings: Vec<String>,
}

pub const DIAGNOSE_FIELDS: &str = "summary.primaryDps,summary.primaryDpsKey,summary.totalEhp,summary.build,summary.defence,summary.warnings,summary.versionStamp,audit.dehydration.scenarios,audit.redTextGate";

fn f64_at(v: &Value, path: &[&str]) -> Option<f64> {
    path.iter()
        .try_fold(v, |c, k| c.get(*k))
        .and_then(Value::as_f64)
}

fn str_at(v: &Value, path: &[&str]) -> Option<String> {
    path.iter()
        .try_fold(v, |c, k| c.get(*k))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn min_opt(it: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let mut out: Option<f64> = None;
    for x in it {
        let x = x?;
        out = Some(out.map_or(x, |o| o.min(x)));
    }
    out
}

/// Map a (possibly projected) `diagnose` JSON into a [`DiagnoseSummary`].
pub fn parse_diagnose(v: &Value) -> DiagnoseSummary {
    let def = ["summary", "defence"];
    let d = |k: &'static str| f64_at(v, &[def[0], def[1], k]);
    let scen = v
        .pointer("/audit/dehydration/scenarios")
        .and_then(Value::as_object);
    let scen_min = |key: &str| -> Option<f64> {
        let s = scen?;
        if s.is_empty() {
            return None;
        }
        min_opt(s.values().map(|x| x.get(key).and_then(Value::as_f64)))
    };
    let ele = min_opt(
        [
            "FireMaximumHitTaken",
            "ColdMaximumHitTaken",
            "LightningMaximumHitTaken",
        ]
        .into_iter()
        .map(d),
    );
    // redTextGate sits at the top level even when projecting; fall back to audit.
    let gate = v
        .get("redTextGate")
        .or_else(|| v.pointer("/audit/redTextGate"));
    let warnings = v
        .pointer("/summary/warnings")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    DiagnoseSummary {
        dps: f64_at(v, &["summary", "primaryDps"]),
        dps_key: str_at(v, &["summary", "primaryDpsKey"]),
        dps_conservative: scen_min("dps"),
        ehp: f64_at(v, &["summary", "totalEhp"]),
        ehp_conservative: scen_min("totalEhp"),
        phys_max_hit: d("PhysicalMaximumHitTaken"),
        ele_max_hit: ele,
        chaos_max_hit: d("ChaosMaximumHitTaken"),
        fire_res: d("FireResist"),
        cold_res: d("ColdResist"),
        lightning_res: d("LightningResist"),
        chaos_res: d("ChaosResist"),
        spirit_unreserved: d("SpiritUnreserved"),
        level: f64_at(v, &["summary", "build", "level"]).map(|x| x as u32),
        tree_version: str_at(v, &["summary", "build", "treeVersion"]),
        game_patch: str_at(v, &["summary", "versionStamp", "gamePatch"]),
        patch_mismatch: v
            .pointer("/summary/versionStamp/patchMismatch")
            .and_then(Value::as_bool),
        pob2_version: str_at(v, &["summary", "versionStamp", "pob2Version"]),
        red_text_core: gate
            .and_then(|g| g.get("coreCount"))
            .and_then(Value::as_u64)
            .map(|x| x as u32),
        red_text_required: gate
            .and_then(|g| g.get("required"))
            .and_then(Value::as_bool),
        warnings,
    }
}

pub const GATE_CODE: &str = "RED_TEXT_GATE_REQUIRED";

/// `(gateKey, effects)` of a red-text gate answer (CLI or daemon RPC envelope); `None` for anything else.
pub fn parse_gate(v: &Value) -> Option<(String, Vec<String>)> {
    if v.get("code").and_then(Value::as_str) != Some(GATE_CODE) {
        return None;
    }
    let key = v.pointer("/details/gateKey")?.as_str()?.to_owned();
    let effects = v
        .pointer("/details/coreSuspects")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let name = s.get("sourceName").and_then(Value::as_str).unwrap_or("");
            let line = s.get("line").and_then(Value::as_str).unwrap_or("");
            // Long probe notes are for developers; the effect name is enough for a player.
            let line = if line.starts_with(name) && !name.is_empty() { "" } else { line };
            match (name.is_empty(), line.is_empty()) {
                (true, true) => None,
                (false, true) => Some(name.to_owned()),
                (true, false) => Some(line.to_owned()),
                _ => Some(format!("{name}: {line}")),
            }
        })
        .collect();
    Some((key, effects))
}

/// Interpret raw pob2 stdout/stderr/exit code. Separated from process spawning for testing.
pub fn interpret_output(
    stdout: &str,
    stderr: &str,
    exit_code: Option<i32>,
) -> Result<Value, Pob2Error> {
    let first = stdout.lines().next().unwrap_or("");
    let parsed: Option<Value> = serde_json::from_str(first).ok();
    if let Some(v) = &parsed {
        if v.get("ok").and_then(Value::as_bool) == Some(false) {
            if let Some((key, effects)) = parse_gate(v) {
                return Err(Pob2Error::Gate { key, effects });
            }
            return Err(Pob2Error::Command {
                code: v.get("code").and_then(Value::as_str).unwrap_or("UNKNOWN").into(),
                error: v.get("error").and_then(Value::as_str).unwrap_or("").into(),
                hint: v.get("hint").and_then(Value::as_str).map(str::to_owned),
            });
        }
    }
    if exit_code == Some(5) {
        return Err(Pob2Error::Engine {
            stderr: stderr.trim().to_owned(),
        });
    }
    parsed.ok_or_else(|| Pob2Error::BadOutput {
        snippet: stdout.chars().take(300).collect(),
    })
}

#[derive(Debug, Clone)]
pub struct Pob2 {
    exe: PathBuf,
    accepted: Vec<String>,
}

impl Pob2 {
    pub fn new(exe: impl Into<PathBuf>) -> Self {
        Pob2 { exe: exe.into(), accepted: Vec::new() }
    }

    /// Gate keys the player has confirmed. Only these are ever sent as `--red-text-ack`.
    pub fn with_accepted(mut self, keys: Vec<String>) -> Self {
        self.accepted = keys;
        self
    }

    pub fn accepted(&self, key: &str) -> bool {
        self.accepted.iter().any(|k| k == key)
    }

    pub fn exe(&self) -> &Path {
        &self.exe
    }

    /// `POB2_EXE`, else `pob2.exe` on `PATH`, else `%LOCALAPPDATA%\pob4agents2\bin\pob2.exe`.
    pub fn locate() -> Result<Self, Pob2Error> {
        if let Some(p) = std::env::var_os("POB2_EXE") {
            let p = PathBuf::from(p);
            if p.is_file() {
                return Ok(Pob2::new(p));
            }
        }
        if let Some(path) = std::env::var_os("PATH") {
            for dir in std::env::split_paths(&path) {
                let c = dir.join("pob2.exe");
                if c.is_file() {
                    return Ok(Pob2::new(c));
                }
            }
        }
        if let Some(la) = std::env::var_os("LOCALAPPDATA") {
            let c = PathBuf::from(la).join("pob4agents2").join("bin").join("pob2.exe");
            if c.is_file() {
                return Ok(Pob2::new(c));
            }
        }
        Err(Pob2Error::NotFound)
    }

    pub fn run(&self, args: &[&str], timeout: Duration) -> Result<Value, Pob2Error> {
        match self.run_once(args, timeout) {
            Err(Pob2Error::Gate { key, .. }) if self.accepted(&key) => {
                let args: Vec<&str> = args.iter().copied().chain(["--red-text-ack", &key]).collect();
                self.run_once(&args, timeout)
            }
            r => r,
        }
    }

    fn run_once(&self, args: &[&str], timeout: Duration) -> Result<Value, Pob2Error> {
        if args.iter().any(|a| a.chars().count() > MAX_ARG_LEN) {
            return Err(Pob2Error::ArgTooLong);
        }
        let mut cmd = Command::new(&self.exe);
        cmd.args(args)
            .arg("--json")
            .arg("--compact")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // Không mở cửa sổ console (gọi từ overlay: console bật lên giành focus, làm cửa sổ Kiểm đồ tự đóng).
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd.spawn()?;
        let mut out = child.stdout.take().expect("piped stdout");
        let mut err = child.stderr.take().expect("piped stderr");
        let t_out = std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = out.read_to_end(&mut b);
            b
        });
        let t_err = std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = err.read_to_end(&mut b);
            b
        });
        let status = match child.wait_timeout(timeout)? {
            Some(s) => s,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Pob2Error::Timeout);
            }
        };
        let stdout = String::from_utf8_lossy(&t_out.join().unwrap_or_default()).into_owned();
        let stderr = String::from_utf8_lossy(&t_err.join().unwrap_or_default()).into_owned();
        interpret_output(&stdout, &stderr, status.code())
    }

    /// Load a build into `slot`. Share codes go through a temp file (`@path`).
    pub fn load(&self, source: &BuildSource, slot: &str) -> Result<Value, Pob2Error> {
        let mut temp: Option<PathBuf> = None;
        let arg = match source {
            BuildSource::Url(u) => u.clone(),
            BuildSource::File(p) => format!("@{}", p.display()),
            BuildSource::Code(c) => {
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let p = std::env::temp_dir()
                    .join(format!("poe2adv-code-{}-{nanos}.txt", std::process::id()));
                std::fs::write(&p, c)?;
                let a = format!("@{}", p.display());
                temp = Some(p);
                a
            }
        };
        let r = self.run(&["load", &arg, "--target", slot], Duration::from_secs(120));
        if let Some(p) = temp {
            let _ = std::fs::remove_file(p);
        }
        r
    }

    pub fn diagnose(&self, slot: &str) -> Result<DiagnoseSummary, Pob2Error> {
        let v = self.run(
            &["diagnose", "--target", slot, "--fields", DIAGNOSE_FIELDS],
            Duration::from_secs(180),
        )?;
        Ok(parse_diagnose(&v))
    }

    /// `what-if tree --tree-node <id>` on `slot`. With `apply` the allocation is kept (undo with [`Pob2::undo`]).
    /// `attribute` is required for "+5 Attribute" nodes (`str|dex|int`).
    pub fn what_if_tree(&self, slot: &str, node: u32, attribute: Option<&str>, apply: bool) -> Result<Value, Pob2Error> {
        let id = node.to_string();
        let mut args = vec!["what-if", "tree", "--target", slot];
        match attribute {
            Some(a) => args.extend(["--attribute-node", &id, "--attribute", a]),
            None => args.extend(["--tree-node", &id]),
        }
        if apply {
            args.push("--apply");
        }
        self.run(&args, Duration::from_secs(120))
    }

    /// Undo the last committed edit on `slot`.
    pub fn undo(&self, slot: &str) -> Result<Value, Pob2Error> {
        self.run(&["undo", "--target", slot], Duration::from_secs(60))
    }
}

/// Relative change (percent) of DPS and EHP in a `what-if tree` answer. Missing stat means "no change reported".
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TreeGain {
    pub dps_pct: f64,
    pub ehp_pct: f64,
}

/// Read the DPS/EHP percent change from a `what-if` JSON (`diff.deltas[]`, falling back to `delta{}` and before/after EHP).
pub fn parse_tree_gain(v: &Value) -> TreeGain {
    let pct_of = |names: &[&str]| -> Option<f64> {
        let deltas = v.pointer("/diff/deltas").and_then(Value::as_array)?;
        names.iter().find_map(|n| {
            deltas
                .iter()
                .find(|d| d.get("stat").and_then(Value::as_str) == Some(n))
                .and_then(|d| d.get("pct").and_then(Value::as_f64))
        })
    };
    let dps = pct_of(&["CombinedDPS", "TotalDPS", "FullDPS"])
        .or_else(|| {
            let d = v.get("delta")?;
            ["CombinedDPS", "TotalDPS"]
                .iter()
                .find_map(|k| d.get(*k).and_then(|x| x.get("deltaPct")).and_then(Value::as_f64))
        })
        .unwrap_or(0.0);
    let ehp = pct_of(&["TotalEHP", "TotalEhp", "EHP"])
        .or_else(|| {
            let b = f64_at(v, &["before", "totalEhp"])?;
            let a = f64_at(v, &["after", "totalEhp"])?;
            (b > 0.0).then(|| (a / b - 1.0) * 100.0)
        })
        .unwrap_or(0.0);
    TreeGain { dps_pct: dps, ehp_pct: ehp }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_text_gate_is_its_own_error() {
        let out = r#"{"ok":false,"code":"RED_TEXT_GATE_REQUIRED","error":"[RED-TEXT-GATE] Blocked","details":{"gateKey":"ab12","coreSuspects":[{"sourceName":"Knight: Lead the Crusade","line":"Skills generate Glory"},{"sourceName":"Runemark","line":"Runemark (Lv18) declares unmapped stats"}]}}"#;
        let Err(Pob2Error::Gate { key, effects }) = interpret_output(out, "", Some(2)) else { panic!() };
        assert_eq!(key, "ab12");
        assert_eq!(effects, ["Knight: Lead the Crusade: Skills generate Glory", "Runemark"]);
        let p = Pob2::new("x").with_accepted(vec!["ab12".into()]);
        assert!(p.accepted("ab12") && !p.accepted("cd34") && !Pob2::new("x").accepted("ab12"));
    }

    fn fx(name: &str) -> String {
        std::fs::read_to_string(format!(
            "{}/tests/fixtures/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    }

    #[test]
    fn parses_projected_fixture() {
        let v = interpret_output(&fx("diagnose_fields.json"), "", Some(0)).unwrap();
        let s = parse_diagnose(&v);
        assert_eq!(s.dps_key.as_deref(), Some("CombinedDPS"));
        assert!((s.dps.unwrap() - 8164197.3697346).abs() < 1e-3);
        assert!((s.dps_conservative.unwrap() - 6140053.488282).abs() < 1e-3);
        assert!((s.ehp_conservative.unwrap() - 14471.883256492).abs() < 1e-6);
        assert_eq!(s.phys_max_hit, Some(7387.0));
        assert_eq!(s.ele_max_hit, Some(14036.0));
        assert_eq!(s.chaos_max_hit, Some(28072.0));
        assert_eq!(s.fire_res, Some(53.0));
        assert_eq!(s.spirit_unreserved, Some(-76.0));
        assert_eq!(s.level, Some(100));
        assert_eq!(s.tree_version.as_deref(), Some("0_5"));
        assert_eq!(s.game_patch.as_deref(), Some("0.5"));
        assert_eq!(s.patch_mismatch, Some(true));
        assert_eq!(s.red_text_core, Some(2));
        assert_eq!(s.red_text_required, Some(true));
        assert_eq!(s.warnings.len(), 2);
    }

    #[test]
    fn full_fixture_parses_core_numbers() {
        let v = interpret_output(&fx("diagnose_full.json"), "", Some(0)).unwrap();
        let s = parse_diagnose(&v);
        assert!(s.dps.is_some());
        assert!(s.ehp.is_some());
    }

    #[test]
    fn missing_fields_stay_none() {
        let s = parse_diagnose(&serde_json::json!({"ok": true}));
        assert_eq!(s, DiagnoseSummary::default());
        assert!(s.dps.is_none() && s.red_text_core.is_none());
    }

    #[test]
    fn command_error_mapped() {
        let e = interpret_output(&fx("error_no_build.json"), "", Some(2)).unwrap_err();
        match e {
            Pob2Error::Command { code, hint, .. } => {
                assert_eq!(code, "POE2-NO-BUILD");
                assert!(hint.unwrap().contains("pob2 load"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn engine_error_exit5() {
        let e = interpret_output("", "boom", Some(5)).unwrap_err();
        assert!(matches!(e, Pob2Error::Engine { ref stderr } if stderr == "boom"));
        assert!(e.to_string().contains("pob2 bootstrap"));
    }

    #[test]
    fn bad_output_snippet_truncated() {
        let long = "x".repeat(1000);
        match interpret_output(&long, "", Some(0)).unwrap_err() {
            Pob2Error::BadOutput { snippet } => assert_eq!(snippet.len(), 300),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn first_line_only() {
        let v = interpret_output("{\"ok\":true}\nhint line\n", "", Some(0)).unwrap();
        assert_eq!(v["ok"], true);
    }

    #[test]
    fn tree_gain_from_diff_and_fallbacks() {
        let v: Value = serde_json::from_str(
            r#"{"diff":{"deltas":[{"stat":"TotalDPS","pct":2.5},{"stat":"TotalEHP","pct":-1.0}]}}"#,
        )
        .unwrap();
        assert_eq!(parse_tree_gain(&v), TreeGain { dps_pct: 2.5, ehp_pct: -1.0 });
        let v: Value = serde_json::from_str(
            r#"{"delta":{"TotalDPS":{"deltaPct":4.0}},"before":{"totalEhp":100.0},"after":{"totalEhp":110.0}}"#,
        )
        .unwrap();
        let g = parse_tree_gain(&v);
        assert_eq!(g.dps_pct, 4.0);
        assert!((g.ehp_pct - 10.0).abs() < 1e-9);
        assert_eq!(parse_tree_gain(&Value::Null), TreeGain::default());
    }

    #[test]
    fn long_arg_rejected() {
        let p = Pob2::new("does-not-matter.exe");
        let long = "a".repeat(MAX_ARG_LEN + 1);
        assert!(matches!(
            p.run(&[&long], Duration::from_secs(1)),
            Err(Pob2Error::ArgTooLong)
        ));
    }

    /// Real pob2 run; gated by POB2_IT=1. Slot "cand1" must be loaded already, or POB2_IT_SOURCE
    /// (URL or @file) must name a build to load into it; otherwise only the error path is checked.
    #[test]
    fn integration_diagnose_cand1() {
        if std::env::var("POB2_IT").as_deref() != Ok("1") {
            return;
        }
        let pob = Pob2::locate().expect("pob2 installed");
        let err = pob.diagnose("nosuchslot").unwrap_err();
        assert!(matches!(err, Pob2Error::Command { ref code, .. } if code == "POE2-NO-BUILD"));
        if let Ok(src) = std::env::var("POB2_IT_SOURCE") {
            let source = match src.strip_prefix('@') {
                Some(p) => BuildSource::File(p.into()),
                None => BuildSource::Url(src),
            };
            pob.load(&source, "cand1").expect("load cand1");
        }
        match pob.diagnose("cand1") {
            Ok(s) => {
                assert!(s.dps.is_some(), "dps missing: {s:?}");
                assert!(s.ehp.is_some());
                assert!(s.red_text_core.is_some());
            }
            Err(Pob2Error::Command { code, .. }) if code == "POE2-NO-BUILD" => {
                eprintln!("cand1 not loaded and POB2_IT_SOURCE unset; skipped diagnose check");
            }
            Err(e) => panic!("diagnose cand1: {e:?}"),
        }
    }
}
