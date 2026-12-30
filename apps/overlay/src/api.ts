import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { isEn, trMsg, trRust, type Lang } from "./i18n";
import { gate, parseGate } from "./gate";
import type { CmpRow } from "./itemCompare";
import { plainError } from "./plainError";

/** Mọi lệnh đi qua đây: lỗi backend nhận ra được thì ném câu dễ hiểu, bản gốc ghi console. */
async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return trRust(await tauriInvoke<T>(cmd, args));
  } catch (e) {
    const plain = isEn() ? trMsg(plainError(e)) : plainError(e);
    if (plain === String(e)) throw e;
    const g = parseGate(e);
    if (g) gate.value = { ...g, message: plain };
    console.error(e);
    throw plain;
  }
}

export interface UpdateStep {
  id: "app" | "pob2" | "data" | "prices" | "filter";
  state: "run" | "ok" | "done" | "new" | "wait" | "skip" | "error";
  note: string;
}
export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}
export interface Config {
  lang: Lang;
  version: number;
  disclosureAcceptedAt: string | null;
  buildDir: string | null;
  /** id lệnh (spec 26 §2) → phím; "" = không gán. */
  hotkeys: Record<string, string>;
  panels: Record<string, PanelCfg>;
  autoHidePanels: boolean;
  hotkeysOnlyInGame: boolean;
  opacity: number;
  showOnStart: boolean;
  buildsRoot: string | null;
  alwaysOnTop: boolean;
  clientLogPath?: string | null;
  zoom: number;
  advancedCopy: boolean;
  closeItemOnBlur: boolean;
  /** Alt+E mở mà không lấy tiêu điểm của game. */
  itemKeepsFocus: boolean;
  /** Nút X của cửa sổ chính chỉ thu app xuống khay hệ thống. */
  closeToTray: boolean;
  autoFollow: boolean;
  guideAutoShow: boolean;
  setupDone: boolean;
  marketLeague?: string | null;
  filterStrictness?: number;
  filterStyle?: string;
  filterAutoUpdate?: boolean;
  /** Tự chặt dần (spec 36 §6): mức của Campaign, map tier 1–10, map tier 11+. null = một mức. */
  filterStages?: [number, number, number] | null;
  filterInstalledTag?: string | null;
  filterExtra: FilterExtra;
  windows: { main: Rect | null };
  chatEnabled: boolean;
  tradeAutoOpen: boolean;
  tradeMessages: TradeMessages;
  tradeAutoLang: boolean;
  /** Kêu một tiếng khi có khách mới; âm lượng 0–100. */
  tradeSound: boolean;
  tradeVolume: number;
}
export interface TradeMessages {
  wait: string;
  thanks: string;
  sold: string;
  ask: string;
}
export type TradePrefs = Pick<Config, "chatEnabled" | "tradeMessages" | "tradeAutoLang" | "tradeSound" | "tradeVolume">;
export interface PanelCfg {
  open: boolean;
  pinned: boolean;
  clickThrough: boolean;
  textMode: boolean;
  rect: Rect | null;
}
export type PanelId = "bar" | "quest" | "skills" | "endgame" | "atlas" | "trade" | "search" | "shop";
export interface PanelView {
  id: PanelId;
  title: string;
  hotkey: string | null;
  open: boolean;
  visible: boolean;
  pinned: boolean;
  clickThrough: boolean;
  textMode: boolean;
}
export type PanelPatch = Partial<Pick<PanelView, "pinned" | "clickThrough" | "textMode">>;
export interface HotkeyAction {
  id: string;
  label: string;
  group: string;
  default: string;
  alwaysOn: boolean;
  key: string;
  error: string | null;
}
export interface FilterStatus {
  latestTag: string | null;
  publishedAt: string | null;
  installedTag: string | null;
  dir: string;
  dirExists: boolean;
  installedFile: string | null;
  /** File đã cài đúng với lựa chọn hiện tại. */
  applied: boolean;
  /** Filter đang chọn trong game; null = chưa đọc được. */
  inGame: string | null;
  /** Lần cài gần nhất app đã thêm gì; null = filter gốc hoặc chưa cài. */
  extra: FilterReport | null;
}
export interface FilterExtra {
  on: boolean;
  minEx: number;
  baseMinEx: number;
  /** 0 = giữ như filter gốc. */
  skillGemMin: number;
  unique: boolean;
  currency: boolean;
  base: boolean;
  highTier: boolean;
  buildBases: boolean;
  keep: { base: string; ilvl: number }[];
}
export interface FilterValued {
  kind: "unique" | "currency" | "base" | "keep";
  base: string;
  label: string;
  ex: number | null;
  ilvl: number;
  mixed: boolean;
}
export interface FilterReport {
  at: number;
  tag: string;
  minEx: number;
  hidden: FilterValued[];
  raised: FilterValued[];
  skipped: string[];
  highTier: boolean;
  whiteOnly?: boolean;
  priceError: string | null;
}
/** Lợi ích đo bằng PoB2 trên build đang chơi, %. */
export interface CraftGain { dps: number; ehp: number }
export interface CraftWant { family: string; prefix: boolean; text: string; bestTier: number; targetTier: number; targetText: string; gain: CraftGain; chance: number | null }
/** Đánh giá phôi Normal/Magic (spec 31). */
export interface CraftBase {
  base: string;
  ilvl: number;
  openPrefixes: number;
  openSuffixes: number;
  have: { text: string; prefix: boolean; family: string; tier: number | null; gain: CraftGain | null; keep: boolean }[];
  want: CraftWant[];
  weights: string | null;
  slot: string | null;
  measureError: string | null;
  locked: number;
  buildBase: boolean;
  whiteEx: number | null;
  chance: [string, number][];
  verdict: "keep" | "sell" | "skip";
  label: string;
  reasons: string[];
}
export interface UniqueQuote { matches: { name: string; base: string; ex: number; listings: number }[]; at: number; divine: number | null }
/** Giá một base trắng đo trên chợ. */
export interface BaseValue {
  base: string;
  ilvl: number;
  ex: number | null;
  total: number;
  at: string;
}
export interface BuildSummary {
  dir: string;
  name: string;
  class: string | null;
  ascendancy: string | null;
  mainSkill: string | null;
}
export interface UiPrefs {
  opacity: number;
  showOnStart: boolean;
  alwaysOnTop: boolean;
  zoom: number;
  advancedCopy: boolean;
  closeItemOnBlur: boolean;
  itemKeepsFocus: boolean;
  /** Nút X của cửa sổ chính chỉ thu app xuống khay hệ thống. */
  closeToTray: boolean;
  autoFollow: boolean;
  guideAutoShow: boolean;
  autoHidePanels: boolean;
  hotkeysOnlyInGame: boolean;
  marketLeague?: string | null;
}
export function prefsOf(c: Config): UiPrefs {
  return {
    opacity: c.opacity,
    showOnStart: c.showOnStart,
    alwaysOnTop: c.alwaysOnTop,
    zoom: c.zoom,
    advancedCopy: c.advancedCopy,
    closeItemOnBlur: c.closeItemOnBlur,
    itemKeepsFocus: c.itemKeepsFocus,
    closeToTray: c.closeToTray,
    autoFollow: c.autoFollow,
    guideAutoShow: c.guideAutoShow,
    autoHidePanels: c.autoHidePanels,
    hotkeysOnlyInGame: c.hotkeysOnlyInGame,
    marketLeague: c.marketLeague ?? null,
  };
}
/** `worn`: null = đã nạp cả nhân vật thật; có = nền là build mẫu, chỉ các ô này là đồ thật. */
/** Bản xem trước build đọc từ link poe.ninja hoặc mã PoB2 (newbuild.rs). */
export interface NewBuild {
  class: string | null;
  ascendancy: string | null;
  level: number | null;
  skills: { group: number; name: string; supports: number }[];
  mainGroup: number;
  dps: number;
  ehp: number;
  /** Gem PoB2 không đọc được. */
  missing: string[];
  redText: boolean;
}
export interface GearStatus { at: number; worn: string[] | null }
export interface WearSlot { slot: string; item: string | null }
/** Ô này đổi sang món Rare mẫu thì tăng bao nhiêu % (pob2). */
export interface Room { slot: string; item: string; unique: boolean; dps: number; ehp: number; mods: string[] }
export interface AppState {
  config: Config;
  paused: boolean;
  disclosureNeeded: boolean;
  hotkeyErrors: string[];
}
export interface Resists {
  fire: number | null;
  cold: number | null;
  lightning: number | null;
  chaos: number | null;
}
export interface Measured {
  engine: string | null;
  level: number | null;
  dps: number | null;
  ehp: number | null;
  resists: Resists;
  spiritFree: number | null;
  redText: string[];
  life: number | null;
  energyShield: number | null;
}
export interface Stage {
  id: string;
  levelFrom: number | null;
  levelTo: number | null;
  zoneHint: string | null;
  mainSkill: string | null;
  gems: string[][];
  gear: string[];
  tips: string[];
  simulated: boolean;
}
export interface RegexLine {
  label: string;
  pattern: string;
}
export interface BuildView {
  name: string;
  class: string | null;
  ascendancy: string | null;
  mainSkill: string | null;
  league: string | null;
  patch: string | null;
  measured: Measured;
  stages: Stage[];
  regexLines: RegexLine[];
  vendorRegex: string | null;
  pobCode: string | null;
  /** Các cây passive (<Spec>) trong PoB XML của build. */
  trees: TreeSpec[];
  /** Nhóm kỹ năng + gem (PoB XML, hoặc dựng từ plan khi thiếu file). */
  skills: SkillGroup[];
  /** Đồ của build mẫu (PoB XML), theo ô. */
  gear: GearItem[];
}

export interface GearMod { kind: "rune" | "enchant" | "implicit" | "fractured" | "desecrated" | "crafted" | "explicit"; text: string }
/** Một món đọc từ PoB XML. */
export interface GearItem {
  slot: string;
  /** Node của ổ jewel trên cây. */
  node: number | null;
  rarity: "Normal" | "Magic" | "Rare" | "Unique";
  /** Magic, Normal: cả dòng tên, base nằm trong đó và `base` là null. */
  name: string;
  base: string | null;
  itemLevel: number | null;
  quality: number | null;
  reqLevel: number | null;
  sockets: number;
  runes: string[];
  props: [string, string][];
  mods: GearMod[];
  corrupted: boolean;
}
/** Thay riêng món mục tiêu vào một ô: DPS và EHP đổi bao nhiêu %, do pob2 đo. */
export interface SlotGain {
  dps: number;
  ehp: number;
  warnings: string[];
}
/** Nhân vật đang chơi (spec 35). */
export interface CharacterView {
  at: number;
  /** lúc nạp cây; `at` đổi mỗi lần thay một món */
  loadedAt: number;
  /** Có = mới biết đồ ở các ô này; cây và gem chưa biết. */
  worn: string[] | null;
  level: number | null;
  class: string | null;
  ascendancy: string | null;
  gear: GearItem[];
  skills: SkillGroup[];
  tree: TreeSpec | null;
  hasLink: boolean;
}

export interface GemRef {
  name: string;
  gemId: string | null;
  level: number | null;
  quality: number | null;
  enabled: boolean;
}

export interface SkillGroup {
  label: string | null;
  enabled: boolean;
  /** Nhóm đang chọn làm skill chính trong PoB. */
  main?: boolean;
  gems: GemRef[];
}
/** Mốc build theo level (builds/<build>/milestones). */
export interface Milestone {
  level: number;
  classId: number | null;
  ascendancyId: string | null;
  nodes: number[];
  gems: { skill: string; supports: string[] }[];
}

/** Thứ tự passive từng level do pob2 tính (builds/<build>/levels.json, spec 24 G). */
export interface LevelNode { id: number; name: string; dpsPct: number | null; ehpPct: number | null }
export interface LevelEntry { level: number; points: number; add: LevelNode[]; dps: number | null; ehp: number | null }
export interface LevelsFile { buildHash: string; source: string; pointsSource: string; complete: boolean; levels: LevelEntry[] }
export interface LevelsProgress { level: number; last: number; done: boolean; error: string | null }

export interface TreeSpec {
  title: string | null;
  treeVersion: string | null;
  classId: number | null;
  ascendClassId: number | null;
  /** vd "Duelist2" = ascendancyId trong public/tree/tree.json */
  ascendancyId: string | null;
  nodes: number[];
  /** node riêng của Weapon Set 1, 2, 3 (cũng nằm trong `nodes`) */
  weaponSets?: number[][];
}

/** Lúc mở app, webview có thể gọi trước khi backend `.manage()` xong ("state not managed") → thử lại tới ~5 s. */
async function getStateRetry(): Promise<AppState> {
  for (let i = 0; ; i++) {
    try {
      return await invoke<AppState>("get_state");
    } catch (e) {
      if (i >= 50 || !String(e).includes("not managed")) throw e;
      await new Promise((r) => setTimeout(r, 100));
    }
  }
}

export type PriceMode = "exact" | "wide" | "base";
/** Một tin so với món đang xem, đã tính sẵn từng dòng. */
export interface TipData extends Pick<PriceListing, "name" | "rarity" | "ilvl" | "corrupted" | "online" | "fee"> { cmp: CmpRow[] }
export interface TipView { seq: number; data: TipData; /** Chỗ trống bên cạnh, px cửa sổ. */ room: number }

export interface PriceListing {
  amount: number;
  currency: string;
  ilvl: number | null;
  indexed: string | null;
  name: string;
  id: string;
  /** Tên nhân vật người bán; "" khi không có. */
  seller: string;
  online: "online" | "afk" | "offline";
  /** Mua ngay (có phí Gold). */
  instant: boolean;
  fee: number | null;
  whisper: string | null;
  /** Ngôn ngữ tài khoản người bán, vd "ru_RU". */
  language?: string | null;
  corrupted: boolean;
  rarity: string | null;
  /** Hình món trên CDN của GGG. */
  icon?: string | null;
  lines: ListingLine[];
  /** DPS và phòng thủ ở Quality 20%, do chợ tính. */
  equip: [string, number][];
}
export interface ListingLine {
  kind: string;
  text: string;
  tier: string | null;
}
export interface FilterRow {
  key: string;
  text: string;
  id: string;
  option: unknown | null;
  value: number | null;
  min: number | null;
  max: number | null;
  enabled: boolean;
  tag: string;
  note: string | null;
}
export interface MiscFilter {
  on: boolean;
  min: number | null;
  max: number | null;
}
export interface QueryDraft {
  name: string | null;
  typeLine: string | null;
  useType: boolean;
  category: string | null;
  rarity: string | null;
  rows: FilterRow[];
  ilvl: MiscFilter;
  quality: MiscFilter;
  gemLevel: MiscFilter;
  corrupted: boolean | null;
  unmatched: string[];
  status: "available" | "securable" | "onlineleague" | "any";
  listed: "1hour" | "3hours" | "12hours" | "1day" | "3days" | "1week" | "2weeks" | "1month" | "2months" | null;
  priceCurrency:
    | "exalted_divine" | "exalted" | "divine" | "chaos" | "aug" | "transmute" | "regal" | "vaal" | "alch" | "annul" | "mirror" | null;
  price: MiscFilter;
  collapse: boolean;
  /** Bộ lọc ngoài stats (spec 29); id ngoài danh sách trắng của backend bị bỏ qua. */
  extra?: ExtraFilter[];
  statMode?: "and" | "count";
  statMin?: number | null;
}
export interface ExtraFilter {
  group: "equipment_filters" | "req_filters" | "map_filters" | "misc_filters";
  id: string;
  min: number | null;
  max: number | null;
  option: "true" | "false" | null;
}
// --- Spec 29: bảng Chợ ---
export interface ShopStat { id: string; text: string; type: string }
export interface ShopCurrency { id: string; text: string; image: string | null; group: string }
export interface ShopCatalog {
  /** [group, type, name?]; có name = unique. */
  items: [string, string, (string | null)?][];
  stats: ShopStat[];
  currencies: ShopCurrency[];
}
export interface Offer {
  id: string;
  seller: string;
  online: "online" | "afk" | "offline";
  language: string | null;
  indexed: string | null;
  payCurrency: string;
  payAmount: number;
  getCurrency: string;
  getAmount: number;
  stock: number;
  whisper: string | null;
  payWhisper: string | null;
  getWhisper: string | null;
}
export interface ExchangeResult {
  league: string;
  total: number;
  url: string;
  offers: Offer[];
  cached: boolean;
}
export interface CurrencyQuote {
  id: string;
  name: string;
  image: string | null;
  unitExalted: number | null;
  samples: number;
  at: string | null;
  divineExalted: number | null;
  fromCache: boolean;
  /** "ninja" | "trade"; null với Exalted. */
  source?: string | null;
  /** Rất ít người đổi: giá dễ lệch. */
  thin: boolean;
}
export interface PriceResult {
  cached: boolean;
  draft: QueryDraft;
  league: string;
  searchId: string;
  url: string;
  total: number;
  listings: PriceListing[];
  /** Id mọi tin của lượt tìm (≤100), dùng cho "Xem thêm". */
  ids: string[];
  cheapest: { amount: number; currency: string } | null;
  median: { amount: number; currency: string } | null;
  used: { text: string; id: string; min: number | null }[];
  unmatched: string[];
  mode: PriceMode;
}

// --- T5: tìm đồ nâng cấp ---
export interface WeightRow {
  id: string;
  text: string;
  weight: number;
  enabled: boolean;
}
export interface UpgradeDraft {
  slot: string;
  stat: string;
  ehpWeight: number;
  equippedItem: string | null;
  category: string | null;
  rarity: string | null;
  minWeight: number;
  weights: WeightRow[];
  extra: unknown;
  /** Tìm trong app: số mod tối thiểu trong nhóm count (0 = 2). */
  countMin?: number;
}
export interface AnointRow {
  name: string;
  nodeId: number;
  recipe: string[];
  dpsPct: number | null;
  ehpPct: number | null;
  scoreDelta: number;
  valid: boolean;
  reason: string | null;
}
export interface AnointResult {
  equipped: string;
  currentAnoint: string | null;
  stat: string;
  rows: AnointRow[];
  tried: number;
  zero: number;
  invalid: number;
}
export interface PowerNode {
  id: string;
  power: number;
  pct: number;
  allocated: boolean;
  pathDist: number | null;
}
export interface PowerResult {
  stat: "dps" | "ehp";
  base: number;
  nodes: PowerNode[];
}
export interface UpgradeListing extends PriceListing {
  valid: boolean | null;
  reason: string | null;
  scoreDelta: number | null;
  dpsPct: number | null;
  ehpPct: number | null;
  priceEx: number | null;
  ratio: number | null;
}
export interface UpgradeResult {
  cached: boolean;
  slot: string;
  stat: string;
  league: string;
  searchId: string;
  url: string;
  total: number;
  evaluated: number;
  warning: string | null;
  listings: UpgradeListing[];
}

export interface PriceRate {
  exalted: number;
  samples: number;
  at: string;
  /** "ninja" (poe.ninja) | "trade" (chợ đổi GGG). */
  source: string;
  /** % đổi giá 7 ngày (poe.ninja). */
  change7?: number | null;
}
export interface PriceViewItem {
  name: string;
  id: string | null;
  image: string | null;
  count: number;
  unitExalted: number | null;
  totalExalted: number | null;
  source: string | null;
  change7: number | null;
}
export interface PriceView {
  league: string;
  updatedAt: string | null;
  rates: Record<string, PriceRate>;
  items: PriceViewItem[];
  totalExalted: number;
  divineExalted: number | null;
  unpriced: string[];
  unknown: string[];
  /** Ghi chú sau lần cập nhật (dừng giữa chừng / còn loại chưa cập nhật). */
  note: string | null;
  queried: number;
  /** Lần lấy poe.ninja mới nhất. */
  ninjaAt: string | null;
  ninjaTypes: string[];
  ninjaLines: number;
  ninjaCalls: number;
}


// ---------- dữ liệu game ExileDB (spec 18) ----------
export interface GamedataStatus {
  patch: string | null;
  build: string | null;
  fetchedAt: string | null;
  lastCheckAt: string | null;
  autoCheck: boolean;
  datasets: { name: string; count: number }[];
  hasChanges: boolean;
  changesSeen: boolean;
  lastError: string | null;
  /** Dòng lệch giữa ExileDB và PoB2 (gem build, anoint, unique). */
  verify: string[];
  verifiedAt: string | null;
  /** Nhắc khi ExileDB có patch mới hơn cây của engine PoB2. */
  engineNote: string | null;
  pobVersion: string | null;
}
/** Anoint lệch giữa ExileDB và anoints.json (PoB2). exile/pob chỉ có khi kind = "recipe". */
export interface AnointFlag { name: string; kind: "onlyExile" | "onlyPob" | "recipe"; exile: string | null; pob: string | null }
export interface GemAt { name: string; maxLevel: number | null; cost: string | null; page: string | null }
export interface GdFieldChange { field: string; before: string; after: string }
export interface GdChanged { name: string; page: string | null; fields: GdFieldChange[] }
export interface GdSection { added: string[]; removed: string[]; changed: GdChanged[] }
export interface GdTouched { section: string; name: string; page: string | null; status: "changed" | "removed"; fields: GdFieldChange[] }
export interface GamedataChanges {
  from: { patch: string; build: string };
  to: { patch: string; build: string };
  at: string;
  sections: Record<string, GdSection>;
  verify: string[];
  touched: GdTouched[];
}

export const api = {
  gamedataStatus: () => invoke<GamedataStatus>("gamedata_status"),
  gamedataCheck: (force: boolean) => invoke<GamedataStatus>("gamedata_check", { force }),
  gamedataChanges: () => invoke<GamedataChanges | null>("gamedata_changes"),
  gamedataMarkSeen: () => invoke<void>("gamedata_mark_seen"),
  gamedataVerify: () => invoke<GamedataStatus>("gamedata_verify"),
  gamedataAnointFlags: () => invoke<AnointFlag[]>("gamedata_anoint_flags"),
  gamedataGemsAt: (names: string[], charLevel: number) => invoke<GemAt[]>("gamedata_gems_at", { names, charLevel }),
  gamedataLookup: (kind: string, name: string) => invoke<any | null>("gamedata_lookup", { kind, name }),
  gamedataSetAuto: (on: boolean) => invoke<void>("gamedata_set_auto", { on }),
  openExiledb: (url: string) => invoke<void>("open_exiledb", { url }),
  openCraftOfExile: (text: string) => invoke<void>("open_craftofexile", { text }),
  clearIconCache: () => invoke<number>("clear_icon_cache"),
  getStashPrices: () => invoke<PriceView>("get_stash_prices"),
  refreshStashPrices: () => invoke<PriceView>("refresh_stash_prices"),
  priceDraft: (text: string, mode: PriceMode) => invoke<QueryDraft>("price_draft", { text, mode }),
  priceCheck: (text: string, mode: PriceMode, draft?: QueryDraft) =>
    invoke<PriceResult>("price_check", { text, mode, draft: draft ?? null }),
  tradeLink: (draft: QueryDraft) => invoke<string>("trade_link", { draft }),
  anointRank: () => invoke<AnointResult>("anoint_rank"),
  nodePower: (stat: "dps" | "ehp") => invoke<PowerResult>("node_power", { stat }),
  upgradeSlots: () => invoke<string[]>("upgrade_slots"),
  /** Ô đã đo với đúng nhân vật và build mục tiêu này. */
  slotGains: () => invoke<Record<string, SlotGain>>("slot_gains"),
  slotGain: (slot: string) => invoke<SlotGain>("slot_gain", { slot }),
  upgradeRoom: (slot: string) => invoke<Room>("upgrade_room", { slot }),
  upgradeDraft: (slot: string) => invoke<UpgradeDraft>("upgrade_draft", { slot }),
  upgradeSearch: (draft: UpgradeDraft, budget: number | null, instant: boolean, maxLevel: number | null) =>
    invoke<UpgradeResult>("upgrade_search", { draft, budget, instant, maxLevel }),
  upgradeTradeLink: (draft: UpgradeDraft, budget: number | null, instant: boolean, maxLevel: number | null) =>
    invoke<string>("upgrade_trade_link", { draft, budget, instant, maxLevel }),
  updateAll: () => invoke<void>("update_all"),
  pob2Install: () => invoke<void>("pob2_install"),
  openAppRelease: () => invoke<void>("open_app_release"),
  pob2GateAccept: (key: string) => invoke<void>("pob2_gate_accept", { key }),
  currencyQuote: (name: string, force = false) => invoke<CurrencyQuote>("currency_quote", { name, force }),
  setLang: (lang: Lang) => invoke<void>("set_lang", { lang }),
  getState: () => getStateRetry(),
  acceptDisclosure: () => invoke<void>("accept_disclosure"),
  setBuildDir: (path: string) => invoke<BuildView>("set_build_dir", { path }),
  loadBuild: () => invoke<BuildView>("load_build"),
  characterView: () => invoke<CharacterView | null>("character_view"),
  /** Link hoặc mã PoB2; null = nạp lại link lần trước. */
  characterImport: (source: string | null) => invoke<CharacterView | null>("character_import", { source }),
  buildMilestones: () => invoke<Milestone[]>("build_milestones"),
  buildLevels: () => invoke<LevelsFile | null>("build_levels"),
  computeLevels: (treeJson: string) => invoke<void>("compute_levels", { treeJson }),
  levelsRunning: () => invoke<boolean>("levels_running"),
  hideOverlay: () => invoke<void>("hide_overlay"),
  listBuilds: (root: string) => invoke<BuildSummary[]>("list_builds", { root }),
  setUiPrefs: (prefs: UiPrefs) => invoke<void>("set_ui_prefs", { prefs }),
  openLogFolder: () => invoke<void>("open_log_folder"),
  resetDisclosure: () => invoke<void>("reset_disclosure"),
  quitApp: () => invoke<void>("quit_app"),
  checkItem: (text: string) => invoke<CheckResult>("check_item", { text }),
  buildsThatUse: (text: string) => invoke<FitResult>("builds_that_use", { text }),
  /** goal: đo build mục tiêu; không thì nhân vật đang chơi. */
  measureBuild: (goal: boolean) => invoke<StatSheet>("measure_build", { goal }),
  getCachedStats: (goal: boolean) => invoke<StatSheet | null>("get_cached_stats", { goal }),
  readClipboardOnce: () =>invoke<ClipRead>("read_clipboard_once"),
  levelSync: () => invoke<LevelSync>("level_sync"),
  findClientLogs: () => invoke<string[]>("find_client_logs"),
  setClientLogPath: (path: string) => invoke<void>("set_client_log_path", { path }),
  /** Hộp thoại mở file của Windows; null = hủy. */
  pickClientLog: () => invoke<string | null>("pick_client_log"),
  /** Đồ thật từ PoB2 (spec 19). Trả unix giây lúc nạp, null = đang so với build mẫu. */
  wearSlots: (text: string) => invoke<WearSlot[]>("wear_slots", { text }),
  wearItem: (text: string, slot: string) => invoke<GearStatus | null>("wear_item", { text, slot }),
  wearUndo: () => invoke<GearStatus | null>("wear_undo"),
  newBuildRead: (source: string) => invoke<NewBuild>("new_build_read", { source }),
  newBuildMain: (group: number) => invoke<NewBuild>("new_build_main", { group }),
  newBuildCreate: (name: string, mine: boolean) => invoke<BuildView>("new_build_create", { name, mine }),
  pobCurrentStatus: () => invoke<GearStatus | null>("pob_current_status"),
  pobImportFile: (path: string) => invoke<GearStatus | null>("pob_import_file", { path }),
  pobCurrentClear: () => invoke<GearStatus | null>("pob_current_clear"),
  pickPobXml: () => invoke<string | null>("pick_pob_xml"),
  pickFolder: () => invoke<string | null>("pick_folder"),
  filterStatus: (force: boolean) => invoke<FilterStatus>("filter_status", { force }),
  filterInstall: () => invoke<FilterStatus>("filter_install"),
  /** Món mẫu trông ra sao với file đã cài, ở area level này; null = chưa cài. */
  filterPreview: (area: number, installed: boolean) => invoke<FilterPreviewData>("filter_preview", { area, installed }),
  setFilterPrefs: (strictness: number, style: string, autoUpdate: boolean, extra: FilterExtra, stages: [number, number, number] | null) =>
    invoke<void>("set_filter_prefs", { strictness, style, autoUpdate, extra, stages }),
  /** Chạy cùng Windows (khoá Run của người dùng). */
  autostartGet: () => invoke<boolean>("autostart_get"),
  autostartSet: (on: boolean) => invoke<void>("autostart_set", { on }),
  craftBase: (text: string) => invoke<CraftBase>("craft_base", { text }),
  craftBaseRoute: (text: string, want: string[]) => invoke<FreePlan>("craft_base_route", { text, want }),
  /** Loại của món chỉ biết tên: "unique" | "rare" | "magic" | "normal" | "currency" | "gem" | null. */
  itemKinds: (names: string[]) => invoke<(string | null)[]>("item_kinds", { names }),
  filterKeep: (base: string, ilvl: number, on: boolean) => invoke<FilterExtra>("filter_keep", { base, ilvl, on }),
  /** Giá unique từ poe.ninja (giữ 12 giờ, không đụng chợ GGG). `name` null = chưa nhận dạng. */
  uniquePrice: (name: string | null, base: string, itemClass: string) => invoke<UniqueQuote | null>("unique_price", { name, base, itemClass }),
  filterBases: () => invoke<BaseValue[]>("filter_bases"),
  filterBaseMeasure: (base: string, ilvl: number) => invoke<BaseValue>("filter_base_measure", { base, ilvl }),
  getInventory: () => invoke<Inventory>("get_inventory"),
  saveInventory: (inv: Inventory) => invoke<void>("save_inventory", { inv }),
  applyCurrency: (name: string, count: number, mode: "set" | "add") =>
    invoke<Inventory>("apply_currency", { name, count, mode }),
  addItemText: (text: string, note: string) => invoke<Inventory>("add_item_text", { text, note }),
  listCrafts: () => invoke<CraftGuide[]>("list_crafts"),
  craftNext: (id: string, text: string) => invoke<any>("craft_next", { id, text }),
  // Craft tự do (spec 22 phần 2)
  craftSlots: () => invoke<FreeSlot[]>("craft_slots"),
  craftBases: (slot: string) => invoke<FreeBases>("craft_bases", { slot }),
  craftMods: (base: string, ilvl: number) => invoke<FreeMods>("craft_mods", { base, ilvl }),
  craftRead: (text: string) => invoke<BenchRead>("craft_read", { text }),
  craftLook: (text: string, base: string, ilvl: number, lever: string, omens: string[]) => invoke<BenchLook>("craft_look", { text, base, ilvl, lever, omens }),
  /** Giá đã lưu, không gọi mạng. */
  craftPrices: () => invoke<Record<string, number>>("craft_prices"),
  regexMake: (spec: RegexSpec) => invoke<RegexOut>("regex_make", { spec }),
  craftPlanFree: (spec: FreeSpec) => invoke<FreePlan>("craft_plan_free", { spec }),
  craftMethods: (spec: FreeSpec) => invoke<CraftMethod[]>("craft_methods", { spec }),
  /** Chơi thử một cách bằng pob2; vài giây tới một phút. */
  craftTry: (spec: FreeSpec, id: string, baseEx: number) => invoke<CraftTry>("craft_try", { spec, id, baseEx }),
  /** Rune và unique kèm giá đã lưu, không gọi mạng. */
  /** Mọi giá xếp chồng của poe.ninja đã lưu, không gọi mạng. */
  priceList: () => invoke<PriceList>("price_list"),
  effectCatalog: () => invoke<EffectCatalog>("effect_catalog"),
  /** Lấy lại mọi giá poe.ninja, khoảng 1 phút; tiến độ qua sự kiện `prices-progress`. */
  pricesRefresh: () => invoke<{ fetched: number; warning: string | null }>("prices_refresh"),
  craftSave: (name: string, spec: FreeSpec, plan: any) => invoke<string>("craft_save", { name, spec, plan }),
  // ---- v2 (spec 07) ----
  hotkeyActions: () => invoke<HotkeyAction[]>("hotkey_actions"),
  setHotkey: (id: string, key: string) => invoke<HotkeyAction[]>("set_hotkey", { id, key }),
  resetHotkeys: () => invoke<HotkeyAction[]>("reset_hotkeys"),
  // Bảng rời (spec 26 §2)
  panelsState: () => invoke<PanelView[]>("panels_state"),
  panelToggle: (id: PanelId) => invoke<void>("panel_toggle", { id }),
  panelOpen: (id: PanelId, view?: string) => invoke<void>("panel_open", { id, view: view ?? null }),
  panelClose: (id: PanelId) => invoke<void>("panel_close", { id }),
  panelSet: (id: PanelId, patch: PanelPatch) => invoke<void>("panel_set", { id, patch }),
  panelTakeNav: () => invoke<string | null>("panel_take_nav"),
  /** Bảng trong game không nhận focus: bật khi bấm vào ô nhập, tắt khi gõ xong. */
  panelKeyboard: (on: boolean) => invoke<void>("panel_keyboard", { on }),
  panelHitRects: (rects: [number, number, number, number][]) => invoke<void>("panel_hit_rects", { rects }),
  resetWindowPositions: () => invoke<void>("reset_window_positions"),
  setSetupDone: (done: boolean) => invoke<void>("set_setup_done", { done }),
  mapJournal: () => invoke<Journal>("map_journal"),
  getLogSnapshot: () => invoke<LogSnapshot | null>("get_log_snapshot"),
  diagnostics: () => invoke<Diagnostics>("diagnostics"),
  readLogTail: (lines: number) => invoke<string[]>("read_log_tail", { lines }),
  copyText: (text: string) => invoke<void>("copy_text", { text }),
  getLastItem: () => invoke<ClipRead | null>("get_last_item"),
  hideWindow: (label: "main" | "item" | "tree") => invoke<void>("hide_window", { label }),
  showWindow: (label: "main" | "item" | "tree") => invoke<void>("show_window", { label }),
  setItemPinned: (pinned: boolean) => invoke<void>("set_item_pinned", { pinned }),
  /** Bảng so một tin với món đang xem: cửa sổ riêng cạnh Kiểm giá (itemtip.rs). `seq` tăng dần qua mỗi lần hiện, ẩn; `top`, `w`, `h` theo px cửa sổ. */
  itemTipWarm: () => invoke<void>("item_tip_warm"),
  itemTipShow: (seq: number, data: TipData, top: number) => invoke<void>("item_tip_show", { seq, data, top }),
  itemTipTake: () => invoke<TipView | null>("item_tip_take"),
  itemTipHide: (seq: number) => invoke<void>("item_tip_hide", { seq }),
  itemTipPlace: (seq: number, w: number, h: number) => invoke<void>("item_tip_place", { seq, w, h }),
  openListing: (id: string) => invoke<void>("open_listing", { id }),
  openMarket: (url?: string) => invoke<void>("open_market", { url: url ?? null }),
  /** Mở trang nguồn bằng trình duyệt; backend chỉ nhận https của các trang trong danh sách cho phép. */
  openLink: (url: string) => invoke<void>("open_link", { url }),
  showMainTab: (tab: string) => invoke<void>("show_main_tab", { tab }),
  setRouteCraft: (on: boolean) => invoke<void>("set_route_craft", { on }),
  priceMore: (searchId: string, ids: string[]) => invoke<PriceListing[]>("price_more", { searchId, ids }),
  tradeSoundTest: (volume: number) => invoke<void>("trade_sound_test", { volume }),
  setTradePrefs: (prefs: TradePrefs) => invoke<void>("set_trade_prefs", { prefs }),
  chatTrade: (action: TradeAction, cardId: number) => invoke<ChatResult>("chat_trade", { action, cardId }),
  chatPreview: (action: TradeAction, cardId: number) => invoke<string>("chat_preview", { action, cardId }),
  chatWhisperListing: (text: string, listing: { seller: string; item: string | null; amount: number | null; currency: string | null }) =>
    invoke<ChatResult>("chat_whisper_listing", { text, listing }),
  chatQuick: (id: QuickCmd) => invoke<ChatResult>("chat_quick", { id }),
  pasteStashSearch: (text: string) => invoke<ChatResult>("paste_stash_search", { text }),
  setStashRegex: (text: string) => invoke<void>("set_stash_regex", { text }),
  tradesState: () => invoke<TradesState>("trades_state"),
  tradeSet: (id: number, status: TradeStatus) => invoke<void>("trade_set", { id, status }),
  tradeLang: (id: number, lang: string) => invoke<void>("trade_lang", { id, lang }),
  tradeHistory: (limit: number) => invoke<HistoryEntry[]>("trade_history", { limit }),
  tradeHistoryClear: () => invoke<void>("trade_history_clear"),
  shopCatalog: () => invoke<ShopCatalog>("shop_catalog"),
  shopSearch: (draft: QueryDraft) => invoke<PriceResult>("shop_search", { draft }),
  exchangeSearch: (have: string[], want: string[], minimum: number | null) =>
    invoke<ExchangeResult>("exchange_search", { have, want, minimum }),
  watchList: () => invoke<Watch[]>("watch_list"),
  watchAdd: (label: string, draft: QueryDraft) => invoke<Watch[]>("watch_add", { label, draft, league: "" }),
  watchRemove: (id: string) => invoke<Watch[]>("watch_remove", { id }),
  watchRename: (id: string, label: string) => invoke<Watch[]>("watch_rename", { id, label }),
  watchRefresh: (id: string) => invoke<Watch>("watch_refresh", { id }),
};

// --- Spec 27: chat, thẻ trade, theo dõi giá ---
export type TradeAction = "invite" | "trade" | "wait" | "thanks" | "kick" | "sold" | "resend" | "ask" | "hideout" | "leave";
export type QuickCmd = "cmdReloadFilter" | "cmdHideout" | "cmdExit" | "cmdReply" | "cmdStashRegex";
export interface ChatResult {
  /** false = chat đang tắt, câu chỉ được chép vào clipboard. */
  sent: boolean;
  text: string;
}
export type TradeStatus = "new" | "invited" | "trading" | "done" | "cancelled" | "ignored";
export interface TradeCard {
  id: number;
  dir: "in" | "out";
  player: string;
  item: string | null;
  amount: number | null;
  currency: string | null;
  exalted: number | null;
  tab: string | null;
  x: number | null;
  y: number | null;
  raw: string;
  /** Giây Unix. */
  at: number;
  status: TradeStatus;
  messages: string[];
  inArea: boolean;
  /** Đã bấm Xong và lời cảm ơn đã gửi. */
  thanked: boolean;
  /** Ngôn ngữ dùng để nhắn người này (mã 2 chữ). */
  lang: string;
  /** false = chưa đoán được, đang dùng tiếng Anh. */
  langKnown: boolean;
}
export interface TradesState {
  cards: TradeCard[];
  lastWhisperFrom: string | null;
}
export interface HistoryEntry {
  key: string;
  dir: "in" | "out";
  player: string;
  item: string | null;
  amount: number | null;
  currency: string | null;
  exalted: number | null;
  at: number;
}
export interface WatchPoint {
  at: string;
  amount: number | null;
  currency: string | null;
  exalted: number | null;
  total: number;
}
export interface Watch {
  id: string;
  label: string;
  draft: QueryDraft;
  league: string;
  history: WatchPoint[];
}

export interface ParsedItem {
  itemClass: string;
  rarity?: string | null;
  name?: string | null;
  baseType?: string | null;
  itemLevel?: number | null;
  quality?: number | null;
  reqLevel?: number | null;
  reqStr?: number | null;
  reqDex?: number | null;
  reqInt?: number | null;
  stackSize?: [number, number] | null;
  sockets?: string | null;
  implicits: string[];
  runes: string[];
  enchants: string[];
  explicits: string[];
  crafted: string[];
  corrupted: boolean;
  unidentified: boolean;
  mods: ModLine[];
  properties: [string, string][];
  advanced: boolean;
}
export type ModKind =
  | "implicit"
  | "rune"
  | "enchant"
  | "prefix"
  | "suffix"
  | "unique"
  | "crafted"
  | "desecrated"
  | "fractured"
  | "explicit";
export interface RollRange {
  value: number;
  min: number;
  max: number;
}
export interface ModLine {
  kind: ModKind;
  /** Có cả ở mod Desecrated, Fractured, Crafted. */
  side?: "prefix" | "suffix" | null;
  name: string | null;
  tier: number | null;
  tags: string[];
  text: string[];
  ranges: RollRange[];
  rollPct: number | null;
}
export interface DeltaRow {
  key: string;
  before: number;
  after: number;
  delta: number;
  deltaPct: number;
}
export interface SlotResult {
  slot: string;
  dpsKey: string;
  dpsBefore: number;
  dpsAfter: number;
  ehpBefore: number;
  ehpAfter: number;
  lifeBefore: number;
  lifeAfter: number;
  deltas: DeltaRow[];
  warnings: string[];
}
type N = number | null;
/** Số đo pob2 (diagnose). Thiếu = null, không bao giờ đoán 0. */
export interface StatSheet {
  level: N; className: string | null; ascendClassName: string | null;
  pointsUsed: N; pointsTotal: N; ascUsed: N; ascTotal: N;
  dps: N; dpsKey: string | null; totalDps: N; dotDps: N; averageDamage: N; speed: N;
  critChance: N; critMultiplier: N; hitChance: N; manaCost: N; ehp: N;
  life: N; lifeUnreserved: N; mana: N; manaUnreserved: N; energyShield: N;
  armour: N; evasion: N; evadeChance: N; deflectChance: N; blockChance: N;
  spirit: N; spiritUnreserved: N;
  maxHit: { phys: N; fire: N; cold: N; lightning: N; chaos: N };
  resists: { fire: N; cold: N; lightning: N; chaos: N };
  overcap: { fire: N; cold: N; lightning: N; chaos: N };
  lifeRegen: N; manaRegen: N;
  warnings: string[];
  pob2Version: string | null; gamePatch: string | null;
  /** RFC3339 UTC, vd "2026-12-13T08:30:00Z". */
  measuredAt: string | null;
  xmlPath: string | null;
  /** mtime file XML, Unix ms. */
  xmlMtime: N;
}

export interface BuildFit {
  dir: string;
  name: string;
  ascendancy: string | null;
  mainSkill: string | null;
  bestSlot: string | null;
  dpsPct: number;
  ehpPct: number;
  error: string | null;
}

export interface FitResult {
  builds: BuildFit[];
  skipped: number;
}

export interface CheckResult {
  item: ParsedItem;
  results: SlotResult[];
}
export interface ClipRead {
  text: string;
  item: ParsedItem | null;
  error: string | null;
}
export interface LogState {
  zone?: string | null;
  zoneAt?: string | null;
  areaCode?: string | null;
  areaLevel?: number | null;
  act?: number | null;
  charName?: string | null;
  charClass?: string | null;
  charLevel?: number | null;
  levelAt?: string | null;
  allocated?: string[];
  /** id node → lần cộng (+) hay hoàn (-) gần nhất, vd "-2026/12/28 17:05:59" (giờ máy) */
  passiveLast?: Record<string, string>;
  atlasAllocated?: string[];
  pointsReceived?: Record<string, number>;
}
export interface LevelSync {
  state: LogState;
  session: SessionStats;
  stageIndex: number | null;
  path: string;
}
export interface ZoneVisit {
  name: string;
  code: string | null;
  level: number | null;
  at: string | null;
}
export interface MapRun {
  name: string;
  code: string;
  level: number | null;
  enteredAt: string;
  seconds: number | null;
}
/** Một lượt chạy trong nhật ký map (spec 32). `at`: giờ máy, "YYYY/MM/DD HH:MM:SS". */
export interface JournalRun {
  name: string;
  code: string;
  level: number;
  map: boolean;
  at: string;
  seconds: number;
  deaths: number;
}
export interface Journal {
  since: string | null;
  runs: JournalRun[];
  /** campaign: chết ngoài mọi lượt chạy. */
  deaths: { at: string; zone: string; level: number | null; campaign: boolean }[];
}
export interface SessionStats {
  startedAt: string | null;
  zonesEntered: number;
  deaths: number;
  levelUps: number;
  recentZones: ZoneVisit[];
  maps: MapRun[];
  mapsCount: number;
  avgMapSeconds: number | null;
  events: SessionEvent[];
}
export type EventKind = "zone" | "map" | "town" | "death" | "level";
export interface SessionEvent {
  kind: EventKind;
  at: string | null;
  label: string;
  code: string | null;
  level: number | null;
}
export interface LogSnapshot {
  state: LogState;
  session: SessionStats;
  stageIndex: number | null;
  path: string;
  readAt: string;
  live: boolean;
}
export interface Diagnostics {
  appVersion: string;
  gameRunning: boolean;
  gameForeground: boolean;
  clientLog: {
    path: string | null;
    exists: boolean;
    sizeBytes: number | null;
    modified: string | null;
    lastLineAt: string | null;
  };
  pob2: { found: boolean; path: string | null; detail: string | null };
  hotkeys: { registered: string[]; errors: string[] };
  autoFollow: boolean;
  watcherRunning: boolean;
  configFile: string;
  logFile: string;
}

/** XP helper (spec 07 §7). Công thức PoE1, chưa xác nhận cho PoE2. */
export type XpStatus = "ok" | "too-high" | "over-level";
export function xpStatus(charLevel: number, areaLevel: number): { status: XpStatus; safe: number; diff: number } {
  const safe = 3 + Math.floor(charLevel / 16);
  const diff = areaLevel - charLevel;
  const status: XpStatus = diff > safe ? "too-high" : diff < -safe ? "over-level" : "ok";
  return { status, safe, diff };
}
export interface CurrencyEntry {
  name: string;
  count: number;
  source: string;
  readAt: string;
}
export interface ItemEntry {
  text: string;
  note?: string | null;
  source: string;
  readAt: string;
}
export interface Inventory {
  league?: string | null;
  updatedAt?: string | null;
  currency: CurrencyEntry[];
  items: ItemEntry[];
}
export interface CraftTarget {
  slot: string;
  base: string;
  ilvl: number;
  want: string[];
  flex: string[];
}
export interface CraftPricing {
  divEx: number | null;
  rows: { name: string; missing: number; unitEx: number | null; costEx: number | null }[];
  buyEx: number;
  buyDiv: number | null;
  unpriced: string[];
  capitalEx: number;
  capitalUnpriced: string[];
  /** enough | if_lucky | short */
  capitalVerdict: string;
  shortEx: number | null;
  options: { profileId: string; p50Ex: number; p80Ex: number | null; buyEx: number; buyPartial: boolean }[];
  cheapest: string | null;
  conclusion: string | null;
}

export interface CraftGuide {
  id: string;
  title: string;
  markdown: string;
  fit: any | null;
  fitError: string | null;
  target: CraftTarget | null;
  pricing: CraftPricing | null;
}

export interface FreeSlot { key: string; label: string; group: string; buildSlot: string }
export interface FreeBases { bases: string[]; truncated: boolean }
/** `chance`: cơ hội một Exalted Orb ra đúng tier này trên món Rare còn trống (0..1). */
export interface BenchModRead { text: string; prefix: boolean; family: string; modId: string; tier: number | null; level: number; fractured: boolean; desecrated: boolean; crafted: boolean }
export interface BenchRead { base: string; ilvl: number; maxPrefixes: number; maxSuffixes: number; mods: BenchModRead[] }
/** `pool`: "normal" | "desecrated" | "essence" | "perfect_essence". */
export interface BenchOut { family: string; prefix: boolean; pool: string; chance: number; tiers: { tier: number; text: string; level: number; modId: string; chance: number }[] }
export interface BenchLook { weights: string | null; outcomes: BenchOut[] }
export interface FreeTier { tier: number; text: string; ilvlReq: number; chance: number | null }
export interface FreeFamily { id: string; name: string; tiers: FreeTier[] }
export interface FreeMods { base: string; ilvl: number; maxPrefixes: number; maxSuffixes: number; weights: string | null; prefixes: FreeFamily[]; suffixes: FreeFamily[] }
export interface FreeModPick { family: string; tier: number }
export interface FreeSpec {
  slotKey: string;
  base: string;
  ilvl: number;
  want: FreeModPick[];
  flex: { k: number; mods: FreeModPick[] }[];
  auto: boolean;
}
export interface FreeStep { action: string; omens: string[]; goal: string; hitProbability: number; costEx: number }
export interface FreeRoute {
  profileId: string; label: string; expectedEx: number; p50Ex: number; p80Ex: number;
  p95Ex: number | null; expectedClicks: number | null; expectedRestarts: number | null; weights: string | null; steps: FreeStep[];
}
export interface FreePlan {
  feasible: boolean; infeasibleReason: string | null; verdict: string | null;
  mustHave: string[]; flex: string[]; routes: FreeRoute[]; warnings: string[]; raw: any;
}

export interface CraftMethod { id: string; label: string; steps: { lever: string; note: string }[] }
export interface CraftTry {
  id: string; hits: number; tried: number; oneIn: number; costEx: number; p50Ex: number | null; p80Ex: number | null;
  dropMagic: number; dropFull: number; spend: { lever: string; clicks: number; costEx: number }[];
}
export interface EffectItem {
  kind: string; name: string; base: string | null; level: number; effects: { slot: string; lines: string[] }[];
  ex: number | null; listings: number | null; source: string | null;
}
/** `group`: nhóm poe.ninja, vd "Essences". `change7`: phần trăm đổi trong 7 ngày. */
export interface StackPrice { group: string; name: string; ex: number; change7: number | null }
/** `at`: giây Unix của nhóm cũ nhất. */
export interface PriceList { items: StackPrice[]; at: number | null }
export interface EffectCatalog { items: EffectItem[]; pricesAt: number | null }
export interface PreviewItem { label: string; show: boolean; fontSize: number; text: string; background: string; border: string; beam: string | null }
/** `installed` false: filter gốc tải thử, chưa gồm phần app thêm. */
export interface FilterPreviewData { installed: boolean; items: PreviewItem[] }

/** Sự kiện item-copied / kết quả đọc clipboard được App chuyển cho các tab. */
export interface Incoming {
  seq: number;
  target: "build" | "stash" | "craft";
  text: string;
  item: ParsedItem | null;
  error: string | null;
}

export function isCurrency(item: ParsedItem | null): boolean {
  if (!item) return false;
  return /currency/i.test(item.itemClass) || !!item.stackSize;
}

export function fmtNum(v: number | null | undefined, digits = 0): string {
  if (v === null || v === undefined || Number.isNaN(v)) return "?";
  return v.toLocaleString("en-US", { maximumFractionDigits: digits });
}

/** Chỉ số nhân vật viết như trong game: 18,498; từ 100,000 rút gọn thành 234k, 1.25M. */
export function fmtStat(v: number | null | undefined, digits = 0): string {
  if (v == null || Number.isNaN(v)) return "?";
  const a = Math.abs(v);
  return a >= 1e6 ? `${fmtNum(v / 1e6, 2)}M` : a >= 1e5 ? `${fmtNum(v / 1e3)}k` : fmtNum(v, digits);
}

/** Giá quy ra Exalted: thiếu → "—"; dưới 1 → 2 chữ số có nghĩa; dưới 10 → tối đa 2 số lẻ; còn lại → tối đa 1 số lẻ. */
export function fmtEx(v: number | null | undefined): string {
  if (v == null || !Number.isFinite(v)) return "—";
  if (v > 0 && v < 1) return Number(v.toPrecision(2)).toString();
  return fmtNum(v, v < 10 ? 2 : 1);
}

/** So món unique với ExileDB (uniques.rs). rollPct 0–100, trung bình các dòng trong khoảng. */
export interface RegexSpec {
  kind: "vendor" | "waystone";
  want?: string[];
  maxLevel?: number | null;
  avoid?: string[];
  minQuant?: number | null;
  minPack?: number | null;
}
export interface RegexOut {
  regex: string;
  charCount: number;
  maxChars: number;
  truncated: boolean;
  omitted: string[];
}
