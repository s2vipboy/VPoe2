<script setup lang="ts">
import { dec } from "../../i18n";
import { computed } from "vue";
import Term from "../ui/Term.vue";

type N = number | null;
const props = defineProps<{ phys: N; fire: N; cold: N; lightning: N; chaos: N }>();

function short(v: number | null): string {
  if (v == null) return "?";
  const a = Math.abs(v);
  if (a >= 1e6) return dec((v / 1e6).toFixed(1)) + "M";
  if (a >= 1e3) return dec((v / 1e3).toFixed(1)) + "k";
  return String(Math.round(v));
}

const cols = computed(() => {
  const defs = [
    { label: "Physical", v: props.phys, color: "#b8b8b8" },
    { label: "Fire", v: props.fire, color: "#e0533d" },
    { label: "Cold", v: props.cold, color: "#5fb0ff" },
    { label: "Lightning", v: props.lightning, color: "#e6c35c" },
    { label: "Chaos", v: props.chaos, color: "#b06ad8" },
  ];
  const known = defs.filter((d) => d.v != null).map((d) => d.v as number);
  const max = Math.max(1, ...known);
  const min = known.length ? Math.min(...known) : null;
  return defs.map((d) => ({
    ...d,
    h: d.v == null ? 0 : Math.max(2, (Math.max(0, d.v) / max) * 100),
    weak: min != null && d.v === min && known.length > 1,
    text: short(d.v),
  }));
});
</script>

<template>
  <div class="mh">
    <div v-for="c in cols" :key="c.label" class="c">
      <div class="num">{{ c.text }}</div>
      <div class="area">
        <div class="col" :class="{ weak: c.weak }" :style="{ height: c.h + '%', background: c.color }" />
      </div>
      <div class="lab"><Term :en="c.label" stack /></div>
      <div class="wk"><Term v-if="c.weak" en="Weakest" stack /></div>
    </div>
  </div>
</template>

<style scoped>
.mh { display: grid; grid-template-columns: repeat(5, 1fr); gap: 6px; }
.c { display: flex; flex-direction: column; align-items: center; font-size: var(--fs-m); min-width: 0; }
.area { height: 64px; width: 100%; display: flex; align-items: flex-end; }
.col { width: 100%; border-radius: 2px 2px 0 0; opacity: 0.85; box-sizing: border-box; }
.col.weak { opacity: 1; border: 2px solid var(--warn); }
.wk { color: var(--warn); font-size: var(--fs-s); min-height: 12px; text-align: center; }
.lab { text-align: center; }
</style>
