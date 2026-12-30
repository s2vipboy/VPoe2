// Hàm thuần cho bảng giá Currency. Có test ở test/price-list.test.mjs.
import type { StackPrice } from "./api";
import { fold } from "./search/match.ts";

/** Nhóm poe.ninja theo thứ tự trên trang; nhãn là tên tiếng Anh của trang đó. */
export const GROUPS: { id: string; label: string }[] = [
  { id: "Currency", label: "Currency" }, { id: "Fragments", label: "Fragments" }, { id: "Abyss", label: "Abyss" }, { id: "UncutGems", label: "Uncut Gems" },
  { id: "LineageSupportGems", label: "Lineage Gems" }, { id: "Essences", label: "Essences" }, { id: "SoulCores", label: "Soul Cores" }, { id: "Idols", label: "Idols" },
  { id: "Runes", label: "Runes" }, { id: "Ritual", label: "Ritual" }, { id: "Expedition", label: "Expedition" }, { id: "Delirium", label: "Delirium" },
  { id: "Breach", label: "Breach" }, { id: "Verisium", label: "Verisium" }, { id: "Forgemarks", label: "Forgemarks" },
];

/** Mọi từ phải có trong tên, tên bắt đầu bằng chữ đang gõ đứng trước, rồi đắt trước. `group` rỗng = mọi nhóm. */
export function filterPrices(items: StackPrice[], q: string, group = ""): StackPrice[] {
  const want = fold(q), words = want.split(" ").filter(Boolean);
  const names = new Map(items.map((i) => [i, fold(i.name)]));
  const first = (i: StackPrice) => Number(!!want && names.get(i)!.startsWith(want));
  return items
    .filter((i) => (!group || i.group === group) && words.every((w) => names.get(i)!.includes(w)))
    .sort((a, b) => first(b) - first(a) || b.ex - a.ex || a.name.localeCompare(b.name));
}
