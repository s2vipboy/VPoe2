// Công dụng của currency, rune, omen… để hiện khi rê chuột. Đọc từ dữ liệu của ô tìm nhanh, nạp một lần khi cần.
import { shallowRef } from "vue";
import { isEn } from "./i18n";
import { loadWiki } from "./search/index";

const notes = shallowRef<Map<string, string>>(new Map());
let loading: Promise<void> | null = null;

export function loadItemNotes(): Promise<void> {
  loading ??= (async () => {
    const [items, vi] = await Promise.all([loadWiki(), import("./data/wiki-vi.json")]);
    const dict = (isEn() ? {} : vi.default.items) as Record<string, { v: string }>;
    const things = items.filter((i) => i.d && !["unique", "mechanic", "keyword"].includes(i.k));
    notes.value = new Map(things.map((i) => [i.n, [i.n, i.d, dict[i.n]?.v].filter(Boolean).join("\n")]));
  })().catch(() => { loading = null; });
  return loading;
}
/** Tên và công dụng; chưa có dữ liệu thì chỉ có tên. */
export const itemNote = (name: string) => notes.value.get(name) ?? name;
