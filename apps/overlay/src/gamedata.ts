// SPDX-License-Identifier: GPL-3.0-or-later
// Trạng thái dữ liệu game ExileDB (spec 18), dùng chung cho App (chấm trên Cài đặt), Tổng quan (thẻ patch) và Cài đặt › Dữ liệu.
import { computed, ref } from "vue";
import { trRust } from "./i18n";
import { listen } from "@tauri-apps/api/event";
import { api, type GamedataStatus } from "./api";

export const gdStatus = ref<GamedataStatus | null>(null);
/** Có thay đổi patch chưa xem → chấm trên icon Cài đặt + thẻ Tổng quan. */
export const gdUnseen = computed(() => !!gdStatus.value?.hasChanges && !gdStatus.value.changesSeen);

/** Số mục đổi trong một nhóm của changes.json (thêm + bỏ + sửa). */
export function changeCount(s: { added: unknown[]; removed: unknown[]; changed: unknown[] }): number {
  return s.added.length + s.removed.length + s.changed.length;
}

export async function loadGamedata(): Promise<void> {
  try {
    gdStatus.value = await api.gamedataStatus();
  } catch {
    // backend chưa có dữ liệu: giữ null
  }
}

/** Gọi 1 lần lúc App mở; trả hàm huỷ nghe sự kiện. */
export async function watchGamedata(): Promise<() => void> {
  await loadGamedata();
  return listen<GamedataStatus>("gamedata-updated", (ev) => {
    gdStatus.value = trRust(ev.payload);
  });
}
