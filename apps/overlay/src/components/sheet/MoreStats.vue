<script setup lang="ts">
// Các chỉ số còn lại do pob2 đo, xếp thành dải. Số bằng 0 thì bỏ.
import { computed } from "vue";
import { fmtNum, fmtStat, type StatSheet } from "../../api";
import { shortVi } from "../../terms";
import Term from "../ui/Term.vue";

const props = defineProps<{ sheet: StatSheet | null }>();
const more = computed(() => {
  const s = props.sheet;
  if (!s) return [];
  const pct = (v: number | null) => (v ? `${fmtNum(v)}%` : null);
  const num = (v: number | null, d = 0, unit = "") => (v ? fmtStat(v, d) + unit : null);
  const of = (a: number | null, b: number | null) => (a == null || b == null ? null : `${fmtNum(a)}/${fmtNum(b)}`);
  const l: [string, string | null][] = [
    ["Armour", num(s.armour)], ["Evasion", num(s.evasion)], ["Block", pct(s.blockChance)], ["Evade", pct(s.evadeChance)], ["Deflect", pct(s.deflectChance)],
    ["Critical Hit", s.critChance ? `${fmtNum(s.critChance)}%${s.critMultiplier != null ? ` x${fmtNum(s.critMultiplier, 2)}` : ""}` : null], ["Hit", pct(s.hitChance)], ["Attack Speed", num(s.speed, 2, "/s")],
    [(s.lifeRegen ?? 0) < 0 ? "Life Degeneration" : "Life Regeneration", num(s.lifeRegen == null ? null : Math.abs(s.lifeRegen), 1, "/s")],
    ["Passive Points", of(s.pointsUsed, s.pointsTotal)], ["Ascendancy Points", of(s.ascUsed, s.ascTotal)],
  ];
  return l.flatMap(([label, value]) => (value ? [{ label, value }] : []));
});
</script>

<template>
  <section v-if="more.length" class="pane kvs"><div v-for="x in more" :key="x.label"><Term :en="x.label" :vi="shortVi(x.label)" /><b>{{ x.value }}</b></div></section>
</template>

<style scoped>
.kvs { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: var(--s1) var(--s5); }
.kvs > div { display: flex; align-items: baseline; justify-content: space-between; gap: var(--s2); min-height: 24px; }
.kvs b { white-space: nowrap; }
</style>
