// Level nhân vật mới nhất từ Client.txt, dùng chung cho mọi component trong một cửa sổ.
// Backend chỉ đổi snapshot qua publish_snapshot (lib.rs), luôn kèm sự kiện `log-state` → nghe 1 sự kiện là đủ.
import { ref } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api, type LogSnapshot } from "./api";

export const charLevel = ref<number | null>(null);

let started = false;

/** Gọi trong onMounted của component cần level; chỉ đăng ký 1 lần cho cả cửa sổ. */
export function watchCharLevel(): void {
  if (started) return;
  started = true;
  const apply = (s: LogSnapshot | null) => { charLevel.value = s?.state.charLevel ?? null; };
  // Nghe trước rồi mới đọc snapshot, để không bỏ lỡ sự kiện tới giữa hai bước.
  void listen<LogSnapshot>("log-state", (ev) => apply(ev.payload))
    .then(() => api.getLogSnapshot())
    .then(apply)
    .catch(() => {});
}
