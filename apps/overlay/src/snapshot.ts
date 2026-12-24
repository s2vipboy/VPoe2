// Ảnh chụp Client.txt cho các bảng: lấy một lần rồi nghe `log-state`.
import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, type LogSnapshot } from "./api";

export function useSnapshot() {
  const snapshot = ref<LogSnapshot | null>(null);
  let un: UnlistenFn | null = null;
  let dead = false;
  onMounted(async () => {
    const u = await listen<LogSnapshot>("log-state", (ev) => { snapshot.value = ev.payload; });
    if (dead) return u();
    un = u;
    const first = await api.getLogSnapshot().catch(() => null);
    if (first && !snapshot.value) snapshot.value = first;
  });
  onUnmounted(() => {
    dead = true;
    un?.();
  });
  return snapshot;
}
