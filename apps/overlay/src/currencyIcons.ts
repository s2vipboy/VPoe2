// Biểu tượng currency/fragment/rune… từ src-tauri/data/trade-static.json (CDN của GGG), tải lười.
import { ref } from "vue";

interface Entry { id: string; text: string; group: string; image: string }

let base = "";
let byText: Map<string, Entry> | null = null;
let loading: Promise<void> | null = null;
/** Đổi khi dữ liệu tải xong — template đọc nó để vẽ lại. */
export const currencyIconsVersion = ref(0);

export function loadCurrencyIcons(): Promise<void> {
  if (!loading) {
    loading = import("../src-tauri/data/trade-static.json")
      .then((m) => {
        const d = (m.default ?? m) as { imageBase?: string; entries?: Entry[] };
        base = d.imageBase ?? "";
        byText = new Map();
        for (const e of d.entries ?? []) byText.set(e.text.toLowerCase(), e);
        currencyIconsVersion.value++;
      })
      .catch(() => {
        byText = new Map();
      });
  }
  return loading;
}

function find(name: string | null | undefined): Entry | null {
  void currencyIconsVersion.value;
  if (!name) return null;
  if (!byText) {
    void loadCurrencyIcons();
    return null;
  }
  return byText.get(name.trim().toLowerCase()) ?? null;
}

export function currencyIcon(name: string | null | undefined): string | null {
  const e = find(name);
  return e && e.image ? base + e.image : null;
}

export function currencyGroup(name: string | null | undefined): string | null {
  return find(name)?.group ?? null;
}
