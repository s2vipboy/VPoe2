<script setup lang="ts">
// Tooltip thống nhất: rê chuột / focus. Teleport ra body, position fixed, tự né mép cửa sổ.
// `interactive`: bên trong có nút. Rê chuột vào được; bàn phím: Enter vào nút đầu tiên, Esc đóng và trả focus.
import { nextTick, onBeforeUnmount, ref, watch } from "vue";
import { pageZoom } from "../../fitHeight";

const props = defineProps<{ text?: string | null; disabled?: boolean; interactive?: boolean }>();

const trigger = ref<HTMLElement | null>(null);
const tipEl = ref<HTMLElement | null>(null);
const shown = ref(false);
const pos = ref({ left: 0, top: 0 });
const uid = `tip-${Math.random().toString(36).slice(2, 8)}`;

function place() {
  const r = trigger.value?.getBoundingClientRect();
  const el = tipEl.value;
  if (!r || !el) return;
  // Cỡ chữ là zoom của trang: rect và cửa sổ tính bằng px đã phóng, left/top và offsetWidth thì chưa.
  const z = pageZoom();
  const t = { left: r.left / z, top: r.top / z, bottom: r.bottom / z, width: r.width / z };
  const w = el.offsetWidth;
  const h = el.offsetHeight;
  const vw = window.innerWidth / z;
  const vh = window.innerHeight / z;
  // Tooltip có nút: thẳng mép trái của dòng đang trỏ để không phải đưa chuột xa.
  let left = props.interactive ? t.left : t.left + t.width / 2 - w / 2;
  left = Math.max(4, Math.min(left, vw - w - 4));
  let top = t.bottom + 6;
  if (top + h > vh - 4) top = Math.max(4, t.top - h - 6);
  pos.value = { left, top };
}

async function show() {
  if (props.disabled) return;
  clearTimeout(closing);
  shown.value = true;
  await nextTick();
  place();
}
let closing: ReturnType<typeof setTimeout> | undefined;
function hide() {
  clearTimeout(closing);
  shown.value = false;
}
/** Rời chuột/focus: tooltip có nút thì chờ một nhịp để kịp sang bên trong. */
function leave() {
  if (!props.interactive) return hide();
  clearTimeout(closing);
  closing = setTimeout(hide, 200);
}
async function replace() {
  await nextTick();
  place();
}
async function enter(e: KeyboardEvent) {
  if (!props.interactive || e.target !== trigger.value) return;
  e.stopPropagation(); // cửa sổ Kiểm giá dùng Enter để tìm giá
  e.preventDefault();
  if (!shown.value) await show();
  tipEl.value?.querySelector("button")?.focus();
}
function escape(e: KeyboardEvent) {
  if (!props.interactive || !shown.value) return;
  e.stopPropagation();
  if (tipEl.value?.contains(document.activeElement)) trigger.value?.focus();
  hide();
}
watch(() => props.disabled, (d) => { if (d) hide(); });
onBeforeUnmount(hide);
</script>

<template>
  <span
    ref="trigger" class="tip-trigger" :aria-describedby="shown ? uid : undefined"
    :tabindex="interactive ? 0 : undefined"
    @mouseenter="show" @mouseleave="leave" @focusin="show" @focusout="leave" @keydown.enter="enter" @keydown.esc="escape"
  >
    <slot />
    <Teleport to="body">
      <div
        v-if="shown" :id="uid" ref="tipEl" class="tip-box" :class="{ interactive }" :role="interactive ? 'dialog' : 'tooltip'"
        :style="{ left: pos.left + 'px', top: pos.top + 'px' }"
        @mouseenter="show" @mouseleave="leave" @focusin="show" @focusout="leave" @keydown.esc="escape"
      >
        <slot name="tip" :replace="replace"><span class="tip-text">{{ text }}</span></slot>
      </div>
    </Teleport>
  </span>
</template>

<style>
.tvi { cursor: help; }
.tvi:hover { text-decoration: underline dotted; text-underline-offset: 3px; }
.tip-box {
  position: fixed; z-index: 10000; max-width: 340px; padding: 6px 10px; border-radius: var(--rs);
  background: var(--pop); color: var(--text); border: 1px solid var(--border);
  font-size: var(--fs); line-height: 1.4; font-weight: 400; text-transform: none; letter-spacing: 0;
  pointer-events: none; white-space: normal; overflow-wrap: anywhere; box-shadow: 0 2px 8px rgba(0, 0, 0, 0.6);
}
.tip-box.interactive { pointer-events: auto; max-width: 380px; }
.tip-box.title-tip { white-space: pre-line; }
.tip-text { white-space: pre-line; }
</style>
