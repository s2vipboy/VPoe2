// SPDX-License-Identifier: GPL-3.0-or-later
//! Craft tự do (spec 22 phần 2): chọn ô → base → ilvl → mod, rồi `pob2 craft plan-v2`.
//!
//! Nguồn dữ liệu đều là pob2 (không scrape Craft of Exile):
//! - base theo ô: `pob2 data base <slug>` (tối đa 100 dòng/lần, không có offset);
//! - mod + tier theo base: `pob2 craft inspect --base B --ilvl N` → `outcomesReport.outcomes[]`;
//! - lộ trình: `pob2 craft plan-v2 --base B --ilvl N --want "T3 <familyId>" [--flex "K:a|b"]`.
//!   `plan-v2` chưa có cờ loại trừ mod ("không được có") nên giao diện không cho chọn.

use crate::check::{pob2_err, SLOT};
use crate::pob2svc;
use crate::craft::CraftTarget;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

pub struct SlotDef {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    /// Ô trong PoB cho `--auto-target --slot`.
    pub build_slot: &'static str,
    /// Slug của `pob2 data base`; nhiều slug khi giáp chia theo thuộc tính.
    pub slugs: &'static [&'static str],
}

macro_rules! armour {
    ($p:literal) => {
        &[
            concat!($p, "_str"),
            concat!($p, "_dex"),
            concat!($p, "_int"),
            concat!($p, "_str_dex"),
            concat!($p, "_str_int"),
            concat!($p, "_dex_int"),
            concat!($p, "_str_dex_int"),
        ]
    };
}

pub const SLOTS: &[SlotDef] = &[
    SlotDef { key: "Rings", label: "Ring", group: "Trang sức", build_slot: "Ring 1", slugs: &["Rings"] },
    SlotDef { key: "Amulets", label: "Amulet", group: "Trang sức", build_slot: "Amulet", slugs: &["Amulets"] },
    SlotDef { key: "Belts", label: "Belt", group: "Trang sức", build_slot: "Belt", slugs: &["Belts"] },
    SlotDef { key: "Helmets", label: "Helmet", group: "Giáp", build_slot: "Helmet", slugs: armour!("Helmets") },
    SlotDef { key: "Body_Armours", label: "Body Armour", group: "Giáp", build_slot: "Body Armour", slugs: armour!("Body_Armours") },
    SlotDef { key: "Gloves", label: "Gloves", group: "Giáp", build_slot: "Gloves", slugs: armour!("Gloves") },
    SlotDef { key: "Boots", label: "Boots", group: "Giáp", build_slot: "Boots", slugs: armour!("Boots") },
    SlotDef { key: "Shields", label: "Shield", group: "Tay trái", build_slot: "Weapon 2", slugs: &["Shields_str", "Shields_str_dex", "Shields_str_int"] },
    SlotDef { key: "Foci", label: "Focus", group: "Tay trái", build_slot: "Weapon 2", slugs: &["Foci"] },
    SlotDef { key: "Quivers", label: "Quiver", group: "Tay trái", build_slot: "Weapon 2", slugs: &["Quivers"] },
    SlotDef { key: "One_Hand_Swords", label: "One Hand Sword", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["One_Hand_Swords"] },
    SlotDef { key: "Two_Hand_Swords", label: "Two Hand Sword", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Two_Hand_Swords"] },
    SlotDef { key: "One_Hand_Axes", label: "One Hand Axe", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["One_Hand_Axes"] },
    SlotDef { key: "Two_Hand_Axes", label: "Two Hand Axe", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Two_Hand_Axes"] },
    SlotDef { key: "One_Hand_Maces", label: "One Hand Mace", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["One_Hand_Maces"] },
    SlotDef { key: "Two_Hand_Maces", label: "Two Hand Mace", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Two_Hand_Maces"] },
    SlotDef { key: "Bows", label: "Bow", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Bows"] },
    SlotDef { key: "Crossbows", label: "Crossbow", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Crossbows"] },
    SlotDef { key: "Wands", label: "Wand", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Wands"] },
    SlotDef { key: "Staves", label: "Staff", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Staves"] },
    SlotDef { key: "Quarterstaves", label: "Quarterstaff", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Quarterstaves"] },
    SlotDef { key: "Sceptres", label: "Sceptre", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Sceptres"] },
    SlotDef { key: "Spears", label: "Spear", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Spears"] },
    SlotDef { key: "Flails", label: "Flail", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Flails"] },
    SlotDef { key: "Daggers", label: "Dagger", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Daggers"] },
    SlotDef { key: "Claws", label: "Claw", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Claws"] },
    SlotDef { key: "Talismans", label: "Talisman", group: "Vũ khí", build_slot: "Weapon 1", slugs: &["Talismans"] },
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotInfo {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub build_slot: &'static str,
}

pub fn slot_infos() -> Vec<SlotInfo> {
    SLOTS.iter().map(|s| SlotInfo { key: s.key, label: s.label, group: s.group, build_slot: s.build_slot }).collect()
}

pub fn slot_def(key: &str) -> Option<&'static SlotDef> {
    SLOTS.iter().find(|s| s.key == key)
}

// ---------- base ----------

#[derive(Debug, Serialize, PartialEq)]
pub struct BaseList {
    pub bases: Vec<String>,
    /// Có truy vấn chạm trần 100 dòng của pob2: danh sách có thể thiếu → cho gõ tay tên base.
    pub truncated: bool,
}

/// Các base có đúng `slug` trong đầu ra `pob2 data base`; trả thêm cờ chạm trần 100 dòng.
pub fn parse_bases(v: &Value, slug: &str) -> (Vec<String>, bool) {
    let items = v.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    let capped = items.len() >= 100;
    let names = items
        .iter()
        .filter(|i| i.get("slug").and_then(Value::as_str) == Some(slug))
        .filter_map(|i| i.get("name").and_then(Value::as_str).map(str::to_owned))
        .collect();
    (names, capped)
}

pub fn bases_blocking(slot_key: &str) -> Result<BaseList, String> {
    let def = slot_def(slot_key).ok_or_else(|| format!("ô '{slot_key}' không có trong danh sách"))?;
    let mut all: Vec<String> = Vec::new();
    let mut truncated = false;
    for slug in def.slugs {
        let v = pob2svc::with_pob(|pob| {
            pob.run(&["data", "base", slug, "--limit", "100"], Duration::from_secs(30)).map_err(pob2_err)
        })?;
        let (names, capped) = parse_bases(&v, slug);
        // Query "X_str" cũng khớp "X_str_dex"…: chạm trần thì có thể thiếu base của chính slug này.
        truncated |= capped;
        all.extend(names);
    }
    all.sort();
    all.dedup();
    Ok(BaseList { bases: all, truncated })
}

// ---------- mod ----------

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TierView {
    pub tier: u32,
    pub text: String,
    pub ilvl_req: u32,
    /// Cơ hội một Exalted Orb ra đúng tier này trên món Rare còn trống (0..1).
    pub chance: Option<f64>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FamilyView {
    pub id: String,
    pub name: String,
    pub tiers: Vec<TierView>,
}

#[derive(Debug, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ModsView {
    pub base: String,
    pub ilvl: u32,
    pub max_prefixes: u32,
    pub max_suffixes: u32,
    /// Độ tin của trọng số mod theo pob2, vd "verified_community", "unmeasured".
    pub weights: Option<String>,
    pub prefixes: Vec<FamilyView>,
    pub suffixes: Vec<FamilyView>,
}

/// Đầu ra `pob2 craft inspect --base B --ilvl N` → nhóm Prefix/Suffix kèm tier (T1 = tốt nhất).
pub fn parse_mods(v: &Value) -> ModsView {
    let mut out = ModsView {
        base: v.get("baseType").and_then(Value::as_str).unwrap_or("").to_owned(),
        ilvl: v.get("ilvl").and_then(Value::as_u64).unwrap_or(0) as u32,
        max_prefixes: v.get("maxPrefixes").and_then(Value::as_u64).unwrap_or(3) as u32,
        max_suffixes: v.get("maxSuffixes").and_then(Value::as_u64).unwrap_or(3) as u32,
        weights: v.pointer("/outcomesReport/weightConfidence").and_then(Value::as_str).map(str::to_owned),
        ..Default::default()
    };
    let outcomes = v.pointer("/outcomesReport/outcomes").and_then(Value::as_array).cloned().unwrap_or_default();
    for o in &outcomes {
        let (Some(id), Some(slot)) = (o.get("familyId").and_then(Value::as_str), o.get("slot").and_then(Value::as_str)) else {
            continue;
        };
        let tiers: Vec<TierView> = o
            .get("tiers")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|t| {
                        Some(TierView {
                            tier: t.get("displayTier").and_then(Value::as_u64)? as u32,
                            text: t.get("statText").and_then(Value::as_str).unwrap_or("").to_owned(),
                            ilvl_req: t.get("ilvlReq").and_then(Value::as_u64).unwrap_or(0) as u32,
                            chance: t.get("probability").and_then(Value::as_f64),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        if tiers.is_empty() {
            continue;
        }
        let fam = FamilyView { id: id.to_owned(), name: o.get("name").and_then(Value::as_str).unwrap_or(id).to_owned(), tiers };
        match slot {
            "prefix" => out.prefixes.push(fam),
            "suffix" => out.suffixes.push(fam),
            _ => {}
        }
    }
    out
}

pub(crate) fn check_base(base: &str) -> Result<(), String> {
    let b = base.trim();
    if b.is_empty() || b.len() > 80 || b.starts_with('-') || b.chars().any(|c| c.is_control()) {
        return Err("tên base không hợp lệ".into());
    }
    Ok(())
}

pub fn mods_blocking(base: &str, ilvl: u32) -> Result<ModsView, String> {
    check_base(base)?;
    let ilvl_s = ilvl.clamp(1, 100).to_string();
    let v = pob2svc::with_pob(|pob| {
        pob.run(&["craft", "inspect", "--base", base.trim(), "--ilvl", &ilvl_s], Duration::from_secs(60))
            .map_err(pob2_err)
    })?;
    let m = parse_mods(&crate::patch101::fixed(v));
    if m.prefixes.is_empty() && m.suffixes.is_empty() {
        return Err(format!("pob2 không có mod cho base '{}'", base.trim()));
    }
    Ok(m)
}

// ---------- tham số --want / --flex ----------

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct ModPick {
    /// `familyId` từ [`FamilyView::id`].
    pub family: String,
    /// Tier tối thiểu: T`tier` hoặc tốt hơn.
    pub tier: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct FlexGroup {
    /// Cần ít nhất `k` mod trong nhóm.
    pub k: u32,
    pub mods: Vec<ModPick>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeSpec {
    pub slot_key: String,
    pub base: String,
    pub ilvl: u32,
    #[serde(default)]
    pub want: Vec<ModPick>,
    #[serde(default)]
    pub flex: Vec<FlexGroup>,
    /// Điền mục tiêu từ build đang nạp (`--auto-target --slot`).
    #[serde(default)]
    pub auto: bool,
}

pub(crate) fn pick_arg(p: &ModPick) -> Result<String, String> {
    if p.family.is_empty() || !p.family.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("mod '{}' không hợp lệ", p.family));
    }
    if p.tier == 0 || p.tier > 30 {
        return Err("tier ngoài khoảng 1–30".into());
    }
    Ok(format!("T{} {}", p.tier, p.family))
}

/// Mỗi nhóm "ít nhất k trong …" → `K:T1 a|T2 b` (k bị kẹp trong 1..=số mod).
pub fn flex_arg(g: &FlexGroup) -> Result<String, String> {
    if g.mods.len() < 2 {
        return Err("nhóm 'ít nhất k' cần từ 2 mod".into());
    }
    let parts: Result<Vec<String>, String> = g.mods.iter().map(pick_arg).collect();
    let k = g.k.clamp(1, g.mods.len() as u32);
    Ok(format!("{k}:{}", parts?.join("|")))
}

pub fn want_args(spec: &FreeSpec) -> Result<(Vec<String>, Vec<String>), String> {
    let want = spec.want.iter().map(pick_arg).collect::<Result<Vec<_>, _>>()?;
    let flex = spec.flex.iter().map(flex_arg).collect::<Result<Vec<_>, _>>()?;
    Ok((want, flex))
}

/// Toàn bộ đối số `pob2 craft plan-v2 …` (chưa có `--json --compact`, do pob2-client thêm).
pub fn plan_args(spec: &FreeSpec) -> Result<Vec<String>, String> {
    check_base(&spec.base)?;
    let (want, flex) = want_args(spec)?;
    if !spec.auto && want.is_empty() && flex.is_empty() {
        return Err("chưa chọn mod nào".into());
    }
    let mut a: Vec<String> =
        ["craft", "plan-v2", "--base", spec.base.trim(), "--ilvl"].iter().map(|s| s.to_string()).collect();
    a.push(spec.ilvl.clamp(1, 100).to_string());
    for w in want {
        a.extend(["--want".into(), w]);
    }
    for f in flex {
        a.extend(["--flex".into(), f]);
    }
    if spec.auto {
        let def = slot_def(&spec.slot_key).ok_or("ô không hợp lệ")?;
        a.extend(["--auto-target".into(), "--slot".into(), def.build_slot.into(), "--target".into(), SLOT.into()]);
    }
    Ok(a)
}

// ---------- kết quả plan-v2 ----------

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StepView {
    pub action: String,
    pub omens: Vec<String>,
    pub goal: String,
    pub hit_probability: f64,
    pub cost_ex: f64,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RouteView {
    pub profile_id: String,
    pub label: String,
    pub expected_ex: f64,
    pub p50_ex: f64,
    pub p80_ex: f64,
    pub p95_ex: Option<f64>,
    pub expected_clicks: Option<f64>,
    /// Trung bình phải làm lại từ base mới mấy lần.
    pub expected_restarts: Option<f64>,
    pub weights: Option<String>,
    pub steps: Vec<StepView>,
}

#[derive(Debug, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    pub feasible: bool,
    pub infeasible_reason: Option<String>,
    pub verdict: Option<String>,
    pub must_have: Vec<String>,
    pub flex: Vec<String>,
    pub routes: Vec<RouteView>,
    pub warnings: Vec<String>,
    /// Đầu ra pob2 nguyên văn: lưu làm `<id>.plan.json`.
    pub raw: Value,
}

fn label_vi(id: &str, fallback: &str) -> String {
    match id {
        "safe_steady" => "Ổn định".into(),
        "min_cost" => "Rẻ nhất".into(),
        "min_clicks" => "Ít bước nhất".into(),
        _ => fallback.to_owned(),
    }
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().map(|x| x.as_str().map(str::to_owned).unwrap_or_else(|| x.to_string())).collect())
        .unwrap_or_default()
}

/// pob2 viết một số câu bằng tiếng Trung: bỏ, không đưa ra giao diện.
pub(crate) fn no_cjk(s: &str) -> String {
    if s.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)) {
        String::new()
    } else {
        s.to_owned()
    }
}

pub fn parse_plan(v: &Value) -> PlanView {
    let f = |r: &Value, k: &str| r.get(k).and_then(Value::as_f64);
    let routes = v
        .get("routes")
        .and_then(Value::as_array)
        .map(|rs| {
            rs.iter()
                .take(3)
                .map(|r| {
                    let id = r.get("profileId").and_then(Value::as_str).unwrap_or("").to_owned();
                    let label = label_vi(&id, r.get("profileLabel").and_then(Value::as_str).unwrap_or(&id));
                    let steps = r
                        .get("policySteps")
                        .and_then(Value::as_array)
                        .map(|ss| {
                            ss.iter()
                                .map(|s| StepView {
                                    action: s.get("action").and_then(Value::as_str).unwrap_or("").to_owned(),
                                    omens: strings(s.get("omens")),
                                    goal: no_cjk(s.get("goal").and_then(Value::as_str).unwrap_or("")),
                                    hit_probability: f(s, "hitProbability").unwrap_or(0.0),
                                    cost_ex: f(s, "stepCostEx").unwrap_or(0.0),
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    RouteView {
                        profile_id: id,
                        label,
                        expected_ex: f(r, "expectedCostEx").unwrap_or(0.0),
                        p50_ex: f(r, "p50CostEx").unwrap_or(0.0),
                        p80_ex: f(r, "p80CostEx").unwrap_or(0.0),
                        p95_ex: f(r, "p95CostEx"),
                        expected_clicks: f(r, "expectedClicks"),
                        expected_restarts: f(r, "expectedRestarts"),
                        weights: r.get("weightConfidence").and_then(Value::as_str).map(str::to_owned),
                        steps,
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    PlanView {
        feasible: v.get("feasible").and_then(Value::as_bool).unwrap_or(false),
        infeasible_reason: v.get("infeasibleReason").and_then(Value::as_str).map(str::to_owned),
        verdict: v.get("verdict").and_then(Value::as_str).map(str::to_owned),
        must_have: strings(v.get("mustHaveTargets")),
        flex: strings(v.get("flexibleGoalsSummary")),
        routes,
        warnings: strings(v.get("warnings")),
        raw: v.clone(),
    }
}

/// `build_dir` chỉ cần khi `spec.auto` (nạp build vào slot daemon rồi đọc trọng số trade của ô).
pub fn plan_blocking(build_dir: Option<&Path>, spec: &FreeSpec) -> Result<PlanView, String> {
    let args = plan_args(spec)?;
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let run = |pob: &pob2_client::Pob2| pob.run(&refs, Duration::from_secs(180)).map_err(pob2_err);
    let v = if spec.auto {
        let dir = build_dir.ok_or("chưa đặt thư mục build")?;
        pob2svc::with_build(dir, SLOT, |pob, _| run(pob)).map_err(|e| auto_err(&spec.slot_key, e))?
    } else {
        pob2svc::with_pob(run)?
    };
    Ok(parse_plan(&v))
}

/// Đầu lỗi khi `--auto-target` không dùng được (giao diện dựa vào nó để khoá nút "Lấy từ build").
pub const AUTO_UNAVAILABLE: &str = "Không lấy được mục tiêu từ build";

/// pob2 báo "no weighted trade filters" khi engine không tạo được trọng số trade cho ô
/// (engine PoB2 upstream hiện tại không có `trade_generate_query`, kể cả khi ô có đồ) → lỗi dễ hiểu.
pub fn auto_err(slot_key: &str, e: String) -> String {
    if !e.contains("no weighted trade filters") {
        return e;
    }
    let slot = slot_def(slot_key).map(|d| d.build_slot).unwrap_or(slot_key);
    format!("{AUTO_UNAVAILABLE}: engine PoB2 đang dùng không tính được trọng số trade cho ô {slot}. Hãy chọn mod tay.")
}

// ---------- lưu ----------

/// Tên file an toàn: chữ thường, số, '-'; từ chối tên có đường dẫn (`/`, `\`, `..`) hoặc rỗng.
pub fn safe_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("chưa đặt tên".into());
    }
    if n.contains('/') || n.contains('\\') || n.contains("..") || n.contains(':') {
        return Err("tên không được chứa đường dẫn".into());
    }
    let mut out = String::new();
    for c in n.chars() {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out: String = out.trim_matches('-').chars().take(48).collect();
    let out = out.trim_matches('-').to_owned();
    if out.is_empty() {
        return Err("tên cần có chữ hoặc số (không dấu)".into());
    }
    Ok(out)
}

fn markdown_of(title: &str, spec: &FreeSpec, plan: &PlanView) -> String {
    let mut s = format!("# {}\n\n", title.trim().replace('\n', " "));
    s.push_str(&format!("{} · ilvl {} · {}\n\n", spec.base.trim(), spec.ilvl, crate::lang::t("tạo bằng Craft tự do (`pob2 craft plan-v2`).")));
    s.push_str(crate::lang::t("**Ước tính**: trọng số spawn 1.0 chưa chính thức nên xác suất và chi phí chỉ là xấp xỉ."));
    s.push_str("\n\n");
    for m in plan.must_have.iter().chain(plan.flex.iter()) {
        s.push_str(&format!("- {}\n", m.replace('\n', " ")));
    }
    s
}

/// Ghi `<dir>/craft/<id>.{md,plan.json,target.json}`; trả id. Không ghi đè file có sẵn: đặt hậu tố `-2`, `-3`…
pub fn save_blocking(build_dir: &Path, name: &str, spec: &FreeSpec, raw: &Value) -> Result<String, String> {
    let base_id = safe_name(name)?;
    let plan = parse_plan(raw);
    if plan.routes.is_empty() {
        return Err("chưa có lộ trình để lưu".into());
    }
    let dir = build_dir.join("craft");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut id = base_id.clone();
    let mut n = 2;
    while dir.join(format!("{id}.md")).exists() || dir.join(format!("{id}.plan.json")).exists() || dir.join(format!("{id}.target.json")).exists() {
        id = format!("{base_id}-{n}");
        n += 1;
    }
    let def = slot_def(&spec.slot_key);
    let (mut want, flex) = want_args(spec)?;
    if want.is_empty() && flex.is_empty() {
        // Chế độ "Lấy từ build": dùng nguyên chuỗi mục tiêu pob2 đã giải.
        want = plan.must_have.clone();
    }
    let target = CraftTarget {
        slot: def.map(|d| d.build_slot.to_owned()).unwrap_or_default(),
        base: spec.base.trim().to_owned(),
        ilvl: spec.ilvl,
        want,
        flex,
    };
    let write = |ext: &str, text: String| std::fs::write(dir.join(format!("{id}.{ext}")), text).map_err(|e| e.to_string());
    write("plan.json", serde_json::to_string(raw).map_err(|e| e.to_string())?)?;
    write("target.json", serde_json::to_string_pretty(&target).map_err(|e| e.to_string())?)?;
    write("md", markdown_of(name, spec, &plan))?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn spec(want: Vec<ModPick>, flex: Vec<FlexGroup>) -> FreeSpec {
        FreeSpec { slot_key: "Rings".into(), base: "Amethyst Ring".into(), ilvl: 82, want, flex, auto: false }
    }
    fn pick(f: &str, t: u32) -> ModPick {
        ModPick { family: f.into(), tier: t }
    }

    #[test]
    fn builds_want_and_flex_args() {
        let s = spec(
            vec![pick("IncreasedMana", 3)],
            vec![FlexGroup { k: 1, mods: vec![pick("FireResistance", 1), pick("ColdResistance", 2)] }],
        );
        let a = plan_args(&s).unwrap();
        assert_eq!(
            a,
            ["craft", "plan-v2", "--base", "Amethyst Ring", "--ilvl", "82", "--want", "T3 IncreasedMana", "--flex", "1:T1 FireResistance|T2 ColdResistance"]
        );
    }

    #[test]
    fn auto_err_explains_missing_trade_weights() {
        let e = auto_err("Rings", "The engine returned no weighted trade filters for slot 'Ring 1'.".into());
        assert!(e.starts_with(AUTO_UNAVAILABLE) && e.contains("Ring 1"), "{e}");
        assert_eq!(auto_err("Rings", "timeout".into()), "timeout");
    }

    #[test]
    fn auto_target_adds_slot_and_daemon_slot() {
        let mut s = spec(vec![], vec![]);
        assert!(plan_args(&s).is_err());
        s.auto = true;
        let a = plan_args(&s).unwrap();
        assert_eq!(&a[a.len() - 5..], ["--auto-target", "--slot", "Ring 1", "--target", SLOT]);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(plan_args(&spec(vec![pick("Fire Resistance; x", 1)], vec![])).is_err());
        assert!(plan_args(&spec(vec![pick("IncreasedMana", 0)], vec![])).is_err());
        let mut s = spec(vec![pick("IncreasedMana", 1)], vec![]);
        s.base = "--help".into();
        assert!(plan_args(&s).is_err());
        // k bị kẹp; nhóm 1 mod bị từ chối.
        let g = FlexGroup { k: 9, mods: vec![pick("A", 1), pick("B", 1)] };
        assert_eq!(flex_arg(&g).unwrap(), "2:T1 A|T1 B");
        assert!(flex_arg(&FlexGroup { k: 1, mods: vec![pick("A", 1)] }).is_err());
    }

    #[test]
    fn safe_names() {
        assert_eq!(safe_name("  Ring Mana + Res! ").unwrap(), "ring-mana-res");
        assert!(safe_name("../evil").is_err());
        assert!(safe_name("a\\b").is_err());
        assert!(safe_name("C:x").is_err());
        assert!(safe_name("   ").is_err());
        assert!(safe_name("!!!").is_err());
        assert!(safe_name(&"a".repeat(100)).unwrap().len() <= 48);
    }

    #[test]
    fn parses_bases() {
        let v = json!({"items": [
            {"name": "Amethyst Ring", "slug": "Rings"},
            {"name": "Amethyst Ring2", "slug": "Rings_other"},
            {"name": "Biostatic Ring", "slug": "Rings"}
        ]});
        let (n, capped) = parse_bases(&v, "Rings");
        assert_eq!(n, ["Amethyst Ring", "Biostatic Ring"]);
        assert!(!capped);
    }

    #[test]
    fn parses_mods() {
        let v = json!({"baseType": "Amethyst Ring", "ilvl": 82, "maxPrefixes": 3, "maxSuffixes": 3,
            "outcomesReport": {"weightConfidence": "verified_community", "outcomes": [
              {"familyId": "IncreasedMana", "name": "maximum Mana", "slot": "prefix", "tiers": [
                 {"displayTier": 1, "ilvlReq": 75, "statText": "+(165-179) to maximum Mana"},
                 {"displayTier": 2, "ilvlReq": 70, "statText": "+(150-164) to maximum Mana", "probability": 0.0125}]},
              {"familyId": "FireResistance", "name": "Fire Resistance", "slot": "suffix", "tiers": [
                 {"displayTier": 1, "ilvlReq": 82, "statText": "+(41-45)% to Fire Resistance"}]},
              {"familyId": "Odd", "name": "x", "slot": "corrupted", "tiers": [{"displayTier": 1}]},
              {"familyId": "Empty", "name": "y", "slot": "prefix", "tiers": []}
            ]}});
        let m = parse_mods(&v);
        assert_eq!(m.prefixes.len(), 1);
        assert_eq!(m.prefixes[0].id, "IncreasedMana");
        assert_eq!(m.prefixes[0].tiers[1], TierView { tier: 2, text: "+(150-164) to maximum Mana".into(), ilvl_req: 70, chance: Some(0.0125) });
        assert_eq!((m.prefixes[0].tiers[0].chance, m.weights.as_deref()), (None, Some("verified_community")));
        assert_eq!(m.suffixes.len(), 1);
        assert_eq!(m.base, "Amethyst Ring");
    }

    fn plan_fixture() -> Value {
        json!({"ok": true, "feasible": true, "infeasibleReason": null, "verdict": "craft",
          "mustHaveTargets": ["+(165-179) to maximum Mana (<=T3)"], "flexibleGoalsSummary": [], "warnings": ["w1", "w2"],
          "routes": [
            {"profileId": "safe_steady", "profileLabel": "中文", "expectedCostEx": 177.6, "p50CostEx": 121.0, "p80CostEx": 264.9, "p95CostEx": 400.0, "expectedClicks": 40.9, "expectedRestarts": 9.6, "weightConfidence": "unmeasured",
             "policySteps": [
               {"stepIndex": 1, "action": "Greater Orb of Transmutation", "omens": [], "goal": "g1", "hitProbability": 0.02, "stepCostEx": 1.4},
               {"stepIndex": 2, "action": "Perfect Regal Orb", "omens": ["Omen of Sinistral Coronation"], "goal": "推进稀有度", "hitProbability": 0.17, "stepCostEx": 0.6}]},
            {"profileId": "min_cost", "profileLabel": "x", "expectedCostEx": 177.5, "p50CostEx": 123.9, "p80CostEx": 264.3, "policySteps": []},
            {"profileId": "min_clicks", "p50CostEx": 1.0, "p80CostEx": 2.0},
            {"profileId": "extra", "p50CostEx": 1.0, "p80CostEx": 2.0}
          ]})
    }

    #[test]
    fn parses_plan_fixture() {
        let p = parse_plan(&plan_fixture());
        assert!(p.feasible);
        assert_eq!(p.routes.len(), 3);
        assert_eq!(p.routes[0].label, "Ổn định");
        assert_eq!(p.routes[0].p50_ex, 121.0);
        assert_eq!(p.routes[0].p95_ex, Some(400.0));
        assert_eq!((p.routes[0].expected_restarts, p.routes[0].weights.as_deref()), (Some(9.6), Some("unmeasured")));
        assert_eq!((p.routes[1].expected_restarts, p.routes[1].weights.as_deref()), (None, None));
        assert_eq!(p.routes[0].steps.len(), 2);
        assert_eq!(p.routes[0].steps[1].omens, ["Omen of Sinistral Coronation"]);
        assert_eq!(p.routes[1].p95_ex, None);
        assert_eq!(p.warnings.len(), 2);
        assert_eq!(p.must_have.len(), 1);
    }

    #[test]
    fn infeasible_plan_has_no_routes() {
        let p = parse_plan(&json!({"feasible": false, "infeasibleReason": "không đủ slot"}));
        assert!(!p.feasible && p.routes.is_empty());
        assert_eq!(p.infeasible_reason.as_deref(), Some("không đủ slot"));
    }

    #[test]
    fn saves_and_never_overwrites() {
        let tmp = std::env::temp_dir().join(format!("freecraft-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let s = spec(vec![pick("IncreasedMana", 3)], vec![]);
        let raw = plan_fixture();
        let id1 = save_blocking(&tmp, "Ring Mana", &s, &raw).unwrap();
        let id2 = save_blocking(&tmp, "Ring Mana", &s, &raw).unwrap();
        assert_eq!(id1, "ring-mana");
        assert_eq!(id2, "ring-mana-2");
        assert!(save_blocking(&tmp, "../x", &s, &raw).is_err());
        let plan_txt = std::fs::read_to_string(tmp.join("craft/ring-mana.plan.json")).unwrap();
        let plan = advisor_core::parse_plan(&plan_txt).expect("plan.json đọc được bằng parse_plan của app");
        assert!(!plan.routes.is_empty());
        let t: CraftTarget = serde_json::from_str(&std::fs::read_to_string(tmp.join("craft/ring-mana.target.json")).unwrap()).unwrap();
        assert_eq!(t.want, ["T3 IncreasedMana"]);
        assert_eq!(t.slot, "Ring 1");
        assert!(std::fs::read_to_string(tmp.join("craft/ring-mana.md")).unwrap().starts_with("# Ring Mana"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Cần pob2 thật: `cargo test -p poe2-overlay -- --ignored freecraft`.
    #[test]
    #[ignore]
    fn real_pob2_ring_two_mods() {
        let m = mods_blocking("Amethyst Ring", 82).unwrap();
        assert!(!m.prefixes.is_empty() && !m.suffixes.is_empty());
        let mana = m.prefixes.iter().find(|f| f.id == "IncreasedMana").expect("IncreasedMana");
        let fire = m.suffixes.iter().find(|f| f.id == "FireResistance").expect("FireResistance");
        let s = spec(vec![pick(&mana.id, 3), pick(&fire.id, 3)], vec![]);
        let p = plan_blocking(None, &s).unwrap();
        assert!(p.feasible);
        assert!(!p.routes.is_empty() && p.routes[0].p50_ex > 0.0);
        let b = bases_blocking("Rings").unwrap();
        assert!(b.bases.iter().any(|n| n == "Amethyst Ring"));
    }
}
