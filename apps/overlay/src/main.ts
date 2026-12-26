import { createApp, defineAsyncComponent, type Component } from "vue";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { initLang, type Lang } from "./i18n";
import { installTitleTips } from "./titleTip";
import "./styles.css";

// Mỗi cửa sổ chỉ tải phần của nó.
const views: Record<string, () => Promise<{ default: Component }>> = {
  main: () => import("./App.vue"),
  item: () => import("./components/ItemWindow.vue"),
  itemtip: () => import("./components/item/TipWindow.vue"),
  tree: () => import("./components/TreeWindow.vue"),
  bar: () => import("./components/BarWindow.vue"),
  quest: () => import("./components/panels/QuestPanel.vue"),
  skills: () => import("./components/panels/SkillsPanel.vue"),
  endgame: () => import("./components/panels/EndgamePanel.vue"),
  atlas: () => import("./components/panels/AtlasPanel.vue"),
  trade: () => import("./components/panels/TradePanel.vue"),
  search: () => import("./components/panels/SearchPanel.vue"),
  shop: () => import("./components/shop/ShopPanel.vue"),
};

// Enter/Space trên phần tử role="button" (không phải <button>) = bấm chuột.
window.addEventListener("keydown", (e) => {
  if (e.key !== "Enter" && e.key !== " ") return;
  const t = e.target as HTMLElement;
  if (t.getAttribute?.("role") !== "button") return;
  e.preventDefault();
  if (!e.repeat) t.click();
});

/** Lúc mở app, webview có thể gọi trước khi Rust sẵn sàng → thử lại tới ~5 giây. */
async function getLang(): Promise<Lang> {
  for (let i = 0; i < 50; i++) {
    try {
      return await invoke<Lang>("get_lang");
    } catch {
      await new Promise((r) => setTimeout(r, 100));
    }
  }
  return "vi";
}

async function boot() {
  // Chạy thử trong trình duyệt (spec 26 §6); nhánh này bị cắt khỏi bản build.
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) (await import("./dev/mock")).install();
  // Thanh nút chỉ rộng bằng một nút: tooltip vẽ bên trong bị cắt, nên để Windows vẽ `title` ra ngoài cửa sổ.
  if (getCurrentWebviewWindow().label !== "bar") installTitleTips();
  // Chữ trong các module chọn ngôn ngữ ngay lúc nạp: phải biết ngôn ngữ trước, đổi thì nạp lại cả cửa sổ.
  const lang = await getLang();
  await initLang(lang);
  document.documentElement.lang = lang;
  void listen("lang-changed", () => location.reload());
  const load = views[getCurrentWebviewWindow().label] ?? views.main;
  if (["item", "itemtip", "shop"].includes(getCurrentWebviewWindow().label)) document.documentElement.classList.add("read");
  createApp(defineAsyncComponent(load)).mount("#app");
}
void boot();
