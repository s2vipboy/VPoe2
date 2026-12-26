<script setup lang="ts">
// Chỉ số chính của nhân vật và build mục tiêu, đều do pob2 đo. Dùng chung cho Bây giờ và Build → Tổng quan.
import { computed, ref } from "vue";
import { fmtNum, fmtStat, type BuildView } from "../../api";
import { statRows } from "../../character";
import { goalStats, nowStats } from "../../statsStore";
import { shortVi, statTerm } from "../../terms";
import Ago from "../ui/Ago.vue";
import GateAsk from "../ui/GateAsk.vue";
import Term from "../ui/Term.vue";

/** `who`: có nhân vật để đo. Không có thì bảng chỉ còn cột Mục tiêu. */
const props = defineProps<{ who: boolean; build: BuildView | null }>();
const now = computed(() => (props.who ? nowStats.sheet.value : null));
const goal = computed(() => (props.build ? goalStats.sheet.value : null));
const busy = computed(() => nowStats.busy.value || goalStats.busy.value);
const err = computed(() => nowStats.err.value ?? goalStats.err.value);
const measured = computed(() => (props.who ? now.value : goal.value));
/** Đo cả hai bên: số ghi trong plan của build có thể đo từ lâu, không so được. */
async function run() {
  nowStats.err.value = goalStats.err.value = null;
  if (props.who) await nowStats.run();
  if (props.build && !nowStats.err.value) await goalStats.run();
}
defineExpose({ run });

const NONE = { resists: {} } as BuildView["measured"];
const rows = computed(() => statRows(now.value, goal.value, props.build?.measured ?? NONE));
const show = (v: number | null, unit: string) => (v == null ? "—" : fmtStat(v) + unit);
const SHORT: Record<string, string> = { "Energy Shield": "ES" };
/** Còn cách mục tiêu bao xa; đã bằng thì trống. */
function gap(a: number | null, b: number | null, unit: string): string {
  if (a == null || b == null) return "";
  const d = b - a;
  if (d <= 0) return -d > Math.abs(b) * 0.05 ? "đã hơn" : "";
  if (unit || a <= 0) return `+${fmtNum(d)}${unit}`;
  const p = Math.round((d / a) * 100);
  return p ? `+${p}%` : "";
}
/** DPS của hai skill khác nhau thì không so được. */
const tips = computed<Record<string, string | undefined>>(() => {
  const a = now.value?.dpsKey, b = goal.value?.dpsKey, k = a ?? b;
  return {
    DPS: a && b && a !== b ? `Hai cột DPS đo theo hai cách (${a} và ${b}), chỉ nên xem để tham khảo.` : k ? `Đo theo ${statTerm(k).en}` : undefined,
    Spirit: "Spirit còn dư sau khi bật mọi skill. Âm là thiếu.",
  };
});
const notes = computed(() => (props.who ? now.value?.warnings ?? [] : [...(props.build?.measured.redText ?? []), ...(goal.value?.warnings ?? [])]));
const open = ref(false);
</script>

<template>
  <div class="stt">
    <table class="dt">
      <thead><tr><th /><th v-if="who" class="n">Bây giờ</th><th v-if="build" class="n">Mục tiêu</th><th v-if="who && build" class="n">Còn cách</th></tr></thead>
      <tbody>
        <tr v-for="r in rows" :key="r.key" :title="tips[r.key]">
          <td><Term :en="SHORT[r.key] ?? r.key" :vi="shortVi(SHORT[r.key] ?? r.key)" /></td>
          <td v-if="who" class="n"><b :class="{ low: r.bad }">{{ show(r.now, r.unit) }}</b></td>
          <td v-if="build" class="n"><b v-if="!who">{{ show(r.goal, r.unit) }}</b><template v-else>{{ show(r.goal, r.unit) }}</template></td>
          <td v-if="who && build" class="n dim">{{ gap(r.now, r.goal, r.unit) }}</td>
        </tr>
      </tbody>
    </table>
    <GateAsk :err="err" @ok="run"><div v-if="err" class="error" role="alert">{{ err }}</div></GateAsk>
    <div class="ft">
      <button type="button" :class="{ primary: !measured && !err }" :disabled="busy" title="pob2 tính trên máy, khoảng 10 giây" @click="run"><span v-if="busy" class="spin" /> {{ busy ? "Đang đo…" : measured ? "Đo lại" : "Đo bằng pob2" }}</button>
      <span v-if="measured && !busy" class="dim">pob2 đo <Ago :at="measured.measuredAt" /></span>
      <button v-if="notes.length" type="button" class="lk" :aria-expanded="open" @click="open = !open">{{ notes.length }} điều pob2 chưa tính đủ</button>
    </div>
    <div v-if="who && build && !goal && !busy" class="dim">Cột Mục tiêu là số ghi sẵn trong build, chưa đo trên máy này.</div>
    <ul v-if="open && notes.length" class="dim"><li v-for="(w, i) in notes" :key="i">{{ w }}</li></ul>
  </div>
</template>

<style scoped>
.stt { display: flex; flex-direction: column; gap: var(--s2); }
.dt td { white-space: nowrap; }
.dt :is(th, td) + :is(th, td) { padding-left: var(--s2); }
.ft { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s3); }
ul { margin: 0; padding-left: var(--s4); overflow-wrap: anywhere; }
</style>
