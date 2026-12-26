// SPDX-License-Identifier: GPL-3.0-or-later
//! Đọc `plan.json` + `regex.txt` trong thư mục build thành `BuildView`.

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::fmt;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Resists {
    pub fire: Option<f64>,
    pub cold: Option<f64>,
    pub lightning: Option<f64>,
    pub chaos: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Measured {
    pub engine: Option<String>,
    pub level: Option<u32>,
    pub dps: Option<f64>,
    pub ehp: Option<f64>,
    pub resists: Resists,
    pub spirit_free: Option<f64>,
    pub red_text: Vec<String>,
    /// Life / Energy Shield (từ measured hoặc `<PlayerStat>` của file PoB XML).
    pub life: Option<f64>,
    pub energy_shield: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Stage {
    pub id: String,
    pub level_from: Option<u32>,
    pub level_to: Option<u32>,
    pub zone_hint: Option<String>,
    pub main_skill: Option<String>,
    pub gems: Vec<Vec<String>>,
    pub gear: Vec<String>,
    pub tips: Vec<String>,
    pub simulated: bool,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RegexLine {
    pub label: String,
    pub pattern: String,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BuildView {
    pub name: String,
    pub class: Option<String>,
    pub ascendancy: Option<String>,
    pub main_skill: Option<String>,
    pub league: Option<String>,
    pub patch: Option<String>,
    pub measured: Measured,
    pub stages: Vec<Stage>,
    pub regex_lines: Vec<RegexLine>,
    pub vendor_regex: Option<String>,
    pub pob_code: Option<String>,
    /// Các cây passive (`<Spec>`) trong file PoB XML của build (`pobXml`); rỗng nếu không có file.
    pub trees: Vec<TreeSpec>,
    /// Nhóm kỹ năng + gem (từ `<Skills>` của PoB XML; không có file thì dựng từ trường `gems` của plan).
    pub skills: Vec<SkillGroup>,
    /// Đồ của build mẫu (PoB XML), theo ô.
    pub gear: Vec<crate::character::GearItem>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SkillGroup {
    pub label: Option<String>,
    pub enabled: bool,
    /// Nhóm đang chọn làm skill chính trong PoB.
    pub main: bool,
    pub gems: Vec<GemRef>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct GemRef {
    pub name: String,
    pub gem_id: Option<String>,
    pub level: Option<u32>,
    pub quality: Option<u32>,
    pub enabled: bool,
}

/// Một `<Spec>` của PoB: class, ascendancy và danh sách id node đã lấy (khớp `nodes` của bộ export cây chính thức).
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TreeSpec {
    pub title: Option<String>,
    pub tree_version: Option<String>,
    pub class_id: Option<u32>,
    pub ascend_class_id: Option<u32>,
    /// Ví dụ `Duelist2` (= `ascendancyId` trong dữ liệu cây).
    pub ascendancy_id: Option<String>,
    pub nodes: Vec<u32>,
    /// Node riêng của Weapon Set 1, 2, 3 (cũng nằm trong `nodes`).
    pub weapon_sets: [Vec<u32>; 3],
}

fn node_ids(tag: &str) -> Vec<u32> {
    xml_attr(tag, "nodes")
        .map(|v| v.split(',').filter_map(|n| n.trim().parse().ok()).filter(|n| !advisor_core::is_quest_node(*n)).collect())
        .unwrap_or_default()
}

fn xml_attr(tag: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let start = tag.find(&key)? + key.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_owned()).filter(|v| !v.is_empty())
}

/// Đọc mọi thẻ `<Spec ...>` và `<WeaponSet1..3>` bên trong (không cần thư viện XML: chỉ đọc thuộc tính của thẻ mở).
pub fn parse_specs(xml: &str) -> Vec<TreeSpec> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find("<Spec ") {
        let after = &rest[i..];
        let Some(end) = after.find('>') else { break };
        let tag = &after[..end];
        // Thân của Spec này: tới </Spec> hoặc Spec kế.
        let body = &after[end..];
        let body = &body[..body.find("</Spec>").unwrap_or(body.len())];
        let body = &body[..body.find("<Spec ").unwrap_or(body.len())];
        let weapon_sets = ["<WeaponSet1 ", "<WeaponSet2 ", "<WeaponSet3 "].map(|open| {
            let Some(at) = body.find(open) else { return Vec::new() };
            let t = &body[at..];
            node_ids(&t[..t.find('>').unwrap_or(t.len())])
        });
        out.push(TreeSpec {
            title: xml_attr(tag, "title"),
            tree_version: xml_attr(tag, "treeVersion"),
            class_id: xml_attr(tag, "classId").and_then(|v| v.parse().ok()),
            ascend_class_id: xml_attr(tag, "ascendClassId").and_then(|v| v.parse().ok()),
            ascendancy_id: xml_attr(tag, "ascendancyInternalId"),
            nodes: node_ids(tag),
            weapon_sets,
        });
        rest = &after[end..];
    }
    out
}

fn xml_unescape(s: &str) -> String {
    s.replace("&apos;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// Đọc các nhóm `<Skill>` của SkillSet đang dùng (`activeSkillSet`; không có thì set đầu; không có SkillSet thì cả `<Skills>`).
/// Bỏ nhóm không có gem.
pub fn parse_skills(xml: &str) -> Vec<SkillGroup> {
    let Some(i) = xml.find("<Skills") else { return Vec::new() };
    let body_all = &xml[i..];
    let body_all = body_all.find("</Skills>").map_or(body_all, |e| &body_all[..e]);
    let head_end = body_all.find('>').unwrap_or(body_all.len());
    let active = xml_attr(&body_all[..head_end], "activeSkillSet");
    let mut body = &body_all[head_end..];
    // Chọn SkillSet.
    let mut chosen: Option<&str> = None;
    let mut rest = body;
    while let Some(j) = rest.find("<SkillSet ") {
        let after = &rest[j..];
        let end = after.find("</SkillSet>").unwrap_or(after.len());
        let tag_end = after.find('>').unwrap_or(0);
        let id = xml_attr(&after[..tag_end], "id");
        let range = &after[tag_end..end];
        if chosen.is_none() {
            chosen = Some(range);
        }
        if id.is_some() && id == active {
            chosen = Some(range);
            break;
        }
        rest = &after[end..];
    }
    if let Some(c) = chosen {
        body = c;
    }
    let main: usize = xml.find("<Build ").and_then(|b| {
        let t = &xml[b..];
        xml_attr(&t[..t.find('>')?], "mainSocketGroup")?.parse().ok()
    }).unwrap_or(0);
    let mut nth = 0;
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(j) = rest.find("<Skill ") {
        nth += 1;
        let after = &rest[j..];
        let end = after.find("</Skill>").unwrap_or(after.len());
        let block = &after[..end];
        let tag_end = block.find('>').unwrap_or(block.len());
        let tag = &block[..tag_end];
        let mut gems = Vec::new();
        let mut g = block;
        while let Some(k) = g.find("<Gem ") {
            let ga = &g[k..];
            let ge = ga.find('>').unwrap_or(ga.len());
            let gt = &ga[..ge];
            if let Some(name) = xml_attr(gt, "nameSpec") {
                gems.push(GemRef {
                    name: xml_unescape(&name),
                    gem_id: xml_attr(gt, "gemId"),
                    level: xml_attr(gt, "level").and_then(|v| v.parse().ok()),
                    quality: xml_attr(gt, "quality").and_then(|v| v.parse().ok()),
                    enabled: xml_attr(gt, "enabled").as_deref() != Some("false"),
                });
            }
            g = &ga[ge..];
        }
        if !gems.is_empty() {
            out.push(SkillGroup {
                label: xml_attr(tag, "label").map(|l| xml_unescape(&l)),
                enabled: xml_attr(tag, "enabled").as_deref() != Some("false"),
                main: nth == main,
                gems,
            });
        }
        rest = &after[end..];
    }
    out
}

/// Dựng nhóm từ trường `gems` của plan (không có file XML): chỉ có tên.
fn skills_from_names(groups: &[Vec<String>]) -> Vec<SkillGroup> {
    groups
        .iter()
        .filter(|g| !g.is_empty())
        .map(|g| SkillGroup {
            label: None,
            enabled: true,
            main: false,
            gems: g
                .iter()
                .map(|n| GemRef { name: n.clone(), enabled: true, ..Default::default() })
                .collect(),
        })
        .collect()
}

/// Giá trị `<PlayerStat stat="name" value="…">` trong PoB XML.
fn player_stat(xml: &str, name: &str) -> Option<f64> {
    let key = format!("stat=\"{name}\" value=\"");
    let rest = &xml[xml.find(&key)? + key.len()..];
    rest[..rest.find('"')?].parse().ok()
}

#[cfg(test)]
mod player_stat_tests {
    #[test]
    fn reads_player_stat() {
        let x = r#"<Build><PlayerStat stat="Life" value="2037" /><PlayerStat stat="EnergyShield" value="68.5" /></Build>"#;
        assert_eq!(super::player_stat(x, "Life"), Some(2037.0));
        assert_eq!(super::player_stat(x, "EnergyShield"), Some(68.5));
        assert_eq!(super::player_stat(x, "Mana"), None);
    }
}

/// Nội dung file `pobXml` của plan (nếu có).
fn read_pob_xml(dir: &Path, plan_text: &str) -> Option<String> {
    let v = serde_json::from_str::<Value>(plan_text.trim_start_matches('\u{feff}')).ok()?;
    let name = v.get("pobXml").and_then(Value::as_str).filter(|s| !s.trim().is_empty())?;
    std::fs::read(dir.join(name)).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// JSON object giữ nguyên mọi cặp khoá/giá trị theo thứ tự, kể cả khoá lặp
/// (plan thật có `ascendancy` xuất hiện 2 lần: tên và danh sách mục tiêu).
struct Entries(Vec<(String, Value)>);

impl<'de> Deserialize<'de> for Entries {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Entries;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Entries, A::Error> {
                let mut v = Vec::new();
                while let Some(kv) = m.next_entry::<String, Value>()? {
                    v.push(kv);
                }
                Ok(Entries(v))
            }
        }
        d.deserialize_map(V)
    }
}

impl Entries {
    fn all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Value> {
        self.0.iter().filter(move |(k, _)| k == key).map(|(_, v)| v)
    }
    fn str(&self, key: &str) -> Option<String> {
        self.all(key).find_map(|v| v.as_str().map(str::to_owned))
    }
    fn last<'a>(&'a self, key: &'a str) -> Option<&'a Value> {
        self.all(key).last()
    }
}

fn str_of(v: &Value, key: &str) -> Option<String> {
    v.get(key)?.as_str().map(str::to_owned)
}
fn num_of(v: &Value, key: &str) -> Option<f64> {
    v.get(key)?.as_f64()
}
fn uint_of(v: &Value, key: &str) -> Option<u32> {
    v.get(key)?.as_u64().and_then(|n| u32::try_from(n).ok())
}
fn strings_of(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

/// `[["a","b"],["c"]]` → nhóm; phần tử không phải mảng bị bỏ (vd chuỗi "xem gems ở trên").
fn gem_groups(v: Option<&Value>) -> Vec<Vec<String>> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_array)
                .map(|g| g.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
                .collect()
        })
        .unwrap_or_default()
}

fn parse_measured(v: Option<&Value>) -> Measured {
    let Some(m) = v else {
        return Measured::default();
    };
    let r = m.get("resists");
    let res = |k: &str| r.and_then(|r| num_of(r, k));
    Measured {
        engine: str_of(m, "engine"),
        level: uint_of(m, "level"),
        dps: num_of(m, "dps"),
        ehp: num_of(m, "ehp"),
        resists: Resists {
            fire: res("fire"),
            cold: res("cold"),
            lightning: res("lightning"),
            chaos: res("chaos"),
        },
        spirit_free: num_of(m, "spiritFree"),
        red_text: strings_of(m, "redText"),
        life: num_of(m, "life"),
        energy_shield: num_of(m, "energyShield"),
    }
}

fn parse_stage(v: &Value) -> Stage {
    Stage {
        id: str_of(v, "id").unwrap_or_default(),
        level_from: uint_of(v, "levelFrom"),
        level_to: uint_of(v, "levelTo"),
        zone_hint: str_of(v, "zoneHint"),
        main_skill: str_of(v, "mainSkill"),
        gems: gem_groups(v.get("gems")),
        gear: strings_of(v, "gear"),
        tips: strings_of(v, "tips"),
        simulated: v.get("simulated").and_then(Value::as_bool).unwrap_or(false),
    }
}

/// Mỗi dòng `<nhãn>: "<pattern>"`; bỏ dòng `##` và dòng không có cặp ngoặc kép.
pub fn parse_regex_txt(text: &str) -> Vec<RegexLine> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("##") || !line.ends_with('"') {
            continue;
        }
        let body = &line[..line.len() - 1];
        let Some(sep) = body.find(": \"") else {
            continue;
        };
        let pattern = &body[sep + 3..];
        let label = body[..sep].trim();
        if pattern.is_empty() || label.is_empty() {
            continue;
        }
        out.push(RegexLine {
            label: label.to_owned(),
            pattern: pattern.to_owned(),
        });
    }
    out
}

pub fn parse_plan(text: &str, regex_text: Option<&str>, pob_code: Option<String>) -> Result<BuildView, String> {
    let text = text.trim_start_matches('\u{feff}');
    let e: Entries = serde_json::from_str(text).map_err(|e| format!("plan.json không phải JSON hợp lệ: {e}"))?;
    let stages = e
        .last("stages")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(parse_stage).collect())
        .unwrap_or_default();
    let pob_raw = e.str("pobCode");
    Ok(BuildView {
        name: e.str("name").or_else(|| e.str("id")).unwrap_or_default(),
        class: e.str("class"),
        ascendancy: e.str("ascendancy"),
        main_skill: e.str("mainSkill"),
        league: e.str("league"),
        patch: e.str("patch"),
        measured: parse_measured(e.last("measured")),
        stages,
        regex_lines: regex_text.map(parse_regex_txt).unwrap_or_default(),
        vendor_regex: e.str("vendorRegex"),
        pob_code: pob_code.or(pob_raw),
        trees: Vec::new(),
        skills: skills_from_names(&gem_groups(e.last("gems"))),
        gear: Vec::new(),
    })
}

/// `pobCode` trong plan có thể là tên file (vd `pob-code.txt`) nằm trong thư mục build.
fn read_pob_code(dir: &Path, text: &str) -> Option<String> {
    let e: Entries = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let name = e.str("pobCode")?;
    if name.contains(['/', '\\']) || !name.ends_with(".txt") {
        return None;
    }
    let code = std::fs::read_to_string(dir.join(&name)).ok()?;
    let code = code.trim();
    (!code.is_empty()).then(|| code.to_owned())
}

/// PoB XML của build, nếu plan có khai.
pub fn pob_xml(dir: &Path) -> Option<String> {
    let text = std::fs::read(dir.join("plan.json")).ok()?;
    read_pob_xml(dir, &String::from_utf8_lossy(&text))
}

pub fn load_build(dir: &Path) -> Result<BuildView, String> {
    let plan_path = dir.join("plan.json");
    let bytes = std::fs::read(&plan_path).map_err(|e| format!("không đọc được {}: {e}", plan_path.display()))?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let regex_text = std::fs::read(dir.join("regex.txt"))
        .ok()
        .map(|b| String::from_utf8_lossy(&b).into_owned());
    let pob = read_pob_code(dir, &text);
    let mut view = parse_plan(&text, regex_text.as_deref(), pob)?;
    if let Some(xml) = read_pob_xml(dir, &text) {
        view.measured.life = view.measured.life.or_else(|| player_stat(&xml, "Life"));
        view.measured.energy_shield = view.measured.energy_shield.or_else(|| player_stat(&xml, "EnergyShield"));
        view.trees = parse_specs(&xml);
        view.gear = crate::character::gear_of(&xml);
        let sk = parse_skills(&xml);
        if !sk.is_empty() {
            view.skills = sk;
        }
    }
    Ok(view)
}

/// Tóm tắt một build trong thư mục gốc.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BuildSummary {
    pub dir: String,
    pub name: String,
    pub class: Option<String>,
    pub ascendancy: Option<String>,
    pub main_skill: Option<String>,
}

/// Các thư mục con trực tiếp của `root` có `plan.json` đọc được, sắp theo tên; thư mục lỗi bị bỏ qua.
pub fn list_builds(root: &Path) -> Result<Vec<BuildSummary>, String> {
    let rd = std::fs::read_dir(root).map_err(|e| format!("không đọc được {}: {e}", root.display()))?;
    let mut out: Vec<BuildSummary> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.join("plan.json").is_file())
        .filter_map(|p| {
            let v = load_build(&p).ok()?;
            Some(BuildSummary {
                dir: p.to_string_lossy().into_owned(),
                name: v.name,
                class: v.class,
                ascendancy: v.ascendancy,
                main_skill: v.main_skill,
            })
        })
        .collect();
    out.sort_by_key(|b| b.name.to_lowercase());
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn specs_from_pob_xml() {
        let xml = r#"<PathOfBuilding2><Tree activeSpec="1"><Spec ascendClassId="2" ascendancyInternalId="Duelist2" classId="3" masteryEffects="" nodes="750,1221, 2455" treeVersion="1_0"><URL/></Spec><Spec title="Lv 30" classId="3" nodes=""></Spec></Tree></PathOfBuilding2>"#;
        let v = super::parse_specs(xml);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].class_id, Some(3));
        assert_eq!(v[0].ascend_class_id, Some(2));
        assert_eq!(v[0].ascendancy_id.as_deref(), Some("Duelist2"));
        assert_eq!(v[0].tree_version.as_deref(), Some("1_0"));
        assert_eq!(v[0].nodes, vec![750, 1221, 2455]);
        assert_eq!(v[1].title.as_deref(), Some("Lv 30"));
        assert!(v[1].nodes.is_empty());
        assert!(super::parse_specs("no spec").is_empty());
    }

    #[test]
    fn weapon_sets_stay_with_their_spec() {
        let xml = r#"<Tree><Spec title="A" nodes="1,2,3,4"><URL>x</URL><WeaponSet1 nodes="2"/><WeaponSet3 nodes="3, 4"/></Spec><Spec title="B" nodes="5"/><Spec title="C" nodes="6,7"><WeaponSet2 nodes="7"/></Spec></Tree>"#;
        let v = super::parse_specs(xml);
        assert_eq!(v[0].weapon_sets, [vec![2u32], vec![], vec![3, 4]]);
        assert!(v[1].weapon_sets.iter().all(|w| w.is_empty()));
        assert_eq!(v[2].weapon_sets, [vec![], vec![7u32], vec![]]);
    }

    #[test]
    fn skills_from_pob_xml() {
        let xml = r#"<Skills activeSkillSet="2"><SkillSet id="1"><Skill enabled="true" label=""><Gem enabled="true" nameSpec="Old" level="1"/></Skill></SkillSet><SkillSet id="2"><Skill enabled="true" label="Main"><Gem enabled="true" gemId="Metadata/X" level="16" nameSpec="Charged Slash" quality="20"/><Gem enabled="false" nameSpec="Elemental Armament II" level="1" quality="0"/></Skill><Skill enabled="false" label=""></Skill></SkillSet></Skills>"#;
        let s = super::parse_skills(xml);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].label.as_deref(), Some("Main"));
        assert_eq!(s[0].gems.len(), 2);
        assert_eq!(s[0].gems[0].name, "Charged Slash");
        assert_eq!(s[0].gems[0].level, Some(16));
        assert_eq!(s[0].gems[0].quality, Some(20));
        assert!(!s[0].gems[1].enabled);
        let flat = r#"<Skills><Skill enabled="true"><Gem nameSpec="A"/></Skill></Skills>"#;
        assert_eq!(super::parse_skills(flat).len(), 1);
        assert!(super::parse_skills("none").is_empty());
    }

    #[test]
    fn skills_fallback_from_names() {
        let g = super::skills_from_names(&[vec!["A".into(), "B".into()], vec![]]);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].gems[1].name, "B");
        assert!(g[0].gems[0].enabled && g[0].gems[0].level.is_none());
    }

    use super::*;
    use std::path::PathBuf;

    #[test]
    fn lists_real_builds() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../builds");
        let l = list_builds(&root).unwrap();
        let k = l.iter().find(|b| b.dir.replace('\\', "/").ends_with("knight_cs")).expect("knight_cs");
        assert_eq!(k.main_skill.as_deref(), Some("Charged Slash"));
        assert!(list_builds(&root.join("nope")).is_err());
    }

    fn knight_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../builds/knight_cs")
    }

    #[test]
    fn loads_real_knight_plan() {
        let b = load_build(&knight_dir()).unwrap();
        assert!(b.name.starts_with("Charged Slash Knight"));
        assert_eq!(b.class.as_deref(), Some("Duelist"));
        assert_eq!(b.ascendancy.as_deref(), Some("Knight"));
        assert_eq!(b.main_skill.as_deref(), Some("Charged Slash"));
        assert_eq!(b.measured.level, Some(79));
        assert_eq!(b.measured.dps, Some(11453.0));
        assert_eq!(b.measured.resists.lightning, Some(47.0));
        assert_eq!(b.measured.spirit_free, Some(96.0));
        assert_eq!(b.measured.red_text.len(), 1);
        assert_eq!(b.stages.len(), 4);
        assert_eq!(b.stages[0].id, "act1");
        assert!(!b.stages[0].simulated);
        assert!(b.stages[3].simulated);
        assert!(b.stages[3].gems.is_empty());
        assert_eq!(b.stages[0].gems[0][0], "Charged Slash");
        assert_eq!(b.vendor_regex.as_deref(), Some("\"mov|m li|resist|s-s\""));
        assert!(!b.regex_lines.is_empty());
        assert!(b.regex_lines[0].label.starts_with("starter"));
        assert_eq!(b.regex_lines[0].pattern, "mov|m li|resist|s-s");
    }

    #[test]
    fn minimal_plan_ok() {
        let b = parse_plan(r#"{"name":"X"}"#, None, None).unwrap();
        assert_eq!(b.name, "X");
        assert!(b.stages.is_empty());
        assert!(b.regex_lines.is_empty());
        assert_eq!(b.measured, Measured::default());
        assert!(b.vendor_regex.is_none());
    }

    #[test]
    fn invalid_json_errors() {
        assert!(parse_plan("not json", None, None).is_err());
        assert!(parse_plan("[]", None, None).is_err());
    }

    #[test]
    fn missing_plan_errors() {
        assert!(load_build(&knight_dir().join("nope")).is_err());
    }

    #[test]
    fn regex_sample() {
        let t = "## English (intl)\nstarter (a, b): \"x|y\"\nNguồn: không ngoặc\nlabel 2: \"a \\\"q\\\" b\"\n\n: \"p\"\n";
        let r = parse_regex_txt(t);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].label, "starter (a, b)");
        assert_eq!(r[0].pattern, "x|y");
        assert_eq!(r[1].label, "label 2");
    }
}
