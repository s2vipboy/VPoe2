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
const calm = computed(() => new Set(rate.value.reasons.filter((r) => r.w === "note").flatMap((r) => r.mods)).size);
// Thẻ "Vì sao chết" và bảng Endgame nhắc lại các mod đáng lo của waystone soi gần nhất.
// Giờ soi tính theo món: đổi build hay đo lại chỉ đổi kết luận.
let seenAt = Date.now();
watch(() => props.text, () => {
  seenAt = Date.now();
  void loadSheet(); // cửa sổ chính có thể vừa đo lại
});
watch([() => props.text, rate], () => rememberWaystone({
  at: seenAt, verdict: rate.value.verdict, reasons: rate.value.reasons.filter((r) => r.w !== "note").map((r) => r.text),
  skips: rate.value.reasons.filter((r) => r.w === "skip").length, calm: calm.value, tier: Number(/Tier:? (\d+)/i.exec(props.text)?.[1]) || null,
}), { immediate: true });
const headline = computed(() => (rate.value.verdict === "unknown" ? "Chưa đo build nên chưa tính được kháng."
    : rate.value.unrated.length ? "Mod đã chấm không có gì đáng lo." : "Không có mod đáng lo."));
const NAME = { skip: "Nguy hiểm", careful: "Cẩn thận", good: "Có lợi" };
/** Mỗi hàng một chuyện đáng nói: dòng gốc trên món và lý do; mod vô hại chỉ đếm số. */
const rows = computed(() => {
  const of = (ids: string[]) => [...new Set(res.value.matched.filter((m) => ids.includes(m.id)).map((m) => m.line))];
  const l = rate.value.reasons.flatMap((r) => (r.w === "note" ? [] : [{ w: r.w as "skip" | "careful" | "good", lines: of(r.mods), text: r.text }]));
  const good = res.value.matched.filter((m) => rate.value.good.includes(m.short)).map((m) => m.line);
  return good.length ? [...l, { w: "good" as const, lines: good, text: "" }] : l;
});
const bad = computed(() => rows.value.filter((r) => r.w !== "good").length);
/** Đọc thẳng dòng "Revives Available: N" trên món; không có thì không nói gì. */
const noRevive = computed(() => /Revives Available:\s*0\b/i.test(props.text));
const tip = `App tính từ kháng của build (không phải số pob2). Ngưỡng của app: đòn đau thêm từ ${LIMITS.careful}% là cẩn thận, từ ${LIMITS.skip}% là bỏ; `
  + `hồi phục chậm từ ${LIMITS.recoveryCareful}% là cẩn thận, từ ${LIMITS.recoverySkip}% là bỏ nếu build không có regen đáng kể.`;
</script>

<template>
  <section class="wsi" :class="rate.verdict" :title="tip">
    <h2>{{ VERDICT[rate.verdict] }}<template v-if="bad">: {{ bad }} mod đáng lo với bạn</template></h2>
    <div v-if="noRevive" class="low">Chết là mất map.</div>
    <div v-if="!rows.length" class="dim">{{ headline }}</div>
    <div v-for="(r, i) in rows" :key="i" class="mk" :class="r.w">
      <b>{{ NAME[r.w] }}</b>
      <div><div v-for="l in r.lines" :key="l" class="en">{{ l }}</div><div class="dim">{{ r.text }}</div></div>
    </div>
    <div v-if="calm" class="dim">{{ calm }} mod khác không đáng ngại.</div>
    <div v-if="rate.unrated.length" class="dim">{{ rate.unrated.length }} dòng chưa chấm được: {{ rate.unrated.join("; ") }}</div>
    <button v-if="rate.verdict === 'unknown' || stale" type="button" :disabled="busy" @click="measure">{{ busy ? "Đang đo…" : stale ? "Đo lại build (số cũ hơn file build)" : "Đo build" }}</button>
    <div v-if="err" class="error">{{ err }}</div>
    <details v-if="res.matched.length">
      <summary class="dim">Tự chấm từng mod</summary>
      <div v-for="(m, i) in res.matched" :key="m.id + ':' + i" class="row">
        <span :class="{ strike: getRating(m.id) === 4 }">{{ m.line }}</span>
        <button type="button" class="lv" :class="LEVELS[getRating(m.id)].cls" title="Bấm để đổi mức" @click="cycle(m.id)">{{ LEVELS[getRating(m.id)].label }}</button>
      </div>
    </details>
  </section>
</template>

<style scoped>
.wsi { display: flex; flex-direction: column; gap: var(--s1); }
.run h2 { color: var(--ok); }
.careful h2 { color: var(--amber); }
.skip h2 { color: var(--warn); }
.unknown h2 { color: var(--dim); }
.mk { display: grid; grid-template-columns: 88px minmax(0, 1fr); gap: var(--s3); padding: 6px var(--s2); border-radius: var(--rs); }
.mk.skip { background: var(--warn-bg); } .mk.skip b { color: var(--warn); }
.mk.careful { background: var(--amber-bg); } .mk.careful b { color: var(--amber); }
.mk.good { background: var(--ok-bg); } .mk.good b { color: var(--ok); }
.en { color: var(--mod); }
.wsi > button { align-self: flex-start; }
.row { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); margin: 0; min-height: 32px; border-top: 1px solid var(--border-faint); }
.lv { min-width: 88px; flex: none; }
.lv.l0 { color: var(--dim); }
.lv.l1 { color: var(--ok); }
.lv.l2 { color: var(--amber); }
.lv.l3, .lv.l4 { color: var(--warn); }
.strike { text-decoration: line-through; color: var(--dim); }
</style>
