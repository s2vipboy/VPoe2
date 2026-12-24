// Tiến độ của "Cài pob2" và "Cập nhật tất cả" (backend `update.rs`, sự kiện `update-step`).
// Dùng chung cho cả cửa sổ: cập nhật pob2 làm app dựng lại trang, tiến độ không được mất theo.
import { reactive, ref } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api, type UpdateStep } from "./api";
import { trRust } from "./i18n";

const steps = reactive<Partial<Record<UpdateStep["id"], UpdateStep>>>({});
const busy = ref(false);
const err = ref<string | null>(null);
let listening: Promise<unknown> | null = null;

async function run(what: "all" | "pob2") {
  if (busy.value) return;
  busy.value = true;
  err.value = null;
  try {
    await (listening ??= listen<UpdateStep>("update-step", (ev) => { steps[ev.payload.id] = trRust(ev.payload); }));
    await (what === "all" ? api.updateAll() : api.pob2Install());
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = false;
  }
}

export const useUpdates = () => ({ steps, busy, err, run });
