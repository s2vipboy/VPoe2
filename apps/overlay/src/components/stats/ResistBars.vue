<script setup lang="ts">
import { computed } from "vue";
import { fmtNum } from "../../api";
import Term from "../ui/Term.vue";

type N = number | null;
const props = defineProps<{
  fire: N; cold: N; lightning: N; chaos: N;
  overcap?: { fire: N; cold: N; lightning: N; chaos: N } | null;
}>();

const MAX = 90;
const rows = computed(() => {
  const defs = [
    { k: "fire", label: "Fire", color: "#e0533d" },
    { k: "cold", label: "Cold", color: "#5fb0ff" },
    { k: "lightning", label: "Lightning", color: "#e6c35c" },
    { k: "chaos", label: "Chaos", color: "#b06ad8" },
  ] as const;
  return defs.map((d) => {
    const v = props[d.k];
    const oc = props.overcap?.[d.k] ?? null;
    return {
      ...d,
      v,
      pct: v == null ? 0 : Math.max(0, Math.min(MAX, v)) / MAX * 100,
      low: v != null && v < 75,
      oc: oc != null && oc > 0 ? oc : null,
    };
  });
});
const capPct = (75 / MAX) * 100;
</script>

<template>
  <div class="rb">
    <div v-for="r in rows" :key="r.k" class="r">
      <span class="n"><Term :en="r.label" /></span>
      <div class="bar">
        <div class="fill" :style="{ width: r.pct + '%', background: r.color }" />
        <div class="cap" :style="{ left: capPct + '%' }" />
      </div>
      <span class="val" :class="{ low: r.low }">{{ r.v == null ? "?" : fmtNum(r.v) + "%" }}</span>
      <span class="oc dim">{{ r.oc != null ? "+" + fmtNum(r.oc) : "" }}</span>
    </div>
  </div>
</template>

<style scoped>
/* Cột nhãn rộng theo chữ dài nhất, kể cả khi bật tiếng Việt bên cạnh. */
.rb { display: grid; grid-template-columns: max-content 1fr auto minmax(28px, auto); align-items: center; gap: 4px var(--s2); font-size: var(--fs-m); }
.r { display: contents; }
.bar { position: relative; height: 6px; background: rgba(0, 0, 0, 0.4); border-radius: 3px; }
.fill { height: 100%; border-radius: 3px; }
.cap { position: absolute; top: -2px; bottom: -2px; width: 1px; background: var(--text); opacity: 0.8; }
.val { text-align: right; }
.val.low { color: var(--warn); }
.oc { font-size: var(--fs-s); }
</style>
