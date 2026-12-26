// Hàm thuần cho bảng Chợ (spec 29). Có test ở test/shop.test.mjs.
import type { ExtraFilter, FilterRow, Offer, QueryDraft, ShopCatalog, ShopStat } from "./api";
import { LANGS } from "./trade.ts";
import { fold, type Entry } from "./search/match.ts";

export type ShopDraft = QueryDraft & { extra: ExtraFilter[]; statMode: "and" | "count"; statMin: number | null };

const off = () => ({ on: false, min: null, max: null });
export function newDraft(): ShopDraft {
  return {
    name: null, typeLine: null, useType: true, category: null, rarity: null, rows: [], ilvl: off(), quality: off(), gemLevel: off(),
    corrupted: null, unmatched: [], status: "available", listed: null, priceCurrency: null, price: off(), collapse: true,
    extra: [], statMode: "and", statMin: null,
  };
}
/** Draft đã lưu (localStorage, theo dõi giá cũ) có thể thiếu trường mới. */
export function fillDraft(saved: Partial<QueryDraft> | null | undefined): ShopDraft {
  return { ...newDraft(), ...JSON.parse(JSON.stringify(saved ?? {})) };
}

// ---- Loại đồ ----
/** Tên hiển thị là tiếng Anh như trong game; `vi` để giải thích khi rê chuột và để tìm bằng tiếng Việt. */
export interface ItemType { id: string; label: string; vi: string }
const t = (id: string, vi: string, label: string): ItemType => ({ id, label, vi });
export const GROUPS: { id: string; label: string; vi: string; types: ItemType[] }[] = [
  {
    id: "weapon", label: "Weapon", vi: "Vũ khí", types: [
      t("weapon.onemace", "Chuỳ 1 tay", "One Hand Mace"), t("weapon.twomace", "Chuỳ 2 tay", "Two Hand Mace"),
      t("weapon.onesword", "Kiếm 1 tay", "One Hand Sword"), t("weapon.twosword", "Kiếm 2 tay", "Two Hand Sword"),
      t("weapon.oneaxe", "Rìu 1 tay", "One Hand Axe"), t("weapon.twoaxe", "Rìu 2 tay", "Two Hand Axe"),
      t("weapon.spear", "Giáo", "Spear"), t("weapon.warstaff", "Côn", "Quarterstaff"), t("weapon.flail", "Chuỳ xích", "Flail"),
      t("weapon.dagger", "Dao găm", "Dagger"), t("weapon.claw", "Vuốt", "Claw"), t("weapon.bow", "Cung", "Bow"),
      t("weapon.crossbow", "Nỏ", "Crossbow"), t("weapon.talisman", "Bùa thú", "Talisman"), t("weapon.wand", "Đũa phép", "Wand"),
      t("weapon.sceptre", "Quyền trượng", "Sceptre"), t("weapon.staff", "Gậy phép", "Staff"),
    ],
  },
  {
    id: "armour", label: "Armour", vi: "Giáp, khiên, ống tên", types: [
      t("armour.helmet", "Mũ", "Helmet"), t("armour.chest", "Áo giáp", "Body Armour"), t("armour.gloves", "Găng", "Gloves"),
      t("armour.boots", "Giày", "Boots"), t("armour.shield", "Khiên", "Shield"), t("armour.buckler", "Khiên tròn", "Buckler"),
      t("armour.focus", "Pháp khí tay trái", "Focus"), t("armour.quiver", "Ống tên", "Quiver"),
    ],
  },
  {
    id: "accessory", label: "Jewellery", vi: "Nhẫn, dây chuyền, thắt lưng", types: [
      t("accessory.ring", "Nhẫn", "Ring"), t("accessory.amulet", "Dây chuyền", "Amulet"), t("accessory.belt", "Thắt lưng", "Belt"),
    ],
  },
  { id: "jewel", label: "Jewel", vi: "Ngọc gắn cây passive", types: [t("jewel", "Ngọc gắn cây passive", "Jewel")] },
  { id: "gem", label: "Gem", vi: "Ngọc kỹ năng", types: [t("gem.activegem", "Ngọc kỹ năng", "Skill Gem"), t("gem.supportgem", "Ngọc hỗ trợ", "Support Gem")] },
  {
    id: "flask", label: "Flask/Charm", vi: "Bình máu, bình mana, bùa", types: [
      t("flask.life", "Bình máu", "Life Flask"), t("flask.mana", "Bình mana", "Mana Flask"), t("flask.charm", "Bùa", "Charm"),
    ],
  },
  { id: "map", label: "Waystone/Tablet", vi: "Map và bia đá endgame", types: [t("map.waystone", "Map", "Waystone"), t("map.tablet", "Bia đá", "Tablet")] },
];
export const groupOf = (category: string | null) => (category ? category.split(".")[0] : null);
export const typeLabel = (category: string | null) => GROUPS.flatMap((g) => g.types).find((x) => x.id === category)?.label ?? category;

// ---- Gợi ý tên món ----
export interface ItemPick {
  label: string;
  sub: string;
  group: string;
  name: string | null;
  typeLine: string | null;
  category: string | null;
}

export function buildItemIndex(items: ShopCatalog["items"]): Entry<ItemPick>[] {
  const out: Entry<ItemPick>[] = GROUPS.flatMap((g) =>
    g.types.map((x) => ({
      name: fold(x.label), body: fold(`${x.vi} ${g.label} ${g.vi}`), prio: 0,
      item: { label: x.label, sub: "loại đồ", group: g.id, name: null, typeLine: null, category: x.id },
    })),
  );
  // Gõ tên tiếng Việt cũng phải xếp hạng như tên.
  for (const g of GROUPS) for (const x of g.types) out.push({ ...out.find((e) => e.item.category === x.id)!, name: fold(x.vi) });
  const seen = new Set<string>();
  for (const [group, type, name] of items) {
    const key = `${name ?? ""}|${type}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push({
      name: fold(name || type), body: name ? fold(type) : "", prio: name ? 1 : 2,
      item: { label: name || type, sub: name ? `unique · ${type}` : "base", group, name: name || null, typeLine: type, category: null },
    });
  }
  return out;
}

/** Trang bị có bản trắng để craft; chọn tên base thì tìm bản trắng, không thì chợ trả toàn đồ Rare. */
const HAS_WHITE = ["weapon", "armour", "accessory"];
export function applyPick(d: QueryDraft, p: ItemPick | null): void {
  d.name = p?.name ?? null;
  d.typeLine = p?.typeLine ?? null;
  d.useType = true;
  d.category = p?.category ?? null;
  d.rarity = p?.typeLine && !p.name && HAS_WHITE.includes(p.group) ? "normal" : null;
}

// ---- Chỉ số ----
export const PSEUDO_STATS: ShopStat[] = [
  { id: "pseudo.pseudo_total_life", text: "+# total maximum Life", type: "pseudo" },
  { id: "pseudo.pseudo_total_elemental_resistance", text: "+#% total Elemental Resistance", type: "pseudo" },
  { id: "pseudo.pseudo_total_chaos_resistance", text: "+#% total Chaos Resistance", type: "pseudo" },
];
const STAT_PRIO: Record<string, number> = { pseudo: 0, explicit: 1, implicit: 2 };

/** "#% increased Attack Speed" → "attack speed": phần người dùng thật sự gõ. */
const statCore = (text: string) => fold(text.replace(/\+?#%?/g, " ")).replace(/^(?:(?:increased|reduced|more|less|total|to|chance) )+/, "");

export function buildStatIndex(stats: ShopStat[], vi: (text: string) => string | null): Entry<ShopStat>[] {
  const have = new Set(stats.map((s) => s.id));
  return [...PSEUDO_STATS.filter((s) => !have.has(s.id)), ...stats].map((s) => {
    const tr = vi(s.text);
    // Câu đầy đủ và câu tiếng Việt nằm ở body: khớp bậc "đủ mọi từ".
    return { name: statCore(s.text) || fold(s.text), body: `${fold(s.text)} ${tr ? fold(tr) : ""}`, prio: STAT_PRIO[s.type] ?? 3, item: s };
  });
}

export function addStat(d: QueryDraft, s: ShopStat): void {
  if (d.rows.some((r) => r.id === s.id)) return;
  const row: FilterRow = {
    key: s.id, text: s.text, id: s.id, option: null, value: null, min: null, max: null, enabled: true, tag: s.type, note: null,
  };
  d.rows.push(row);
}

// ---- Bộ lọc ngoài stats ----
export const EXTRA_LABELS: Record<string, string> = {
  ar: "Armour", ev: "Evasion", es: "Energy Shield", pdps: "pDPS", edps: "eDPS", crit: "Critical Hit Chance", aps: "Attacks per Second",
  lvl: "Requires Level", rune_sockets: "Rune Sockets",
};
export const getExtra = (d: QueryDraft, id: string) => d.extra?.find((x) => x.id === id) ?? null;

/** Đặt min/max của một bộ lọc; cả hai trống thì bỏ (trừ khi `keep`, dùng cho dòng thêm bằng nút). */
export function setExtra(d: QueryDraft, group: ExtraFilter["group"], id: string, k: "min" | "max", v: number | null, keep = false): void {
  const list = (d.extra ??= []);
  let f = list.find((x) => x.id === id);
  if (!f) {
    list.push({ group, id, min: null, max: null, option: null });
    f = list[list.length - 1]; // lấy lại qua mảng: draft reactive thì đây là bản được theo dõi
  }
  f[k] = v;
  if (!keep && f.min == null && f.max == null) removeExtra(d, id);
}
export function removeExtra(d: QueryDraft, id: string): void {
  d.extra = (d.extra ?? []).filter((x) => x.id !== id);
}

// ---- Nút "Hay dùng" ----
export type Chip = { label: string } & ({ stat: ShopStat } | { extra: string });
const stat = (label: string, id: string, text: string): Chip => ({ label, stat: { id, text, type: id.split(".")[0] } });
const extra = (id: string): Chip => ({ label: EXTRA_LABELS[id], extra: id });

const BASIC: Chip[] = [
  { label: "Life", stat: PSEUDO_STATS[0] },
  { label: "Elemental Resistance", stat: PSEUDO_STATS[1] },
  { label: "Chaos Resistance", stat: PSEUDO_STATS[2] },
  stat("Spirit", "explicit.stat_3981240776", "# to Spirit"),
];
const MOVE = stat("Movement Speed", "explicit.stat_2250533757", "#% increased Movement Speed");
const ATTACK_LVL = stat("+Level of Attack Skills", "explicit.stat_3035140377", "# to Level of all Attack Skills");
const SPELL_LVL = stat("+Level of Spell Skills", "explicit.stat_124131830", "# to Level of all Spell Skills");
const CASTER = ["weapon.wand", "weapon.sceptre", "weapon.staff"];

export function chipsFor(category: string | null, group: string | null = groupOf(category)): Chip[] {
  if (group === "weapon") {
    if (category && CASTER.includes(category)) return [SPELL_LVL, BASIC[3]];
    const martial = [extra("pdps"), extra("edps"), extra("crit"), extra("aps"), ATTACK_LVL];
    return category ? martial : [...martial, SPELL_LVL];
  }
  if (group === "armour") return [...BASIC, ...(category === "armour.boots" ? [MOVE] : []), extra("ar"), extra("ev"), extra("es")];
  if (group === null || group === "accessory") return BASIC;
  return [];
}

export const chipOn = (d: QueryDraft, c: Chip) => ("stat" in c ? d.rows.some((r) => r.id === c.stat.id) : !!getExtra(d, c.extra));
export function toggleChip(d: QueryDraft, c: Chip): void {
  if ("stat" in c) {
    if (chipOn(d, c)) d.rows = d.rows.filter((r) => r.id !== c.stat.id);
    else addStat(d, c.stat);
  } else if (chipOn(d, c)) removeExtra(d, c.extra);
  else setExtra(d, "equipment_filters", c.extra, "min", null, true);
}

// ---- Đổi currency ----
const round = (n: number) => Math.round(n * 10000) / 10000;
/** Phải trả bao nhiêu cho 1 đơn vị nhận về. */
export const rate = (o: Pick<Offer, "payAmount" | "getAmount">) => o.payAmount / o.getAmount;
export const maxLots = (o: Pick<Offer, "stock" | "getAmount">) => Math.max(1, Math.floor(o.stock / o.getAmount));
export const clampLots = (o: Pick<Offer, "stock" | "getAmount">, n: number) => Math.min(maxLots(o), Math.max(1, Math.floor(n) || 1));
export const times = (amount: number, lots: number) => round(amount * lots);

/** `{0}` của câu ngoài = phần nhận, `{1}` = phần trả; mỗi mẫu con có `{0}` riêng là số lượng. */
export function buildWhisper(o: Offer, lots: number): string | null {
  const { whisper, getWhisper, payWhisper } = o;
  if (!whisper || !getWhisper || !payWhisper) return null;
  const part = (tpl: string, n: number) => tpl.replace("{0}", () => String(times(n, lots)));
  return whisper.replace(/\{([01])\}/g, (_, i) => (i === "0" ? part(getWhisper, o.getAmount) : part(payWhisper, o.payAmount)));
}

export const langName = (code: string | null | undefined) => (code ? (LANGS[code.slice(0, 2)]?.replace(/^t/, "T") ?? code) : "");

