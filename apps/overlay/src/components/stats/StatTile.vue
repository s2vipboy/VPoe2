<script setup lang="ts">
import Term from "../ui/Term.vue";
defineProps<{
  value: string; label: string; vi?: string | null; sub?: string | null; subVi?: string | null; small?: boolean;
  state?: "ok" | "warn" | "bad"; clickable?: boolean;
  /** Tô màu riêng dòng phụ (ô vẫn trung tính). */
  subTone?: "warn" | "bad" | null;
}>();
defineEmits<{ (e: "click"): void }>();
</script>

<template>
  <div
    class="tile" :class="[{ small, clickable }, state]" :role="clickable ? 'button' : undefined" :tabindex="clickable ? 0 : undefined"
    @click="clickable && $emit('click')"
  >
    <div v-if="$slots.badge" class="badge"><slot name="badge" /></div>
    <div class="v">{{ value }}</div>
    <div class="l"><Term :en="label" :vi="vi" /></div>
    <div v-if="sub" class="s" :class="[{ dim: !state && !subTone }, subTone ? 't-' + subTone : '']"><Term :en="sub" :vi="subVi" /></div>
  </div>
</template>

<style scoped>
.tile { position: relative; background: #1c1b19; border: 1px solid var(--border-soft); border-radius: 10px; padding: 8px 12px; min-width: 0; }
.tile.clickable { cursor: pointer; }
.tile.clickable:hover { background: var(--hover); }
.badge { position: absolute; top: 4px; right: 4px; }
.v { font-family: var(--font-head); font-weight: 700; color: var(--text); font-size: 22px; font-variant-numeric: tabular-nums; line-height: 1.1; overflow-wrap: anywhere; }
.small .v { font-size: var(--fs-l); }
.l { font-size: var(--fs-m); color: var(--dim); }
.s { font-size: var(--fs-s); }
.s.t-warn { color: var(--warn); }
.s.t-bad { color: var(--bad, #f08a76); }
.tile.ok { border-color: var(--ok); }
.tile.ok .v, .tile.ok .s { color: var(--ok); }
.tile.warn { border-color: var(--amber); }
.tile.warn .v, .tile.warn .s { color: var(--amber); }
.tile.bad { border-color: var(--warn); }
.tile.bad .v, .tile.bad .s { color: var(--warn); }
</style>

