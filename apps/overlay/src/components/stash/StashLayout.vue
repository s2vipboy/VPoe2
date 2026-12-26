<script setup lang="ts">
import { computed } from "vue";
import layouts from "../../data/stash-layouts.json";
import { currencyIcon } from "../../currencyIcons";
import { fmtEx } from "../../api";
import type { GridCell } from "./StashCell.vue";

interface LCell { x: number; y: number; name: string; id: string }
interface LTab { box: number; cells: LCell[] }
const L = layouts as unknown as { refHeight: number; panelWidth: number; tabs: Record<string, LTab> };

const props = defineProps<{ tab: string; cells: GridCell[]; hot?: string | null }>();
const emit = defineEmits<{ (e: "select", name: string): void }>();

const byLower = computed(() => {
  const m = new Map<string, GridCell>();
  for (const c of props.cells) m.set(c.name.toLowerCase(), c);
  return m;
});
const layout = computed(() => L.tabs[props.tab]);
// khung chỉ ôm các ô (bỏ phần đầu panel phía trên ô cao nhất), lề 6
const frameTop = computed(() => {
  const t = layout.value;
  return t && t.cells.length ? Math.max(0, Math.min(...t.cells.map((c) => c.y)) - 6) : 0;
});
const frameH = computed(() => {
  const t = layout.value;
  if (!t || !t.cells.length) return L.refHeight;
  return Math.min(L.refHeight, Math.max(...t.cells.map((c) => c.y + t.box)) + 6) - frameTop.value;
});
const frameStyle = computed(() => ({ aspectRatio: `${L.panelWidth} / ${frameH.value}` }));
const items = computed(() => {
  const t = layout.value;
  if (!t) return [];
  return t.cells.map((c) => {
    const own = byLower.value.get(c.name.toLowerCase()) ?? null;
    const count = own?.count ?? 0;
    return {
      key: c.id, name: c.name, own, count,
      icon: own?.icon ?? currencyIcon(c.name),
      style: {
        left: (c.x / L.panelWidth) * 100 + "%",
        top: ((c.y - frameTop.value) / frameH.value) * 100 + "%",
        width: (t.box / L.panelWidth) * 100 + "%",
        height: (t.box / frameH.value) * 100 + "%",
      },
      title: own
        ? `${c.name} · ${count.toLocaleString("en-US")}` + (own.totalExalted != null ? ` · ≈ ${fmtEx(own.totalExalted)} Ex` : "")
        : `${c.name} · chưa có trong kho`,
    };
  });
});
function cnt(n: number): string {
  return n > 9999 ? `${Math.round(n / 1000)}k` : n.toLocaleString("en-US");
}
</script>

<template>
  <div class="frame" :style="frameStyle">
    <div
      v-for="it in items"
      :key="it.key"
      class="lc"
      :class="{ have: it.own, hot: hot === it.name }"
      :style="it.style"
      :title="it.title"
      :role="it.own ? 'button' : undefined"
      :tabindex="it.own ? 0 : undefined"
      @click="it.own && emit('select', it.name)"
    >
      <img v-if="it.icon" :src="it.icon" loading="lazy" alt="" />
      <span v-if="it.own" class="cnt">{{ cnt(it.count) }}</span>
    </div>
  </div>
</template>

<style scoped>
.frame { position: relative; width: 100%; background: var(--pop); border: 1px solid var(--border-faint); }
.lc {
  position: absolute; box-sizing: border-box; display: flex; align-items: center; justify-content: center;
  border: 1px solid var(--border-faint); background: var(--pop);
}
.lc img { width: 100%; height: 100%; object-fit: contain; padding: 2px; box-sizing: border-box; opacity: 0.25; }
.lc.have { cursor: pointer; box-shadow: inset 0 0 6px rgba(0, 0, 0, 0.9); }
.lc.have img { opacity: 1; }
.lc.have:hover { border-color: var(--border); background: var(--pop); z-index: 5; }
.lc.hot { border-color: var(--r-currency); box-shadow: 0 0 6px var(--r-currency); }
.cnt {
  position: absolute; top: 1px; left: 3px; font-size: var(--fs); font-weight: 600; color: var(--text);
  text-shadow: 0 0 2px #000, 1px 1px 1px #000, -1px -1px 1px #000;
}
</style>
