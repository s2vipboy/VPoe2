import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Config } from "./api";

/** Áp độ mờ nền + zoom (spec 07 §4) lên cửa sổ hiện tại. */
export function applyPrefs(c: Config) {
  const el = document.documentElement;
  el.style.setProperty("--bg", `rgba(20, 19, 18, ${c.opacity})`);
  (el.style as any).zoom = String(c.zoom || 1);
  el.style.setProperty("--zoom", String(c.zoom || 1)); // cho các chiều cao tính theo vh
}

/** Nghe "prefs-changed" từ backend và áp lại. Trả hàm huỷ. */
export async function watchPrefs(): Promise<UnlistenFn> {
  return listen<Config>("prefs-changed", (ev) => applyPrefs(ev.payload));
}
