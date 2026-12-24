<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from "vue";
import { rememberWaystone } from "../../death";
import { matchMapMods } from "../../mapMods";
import { loadSheet, measureSheet, sheet } from "../../statsStore";
import { LIMITS, rateWaystone, type UserRating } from "../../waystone";

const props = defineProps<{ lines: string[]; text: string }>();

// 0 = chưa chấm, 1 = ổn, 2 = cẩn thận, 3 = nguy hiểm, 4 = bỏ qua map
const LEVELS = [
  { label: "chưa chấm", cls: "l0" },
  { label: "ổn", cls: "l1" },
  { label: "cẩn thận", cls: "l2" },
  { label: "nguy hiểm", cls: "l3" },
  { label: "bỏ map", cls: "l4" },
];
const VERDICT = { run: "Chạy được", careful: "Cẩn thận", skip: "Bỏ", unknown: "Chưa đủ dữ liệu" };
const KEY = (id: string) => `mapMods.rating.${id}`;

const ratings = reactive<Record<string, number>>({});
function getRating(id: string): UserRating {
  let v = ratings[id];
  if (v === undefined) {
    try { v = Number(localStorage.getItem(KEY(id))) || 0; } catch { v = 0; }
  }
  return (v >= 0 && v <= 4 ? v : 0) as UserRating;
}
function cycle(id: string) {
  const next = (getRating(id) + 1) % LEVELS.length;
  ratings[id] = next;
  try {
    if (next) localStorage.setItem(KEY(id), String(next));
    else localStorage.removeItem(KEY(id));
  } catch { /* bỏ qua */ }
}

// ---- Số đo pob2 gần nhất ----
const busy = ref(false);
const err = ref<string | null>(null);
onMounted(loadSheet);
async function measure() {
  busy.value = true;
  err.value = null;
  try {
    await measureSheet();
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = false;
  }
}
const stale = computed(() => {
  const s = sheet.value;
  return !!s?.measuredAt && s.xmlMtime != null && Date.parse(s.measuredAt) < s.xmlMtime;
});

const res = computed(() => matchMapMods(props.lines));
const rate = computed(() => rateWaystone(res.value.matched, sheet.value, { user: getRating, unmatched: res.value.unmatched }));
// Thẻ "Vì sao chết" nhắc lại các mod đáng lo của waystone soi gần nhất.
// Giờ soi tính theo món: đổi build hay đo lại chỉ đổi kết luận.
let seenAt = Date.now();
watch(() => props.text, () => {
  seenAt = Date.now();
  void loadSheet(); // cửa sổ chính có thể vừa đo lại
});
watch([() => props.text, rate], () => rememberWaystone({
  at: seenAt, verdict: rate.value.verdict, reasons: rate.value.reasons.filter((r) => r.w !== "note").map((r) => r.text),
}), { immediate: true });
const top = computed(() => rate.value.reasons[0] ?? null);
const headline = computed(() =>
  top.value?.text
  ?? (rate.value.verdict === "unknown" ? "Chưa đo build nên chưa tính được kháng."
    : rate.value.unrated.length ? "Mod đã chấm không có gì đáng lo." : "Không có mod đáng lo."),
);
/** Đọc thẳng dòng "Revives Available: N" trên món; không có thì không nói gì. */
const noRevive = computed(() => /Revives Available:\s*0\b/i.test(props.text));
const tip = `App tính từ kháng của build (không phải số pob2). Ngưỡng của app: đòn đau thêm từ ${LIMITS.careful}% là cẩn thận, từ ${LIMITS.skip}% là bỏ; `
  + `hồi phục chậm từ ${LIMITS.recoveryCareful}% là cẩn thận, từ ${LIMITS.recoverySkip}% là bỏ nếu build không có regen đáng kể.`;
</script>

<template>
  <div class="wsi" :class="rate.verdict">
    <div class="head" :title="tip">
      <b class="verdict">{{ VERDICT[rate.verdict] }}</b>
      <span v-if="noRevive" class="rev">Chết là mất map</span>
    </div>
    <div class="why" :title="tip">{{ headline }}</div>
    <div v-if="rate.unrated.length" class="dim">{{ rate.unrated.length }} dòng chưa chấm, chưa coi là an toàn.</div>
    <div v-if="stale" class="dim">Số đo cũ hơn file build.</div>
    <button v-if="rate.verdict === 'unknown' || stale" type="button" class="btn" :disabled="busy" @click="measure">
      {{ busy ? "Đang đo…" : "Đo build" }}
    </button>
    <div v-if="err" class="error">{{ err }}</div>
    <details>
      <summary>Chi tiết mod</summary>
      <div v-for="(r, i) in rate.reasons.slice(1)" :key="i">{{ r.text }}</div>
      <div v-for="(m, i) in res.matched" :key="m.id + ':' + i" class="row" :title="m.line">
        <button type="button" class="lv" :class="LEVELS[getRating(m.id)].cls" title="Bạn tự chấm: bấm để đổi" @click="cycle(m.id)">
          {{ LEVELS[getRating(m.id)].label }}
        </button>
        <span :class="{ strike: getRating(m.id) === 4 }">{{ m.short }}</span>
      </div>
      <div v-if="rate.unrated.length" class="dim">Chưa chấm: {{ rate.unrated.join("; ") }}</div>
      <div v-if="rate.good.length" class="dim">Thưởng thêm: {{ rate.good.join(" · ") }}</div>
    </details>
  </div>
</template>

<style scoped>
.wsi { border: 1px solid var(--border); border-radius: var(--radius); padding: var(--s2); margin: var(--s2) 0; font-size: var(--fs-m); }
.wsi.skip { border-color: var(--warn); }
.head { display: flex; align-items: baseline; gap: var(--s2); flex-wrap: wrap; }
.verdict { font-size: var(--fs-xl); }
.run .verdict { color: var(--ok); }
.careful .verdict { color: var(--gold); }
.skip .verdict, .rev { color: var(--warn); }
.unknown .verdict { color: var(--dim); }
.why { margin: 2px 0; }
.btn { min-height: 28px; margin-top: var(--s1); }
summary { color: var(--dim); }
.row { display: flex; align-items: center; gap: var(--s2); padding: 1px 0; }
.lv { min-width: 84px; min-height: 28px; flex: none; font-size: var(--fs-s); padding: 0 var(--s1); }
.lv.l1 { color: var(--ok); border-color: var(--ok); }
.lv.l2 { color: var(--gold); border-color: var(--gold); }
.lv.l3, .lv.l4 { color: var(--warn); border-color: var(--warn); }
.strike { text-decoration: line-through; opacity: 0.7; }
</style>
