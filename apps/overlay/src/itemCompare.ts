// So món đang xem với một tin trên chợ, và tra mọi tier của một mod. Không phụ thuộc Vue để test chạy được bằng node.
import type { FreeFamily, FreeMods, GearItem, ParsedItem } from "./api";
import { pairRows } from "./character.ts";

/** `equip`: DPS và phòng thủ ở Quality 20%, cùng tên ở hai bên. */
export interface Side { equip: [string, number][]; lines: string[] }
export interface CmpRow { label: string; mine: string | null; theirs: string | null; diff: number | null; unit: string; /** Tin này hơn hay kém món đang xem; rỗng = bằng hoặc không rõ tốt xấu. */ tone: "up" | "down" | "" }

const plain = (s: string) => s.toLowerCase().replace(/[+-]?\d+(\.\d+)?/g, "#").replace(/\s+/g, " ").trim();
const IN_DPS = /^(#% increased (physical damage|attack speed)|adds # to # (physical|fire|cold|lightning|chaos) damage)$/;
const IN_DEFENCE = /^(#% increased |# to )(armour|evasion rating|evasion|(maximum )?energy shield)((, | and )(armour|evasion rating|evasion|(maximum )?energy shield))*$/;

/** Dòng chữ của món, đủ mọi loại mod. */
export const itemTexts = (item: ParsedItem): string[] =>
  item.mods.length ? item.mods.flatMap((m) => m.text) : [...item.enchants, ...item.runes, ...item.implicits, ...item.explicits, ...item.crafted];

/** Vũ khí chỉ có một loại sát thương thì bản nháp không có dòng tổng, còn chợ luôn ghi tổng. */
function withTotal(s: Side): Side {
  const dps = s.equip.filter(([k]) => /DPS$/.test(k));
  return !dps.length || dps.some(([k]) => k === "Total DPS") ? s : { ...s, equip: [...s.equip, ["Total DPS", dps.reduce((n, [, v]) => n + v, 0)]] };
}

export function compareSides(a: Side, b: Side): CmpRow[] {
  const mine = withTotal(a), theirs = withTotal(b);
  const equip = [...mine.equip, ...theirs.equip].map(([k]) => k);
  // Mod đã nằm trong DPS hoặc phòng thủ: so con số cuối là đủ, đếm thêm từng mod là đếm hai lần.
  const drop = equip.some((k) => /DPS$/.test(k)) ? IN_DPS : equip.length ? IN_DEFENCE : null;
  const gear = (s: Side) => ({
    props: s.equip.map(([k, v]) => [k, String(v)]),
    mods: s.lines.filter((l) => !drop?.test(plain(l))).map((text) => ({ kind: "explicit", text })),
  }) as unknown as GearItem;
  return pairRows(gear(mine), gear(theirs)).map((r) => {
    // Dòng kiểu "reduced…", "less…" thì tăng chưa chắc là tốt: để trung tính.
    const vague = /\b(reduced|less|taken|requirements?)\b/i.test(r.label);
    // Hơn kém của vũ khí tính theo Total DPS; hai dòng còn lại chỉ để xem.
    const part = /^(Physical|Elemental) DPS$/.test(r.label);
    // Chợ làm tròn min, max của sát thương trước khi tính DPS nên cùng một món vẫn lệch 1 (chợ 103, app 104).
    const same = r.now === r.item || (equip.includes(r.label) && r.now && r.item && Math.abs(r.diff ?? 2) <= 1);
    const tone = same || vague || part ? "" : r.diff ? (r.diff > 0 ? "up" : "down") : !r.now ? "up" : !r.item ? "down" : "";
    return { label: r.label, mine: r.now, theirs: r.item, diff: r.diff, unit: r.unit, tone };
  });
}

const tierKey = (s: string) => s.toLowerCase().split("\n").map((l) => l.replace(/\(-?[\d.]+-+[\d.]+\)|[\d.]+/g, "#").replace(/[+-]#/g, "#").replace(/\s+/g, " ").trim()).sort().join("\n");
/** Họ mod có đúng các dòng này trên base đang xem. */
export function familyOf(m: FreeMods, text: string[]): FreeFamily | null {
  const k = tierKey(text.join("\n"));
  return [...m.prefixes, ...m.suffixes].find((f) => f.tiers.some((t) => tierKey(t.text) === k)) ?? null;
}
