// Chấm waystone theo build (spec 28 §6). Hàm thuần.
// Các % ở đây là phép tính từ kháng của build, không phải số pob2; ngưỡng là của app.
import type { StatSheet } from "./api";
import type { MapModMatch } from "./mapMods";

export type Verdict = "run" | "careful" | "skip" | "unknown";
/** note = chỉ để biết, không đổi kết luận */
export type Weight = "note" | "careful" | "skip";
export interface Reason { w: Weight; text: string; mods: string[] }
export interface WaystoneVerdict {
  verdict: Verdict;
  /** nặng nhất đứng đầu */
  reasons: Reason[];
  good: string[];
  unrated: string[];
}

/** Người dùng tự chấm một mod: 1 ổn, 2 cẩn thận, 3 nguy hiểm, 4 bỏ map. */
export type UserRating = 0 | 1 | 2 | 3 | 4;

export const LIMITS = { careful: 25, skip: 70, recoveryCareful: 40, recoverySkip: 60, minorMods: 2 };
/** Regen đáng kể: mỗi giây ≥ 3% Life + ES. */
const REGEN_OK = 0.03;

const ELEMENTS = ["fire", "cold", "lightning"] as const;
type Element = (typeof ELEMENTS)[number] | "chaos";
const LABEL: Record<Element, string> = { fire: "Fire", cold: "Cold", lightning: "Lightning", chaos: "Chaos" };

// id trong data/map-mods.json
const EXTRA: Record<string, Element> = { "026": "fire", "027": "cold", "028": "lightning", "042": "chaos" };
const INC_DAMAGE = "029";
const PEN = "053";
const MAX_RES = "054";
const LESS_RECOVERY = "056";
const ELE_WEAKNESS = "049";
const DELIRIOUS = "201";
/** Từng mod một thì chịu được; từ hai mod trở lên mới đáng lo. */
const MINOR = new Set([
  "013", "030", "031", "037", "038", "040", "043", "044", "045", "046", "047", "048", "050", "051", "052", "055", "057", "060", "205", "206",
]);
/** Quái trâu hơn, không làm mình chết nhanh hơn. */
const TANKY = new Set(["032", "033", "034", "035", "036", "039", "041", "058", "059"]);
const GOOD = new Set([
  "001", "002", "003", "004", "005", "006", "007", "008", "010", "011", "012", "014", "015", "016",
  "017", "018", "019", "020", "021", "022", "023", "024", "025", "202", "203", "204",
]);

const num = (line: string) => Math.abs(Number(line.match(/\d+(?:\.\d+)?/)?.[0] ?? 0));
const pct = (v: number) => Math.round(v);

/** Kháng thật trong map: kẹp vào trần (đã giảm) trước, rồi mới trừ xuyên kháng; phần dư không bù được cho xuyên. */
export function effectiveRes(res: number, overcap: number, maxLoss: number, pen: number): number {
  const cap = overcap > 0 ? res : Math.max(75, res);
  return Math.min(res + overcap, cap - maxLoss) - pen;
}

export function rateWaystone(
  mods: MapModMatch[], stats: StatSheet | null, opts: { user?: (id: string) => UserRating; unmatched?: string[] } = {},
): WaystoneVerdict {
  const user = opts.user ?? (() => 0);
  const reasons: Reason[] = [];
  const good: string[] = [];
  const unrated = [...(opts.unmatched ?? [])];
  const live: MapModMatch[] = [];
  for (const m of mods) {
    const r = user(m.id);
    if (r === 4) reasons.push({ w: "skip", text: `Bạn đánh dấu bỏ map: ${m.short}`, mods: [m.id] });
    else if (r === 2 || r === 3) reasons.push({ w: "careful", text: `Bạn đánh dấu ${r === 3 ? "nguy hiểm" : "cẩn thận"}: ${m.short}`, mods: [m.id] });
    else if (r === 0) live.push(m); // 1 = người dùng thấy ổn: bỏ qua luật
  }

  const sum = (id: string) => live.filter((m) => m.id === id).reduce((s, m) => s + num(m.line), 0);
  const incDamage = sum(INC_DAMAGE), pen = sum(PEN), maxLoss = sum(MAX_RES), recovery = sum(LESS_RECOVERY);
  const extras = live.filter((m) => EXTRA[m.id]);
  const needsBuild = incDamage > 0 || pen > 0 || maxLoss > 0 || recovery > 0 || extras.length > 0;

  if (stats) {
    const eff = (e: Element) => effectiveRes(stats.resists[e] ?? 0, stats.overcap[e] ?? 0, maxLoss, e === "chaos" ? 0 : pen);
    const weigh = (more: number): Weight => (more >= LIMITS.skip ? "skip" : more >= LIMITS.careful ? "careful" : "note");
    const inc = 1 + incDamage / 100;

    const extra = extras.reduce((s, m) => s + (num(m.line) * (100 - eff(EXTRA[m.id]))) / 100, 0);
    if (extras.length || incDamage) {
      const more = (inc * (1 + extra / 100) - 1) * 100;
      const names = extras.map((m) => `${LABEL[EXTRA[m.id]]} (Resistance ${pct(eff(EXTRA[m.id]))}%)`).join(", ");
      reasons.push({
        w: weigh(more),
        text: `Đòn của quái đau thêm khoảng ${pct(more)}%${names ? `: thêm ${names}` : ""}`,
        mods: live.filter((m) => m.id === INC_DAMAGE || EXTRA[m.id]).map((m) => m.id),
      });
    }
    if (pen || maxLoss) {
      const list = (maxLoss ? [...ELEMENTS, "chaos" as const] : [...ELEMENTS]).map((e) => {
        const base = stats.resists[e] ?? 0;
        return { e, r: eff(e), more: ((100 - eff(e)) / Math.max(1, 100 - base) - 1) * 100 };
      });
      const worst = list.reduce((a, b) => (b.more > a.more ? b : a));
      const more = (inc * (1 + worst.more / 100) - 1) * 100;
      reasons.push({
        w: weigh(more),
        text: `${LABEL[worst.e]} Resistance còn ${pct(worst.r)}%: đòn ${LABEL[worst.e]} đau thêm khoảng ${pct(more)}%`,
        mods: live.filter((m) => m.id === PEN || m.id === MAX_RES).map((m) => m.id),
      });
    }
    if (recovery) {
      const pool = (stats.life ?? 0) + (stats.energyShield ?? 0);
      const regen = pool > 0 && (stats.lifeRegen ?? 0) / pool >= REGEN_OK;
      const w: Weight = recovery >= LIMITS.recoverySkip && !regen ? "skip" : recovery >= LIMITS.recoveryCareful ? "careful" : "note";
      reasons.push({ w, text: `Hồi Life và ES chậm đi ${pct(recovery)}%`, mods: [LESS_RECOVERY] });
    }
  }

  if (live.some((m) => m.id === ELE_WEAKNESS)) {
    const low = stats && ELEMENTS.some((e) => (stats.overcap[e] ?? 0) <= 0);
    reasons.push({ w: "careful", text: low ? "Elemental Weakness: Resistance của bạn không có phần dư" : "Elemental Weakness: trừ Resistance theo đợt", mods: [ELE_WEAKNESS] });
  }
  if (live.some((m) => m.id === DELIRIOUS)) {
    reasons.push({ w: "careful", text: "Có Delirium: quái khó hơn, thưởng thêm", mods: [DELIRIOUS] });
  }
  const minor = live.filter((m) => MINOR.has(m.id));
  if (minor.length) {
    reasons.push({
      w: minor.length >= LIMITS.minorMods ? "careful" : "note",
      text: minor.map((m) => m.short).join(" · "),
      mods: minor.map((m) => m.id),
    });
  }
  const tanky = live.filter((m) => TANKY.has(m.id));
  if (tanky.length) reasons.push({ w: "note", text: `Quái trâu hơn: ${tanky.map((m) => m.short).join(" · ")}`, mods: tanky.map((m) => m.id) });

  const known = new Set([...MINOR, ...TANKY, ...GOOD, ...Object.keys(EXTRA), INC_DAMAGE, PEN, MAX_RES, LESS_RECOVERY, ELE_WEAKNESS, DELIRIOUS]);
  for (const m of live) {
    if (GOOD.has(m.id)) good.push(m.short);
    else if (!known.has(m.id)) unrated.push(m.line);
  }

  const order: Record<Weight, number> = { skip: 0, careful: 1, note: 2 };
  reasons.sort((a, b) => order[a.w] - order[b.w]);
  const top = reasons[0]?.w;
  const verdict: Verdict = top === "skip" ? "skip" : needsBuild && !stats ? "unknown" : top === "careful" ? "careful" : "run";
  return { verdict, reasons, good, unrated };
}
