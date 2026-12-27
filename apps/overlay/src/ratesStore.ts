// Tỉ giá đã lưu (loại tiền → Exalted), một bản cho mỗi cửa sổ; nền Rust lấy lại khi cũ rồi phát `rates-changed`.
// Kèm việc "lấy lại mọi giá": chạy khoảng một phút nên trạng thái nằm ở đây, đổi trang không mất.
import { ref } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";

export const rates = ref<Record<string, number>>({});
export const divineEx = ref<number | null>(null);
/** Lúc lấy giá poe.ninja gần nhất. */
export const ratesAt = ref<string | null>(null);
/** Đang lấy lại mọi giá: xong mấy nhóm trên tổng số. */
export const refreshing = ref<{ done: number; total: number } | null>(null);
export const refreshSaid = ref<{ kind: "error" | "warn" | "info"; text: string } | null>(null);

let started = false;
async function load() {
  const v = await api.getStashPrices().catch(() => null);
  if (!v) return;
  rates.value = Object.fromEntries(Object.entries(v.rates).map(([k, r]) => [k, r.exalted]));
  divineEx.value = v.divineExalted;
  ratesAt.value = v.ninjaAt;
}
/** Gọi bao nhiêu lần cũng được. */
export function useRates() {
  if (started) return;
  started = true;
  void load();
  void listen("rates-changed", load);
  void listen<{ done: number; total: number }>("prices-progress", (ev) => { refreshing.value = ev.payload.total ? ev.payload : null; });
}

export async function refreshPrices() {
  if (refreshing.value) return;
  refreshing.value = { done: 0, total: 0 };
  refreshSaid.value = null;
  try {
    const r = await api.pricesRefresh();
    refreshSaid.value = r.warning ? { kind: "warn", text: `Còn nhóm chưa lấy được: ${r.warning}` }
      : { kind: "info", text: r.fetched ? "Đã lấy giá mới từ poe.ninja." : "Giá vừa lấy chưa tới 10 phút, chưa cần lấy lại." };
  } catch (e) {
    refreshSaid.value = { kind: "error", text: `Không lấy được giá: ${e}` };
  } finally {
    refreshing.value = null;
  }
}
