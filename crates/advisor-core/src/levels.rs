//! Spec 24 G: order in which to take passive nodes level by level, between the build's milestone trees
//! (`builds/<build>/milestones/L*.xml`) and its final tree. Pure planning logic; every number
//! (DPS/EHP change per node) comes from a [`Scorer`], which in production is pob2 (`Pob2Scorer`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// Change (percent) of DPS and EHP when one node is added.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Gain {
    pub dps_pct: f64,
    pub ehp_pct: f64,
}

impl Gain {
    /// "balanced" metric: DPS and EHP weigh the same.
    pub fn score(&self) -> f64 {
        self.dps_pct + self.ehp_pct
    }
}

/// What the planner needs from the engine. The loaded state always equals the nodes taken so far.
pub trait Scorer {
    /// Load a PoB XML whose `<Spec nodes>` is the current allocation.
    fn load(&mut self, xml: &str) -> Result<(), String>;
    /// Gain of adding `node` (adjacent to the allocation). `None`: the engine cannot evaluate it.
    fn probe(&mut self, node: u32) -> Result<Option<Gain>, String>;
    /// Keep `node` in the engine state. `false`: refused (the planner reloads before the next level).
    fn commit(&mut self, node: u32) -> Result<bool, String>;
    /// Revert the last `n` commits.
    fn undo(&mut self, n: usize) -> Result<(), String>;
    /// (DPS, EHP) of the current state.
    fn totals(&mut self) -> Result<(Option<f64>, Option<f64>), String>;
}

// ---------------------------------------------------------------- tree graph

#[derive(Debug, Clone)]
pub struct NodeInfo {
    pub name: String,
    pub kind: String,
    pub asc: bool,
}

/// Undirected passive tree graph (edges taken from GGG's `out` lists).
#[derive(Debug, Clone, Default)]
pub struct TreeGraph {
    adj: BTreeMap<u32, BTreeSet<u32>>,
    info: HashMap<u32, NodeInfo>,
}

impl TreeGraph {
    pub fn add_node(&mut self, id: u32, name: &str, kind: &str, asc: bool) {
        self.adj.entry(id).or_default();
        self.info.insert(id, NodeInfo { name: name.into(), kind: kind.into(), asc });
    }

    pub fn add_edge(&mut self, a: u32, b: u32) {
        self.adj.entry(a).or_default().insert(b);
        self.adj.entry(b).or_default().insert(a);
    }

    /// `public/tree/tree.json` (see `apps/overlay/scripts/fetch-tree.mjs`). `class_id` applies the class overrides to names.
    pub fn from_tree_json(v: &Value, class_id: Option<u32>) -> Result<Self, String> {
        let nodes = v.get("nodes").and_then(Value::as_object).ok_or("tree.json: missing nodes")?;
        let mut g = TreeGraph::default();
        let ops = class_id.and_then(|c| {
            v.get("classes")?
                .as_array()?
                .iter()
                .find(|x| x.get("index").and_then(Value::as_u64) == Some(c as u64))?
                .get("op")?
                .as_object()
                .cloned()
        });
        let overrides = v.get("overrides").and_then(Value::as_object);
        for (k, n) in nodes {
            let Ok(id) = k.parse::<u32>() else { continue };
            let mut name = n.get("n").and_then(Value::as_str).unwrap_or("").to_string();
            if let (Some(ops), Some(ov)) = (&ops, overrides) {
                if let Some(nid) = ops.get(k).and_then(Value::as_u64) {
                    if let Some(on) = ov.get(&nid.to_string()).and_then(|o| o.get("n")).and_then(Value::as_str) {
                        name = on.to_string();
                    }
                }
            }
            let kind = n.get("k").and_then(Value::as_str).unwrap_or("normal");
            g.add_node(id, &name, kind, n.get("a").is_some());
            if let Some(out) = n.get("out").and_then(Value::as_array) {
                for o in out.iter().filter_map(|o| o.as_str().and_then(|s| s.parse::<u32>().ok())) {
                    g.add_edge(id, o);
                }
            }
        }
        Ok(g)
    }

    pub fn info(&self, id: u32) -> Option<&NodeInfo> {
        self.info.get(&id)
    }

    pub fn name(&self, id: u32) -> String {
        self.info.get(&id).map(|i| i.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("#{id}"))
    }

    pub fn is_asc(&self, id: u32) -> bool {
        self.info.get(&id).is_some_and(|i| i.asc)
    }

    pub fn is_class_start(&self, id: u32) -> bool {
        self.info.get(&id).is_some_and(|i| i.kind == "classStart")
    }

    fn is_goal(&self, id: u32) -> bool {
        self.info.get(&id).is_some_and(|i| matches!(i.kind.as_str(), "notable" | "keystone"))
    }

    fn neighbors(&self, id: u32) -> impl Iterator<Item = u32> + '_ {
        self.adj.get(&id).into_iter().flat_map(|s| s.iter().copied())
    }
}

/// Multi-source BFS from `taken` through `targets`: for each reachable target, the path (first step ... target).
pub fn target_paths(g: &TreeGraph, taken: &BTreeSet<u32>, targets: &BTreeSet<u32>) -> BTreeMap<u32, Vec<u32>> {
    let mut parent: BTreeMap<u32, u32> = BTreeMap::new(); // target -> predecessor (0 = in taken)
    let mut q: VecDeque<u32> = VecDeque::new();
    for &t in taken {
        for n in g.neighbors(t) {
            if targets.contains(&n) && !parent.contains_key(&n) {
                parent.insert(n, 0);
                q.push_back(n);
            }
        }
    }
    while let Some(c) = q.pop_front() {
        for n in g.neighbors(c) {
            if targets.contains(&n) && !parent.contains_key(&n) {
                parent.insert(n, c);
                q.push_back(n);
            }
        }
    }
    parent
        .keys()
        .map(|&t| {
            let mut p = vec![t];
            let mut c = t;
            while let Some(&pr) = parent.get(&c) {
                if pr == 0 {
                    break;
                }
                p.push(pr);
                c = pr;
            }
            p.reverse();
            (t, p)
        })
        .collect()
}

/// Targets adjacent to the taken set.
pub fn adjacent_candidates(g: &TreeGraph, taken: &BTreeSet<u32>, targets: &BTreeSet<u32>) -> Vec<u32> {
    targets
        .iter()
        .copied()
        .filter(|&t| g.neighbors(t).any(|n| taken.contains(&n)))
        .collect()
}

// ---------------------------------------------------------------- points

/// Passive points available at `level`: 1 per level from Lv2 plus quest rewards given at or below that level.
pub fn available_points(quests: &[(u32, u32)], level: u32) -> u32 {
    level.saturating_sub(1) + quests.iter().filter(|(l, _)| *l <= level).map(|(_, p)| p).sum::<u32>()
}

/// Quest passive-point rewards `(area level, points)` from `apps/overlay/src/data/campaign.json`
/// (PoB2 QuestRewards). An area without a level (town) takes the lowest level of its act.
pub fn quest_points_from_campaign(v: &Value) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for act in v.get("acts").and_then(Value::as_array).into_iter().flatten() {
        let areas = act.get("areas").and_then(Value::as_array).cloned().unwrap_or_default();
        let min_lv = areas.iter().filter_map(|a| a.get("level").and_then(Value::as_u64)).min();
        for a in &areas {
            let lv = a.get("level").and_then(Value::as_u64).or(min_lv);
            for r in a.get("rewards").and_then(Value::as_array).into_iter().flatten() {
                if r.get("kind").and_then(Value::as_str) != Some("passive") {
                    continue;
                }
                let label = r.get("label").and_then(Value::as_str).unwrap_or("");
                let digits: String = label.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
                let pts = digits.parse::<u32>().unwrap_or(1);
                if let Some(lv) = lv {
                    out.push((lv as u32, pts));
                }
            }
        }
    }
    out.sort();
    out
}

/// `campaign.json` embedded at build time.
pub fn default_quest_points() -> Vec<(u32, u32)> {
    let raw = include_str!("../../../apps/overlay/src/data/campaign.json");
    serde_json::from_str::<Value>(raw).map(|v| quest_points_from_campaign(&v)).unwrap_or_default()
}

// ---------------------------------------------------------------- PoB XML helpers

fn spec_nodes_range(xml: &str) -> Option<(usize, usize)> {
    let s = xml.find("<Spec ")?;
    let end = s + xml[s..].find('>')?;
    let a = s + xml[s..end].find("nodes=\"")? + "nodes=\"".len();
    let b = a + xml[a..].find('"')?;
    Some((a, b))
}

/// Campaign rewards that PoB2 0.27+ writes as passive nodes (`isQuestReward` in its tree, `QuestFlagReward…` in GGG's).
/// They cost no point and connect to nothing.
const QUEST_NODES: [u32; 19] = [
    7753, 7855, 9654, 14354, 17386, 22820, 30762, 34570, 44745, 46213, 48343, 49123, 49308, 52660, 55625, 57906, 61559, 61963, 64768,
];

pub fn is_quest_node(id: u32) -> bool {
    QUEST_NODES.binary_search(&id).is_ok()
}

fn all_spec_nodes(xml: &str) -> impl Iterator<Item = u32> + '_ {
    spec_nodes_range(xml).into_iter().flat_map(|(a, b)| xml[a..b].split(',').filter_map(|x| x.trim().parse().ok()))
}

/// Node ids of the first `<Spec>`, quest rewards left out.
pub fn spec_nodes(xml: &str) -> Vec<u32> {
    all_spec_nodes(xml).filter(|n| !is_quest_node(*n)).collect()
}

/// Same XML with the first `<Spec nodes>` replaced; the quest rewards it had are kept.
pub fn replace_spec_nodes(xml: &str, nodes: &BTreeSet<u32>) -> String {
    match spec_nodes_range(xml) {
        Some((a, b)) => {
            let quest = all_spec_nodes(xml).filter(|n| is_quest_node(*n));
            let list: Vec<String> = nodes.iter().copied().chain(quest).map(|n| n.to_string()).collect();
            format!("{}{}{}", &xml[..a], list.join(","), &xml[b..])
        }
        None => xml.to_string(),
    }
}

/// `classId` of the first `<Spec>`.
pub fn spec_class_id(xml: &str) -> Option<u32> {
    let a = xml.find("<Spec ")?;
    let k = xml[a..].find("classId=\"")? + a + "classId=\"".len();
    xml[k..k + xml[k..].find('"')?].parse().ok()
}

/// Stages + class-aware tree graph + the quest points, from a build dir and the text of `tree.json`.
pub fn prepare(build_dir: &std::path::Path, tree_json: &str) -> Result<(Vec<Stage>, String, TreeGraph), String> {
    let (stages, hash) = load_stages(build_dir)?;
    let v: Value = serde_json::from_str(tree_json).map_err(|e| format!("tree.json: {e}"))?;
    let graph = TreeGraph::from_tree_json(&v, spec_class_id(&stages[0].xml))?;
    Ok((stages, hash, graph))
}

/// `levels.json` of the build when it is complete and matches the current milestone/final files.
pub fn read_valid_levels(build_dir: &std::path::Path) -> Option<LevelsFile> {
    let f: LevelsFile = serde_json::from_str(&std::fs::read_to_string(build_dir.join("levels.json")).ok()?).ok()?;
    let (_, hash) = load_stages(build_dir).ok()?;
    (f.complete && f.build_hash == hash).then_some(f)
}

/// `level="N"` of `<Build>`.
pub fn build_level(xml: &str) -> Option<u32> {
    let s = xml.find("<Build ")?;
    let end = s + xml[s..].find('>')?;
    let a = s + xml[s..end].find(" level=\"")? + " level=\"".len();
    let b = a + xml[a..end].find('"')?;
    xml[a..b].parse().ok()
}

/// FNV-1a 64 over the parts, as 16 hex digits. The overlay uses the same function to spot stale files.
pub fn hash_parts(parts: &[&[u8]]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for p in parts {
        for &b in *p {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

// ---------------------------------------------------------------- stages / file

/// Level assumed for the final build tree.
pub const FINAL_LEVEL: u32 = 100;

/// One milestone (or the final build): the tree at `level`, with the PoB XML it came from.
#[derive(Debug, Clone)]
pub struct Stage {
    pub level: u32,
    pub nodes: BTreeSet<u32>,
    pub xml: String,
}

/// Read `milestones/L*_white.xml` (else `_magic`) sorted by level, then the final build XML.
/// Returns the stages plus the hash of every input file.
pub fn load_stages(build_dir: &std::path::Path) -> Result<(Vec<Stage>, String), String> {
    let mdir = build_dir.join("milestones");
    let mut found: BTreeMap<u32, (bool, std::path::PathBuf)> = BTreeMap::new();
    for e in std::fs::read_dir(&mdir).map_err(|e| format!("{}: {e}", mdir.display()))?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix('L').and_then(|r| r.strip_suffix(".xml")) else { continue };
        let Some((lv, kind)) = rest.split_once('_') else { continue };
        let Ok(lv) = lv.parse::<u32>() else { continue };
        let white = match kind {
            "white" => true,
            "magic" => false,
            _ => continue,
        };
        if found.get(&lv).is_none_or(|(w, _)| !w && white) {
            found.insert(lv, (white, e.path()));
        }
    }
    if found.is_empty() {
        return Err(format!("{}: no L*_white.xml / L*_magic.xml", mdir.display()));
    }
    let plan: Value = std::fs::read_to_string(build_dir.join("plan.json"))
        .map_err(|e| format!("plan.json: {e}"))
        .and_then(|s| serde_json::from_str(&s).map_err(|e| format!("plan.json: {e}")))?;
    let final_name = plan.get("pobXml").and_then(Value::as_str).ok_or("plan.json: no pobXml")?;
    let mut stages = Vec::new();
    let mut raw: Vec<Vec<u8>> = Vec::new();
    for (lv, (_, p)) in &found {
        let xml = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        raw.push(xml.as_bytes().to_vec());
        stages.push(Stage { level: *lv, nodes: spec_nodes(&xml).into_iter().collect(), xml });
    }
    let fx = std::fs::read_to_string(build_dir.join(final_name)).map_err(|e| format!("{final_name}: {e}"))?;
    raw.push(fx.as_bytes().to_vec());
    let fnodes: BTreeSet<u32> = spec_nodes(&fx).into_iter().collect();
    let last = stages.last().expect("non-empty");
    // The final tree has no level of its own in the data: assume the usual endgame level 100 (the PoB file's level is
    // only the character it was exported from, e.g. 79, which would cram every remaining node into one level).
    let flevel = FINAL_LEVEL.max(last.level + 1);
    if !fnodes.is_subset(&last.nodes) {
        stages.push(Stage { level: flevel, nodes: fnodes, xml: fx });
    }
    let parts: Vec<&[u8]> = raw.iter().map(Vec::as_slice).collect();
    Ok((stages, hash_parts(&parts)))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AddedNode {
    pub id: u32,
    pub name: String,
    pub dps_pct: Option<f64>,
    pub ehp_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LevelEntry {
    pub level: u32,
    /// Points gained at this level (1 + quest rewards); unspent points carry over.
    pub points: u32,
    pub add: Vec<AddedNode>,
    pub dps: Option<f64>,
    pub ehp: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LevelsFile {
    pub build_hash: String,
    pub source: String,
    pub points_source: String,
    pub complete: bool,
    pub levels: Vec<LevelEntry>,
}

pub const POINTS_SOURCE: &str =
    "1 point per level from Lv2 + quest passive rewards at area level (PathOfBuilding-PoE2 QuestRewards via campaign.json)";

// ---------------------------------------------------------------- planner

/// What the planner needs besides the scorer.
pub struct Plan<'a> {
    pub graph: &'a TreeGraph,
    /// Ascending by level; the first is the earliest milestone, the last the final build.
    pub stages: &'a [Stage],
    pub quests: &'a [(u32, u32)],
    pub build_hash: String,
}

fn eval_goal<S: Scorer>(s: &mut S, path: &[u32]) -> Result<Option<f64>, String> {
    let mut sum = 0.0;
    let mut done = 0;
    let mut ok = true;
    for &n in path {
        match s.probe(n)? {
            Some(g) => sum += g.score(),
            None => {
                ok = false;
                break;
            }
        }
        if !s.commit(n)? {
            ok = false;
            break;
        }
        done += 1;
    }
    if done > 0 {
        s.undo(done)?;
    }
    Ok(ok.then(|| sum / path.len() as f64))
}

/// Compute (or continue) the per-level order. `resume` is used only when its hash matches.
/// `on_level` runs after every level (save the file there); the second argument is the last level.
pub fn compute_levels<S: Scorer>(
    plan: &Plan,
    scorer: &mut S,
    resume: Option<LevelsFile>,
    on_level: &mut dyn FnMut(&LevelsFile, u32),
) -> Result<LevelsFile, String> {
    let g = plan.graph;
    let first = plan.stages.first().ok_or("no stages")?;
    let last_level = plan.stages.last().map(|s| s.level).unwrap_or(0);
    let mut file = match resume {
        Some(f) if f.build_hash == plan.build_hash && f.source == "pob2" => f,
        _ => LevelsFile {
            build_hash: plan.build_hash.clone(),
            source: "pob2".into(),
            points_source: POINTS_SOURCE.into(),
            complete: false,
            levels: Vec::new(),
        },
    };
    // Start: the class start node(s) of the first milestone.
    let mut taken: BTreeSet<u32> = first.nodes.iter().copied().filter(|&n| g.is_class_start(n)).collect();
    let mut spent = 0u32;
    for e in &file.levels {
        for a in &e.add {
            taken.insert(a.id);
            if !g.is_asc(a.id) {
                spent += 1;
            }
        }
    }
    let done_to = file.levels.last().map(|e| e.level).unwrap_or(1);
    if done_to >= last_level && file.complete {
        return Ok(file);
    }
    let mut loaded_stage: Option<usize> = None;
    let mut dirty = false;
    let mut goal_cache: HashMap<usize, HashMap<u32, f64>> = HashMap::new();

    for level in (done_to + 1)..=last_level {
        let si = plan.stages.iter().position(|s| s.level >= level).expect("level within stages");
        let stage = &plan.stages[si];
        let base = &plan.stages[si.saturating_sub(1)];
        if loaded_stage != Some(si) || dirty {
            scorer.load(&replace_spec_nodes(&base.xml, &taken))?;
            loaded_stage = Some(si);
            dirty = false;
        }
        let avail = available_points(plan.quests, level);
        let gained = avail - available_points(plan.quests, level - 1);
        let at_milestone = level == stage.level;
        let targets: BTreeSet<u32> = stage.nodes.iter().copied().filter(|n| !taken.contains(n) && !g.is_asc(*n)).collect();
        let mut targets = targets;
        let mut allowed = avail.saturating_sub(spent) as usize;
        if at_milestone {
            allowed = targets.len();
        }
        let mut added: Vec<AddedNode> = Vec::new();

        while allowed > 0 && !targets.is_empty() {
            let paths = target_paths(g, &taken, &targets);
            let cands = adjacent_candidates(g, &taken, &targets);
            if cands.is_empty() {
                // Disconnected leftovers: take them in id order without a score so the plan still ends at the milestone.
                let n = *targets.iter().next().expect("non-empty");
                taken.insert(n);
                targets.remove(&n);
                spent += 1;
                allowed -= 1;
                dirty = true;
                added.push(AddedNode { id: n, name: g.name(n), dps_pct: None, ehp_pct: None });
                continue;
            }
            // Goal values (path value of notables), once per stage, from the first state seen in it.
            if let std::collections::hash_map::Entry::Vacant(slot) = goal_cache.entry(si) {
                let mut vals = HashMap::new();
                for (&t, p) in &paths {
                    if g.is_goal(t) && p.len() >= 2 {
                        if let Some(v) = eval_goal(scorer, p)? {
                            vals.insert(t, v);
                        }
                    }
                }
                slot.insert(vals);
            }
            let goals = &goal_cache[&si];
            let mut best: Option<(u32, f64, usize, Option<Gain>)> = None; // id, score, dist to nearest goal, own gain
            for &c in &cands {
                let own = scorer.probe(c)?;
                let mut score = own.map(|x| x.score()).unwrap_or(0.0);
                let mut dist = usize::MAX;
                for (&t, p) in &paths {
                    if g.is_goal(t) && p[0] == c {
                        dist = dist.min(p.len());
                        if let Some(&v) = goals.get(&t) {
                            score = score.max(v);
                        }
                    }
                }
                let better = match &best {
                    None => true,
                    Some((bid, bs, bd, _)) => {
                        if (score - bs).abs() > 1e-9 {
                            score > *bs
                        } else if dist != *bd {
                            dist < *bd
                        } else {
                            c < *bid
                        }
                    }
                };
                if better {
                    best = Some((c, score, dist, own));
                }
            }
            let (pick, _, _, own) = best.expect("candidates non-empty");
            if !scorer.commit(pick)? {
                dirty = true;
            }
            taken.insert(pick);
            targets.remove(&pick);
            spent += 1;
            allowed -= 1;
            added.push(AddedNode {
                id: pick,
                name: g.name(pick),
                dps_pct: own.map(|x| x.dps_pct),
                ehp_pct: own.map(|x| x.ehp_pct),
            });
        }
        // Totals of the passive picks (skipped when nothing changed or the engine state is out of sync).
        let (dps, ehp) = if added.is_empty() {
            file.levels.last().map(|l| (l.dps, l.ehp)).unwrap_or((None, None))
        } else if dirty {
            (None, None)
        } else {
            scorer.totals()?
        };
        if at_milestone {
            // Ascendancy nodes come with the milestone, no point from the passive pool.
            let asc: Vec<u32> = stage.nodes.iter().copied().filter(|n| g.is_asc(*n) && !taken.contains(n)).collect();
            for n in asc {
                taken.insert(n);
                added.push(AddedNode { id: n, name: g.name(n), dps_pct: None, ehp_pct: None });
                dirty = true;
            }
        }
        file.levels.push(LevelEntry { level, points: gained, add: added, dps, ehp });
        file.complete = level == last_level;
        on_level(&file, last_level);
    }
    file.complete = true;
    Ok(file)
}

// ---------------------------------------------------------------- pob2 scorer

/// [`Scorer`] backed by the `pob2` CLI on a dedicated slot.
pub struct Pob2Scorer {
    pob: pob2_client::Pob2,
    slot: String,
    tmp: std::path::PathBuf,
    attrs: HashMap<u32, &'static str>,
}

impl Pob2Scorer {
    pub fn new(pob: pob2_client::Pob2) -> Self {
        let tmp = std::env::temp_dir().join(format!("poe2adv-levels-{}.xml", std::process::id()));
        Pob2Scorer { pob, slot: "lvlplan".into(), tmp, attrs: HashMap::new() }
    }

    fn what_if(&mut self, node: u32, apply: bool) -> Result<Option<Gain>, String> {
        use pob2_client::Pob2Error;
        let attr = self.attrs.get(&node).copied();
        match self.pob.what_if_tree(&self.slot, node, attr, apply) {
            Ok(v) => {
                let t = pob2_client::parse_tree_gain(&v);
                Ok(Some(Gain { dps_pct: t.dps_pct, ehp_pct: t.ehp_pct }))
            }
            Err(Pob2Error::Command { error, .. }) if attr.is_none() && error.contains("Attribute node") => {
                // "+5 Attribute": try the three choices, keep the best.
                let mut best: Option<(&'static str, Gain)> = None;
                for a in ["str", "dex", "int"] {
                    if let Ok(v) = self.pob.what_if_tree(&self.slot, node, Some(a), false) {
                        let t = pob2_client::parse_tree_gain(&v);
                        let gain = Gain { dps_pct: t.dps_pct, ehp_pct: t.ehp_pct };
                        if best.is_none_or(|(_, b)| gain.score() > b.score()) {
                            best = Some((a, gain));
                        }
                    }
                }
                match best {
                    Some((a, gain)) => {
                        self.attrs.insert(node, a);
                        if apply {
                            self.pob
                                .what_if_tree(&self.slot, node, Some(a), true)
                                .map_err(|e| e.to_string())?;
                        }
                        Ok(Some(gain))
                    }
                    None => Ok(None),
                }
            }
            Err(Pob2Error::Command { .. }) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }
}

impl Drop for Pob2Scorer {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.tmp);
    }
}

impl Scorer for Pob2Scorer {
    fn load(&mut self, xml: &str) -> Result<(), String> {
        std::fs::write(&self.tmp, xml).map_err(|e| e.to_string())?;
        self.pob
            .load(&pob2_client::BuildSource::File(self.tmp.clone()), &self.slot)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn probe(&mut self, node: u32) -> Result<Option<Gain>, String> {
        self.what_if(node, false)
    }

    fn commit(&mut self, node: u32) -> Result<bool, String> {
        Ok(self.what_if(node, true)?.is_some())
    }

    fn undo(&mut self, n: usize) -> Result<(), String> {
        for _ in 0..n {
            self.pob.undo(&self.slot).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn totals(&mut self) -> Result<(Option<f64>, Option<f64>), String> {
        let d = self.pob.diagnose(&self.slot).map_err(|e| e.to_string())?;
        Ok((d.dps, d.ehp))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quest_rewards_are_not_points() {
        let xml = r#"<Spec classId="3" nodes="5,7855,9,64768" treeVersion="1_0">"#;
        assert_eq!(spec_nodes(xml), [5, 9]);
        assert_eq!(replace_spec_nodes(xml, &BTreeSet::from([5, 6])), r#"<Spec classId="3" nodes="5,6,7855,64768" treeVersion="1_0">"#);
        assert!(QUEST_NODES.is_sorted());
    }

    /// 1 (class start) - 2 - 3(notable, big gain); 1 - 4 (small gain); 4 - 5; asc node 9 via 3.
    fn graph() -> TreeGraph {
        let mut g = TreeGraph::default();
        g.add_node(1, "Start", "classStart", false);
        g.add_node(2, "Small A", "normal", false);
        g.add_node(3, "Big Notable", "notable", false);
        g.add_node(4, "Small B", "normal", false);
        g.add_node(5, "Small C", "normal", false);
        g.add_node(9, "Asc", "notable", true);
        for (a, b) in [(1, 2), (2, 3), (1, 4), (4, 5), (3, 9)] {
            g.add_edge(a, b);
        }
        g
    }

    #[derive(Default)]
    struct Fake {
        gains: HashMap<u32, f64>,
        state: Vec<u32>,
        loads: usize,
    }

    impl Scorer for Fake {
        fn load(&mut self, xml: &str) -> Result<(), String> {
            self.loads += 1;
            self.state = spec_nodes(xml);
            Ok(())
        }
        fn probe(&mut self, node: u32) -> Result<Option<Gain>, String> {
            Ok(Some(Gain { dps_pct: *self.gains.get(&node).unwrap_or(&0.0), ehp_pct: 0.0 }))
        }
        fn commit(&mut self, node: u32) -> Result<bool, String> {
            self.state.push(node);
            Ok(true)
        }
        fn undo(&mut self, n: usize) -> Result<(), String> {
            for _ in 0..n {
                self.state.pop();
            }
            Ok(())
        }
        fn totals(&mut self) -> Result<(Option<f64>, Option<f64>), String> {
            Ok((Some(self.state.len() as f64), Some(1.0)))
        }
    }

    fn xml(nodes: &[u32]) -> String {
        let l: Vec<String> = nodes.iter().map(u32::to_string).collect();
        format!("<PathOfBuilding2><Build level=\"20\"></Build><Spec classId=\"3\" nodes=\"{}\" treeVersion=\"1_0\"></Spec></PathOfBuilding2>", l.join(","))
    }

    fn stages() -> Vec<Stage> {
        let a = [1, 2, 3, 4, 9];
        let b = [1, 2, 3, 4, 5, 9];
        vec![
            Stage { level: 4, nodes: a.into_iter().collect(), xml: xml(&a) },
            Stage { level: 6, nodes: b.into_iter().collect(), xml: xml(&b) },
        ]
    }

    fn fake() -> Fake {
        Fake { gains: HashMap::from([(3, 50.0), (4, 1.0), (2, 0.0), (5, 0.5)]), ..Default::default() }
    }

    #[test]
    fn points_by_level() {
        let q = [(3u32, 2u32), (5, 2)];
        assert_eq!(available_points(&q, 1), 0);
        assert_eq!(available_points(&q, 2), 1);
        assert_eq!(available_points(&q, 3), 4);
        assert_eq!(available_points(&q, 5), 8);
    }

    #[test]
    fn campaign_quest_points() {
        let v: Value = serde_json::from_str(
            r#"{"acts":[{"areas":[{"level":10,"rewards":[{"kind":"passive","label":"2 điểm passive"}]},
            {"level":null,"rewards":[{"kind":"passive","label":"+2 điểm passive (weapon set)"},{"kind":"other","label":"x"}]}]}]}"#,
        )
        .unwrap();
        assert_eq!(quest_points_from_campaign(&v), vec![(10, 2), (10, 2)]);
        assert!(!default_quest_points().is_empty());
    }

    #[test]
    fn candidates_are_adjacent_targets() {
        let g = graph();
        let taken: BTreeSet<u32> = [1].into();
        let targets: BTreeSet<u32> = [2, 3, 4, 5].into();
        assert_eq!(adjacent_candidates(&g, &taken, &targets), vec![2, 4]);
        let p = target_paths(&g, &taken, &targets);
        assert_eq!(p[&3], vec![2, 3]);
        assert_eq!(p[&5], vec![4, 5]);
    }

    #[test]
    fn spec_xml_roundtrip() {
        let x = xml(&[1, 2]);
        assert_eq!(spec_nodes(&x), vec![1, 2]);
        assert_eq!(build_level(&x), Some(20));
        assert_eq!(spec_nodes(&replace_spec_nodes(&x, &[7, 8, 9].into())), vec![7, 8, 9]);
    }

    fn run(resume: Option<LevelsFile>, f: &mut Fake) -> LevelsFile {
        let g = graph();
        let st = stages();
        let plan = Plan { graph: &g, stages: &st, quests: &[], build_hash: "h".into() };
        compute_levels(&plan, f, resume, &mut |_, _| {}).unwrap()
    }

    #[test]
    fn prefers_path_to_valuable_notable_and_assigns_ascendancy_at_milestone() {
        let out = run(None, &mut fake());
        // Lv2: 1 point -> node 2 (path value 25/pt beats node 4 at 1); Lv3: node 3; Lv4: forced rest = node 4 + asc 9.
        let ids = |l: u32| out.levels.iter().find(|e| e.level == l).unwrap().add.iter().map(|a| a.id).collect::<Vec<_>>();
        assert_eq!(ids(2), vec![2]);
        assert_eq!(ids(3), vec![3]);
        assert_eq!(ids(4), vec![4, 9]);
        // 5 comes at Lv5 (points available) or is forced at Lv6; never before 4.
        let all: Vec<u32> = out.levels.iter().flat_map(|e| e.add.iter().map(|a| a.id)).collect();
        assert_eq!(all, vec![2, 3, 4, 9, 5]);
        assert!(out.complete);
        assert_eq!(out.levels.last().unwrap().level, 6);
        assert_eq!(out.levels[0].points, 1);
        assert_eq!(out.levels[0].add[0].dps_pct, Some(0.0));
    }

    #[test]
    fn resume_continues_and_matches_full_run() {
        let full = run(None, &mut fake());
        let mut partial = full.clone();
        partial.levels.truncate(2);
        partial.complete = false;
        let mut f = fake();
        let resumed = run(Some(partial), &mut f);
        assert_eq!(resumed, full);
        assert!(f.loads >= 1);
        // A file of another build is ignored.
        let mut other = full.clone();
        other.build_hash = "x".into();
        other.levels.truncate(1);
        assert_eq!(run(Some(other), &mut fake()), full);
    }

    #[test]
    fn hash_changes_with_input() {
        assert_ne!(hash_parts(&[b"a", b"b"]), hash_parts(&[b"ab"]));
        assert_eq!(hash_parts(&[b"a"]), hash_parts(&[b"a"]));
    }
}
