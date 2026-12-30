<script setup lang="ts">
// Đầu trang Bây giờ và Build: ai, đánh bao nhiêu, chịu được bao nhiêu. Số lớn là của trang đang xem, dưới nó là bên kia.
import { computed, onMounted, ref, watch } from "vue";
import { fmtNum, fmtStat, type BuildView } from "../../api";
import { statRows } from "../../character";
import { goalStats, nowStats } from "../../statsStore";
import { gemVi, shortVi, statTerm } from "../../terms";
import type { Picked } from "../../tree/summary";
import { classPortrait } from "../../tree/treeData";
import Term from "../ui/Term.vue";
import NodeIcon from "./NodeIcon.vue";
import type { Who } from "./Sheet.vue";

/** `now`: có nhân vật để đo. */
const props = defineProps<{ mode: "now" | "goal"; who: Who; now: boolean; build: BuildView | null; ascendancy: Picked[] }>();

const face = ref<HTMLCanvasElement | null>(null);
const hasFace = ref(false);
let seq = 0;
async function drawFace() {
  const my = ++seq;
  const img = props.who.class ? await classPortrait(props.who.class, props.who.ascId, 128) : null;
  if (my !== seq) return img?.close();
  hasFace.value = !!img;
  if (img && face.value) face.value.getContext("2d")?.drawImage(img, 0, 0);
  img?.close();
}
onMounted(drawFace);
watch(() => [props.who.class, props.who.ascId], drawFace);

const mine = computed(() => (props.now ? nowStats.sheet.value : null));
const goal = computed(() => (props.build ? goalStats.sheet.value : null));
/** Số đo của trang đang xem. */
const sheet = computed(() => (props.mode === "now" ? mine.value : goal.value));

interface Big { key: string; label: string; main: number | null; sub: number | null; gap: string; bad?: boolean; note?: string | null; color?: string; tip?: string }
/** Nhân vật còn cách mục tiêu bao xa; đã bằng thì trống. */
function gap(a: number | null, b: number | null): string {
  if (a == null || b == null) return "";
  const d = b - a;
  if (d <= 0) return -d > Math.abs(b) * 0.05 ? "đã hơn" : "";
  const p = a > 0 ? Math.round((d / a) * 100) : 0;
  return p ? `+${p}%` : "";
}
function big(key: string, label: string, a: number | null, b: number | null, more: Partial<Big> = {}): Big {
  const own = props.mode === "now";
  return { key, label, main: own ? a : b, sub: own ? b : a, gap: gap(a, b), ...more };
}
const rows = computed(() => new Map(statRows(mine.value, goal.value, props.build?.measured ?? { resists: {} }).map((r) => [r.key, r])));
const row = (key: string, label: string, more: Partial<Big> = {}) => {
  const r = rows.value.get(key);
  return big(key, label, r?.now ?? null, r?.goal ?? null, { bad: props.mode === "now" && r?.bad, ...more });
};
/** Phần bị skill giữ. */
const held = (total?: number | null, free?: number | null) => (total != null && free != null && total - free >= 1 ? `giữ ${fmtStat(total - free)}` : null);
/** DPS của hai skill khác nhau thì không so được. */
const dpsTip = computed(() => {
  const a = mine.value?.dpsKey, b = goal.value?.dpsKey, k = a ?? b;
  return a && b && a !== b ? `Hai số DPS đo theo hai cách (${a} và ${b}), chỉ nên xem để tham khảo.` : k ? `Đo theo ${statTerm(k).en}` : undefined;
});
const top = computed(() => [row("DPS", "DPS", { tip: dpsTip.value }), row("EHP", "EHP")]);
const pools = computed(() => {
  const s = sheet.value;
  return [
    row("Life", "Life", { color: "var(--life)", note: held(s?.life, s?.lifeUnreserved) }),
    ...(rows.value.has("Energy Shield") ? [row("Energy Shield", "ES", { color: "var(--es)" })] : []),
    big("Mana", "Mana", mine.value?.mana ?? null, goal.value?.mana ?? null, { color: "var(--mana)", note: held(s?.mana, s?.manaUnreserved) }),
    row("Spirit", "Spirit", { gap: "", color: "var(--spirit)", tip: "Spirit còn dư sau khi bật mọi skill. Âm là thiếu.", note: s?.spirit != null && s.spiritUnreserved != null ? `dùng ${fmtNum(s.spirit - s.spiritUnreserved)}/${fmtNum(s.spirit)}` : null }),
  ];
});
const show = (v: number | null) => (v == null ? "—" : fmtStat(v));
const other = (v: number) => (props.mode === "now" ? `mục tiêu ${show(v)}` : `bây giờ ${show(v)}`);
</script>

<template>
  <section class="pane hero">
    <canvas v-show="hasFace" ref="face" width="128" height="128" class="face" aria-hidden="true" />
    <div class="id">
      <h2>{{ who.name }}</h2>
      <div class="dim"><template v-if="who.level">lv {{ who.level }}</template><template v-if="who.level && who.mainSkill"> · </template><Term v-if="who.mainSkill" :en="who.mainSkill" :vi="gemVi(who.mainSkill)" /></div>
      <div v-if="ascendancy.length" class="asc"><NodeIcon v-for="n in ascendancy" :key="n.id" :node="n" :size="26" /></div>
    </div>
    <dl v-for="(l, i) in [top, pools]" :key="i" :class="i ? 'pools' : 'top'">
      <div v-for="x in l" :key="x.key" :title="x.tip" :style="x.color ? { '--c': x.color } : undefined">
        <dt><Term :en="x.label" :vi="shortVi(x.label)" /></dt>
        <dd :class="{ low: x.bad }">{{ show(x.main) }}</dd>
        <dd v-if="x.note" class="to">{{ x.note }}</dd>
        <dd v-if="x.sub != null" class="to">{{ other(x.sub) }} <b v-if="x.gap" title="Nhân vật của bạn còn cách mục tiêu bao xa">{{ x.gap }}</b></dd>
      </div>
    </dl>
  </section>
</template>

<style scoped>
.hero { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: var(--s3) var(--s4); }
.face { width: 64px; height: 64px; border: 1px solid var(--rule); border-radius: var(--rs); }
.face[style*="none"] + .id { grid-column: 1 / 3; }
h2 { font-size: var(--fs-xl); line-height: 1.25; }
.asc { display: flex; flex-wrap: wrap; gap: var(--s1); margin-top: var(--s1); }
dl, dd { margin: 0; }
dt { color: var(--dim); }
dd { font-size: var(--fs-xl); font-weight: 600; line-height: 1.25; }
.to { font-size: var(--fs); font-weight: 400; color: var(--dim); }
.to b { font-weight: 400; color: var(--text); white-space: nowrap; }
.top { display: flex; gap: var(--s5); text-align: right; }
.pools { grid-column: 1 / -1; display: grid; grid-template-columns: repeat(auto-fit, minmax(108px, 1fr)); gap: var(--s2) var(--s4); }
.pools > div { padding-top: var(--s1); border-top: 2px solid var(--c); }
@container (max-width: 600px) {
  .hero { grid-template-columns: auto minmax(0, 1fr); }
  .top { grid-column: 1 / -1; text-align: left; }
}
</style>
