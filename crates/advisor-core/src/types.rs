use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Playstyle {
    Melee,
    RangedAttack,
    Spell,
    Minion,
    TotemTrap,
    Dot,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Softcore,
    Hardcore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Starter,
    Mid,
    High,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct League {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub mode: Mode,
    #[serde(default)]
    pub ssf: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Classes {
    #[serde(default)]
    pub prefer: Vec<String>,
    #[serde(default)]
    pub avoid: Vec<String>,
}

/// Weights 0-5; a missing key counts as 0.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Priorities {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_speed: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss_damage: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub survivability: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub league_start: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simplicity: Option<u8>,
}

impl Priorities {
    pub fn weight(&self, axis: &str) -> f64 {
        let w = match axis {
            "clear_speed" => self.clear_speed,
            "boss_damage" => self.boss_damage,
            "survivability" => self.survivability,
            "league_start" => self.league_start,
            "simplicity" => self.simplicity,
            _ => None,
        };
        f64::from(w.unwrap_or(0))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub tier: Tier,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divine: Option<f64>,
}

/// Mirrors `schema/requirements.schema.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    pub league: League,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classes: Option<Classes>,
    pub playstyle: Vec<Playstyle>,
    pub priorities: Priorities,
    pub budget: Budget,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub avoid_mechanics: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl Requirements {
    /// Parse and check the constraints serde cannot express (playstyle non-empty, weights 0-5, divine >= 0).
    pub fn from_json(s: &str) -> Result<Self, String> {
        let r: Requirements = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if r.playstyle.is_empty() {
            return Err("playstyle must have at least one item".into());
        }
        for (n, w) in [
            ("clear_speed", r.priorities.clear_speed),
            ("boss_damage", r.priorities.boss_damage),
            ("survivability", r.priorities.survivability),
            ("league_start", r.priorities.league_start),
            ("simplicity", r.priorities.simplicity),
        ] {
            if w.is_some_and(|w| w > 5) {
                return Err(format!("priorities.{n} must be 0-5"));
            }
        }
        if r.budget.divine.is_some_and(|d| d < 0.0) {
            return Err("budget.divine must be >= 0".into());
        }
        Ok(r)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Qualitative {
    pub buttons: u8,
    /// 0-5
    pub league_start: u8,
    /// 0-5
    pub clear: u8,
    #[serde(default)]
    pub budget_divine: Option<f64>,
    #[serde(default)]
    pub core_uniques: Vec<String>,
    #[serde(default)]
    pub unsimulated: Vec<String>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Metrics {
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
    /// Added for the report footer ("pob2 <version>"); absent in older files.
    #[serde(default)]
    pub pob2_version: Option<String>,
    #[serde(default)]
    pub patch_mismatch: bool,
    #[serde(default)]
    pub red_text_core: u32,
    #[serde(default)]
    pub red_text_required: bool,
    #[serde(default)]
    pub warnings: Vec<String>,
    /// RFC3339 UTC
    pub collected_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Candidate {
    pub id: String,
    pub name: String,
    pub class: String,
    pub ascendancy: String,
    pub main_skill: String,
    pub playstyle: Vec<Playstyle>,
    #[serde(default)]
    pub guide_url: Option<String>,
    pub pob_source: String,
    pub qualitative: Qualitative,
    #[serde(default)]
    pub metrics: Option<Metrics>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CandidatesFile {
    pub candidates: Vec<Candidate>,
}
