//! Types and scoring for the PoE2 build advisor. Engine numbers only ever come from pob2 output
//! stored in `Metrics`; this crate never estimates them.

mod craft_fit;
mod levels;
mod craft_price;
mod render;
mod score;
mod types;

pub use craft_fit::{
    fit, parse_plan, parse_rfc3339, render_fit_markdown_vi, CraftPlan, CurrencyEntry, FitError, FitReport, Inventory,
    ItemEntry,
};
pub use levels::{
    adjacent_candidates, available_points, build_level, compute_levels, default_quest_points, hash_parts, is_quest_node, load_stages,
    quest_points_from_campaign, replace_spec_nodes, spec_nodes, target_paths, AddedNode, Gain, LevelEntry, LevelsFile,
    Plan, Pob2Scorer, Scorer, Stage, TreeGraph,
};
pub use levels::{prepare as prepare_levels, read_valid_levels, spec_class_id};
pub use craft_price::{price_key, price_needs, price_report, PriceMap, Pricing, RouteOption};
pub use render::render_markdown_vi;
pub use score::{now_rfc3339, score, Ranked, ScoreReport, AXES};
pub use types::*;
