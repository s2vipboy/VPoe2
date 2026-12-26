// Dữ liệu và hàm thuần của bảng Endgame (spec 28 §4).
import type { AtlasPlan, Boss, Farm, Maps, ProgressGroup, Sources, Tablets, TrialRatings, Trials, Waystones } from "./data/endgame/types.ts";
import type { JournalRun } from "./api.ts";
import { GLANCE_SECONDS, median } from "./journal.ts";
import { fold, search, type Entry } from "./search/match.ts";
import atlasPlansJson from "./data/endgame/atlas-plans.json" with { type: "json" };
import bossesJson from "./data/endgame/bosses.json" with { type: "json" };
import farmsJson from "./data/endgame/farms.json" with { type: "json" };
import mapsJson from "./data/endgame/maps.json" with { type: "json" };
import progressJson from "./data/endgame/progress.json" with { type: "json" };
import sourcesJson from "./data/endgame/sources.json" with { type: "json" };
import tabletsJson from "./data/endgame/tablets.json" with { type: "json" };
import ratingsJson from "./data/endgame/trial-ratings.json" with { type: "json" };
import trialsJson from "./data/endgame/trials.json" with { type: "json" };
import waystonesJson from "./data/endgame/waystones.json" with { type: "json" };

export const atlasPlans = atlasPlansJson as unknown as AtlasPlan[];
export const bosses = bossesJson as unknown as Boss[];
export const farms = farmsJson as unknown as Farm[];
export const maps = mapsJson as unknown as Maps;
export const progress = progressJson as unknown as ProgressGroup[];
export const sources = sourcesJson as unknown as Sources;
export const tablets = tabletsJson as unknown as Tablets;
export const ratings = ratingsJson as unknown as TrialRatings;
export const trials = trialsJson as unknown as Trials;
export const waystones = waystonesJson as unknown as Waystones;

export const SECTIONS = [
  { id: "progress", label: "Tiến trình" },
  { id: "farm", label: "Cách farm" },
  { id: "waystone", label: "Waystone" },
  { id: "tablet", label: "Tablet" },
  { id: "map", label: "Map" },
  { id: "sekhemas", label: "Sekhemas" },
  { id: "chaos", label: "Chaos" },
  { id: "boss", label: "Boss" },
] as const;
export type Section = (typeof SECTIONS)[number]["id"];
export type TrialKind = "sekhemas" | "chaos";
export interface Target { section: Section; id?: string }

const isSection = (s: string): s is Section => SECTIONS.some((x) => x.id === s);

/** `boss:arbiter_of_ash` → mục Boss, mở đúng boss; `farm:map` → mục Map; tên lạ → null. */
export function parseView(view: string | null | undefined): Target | null {
  if (!view) return null;
  const [head, id] = view.split(":");
  if (id && (head === "farm" || head === "trial") && isSection(id)) return { section: id };
  const section = head === "trial" ? "sekhemas" : head;
  if (!isSection(section)) return null;
  return id ? { section, id: id.replace(/_/g, "-") } : { section };
}

// ---- Nơi đang đứng (spec 38 §3.2) ----
export type Place =
  | { kind: "sekhemas"; floor: number | null }
  | { kind: "chaos" }
  | { kind: "boss"; id: string }
  /** `map` = false: vùng endgame khác (Conquerors, Expedition, hang phụ), không vào bằng Waystone */
  | { kind: "map"; map: boolean }
  | { kind: "home" };

const ENDGAME_LEVEL = 65;
const HOME = /^(Hideout|G_Endgame_Town$|ChayulaLeague$|IncursionHub|Abyss_Hub$)/;
const zoneKey = (s: string) => fold(s).replace(/^the /, "");
const sameZone = (a: string, b: string) => zoneKey(a) === zoneKey(b);

/** Theo mã vùng trong Client.txt; tên vùng chỉ dùng khi mã chưa biết. null = campaign hoặc chưa biết đang ở đâu. */
export function placeOf(st: { zone?: string | null; areaCode?: string | null; areaLevel?: number | null } | null | undefined): Place | null {
  if (!st) return null;
  const code = (st.areaCode ?? "").replace(/_Quest$/, "");
  const zone = st.zone ?? "";
  const floor = /^Sanctum_(\d)/.exec(code);
  if (floor) return { kind: "sekhemas", floor: Number(floor[1]) };
  if (code === "G2_13" || sameZone(zone, "Trial of the Sekhemas")) return { kind: "sekhemas", floor: null };
  // G3_10: đấu trường (cả lúc campaign lẫn endgame), G3_10_Airlock: The Temple of Chaos, phòng chờ của nó.
  if (code.startsWith("G3_10") || sameZone(zone, "Trial of Chaos")) return { kind: "chaos" };
  if (HOME.test(code)) return { kind: "home" };
  const boss = bosses.find((b) => b.codes.includes(code)) ?? (zone ? bosses.find((b) => sameZone(b.area, zone)) : undefined);
  if (boss) return { kind: "boss", id: boss.id };
  if (code.startsWith("Map")) return { kind: "map", map: true };
  if (code && !/^(G\d|C_G|P\d)/.test(code) && (st.areaLevel ?? 0) >= ENDGAME_LEVEL) return { kind: "map", map: false };
  return null;
}

// ---- Map đang chạy ----
export interface MapFact { text: string; warn: boolean; low: boolean }
export function mapFacts(zone: string): MapFact[] {
  return [...maps.oneTry.map((m) => ({ m, warn: true })), ...[...maps.noLeagueDrops, ...maps.good, ...maps.weak].map((m) => ({ m, warn: false }))]
    .filter(({ m }) => sameZone(m.name, zone))
    .map(({ m, warn }) => ({ text: m.why, warn, low: m.conf === "low" }));
}

export interface MapHistory { runs: number; typical: number; deaths: number }
/** Các lượt trước của đúng map này; lượt đang chạy (mới nhất) không tính. */
export function mapHistory(runs: JournalRun[], code: string): MapHistory {
  const before = runs.filter((r) => r.code === code).slice(1).filter((r) => r.seconds >= GLANCE_SECONDS || r.deaths > 0);
  return { runs: before.length, typical: median(before.map((r) => r.seconds)) ?? 0, deaths: before.reduce((a, r) => a + r.deaths, 0) };
}

// ---- Bước tiến trình kế, đoán theo các vùng đã vào trong log ----
const T15_LEVEL = 79;
export function topMapLevel(runs: JournalRun[]): number | null {
  const l = runs.filter((r) => r.map).map((r) => r.level);
  return l.length ? Math.max(...l) : null;
}
export function nextStep(runs: JournalRun[]): ProgressGroup {
  const been = (...codes: string[]) => codes.every((c) => runs.some((r) => r.code.replace(/_Quest$/, "") === c));
  const top = topMapLevel(runs);
  const id = top == null ? "open-atlas"
    : top < T15_LEVEL ? "waystone-tiers"
      : !been("MapUberBoss_Monolith") ? "fortress"
        : !been("MapMothersoul_Male", "MapMothersoul_Female") ? "halls-origin"
          : !been("MapUberBoss_Divinity") ? "arbiter-divinity" : "league-trees";
  return progress.find((g) => g.id === id)!;
}

export function filterBosses(query: string): Boss[] {
  if (!fold(query)) return bosses;
  return search(bosses.map((b, i) => ({ name: fold(b.name), body: fold(b.area), prio: i, item: b })), query, bosses.length);
}

/** `farm-<id>`, không có thì theo từ đầu của id (breach-rares → farm-breach). */
export function planFor(farmId: string): string | null {
  const ids = [`farm-${farmId}`, `farm-${farmId.split("-")[0]}`];
  return ids.find((id) => atlasPlans.some((p) => p.id === id)) ?? null;
}

export type Grade = "take" | "good" | "ok" | "build" | "bad" | "avoid";
export const GRADE_LABEL: Record<Grade, string> = {
  take: "Nên lấy", good: "Tốt", ok: "Được", build: "Tuỳ build", bad: "Xấu", avoid: "Tránh",
};

/** public/atlas/trials.json (npm run gen:trials) */
export interface Effect { name: string; stats: string[] }
export interface Effects {
  sekhemas: { boons: Effect[]; afflictions: Effect[] };
  chaos: { modifiers: Effect[] };
}

export interface TrialEntry {
  name: string;
  kind: "boon" | "affliction" | "modifier";
  trial: TrialKind;
  stats: string[];
  rating: { r: Grade; why: string; build?: string; src: string[] } | null;
}

/** Gộp hiệu ứng (nếu có) với bảng chấm; một tên nhiều tier chỉ còn một mục. */
export function trialEntries(effects: Effects | null): TrialEntry[] {
  const groups = [
    { kind: "boon", trial: "sekhemas", rated: ratings.boons, all: effects?.sekhemas.boons },
    { kind: "affliction", trial: "sekhemas", rated: ratings.afflictions, all: effects?.sekhemas.afflictions },
    { kind: "modifier", trial: "chaos", rated: ratings.chaos, all: effects?.chaos.modifiers },
  ] as const;
  return groups.flatMap(({ kind, trial, rated, all }) => {
    const byName = new Map<string, TrialEntry>();
    const add = (name: string, stats: string[]) => {
      const old = byName.get(name);
      if (old) old.stats.push(...stats.filter((s) => !old.stats.includes(s)));
      else byName.set(name, { name, kind, trial, stats: [...stats], rating: (rated as Record<string, TrialEntry["rating"]>)[name] ?? null });
    };
    // Mục đã chấm đứng trước, đúng thứ tự trong bảng chấm (quan trọng nhất ở đầu).
    for (const name of Object.keys(rated)) add(name, []);
    for (const e of all ?? []) add(e.name, e.stats);
    return [...byName.values()];
  });
}

/** Tìm theo tên; loại trial đang xem đứng trước. */
export function searchTrial(entries: TrialEntry[], query: string, current: TrialKind, limit = 6): TrialEntry[] {
  const list: Entry<TrialEntry>[] = entries.map((e) => ({ name: fold(e.name), body: "", prio: e.trial === current ? 0 : 1, item: e }));
  return search(list, query, limit);
}

