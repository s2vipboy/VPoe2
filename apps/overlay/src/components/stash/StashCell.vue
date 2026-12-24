<script setup lang="ts">
import { computed, ref } from "vue";
import { pageZoom } from "../../fitHeight";

export interface GridCell {
  name: string;
  count: number;
  icon: string | null;
  id: string | null;
  group: string | null;
  unitExalted: number | null;
  totalExalted: number | null;
}

const props = defineProps<{ cell: GridCell; hot?: boolean }>();
defineEmits<{ (e: "select", name: string): void }>();

const broken = ref(false);

// Tooltip định vị theo khung nhìn (position: fixed), kẹp trong cửa sổ: ô ở mép/hàng đầu không bị cắt bởi vùng cuộn.
const TIP_W = 180;
const tipPos = ref<{ left: number; top: number } | null>(null);
function showTip(ev: Event) {
  const b = (ev.currentTarget as HTMLElement).getBoundingClientRect();
  const z = pageZoom(); // rect là px đã phóng theo Cỡ chữ, left/top thì chưa
  const r = { left: b.left / z, top: b.top / z, bottom: b.bottom / z, width: b.width / z };
  const vw = window.innerWidth / z;
  const left = Math.min(Math.max(4, r.left + r.width / 2 - TIP_W / 2), vw - TIP_W - 4);
  // ưu tiên phía trên ô; không đủ chỗ (≈ 96 px) thì đặt phía dưới
  const top = r.top > 100 ? r.top - 4 : r.bottom + 4;
  tipPos.value = { left, top };
  tipAbove.value = r.top > 100;
}
const tipAbove = ref(true);
const abbr = computed(() => {
  const w = props.cell.name.split(/\s+/).filter(Boolean);
  const s = w.length > 1 ? w.slice(0, 3).map((x) => x[0]).join("") : props.cell.name.slice(0, 3);
  return s.toUpperCase();
});
const countText = computed(() => {
  const n = props.cell.count;
  if (n > 9999) return `${Math.round(n / 1000)}k`;
  return n.toLocaleString("en-US");
});
function fmt(n: number | null): string {
  if (n == null) return "—";
  if (n < 1) return Number(n.toPrecision(2)).toString();
  return (Math.round(n * 10) / 10).toString();
}
</script>

<template>
  <div class="cell" :class="{ hot }" role="button" tabindex="0" :aria-label="cell.name" @focus="showTip" @blur="tipPos = null" @click="$emit('select', cell.name)" @mouseenter="showTip" @mouseleave="tipPos = null">
    <img v-if="cell.icon && !broken" :src="cell.icon" loading="lazy" alt="" @error="broken = true" />
    <span v-else class="abbr">{{ abbr }}</span>
    <span class="cnt">{{ countText }}</span>
    <span v-if="cell.totalExalted != null" class="bar"></span>
    <div
      v-if="tipPos"
      class="tip"
      :style="{ left: tipPos.left + 'px', top: tipPos.top + 'px', width: TIP_W + 'px', transform: tipAbove ? 'translateY(-100%)' : 'none' }"
    >
      <b>{{ cell.name }}</b>
      <div>Số lượng: {{ cell.count.toLocaleString("en-US") }}</div>
      <div v-if="cell.totalExalted != null">Đơn giá ≈ {{ fmt(cell.unitExalted) }} Ex</div>
      <div v-if="cell.totalExalted != null">Tổng ≈ {{ fmt(cell.totalExalted) }} Ex</div>
      <div v-else class="dim">chưa có giá</div>
      <div v-if="cell.group || cell.id" class="dim">{{ cell.group ?? cell.id }}</div>
    </div>
  </div>
</template>

<style scoped>
.cell {
  position: relative; width: 48px; height: 48px; box-sizing: border-box; cursor: pointer;
  display: flex; align-items: center; justify-content: center;
  background: #0b0a09; border: 1px solid var(--border-faint);
  box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.8), inset 0 0 6px rgba(0, 0, 0, 0.9);
}
.cell:hover { border-color: var(--border); background: #17130e; z-index: 5; }
.cell.hot { border-color: var(--r-currency); box-shadow: 0 0 6px var(--r-currency); }
.cell img { width: 100%; height: 100%; object-fit: contain; padding: 2px; box-sizing: border-box; }
.abbr { font-size: var(--fs-s); color: var(--dim); font-family: var(--font-game); }
.cnt {
  position: absolute; top: 1px; left: 3px; font-size: var(--fs-s); font-weight: bold; color: #fff;
  text-shadow: 0 0 2px #000, 1px 1px 1px #000, -1px -1px 1px #000;
}
.bar { position: absolute; left: 3px; right: 3px; bottom: 2px; height: 2px; background: var(--r-currency); opacity: 0.85; }
.tip {
  position: fixed; z-index: 50; box-sizing: border-box;
  padding: 5px 8px; font-size: var(--fs-s); line-height: 1.35; white-space: normal; overflow-wrap: anywhere; pointer-events: none;
  background: rgba(10, 8, 6, 0.97); border: 1px solid var(--border); border-radius: 3px; text-align: left;
}
.tip b { color: var(--r-currency); font-family: var(--font-game); }
.tip .dim { color: var(--dim); }
</style>
