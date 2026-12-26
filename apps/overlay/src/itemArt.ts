// Hình base/unique: tên → đường dẫn hình (src/data/item-art.json, tải lười). Hình do `gemIconUrl` tải và cache.
import { shallowRef } from "vue";

const art = shallowRef<{ bases: Record<string, string>; uniques: Record<string, string> } | null>(null);
let loading: Promise<void> | null = null;
export function loadItemArt(): Promise<void> {
  return (loading ??= import("./data/item-art.json").then((m) => { art.value = m.default; }).catch(() => {}));
}

let byLength: string[] | null = null;
/** Base nằm trong tên món Magic/Normal ("Clinician's Silver Charm of the Wide" → "Silver Charm"); null khi chưa nạp hoặc không thấy. */
export function baseOf(name: string): string | null {
  void loadItemArt();
  if (!art.value) return null;
  byLength ??= Object.keys(art.value.bases).sort((a, b) => b.length - a.length);
  const s = ` ${name} `;
  return byLength.find((b) => s.includes(` ${b} `)) ?? null;
}

/** Hình của một món đọc từ PoB XML. */
export const gearArt = (g: { rarity: string; name: string; base: string | null }): string | null =>
  itemArt(g.rarity === "Unique" ? g.name : null, g.base ?? baseOf(g.name));

/** Đường dẫn cho `ItemIcon`; null khi chưa có hình của món này. */
export function itemArt(name: string | null | undefined, base: string | null | undefined): string | null {
  void loadItemArt();
  const a = art.value;
  const p = a && ((name && a.uniques[name]) || (base && a.bases[base]));
  return p ? `Art/2DItems/${p}` : null;
}
