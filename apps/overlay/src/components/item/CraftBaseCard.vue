<script setup lang="ts">
// Thẻ "Phôi craft" (spec 31): món trắng/xanh này có đáng giữ không, nên săn mod nào, craft tiếp ra sao.
import { computed, onUnmounted, ref, watch } from "vue";
import { api, type CraftBase, type CraftGain, type CraftWant, type FreePlan } from "../../api";
import { pct, weightsNote } from "../../chance";
import { currencyIcon } from "../../currencyIcons";
import RouteList from "../craft/RouteList.vue";
import ReadyPrice from "./ReadyPrice.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import StatText from "../ui/StatText.vue";

const props = defineProps<{ text: string; seq: number; itemClass: string }>();
const c = ref<CraftBase | null>(null);
const err = ref<string | null>(null);
const busy = ref(false);
const picked = ref<Set<string>>(new Set());
const plan = ref<FreePlan | null>(null);
const planning = ref(false);
const kept = ref(false);
let run = 0;
/** Tăng khi đổi món hoặc đổi mod đã chọn: bỏ lộ trình của lựa chọn cũ. */
let asked = 0;

watch(() => props.seq, async () => {
  const my = ++run;
  asked++;
  c.value = plan.value = err.value = null;
  planning.value = kept.value = false;
  busy.value = true;
  try {
    const r = await api.craftBase(props.text);
    if (my !== run) return;
    c.value = r;
    // Chọn sẵn mod lợi nhất ở bên chưa có mod đẹp.
    picked.value = new Set([true, false].flatMap((p) => (r.have.some((m) => m.keep && m.prefix === p) ? [] : (r.want.find((w) => w.prefix === p)?.family ?? []))));
  } catch (e) {
    if (my === run) err.value = String(e);
  } finally {
    if (my === run) busy.value = false;
  }
}, { immediate: true });

/** Món Rare có tối đa 3 Prefix và 3 Suffix, tính cả mod đẹp đang giữ. */
const MAX_SIDE = 3;
/** Từ chừng này mod, pob2 tính 10–20 giây và giá craft tăng vọt (đo 23/12/2026). */
const MANY = 4;
const chosen = computed(() => {
  const all = [...(c.value?.have.filter((m) => m.keep) ?? []), ...(c.value?.want.filter((w) => picked.value.has(w.family)) ?? [])];
  const prefix = all.filter((m) => m.prefix).length;
  return { total: all.length, prefix, suffix: all.length - prefix };
});
const full = (w: CraftWant) => !picked.value.has(w.family) && (w.prefix ? chosen.value.prefix : chosen.value.suffix) >= MAX_SIDE;

/** Số giây đã chờ, để thấy app vẫn đang chạy. */
const waited = ref(0);
let timer: ReturnType<typeof setInterval> | undefined;
watch(planning, (on) => {
  clearInterval(timer);
  waited.value = 0;
  if (on) timer = setInterval(() => waited.value++, 1000);
});
onUnmounted(() => clearInterval(timer));

function toggle(w: CraftWant) {
  const s = new Set(picked.value);
  if (!s.delete(w.family)) s.add(w.family);
  picked.value = s;
  plan.value = null;
  planning.value = false;
  asked++;
}
async function route() {
  if (!c.value) return;
  const my = ++asked;
  planning.value = true;
  err.value = null;
  try {
    const want = [
      ...c.value.have.filter((m) => m.keep).map((m) => `T${m.tier} ${m.family}`), // mod đẹp đang có: đừng craft mất
      ...c.value.want.filter((w) => picked.value.has(w.family)).map((w) => `T${w.targetTier} ${w.family}`),
    ];
    const p = await api.craftBaseRoute(props.text, want);
    if (my === asked) plan.value = p;
  } catch (e) {
    if (my === asked) err.value = String(e);
  } finally {
    if (my === asked) planning.value = false;
  }
}
async function keep() {
  if (!c.value) return;
  try {
    await api.filterKeep(c.value.base, Math.min(c.value.ilvl, 75), !kept.value);
    kept.value = !kept.value;
  } catch (e) {
    err.value = String(e);
  }
}
const targetLines = computed(() => [
  ...(c.value?.have.filter((m) => m.keep).map((m) => m.text) ?? []),
  ...(c.value?.want.filter((w) => picked.value.has(w.family)).map((w) => w.targetText) ?? []),
]);
const exalt = computed(() => currencyIcon("Exalted Orb"));
/** Lộ trình đầu bắt đầu bằng "Restart": món đang cầm không giúp gì cho mục tiêu. */
const restarts = computed(() => plan.value?.routes[0]?.steps[0]?.action.startsWith("Restart") ?? false);
const COLOR = { keep: "var(--ok)", sell: "var(--gold)", skip: "var(--dim)" };
const color = computed(() => (c.value ? COLOR[c.value.verdict] : "var(--dim)"));
const gain = (g: CraftGain) => [["DPS", g.dps], ["EHP", g.ehp]].filter(([, v]) => Math.abs(v as number) >= 0.05).map(([k, v]) => `${k} ${(v as number) > 0 ? "+" : ""}${(v as number).toFixed(1)}%`).join(" · ") || "không đổi";
</script>

<template>
  <section class="cb" :style="{ borderLeftColor: color }">
    <div v-if="busy" class="dim">Đang xem có đáng craft không…</div>
    <template v-else-if="c">
      <b class="lbl" :style="{ color }">{{ c.label }}</b>
      <ul><li v-for="r in c.reasons" :key="r">{{ r }}</li></ul>
      <p v-if="c.measureError" class="warnbox">Chưa đo được trên build: {{ c.measureError }}</p>
      <template v-if="c.want.length">
        <div class="h" title="PoB2 đo từng mod ở tier tốt nhất base này roll được, so với chính base này khi chưa có mod.">Mod nên săn cho build ({{ c.slot }})</div>
        <label v-for="w in c.want" :key="w.family" class="w" :class="{ off: !picked.has(w.family) }" :title="full(w) ? `Một món chỉ có tối đa ${MAX_SIDE} ${w.prefix ? 'Prefix' : 'Suffix'}. Bỏ bớt một mod cùng loại trước.` : undefined">
          <input type="checkbox" :checked="picked.has(w.family)" :disabled="full(w)" @change="toggle(w)" />
          <span class="side" :title="w.prefix ? 'Prefix' : 'Suffix'">{{ w.prefix ? "P" : "S" }}{{ w.bestTier }}</span>
          <span class="mod"><StatText :text="w.text" /></span>
          <span class="up">{{ gain(w.gain) }}</span>
          <span v-if="w.chance != null" class="odds" :title="`Một Exalted Orb trên món Rare còn trống ra mod này ở T${w.targetTier} trở lên.\n${weightsNote(c.weights)}`">{{ pct(w.chance) }} mỗi <ItemIcon v-if="exalt" class="ex" :src="exalt" :size="18" /> Exalt</span>
        </label>
        <p v-if="chosen.total >= MANY" class="dim">Đang chọn {{ chosen.total }} mod: tính mất 10–20 giây trở lên, giá craft thường từ vài trăm Ex. Nên chọn 2–3 mod.</p>
      </template>
      <div class="acts">
        <button v-if="c.want.length" type="button" class="primary" :disabled="planning || !picked.size" @click="route">{{ planning ? `Đang tính… ${waited} giây` : "Cách craft" }}</button>
        <ReadyPrice v-if="c.want.length" :item-class="itemClass" :base="c.base" :ilvl="c.ilvl" :lines="targetLines" />
        <button type="button" :aria-pressed="kept" title="Thêm base này vào item filter. Có hiệu lực từ lần cài filter kế tiếp (Đồ → Filter)." @click="keep">{{ kept ? "Đã thêm vào filter" : "Luôn hiện base này" }}</button>
      </div>
      <template v-if="plan">
        <p v-if="!plan.feasible || !plan.routes.length" class="warnbox">pob2 không tìm được cách craft ra đủ các mod này. Bỏ bớt một mod rồi thử lại.</p>
        <p v-else-if="restarts" class="warnbox">pob2 thấy lấy base trắng mới rẻ hơn dùng món này.</p>
        <RouteList v-if="plan.routes.length" :routes="plan.routes" open />
      </template>
    </template>
    <p v-if="err" class="dim">{{ err }}</p>
  </section>
</template>

<style scoped>
.cb { border: 1px solid var(--border-soft); border-left-width: 3px; border-radius: var(--radius); padding: var(--s2) var(--s3); margin-bottom: var(--s2); background: var(--bg-raise); }
.lbl { font-size: var(--fs-l); }
ul { margin: var(--s1) 0 var(--s2); }
.cb p { margin: var(--s1) 0; }
.h { color: var(--dim); font-weight: 600; }
/* Lợi ích và xác suất chồng hai dòng bên phải, nhường chỗ cho tên mod. */
.w { display: grid; grid-template-columns: 21px 2em minmax(0, 1fr) auto; align-items: center; gap: 0 var(--s2); padding: 3px 0; border-bottom: 1px solid var(--border-faint); min-height: var(--ctl); cursor: pointer; }
.w > input, .side, .mod { grid-row: 1 / span 2; }
.w > .up, .w > .odds { grid-column: 4; text-align: right; }
.w > .up:last-child { grid-row: 1 / span 2; }
.side { font-size: var(--fs-s); color: var(--dim); }
.mod { color: var(--mod); overflow-wrap: anywhere; }
.up, .odds { white-space: nowrap; }
.odds { font-size: var(--fs-s); color: var(--dim); }
.ex { vertical-align: middle; }
.w.off .mod, .w.off .up { color: var(--dim); }
.acts { display: flex; flex-wrap: wrap; gap: var(--s2); margin-top: var(--s2); }
</style>
