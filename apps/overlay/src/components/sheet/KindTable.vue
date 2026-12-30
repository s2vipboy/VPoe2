<script setup lang="ts">
// Kháng và Maximum Hit theo từng loại sát thương của trang đang xem, cạnh là kháng của bên kia.
import { computed } from "vue";
import { fmtNum, fmtStat, type BuildView } from "../../api";
import { goalStats, nowStats } from "../../statsStore";
import { shortVi } from "../../terms";
import Term from "../ui/Term.vue";

/** `now`: có nhân vật để đo. */
const props = defineProps<{ mode: "now" | "goal"; now: boolean; build: BuildView | null }>();
const mine = computed(() => (props.now ? nowStats.sheet.value : null));
const goal = computed(() => (props.build ? goalStats.sheet.value : null));
const goalRes = computed(() => goal.value?.resists ?? props.build?.measured.resists ?? null);
const own = computed(() => props.mode === "now");
const sheet = computed(() => (own.value ? mine.value : goal.value));
/** Có bên kia để so. */
const pair = computed(() => (own.value ? !!props.build : props.now));

const KINDS = [["Physical", "phys"], ["Fire", "fire"], ["Cold", "cold"], ["Lightning", "lightning"], ["Chaos", "chaos"]] as const;
const short = (v: number) => (v >= 1000 && v < 1e6 ? `${fmtNum(v / 1000, 1)}k` : fmtStat(v));
const pct = (v: number | null | undefined) => (v == null ? "—" : `${fmtNum(v)}%`);
const kinds = computed(() => {
  const hits = KINDS.flatMap(([, k]) => sheet.value?.maxHit[k] ?? []);
  const min = hits.length > 1 ? Math.min(...hits) : null;
  return KINDS.map(([label, k]) => {
    const h = sheet.value?.maxHit[k] ?? null, base = { label, color: `var(--${k})`, hit: h == null ? "—" : short(h), weak: h != null && h === min };
    if (k === "phys") return { ...base, res: "", other: "", over: "", low: false };
    const a = mine.value?.resists[k], b = goalRes.value?.[k], over = sheet.value?.overcap?.[k];
    return { ...base, res: pct(own.value ? a : b), other: pct(own.value ? b : a), over: over && over > 0 ? `+${fmtNum(over)}` : "", low: a != null && a < (k === "chaos" ? 0 : 75) };
  });
});
</script>

<template>
  <table class="dt">
    <thead><tr><th /><th class="n">Kháng</th><th v-if="pair" class="n">{{ own ? "Mục tiêu" : "Bây giờ" }}</th><th class="n" :title="shortVi('Maximum Hit') ?? undefined">Maximum Hit</th></tr></thead>
    <tbody>
      <tr v-for="k in kinds" :key="k.label">
        <td><i class="dot" :style="{ background: k.color }" /><Term :en="k.label" :vi="shortVi(k.label)" /></td>
        <td class="n"><span v-if="k.over" class="dim" title="Kháng dư trên mức tối đa">{{ k.over }}</span> <b :class="{ low: own && k.low }">{{ k.res }}</b></td>
        <td v-if="pair" class="n" :class="!own && k.low ? 'low' : 'dim'">{{ k.other }}</td>
        <td class="n"><span v-if="k.weak" class="dim">yếu nhất</span> <b>{{ k.hit }}</b></td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
.dt td { white-space: nowrap; }
.dt :is(th, td) + :is(th, td) { padding-left: var(--s2); }
.dot { display: inline-block; width: 8px; height: 8px; margin-right: var(--s2); border-radius: 50%; }
</style>
