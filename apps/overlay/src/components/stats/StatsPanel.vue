<script setup lang="ts">
// Chỉ số chi tiết: mọi số một kiểu thanh. Chỉ hiện khi pob2 đã đo; nút đo nằm ở StatsTable.
import { computed } from "vue";
import { fmtNum, fmtStat, type StatSheet } from "../../api";
import { spiritBar, type Bar } from "../../meters";
import { shortVi } from "../../terms";
import Term from "../ui/Term.vue";
import Meter from "./Meter.vue";

const props = defineProps<{ sheet: StatSheet }>();
const s = computed(() => props.sheet);

const ELEMENTS = ["fire", "cold", "lightning", "chaos"] as const;
const TOP = 90;
/** Kháng: vạch ở 75%, phần dư ghi sau số. */
const resists = computed<Bar[]>(() => {
  const r = s.value.resists;
  return ELEMENTS.map((k) => {
    const v = r[k], over = s.value.overcap?.[k];
    return {
      label: k[0].toUpperCase() + k.slice(1), value: v == null ? "?" : `${fmtNum(v)}%`, pct: ((v ?? 0) / TOP) * 100, mark: (75 / TOP) * 100,
      color: `var(--${k})`, bad: v != null && v < (k === "chaos" ? 0 : 75), note: over != null && over > 0 ? `+${fmtNum(over)}` : null,
    };
  });
});
const pools = computed<Bar[]>(() => {
  const x = s.value;
  const held = (total: number | null, free: number | null) => (total != null && free != null && total - free >= 1 ? `giữ ${fmtStat(total - free)}` : null);
  const max = Math.max(1, x.life ?? 0, x.energyShield ?? 0, x.mana ?? 0);
  const l: Bar[] = [
    { label: "Life", value: fmtStat(x.life), pct: ((x.life ?? 0) / max) * 100, color: "var(--life)", note: held(x.life, x.lifeUnreserved) },
    { label: "ES", value: fmtStat(x.energyShield), pct: ((x.energyShield ?? 0) / max) * 100, color: "var(--es)" },
    { label: "Mana", value: fmtStat(x.mana), pct: ((x.mana ?? 0) / max) * 100, color: "var(--mana)", note: held(x.mana, x.manaUnreserved) },
  ];
  if (x.spirit != null) l.push(spiritBar(x.spirit, x.spiritUnreserved));
  return l;
});
const short = (v: number) => (v >= 1000 && v < 1e6 ? `${fmtNum(v / 1000, 1)}k` : fmtStat(v));
const hits = computed<Bar[]>(() => {
  const h = s.value.maxHit;
  const defs = [["Physical", h.phys, "phys"], ["Fire", h.fire, "fire"], ["Cold", h.cold, "cold"], ["Lightning", h.lightning, "lightning"], ["Chaos", h.chaos, "chaos"]] as const;
  const known = defs.flatMap((d) => (d[1] == null ? [] : [d[1]]));
  const max = Math.max(1, ...known), min = Math.min(...known);
  return defs.map(([label, v, color]) => ({
    label, value: v == null ? "?" : short(v), pct: ((v ?? 0) / max) * 100, color: `var(--${color})`, note: known.length > 1 && v === min ? "yếu nhất" : null,
  }));
});
const rates = computed<Bar[]>(() => {
  const x = s.value;
  const l: [string, number | null, string | null][] = [
    ["Critical Hit", x.critChance, x.critMultiplier != null ? `x${fmtNum(x.critMultiplier, 2)}` : null],
    ["Hit", x.hitChance, null], ["Evade", x.evadeChance, null], ["Block", x.blockChance, null], ["Deflect", x.deflectChance, null],
  ];
  return l.flatMap(([label, v, note]) => (v == null ? [] : [{ label, value: `${fmtNum(v)}%`, pct: v, note }]));
});
const others = computed<Bar[]>(() => {
  const x = s.value;
  const l: [string, number | null, number, string][] = [
    ["Armour", x.armour, 0, ""], ["Evasion", x.evasion, 0, ""], ["Attack Speed", x.speed, 2, "/s"],
    [(x.lifeRegen ?? 0) < 0 ? "Life Degeneration" : "Life Regeneration", x.lifeRegen == null ? null : Math.abs(x.lifeRegen), 1, "/s"],
  ];
  const of = (label: string, a: number | null, b: number | null): Bar[] => (a == null || b == null ? [] : [{ label, value: `${fmtNum(a)}/${fmtNum(b)}` }]);
  return [...l.flatMap(([label, v, d, unit]) => (v == null ? [] : [{ label, value: fmtStat(v, d) + unit }])),
    ...of("Passive Points", x.pointsUsed, x.pointsTotal), ...of("Ascendancy Points", x.ascUsed, x.ascTotal)];
});
const blocks = computed(() => [
  { title: "Resistances", bars: resists.value },
  { title: "Life, Mana, Spirit", bars: pools.value },
  { title: "Maximum Hit", bars: hits.value },
  { title: "Tỉ lệ", bars: rates.value },
].filter((b) => b.bars.length));
</script>

<template>
  <div class="blocks">
    <section v-for="b in blocks" :key="b.title" class="pane">
      <h2><Term :en="b.title" :vi="shortVi(b.title)" /></h2>
      <div class="meters"><Meter v-for="x in b.bars" :key="x.label" v-bind="x" :vi="shortVi(x.label)" /></div>
    </section>
    <section v-if="others.length" class="pane all">
      <h2>Khác</h2>
      <div class="two"><div v-for="x in others" :key="x.label" class="kv"><Term :en="x.label" /><b>{{ x.value }}</b></div></div>
    </section>
  </div>
</template>

<style scoped>
.blocks { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: var(--s3); }
h2 { margin-bottom: var(--s1); }
.all { grid-column: 1 / -1; }
.two { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); column-gap: var(--s5); }
.kv { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); min-height: var(--ctl); }
</style>
