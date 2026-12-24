<script setup lang="ts">
// Tooltip thống nhất: rê chuột / focus. Teleport ra body, position fixed, tự né mép cửa sổ.
import { nextTick, onBeforeUnmount, ref } from "vue";

const props = defineProps<{ text?: string | null; disabled?: boolean }>();

const trigger = ref<HTMLElement | null>(null);
const tipEl = ref<HTMLElement | null>(null);
const shown = ref(false);
const pos = ref({ left: 0, top: 0 });
const uid = `tip-${Math.random().toString(36).slice(2, 8)}`;

function place() {
  const t = trigger.value?.getBoundingClientRect();
  const el = tipEl.value;
  if (!t || !el) return;
  const w = el.offsetWidth;
  const h = el.offsetHeight;
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  let left = t.left + t.width / 2 - w / 2;
  left = Math.max(4, Math.min(left, vw - w - 4));
  let top = t.bottom + 6;
  if (top + h > vh - 4) top = Math.max(4, t.top - h - 6);
  pos.value = { left, top };
}

async function show() {
  if (props.disabled) return;
  shown.value = true;
  await nextTick();
  place();
}
function hide() {
  shown.value = false;
}
onBeforeUnmount(hide);
</script>

<template>
  <span
    ref="trigger" class="tip-trigger" :aria-describedby="shown ? uid : undefined"
    @mouseenter="show" @mouseleave="hide" @focusin="show" @focusout="hide"
  >
    <slot />
    <Teleport to="body">
      <div
        v-if="shown" :id="uid" ref="tipEl" class="tip-box" role="tooltip"
        :style="{ left: pos.left + 'px', top: pos.top + 'px' }"
      >
        <slot name="tip"><span class="tip-text">{{ text }}</span></slot>
      </div>
    </Teleport>
  </span>
</template>

<style>
.tvi { cursor: help; }
.tvi:hover { text-decoration: underline dotted; text-underline-offset: 3px; }
.tip-box {
  position: fixed; z-index: 10000; max-width: 260px; padding: 5px 8px; border-radius: 4px;
  background: #0d0b09; color: var(--text, #ddd); border: 1px solid var(--border-soft, #444);
  font-size: var(--fs-s); line-height: 1.4; font-weight: normal; text-transform: none; letter-spacing: 0;
  pointer-events: none; white-space: normal; overflow-wrap: anywhere; box-shadow: 0 2px 8px rgba(0, 0, 0, 0.6);
}
.tip-text { white-space: pre-line; }
</style>
