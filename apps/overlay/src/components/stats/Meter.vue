<script setup lang="ts">
// Một hàng đo: nhãn, thanh 8 px, số, ghi chú. Mọi chỉ số có thanh trong app dùng khối này (spec 38 §2).
import { vi as viOf } from "../../terms";
import Term from "../ui/Term.vue";

withDefaults(defineProps<{
  label: string; vi?: string | null; value: string; note?: string | null;
  /** Bề dài thanh, 0–100. null = không có thanh. */
  pct?: number | null;
  /** Vạch mức chuẩn trên thanh, 0–100 (vd. 75% kháng). */
  mark?: number | null;
  color?: string; bad?: boolean;
}>(), { pct: null, mark: null, color: "var(--gold)" });
</script>

<template>
  <div class="mt">
    <span class="k"><Term :en="label" :vi="vi ?? viOf(label)" /></span>
    <span v-if="pct != null" class="track"><i :style="{ width: `${Math.max(0, Math.min(100, pct))}%`, background: color }" /><u v-if="mark != null" :style="{ left: `${mark}%` }" /></span>
    <span v-else />
    <span class="num"><b :class="{ low: bad }">{{ value }}</b> <span v-if="note" class="dim">{{ note }}</span></span>
  </div>
</template>

<style scoped>
/* Cột do khung .meters chia, nên mọi hàng của một khối thẳng nhau. */
.mt { display: grid; grid-template-columns: subgrid; grid-column: 1 / -1; align-items: center; min-height: var(--ctl); }
.k { min-width: 0; }
.track { position: relative; height: 8px; border-radius: var(--rs); background: var(--well); overflow: hidden; }
.track i { position: absolute; inset: 0 auto 0 0; border-radius: var(--rs); }
.track u { position: absolute; top: 0; bottom: 0; width: 2px; background: var(--text); }
.num { text-align: right; white-space: nowrap; }
</style>
