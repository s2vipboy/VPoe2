// "Vì sao chết": log chỉ ghi là đã chết, không ghi đòn nào. Thẻ này chỉ gom chỗ yếu đo được, không đoán nguyên nhân. Có test.
import type { SessionEvent, StatSheet } from "./api";

/** Waystone soi gần nhất ở cửa sổ Kiểm giá (localStorage, dùng chung giữa các cửa sổ). */
export interface SeenWaystone { at: number; verdict: string; reasons: string[]; /** số lý do đầu danh sách là mức nguy hiểm */ skips?: number; tier?: number | null; calm?: number }
export const WAYSTONE_KEY = "waystone.last";
const KEY = WAYSTONE_KEY;
export const rememberWaystone = (w: SeenWaystone) => localStorage.setItem(KEY, JSON.stringify(w));
export function lastWaystone(): SeenWaystone | null {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? "null");
  } catch {
    return null;
  }
}

export interface DeathReport { at: string | null; zone: string | null; level: number | null; isMap: boolean; timesHere: number; build: string[]; waystone: string[] }
/** Soi waystone trong khoảng này trước lúc chết thì coi là của map đó. */
const SEEN_MS = 30 * 60_000;
const short = (v: number) => (v >= 1000 ? `${(v / 1000).toFixed(1)}k` : String(Math.round(v)));

/** `events`: mới nhất ở đầu (Client.txt). null = phiên này chưa chết. */
export function deathReport(events: SessionEvent[], stats: StatSheet | null, seen: SeenWaystone | null): DeathReport | null {
  const i = events.findIndex((e) => e.kind === "death");
  if (i < 0) return null;
  const zoneOf = (from: number) => events.slice(from).find((e) => e.kind === "zone" || e.kind === "map" || e.kind === "town") ?? null;
  const zone = zoneOf(i);
  const at = events[i].at;
  // Mỗi lần hồi sinh game nạp lại vùng, nên so theo mã vùng chứ không theo lần vào.
  const idOf = (e: SessionEvent | null) => e && (e.code ?? e.label);
  const timesHere = events.filter((e, k) => e.kind === "death" && idOf(zoneOf(k)) === idOf(zone)).length;

  const build: string[] = [];
  if (stats) {
    for (const [name, v] of [["Fire", stats.resists.fire], ["Cold", stats.resists.cold], ["Lightning", stats.resists.lightning]] as const) {
      if (v != null && v < 75) build.push(`${name} Resistance ${v}%, thiếu ${75 - v}`);
    }
    if (stats.resists.chaos != null && stats.resists.chaos < 0) build.push(`Chaos Resistance ${stats.resists.chaos}%`);
    const hits = ([["Physical", stats.maxHit.phys], ["Fire", stats.maxHit.fire], ["Cold", stats.maxHit.cold], ["Lightning", stats.maxHit.lightning], ["Chaos", stats.maxHit.chaos]] as const)
      .flatMap(([k, v]) => (v != null && v > 0 ? [{ k, v }] : []))
      .sort((a, b) => a.v - b.v);
    if (hits.length > 1) build.push(`Chịu đòn ${hits[0].k} kém nhất: tối đa ${short(hits[0].v)} một đòn`);
  }
  const t = at ? Date.parse(at) : NaN;
  const mine = zone?.kind === "map" && seen && t >= seen.at && t - seen.at < SEEN_MS;
  return { at, zone: zone?.label ?? null, level: zone?.level ?? null, isMap: zone?.kind === "map", timesHere, build, waystone: mine ? seen.reasons : [] };
}
