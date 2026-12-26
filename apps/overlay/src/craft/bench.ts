// Bàn craft từng bước (spec 39 §2b): món, các cách craft và luật chọn mod. Hàm thuần, có test.
// Mod nào ra được và tỉ lệ bao nhiêu do pob2 trả lời (`craft_look`); ở đây chỉ có luật ghi trên chính currency.
// Câu mô tả currency: PoE2 Wiki, lấy 25/12/2026. Omen nào pob2 mô phỏng được: `pob2 craft omens`.
import essences from "../data/craft-essences.json" with { type: "json" };
import type { ParsedItem } from "../api";

export interface BMod {
  /** Dòng mod; mod app vừa thêm còn khoảng số "(41-45)", mod đọc từ món là số thật. */
  text: string;
  prefix: boolean;
  /** Rỗng = pob2 không nhận ra mod. */
  family: string;
  tier: number | null;
  /** Level mod (Omen of Whittling bỏ mod level thấp nhất). */
  level: number;
  fractured?: boolean;
  desecrated?: boolean;
  crafted?: boolean;
  /** Vừa thêm ở bước cuối. */
  fresh?: boolean;
}
export interface BItem {
  itemClass: string;
  rarity: "Normal" | "Magic" | "Rare";
  name: string | null;
  base: string;
  ilvl: number;
  quality: number;
  sockets: number;
  runes: string[];
  implicits: string[];
  /** Enchant, gồm "Allocates …" của Instill. */
  enchants: string[];
  mods: BMod[];
  maxPrefixes: number;
  maxSuffixes: number;
  corrupted: boolean;
}
/** Một lần đi: tên cách craft, omen, mod mất và mod thêm, giá (null = chưa có giá). */
export interface BStep { id: string; omens: string[]; lost: string[]; got: string[]; ex: number | null; note?: string }

export type Group = "orb" | "essence" | "bone" | "quality" | "socket" | "instill";
export type Kind = "add" | "alchemy" | "swap" | "remove" | "divine" | "fracture" | "vaal" | "essence" | "perfect" | "bone" | "quality" | "socket" | "rune" | "instill";
export interface Method { id: string; group: Group; kind: Kind; does: string; /** Mod mới tối thiểu level này. */ floor?: number; /** Essence: mod nó thêm là Prefix hay Suffix. */ prefix?: boolean }

const grade = (name: string, kind: Kind, does: string, floors: [number, number]): Method[] => [
  { id: name, group: "orb", kind, does },
  { id: `Greater ${name}`, group: "orb", kind, does, floor: floors[0] },
  { id: `Perfect ${name}`, group: "orb", kind, does, floor: floors[1] },
];
export const ORBS: Method[] = [
  ...grade("Orb of Transmutation", "add", "Món Normal thành Magic, thêm 1 mod", [44, 70]),
  ...grade("Orb of Augmentation", "add", "Thêm 1 mod cho món Magic", [44, 70]),
  ...grade("Regal Orb", "add", "Món Magic thành Rare, thêm 1 mod", [35, 50]),
  { id: "Orb of Alchemy", group: "orb", kind: "alchemy", does: "Thành Rare với 4 mod mới, mod cũ mất hết" },
  ...grade("Exalted Orb", "add", "Thêm 1 mod cho món Rare", [35, 50]),
  ...grade("Chaos Orb", "swap", "Bỏ 1 mod ngẫu nhiên, thêm 1 mod mới", [35, 50]),
  { id: "Orb of Annulment", group: "orb", kind: "remove", does: "Bỏ 1 mod ngẫu nhiên" },
  { id: "Fracturing Orb", group: "orb", kind: "fracture", does: "Khoá 1 mod ngẫu nhiên, không mất và không đổi được nữa" },
  { id: "Divine Orb", group: "orb", kind: "divine", does: "Roll lại số của mọi mod, tier giữ nguyên" },
  { id: "Vaal Orb", group: "orb", kind: "vaal", does: "Kết quả ngẫu nhiên, thành Corrupted, không craft tiếp được" },
];

const ARMOUR = ["Helmets", "Body_Armours", "Gloves", "Boots", "Shields", "Bucklers", "Foci"];
const JEWELLERY = ["Rings", "Amulets", "Belts"];
/** Không có socket và không nhận Whetstone, Scrap, Etcher. */
const NO_SOCKET = [...JEWELLERY, "Quivers", "Jewels"];
/** Waystone, Tablet, Flask, Charm… có luật riêng, chưa làm. */
export const supported = (itemClass: string) => !/Waystone|Tablet|Flask|Charm|Relic|Gem|Currency|Key|Fragment/i.test(itemClass);
const CASTER = ["Wands", "Staves", "Sceptres"];
const BIG = ["Body_Armours", "Two_Hand_Swords", "Two_Hand_Axes", "Two_Hand_Maces", "Bows", "Crossbows", "Staves", "Quarterstaves", "Talismans"];
export const classKey = (c: string) => c.replace(/\s+/g, "_");
/** Khoá của bảng essence: Buckler dùng chung với Shield. */
const essenceKey = (c: string) => (classKey(c) === "Bucklers" ? "Shields" : classKey(c));

/** Essence cho đúng loại đồ này; mô tả là chính dòng mod nó thêm. */
export function essencesFor(itemClass: string): (Method & { prefix: boolean })[] {
  const k = essenceKey(itemClass);
  return Object.entries(essences.essences as unknown as Record<string, Record<string, [string, string, number]>>).flatMap(([id, by]) => {
    const e = by[k];
    return e ? [{ id, group: "essence" as const, kind: e[2] ? ("perfect" as const) : ("essence" as const), does: e[1], prefix: e[0] === "P" }] : [];
  });
}
export function bonesFor(itemClass: string): Method[] {
  const k = classKey(itemClass);
  if (k === "Jewels") return [{ id: "Preserved Cranium", group: "bone", kind: "bone", does: "Thêm 1 mod Desecrated, lộ ra ở Well of Souls" }];
  const bone = JEWELLERY.includes(k) ? "Collarbone" : ARMOUR.includes(k) ? "Rib" : "Jawbone";
  const does = "Thêm 1 mod Desecrated, lộ ra ở Well of Souls";
  return [
    { id: `Gnawed ${bone}`, group: "bone", kind: "bone", does: `${does}. Chỉ cho món ilvl 64 trở xuống` },
    { id: `Preserved ${bone}`, group: "bone", kind: "bone", does },
    { id: `Ancient ${bone}`, group: "bone", kind: "bone", does, floor: 40 },
  ];
}
export function qualityFor(itemClass: string): Method[] {
  const k = classKey(itemClass);
  if (NO_SOCKET.includes(k)) return [];
  const id = ARMOUR.includes(k) ? "Armourer's Scrap" : CASTER.includes(k) ? "Arcanist's Etcher" : "Blacksmith's Whetstone";
  return [{ id, group: "quality", kind: "quality", does: "Đưa Quality lên 20%, mỗi viên tăng một ít" }];
}
export const ARTIFICER: Method = { id: "Artificer's Orb", group: "socket", kind: "socket", does: "Thêm 1 Augment Socket" };
export const maxSockets = (itemClass: string) => {
  const k = classKey(itemClass);
  return NO_SOCKET.includes(k) ? 0 : BIG.includes(k) ? 2 : 1;
};
/** Nhóm hiệu ứng của rune hợp với loại đồ (tên nhóm như ExileDB ghi). */
export function runeSlots(itemClass: string): string[] {
  const k = classKey(itemClass);
  if (ARMOUR.includes(k)) return ["Armour", itemClass, itemClass.replace(/s$/, ""), "All Equipment"];
  return [CASTER.includes(k) ? "Wand or Staff" : "Martial Weapon", itemClass, itemClass.replace(/s$/, ""), "All Equipment"];
}

export interface Omen { id: string; does: string; prefix?: boolean }
const sides = (word: string, does: [string, string]): Omen[] => [
  { id: `Omen of Sinistral ${word}`, does: does[0], prefix: true }, { id: `Omen of Dextral ${word}`, does: does[1], prefix: false },
];
const ADD: [string, string] = ["thêm Prefix", "thêm Suffix"], DROP: [string, string] = ["bỏ Prefix", "bỏ Suffix"];
const WHITTLING = "Omen of Whittling", LIGHT = "Omen of Light", GREATER_EXALT = "Omen of Greater Exaltation", GREATER_ANNUL = "Omen of Greater Annulment";
export function omensFor(m: Method, itemClass: string): Omen[] {
  switch (m.kind) {
    case "swap": return [...sides("Erasure", DROP), { id: WHITTLING, does: "level thấp nhất" }];
    case "remove": return [...sides("Annulment", DROP), { id: GREATER_ANNUL, does: "bỏ 2 mod" }, { id: LIGHT, does: "bỏ mod Desecrated" }];
    case "perfect": return sides("Crystallisation", DROP);
    case "add": return /Exalted Orb$/.test(m.id) ? [...sides("Exaltation", ADD), { id: GREATER_EXALT, does: "thêm 2 mod" }] : [];
    case "bone": return [
      ...sides("Necromancy", ADD),
      ...(ARMOUR.includes(classKey(itemClass)) ? [] : [
        { id: "Omen of the Sovereign", does: "có mod Ulaman" }, { id: "Omen of the Liege", does: "có mod Amanamu" },
        { id: "Omen of the Blackblooded", does: "có mod Kurgal" },
      ]),
      { id: "Omen of Abyssal Echoes", does: "đổi lựa chọn 1 lần" },
    ];
    default: return [];
  }
}
/** Bật một omen thì tắt omen trái ngược: hai bên Prefix/Suffix, hoặc hai chúa Abyss. */
export function toggleOmen(on: string[], id: string, list: Omen[]): string[] {
  if (on.includes(id)) return on.filter((x) => x !== id);
  const lord = (x: string) => /Sovereign|Liege|Blackblooded/.test(x);
  const side = (x: string) => list.find((o) => o.id === x)?.prefix;
  return [...on.filter((x) => !(side(x) !== undefined && side(id) !== undefined) && !(lord(x) && lord(id))), id];
}

const count = (it: BItem, prefix: boolean) => it.mods.filter((m) => m.prefix === prefix).length;
const cap = (it: BItem, prefix: boolean) => (it.rarity === "Rare" ? (prefix ? it.maxPrefixes : it.maxSuffixes) : it.rarity === "Magic" ? 1 : 0);
/** Còn trống mấy Prefix / Suffix ở độ hiếm hiện tại. */
export const open = (it: BItem, prefix: boolean) => Math.max(0, cap(it, prefix) - count(it, prefix));

/** Vì sao cách này không dùng được trên món; null = dùng được. */
export function blocked(it: BItem, m: Method): string | null {
  if (it.corrupted && m.kind !== "rune") return "Món đã Corrupted";
  if (m.id === "Essence of the Abyss") return "pob2 chưa đọc lại được mod này nên chưa mô phỏng";
  const rare = it.rarity === "Rare" ? null : "Cần món Rare";
  const removable = it.mods.some((x) => !x.fractured) ? null : it.mods.length ? "Mọi mod đều đã Fractured" : "Món chưa có mod nào";
  const noRoom = open(it, true) + open(it, false) ? null : `Đã đủ ${it.mods.length} mod`;
  switch (m.kind) {
    case "add":
      if (/Transmutation$/.test(m.id)) return it.rarity === "Normal" ? null : "Cần món Normal";
      if (/Augmentation$/.test(m.id)) return it.rarity === "Magic" ? noRoom : "Cần món Magic";
      if (/Regal Orb$/.test(m.id)) return it.rarity === "Magic" ? null : "Cần món Magic";
      return rare ?? noRoom;
    case "alchemy": return it.rarity === "Rare" ? "Cần món Normal hoặc Magic" : null;
    case "swap": return rare ?? removable;
    case "remove": return it.rarity === "Normal" ? "Món chưa có mod nào" : removable;
    case "divine": return it.mods.length ? null : "Món chưa có mod nào";
    case "fracture":
      if (rare) return rare;
      if (it.mods.some((x) => x.fractured)) return "Món đã có mod Fractured";
      return it.mods.filter((x) => !x.desecrated).length >= 4 ? null : "Cần ít nhất 4 mod, không tính Desecrated";
    case "essence": return it.rarity === "Magic" ? null : "Cần món Magic";
    case "perfect": return rare ?? (it.mods.some((x) => x.crafted) ? "Món đã có mod Crafted" : removable);
    case "bone":
      if (rare) return rare;
      if (it.mods.some((x) => x.desecrated)) return "Món đã có mod Desecrated";
      if (/^Gnawed/.test(m.id) && it.ilvl > 64) return "Chỉ cho món ilvl 64 trở xuống";
      return noRoom && "Đã đủ mod, chưa rõ game bỏ mod nào nên không mô phỏng";
    case "quality": return it.quality >= 20 ? "Đã 20% Quality" : null;
    case "socket": return it.sockets >= maxSockets(it.itemClass) ? "Đã đủ socket" : null;
    case "rune": return it.sockets ? null : "Món chưa có socket";
    case "instill": return classKey(it.itemClass) === "Amulets" ? null : "Chỉ cho Amulet";
    default: return null;
  }
}

/** Mod có thể bị bỏ (hay bị khoá, với Fracturing Orb) và tỉ lệ từng mod: game ghi "a random modifier" nên chia đều. */
export function removable(it: BItem, m: Method, omens: string[], forcedPrefix?: boolean): Map<number, number> {
  let ix = it.mods.flatMap((x, i) => (x.fractured || (m.kind === "fracture" && x.desecrated) ? [] : [i]));
  const side = omens.some((o) => / Sinistral /.test(o)) ? true : omens.some((o) => / Dextral /.test(o)) ? false : null;
  if (side !== null) ix = ix.filter((i) => it.mods[i].prefix === side);
  // Perfect Essence: bên của mod chắc chắn đang đầy thì phải bỏ một mod bên đó mới có chỗ.
  if (forcedPrefix !== undefined && open(it, forcedPrefix) === 0) ix = ix.filter((i) => it.mods[i].prefix === forcedPrefix);
  if (omens.includes(LIGHT)) ix = ix.filter((i) => it.mods[i].desecrated);
  if (omens.includes(WHITTLING) && ix.length) {
    const low = Math.min(...ix.map((i) => it.mods[i].level));
    ix = ix.filter((i) => it.mods[i].level === low);
  }
  return new Map(ix.map((i) => [i, 1 / ix.length]));
}
/** Omen đang bật làm cách này không đi tiếp được trên món; null = được. `blocked` chỉ xét món, chưa xét omen. */
export function stuck(it: BItem, m: Method, omens: string[]): string | null {
  if (["swap", "remove", "perfect"].includes(m.kind)) return removable(it, m, omens, m.kind === "perfect" ? m.prefix : undefined).size ? null : "Không mod nào trên món hợp với omen đang bật.";
  if (m.kind !== "add" && m.kind !== "bone") return null;
  const side = omens.some((o) => / Sinistral /.test(o)) ? true : omens.some((o) => / Dextral /.test(o)) ? false : null;
  if (side === null) return null;
  const room = open(it, side), name = side ? "Prefix" : "Suffix";
  if (!room) return `Món đã đủ ${name}, omen này không thêm được mod.`;
  // PoE2 Wiki (25/12/2026): cả hai mod đều phải cùng bên; bên đó còn một chỗ thì ra sao chưa có nguồn nào ghi.
  return omens.includes(GREATER_EXALT) && room < 2 ? `Chỉ còn 1 chỗ ${name}. Chưa rõ game xử lý hai omen này ra sao nên không mô phỏng.` : null;
}
/** Bỏ mấy mod và thêm mấy mod trong một lần dùng. */
export function plan(it: BItem, m: Method, omens: string[]): { drop: number; add: number } {
  const room = open(it, true) + open(it, false);
  switch (m.kind) {
    case "add": return { drop: 0, add: omens.includes(GREATER_EXALT) ? Math.min(2, room) : 1 };
    case "alchemy": return { drop: 0, add: 4 };
    case "swap": case "perfect": return { drop: 1, add: 1 };
    case "remove": return { drop: omens.includes(GREATER_ANNUL) ? Math.min(2, removable(it, m, omens).size) : 1, add: 0 };
    case "essence": case "bone": return { drop: 0, add: 1 };
    case "fracture": return { drop: 1, add: 0 };
    default: return { drop: 0, add: 0 };
  }
}

/** Câu hỏi gửi pob2 cho mod kế tiếp: Chaos sau khi biết mod mất thì giống Exalted cùng bậc trên món còn lại. */
export function ask(it: BItem, m: Method, omens: string[], dropped: boolean): { item: BItem; lever: string; omens: string[] } {
  const g = /^(Greater|Perfect) /.exec(m.id)?.[0] ?? "";
  if (m.kind === "alchemy") return { item: { ...it, rarity: "Rare" }, lever: "Exalted Orb", omens: [] };
  if (m.kind === "swap") return dropped ? { item: it, lever: `${g}Exalted Orb`, omens: [] } : { item: it, lever: m.id, omens };
  if (m.kind === "add") return { item: it, lever: m.id, omens: omens.filter((o) => o !== GREATER_EXALT) };
  return { item: it, lever: m.id, omens: m.kind === "perfect" ? [] : omens.filter((o) => o !== "Omen of Abyssal Echoes") };
}

/** Món sau khi dùng: độ hiếm mới. */
export function upgraded(it: BItem, m: Method): BItem {
  if (/Transmutation$/.test(m.id)) return { ...it, rarity: "Magic" };
  if (m.kind === "alchemy") return { ...it, rarity: "Rare", mods: [] };
  if (/Regal Orb$/.test(m.id) || m.kind === "essence") return { ...it, rarity: "Rare" };
  return it;
}

/** "+(41-45)% to Cold Resistance" → số giữa khoảng, làm tròn xuống như pob2 (`mid_roll`). */
export const midRoll = (t: string) =>
  t.replace(/\((-?[\d.]+)[-–](-?[\d.]+)\)/g, (_, a: string, b: string) => {
    const v = (Number(a) + Number(b)) / 2;
    return a.includes(".") || b.includes(".") ? String(Math.floor(v * 10) / 10) : String(Math.floor(v));
  });

/** Viết món thành chữ như Ctrl+C trong game, để pob2 đọc. */
export function toText(it: BItem): string {
  const block = (xs: string[]) => (xs.length ? ["--------", ...xs] : []);
  const mods = it.mods.flatMap((m) => midRoll(m.text).split("\n").map((l) => l + (m.fractured ? " (fractured)" : m.desecrated ? " (desecrated)" : m.crafted ? " (crafted)" : "")));
  return [
    `Item Class: ${it.itemClass}`, `Rarity: ${it.rarity}`, ...(it.rarity === "Rare" ? [it.name ?? "Bench Craft"] : []), it.base,
    ...block(it.quality ? [`Quality: +${it.quality}% (augmented)`] : []),
    ...block(it.sockets ? [`Sockets: ${Array(it.sockets).fill("S").join(" ")}`] : []),
    ...block([`Item Level: ${it.ilvl}`]),
    ...block(it.runes.flatMap((r) => r.split("\n")).map((r) => `${r} (rune)`)),
    ...block(it.enchants.map((r) => `${r} (enchant)`)),
    ...block(it.implicits.map((r) => `${r} (implicit)`)),
    ...block(mods),
    ...block(it.corrupted ? ["Corrupted"] : []),
  ].join("\n") + "\n";
}

/** Ghép món đọc từ clipboard (phần chung) với mod do pob2 nhận ra. */
export function fromParsed(p: ParsedItem, r: { base: string; ilvl: number; maxPrefixes: number; maxSuffixes: number; mods: BMod[] }): BItem {
  // Món Magic thì pob2 trả giới hạn 1/1; giới hạn khi lên Rare là 3/3, jewel 2/2.
  const max = /^Jewels$/.test(p.itemClass) ? 2 : 3;
  // Rune nhiều dòng trên món một socket vẫn là một viên.
  const sockets = (p.sockets ?? "").split(/\s+/).filter(Boolean).length, runes = sockets === 1 && p.runes.length > 1 ? [p.runes.join("\n")] : p.runes;
  const rarity = p.rarity === "Magic" || p.rarity === "Rare" ? p.rarity : "Normal";
  return {
    itemClass: p.itemClass, rarity, name: rarity === "Rare" ? p.name ?? null : null, base: r.base || p.baseType || "", ilvl: p.itemLevel ?? r.ilvl,
    quality: p.quality ?? 0, sockets, runes, implicits: p.implicits, enchants: p.enchants,
    mods: r.mods, maxPrefixes: rarity === "Rare" ? r.maxPrefixes : max, maxSuffixes: rarity === "Rare" ? r.maxSuffixes : max, corrupted: p.corrupted,
  };
}
export const blank = (itemClass: string, base: string, ilvl: number): BItem =>
  ({ itemClass, rarity: "Normal", name: null, base, ilvl, quality: 0, sockets: 0, runes: [], implicits: [], enchants: [], mods: [], maxPrefixes: 3, maxSuffixes: 3, corrupted: false });

/** Tổng tiền; `missing` = số bước chưa có giá. */
export const total = (steps: BStep[]) => ({ ex: steps.reduce((a, s) => a + (s.ex ?? 0), 0), missing: steps.filter((s) => s.ex === null).length });

/** Emotion theo thứ tự → passive nhận được; thiếu ô nào thì liệt kê mọi passive còn khớp. */
export function byRecipe<T extends { recipe: string[] }>(list: T[], slots: (string | null)[]): T[] {
  return slots.some(Boolean) ? list.filter((a) => slots.every((s, i) => !s || a.recipe[i] === s)) : [];
}
