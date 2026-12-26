// Hàm thuần lọc "Tìm hiệu ứng" (spec 36 §5). Có test ở test/effects.test.mjs.
import type { EffectItem } from "./api";
import { fold } from "./search/match.ts";

export type EffectKind = "augment" | "unique";
export interface EffectQuery { q: string; kind: EffectKind; slot: string; maxEx: number | null; maxLevel: number | null }
export interface EffectLine { text: string; hit: boolean }
/** `choice`: các dòng chỉ được roll một số trong đó. */
export interface EffectHit { item: EffectItem; groups: { slot: string; choice: boolean; lines: EffectLine[] }[] }

export interface SlotOption { id: string; label: string; match: RegExp }
/** Rune: khớp tên nhóm trang bị của từng nhóm dòng; "All Equipment" hợp mọi ô. */
export const AUGMENT_SLOTS: SlotOption[] = [
  { id: "weapon", label: "Vũ khí thường", match: /Martial|^Weapon$|Mace|Bow|Spear|Quarterstaff|Sword|Dagger|Talisman|Trap|All Equipment/ },
  { id: "caster", label: "Wand, Staff, Sceptre", match: /Wand|\bStaff\b|Caster|Sceptre|^Weapon$|All Equipment/ },
  { id: "armour", label: "Mọi Armour", match: /^Armour$|Helmet|Body Armour|Gloves|Boots|Shields|Buckler|Focus|All Equipment/ },
  { id: "helmet", label: "Helmet", match: /^Armour$|Helmet|All Equipment/ },
  { id: "body", label: "Body Armour", match: /^Armour$|Body Armour|All Equipment/ },
  { id: "gloves", label: "Gloves", match: /^Armour$|Gloves|All Equipment/ },
  { id: "boots", label: "Boots", match: /^Armour$|Boots|All Equipment/ },
  { id: "offhand", label: "Shield, Buckler, Focus", match: /^Armour$|Shields|Buckler|Focus|All Equipment/ },
];
/** Unique: khớp ô đồ của món. */
export const UNIQUE_SLOTS: SlotOption[] = [
  { id: "helmet", label: "Helmet", match: /^Helmet$/ },
  { id: "body", label: "Body Armour", match: /^Body Armour$/ },
  { id: "gloves", label: "Gloves", match: /^Gloves$/ },
  { id: "boots", label: "Boots", match: /^Boots$/ },
  { id: "belt", label: "Belt", match: /^Belt$/ },
  { id: "ring", label: "Ring", match: /^Ring$/ },
  { id: "amulet", label: "Amulet", match: /^Amulet$/ },
  { id: "weapon", label: "Weapon", match: /^(Mace|Sword|Axe|Flail|Claw|Dagger|Spear|Bow|Crossbow|Staff|Warstaff|Wand|Sceptre|Talisman)$/ },
  { id: "offhand", label: "Off-hand", match: /^(Shield|Quiver|Focii|Focus|Buckler)$/ },
  { id: "jewel", label: "Jewel", match: /^Jewel$/ },
  { id: "flask", label: "Flask & Charm", match: /^(Flask|Charm)$/ },
];

/** Khoảng roll "(4–6)" của unique thay bằng "#" để tra được bản dịch. */
const RANGE = /\(-?[\d.]+\s*[–-]\s*-?[\d.]+\)/g;

export function filterEffects(
  items: EffectItem[], query: EffectQuery, translate: (line: string) => string | null = () => null,
): { hits: EffectHit[]; unpriced: number } {
  const words = fold(query.q).split(" ").filter(Boolean);
  const has = (s: string) => { const t = fold(s); return words.every((w) => t.includes(w)); };
  const lineHit = (l: string) => words.length > 0 && (has(l) || has(translate(l.replace(RANGE, "#")) ?? ""));
  const unique = query.kind === "unique";
  const slot = (unique ? UNIQUE_SLOTS : AUGMENT_SLOTS).find((s) => s.id === query.slot);
  const hits: EffectHit[] = [];
  let unpriced = 0;
  for (const item of items) {
    if ((item.kind === "Unique") !== unique) continue;
    if (query.maxLevel != null && item.level > query.maxLevel) continue;
    if (unique && slot && !slot.match.test(item.effects[0]?.slot ?? "")) continue;
    const groups = item.effects
      .filter((g) => unique || !slot || slot.match.test(g.slot))
      .map((g) => ({ slot: g.slot, choice: g.slot === "choice", lines: g.lines.map((text) => ({ text, hit: lineHit(text) })) }));
    if (!groups.length || (words.length && !groups.some((g) => g.lines.some((l) => l.hit)))) continue;
    if (query.maxEx != null) {
      if (item.ex == null) { unpriced++; continue; }
      if (item.ex > query.maxEx) continue;
    }
    hits.push({ item, groups });
  }
  // Có giá trước; đang tìm thì rẻ trước, xem tất cả thì đắt trước.
  const dir = words.length ? 1 : -1;
  hits.sort((a, b) =>
    Number(a.item.ex == null) - Number(b.item.ex == null)
    || dir * ((a.item.ex ?? 0) - (b.item.ex ?? 0))
    || a.item.name.localeCompare(b.item.name));
  return { hits, unpriced };
}
