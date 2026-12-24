// Dữ liệu và hàm thuần của bảng Endgame (spec 28 §4).
import type { AtlasPlan, Boss, Farm, Maps, ProgressGroup, Sources, Tablets, TrialRatings, Trials, Waystones } from "./data/endgame/types.ts";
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

export const TABS = [
  { id: "progress", label: "Tiến trình" },
  { id: "farm", label: "Farm" },
  { id: "trial", label: "Trial" },
  { id: "boss", label: "Boss" },
] as const;
export type Tab = (typeof TABS)[number]["id"];
export type TrialKind = "sekhemas" | "chaos";
export interface Target { tab: Tab; id?: string }

/** `boss:arbiter_of_ash` → {tab: "boss", id: "arbiter-of-ash"}; tab lạ → null. */
export function parseView(view: string | null | undefined): Target | null {
  if (!view) return null;
  const [tab, id] = view.split(":");
  if (!TABS.some((t) => t.id === tab)) return null;
  return id ? { tab: tab as Tab, id: id.replace(/_/g, "-") } : { tab: tab as Tab };
}

const zoneKey = (s: string) => fold(s).replace(/^the /, "");

/** Vùng đang đứng → tab/mục. Dữ liệu không có mã vùng nên chỉ khớp nguyên tên vùng. */
export function zoneTarget(zone: string | null | undefined): Target | null {
  if (!zone) return null;
  const z = zoneKey(zone);
  if (z === "trial of the sekhemas") return { tab: "trial", id: "sekhemas" };
  if (z === "trial of chaos") return { tab: "trial", id: "chaos" };
  const boss = bosses.find((b) => zoneKey(b.area) === z);
  return boss ? { tab: "boss", id: boss.id } : null;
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
    for (const e of all ?? []) add(e.name, e.stats);
    for (const name of Object.keys(rated)) if (!byName.has(name)) add(name, []);
    return [...byName.values()];
  });
}

/** Tìm theo tên; loại trial đang xem đứng trước. */
export function searchTrial(entries: TrialEntry[], query: string, current: TrialKind, limit = 6): TrialEntry[] {
  const list: Entry<TrialEntry>[] = entries.map((e) => ({ name: fold(e.name), body: "", prio: e.trial === current ? 0 : 1, item: e }));
  return search(list, query, limit);
}

