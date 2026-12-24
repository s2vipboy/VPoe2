// Trạng thái nhớ trong localStorage, dùng chung trong cửa sổ và đồng bộ giữa bảng với cửa sổ chính.
import { ref, watch, type Ref } from "vue";
import type { Effects } from "../../endgame";

function stored<T>(key: string, init: T): Ref<T> {
  const read = (): T => {
    try {
      const raw = localStorage.getItem(key);
      return raw == null ? init : (JSON.parse(raw) as T);
    } catch {
      return init;
    }
  };
  const v = ref(read()) as Ref<T>;
  watch(v, (x) => {
    const s = JSON.stringify(x);
    if (localStorage.getItem(key) !== s) localStorage.setItem(key, s);
  }, { deep: true });
  window.addEventListener("storage", (e) => { if (e.key === key) v.value = read(); });
  return v;
}

export const tab = stored<string>("endgame.tab", "progress");
export const farmSeg = stored<string>("endgame.farmSeg", "farms");
export const trialSeg = stored<"sekhemas" | "chaos">("endgame.trialSeg", "sekhemas");
/** mục đang mở/đóng theo người dùng */
export const open = stored<Record<string, boolean>>("endgame.open", {});

let effects: Promise<Effects | null> | null = null;
/** null khi chưa chạy `npm run gen:trials`. */
export function loadEffects(): Promise<Effects | null> {
  return (effects ??= fetch("/atlas/trials.json")
    .then((r) => (r.ok ? (r.json() as Promise<Effects>) : null))
    .catch(() => null));
}
