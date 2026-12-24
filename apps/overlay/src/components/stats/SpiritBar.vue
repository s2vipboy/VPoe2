<script setup lang="ts">
import { computed } from "vue";
import { fmtNum } from "../../api";
import Term from "../ui/Term.vue";

// Thanh Spirit dùng/tổng. `free` có thể âm (thiếu Spirit).
const props = defineProps<{ total: number | null; free: number | null; compact?: boolean }>();

const used = computed(() => (props.total != null && props.free != null ? props.total - props.free : null));
const neg = computed(() => props.free != null && props.free < 0);
const pct = computed(() => {
  if (used.value == null || !props.total || props.total <= 0) return neg.value ? 100 : 0;
  return Math.max(0, Math.min(100, (used.value / props.total) * 100));
});
</script>

<template>
  <div class="sp">
    <span class="n"><Term en="Spirit" stack /></span>
    <div class="bar"><div class="fill" :class="{ neg }" :style="{ width: pct + '%' }" /></div>
    <span class="val" :class="{ neg }">
      <template v-if="used != null && total != null">dùng {{ fmtNum(used) }}/{{ fmtNum(total) }}</template>
      <template v-else>?</template>
    </span>
    <span v-if="neg && free != null" class="warn">thiếu {{ fmtNum(-free) }} Spirit</span>
  </div>
</template>

<style scoped>
.sp { display: flex; align-items: center; gap: 6px; font-size: var(--fs-m); flex-wrap: wrap; }
/* Cùng bề rộng cột với PoolBars. */
.n { color: var(--k-spirit); width: 118px; }
.val { min-width: 112px; text-align: right; }
.bar { flex: 1; min-width: 80px; height: 9px; background: rgba(0, 0, 0, 0.4); border: 1px solid var(--border-faint); border-radius: 2px; }
.fill { height: 100%; background: var(--k-spirit); }
.fill.neg { background: var(--warn); }
.val.neg, .warn { color: var(--warn); }
.warn { font-size: var(--fs-s); }
</style>
