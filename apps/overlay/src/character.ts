// So nhân vật đang chơi với build mục tiêu (spec 35). Không phụ thuộc Vue để test chạy được bằng node.
import type { GearItem, SkillGroup, StatSheet } from "./api";

// ---------- đồ ----------

export type SetNo = 1 | 2 | 3;
const SET_TAIL: Record<SetNo, string> = { 1: "", 2: " Swap", 3: " Set 3" };
/** Tên ô vũ khí trong PoB: tay 1 hoặc 2 của Weapon Set. */
export const weaponSlot = (hand: 1 | 2, set: SetNo) => `Weapon ${hand}${SET_TAIL[set]}`;

/** Các Weapon Set đang có đồ; luôn có set 1. */
export function weaponSets(gear: GearItem[]): SetNo[] {
  return ([1, 2, 3] as SetNo[]).filter((n) => n === 1 || gear.some((g) => g.slot === weaponSlot(1, n) || g.slot === weaponSlot(2, n)));
}

/** Tên ô để hiện: "Weapon 1 Swap" → "Weapon 1 · Set II". Jewel bỏ số node. */
export function slotLabel(slot: string): string {
  if (slot.startsWith("Jewel ")) return "Jewel";
  return slot.replace(/ Swap$/, " · Set II").replace(/ Set 3$/, " · Set III");
}

const numsOf = (t: string) => (t.match(/\d+(?:\.\d+)?/g) ?? []).map(Number);
const shape = (t: string) => t.replace(/\d+(?:\.\d+)?/g, "#");

/** Cùng món: Unique cùng tên và base; món khác phải cùng mọi dòng. */
export function sameItem(a: GearItem | null | undefined, b: GearItem | null | undefined): boolean {
  if (!a || !b || a.rarity !== b.rarity || a.name !== b.name || a.base !== b.base) return false;
  if (a.rarity === "Unique") return true;
  const key = (g: GearItem) => g.mods.map((m) => m.text).sort().join("\n");
  return key(a) === key(b);
}

export interface ModRow { label: string; now: string | null; goal: string | null; diff: number | null }
/** Đặt hai món cạnh nhau: dòng cùng loại chung một hàng, cộng dồn nếu một món có hai dòng cùng loại. */
export function compareItems(now: GearItem | null, goal: GearItem | null): ModRow[] {
  type Line = { text: string; nums: number[] };
  const read = (g: GearItem | null) => {
    const m = new Map<string, Line>();
    const add = (text: string) => {
      const k = shape(text), nums = numsOf(text), old = m.get(k);
      if (!old) m.set(k, { text, nums });
      else {
        old.nums = old.nums.map((x, i) => Math.round((x + (nums[i] ?? 0)) * 100) / 100);
        let i = 0;
        old.text = old.text.replace(/\d+(?:\.\d+)?/g, () => String(old.nums[i++]));
      }
    };
    for (const [k, v] of g?.props ?? []) if (/^\d/.test(v)) add(`${k}: ${v}`);
    for (const x of g?.mods ?? []) add(x.text);
    return m;
  };
  const a = read(now), b = read(goal);
  const mean = (n: number[]) => n.reduce((s, x) => s + x, 0) / n.length;
  return [...new Set([...a.keys(), ...b.keys()])].map((k) => {
    const x = a.get(k), y = b.get(k);
    const diff = x && y && x.nums.length ? Math.round((mean(y.nums) - mean(x.nums)) * 10) / 10 : null;
    return { label: k, now: x?.text ?? null, goal: y?.text ?? null, diff };
  });
}

/** Ô nào của mục tiêu đã có đúng món. Jewel so theo món, không theo ổ. */
export function gearProgress(goal: GearItem[], now: GearItem[]): { done: Set<string>; total: number } {
  const done = new Set<string>();
  const jewels = now.filter((g) => g.node != null);
  for (const g of goal) {
    if (g.node != null ? jewels.some((j) => sameItem(j, g)) : now.some((n) => n.slot === g.slot && sameItem(n, g))) done.add(g.slot);
  }
  return { done, total: goal.length };
}

// ---------- hai món cạnh nhau ----------

export interface WornRow { label: string; now: string | null; item: string | null; diff: number | null; unit: string }
/** "+58 to maximum Life" → { name: "maximum Life", value: "58" }. Dòng không có số thì value là dấu có. */
function split(line: string): { name: string; value: string; unit: string } {
  const nums = numsOf(line);
  const unit = /\d%/.test(line) ? "%" : "";
  const name = line.replace(/[+-]?\d+(?:\.\d+)?%?/g, "").replace(/\s+to\s+(?=[A-Z][a-z]+ (Damage|damage))/, " ").replace(/:\s*$/, "").replace(/\s+/g, " ").trim().replace(/^(to|of) /, "");
  return { name, value: nums.length ? nums.join("–") + unit : "✓", unit };
}
/** Hai món cạnh nhau, tách tên chỉ số khỏi con số: dòng cùng loại chung hàng. */
export function pairRows(a: GearItem, b: GearItem): WornRow[] {
  const seen = new Set<string>();
  return compareItems(a, b).map((r) => {
    const x = r.now ? split(r.now) : null, y = r.goal ? split(r.goal) : null;
    const { name, unit } = (y ?? x)!;
    // Có ở một món thôi thì phần chênh chính là cả con số.
    const one = (t: string | null) => { const n = t ? numsOf(t) : []; return n.length ? Math.round((n.reduce((s, v) => s + v, 0) / n.length) * 10) / 10 : null; };
    const diff = r.diff ?? (r.now && r.goal ? null : r.goal ? one(r.goal) : one(r.now) == null ? null : -one(r.now)!);
    // "Armour: 940" (tổng trên món) và "+273 to Armour" (mod) cùng tên: dòng sau giữ nguyên chữ.
    const label = seen.has(name) ? r.label.replace(/#/g, "").replace(/^\+/, "").trim() : name;
    seen.add(name);
    return { label, now: x?.value ?? null, item: y?.value ?? null, diff, unit };
  });
}

// ---------- gem ----------

const key = (s: string) => s.trim().toLowerCase();

export function mainSkillOf(groups: SkillGroup[], isSupport: (name: string) => boolean): string | null {
  return groups.find((g) => g.main)?.gems.find((x) => !isSupport(x.name))?.name ?? null;
}

/** Gem mục tiêu mà nhân vật chưa có, dạng "nhóm:vị trí". Support so trong đúng nhóm có cùng skill. */
export function missingGems(goal: SkillGroup[], now: SkillGroup[], isSupport: (name: string) => boolean): Set<string> {
  const out = new Set<string>();
  const groups = now.filter((g) => g.enabled).map((g) => new Set(g.gems.filter((x) => x.enabled).map((x) => key(x.name))));
  goal.forEach((g, i) => {
    if (!g.enabled) return;
    const main = g.gems.find((x) => !isSupport(x.name));
    // Hai nhóm cùng skill: so với nhóm khớp nhiều support nhất.
    const mine = main && groups.filter((s) => s.has(key(main.name)))
      .sort((a, b) => g.gems.filter((x) => b.has(key(x.name))).length - g.gems.filter((x) => a.has(key(x.name))).length)[0];
    g.gems.forEach((x, j) => { if (x.enabled && !mine?.has(key(x.name))) out.add(`${i}:${j}`); });
  });
  return out;
}

// ---------- cây ----------

export function treeDiff(goal: number[], now: number[]): { missing: number[]; extra: number[] } {
  const g = new Set(goal), n = new Set(now);
  return { missing: goal.filter((x) => !n.has(x)), extra: now.filter((x) => !g.has(x)) };
}

// ---------- chỉ số ----------

export interface StatRow { key: string; now: number | null; goal: number | null; unit: string; bad: boolean }
type Measured = { dps?: number | null; ehp?: number | null; life?: number | null; energyShield?: number | null; spiritFree?: number | null;
  resists: { fire?: number | null; cold?: number | null; lightning?: number | null; chaos?: number | null } };

/** Bảng Bây giờ → Mục tiêu. Mục tiêu chưa đo lại thì lấy số ghi trong plan. */
export function statRows(now: StatSheet | null, goal: StatSheet | null, plan: Measured): StatRow[] {
  const r = (key: string, a: number | null | undefined, b: number | null | undefined, unit = "", bad = false): StatRow =>
    ({ key, now: a ?? null, goal: b ?? null, unit, bad });
  const low = (v: number | null | undefined, min: number) => v != null && v < min;
  const g = goal ?? { ...plan, spiritUnreserved: plan.spiritFree };
  const res = (["fire", "cold", "lightning", "chaos"] as const).map((k) =>
    r(`${k[0].toUpperCase()}${k.slice(1)}`, now?.resists[k], g.resists[k], "%", low(now?.resists[k], k === "chaos" ? 0 : 75)));
  return [
    r("DPS", now?.dps, g.dps), r("EHP", now?.ehp, g.ehp), r("Life", now?.life, g.life), r("Energy Shield", now?.energyShield, g.energyShield),
    ...res, r("Spirit", now?.spiritUnreserved, g.spiritUnreserved, "", low(now?.spiritUnreserved, 0)),
  ].filter((x) => x.now || x.goal || x.unit || x.key === "Spirit");
}
