<script setup lang="ts">
// Hướng dẫn → Campaign: sáu Act trên một hàng, dưới là bảng vùng; bấm một vùng để xem các bước, bố cục, ghi chú.
import { computed, nextTick, reactive, ref, watch } from "vue";
import { type LogSnapshot } from "../api";
import { areaKey, campaign, findArea, loadNotes, saveNote, shortReward, type Act, type Area, type RewardKind } from "../campaign";
import AreaDetail from "./campaign/AreaDetail.vue";
import Icon from "./icons/Icon.vue";

const props = defineProps<{ active: boolean; snapshot: LogSnapshot | null }>();
defineEmits<{ (e: "sync"): void }>();

const KINDS: { kind: RewardKind; label: string; vi?: string; color: string }[] = [
  { kind: "passive", label: "Passive", color: "var(--k-passive)" },
  { kind: "spirit", label: "Spirit", color: "var(--k-spirit)" },
  { kind: "resist", label: "Resist", vi: "Kháng tính", color: "var(--k-resist)" },
  { kind: "gem", label: "Gem", color: "var(--k-gem)" },
  { kind: "ascendancy", label: "Ascendancy", color: "var(--k-ascendancy)" },
  { kind: "other", label: "Other", vi: "Khác", color: "var(--k-other)" },
];
const colorOf = (k: RewardKind) => KINDS.find((x) => x.kind === k)?.color ?? "var(--k-other)";
const FKEY = "campaignRewardFilter";
function loadFilter(): RewardKind[] {
  try {
    const v = JSON.parse(localStorage.getItem(FKEY) ?? "null");
    if (Array.isArray(v)) return v as RewardKind[];
  } catch {
    /* bỏ qua */
  }
  return KINDS.map((k) => k.kind);
}
const shown = ref<RewardKind[]>(loadFilter());
function toggleKind(k: RewardKind) {
  shown.value = shown.value.includes(k) ? shown.value.filter((x) => x !== k) : [...shown.value, k];
  localStorage.setItem(FKEY, JSON.stringify(shown.value));
}
const rewards = (a: Area) => a.rewards.filter((r) => shown.value.includes(r.kind));

const cur = computed(() => findArea(props.snapshot?.state));
/** "Ogham (lv 1–15)" → tên và phần trong ngoặc. */
const nameOf = (a: Act) => a.title.replace(/\s*\(.*$/, "");
const rangeOf = (a: Act) => /\((.*)\)/.exec(a.title)?.[1] ?? "";

const actIndex = ref(cur.value?.actIndex ?? 0);
const act = computed(() => campaign.acts[actIndex.value]);
const opened = ref<string | null>(null);
function pickAct(i: number) {
  actIndex.value = i;
  opened.value = null;
}
const toggle = (a: Area) => { opened.value = opened.value === areaKey(a) ? null : areaKey(a); };
const isCur = (i: number) => cur.value?.actIndex === actIndex.value && cur.value.areaIndex === i;
function isDone(i: number): boolean {
  const c = cur.value;
  return !!c && (actIndex.value < c.actIndex || (actIndex.value === c.actIndex && i < c.areaIndex));
}

const notes = reactive<Record<string, string>>(loadNotes());
function onNote(a: Area, t: string) {
  notes[areaKey(a)] = t;
  saveNote(areaKey(a), t);
}

// Đổi vùng hoặc mở lại trang: về đúng Act, cuộn tới vùng đang đứng.
const root = ref<HTMLElement | null>(null);
async function toCurrent() {
  if (!cur.value || !props.active) return;
  if (actIndex.value !== cur.value.actIndex) pickAct(cur.value.actIndex);
  await nextTick();
  root.value?.querySelector("tr.cur")?.scrollIntoView({ block: "nearest" });
}
watch(() => [props.active, cur.value?.actIndex, cur.value?.areaIndex], () => void toCurrent(), { immediate: true, flush: "post" });
</script>

<template>
  <div ref="root" class="cp">
    <Teleport v-if="active && !snapshot?.live" defer to="#page-actions">
      <button type="button" title="Đọc Client.txt một lần để biết bạn đang ở vùng nào" @click="$emit('sync')">Tìm vùng đang đứng</button>
    </Teleport>
    <div class="acts" role="tablist" aria-label="Act">
      <button v-for="(a, i) in campaign.acts" :key="a.act" type="button" role="tab" :aria-selected="i === actIndex" :class="{ on: i === actIndex }" :title="rangeOf(a)" @click="pickAct(i)">
        <b>Act {{ a.act }}</b><span class="dim">{{ nameOf(a) }}</span>
      </button>
    </div>
    <div v-if="!act.complete" class="dim">Dữ liệu act này chưa đầy đủ cho 1.0, kiểm lại trong game.</div>
    <table class="dt zt">
      <thead><tr><th>Vùng</th><th class="n">Lv</th><th>Boss</th><th>Thưởng</th></tr></thead>
      <tbody>
        <template v-for="(a, i) in act.areas" :key="areaKey(a)">
          <tr :class="{ cur: isCur(i), done: isDone(i), open: opened === areaKey(a) }" @click="toggle(a)">
            <td>
              <button type="button" class="zn" :aria-expanded="opened === areaKey(a)" :title="isCur(i) ? 'Bạn đang ở đây' : undefined" @click.stop="toggle(a)">{{ a.name }}</button>
              <span v-if="notes[areaKey(a)]" class="nt" title="Có ghi chú"><Icon name="save" :size="14" /></span>
            </td>
            <td class="n dim">{{ a.level }}</td>
            <td :class="{ dim: a.town }" :title="a.boss ?? undefined">{{ a.town ? "Thị trấn" : a.boss }}</td>
            <td :title="rewards(a).map((r) => r.label).join('\n') || undefined">
              <span v-for="(r, k) in rewards(a)" :key="k" class="rw"><i :style="{ background: colorOf(r.kind) }" />{{ shortReward(r.label) }}</span>
            </td>
          </tr>
          <tr v-if="opened === areaKey(a)" class="dtl"><td colspan="4"><AreaDetail :area="a" :note="notes[areaKey(a)] ?? ''" :color="colorOf" @note="onNote(a, $event)" /></td></tr>
        </template>
      </tbody>
    </table>
    <div class="ft">
      <span class="dim">Hiện thưởng</span>
      <button v-for="k in KINDS" :key="k.kind" type="button" class="k" :class="{ on: shown.includes(k.kind) }" :aria-pressed="shown.includes(k.kind)" :title="k.vi" @click="toggleKind(k.kind)"><i :style="{ background: k.color }" />{{ k.label }}</button>
      <span class="dim src" :title="campaign.sources.join('\n')">Patch {{ campaign.patch }}</span>
    </div>
  </div>
</template>

<style scoped>
.cp { container-type: inline-size; }
.acts { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: var(--s2); margin-bottom: var(--s1); }
.acts button { display: flex; flex-direction: column; align-items: flex-start; gap: 0; min-width: 0; padding: var(--s1) var(--s3); font-weight: 400; text-align: left; background: var(--cut); border-color: var(--border-soft); }
.acts span { max-width: 100%; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.acts .on { border-color: var(--gold); }
.acts .on b { color: var(--gold); }
@container (max-width: 560px) { .acts { grid-template-columns: repeat(3, minmax(0, 1fr)); } }
.zt { width: 100%; table-layout: fixed; }
.zt th { text-align: left; }
.zt th:nth-child(1) { width: 28%; padding-left: 5px; } .zt th:nth-child(2) { width: 40px; text-align: right; } .zt th:nth-child(3) { width: 32%; }
.zt td { height: 27px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
tbody tr:not(.dtl) { cursor: pointer; }
tbody tr:not(.dtl):hover, tr.open { background: var(--raise); }
tr.cur { background: var(--up); }
.zn { min-height: 27px; max-width: 100%; padding: 0 var(--s1); text-align: left; background: transparent; border-color: transparent; overflow: hidden; text-overflow: ellipsis; }
.done .zn { color: var(--dim); font-weight: 400; }
.cur .zn { color: var(--gold); }
.nt { color: var(--gold); vertical-align: middle; }
.rw { margin-right: var(--s3); }
i { display: inline-block; width: 8px; height: 8px; margin-right: 6px; border-radius: 50%; }
.dtl td { height: auto; padding: 0; border-top: 0; background: var(--cut); }
.ft { display: flex; flex-wrap: wrap; align-items: center; gap: 0 var(--s3); margin-top: 3px; }
.k { padding: 0; font-weight: 400; background: transparent; border-color: transparent; opacity: 0.5; }
.k.on { opacity: 1; }
.src { margin-left: auto; }
</style>
