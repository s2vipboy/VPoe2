<script setup lang="ts">
// So món đồ trong clipboard với build (pob2).
import { ref, watch } from "vue";
import { api, fmtNum, type CheckResult, type ClipRead, type Incoming } from "../../api";
import { rarityColor } from "../../rarity";
import { statTerm } from "../../terms";
import Term from "../ui/Term.vue";
import Hint from "../ui/Hint.vue";
import GateAsk from "../ui/GateAsk.vue";
import Icon from "../icons/Icon.vue";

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

async function runCheck(text: string) {
  const my = ++run;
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

function sign(v: number): string {
  return v > 0 ? "+" : "";
}
function cls(v: number): string {
  return v > 0 ? "up" : v < 0 ? "down" : "";
}
function shownDeltas(slot: string, all: CheckResult["results"][number]["deltas"]) {
  return expanded.value[slot] ? all : all.slice(0, 8);
}
function pct(before: number, after: number): number {
  return before ? ((after - before) / Math.abs(before)) * 100 : 0;
}
</script>

<template>
  <div class="panel">
    <h3>So món với build</h3>
    <div class="row">
      <button class="primary" :disabled="checking" @click="readClip">Kiểm từ clipboard</button>
      <Hint text="Trong game, rê chuột vào món đồ rồi bấm phím Kiểm giá để xem nhanh." />
    </div>
    <div v-if="checking" class="dim">Đang tính… (vài giây)</div>
    <div v-if="parseErr" class="error">{{ parseErr }}</div>
    <GateAsk :err="checkErr" @ok="runCheck(lastText)"><div v-if="checkErr" class="error">{{ checkErr }}</div></GateAsk>
    <div v-if="result">
      <div>
        <b :style="{ color: rarityColor(result.item.rarity) ?? undefined }">{{ result.item.name ?? result.item.baseType }}</b>
        <span v-if="result.item.name && result.item.baseType"> · {{ result.item.baseType }}</span>
        <span class="dim"> · {{ result.item.itemClass }}</span>
      </div>
      <div v-for="r in result.results" :key="r.slot" class="card slotcard">
        <div><b>{{ r.slot }}</b></div>
        <div>
          <Term :en="statTerm(r.dpsKey).en" :vi="statTerm(r.dpsKey).vi" />: {{ fmtNum(r.dpsBefore) }} → {{ fmtNum(r.dpsAfter) }}
          <span :class="cls(r.dpsAfter - r.dpsBefore)">
            ({{ sign(r.dpsAfter - r.dpsBefore) }}{{ fmtNum(r.dpsAfter - r.dpsBefore) }},
            {{ sign(r.dpsAfter - r.dpsBefore) }}{{ fmtNum(pct(r.dpsBefore, r.dpsAfter), 1) }}%)
          </span>
        </div>
        <div>
          <Term en="EHP" />: {{ fmtNum(r.ehpBefore) }} → {{ fmtNum(r.ehpAfter) }}
          <span :class="cls(r.ehpAfter - r.ehpBefore)">({{ sign(r.ehpAfter - r.ehpBefore) }}{{ fmtNum(r.ehpAfter - r.ehpBefore) }})</span>
        </div>
        <div>
          <Term en="Life" />: {{ fmtNum(r.lifeBefore) }} → {{ fmtNum(r.lifeAfter) }}
          <span :class="cls(r.lifeAfter - r.lifeBefore)">({{ sign(r.lifeAfter - r.lifeBefore) }}{{ fmtNum(r.lifeAfter - r.lifeBefore) }})</span>
        </div>
        <table v-if="r.deltas.length" class="deltas">
          <tr v-for="d in shownDeltas(r.slot, r.deltas)" :key="d.key">
            <td><Term :en="statTerm(d.key).en" :vi="statTerm(d.key).vi" /></td>
            <td>{{ fmtNum(d.before, 1) }} → {{ fmtNum(d.after, 1) }}</td>
            <td :class="cls(d.delta)">{{ sign(d.delta) }}{{ fmtNum(d.delta, 1) }} ({{ sign(d.deltaPct) }}{{ fmtNum(d.deltaPct, 1) }}%)</td>
          </tr>
        </table>
        <button v-if="r.deltas.length > 8 && !expanded[r.slot]" @click="expanded[r.slot] = true">
          xem thêm ({{ r.deltas.length - 8 }})
        </button>
        <div v-for="(w, i) in r.warnings" :key="i" class="draft"><Icon name="warning" :size="13" /> {{ w }}</div>
      </div>
    </div>
  </div>
</template>
