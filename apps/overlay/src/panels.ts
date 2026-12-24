// Trạng thái các bảng rời (spec 26 §2): backend giữ, giao diện chỉ nghe `panels-changed`.
import { ref } from "vue";
import { trRust } from "./i18n";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, type PanelId, type PanelView } from "./api";

export const panels = ref<PanelView[]>([]);

export function panelOf(id: PanelId): PanelView | null {
  return panels.value.find((p) => p.id === id) ?? null;
}

/** Nghe thay đổi rồi mới lấy trạng thái đầu (không lỡ event ở giữa). Trả hàm huỷ. */
export async function watchPanels(): Promise<UnlistenFn> {
  let got = false;
  const un = await listen<PanelView[]>("panels-changed", (ev) => {
    got = true;
    panels.value = trRust(ev.payload);
  });
  const first = await api.panelsState().catch(() => null);
  if (first && !got) panels.value = first;
  return un;
}
