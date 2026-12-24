// Nhật ký map (spec 32): lọc theo khoảng ngày rồi gom số. Hàm thuần, có test.
import type { Journal, JournalRun } from "./api";

export type Period = "today" | "week" | "all";
export type SortBy = "runs" | "deaths" | "time";
/** Vào rồi ra dưới ngần này giây và không chết: chỉ ghé qua, không tính là một lượt. */
export const GLANCE_SECONDS = 60;

export interface PlaceRow { name: string; map: boolean; runs: number; typical: number; deaths: number }
export interface DeathPlace { zone: string; n: number }
export interface DayRuns { day: string; runs: JournalRun[] }
export interface JournalView {
  maps: number;
  /** Trung vị thời gian một map; null = chưa có map nào. */
  typical: number | null;
  totalSeconds: number;
  /** Chết trong các lượt chạy; lúc đi campaign tính riêng. */
  deaths: number;
  /** Nơi chết nhiều nhất trong các lượt chạy, nhiều trước. */
  worst: DeathPlace[];
  campaign: { deaths: number; worst: DeathPlace | null };
  places: PlaceRow[];
  days: DayRuns[];
  glances: number;
}

const ms = (at: string) => new Date(at).getTime();
export const dayOf = (at: string) => at.slice(0, 10);

export function median(xs: number[]): number | null {
  if (!xs.length) return null;
  const s = [...xs].sort((a, b) => a - b);
  const m = s.length >> 1;
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
}

/** Mốc đầu của khoảng, theo giờ máy (Client.txt cũng ghi giờ máy). "week" = hôm nay và 6 ngày trước. */
export function periodStart(p: Period, now: number): number {
  if (p === "all") return -Infinity;
  const d = new Date(now);
  d.setHours(0, 0, 0, 0);
  if (p === "week") d.setDate(d.getDate() - 6);
  return d.getTime();
}

function group<T>(xs: T[], key: (x: T) => string): Map<string, T[]> {
  const m = new Map<string, T[]>();
  for (const x of xs) {
    const k = key(x);
    const l = m.get(k);
    if (l) l.push(x);
    else m.set(k, [x]);
  }
  return m;
}

const byZone = (ds: Journal["deaths"]): DeathPlace[] =>
  [...group(ds, (d) => d.zone)].map(([zone, l]) => ({ zone, n: l.length })).sort((a, b) => b.n - a.n);

export function journalView(j: Journal, period: Period, now: number, worstMax = 5): JournalView {
  const from = periodStart(period, now);
  const all = j.runs.filter((r) => ms(r.at) >= from);
  const runs = all.filter((r) => r.seconds >= GLANCE_SECONDS || r.deaths > 0);
  const maps = runs.filter((r) => r.map);
  const died = j.deaths.filter((d) => ms(d.at) >= from);
  const deaths = died.filter((d) => !d.campaign);
  const campaign = died.filter((d) => d.campaign);
  return {
    maps: maps.length,
    typical: median(maps.map((r) => r.seconds)),
    totalSeconds: runs.reduce((a, r) => a + r.seconds, 0),
    deaths: deaths.length,
    worst: byZone(deaths).slice(0, worstMax),
    campaign: { deaths: campaign.length, worst: byZone(campaign)[0] ?? null },
    places: [...group(runs, (r) => r.name)].map(([name, l]) => ({
      name, map: l[0].map, runs: l.length, typical: median(l.map((r) => r.seconds)) ?? 0, deaths: l.reduce((a, r) => a + r.deaths, 0),
    })),
    days: [...group(runs, (r) => dayOf(r.at))].map(([day, l]) => ({ day, runs: l })),
    glances: all.length - runs.length,
  };
}

export function sortPlaces(rows: PlaceRow[], by: SortBy): PlaceRow[] {
  const v = (r: PlaceRow) => (by === "runs" ? r.runs : by === "deaths" ? r.deaths : r.typical);
  return [...rows].sort((a, b) => v(b) - v(a) || b.runs - a.runs || a.name.localeCompare(b.name));
}

/** 387 → "6:27"; từ một giờ → "1g 05p". */
export function duration(sec: number): string {
  const s = Math.round(sec);
  const p2 = (n: number) => String(n).padStart(2, "0");
  return s < 3600 ? `${Math.floor(s / 60)}:${p2(s % 60)}` : `${Math.floor(s / 3600)}g ${p2(Math.floor((s % 3600) / 60))}p`;
}

/** "2026/12/22" → "Hôm nay", "Hôm qua" hoặc "22/12". */
export function dayLabel(day: string, now: number): string {
  const today = periodStart("today", now);
  const t = ms(day);
  if (t === today) return "Hôm nay";
  const y = new Date(today);
  y.setDate(y.getDate() - 1);
  if (t === y.getTime()) return "Hôm qua";
  return `${day.slice(8, 10)}/${day.slice(5, 7)}`;
}
