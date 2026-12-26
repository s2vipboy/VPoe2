<script setup lang="ts">
// So một món đang copy với đồ đang mặc: pob2 đo DPS, EHP, Life và mọi chỉ số đổi theo.
import { ref, watch } from "vue";
import { api, fmtNum, type CheckResult, type ClipRead, type FitResult, type Incoming } from "../../api";
import { slotLabel } from "../../character";
import { deltaClass } from "../../price";
import { rarityColor } from "../../rarity";
import { statTerm, vi as viOf } from "../../terms";
import Term from "../ui/Term.vue";
import GateAsk from "../ui/GateAsk.vue";

const props = defineProps<{ incoming: Incoming | null }>();
const emit = defineEmits<{ (e: "clip", r: ClipRead): void }>();

// --- Kiểm đồ ---
const checking = ref(false);
const checkErr = ref<string | null>(null);
const result = ref<CheckResult | null>(null);
const parseErr = ref<string | null>(null);
const expanded = ref<Record<string, boolean>>({});
let lastSeq = 0;

/** Món mới hơn đang được kiểm thì bỏ kết quả của món cũ. */
let run = 0;
let lastText = "";

// --- Build khác dùng được món này không (tối đa 4 build, mỗi build 1 lần pob2) ---
const fit = ref<FitResult | null>(null);
const fitBusy = ref(false);
async function runFit() {
  const my = run;
  fitBusy.value = true;
  try {
    const r = await api.buildsThatUse(lastText);
    if (my === run) fit.value = r;
  } catch (e) {
    if (my === run) checkErr.value = String(e);
  } finally {
    fitBusy.value = false;
  }
}

async function runCheck(text: string) {
  const my = ++run;
  fit.value = null;
  lastText = text;
  checking.value = true;
  checkErr.value = null;
  parseErr.value = null;
  result.value = null;
  expanded.value = {};
  try {
    const r = await api.checkItem(text);
    if (my === run) result.value = r;
  } catch (e) {
    if (my === run) checkErr.value = String(e);
  } finally {
    if (my === run) checking.value = false;
  }
}

watch(
  () => props.incoming,
  (inc) => {
    if (!inc || inc.target !== "build" || inc.seq === lastSeq) return;
    lastSeq = inc.seq;
    if (!inc.item) {
      result.value = null;
      checkErr.value = null;
      parseErr.value = inc.error ?? "Không đọc được món đồ từ text đã copy.";
      return;
    }
    void runCheck(inc.text);
  },
  { immediate: true },
);

async function readClip() {
  checkErr.value = null;
  parseErr.value = null;
  try {
    emit("clip", await api.readClipboardOnce());
  } catch (e) {
    checkErr.value = String(e);
  }
}

interface Row { key: string; en: string; vi: string | null; before: number; after: number }
/** Ba số chính đứng trên, rồi các chỉ số đổi nhiều nhất. */
function rowsOf(r: CheckResult["results"][number]): Row[] {
  const dps = statTerm(r.dpsKey);
  const main: Row[] = [
    { key: r.dpsKey, en: dps.en, vi: dps.vi ?? null, before: r.dpsBefore, after: r.dpsAfter },
    { key: "EHP", en: "EHP", vi: viOf("EHP"), before: r.ehpBefore, after: r.ehpAfter }, { key: "Life", en: "Life", vi: viOf("Life"), before: r.lifeBefore, after: r.lifeAfter },
  ];
  const rest = r.deltas.filter((d) => ![r.dpsKey, "Life", "TotalEHP"].includes(d.key)).map((d) => ({ key: d.key, en: statTerm(d.key).en, vi: statTerm(d.key).vi ?? null, before: d.before, after: d.after }));
  return [...main, ...(expanded.value[r.slot] ? rest : rest.slice(0, 8))];
}
const num = (v: number) => fmtNum(v, Math.abs(v) < 100 ? 1 : 0);
function change(a: number, b: number): string {
  const d = b - a;
  if (Math.abs(d) < 0.05) return "0";
  return `${d > 0 ? "+" : "−"}${num(Math.abs(d))}${a ? ` (${d > 0 ? "+" : "−"}${fmtNum(Math.abs((d / a) * 100), 1)}%)` : ""}`;
}
</script>

<template>
  <section class="pane ic">
    <div class="hd">
      <button type="button" class="primary" :disabled="checking" title="Trong game: rê chuột vào món rồi Ctrl+C, sau đó bấm nút này. Muốn xem nhanh thì bấm phím Kiểm giá." @click="readClip">Kiểm món đang copy</button>
      <span v-if="checking" class="dim" role="status">Đang tính, vài giây…</span>
      <template v-else-if="result">
        <span><b :style="{ color: rarityColor(result.item.rarity) ?? undefined }">{{ result.item.name ?? result.item.baseType }}</b> <span class="dim">{{ result.item.name ? result.item.baseType : result.item.itemClass }}</span></span>
        <button v-if="!fit" type="button" :disabled="fitBusy" title="So món này với các build đã lưu" @click="runFit">{{ fitBusy ? "Đang tính…" : "Build khác dùng được" }}</button>
      </template>
      <span v-else-if="!parseErr && !checkErr" class="dim">Copy một món trong game để xem đổi sang nó thì DPS, EHP thay đổi ra sao.</span>
    </div>
    <div v-if="parseErr" class="error">{{ parseErr }}</div>
    <GateAsk :err="checkErr" @ok="runCheck(lastText)"><div v-if="checkErr" class="error">{{ checkErr }}</div></GateAsk>
    <template v-if="result">
      <div v-for="r in result.results" :key="r.slot">
        <table class="dt">
          <thead><tr><th class="s">{{ slotLabel(r.slot) }}</th><th class="n">Đang mặc</th><th class="n">Thay món này</th><th class="n">Đổi</th></tr></thead>
          <tbody>
            <tr v-for="x in rowsOf(r)" :key="x.key"><td><Term :en="x.en" :vi="x.vi" /></td><td class="n">{{ num(x.before) }}</td><td class="n"><b>{{ num(x.after) }}</b></td><td class="n" :class="deltaClass(x.after - x.before)">{{ change(x.before, x.after) }}</td></tr>
          </tbody>
        </table>
        <button v-if="r.deltas.length > 8 && !expanded[r.slot]" type="button" class="lk" @click="expanded[r.slot] = true">Xem đủ chỉ số</button>
        <div v-for="(w, i) in r.warnings" :key="i" class="dim">{{ w }}</div>
      </div>
      <div v-if="fit && !fit.builds.length" class="dim">Chưa lưu build nào khác để so.</div>
      <table v-else-if="fit" class="dt">
        <thead><tr><th class="s">Build khác</th><th class="n">DPS</th><th class="n">EHP</th></tr></thead>
        <tbody><tr v-for="b in fit.builds" :key="b.dir" :title="b.error ?? undefined"><td>{{ b.name }}</td><td class="n" :class="deltaClass(b.dpsPct)">{{ b.error ? "lỗi" : `${fmtNum(b.dpsPct, 1)}%` }}</td><td class="n" :class="deltaClass(b.ehpPct)">{{ b.error ? "" : `${fmtNum(b.ehpPct, 1)}%` }}</td></tr></tbody>
      </table>
    </template>
  </section>
</template>

<style scoped>
.ic { display: flex; flex-direction: column; gap: var(--s2); }
.hd { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2) var(--s3); }
.s { color: var(--text); font-weight: 600; }
</style>
