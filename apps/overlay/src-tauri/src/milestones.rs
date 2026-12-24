//! Mốc build theo level: đọc `builds/<build>/milestones/L<level>_<white|magic>.xml` (PoB XML), chỉ lấy cây + nhóm gem.
//! Bộ quét tag tối thiểu (không thêm crate XML): đủ cho file PoB, chỉ đọc.
use serde::Serialize;
use std::path::Path;

#[derive(Serialize, Debug, PartialEq, Eq, Clone)]
pub struct MilestoneGem {
    pub skill: String,
    pub supports: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq, Eq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Milestone {
    pub level: u32,
    pub class_id: Option<u32>,
    pub ascendancy_id: Option<String>,
    pub nodes: Vec<u32>,
    pub gems: Vec<MilestoneGem>,
}

pub(crate) fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// (tên tag, thuộc tính) của mọi tag mở (kể cả tự đóng). Bỏ qua tag đóng, `<?`, `<!`.
pub(crate) fn tags(xml: &str) -> Vec<(String, Vec<(String, String)>)> {
    let b = xml.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'<' {
            i += 1;
            continue;
        }
        // tìm '>' ngoài dấu nháy
        let mut j = i + 1;
        let mut q: u8 = 0;
        while j < b.len() {
            let c = b[j];
            if q != 0 {
                if c == q {
                    q = 0;
                }
            } else if c == b'"' || c == b'\'' {
                q = c;
            } else if c == b'>' {
                break;
            }
            j += 1;
        }
        let body = &xml[i + 1..j.min(b.len())];
        i = j + 1;
        if body.starts_with('/') || body.starts_with('?') || body.starts_with('!') {
            continue;
        }
        let body = body.trim_end_matches('/').trim();
        let name_end = body.find(char::is_whitespace).unwrap_or(body.len());
        let name = body[..name_end].to_string();
        let mut attrs = Vec::new();
        let mut rest = body[name_end..].trim_start();
        while let Some(eq) = rest.find('=') {
            let key = rest[..eq].trim().to_string();
            let after = rest[eq + 1..].trim_start();
            let Some(qc) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else { break };
            let Some(end) = after[1..].find(qc) else { break };
            attrs.push((key, unescape(&after[1..1 + end])));
            rest = after[end + 2..].trim_start();
        }
        out.push((name, attrs));
    }
    out
}

pub(crate) fn attr<'a>(a: &'a [(String, String)], k: &str) -> Option<&'a str> {
    a.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

/// `<Build level="N" …>` của file PoB (level nhân vật lúc xuất mã).
pub fn build_level(xml: &str) -> Option<u32> {
    tags(xml).into_iter().find(|(n, _)| n == "Build").and_then(|(_, a)| attr(&a, "level").and_then(|v| v.parse().ok()))
}

pub fn parse_milestone(xml: &str, level_hint: u32) -> Milestone {
    let mut m = Milestone { level: level_hint, class_id: None, ascendancy_id: None, nodes: vec![], gems: vec![] };
    let mut in_skills = false;
    // (đang bật?, skill, supports)
    let mut group: Option<(bool, Option<String>, Vec<String>)> = None;
    let flush = |g: &mut Option<(bool, Option<String>, Vec<String>)>, gems: &mut Vec<MilestoneGem>| {
        if let Some((true, Some(skill), supports)) = g.take() {
            gems.push(MilestoneGem { skill, supports });
        }
    };
    for (name, a) in tags(xml) {
        match name.as_str() {
            "Spec" if m.class_id.is_none() && m.nodes.is_empty() => {
                m.class_id = attr(&a, "classId").and_then(|v| v.parse().ok());
                if attr(&a, "ascendClassId").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0) > 0 {
                    m.ascendancy_id = attr(&a, "ascendancyInternalId").map(str::to_string).filter(|s| s != "nil");
                }
                m.nodes = attr(&a, "nodes")
                    .unwrap_or("")
                    .split(',')
                    .filter_map(|s| s.trim().parse().ok())
                    .filter(|n| !advisor_core::is_quest_node(*n))
                    .collect();
            }
            "Skills" => in_skills = true,
            "Skill" if in_skills => {
                flush(&mut group, &mut m.gems);
                group = Some((attr(&a, "enabled") != Some("false"), None, vec![]));
            }
            "Gem" if in_skills => {
                let Some(g) = group.as_mut() else { continue };
                if attr(&a, "enabled") == Some("false") {
                    continue;
                }
                let Some(n) = attr(&a, "nameSpec").filter(|s| !s.is_empty()) else { continue };
                let support = attr(&a, "skillId").is_some_and(|s| s.starts_with("Support"))
                    || attr(&a, "gemId").is_some_and(|s| s.contains("SupportGem"));
                if support {
                    g.2.push(n.to_string());
                } else if g.1.is_none() {
                    g.1 = Some(n.to_string());
                }
            }
            _ => {}
        }
    }
    flush(&mut group, &mut m.gems);
    m
}

/// `L16_white.xml` → (16, true). Biến thể khác `white`/`magic` bị bỏ.
fn parse_name(f: &str) -> Option<(u32, bool)> {
    let stem = f.strip_suffix(".xml")?.strip_prefix('L')?;
    let (lv, var) = stem.split_once('_')?;
    let white = match var {
        "white" => true,
        "magic" => false,
        _ => return None,
    };
    Some((lv.parse().ok()?, white))
}

/// Mốc của build, sắp theo level; mỗi level lấy `_white`, không có thì `_magic`. Thư mục không có → rỗng.
pub fn load_milestones(build_dir: &Path) -> Vec<Milestone> {
    let Ok(rd) = std::fs::read_dir(build_dir.join("milestones")) else { return vec![] };
    let mut best: std::collections::BTreeMap<u32, (bool, std::path::PathBuf)> = Default::default();
    for e in rd.flatten() {
        let Some((lv, white)) = e.file_name().to_str().and_then(parse_name) else { continue };
        let better = best.get(&lv).is_none_or(|(w, _)| white && !*w);
        if better {
            best.insert(lv, (white, e.path()));
        }
    }
    best.into_iter()
        .filter_map(|(lv, (_, p))| std::fs::read_to_string(p).ok().map(|x| parse_milestone(&x, lv)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<PathOfBuilding2>
	<Build level="16" className="Duelist" />
	<Tree activeSpec="1">
		<Spec ascendClassId="2" ascendancyInternalId="Duelist2" classId="3" nodes="1,22, 333" treeVersion="1_0">
		</Spec>
	</Tree>
	<Skills activeSkillSet="1">
		<SkillSet id="1">
			<Skill enabled="true" label="">
				<Gem enabled="true" gemId="Metadata/Items/Gems/SkillGemCharged" nameSpec="Charged Slash" skillId="ChargedSlashPlayer" />
				<Gem enabled="true" gemId="Metadata/Items/Gems/SupportGemX" nameSpec="Fire &amp; Ice II" skillId="SupportFirePlayer" />
				<Gem enabled="false" gemId="Metadata/Items/Gems/SupportGemY" nameSpec="Off" skillId="SupportOffPlayer" />
			</Skill>
			<Skill enabled="false"><Gem enabled="true" nameSpec="Hidden" skillId="HiddenPlayer" gemId="g"/></Skill>
			<Skill enabled="true"><Gem enabled="true" nameSpec="Cyclone" skillId="CyclonePlayer" gemId="g"/></Skill>
		</SkillSet>
	</Skills>
</PathOfBuilding2>"#;

    #[test]
    fn parses_spec_and_gems() {
        let m = parse_milestone(XML, 16);
        assert_eq!(m.class_id, Some(3));
        assert_eq!(m.ascendancy_id.as_deref(), Some("Duelist2"));
        assert_eq!(m.nodes, vec![1, 22, 333]);
        assert_eq!(
            m.gems,
            vec![
                MilestoneGem { skill: "Charged Slash".into(), supports: vec!["Fire & Ice II".into()] },
                MilestoneGem { skill: "Cyclone".into(), supports: vec![] },
            ]
        );
    }

    #[test]
    fn build_level_attr() {
        assert_eq!(build_level(r#"<PathOfBuilding2><Build level="37" className="Duelist"/></PathOfBuilding2>"#), Some(37));
        assert_eq!(build_level("<PathOfBuilding2/>"), None);
    }

    #[test]
    fn file_names() {
        assert_eq!(parse_name("L16_white.xml"), Some((16, true)));
        assert_eq!(parse_name("L40_magic.xml"), Some((40, false)));
        assert_eq!(parse_name("L40_rare.xml"), None);
        assert_eq!(parse_name("notes.txt"), None);
    }

    #[test]
    fn loads_sorted_prefers_white_and_missing_dir_is_empty() {
        let root = std::env::temp_dir().join(format!("ms_test_{}", std::process::id()));
        let d = root.join("milestones");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("L40_magic.xml"), XML).unwrap();
        std::fs::write(d.join("L16_magic.xml"), XML.replace("1,22, 333", "9")).unwrap();
        std::fs::write(d.join("L16_white.xml"), XML).unwrap();
        let v = load_milestones(&root);
        assert_eq!(v.iter().map(|m| m.level).collect::<Vec<_>>(), vec![16, 40]);
        assert_eq!(v[0].nodes, vec![1, 22, 333]);
        std::fs::remove_dir_all(&root).ok();
        assert!(load_milestones(&root).is_empty());
    }
}
