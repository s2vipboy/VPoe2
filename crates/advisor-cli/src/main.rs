use advisor_core::{
    fit, now_rfc3339, parse_plan, parse_rfc3339, render_fit_markdown_vi, Inventory, render_markdown_vi, score, CandidatesFile, Metrics, Requirements,
};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use pob2_client::{BuildSource, DiagnoseSummary, Pob2};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "poe2adv", version, about = "PoE2 build advisor: collect pob2 numbers and rank candidates")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Load each candidate into pob2, diagnose it, and store the metrics in the file.
    Collect {
        #[arg(long)]
        candidates: PathBuf,
        /// Only these candidate ids (repeatable)
        #[arg(long)]
        only: Vec<String>,
    },
    /// Rank candidates against the requirements; Vietnamese markdown on stdout.
    Score {
        #[arg(long)]
        requirements: PathBuf,
        #[arg(long)]
        candidates: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        json: Option<PathBuf>,
    },
    /// Order in which to take passive nodes per level (pob2 scores every step; minutes). Writes `<build-dir>/levels.json`
    /// after each level and continues from it when run again.
    Levels {
        #[arg(long)]
        build_dir: PathBuf,
        /// GGG tree export (apps/overlay/scripts/fetch-tree.mjs)
        #[arg(long, default_value = "apps/overlay/public/tree/tree.json")]
        tree: PathBuf,
        /// Ignore an existing levels.json
        #[arg(long)]
        fresh: bool,
    },
    /// Parse both files and print counts.
    Check {
        #[arg(long)]
        requirements: PathBuf,
        #[arg(long)]
        candidates: PathBuf,
    },
    /// Compare a pob2 craft plan-v2 route with inventory.json; Vietnamese markdown on stdout.
    CraftFit {
        #[arg(long)]
        plan: PathBuf,
        #[arg(long)]
        inventory: PathBuf,
        /// profileId of the route (default: recommendedProfile)
        #[arg(long)]
        route: Option<String>,
        /// Exalted per Divine (default: derived from the route)
        #[arg(long)]
        rate: Option<f64>,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        json: Option<PathBuf>,
        #[arg(long, hide = true)]
        now: Option<String>,
    },
}

fn read_requirements(p: &Path) -> Result<Requirements> {
    let s = std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()))?;
    Requirements::from_json(&s).map_err(|e| anyhow::anyhow!("{}: {e}", p.display()))
}

fn read_candidates(p: &Path) -> Result<CandidatesFile> {
    let s = std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| anyhow::anyhow!("{}: {e}", p.display()))
}

fn to_metrics(s: DiagnoseSummary) -> Metrics {
    Metrics {
        dps: s.dps,
        dps_key: s.dps_key,
        dps_conservative: s.dps_conservative,
        ehp: s.ehp,
        ehp_conservative: s.ehp_conservative,
        phys_max_hit: s.phys_max_hit,
        ele_max_hit: s.ele_max_hit,
        chaos_max_hit: s.chaos_max_hit,
        fire_res: s.fire_res,
        cold_res: s.cold_res,
        lightning_res: s.lightning_res,
        chaos_res: s.chaos_res,
        spirit_unreserved: s.spirit_unreserved,
        level: s.level,
        tree_version: s.tree_version,
        game_patch: s.game_patch,
        pob2_version: s.pob2_version,
        patch_mismatch: s.patch_mismatch.unwrap_or(false),
        red_text_core: s.red_text_core.unwrap_or(0),
        red_text_required: s.red_text_required.unwrap_or(false),
        warnings: s.warnings,
        collected_at: now_rfc3339(),
    }
}

fn source_of(s: &str) -> BuildSource {
    if s.starts_with("http://") || s.starts_with("https://") {
        BuildSource::Url(s.to_owned())
    } else if s.len() < 4096 && Path::new(s).is_file() {
        BuildSource::File(PathBuf::from(s))
    } else {
        BuildSource::Code(s.to_owned())
    }
}

fn write_atomic(path: &Path, text: &str) -> Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn fmt_opt(x: Option<f64>) -> String {
    x.map_or("—".into(), |v| format!("{v:.0}"))
}

fn collect(path: &Path, only: &[String]) -> Result<bool> {
    let mut file = read_candidates(path)?;
    let pob = Pob2::locate()?;
    let mut failed = false;
    for c in &mut file.candidates {
        if !only.is_empty() && !only.contains(&c.id) {
            continue;
        }
        let r = pob
            .load(&source_of(&c.pob_source), &c.id)
            .and_then(|_| pob.diagnose(&c.id));
        match r {
            Ok(s) => {
                let m = to_metrics(s);
                println!(
                    "{}  ok  dps={}  ehp={}",
                    c.id,
                    fmt_opt(m.dps_conservative.or(m.dps)),
                    fmt_opt(m.ehp_conservative.or(m.ehp))
                );
                c.metrics = Some(m);
            }
            Err(e) => {
                failed = true;
                let msg = match &e {
                    pob2_client::Pob2Error::Command { error, .. } => error.clone(),
                    other => other.to_string(),
                };
                println!("{}  FAIL  {}: {}", c.id, e.code(), msg);
            }
        }
    }
    write_atomic(path, &(serde_json::to_string_pretty(&file)? + "\n"))?;
    Ok(!failed)
}

fn levels(build_dir: &Path, tree: &Path, fresh: bool) -> Result<bool> {
    let tree_text = std::fs::read_to_string(tree).with_context(|| format!("cannot read {}", tree.display()))?;
    let (stages, hash, graph) = advisor_core::prepare_levels(build_dir, &tree_text).map_err(|e| anyhow::anyhow!(e))?;
    let quests = advisor_core::default_quest_points();
    let out = build_dir.join("levels.json");
    let resume = if fresh {
        None
    } else {
        std::fs::read_to_string(&out).ok().and_then(|s| serde_json::from_str::<advisor_core::LevelsFile>(&s).ok())
    };
    if let Some(r) = &resume {
        eprintln!("resume: {} levels already in levels.json (hash {})", r.levels.len(), if r.build_hash == hash { "ok" } else { "differs, restart" });
    }
    let plan = advisor_core::Plan { graph: &graph, stages: &stages, quests: &quests, build_hash: hash };
    let mut scorer = advisor_core::Pob2Scorer::new(Pob2::locate()?);
    let t0 = std::time::Instant::now();
    let mut save = |f: &advisor_core::LevelsFile, last: u32| {
        let lv = f.levels.last().map(|l| l.level).unwrap_or(0);
        let n = f.levels.last().map(|l| l.add.len()).unwrap_or(0);
        eprintln!("level {lv}/{last}: +{n} nodes  [{:.0}s]", t0.elapsed().as_secs_f64());
        if let Ok(s) = serde_json::to_string_pretty(f) {
            let _ = write_atomic(&out, &(s + "\n"));
        }
    };
    let f = advisor_core::compute_levels(&plan, &mut scorer, resume, &mut save).map_err(|e| anyhow::anyhow!(e))?;
    write_atomic(&out, &(serde_json::to_string_pretty(&f)? + "\n"))?;
    println!("levels.json: {} levels, {:.0}s", f.levels.len(), t0.elapsed().as_secs_f64());
    Ok(true)
}

fn run() -> Result<bool> {
    match Cli::parse().cmd {
        Cmd::Levels { build_dir, tree, fresh } => levels(&build_dir, &tree, fresh),
        Cmd::Collect { candidates, only } => collect(&candidates, &only),
        Cmd::Score {
            requirements,
            candidates,
            out,
            json,
        } => {
            let req = read_requirements(&requirements)?;
            let cands = read_candidates(&candidates)?.candidates;
            let report = score(&req, &cands);
            let md = render_markdown_vi(&report, &cands);
            match out {
                Some(p) => std::fs::write(&p, &md)?,
                None => print!("{md}"),
            }
            if let Some(j) = json {
                std::fs::write(&j, serde_json::to_string_pretty(&report)? + "\n")?;
            }
            Ok(true)
        }
        Cmd::CraftFit {
            plan,
            inventory,
            route,
            rate,
            out,
            json,
            now,
        } => {
            let read = |p: &Path| {
                std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()))
            };
            let plan = parse_plan(&read(&plan)?)?;
            let inv = Inventory::from_json(&read(&inventory)?)?;
            let now_s = now.unwrap_or_else(now_rfc3339);
            let now_t = parse_rfc3339(&now_s)
                .ok_or_else(|| anyhow::anyhow!("--now is not RFC3339: {now_s}"))?;
            let report = fit(&plan, route.as_deref(), &inv, rate, now_t)?;
            let md = render_fit_markdown_vi(&report);
            match out {
                Some(p) => std::fs::write(&p, &md)?,
                None => print!("{md}"),
            }
            if let Some(j) = json {
                std::fs::write(&j, serde_json::to_string_pretty(&report)? + "\n")?;
            }
            Ok(true)
        }
        Cmd::Check {
            requirements,
            candidates,
        } => {
            read_requirements(&requirements)?;
            let c = read_candidates(&candidates)?;
            let with = c.candidates.iter().filter(|c| c.metrics.is_some()).count();
            println!(
                "requirements OK; {} candidates ({} with metrics)",
                c.candidates.len(),
                with
            );
            Ok(true)
        }
    }
}

fn main() {
    match run() {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("error: {e:#}");
            std::process::exit(1);
        }
    }
}
