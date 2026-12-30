// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng giá cho filter (spec 30): unique và currency từ poe.ninja, base trắng đo trên chợ.
//! Chỉ gọi mạng khi người dùng cài filter hoặc bấm đo một base (và khi tự cập nhật filter đang bật).

use crate::config::{FilterExtra, KeepBase};
use crate::filterextra::{gem_level, Kind, Valued, SKILL_GEM};
use crate::itemdb::{base_in, is_gear};
use crate::ninja::{self, NinjaErr};
use crate::prices::estimate;
use crate::AppState;
use crate::trade::{self, Limiter, MiscFilter, Mode, QueryDraft};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter, Manager, State};

/// Nhóm poe.ninja của đồ xếp chồng (cùng API với giá trị kho).
const STACK_TYPES: [&str; 15] = [
    "Currency", "Fragments", "Abyss", "UncutGems", "LineageSupportGems", "Essences", "SoulCores", "Idols", "Runes", "Ritual",
    "Expedition", "Delirium", "Breach", "Verisium", "Forgemarks",
];
const UNIQUE_TYPES: [&str; 8] = [
    "UniqueWeapons", "UniqueArmours", "UniqueAccessories", "UniqueJewels", "UniqueFlasks", "UniqueCharms", "UniqueTablets",
    "UniqueSanctumRelics",
];
const FRESH_SECS: u64 = 12 * 3600;
/// Người dùng tự bấm lấy giá thì chỉ bỏ qua nhóm vừa lấy xong (poe.ninja gom giá theo giờ).
const MANUAL_SECS: u64 = 10 * 60;
/// Ít tin hơn thì giá poe.ninja thường là giá đăng bừa.
const MIN_LISTINGS: u64 = 5;
/// ilvl tối thiểu cho base của build: từ đây các mod tier cao bắt đầu mở.
const BUILD_ILVL: u32 = 75;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniquePrice {
    pub name: String,
    pub base: String,
    pub ex: f64,
    pub listings: u64,
}

/// Giá một nhóm poe.ninja, có tuổi riêng: xem một unique chỉ phải lấy nhóm của nó.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Part {
    pub at: u64,
    #[serde(default)]
    pub uniques: Vec<UniquePrice>,
    #[serde(default)]
    pub stacks: Vec<(String, f64)>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Valuables {
    pub league: String,
    pub parts: BTreeMap<String, Part>,
    pub version: u32,
}

/// 1: giá unique lưu trước đó thiếu món chỉ có bản Corrupted, lấy lại một lần.
const VERSION: u32 = 1;

impl Valuables {
    pub fn uniques(&self) -> impl Iterator<Item = &UniquePrice> {
        self.parts.values().flat_map(|p| &p.uniques)
    }
    pub fn stacks(&self) -> impl Iterator<Item = &(String, f64)> {
        self.parts.values().flat_map(|p| &p.stacks)
    }
}

/// Bỏ bản Corrupted khi có bản thường: giá của nó không phải giá món vừa rơi. Chỉ có bản Corrupted (The Adorned, Voices…) thì
/// món đó luôn rơi ra Corrupted, giữ lại.
pub fn parse_uniques(v: &Value) -> Vec<UniquePrice> {
    let core = &v["core"];
    let ex = if core["primary"] == "exalted" { Some(1.0) } else { core["rates"]["exalted"].as_f64() };
    let (Some(ex), Some(lines)) = (ex, v["lines"].as_array()) else { return Vec::new() };
    let bad = |l: &Value| l["corrupted"].as_bool().unwrap_or(false);
    let clean: HashSet<_> = lines.iter().filter(|l| !bad(l)).map(|l| (l["name"].as_str(), l["baseType"].as_str())).collect();
    lines
        .iter()
        .filter(|l| !bad(l) || !clean.contains(&(l["name"].as_str(), l["baseType"].as_str())))
        .filter_map(|l| {
            Some(UniquePrice {
                name: l["name"].as_str()?.to_owned(),
                base: l["baseType"].as_str()?.to_owned(),
                ex: l["primaryValue"].as_f64().filter(|x| *x > 0.0)? * ex,
                listings: l["listingCount"].as_u64().unwrap_or(0),
            })
        })
        .collect()
}

pub fn load(path: &Path) -> Option<Valuables> {
    let mut v: Valuables = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    if v.version < VERSION {
        v.parts.values_mut().filter(|p| !p.uniques.is_empty()).for_each(|p| p.at = 0); // vẫn dùng được khi mất mạng
        v.version = VERSION;
    }
    Some(v)
}

/// Mọi nhóm cần cho filter.
pub fn all_types() -> Vec<&'static str> {
    STACK_TYPES.into_iter().chain(UNIQUE_TYPES).collect()
}

/// Lấy các nhóm `types` đã cũ hơn 12 giờ (giãn 2 giây mỗi lượt; đủ cả bộ ~45 giây), lưu ngay từng nhóm.
/// Nhóm nào lỗi thì giữ giá cũ của nó và trả kèm cảnh báo.
pub fn refresh(path: &Path, league: &str, limiter: &Mutex<Limiter>, types: &[&str]) -> Result<(Valuables, Option<String>), String> {
    refresh_older(path, league, limiter, types, FRESH_SECS, &mut |_| {})
}

/// Giá cho một lần cài filter: poe.ninja gom giá theo giờ, nên chỉ dùng lại giá chưa tới một giờ.
pub fn refresh_hourly(path: &Path, league: &str, limiter: &Mutex<Limiter>) -> Result<(Valuables, Option<String>), String> {
    refresh_older(path, league, limiter, &all_types(), 3600, &mut |_| {})
}

/// Nhóm chưa có hoặc đã cũ từ `max_age` giây.
fn older<'a>(have: &Valuables, types: &[&'a str], now: u64, max_age: u64) -> Vec<&'a str> {
    types.iter().copied().filter(|ty| have.parts.get(*ty).is_none_or(|p| now.saturating_sub(p.at) >= max_age)).collect()
}

/// Một bước của lượt lấy giá: đã xong `done` trên `total` nhóm; `got` là phản hồi vừa nhận.
struct Step<'a> {
    done: usize,
    total: usize,
    league: &'a str,
    got: Option<(&'a str, &'a Value)>,
}

fn refresh_older(path: &Path, league: &str, limiter: &Mutex<Limiter>, types: &[&str], max_age: u64, on: &mut dyn FnMut(Step)) -> Result<(Valuables, Option<String>), String> {
    /// Cài filter (lâu) và xem giá một unique có thể chạy cùng lúc: chỉ khoá lúc đọc-sửa-ghi.
    static SAVE: Mutex<()> = Mutex::new(());
    let agent = trade::agent()?;
    let league = trade::resolve_league(&agent, league, limiter)?;
    let read = || load(path).filter(|v| v.league == league).unwrap_or_else(|| Valuables { league: league.clone(), version: VERSION, ..Default::default() });
    let mut warn = None;
    let old = older(&read(), types, trade::now_secs(), max_age);
    let total = old.len();
    on(Step { done: 0, total, league: &league, got: None });
    for (i, &ty) in old.iter().enumerate() {
        let unique = UNIQUE_TYPES.contains(&ty);
        let res = if unique { ninja::fetch_items_blocking(&agent, &league, ty) } else { ninja::fetch_overview_blocking(&agent, &league, ty) };
        let v = match res {
            Ok(v) => v,
            Err(e) => {
                let busy = matches!(e, NinjaErr::Busy(_));
                warn = Some(format!("{ty}: {e}"));
                if busy {
                    break;
                }
                continue;
            }
        };
        let mut part = Part { at: trade::now_secs(), ..Default::default() };
        if unique {
            part.uniques = parse_uniques(&v);
        } else {
            part.stacks = ninja::parse_overview(&v).prices.into_iter().map(|p| (p.name, p.exalted)).collect();
        }
        let _one = SAVE.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = read();
        all.parts.insert(ty.to_owned(), part);
        crate::config::write_atomic(path, serde_json::to_string(&all).map_err(|e| e.to_string())?)?;
        on(Step { done: i + 1, total, league: &league, got: Some((ty, &v)) });
    }
    let all = read();
    if !types.iter().any(|t| all.parts.get(*t).is_some_and(|p| !p.uniques.is_empty() || !p.stacks.is_empty())) {
        return Err(warn.unwrap_or_else(|| "poe.ninja chưa có giá cho league này".into()));
    }
    Ok((all, warn))
}

// ---------- nút "lấy giá mới" ----------

#[derive(Debug, Clone, Copy, Serialize)]
struct Progress {
    done: usize,
    total: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Refreshed {
    /// Số nhóm vừa lấy; 0 = mọi giá đều mới lấy xong.
    pub fetched: usize,
    pub warning: Option<String>,
}

/// Lấy lại mọi giá poe.ninja, cho cả bảng này lẫn bảng giá kho. Phát `prices-progress` theo từng nhóm, `rates-changed` khi có giá mới.
pub fn refresh_all(app: &AppHandle) -> Result<Refreshed, String> {
    /// Nút trên thanh tiêu đề và "Cập nhật tất cả" không chạy chồng nhau.
    static BUSY: Mutex<()> = Mutex::new(());
    let Ok(_one) = BUSY.try_lock() else { return Err("Đang lấy giá rồi, chờ xong đã.".into()) };
    let (league, limiter) = {
        let st = app.state::<AppState>();
        let c = st.config.lock().unwrap();
        (c.market_league.clone().unwrap_or_default(), st.trade_limiter.clone())
    };
    let (path, rates) = (crate::itemfilter::values_path(app)?, crate::prices_path(app)?);
    let mut fetched = 0;
    let res = refresh_older(&path, &league, &limiter, &all_types(), MANUAL_SECS, &mut |s| {
        if let Some((ty, v)) = s.got {
            fetched += 1;
            if !UNIQUE_TYPES.contains(&ty) {
                if let Err(e) = crate::prices::store_overview(&rates, s.league, ty, v) {
                    crate::log_line(app, &format!("ghi giá {ty} lỗi: {e}"));
                }
            }
            if ty == "Currency" {
                let _ = app.emit("rates-changed", ());
            }
        }
        let _ = app.emit("prices-progress", Progress { done: s.done, total: s.total });
    });
    let _ = app.emit("prices-progress", Progress { done: 0, total: 0 }); // xong, cả khi lỗi
    if fetched > 0 {
        let _ = app.emit("rates-changed", ());
    }
    res.map(|(_, warning)| Refreshed { fetched, warning })
}

#[tauri::command]
pub async fn prices_refresh(app: AppHandle) -> Result<Refreshed, String> {
    tauri::async_runtime::spawn_blocking(move || refresh_all(&app)).await.map_err(|e| e.to_string())?
}

// ---------- bảng giá currency ----------

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct StackPrice {
    /// Nhóm poe.ninja, vd "Essences".
    pub group: &'static str,
    pub name: String,
    pub ex: f64,
    /// Phần trăm đổi trong 7 ngày.
    pub change7: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct PriceList {
    pub items: Vec<StackPrice>,
    /// Giây Unix của nhóm cũ nhất; None = chưa có giá.
    pub at: Option<u64>,
}

fn price_list_of(v: &Valuables, change7: impl Fn(&str) -> Option<f64>) -> PriceList {
    let parts = || STACK_TYPES.into_iter().filter_map(|t| Some((t, v.parts.get(t).filter(|p| !p.stacks.is_empty())?)));
    let items = parts()
        .flat_map(|(group, p)| p.stacks.iter().map(move |(name, ex)| (group, name, *ex)))
        .map(|(group, name, ex)| StackPrice { group, name: name.clone(), ex, change7: change7(name) })
        .collect();
    PriceList { items, at: parts().map(|(_, p)| p.at).min() }
}

/// Mọi giá xếp chồng của poe.ninja đã lưu. Không gọi mạng: nút lấy giá là `prices_refresh`.
#[tauri::command]
pub async fn price_list(app: AppHandle, state: State<'_, AppState>) -> Result<PriceList, String> {
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let (path, rates) = (crate::itemfilter::values_path(&app)?, crate::prices_path(&app)?);
    tauri::async_runtime::spawn_blocking(move || {
        let known = trade::known_league(&league);
        let Some(v) = load(&path).filter(|v| known.as_ref().is_none_or(|l| *l == v.league)) else { return Ok(PriceList::default()) };
        let rates = crate::prices::load_cache(&rates).rates;
        Ok(price_list_of(&v, |name| rates.get(crate::prices::price_id(name)?)?.change7))
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---------- giá một unique ----------

/// Nhóm poe.ninja của một Item Class.
fn unique_type(item_class: &str) -> Option<&'static str> {
    let c = item_class.to_ascii_lowercase();
    Some(match c.as_str() {
        "rings" | "amulets" | "belts" => "UniqueAccessories",
        "jewels" => "UniqueJewels",
        "charms" => "UniqueCharms",
        "tablet" | "tablets" => "UniqueTablets",
        "relics" => "UniqueSanctumRelics",
        "helmets" | "body armours" | "gloves" | "boots" | "foci" | "quivers" | "bucklers" | "targes" => "UniqueArmours",
        _ if c.ends_with("shields") => "UniqueArmours",
        _ if c.ends_with("flasks") => "UniqueFlasks",
        _ if item_text::slots_for(&item_text::ParsedItem { item_class: item_class.into(), ..Default::default() }) == ["Weapon 1"] => "UniqueWeapons",
        _ => return None,
    })
}

/// Các giá khớp món: đúng tên (ưu tiên đúng base); chưa nhận dạng thì mọi unique trên base đó. Đắt trước.
fn unique_matches(v: &Valuables, ty: &str, name: Option<&str>, base: &str) -> Vec<UniquePrice> {
    let list = v.parts.get(ty).map(|p| p.uniques.as_slice()).unwrap_or_default();
    let mut l: Vec<UniquePrice> = match name {
        Some(n) => {
            let all: Vec<_> = list.iter().filter(|u| u.name == n).cloned().collect();
            let same: Vec<_> = all.iter().filter(|u| u.base == base).cloned().collect();
            if same.is_empty() { all } else { same }
        }
        None => list.iter().filter(|u| u.base == base).cloned().collect(),
    };
    l.sort_by(|a, b| b.ex.total_cmp(&a.ex));
    l
}

#[derive(Debug, Clone, Serialize)]
pub struct UniqueQuote {
    pub matches: Vec<UniquePrice>,
    /// Lúc lấy giá (giây Unix).
    pub at: u64,
    /// 1 Divine bằng mấy Exalted, để giao diện quy đổi giá lớn.
    pub divine: Option<f64>,
}

/// Giá unique từ poe.ninja: đọc cache; quá 12 giờ thì đúng 1 lượt lấy nhóm của món. Không đụng tới chợ GGG.
#[tauri::command]
pub async fn unique_price(name: Option<String>, base: String, item_class: String, app: AppHandle, state: State<'_, AppState>) -> Result<Option<UniqueQuote>, String> {
    let Some(ty) = unique_type(&item_class) else { return Ok(None) };
    let league = state.config.lock().unwrap().market_league.clone().unwrap_or_default();
    let limiter = state.trade_limiter.clone();
    let path = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join(crate::itemfilter::VALUES_FILE);
    crate::prices::ensure_rates(&app);
    let rates = crate::prices_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let (v, _) = refresh(&path, &league, &limiter, &[ty])?;
        let matches = unique_matches(&v, ty, name.as_deref(), &base);
        Ok((!matches.is_empty()).then(|| UniqueQuote { matches, at: v.parts.get(ty).map_or(0, |p| p.at), divine: crate::prices::load_cache(&rates).rates.get("divine").map(|r| r.exalted) }))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Unique từ `min` Ex trên một base, đắt trước (gợi ý Orb of Chance).
pub fn chance_uniques(v: &Valuables, base: &str, min: f64) -> Vec<(String, f64)> {
    let mut l: Vec<(String, f64)> =
        v.uniques().filter(|u| u.base == base && u.ex >= min && u.listings >= MIN_LISTINGS).map(|u| (u.name.clone(), u.ex)).collect();
    l.sort_by(|a, b| b.1.total_cmp(&a.1));
    l.truncate(3);
    l
}

// ---------- base trắng ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BaseValue {
    pub base: String,
    pub ilvl: u32,
    /// Giá ước từ các tin rẻ nhất; None = chưa đo (`at` rỗng) hoặc không có tin.
    pub ex: Option<f64>,
    /// Số tin trên chợ lúc đo.
    pub total: u64,
    /// Ngày đo, `YYYY-MM-DD`.
    pub at: String,
}

fn seed() -> &'static Vec<BaseValue> {
    static SEED: OnceLock<Vec<BaseValue>> = OnceLock::new();
    SEED.get_or_init(|| serde_json::from_str(include_str!("../data/base-values.json")).unwrap_or_default())
}

fn my_values(path: &Path) -> Vec<BaseValue> {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Bảng đo sẵn, đè bằng số người dùng tự đo lại (theo base + ilvl). Đắt nhất trước.
pub fn base_values(path: &Path) -> Vec<BaseValue> {
    let mine = my_values(path);
    let mut out: Vec<BaseValue> = seed().iter().filter(|s| !mine.iter().any(|m| m.base == s.base && m.ilvl == s.ilvl)).cloned().collect();
    out.extend(mine);
    out.sort_by(|a, b| b.ex.unwrap_or(0.0).total_cmp(&a.ex.unwrap_or(0.0)).then_with(|| a.base.cmp(&b.base)));
    out
}

/// Đúng 1 search + ≤1 fetch: base trắng, không Corrupted, mua ngay, từ ilvl này.
pub fn measure(base: &str, ilvl: u32, league: String, rates: &BTreeMap<String, f64>, limiter: &Mutex<Limiter>, path: &Path) -> Result<BaseValue, String> {
    if !is_gear(base) {
        return Err(format!("'{base}' không phải base trang bị"));
    }
    let draft = QueryDraft {
        type_line: Some(base.to_owned()),
        use_type: true,
        rarity: Some("normal".into()),
        ilvl: MiscFilter { on: ilvl > 0, min: Some(ilvl as f64), max: None },
        corrupted: Some(false),
        status: "securable".into(),
        ..Default::default()
    };
    let r = trade::search_blocking(draft, Mode::BaseOnly, league, limiter, true)?;
    let ex: Vec<f64> = r
        .listings
        .iter()
        .filter_map(|l| if l.currency == "exalted" { Some(l.amount) } else { rates.get(&l.currency).map(|x| x * l.amount) })
        .collect();
    if ex.len() < r.listings.len().div_ceil(2) {
        return Err("Chưa có tỉ giá để quy đổi các tin này. Cài filter hoặc cập nhật giá ở trang Kho trước.".into());
    }
    let v = BaseValue {
        base: base.to_owned(),
        ilvl,
        ex: estimate(&ex),
        total: r.total,
        at: crate::config::now_rfc3339().chars().take(10).collect(),
    };
    let mut mine = my_values(path);
    mine.retain(|m| m.base != v.base || m.ilvl != v.ilvl);
    mine.push(v.clone());
    crate::config::write_atomic(path, serde_json::to_string_pretty(&mine).map_err(|e| e.to_string())?)?;
    Ok(v)
}

// ---------- ghép danh sách ----------

/// Mọi thứ đáng hiện từ `min_ex` (base trắng: `base_min_ex`) trở lên theo các mục đang bật.
pub fn valued(p: &FilterExtra, vals: Option<&Valuables>, bases: &[BaseValue], build: &[String]) -> Vec<Valued> {
    let min = p.min_ex;
    let mut out = Vec::new();
    if let Some(v) = vals.filter(|_| p.unique) {
        let mut by: BTreeMap<&str, Vec<&UniquePrice>> = BTreeMap::new();
        for u in v.uniques() {
            by.entry(&u.base).or_default().push(u);
        }
        for (base, mut l) in by {
            l.sort_by(|a, b| b.ex.total_cmp(&a.ex));
            let good: Vec<&&UniquePrice> = l.iter().filter(|u| u.ex >= min).collect();
            // Giá có đủ tin thì tin; chỉ có vài tin thì vẫn hiện (thà nhặt nhầm) nhưng không dùng kiểu nổi nhất.
            let sure = good.iter().find(|u| u.listings >= MIN_LISTINGS);
            let Some(best) = sure.or(good.first()) else { continue };
            let mut seen = HashSet::new();
            let names: Vec<&str> = good.iter().map(|u| u.name.as_str()).filter(|n| seen.insert(*n)).take(3).collect();
            out.push(Valued {
                kind: Kind::Unique,
                base: base.to_owned(),
                label: names.join(", "),
                ex: Some(best.ex),
                ilvl: 0,
                mixed: sure.is_none() || l.iter().any(|u| u.ex < min),
            });
        }
    }
    if let Some(v) = vals.filter(|_| p.currency) {
        let low_gem = |n: &str| gem_level(n).is_some_and(|(b, lv)| b == SKILL_GEM && lv < p.skill_gem_min);
        out.extend(v.stacks().filter(|(n, ex)| *ex >= min && !low_gem(n)).map(|(n, ex)| Valued {
            kind: Kind::Currency,
            base: n.clone(),
            label: n.clone(),
            ex: Some(*ex),
            ilvl: 0,
            mixed: false,
        }));
    }
    if p.base {
        out.extend(bases.iter().filter(|b| b.ex.is_some_and(|x| x >= p.base_min_ex)).map(|b| Valued {
            kind: Kind::Base,
            base: b.base.clone(),
            label: b.base.clone(),
            ex: b.ex,
            ilvl: b.ilvl,
            mixed: false,
        }));
    }
    let keep = |base: &str, ilvl: u32| Valued { kind: Kind::Keep, base: base.to_owned(), label: base.to_owned(), ex: None, ilvl, mixed: false };
    if p.build_bases {
        out.extend(build.iter().filter(|b| is_gear(b)).map(|b| keep(b, BUILD_ILVL)));
    }
    out.extend(p.keep.iter().map(|KeepBase { base, ilvl }| keep(base, *ilvl)));
    out
}

/// Base của đồ trong build (PoB XML). Tên unique không tính.
pub fn build_bases(xml: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut lines = xml.lines().map(str::trim);
    while let Some(l) = lines.next() {
        let Some(r) = l.strip_prefix("Rarity: ") else { continue };
        let name = lines.next().unwrap_or("");
        let base = match r {
            "RARE" => lines.next().and_then(base_in),
            "MAGIC" | "NORMAL" => base_in(name),
            _ => None,
        };
        if let Some(b) = base.filter(|b| !out.iter().any(|x| x == b)) {
            out.push(b.to_owned());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn extra() -> FilterExtra {
        FilterExtra { build_bases: true, ..Default::default() }
    }

    #[test]
    fn price_list_keeps_group_order_and_oldest_time() {
        let mut v = Valuables::default();
        let part = |at, l: &[(&str, f64)]| Part { at, stacks: l.iter().map(|(n, x)| ((*n).to_owned(), *x)).collect(), ..Default::default() };
        v.parts.insert("Runes".into(), part(50, &[("Iron Rune", 18.0)]));
        v.parts.insert("Currency".into(), part(90, &[("Divine Orb", 300.0)]));
        v.parts.insert("Idols".into(), part(1, &[]));
        v.parts.insert("UniqueWeapons".into(), Part { at: 2, ..Default::default() });
        let l = price_list_of(&v, |n| (n == "Iron Rune").then_some(12.0));
        assert_eq!(l.items.iter().map(|i| (i.group, i.name.as_str(), i.change7)).collect::<Vec<_>>(), [("Currency", "Divine Orb", None), ("Runes", "Iron Rune", Some(12.0))]);
        assert_eq!(l.at, Some(50), "nhóm trống và unique không tính");
        // Món có trên trang chợ lẫn món chỉ poe.ninja có đều phải tra ra id.
        for n in ["Iron Rune", "Divine Orb", "Uncut Skill Gem (Level 19)", "Uul-Netol's Embrace"] {
            assert!(crate::prices::price_id(n).is_some(), "{n}");
        }
        assert_eq!(price_list_of(&Valuables::default(), |_| None), PriceList::default());
    }

    #[test]
    fn uniques_group_by_base() {
        let v = json!({"core":{"primary":"divine","rates":{"exalted":300.0}},"lines":[
            {"name":"Headhunter","baseType":"Heavy Belt","primaryValue":350,"listingCount":238},
            {"name":"Cheap","baseType":"Heavy Belt","primaryValue":0.001,"listingCount":900},
            {"name":"Troll","baseType":"Wide Belt","primaryValue":1687,"listingCount":4},
            {"name":"Solo","baseType":"Silver Charm","primaryValue":50,"listingCount":40,"corrupted":true},
            {"name":"Voices","baseType":"Sapphire","primaryValue":5,"listingCount":40,"corrupted":true},
            {"name":"Solo","baseType":"Silver Charm","primaryValue":4,"listingCount":40}]});
        let part = Part { at: 1, uniques: parse_uniques(&v), stacks: vec![("Divine Orb".into(), 300.0), ("Scrap".into(), 0.1), ("Uncut Skill Gem (Level 7)".into(), 11.0), ("Uncut Skill Gem (Level 19)".into(), 6.0)] };
        let vals = Valuables { league: "L".into(), parts: [("UniqueAccessories".to_owned(), part)].into(), version: VERSION };
        let names = |n: Option<&str>, b: &str| unique_matches(&vals, "UniqueAccessories", n, b).iter().map(|u| u.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(Some("Headhunter"), "Heavy Belt"), ["Headhunter"]);
        assert_eq!(names(None, "Heavy Belt"), ["Headhunter", "Cheap"]); // chưa nhận dạng
        assert!(names(Some("Nope"), "Heavy Belt").is_empty());
        assert_eq!(unique_matches(&vals, "UniqueAccessories", Some("Solo"), "Silver Charm")[0].ex, 1200.0);
        let out = valued(&extra(), Some(&vals), &[], &["Heavy Belt".into(), "Ruby".into(), "Nope".into()]);
        let got: Vec<_> = out.iter().map(|x| (x.kind, x.base.as_str(), x.mixed)).collect();
        assert_eq!(
            got,
            [(Kind::Unique, "Heavy Belt", true), (Kind::Unique, "Sapphire", false), (Kind::Unique, "Silver Charm", false), (Kind::Unique, "Wide Belt", true), (Kind::Currency, "Divine Orb", false), (Kind::Currency, "Uncut Skill Gem (Level 19)", false), (Kind::Keep, "Heavy Belt", false)]
        );
        // Base trắng có ngưỡng riêng (mặc định 10).
        let b = |base: &str, ex: f64| BaseValue { base: base.into(), ilvl: 82, ex: Some(ex), total: 1, at: "2026-12-25".into() };
        let whites = valued(&extra(), None, &[b("Vaal Greaves", 33.0), b("Gemini Bow", 8.0)], &[]);
        assert_eq!(whites.iter().map(|x| x.base.as_str()).collect::<Vec<_>>(), ["Vaal Greaves"]);
        // Không có giá: vẫn còn base của build và base tự chọn.
        assert_eq!(valued(&extra(), None, &[], &["Heavy Belt".into()]).len(), 1);
    }

    /// Bấm "lấy giá mới" sau một giờ phải lấy thật, không im lặng bỏ qua tới 12 giờ.
    #[test]
    fn manual_refresh_ignores_the_long_cache() {
        let part = |at| Part { at, ..Default::default() };
        let have = Valuables { parts: [("Runes".to_owned(), part(10_000)), ("Idols".to_owned(), part(13_500))].into(), ..Default::default() };
        let types = ["Runes", "Idols", "Abyss"];
        assert_eq!(older(&have, &types, 13_600, FRESH_SECS), ["Abyss"]);
        assert_eq!(older(&have, &types, 13_600, MANUAL_SECS), ["Runes", "Abyss"]);
    }

    #[test]
    fn old_unique_prices_are_fetched_again() {
        let p = std::env::temp_dir().join(format!("vpoe2-valuables-{}.json", std::process::id()));
        let old = r#"{"league":"L","parts":{"UniqueJewels":{"at":99,"uniques":[{"name":"A","base":"Ruby","ex":1.0,"listings":9}]},"Runes":{"at":99,"stacks":[["R",1.0]]}}}"#;
        std::fs::write(&p, old).unwrap();
        let v = load(&p).unwrap();
        assert_eq!((v.parts["UniqueJewels"].at, v.parts["UniqueJewels"].uniques.len(), v.parts["Runes"].at), (0, 1, 99));
        std::fs::write(&p, serde_json::to_string(&Valuables { parts: [("X".to_owned(), Part { at: 5, uniques: v.uniques().cloned().collect(), ..Default::default() })].into(), ..v }).unwrap()).unwrap();
        assert_eq!(load(&p).unwrap().parts["X"].at, 5);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn unique_types_by_class() {
        for (c, t) in [
            ("Belts", Some("UniqueAccessories")), ("Tower Shields", Some("UniqueArmours")), ("Two Hand Swords", Some("UniqueWeapons")),
            ("Life Flasks", Some("UniqueFlasks")), ("Jewels", Some("UniqueJewels")), ("Waystones", None),
        ] {
            assert_eq!(unique_type(c), t, "{c}");
        }
    }

    #[test]
    fn bases_from_pob_xml() {
        let xml = "<Item id=\"1\">\n\t\t\tRarity: RARE\nBrood Lea\nHeavy Belt\n</Item><Item>\nRarity: MAGIC\nGleaming Pearl Ring of the Tempest\n</Item>\nRarity: UNIQUE\nHeadhunter\nHeavy Belt\n";
        assert_eq!(build_bases(xml), ["Heavy Belt", "Pearl Ring"]);
    }

    #[test]
    fn seed_is_valid() {
        assert!(!seed().is_empty());
        for b in seed() {
            assert!(is_gear(&b.base) || crate::itemdb::group_of(&b.base).is_some(), "{}", b.base);
            assert!((b.at.len() == 10) != (b.at.is_empty() && b.ex.is_none()) && b.ilvl <= 100);
        }
    }

    /// Đo giá thật vài base: `BASES="Warlord Cuirass|81;..."`, 1 lượt tìm mỗi base, giãn 15 giây.
    #[test]
    #[ignore]
    fn live_measure() {
        let dir = std::env::temp_dir().join(format!("vpoe2-measure-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (limiter, league) = (Mutex::default(), "Conquerors of Wraeclast");
        let rates = crate::prices::fresh_rates(&dir.join("prices.json"), league, &limiter).unwrap();
        for (i, b) in std::env::var("BASES").unwrap().split(';').enumerate() {
            if i > 0 {
                std::thread::sleep(std::time::Duration::from_secs(15));
            }
            let (base, ilvl) = b.split_once('|').unwrap();
            println!("{:?}", measure(base, ilvl.parse().unwrap(), league.into(), &rates, &limiter, &dir.join("b.json")));
        }
    }

    /// Lấy giá thật (~45 giây) rồi chèn vào các filter trong `FILTER_DIR`, ghi ra `<n>.out.filter` để kiểm bằng công cụ khác.
    #[test]
    #[ignore]
    fn live() {
        let dir = std::path::PathBuf::from(std::env::var("FILTER_DIR").unwrap());
        let vals = refresh(&dir.join("valuables.json"), "Conquerors of Wraeclast", &Mutex::default(), &all_types()).unwrap().0;
        eprintln!("unique {} · xếp chồng {}", vals.uniques().count(), vals.stacks().count());
        let xml = crate::plan::pob_xml(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../builds/maa_eviscerate_lv65")).unwrap();
        let build = build_bases(&xml);
        eprintln!("base của build: {build:?}");
        let items = valued(&extra(), Some(&vals), &base_values(Path::new("khong-co")), &build);
        for n in ["0", "2", "3", "4", "5", "6", "m4", "c2"] {
            let src = std::fs::read_to_string(dir.join(format!("{n}.filter"))).unwrap();
            let (out, r) = crate::filterextra::inject(&src, &items, &(&extra()).into());
            eprintln!("{n}: {} món, ẩn {}, mờ {}, bỏ {} tên, tier cao {}", items.len(), r.hidden.len(), r.raised.len(), r.skipped.len(), r.high_tier);
            std::fs::write(dir.join(format!("{n}.out.filter")), out).unwrap();
        }
    }
}
