// Điều hướng cửa sổ chính: trang dạng "mục" hoặc "mục:trang" (spec 26 §4).
import { ref, watch } from "vue";

export const SECTIONS = {
  now: ["here", "journal"],
  gear: ["stash", "craft", "filter", "trades"],
  build: ["stats", "skills", "tree", "upgrade", "library"],
  guide: ["campaign", "leveling", "endgame", "atlas"],
  settings: ["general", "game", "keys", "data", "legal"],
} as const;

export type Section = keyof typeof SECTIONS;
export type Page = { [S in Section]: (typeof SECTIONS)[S][number] extends never ? S : `${S}:${(typeof SECTIONS)[S][number]}` }[Section];

/** Tên tab/mục cũ (localStorage, open-tab) → trang mới. */
const OLD: Record<string, string> = {
  home: "now:here",
  now: "now:here",
  stash: "gear:stash",
  craft: "gear:craft",
  regex: "gear:filter",
  "gear:regex": "gear:filter",
  market: "gear:trades",
  "gear:market": "gear:trades",
  "gear:watch": "gear:trades",
  campaign: "guide:campaign",
  "settings:build": "build:library",
  "settings:trouble": "settings:data",
  "settings:about": "settings:data",
};

/**
 * Tên cũ hoặc mới → trang hợp lệ; null = không nhận ra.
 * Chỉ có tên mục ("gear", "build") thì dùng trang `last` đã nhớ, không có thì trang đầu.
 */
export function resolvePage(old: string | null | undefined, last: Partial<Record<Section, string>> = {}): Page | null {
  if (!old) return null;
  const s = Object.prototype.hasOwnProperty.call(OLD, old) ? OLD[old] : old;
  const [sec, page] = s.split(":");
  if (!Object.prototype.hasOwnProperty.call(SECTIONS, sec)) return null;
  const pages: readonly string[] = SECTIONS[sec as Section];
  if (!pages.length) return sec as Page;
  const pick = page && pages.includes(page) ? page : last[sec as Section];
  return `${sec}:${pick && pages.includes(pick) ? pick : pages[0]}` as Page;
}

/** Trang "Filter & Regex" có hai đoạn; tên được yêu cầu chỉ rõ đoạn nào thì mở đoạn đó, null = giữ lựa chọn đã nhớ. */
export type GearView = "filter" | "regex";
export function gearViewOf(name: string | null | undefined): GearView | null {
  if (name === "regex" || name === "gear:regex") return "regex";
  return name === "gear:filter" ? "filter" : null;
}
const VIEW_KEY = "gearView";
const storage = typeof localStorage === "undefined" ? null : localStorage;
export const gearView = ref<GearView>(storage?.getItem(VIEW_KEY) === "regex" ? "regex" : "filter");
watch(gearView, (v) => storage?.setItem(VIEW_KEY, v));

/** Ô đồ được yêu cầu bằng tên "build:upgrade:<ô>"; UpgradeFinder đọc rồi xoá. */
export const upgradeSlot = ref<string | null>(null);

export function sectionOf(p: Page): Section {
  return p.split(":")[0] as Section;
}

/** Trang được yêu cầu từ bất kỳ component nào; App đọc rồi xoá. Tên mục trơn = trang nhớ lần trước. */
export const pageRequest = ref<string | null>(null);

export function goTo(page: Page | Section): void {
  pageRequest.value = page;
}
