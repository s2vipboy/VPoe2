<script setup lang="ts">
import { isEn } from "../i18n";
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, watch } from "vue";
import { type LogSnapshot } from "../api";
import { areaKey, campaign, findArea, loadNotes, saveNote, type Area, type Reward, type RewardKind } from "../campaign";
import Icon from "./icons/Icon.vue";
import ZoneLayouts from "./campaign/ZoneLayouts.vue";
import StepGuide from "./campaign/StepGuide.vue";
import Empty from "./ui/Empty.vue";
import Hint from "./ui/Hint.vue";
import IconBtn from "./ui/IconBtn.vue";
import Tip from "./ui/Tip.vue";
import Term from "./ui/Term.vue";
import guideData from "../data/leveling-guide.json";

const guideCount = new Map<string, number>();
for (const p of guideData.pages as { areaId: string | null; lines: unknown[] }[]) {
  if (p.areaId) guideCount.set(p.areaId.toLowerCase(), (guideCount.get(p.areaId.toLowerCase()) ?? 0) + p.lines.length);
}
const stepCount = (id: string | null) => (id ? (guideCount.get(id.toLowerCase()) ?? 0) : 0);

const props = defineProps<{ snapshot: LogSnapshot | null }>();
const emit = defineEmits<{ (e: "sync"): void }>();

const KINDS: { kind: RewardKind; label: string; vi?: string; color: string }[] = [
  { kind: "passive", label: "Passive", color: "#5fb0ff" },
  { kind: "spirit", label: "Spirit", color: "#c9a5ff" },
  { kind: "resist", label: "Resist", vi: "Kháng tính", color: "#ffb15f" },
  { kind: "gem", label: "Gem", color: "#59c9a5" },
  { kind: "ascendancy", label: "Ascendancy", color: "#e6c35c" },
  { kind: "other", label: "Other", vi: "Khác", color: "#aaa" },
];
const colorOf = (k: RewardKind) => KINDS.find((x) => x.kind === k)?.color ?? "#aaa";

const rewardTitle = (r: Reward) => (isEn() ? undefined : r.vi || undefined);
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

const cur = computed(() => findArea(props.snapshot?.state));

// mở/đóng act
const open = reactive<Record<number, boolean>>({});
watch(
  cur,
  (v) => {
    if (v) open[v.act.act] = true;
  },
  { immediate: true },
);
if (!cur.value && campaign.acts.length) open[campaign.acts[0].act] = true;

// thứ tự lộ trình để đánh dấu "đã qua"
function isDone(ai: number, zi: number): boolean {
  const c = cur.value;
  if (!c) return false;
  return ai < c.actIndex || (ai === c.actIndex && zi < c.areaIndex);
}
const isCur = (ai: number, zi: number) => cur.value?.actIndex === ai && cur.value?.areaIndex === zi;

// ghi chú
const notes = reactive<Record<string, string>>(loadNotes());
const noteOpen = reactive<Record<string, boolean>>({});
function onNote(a: Area, ev: Event) {
  const t = (ev.target as HTMLTextAreaElement).value;
  notes[areaKey(a)] = t;
  saveNote(areaKey(a), t);
}

function scrollToCurrent() {
  void nextTick(() => document.querySelector(".cmp-area.cur")?.scrollIntoView({ block: "center" }));
}
watch(() => [cur.value?.actIndex, cur.value?.areaIndex], scrollToCurrent);
// Tab nằm trong v-show: lúc ẩn thì cuộn không có tác dụng → cuộn lại mỗi khi tab vừa hiện ra.
const root = ref<HTMLElement | null>(null);
let wasHidden = true;
let ro: ResizeObserver | null = null;
onUnmounted(() => ro?.disconnect());
onMounted(() => {
  scrollToCurrent();
  if (!root.value) return;
  ro = new ResizeObserver(() => {
    const hidden = !root.value || root.value.offsetHeight === 0;
    if (wasHidden && !hidden) scrollToCurrent();
    wasHidden = hidden;
  });
  ro.observe(root.value);
});
</script>

<template>
  <div ref="root">
      <div class="panel cmp-head">
        <Empty v-if="!snapshot" icon="map" text="Chưa biết vùng" action="Đồng bộ" @action="emit('sync')" />
        <template v-else>
          <div class="cmp-top">
            <div class="cmp-title">
              <b>{{ cur ? cur.area.name : snapshot.state.zone ?? "Chưa biết vùng" }}</b>
              <span v-if="cur" class="pill dim">Act {{ cur.act.act }}</span>
              <span v-if="cur?.area.level ?? snapshot.state.areaLevel" class="pill dim">
                Lv {{ cur?.area.level ?? snapshot.state.areaLevel }}
              </span>
            </div>
            <div class="row">
              <span v-if="snapshot.live" class="pill live">LIVE</span>
              <IconBtn icon="refresh" tip="Đồng bộ Client.txt" @click="emit('sync')" />
            </div>
          </div>
          <Hint v-if="!cur" text="Vùng hiện tại không nằm trong lộ trình campaign." />
        </template>
        <div class="cmp-zl"><ZoneLayouts :area-code="snapshot?.state?.areaCode" storage-key="campaign" :default-open="false" /></div>
      </div>

      <div class="chips">
        <button
          v-for="k in KINDS"
          :key="k.kind"
          class="kchip"
          :class="{ active: shown.includes(k.kind) }"
          @click="toggleKind(k.kind)"
        >
          <span class="dot" :style="{ background: k.color }"></span><Term :en="k.label" :vi="k.vi" />
        </button>
      </div>

      <div v-for="(act, ai) in campaign.acts" :key="act.act" class="cmp-act">
        <h3 class="cmp-act-h" role="button" tabindex="0" :aria-expanded="!!open[act.act]" @click="open[act.act] = !open[act.act]">
          <Icon :name="open[act.act] ? 'chevron-down' : 'chevron-right'" :size="14" /> Act {{ act.act }} — {{ act.title }}
        </h3>
        <template v-if="open[act.act]">
          <Hint v-if="act.complete === false" text="Dữ liệu act này chưa đầy đủ cho 1.0 — kiểm lại trong game" />
          <div
            v-for="(area, zi) in act.areas"
            :key="area.id ?? area.name"
            class="cmp-area"
            :class="{ cur: isCur(ai, zi), done: isDone(ai, zi) }"
          >
            <div class="cmp-row">
              <b class="zname">{{ area.name }}</b>
              <span v-if="area.level != null" class="dim">Lv {{ area.level }}</span>
              <span v-if="area.town" class="badge">Town</span>
              <span v-if="area.waypoint" class="badge">WP</span>
              <span v-if="area.boss" class="badge boss">Boss: {{ area.boss }}</span>
              <Tip v-if="stepCount(area.id)" text="Số dòng hướng dẫn từng bước"><span class="badge">{{ stepCount(area.id) }} bước</span></Tip>
              <span class="cmp-note-btn" :class="{ has: !!notes[areaKey(area)] }">
                <IconBtn
                  :icon="notes[areaKey(area)] ? 'save' : 'plus'"
                  tip="Ghi chú"
                  @click="noteOpen[areaKey(area)] = !noteOpen[areaKey(area)]"
                />
              </span>
            </div>
            <div v-if="area.steps.length" class="cmp-steps">
              <Tip v-if="area.steps.length > 1" :text="area.steps.join('\n')"><span class="dim">{{ area.steps[0] }} …</span></Tip>
              <span v-else class="dim">{{ area.steps[0] }}</span>
            </div>
            <div class="cmp-rewards">
              <template v-for="(r, i) in area.rewards" :key="i">
                <span v-if="shown.includes(r.kind)" class="pill" :title="rewardTitle(r)">
                  <span class="dot" :style="{ background: colorOf(r.kind) }"></span>{{ r.label }}
                </span>
              </template>
            </div>
            <textarea
              v-if="noteOpen[areaKey(area)]"
              class="cmp-note"
              rows="3"
              placeholder="Ghi chú riêng cho vùng này..."
              :value="notes[areaKey(area)] ?? ''"
              @input="onNote(area, $event)"
            ></textarea>
            <div v-else-if="notes[areaKey(area)]" class="dim cmp-note-text">{{ notes[areaKey(area)] }}</div>
          </div>
        </template>
      </div>

      <!-- Mẹo đi từng vùng (Exile-UI): phụ, để cuối và thu gọn sẵn -->
      <StepGuide :area-code="snapshot?.state?.areaCode" storage-key="campaign" title="Tricks" title-vi="Mẹo đi nhanh ở vùng hiện tại" :default-open="false" />

      <div class="dim cmp-foot">
        <Tip :text="campaign.sources.join('\n')"><span>Patch {{ campaign.patch }} · v{{ campaign.version }}</span></Tip>
      </div>
  </div>
</template>

<style scoped>
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 8px;
}
.cmp-head {
  background: #1c1b19;
  border-radius: 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.cmp-head .row {
  align-items: center;
}
.kchip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  background: #1c1b19;
  color: var(--text);
  border: 1px solid var(--border-soft);
  border-radius: 999px;
  padding: 2px 10px;
  font-size: var(--fs-s);
  opacity: 0.6;
}
.kchip.active {
  background: var(--active);
  opacity: 1;
}
.dot {
  display: inline-block;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  flex: none;
}
.pill {
  display: inline-flex;
  white-space: nowrap;
  flex: none;
  align-items: center;
  gap: 5px;
  background: var(--hover);
  border: 1px solid var(--border-soft);
  border-radius: 999px;
  padding: 0 8px;
  font-size: var(--fs-s);
  margin: 2px 4px 2px 0;
}
.pill.live {
  color: var(--ok);
}
.badge {
  font-size: var(--fs-s);
  color: var(--dim);
}
.zname {
  font-size: var(--fs-m);
  font-weight: 700;
}
.cmp-act-h {
  cursor: pointer;
  user-select: none;
  font-size: var(--fs-m);
  font-weight: 600;
  color: var(--dim);
  letter-spacing: 0.04em;
}
.cmp-area {
  padding: 2px 10px;
  margin: 0;
  border-radius: 8px;
}
.cmp-area.cur {
  background: var(--active);
}
.cmp-area.done {
  opacity: 0.55;
}
.cmp-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
}
.cmp-top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
}
.cmp-title {
  display: flex;
  flex-wrap: wrap;
  min-width: 0;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-l);
}
.cmp-zl {
  max-width: 260px;
}
.cmp-zl :deep(img) {
  max-height: 120px;
  width: auto;
}
.cmp-note-btn {
  margin-left: auto;
  opacity: 0;
  transition: opacity 0.12s;
}
.cmp-area:hover .cmp-note-btn,
.cmp-area:focus-within .cmp-note-btn,
.cmp-note-btn.has {
  opacity: 0.8;
}
.cmp-steps {
  margin: 0;
  font-size: var(--fs-m);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.cmp-note {
  width: 100%;
  box-sizing: border-box;
  margin-top: 4px;
}
.cmp-note-text {
  white-space: pre-wrap;
  font-size: var(--fs-s);
  margin-top: 4px;
}
.cmp-foot {
  font-size: var(--fs-s);
  margin-top: 12px;
}
</style>
