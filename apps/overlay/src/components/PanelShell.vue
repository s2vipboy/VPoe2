<script setup lang="ts">
// Khung chung của bảng rời (spec 26 §3): tiêu đề kéo được, khoá chuột, ghim, thu gọn, đóng, chế độ chữ.
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { api, type PanelId, type PanelPatch } from "../api";
import { panelOf, watchPanels } from "../panels";
import { pageZoom, wantHeight } from "../fitHeight";
import { applyPrefs, watchPrefs } from "../theme";
import Icon from "./icons/Icon.vue";

const props = withDefaults(defineProps<{ id: PanelId; title: string; textMode?: boolean; autoHeight?: boolean; /** Không kéo cỡ được: rộng chừng này px (nhân theo Cỡ chữ), cao đúng nội dung. */ fixed?: number; /** Cao tối đa theo phần màn hình (khi `autoHeight`). */ share?: number }>(), { share: 0.45 });

const view = computed(() => panelOf(props.id));
/** Backend báo: chế độ chữ và game đang ở trước. Chỉ nút kéo nhận chuột. */
const compact = ref(false);
const root = ref<HTMLElement | null>(null);
const head = ref<HTMLElement | null>(null);
const body = ref<HTMLElement | null>(null);
const inner = ref<HTMLElement | null>(null);
const grip = ref<HTMLElement | null>(null);

function set(patch: PanelPatch) {
  api.panelSet(props.id, patch).catch(() => {});
}

// ---- Thu gọn còn tiêu đề: nhớ cỡ cũ ----
const SIZE_KEY = `panel.${props.id}.size`;
const HEAD_H = 34; // tiêu đề 32 + viền
const collapsed = ref(localStorage.getItem(SIZE_KEY) != null);
async function toggleCollapsed() {
  const win = getCurrentWindow();
  if (!collapsed.value) {
    localStorage.setItem(SIZE_KEY, JSON.stringify([window.innerWidth, window.innerHeight]));
    collapsed.value = true;
    await win.setSize(new LogicalSize(window.innerWidth, HEAD_H)).catch(() => {});
    return;
  }
  const [w, h] = JSON.parse(localStorage.getItem(SIZE_KEY) ?? "[400,380]") as [number, number];
  localStorage.removeItem(SIZE_KEY);
  collapsed.value = false;
  await win.setSize(new LogicalSize(w, h)).catch(() => {});
  lastH = 0;
  await nextTick();
  fit();
}

// ---- Cao theo nội dung, tối đa một phần màn hình để không che game ----
let raf = 0;
let lastH = 0;
function fit() {
  cancelAnimationFrame(raf);
  raf = requestAnimationFrame(async () => {
    sendHitRects();
    const r = root.value, b = body.value, i = inner.value;
    if (!props.autoHeight || collapsed.value || !r || !b || !i) return;
    const h = wantHeight({
      shell: r.offsetHeight, body: b.offsetHeight, content: i.scrollHeight, pad: 20, zoom: pageZoom(),
      availHeight: window.screen.availHeight, screenY: window.screenY, share: props.share, min: props.fixed ? 40 : 96,
    });
    const w = props.fixed ? Math.round(props.fixed * pageZoom()) : window.innerWidth;
    if (Math.abs(h - (props.fixed ? window.innerHeight : lastH)) < 2 && Math.abs(w - window.innerWidth) < 2) return;
    lastH = h;
    await getCurrentWindow().setSize(new LogicalSize(w, h)).catch(() => {});
  });
}

// ---- Vùng vẫn nhận chuột khi bấm xuyên / chế độ chữ (tiêu đề do backend tự chừa) ----
let lastRects = "";
function sendHitRects() {
  const rects: [number, number, number, number][] = [];
  if (compact.value) {
    const g = grip.value?.getBoundingClientRect();
    if (g) rects.push([g.left, g.top, g.width, g.height]);
  } else if (body.value && !collapsed.value) {
    const v = body.value.getBoundingClientRect();
    for (const el of body.value.querySelectorAll<HTMLElement>(".rc, [data-hit]")) {
      const r = el.getBoundingClientRect();
      const top = Math.max(r.top, v.top), bottom = Math.min(r.bottom, v.bottom);
      if (bottom > top) rects.push([r.left, top, r.width, bottom - top]);
    }
  }
  const key = JSON.stringify(rects);
  if (key === lastRects) return;
  lastRects = key;
  api.panelHitRects(rects).catch(() => {});
}
watch(compact, () => void nextTick(fit));

// ---- Gõ chữ: bảng không giành focus của game, nên chỉ mượn bàn phím khi người dùng bấm vào ô nhập ----
const isText = (t: EventTarget | null): t is HTMLElement =>
  t instanceof HTMLTextAreaElement || (t instanceof HTMLInputElement && !["checkbox", "radio", "range", "button"].includes(t.type));
let typing = false;
async function textDown(e: PointerEvent) {
  if (!isText(e.target) || typing) return;
  typing = true;
  const el = e.target;
  await api.panelKeyboard(true).catch(() => {});
  el.focus();
}
function textOut(e: FocusEvent) {
  if (!typing || isText(e.relatedTarget)) return;
  typing = false;
  api.panelKeyboard(false).catch(() => {});
}
function textKey(e: KeyboardEvent) {
  if (typing && e.key === "Escape" && isText(e.target)) e.target.blur();
}

// ---- Nút kéo ở chế độ chữ: giữ + kéo = dời; bấm nhả tại chỗ = bản đầy đủ ----
let downAt: { x: number; y: number } | null = null;
function gripDown(e: PointerEvent) {
  downAt = { x: e.screenX, y: e.screenY };
}
function gripMove(e: PointerEvent) {
  if (!downAt || (e.buttons & 1) === 0) return;
  if (Math.abs(e.screenX - downAt.x) + Math.abs(e.screenY - downAt.y) > 4) {
    downAt = null;
    getCurrentWindow().startDragging().catch(() => {});
  }
}
function fullView() {
  compact.value = false;
  set({ textMode: false });
}
function gripUp() {
  if (!downAt) return;
  downAt = null;
  fullView();
}

const ro = new ResizeObserver(fit);
let unlisten: UnlistenFn[] = [];
onMounted(async () => {
  if (inner.value) ro.observe(inner.value);
  window.addEventListener("resize", fit);
  body.value?.addEventListener("scroll", sendHitRects, { passive: true });
  const s = await api.getState().catch(() => null);
  if (s) applyPrefs(s.config);
  unlisten.push(
    await watchPrefs(),
    await watchPanels(),
    await getCurrentWebviewWindow().listen<{ compact: boolean }>("panel-mode", (ev) => { compact.value = ev.payload.compact; }),
  );
});
onUnmounted(() => {
  unlisten.forEach((u) => u());
  ro.disconnect();
  window.removeEventListener("resize", fit);
});
</script>

<template>
  <div ref="root" class="shell pshell" :class="{ compact }">
    <header v-show="!compact" ref="head" class="ph" data-tauri-drag-region>
      <span class="name" data-tauri-drag-region>{{ title }}</span>
      <slot name="tabs" />
      <span class="acts">
        <slot name="actions" />
        <button
          v-if="textMode" type="button" class="ibtn" :class="{ on: view?.textMode }" :aria-pressed="!!view?.textMode"
          :title="view?.textMode ? 'Tắt chế độ chữ: luôn hiện đầy đủ' : 'Chế độ chữ: trong game chỉ hiện chữ, không che'"
          aria-label="Chế độ chữ" @click="set({ textMode: !view?.textMode })"
        ><Icon name="text" :size="15" /></button>
        <button
          type="button" class="ibtn" :class="{ on: view?.clickThrough }" :aria-pressed="!!view?.clickThrough"
          :title="view?.clickThrough ? 'Đang bấm xuyên xuống game. Bấm để bảng nhận chuột lại' : 'Khoá chuột: bấm xuyên xuống game'"
          aria-label="Khoá chuột" @click="set({ clickThrough: !view?.clickThrough })"
        ><Icon :name="view?.clickThrough ? 'lock' : 'unlock'" :size="15" /></button>
        <button
          type="button" class="ibtn" :class="{ on: view?.pinned }" :aria-pressed="!!view?.pinned"
          :title="view?.pinned ? 'Bỏ ghim: cho tự ẩn khi rời game' : 'Ghim: luôn hiện, mở lại lần sau'"
          aria-label="Ghim" @click="set({ pinned: !view?.pinned })"
        ><Icon name="pin" :size="15" /></button>
        <button
          type="button" class="ibtn" :aria-pressed="collapsed" :title="collapsed ? 'Mở lại nội dung' : 'Thu gọn: chỉ còn tiêu đề'"
          aria-label="Thu gọn" @click="toggleCollapsed"
        ><Icon :name="collapsed ? 'expand' : 'collapse'" :size="15" /></button>
        <button type="button" class="ibtn" :title="'Đóng ' + title" aria-label="Đóng" @click="api.panelClose(id)">
          <Icon name="close" :size="15" />
        </button>
      </span>
    </header>
    <button
      v-if="compact" ref="grip" type="button" class="grip" title="Kéo để dời · bấm để xem bản đầy đủ" aria-label="Dời hoặc mở bản đầy đủ"
      @pointerdown="gripDown" @pointermove="gripMove" @pointerup="gripUp" @keydown.enter="fullView"
    ><Icon name="grip" :size="14" /></button>
    <div v-show="!collapsed || compact" ref="body" class="pbody" @pointerdown="textDown" @focusout="textOut" @keydown="textKey">
      <div ref="inner"><slot :compact="compact" /></div>
    </div>
  </div>
</template>

<style scoped>
.pshell { position: relative; }
.ph {
  display: flex; align-items: center; gap: var(--s2); height: 32px; flex: none; padding: 0 var(--s1) 0 var(--s3);
  border-bottom: 1px solid var(--border-faint); user-select: none; cursor: move;
}
.name { font: 600 var(--fs-m) var(--font-head); white-space: nowrap; min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.acts { margin-left: auto; flex: none; display: flex; align-items: center; cursor: default; }
.pbody { flex: 1; min-height: 0; overflow-y: auto; padding: var(--s2) var(--s3) var(--s3); }
/* Chế độ chữ: nền trong suốt, viền chữ tối cho dễ đọc trên nền game. */
.pshell.compact { background: transparent; border-color: transparent; }
.compact .pbody { padding: var(--s1) var(--s2) var(--s1) 34px; scrollbar-width: none; }
.compact, .compact :deep(*) { text-shadow: 0 0 2px #000, 0 1px 2px #000; }
.compact :deep(.ms-col) { background: transparent; border: none; padding: 0 var(--s1); }
.compact :deep(.ms-sg), .compact :deep(.ms-title), .compact :deep(img) { display: none; }
.compact :deep(.ms) { margin: 2px 0; }
.grip {
  position: absolute; top: var(--s1); left: var(--s1); z-index: 2; width: 28px; height: 28px; padding: 0;
  display: grid; place-items: center; background: rgba(0, 0, 0, 0.6); color: var(--dim); cursor: grab;
}
.grip:hover { color: var(--text); background: rgba(0, 0, 0, 0.8); }
</style>
