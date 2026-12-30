<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, type BuildView, type LevelsFile, type Milestone, type TreeSpec } from "../api";
import { MILESTONE_EVENT, MILESTONE_KEY, type MilestoneView } from "../tree/milestoneView";
import { buildLevelPlan, nodeInfo, type LevelPlan, type NodeInfo } from "../tree/levelPlan";
import { loadTreeJson, type TreeJson } from "../tree/treeData";
import { cleanStat } from "../statVi";
import { applyPrefs, watchPrefs } from "../theme";
import { charLevel, watchCharLevel } from "../charLevel";
import { useSnapshot } from "../snapshot";
import { loadCharacter } from "../characterStore";
import { useMyTree } from "../myTree";
import Icon from "./icons/Icon.vue";
import Hint from "./ui/Hint.vue";
import StatText from "./ui/StatText.vue";
import PassiveTree from "./PassiveTree.vue";

const build = ref<BuildView | null>(null);
const snapshot = useSnapshot();
const allocated = computed(() => snapshot.value?.state.allocated);
const mine = useMyTree(snapshot);
const error = ref<string | null>(null);
let unlisten: UnlistenFn[] = [];

/** Chế độ mốc: cây vẽ theo nodes của mốc level, node mới tô sáng (gửi từ trang Build). */
const mile = ref<MilestoneView | null>(null);
const mileSpecs = computed(() => (mile.value ? [{ ...mile.value.spec, weaponSets: finalSpec.value?.weaponSets }] : []));

// Thanh kéo level (spec 24 F): cây = node đã lấy tới level, thứ tự giữa các mốc là ước tính.
const FINAL_LEVEL = 100;
const treeJson = ref<TreeJson | null>(null);
const miles = ref<Milestone[]>([]);
/** thứ tự thật do pob2 tính (levels.json), null nếu chưa có / lỗi thời */
const levelsFile = ref<LevelsFile | null>(null);
/** null = cây build đầy đủ (level cuối) */
const lvl = ref<number | null>(null);
const prevLvl = ref<number | null>(null);
const dragHl = ref<number[]>([]);

/** Cây build đầy đủ: spec nhiều node nhất trong PoB XML. */
const finalSpec = computed(() => {
  const ts = build.value?.trees ?? [];
  return ts.length ? ts.reduce((a, b) => (b.nodes.length > a.nodes.length ? b : a)) : null;
});
const lastMile = computed(() => (miles.value.length ? miles.value[miles.value.length - 1] : null));
const classId = computed(() => lastMile.value?.classId ?? finalSpec.value?.classId ?? null);
const ascId = computed(() => lastMile.value?.ascendancyId ?? finalSpec.value?.ascendancyId ?? null);

const plan = computed<LevelPlan | null>(() => {
  if (!treeJson.value || !miles.value.length) return null;
  return buildLevelPlan(
    treeJson.value, classId.value,
    miles.value.map((m) => ({ level: m.level, nodes: m.nodes })),
    finalSpec.value?.nodes ?? null,
    Math.max(build.value?.measured?.level ?? FINAL_LEVEL, miles.value[miles.value.length - 1].level),
    levelsFile.value,
  );
});
const shown = computed(() => lvl.value ?? plan.value?.last ?? 1);
const viewing = computed(() => !!plan.value && lvl.value !== null && lvl.value < plan.value.last);
const planSpecs = computed<TreeSpec[]>(() => {
  const p = plan.value;
  if (!p || lvl.value === null) return [];
  return [{
    title: `L${lvl.value}`, treeVersion: null, classId: classId.value, ascendClassId: null,
    ascendancyId: ascId.value, nodes: p.nodesAt(lvl.value), weaponSets: finalSpec.value?.weaponSets,
  }];
});
const highlight = computed(() => {
  if (mile.value && lvl.value === mile.value.level) return mile.value.added;
  return dragHl.value;
});
const added = computed(() => {
  const t = treeJson.value;
  if (!t || !viewing.value) return [];
  return highlight.value.map((id) => nodeInfo(t, classId.value, id)).filter((x): x is NodeInfo => !!x);
});
const pct = (v: number | null | undefined) => (v == null ? "—" : `${v >= 0 ? "+" : ""}${v.toFixed(1)}%`);
const gainOf = (id: number) => plan.value?.gain.get(id) ?? null;
function setLevel(v: number) {
  const p = plan.value;
  if (!p) return;
  const from = prevLvl.value ?? shown.value;
  lvl.value = v >= p.last ? null : v;
  prevLvl.value = v;
  // kéo nhanh nhiều level: gộp node thêm từ level trước đó; kéo lùi/1 bước: chỉ node của level đang xem
  dragHl.value = v > from + 1 ? p.addedBetween(from, v) : p.addedBetween(v - 1, v);
}
function onSlide(e: Event) { setLevel(Number((e.target as HTMLInputElement).value)); }
const tickPct = (l: number) => (plan.value && plan.value.last > 1 ? ((l - 1) / (plan.value.last - 1)) * 100 : 0);

function loadStored() {
  try {
    const raw = localStorage.getItem(MILESTONE_KEY);
    mile.value = raw ? (JSON.parse(raw) as MilestoneView) : null;
  } catch { mile.value = null; }
}
function backToBuild() {
  mile.value = null;
  lvl.value = null;
  prevLvl.value = null;
  dragHl.value = [];
  localStorage.removeItem(MILESTONE_KEY);
}
watch(mile, (m) => {
  if (!m) { lvl.value = null; prevLvl.value = null; dragHl.value = []; return; }
  lvl.value = m.level;
  prevLvl.value = m.level;
  dragHl.value = m.added;
});

async function reload() {
  try {
    // Cửa sổ nạp lại mỗi lần được chọn: build không đổi thì giữ nguyên object, để cây không mất chỗ đang phóng to.
    const next = await api.loadBuild();
    if (JSON.stringify(next) !== JSON.stringify(build.value)) build.value = next;
    levelsFile.value = await api.buildLevels().catch(() => null);
    error.value = null;
  } catch (e) {
    error.value = String(e);
  }
}

// Đổi build: bỏ mốc của build cũ, nạp lại mọi dữ liệu.
async function onBuildChanged() {
  backToBuild();
  build.value = null;
  levelsFile.value = null;
  void loadCharacter();
  miles.value = await api.buildMilestones().catch(() => []);
  if (miles.value.length && !treeJson.value) treeJson.value = await loadTreeJson().catch(() => null);
  await reload();
}

onMounted(async () => {
  const s = await api.getState().catch(() => null);
  if (s) applyPrefs(s.config);
  watchCharLevel();
  void loadCharacter();
  miles.value = await api.buildMilestones().catch(() => []);
  levelsFile.value = await api.buildLevels().catch(() => null);
  if (miles.value.length) treeJson.value = await loadTreeJson().catch(() => null);
  loadStored();
  unlisten.push(
    await listen<MilestoneView | null>(MILESTONE_EVENT, (ev) => { mile.value = ev.payload ?? null; }),
    await watchPrefs(),
    await listen("build-changed", () => { void onBuildChanged(); }),
    await getCurrentWebviewWindow().onFocusChanged(({ payload }) => { if (payload) void reload(); }),
  );
  await reload();
});
onUnmounted(() => unlisten.forEach((u) => u()));
</script>

<template>
  <div class="shell">
    <div class="titlebar" data-tauri-drag-region>
      <span class="title">Cây passive{{ build ? ` — ${build.name}` : "" }}<template v-if="viewing"> · L{{ lvl }}</template><template v-else-if="mile"> · L{{ mile.level }} (mốc)</template></span>
      <span class="tb-actions">
        <button v-if="mile || viewing" class="mbtn" title="Quay về cây build" @click="backToBuild">← Cây build</button>
        <button class="ibtn" title="Làm mới" @click="reload"><Icon name="refresh" :size="14" /></button>
        <button class="ibtn" title="Đóng" @click="api.hideWindow('tree')"><Icon name="close" :size="14" /></button>
      </span>
    </div>
    <div class="twbody">
      <div v-if="plan" class="lvbar">
        <div class="lv-col">
          <div class="lv-now">L{{ shown }}</div>
          <div class="lv-track">
            <input class="lv-range" type="range" min="1" :max="plan.last" step="1" :value="shown" aria-label="Level" @input="onSlide" />
            <span v-for="s in plan.stops" :key="s" class="lv-tick" :style="{ bottom: tickPct(s) + '%' }">L{{ s }}</span>
            <span v-if="charLevel != null && charLevel >= 1 && charLevel <= plan.last" class="lv-me" :style="{ bottom: tickPct(charLevel) + '%' }" title="Level nhân vật">◄ {{ charLevel }}</span>
          </div>
        </div>
        <div class="lv-panel">
          <div v-if="plan.real" class="lv-hd">Thứ tự theo level <Hint text="Do pob2 tính: mỗi điểm lấy node có DPS + EHP tăng nhiều nhất (tính cả đường tới notable). Điểm = 1 mỗi level + thưởng quest." /></div>
          <div v-else class="lv-hd">Thứ tự giữa các mốc <Hint text="Chỉ biết cây ở các mốc thật (L16, L40…). Giữa hai mốc, node được xếp theo đường đi từ cây đã có và chia đều cho các level. Chạy 'Tính thứ tự theo level' ở Build → Cây passive để có thứ tự thật." /></div>
          <template v-if="viewing">
            <div v-if="!added.length" class="dim small">Không thêm node ở L{{ lvl }}.</div>
            <div v-for="a in added" :key="a.id" class="lv-node" :class="a.kind">
              <div class="lv-name">{{ a.name }}</div>
              <div v-if="gainOf(a.id)" class="lv-gain">DPS {{ pct(gainOf(a.id)!.dpsPct) }} · EHP {{ pct(gainOf(a.id)!.ehpPct) }}</div>
              <div v-for="(s, i) in a.stats" :key="i" class="lv-stat"><StatText :text="cleanStat(s)" /></div>
            </div>
          </template>
          <div v-else class="dim small">Kéo thanh để xem cây theo level.</div>
        </div>
      </div>
      <div class="twtree">
        <PassiveTree v-if="viewing" :specs="planSpecs" :highlight="highlight" :allocated="allocated" no-power />
        <PassiveTree v-else-if="mile" :specs="mileSpecs" :highlight="mile.added" :allocated="allocated" no-power />
        <div v-else-if="error" class="error">{{ error }}</div>
        <div v-else-if="!build" class="dim">Đang tải…</div>
        <div v-else-if="!build.trees.length" class="dim">Build không có cây passive (thiếu pobXml).</div>
        <PassiveTree v-else :specs="build.trees" :mine="mine" :allocated="allocated" :no-power="!!mine" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.mbtn { font-size: var(--fs); padding: 2px 8px; }
.twbody { flex: 1; min-height: 0; display: flex; flex-direction: row; gap: 8px; padding: 6px 8px; }
.twtree { flex: 1; min-width: 0; display: flex; flex-direction: column; }
.lvbar { display: flex; gap: 6px; flex: none; min-height: 0; }
.lv-col { display: flex; flex-direction: column; align-items: center; gap: 4px; width: 64px; }
.lv-now { font-size: var(--fs); font-weight: 600; color: var(--text); }
.lv-track { position: relative; flex: 1; min-height: 0; width: 100%; padding: 8px 0; box-sizing: border-box; }
.lv-range { writing-mode: vertical-lr; direction: rtl; height: 100%; width: 18px; margin: 0 0 0 4px; cursor: pointer; }
.lv-tick { position: absolute; left: 26px; transform: translateY(50%); font-size: var(--fs); color: var(--dim); pointer-events: none; }
.lv-tick::before { content: ""; display: inline-block; width: 6px; border-top: 1px solid var(--dim); margin-right: 3px; vertical-align: middle; }
.lv-me { position: absolute; left: 26px; margin-top: 12px; transform: translateY(50%); font-size: var(--fs); color: var(--ok); pointer-events: none; }
.lv-panel { width: 190px; overflow-y: auto; font-size: var(--fs); display: flex; flex-direction: column; gap: 6px; }
.lv-hd { font-size: var(--fs); color: var(--dim); }
.lv-node { padding: 5px 7px; background: var(--cut); border: 1px solid var(--border-soft); border-radius: var(--radius); }
.lv-node.notable { border-color: var(--border); }
.lv-name { color: var(--text); font-weight: 600; }
.lv-gain { color: var(--ok); font-size: var(--fs); }
.lv-stat { color: var(--dim); font-size: var(--fs); }
.small { font-size: var(--fs); }
</style>
