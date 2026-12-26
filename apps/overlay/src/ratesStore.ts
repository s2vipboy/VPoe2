// Tỉ giá đã lưu (loại tiền → Exalted), một bản cho mỗi cửa sổ; nền Rust lấy lại khi cũ rồi phát `rates-changed`.
import { ref } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";

export const rates = ref<Record<string, number>>({});
export const divineEx = ref<number | null>(null);

let started = false;
async function load() {
  const v = await api.getStashPrices().catch(() => null);
  if (!v) return;
  rates.value = Object.fromEntries(Object.entries(v.rates).map(([k, r]) => [k, r.exalted]));
  divineEx.value = v.divineExalted;
}
/** Gọi bao nhiêu lần cũng được. */
export function useRates() {
  if (started) return;
  started = true;
  void load();
  void listen("rates-changed", load);
}
