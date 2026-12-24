import { reactive, watch } from "vue";

/** Trang con đã từng mở: nạp lười lần đầu, sau đó giữ nguyên trạng thái (v-show). */
export function useVisited(current: () => string | null) {
  const seen = reactive(new Set<string>());
  watch(current, (p) => { if (p) seen.add(p); }, { immediate: true });
  return seen;
}
