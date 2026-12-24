// SPDX-License-Identifier: GPL-3.0-or-later
// Ảnh icon skill/gem (spec 13 Phase 3): backend tải .webp từ repoe-fork 1 lần, cache trên máy, trả data URL.
// Ở đây chỉ nhớ kết quả trong phiên để mỗi ảnh hỏi backend 1 lần.
import { reactive } from "vue";
import { invoke } from "@tauri-apps/api/core";

/** path → data URL (null = lỗi/không có; thiếu khoá = chưa hỏi). */
const urls = reactive(new Map<string, string | null>());
const inflight = new Set<string>();

export function gemIconUrl(path: string | null | undefined): string | null {
  if (!path) return null;
  const hit = urls.get(path);
  if (hit !== undefined) return hit;
  if (!inflight.has(path)) {
    inflight.add(path);
    invoke<string | null>("gem_icon", { path })
      .then((u) => urls.set(path, u ?? null))
      .catch(() => urls.set(path, null))
      .finally(() => inflight.delete(path));
  }
  return null;
}

/** Sau khi xoá cache: quên hết để lần vẽ sau tải lại. */
export function resetGemIcons(): void {
  urls.clear();
}
