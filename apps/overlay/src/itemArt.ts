// Hình base/unique: tên → đường dẫn hình (src/data/item-art.json, tải lười). Hình do `gemIconUrl` tải và cache.
import { shallowRef } from "vue";

const art = shallowRef<{ bases: Record<string, string>; uniques: Record<string, string> } | null>(null);
let loading: Promise<void> | null = null;
export function loadItemArt(): Promise<void> {
  return (loading ??= import("./data/item-art.json").then((m) => { art.value = m.default; }).catch(() => {}));
}

/** Đường dẫn cho `ItemIcon`; null khi chưa có hình của món này. */
export function itemArt(name: string | null | undefined, base: string | null | undefined): string | null {
  void loadItemArt();
  const a = art.value;
  const p = a && ((name && a.uniques[name]) || (base && a.bases[base]));
  return p ? `Art/2DItems/${p}` : null;
}
