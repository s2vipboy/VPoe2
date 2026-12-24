<script setup lang="ts">
import { computed } from "vue";
import { fmtNum } from "../../api";
import Term from "../ui/Term.vue";

const props = defineProps<{ value: number; label: string; sub?: string | null; color?: string }>();
const R = 16;
const C = 2 * Math.PI * R;
const dash = computed(() => (Math.max(0, Math.min(100, props.value)) / 100) * C);
</script>

<template>
  <div class="ring">
    <svg viewBox="0 0 40 40" width="60" height="60">
      <circle cx="20" cy="20" :r="R" fill="none" stroke="rgba(0,0,0,0.45)" stroke-width="4" />
      <circle
        cx="20" cy="20" :r="R" fill="none" :stroke="color ?? 'var(--gold)'" stroke-width="4" stroke-linecap="butt"
        :stroke-dasharray="`${dash} ${C}`" transform="rotate(-90 20 20)"
      />
      <text x="20" y="23.5" text-anchor="middle" font-size="11" fill="var(--text)">{{ fmtNum(value) }}%</text>
    </svg>
    <div class="l"><Term :en="label" stack /></div>
    <div v-if="sub" class="s dim">{{ sub }}</div>
  </div>
</template>

<style scoped>
.ring { display: flex; flex-direction: column; align-items: center; min-width: 62px; }
.l { font-size: var(--fs-s); }
.s { font-size: var(--fs-s); }
</style>
