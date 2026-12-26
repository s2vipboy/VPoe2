<script setup lang="ts">
// Thanh nút (spec 26 §3). Cửa sổ co đúng nội dung; chú thích dùng `title` (tooltip của hệ điều hành
// vượt được ra ngoài cửa sổ nhỏ).
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";
import { api, type AppState, type PanelId, type TradesState } from "../api";
import { waitingBuyers } from "../trade";
import { panelOf, watchPanels } from "../panels";
import { applyPrefs, watchPrefs } from "../theme";
import Logo from "./icons/Logo.vue";
import Icon, { type IconName } from "./icons/Icon.vue";

function stored(key: string, def: boolean) {
  const r = ref((localStorage.getItem(key) ?? (def ? "1" : "0")) === "1");
  watch(r, (v) => localStorage.setItem(key, v ? "1" : "0"));
  return r;
}
const horizontal = stored("bar.horizontal", false);
const labels = stored("bar.labels", true);
const mini = stored("bar.mini", false);
/** Ba cỡ; thứ tự này cũng là thứ tự khi bấm nút đổi cỡ. */
const SIZES = [
  { id: "big", label: "Lớn", icon: 20, logo: 24 },
  { id: "mid", label: "Vừa", icon: 18, logo: 20 },
  { id: "small", label: "Nhỏ", icon: 16, logo: 18 },
];
const SIZE_KEY = "bar.size";
const sizeAt = ref(Math.max(0, SIZES.findIndex((s) => s.id === localStorage.getItem(SIZE_KEY))));
const size = computed(() => SIZES[sizeAt.value]);
function nextSize() {
  sizeAt.value = (sizeAt.value + 1) % SIZES.length;
  localStorage.setItem(SIZE_KEY, size.value.id);
}
/** Mở các nút chỉnh thanh (cỡ, hướng, chữ). */
const tuning = ref(false);

/** `price`, `tree`: cửa sổ thường, không phải bảng (không ghim được). */
type BarId = PanelId | "price" | "tree";
const items: { id: BarId; label: string; icon: IconName }[] = [
  { id: "price", label: "Giá", icon: "tag" },
  { id: "quest", label: "Nhiệm vụ", icon: "quest" },
  { id: "skills", label: "Skill", icon: "gem" },
  { id: "tree", label: "Passive", icon: "tree" },
  { id: "endgame", label: "Endgame", icon: "skull" },
  { id: "atlas", label: "Atlas", icon: "atlas" },
  { id: "trade", label: "Trade", icon: "trade" },
  { id: "search", label: "Tìm", icon: "search" },
  { id: "shop", label: "Chợ", icon: "market" },
];
const state = ref<AppState | null>(null);
/** Số khách đang chờ trên nút Trade. */
const buyers = ref(0);
const panel = (id: BarId) => (id === "price" || id === "tree" ? null : panelOf(id));

function tip(id: BarId, label: string): string {
  const key = id === "price" ? state.value?.config.hotkeys.price : panel(id)?.hotkey;
  const head = key ? `${label} · ${key}` : label;
  if (id === "price") return `${head}\nMở Kiểm giá để dán món`;
  if (id === "tree") return "Cây passive của build\nBấm lần nữa để đóng";
  if (id === "trade") {
    const wait = buyers.value ? ` · ${buyers.value} khách đang chờ` : "";
    return `${head}: ${panel(id)?.open ? "đang bật" : "đang tắt"}${wait}\nChuột phải: ${panel(id)?.pinned ? "bỏ ghim" : "ghim"}`;
  }
  return `${head}\nChuột phải: ${panel(id)?.pinned ? "bỏ ghim" : "ghim"}`;
}
async function toggleTree() {
  const open = await (await WebviewWindow.getByLabel("tree"))?.isVisible();
  await (open ? api.hideWindow("tree") : api.showWindow("tree"));
}
function press(id: BarId) {
  if (id === "price") api.showWindow("item").catch(() => {});
  else if (id === "tree") toggleTree().catch(() => {});
  else api.panelToggle(id).catch(() => {});
}
function pin(id: BarId) {
  if (id !== "price" && id !== "tree") api.panelSet(id, { pinned: !panel(id)?.pinned }).catch(() => {});
}

const bar = ref<HTMLElement | null>(null);
/** Co cửa sổ vừa thanh; thanh đang áp mép phải/dưới màn hình thì giữ nguyên mép đó. */
async function fitWindow() {
  const r = bar.value?.getBoundingClientRect();
  if (!r) return;
  const win = getCurrentWindow();
  const w = Math.ceil(r.width), h = Math.ceil(r.height);
  const [pos, old, sf, mon] = await Promise.all([win.outerPosition(), win.outerSize(), win.scaleFactor(), currentMonitor()]);
  await win.setSize(new LogicalSize(w, h));
  if (!mon) return;
  const edge = (at: number, was: number, now: number, end: number) =>
    at + was >= end - 24 * sf || at + now > end ? Math.round(end - now) : at;
  const x = edge(pos.x, old.width, w * sf, mon.position.x + mon.size.width);
  const y = edge(pos.y, old.height, h * sf, mon.position.y + mon.size.height);
  if (x !== pos.x || y !== pos.y) await win.setPosition(new PhysicalPosition(x, y));
}
const ro = new ResizeObserver(() => { fitWindow().catch(() => {}); });
let unlisten: UnlistenFn[] = [];
async function loadState() {
  state.value = await api.getState().catch(() => null);
  if (state.value) applyPrefs(state.value.config);
}
onMounted(async () => {
  if (bar.value) ro.observe(bar.value);
  await loadState();
  unlisten.push(
    await watchPrefs(), await watchPanels(),
    await listen<TradesState>("trades-changed", (ev) => (buyers.value = waitingBuyers(ev.payload.cards))),
  );
  api.tradesState().then((s) => (buyers.value = waitingBuyers(s.cards))).catch(() => {});
});
onUnmounted(() => {
  ro.disconnect();
  unlisten.forEach((u) => u());
});
</script>

<template>
  <div ref="bar" class="bar slab" :class="[size.id, { h: horizontal }]">
    <span class="grip" data-tauri-drag-region title="Kéo để dời thanh"><Icon name="grip" :size="14" /></span>
    <button type="button" class="cell" title="Cửa sổ chính" aria-label="Cửa sổ chính" @click="api.showWindow('main')">
      <Logo :size="size.logo" />
    </button>
    <template v-if="!mini">
      <button
        v-for="it in items" :key="it.id" type="button" class="cell" :class="{ on: panel(it.id)?.open }"
        :aria-pressed="it.id === 'price' || it.id === 'tree' ? undefined : !!panel(it.id)?.open" :aria-label="it.label" :title="tip(it.id, it.label)"
        @click="press(it.id)" @contextmenu.prevent="pin(it.id)"
      >
        <Icon :name="it.icon" :size="size.icon" />
        <span v-if="labels" class="txt">{{ it.label }}</span>
        <span v-if="panel(it.id)?.pinned" class="pinned" />
        <span v-if="it.id === 'trade' && buyers" class="badge">{{ buyers }}</span>
      </button>
    </template>
    <span class="tools">
      <template v-if="!mini">
        <button type="button" class="ibtn more" :class="{ on: tuning }" :aria-pressed="tuning" title="Chỉnh thanh: cỡ, hướng, chữ" aria-label="Chỉnh thanh" @click="tuning = !tuning">
          <Icon name="gear" :size="14" />
        </button>
      </template>
      <template v-if="!mini && tuning">
        <button type="button" class="ibtn size" title="Bấm để đổi cỡ: Lớn, Vừa, Nhỏ" :aria-label="`Cỡ thanh: ${size.label}`" @click="nextSize">{{ size.label }}</button>
        <button type="button" class="ibtn turn" :title="horizontal ? 'Xếp dọc' : 'Xếp ngang'" aria-label="Đổi hướng thanh" @click="horizontal = !horizontal">
          <Icon name="rotate" :size="14" />
        </button>
        <button type="button" class="ibtn txt-on" :class="{ on: labels }" :aria-pressed="labels" :title="labels ? 'Ẩn chữ' : 'Hiện chữ'" aria-label="Chữ dưới icon" @click="labels = !labels">
          <Icon name="text" :size="14" />
        </button>
      </template>
      <button type="button" class="ibtn" :title="mini ? 'Mở rộng thanh' : 'Thu nhỏ còn logo'" :aria-label="mini ? 'Mở rộng' : 'Thu nhỏ'" @click="mini = !mini">
        <Icon :name="mini ? 'expand' : 'collapse'" :size="14" />
      </button>
    </span>
  </div>
</template>

<style scoped>
.bar {
  display: inline-flex; flex-direction: column; align-items: stretch; gap: 2px; padding: var(--s1);
  width: max-content; border: 1px solid var(--rule); border-radius: var(--radius); user-select: none;
}
.bar.h { flex-direction: row; align-items: center; }
.grip { display: flex; align-items: center; justify-content: center; min-width: 16px; min-height: 16px; color: var(--dim); cursor: grab; }
.grip svg { pointer-events: none; }
.cell {
  position: relative; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px;
  min-width: 40px; min-height: 40px; padding: var(--s1); background: transparent; border-color: transparent; color: var(--dim); font-weight: 400;
}
.mid .cell { min-width: 34px; min-height: 34px; padding: 2px; }
.small .cell { min-width: 28px; min-height: 28px; padding: 2px; gap: 0; }
/* Hai cỡ nhỏ: chữ 12 px thật cả khi thu "Cỡ chữ", nhưng không to hơn cỡ Lớn. */
.mid, .small { --fs: clamp(12px, calc(12px / var(--zoom, 1)), 14px); }
.small { padding: 2px; gap: 0; }
.cell:hover { color: var(--text); }
.cell.on { color: var(--gold); background: var(--up); }
.txt { font-size: var(--fs); letter-spacing: -0.03em; line-height: 1.2; white-space: nowrap; }
.pinned { position: absolute; top: 4px; right: 4px; width: 6px; height: 6px; border-radius: 50%; background: var(--gold); }
.badge {
  position: absolute; top: 0; left: 0; min-width: 16px; height: 16px; padding: 0 2px; border-radius: var(--radius);
  background: var(--gold); color: var(--accent-ink); font-size: var(--fs); font-weight: 600; line-height: 16px;
}
/* Ô nhỏ: số khách chỉ lấn góc icon. */
:is(.mid, .small) .badge { top: -1px; left: -1px; min-width: 13px; height: 14px; padding: 0; line-height: 14px; }
.tools { display: flex; flex-direction: column; align-items: center; }
.size { width: auto; min-width: 28px; padding: 0 2px; font-size: var(--fs); font-weight: 400; letter-spacing: -0.03em; }
.h .tools { flex-direction: row; }
</style>
