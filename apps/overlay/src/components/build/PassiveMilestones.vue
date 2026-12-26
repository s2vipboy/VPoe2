<script setup lang="ts">
import { trRust } from "../../i18n";
// "Passive theo level": mỗi mốc build = 1 dòng điểm + chip notable/keystone mới; bấm để xem cây ở mốc đó (cửa sổ Cây).
import { computed, onMounted, onUnmounted, ref } from "vue";
import { emitTo, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, type LevelsFile, type LevelsProgress, type Milestone } from "../../api";
import { charLevel, watchCharLevel } from "../../charLevel";
import { loadTreeJson, type TreeJson } from "../../tree/treeData";
import { diffPassives, milestoneAtOrBelow } from "../../tree/milestoneDiff";
import { MILESTONE_EVENT, MILESTONE_KEY, type MilestoneView } from "../../tree/milestoneView";

const miles = ref<Milestone[]>([]);
const tree = ref<TreeJson | null>(null);

// Thứ tự thật theo level (pob2, spec 24 G): chỉ mời tính khi chưa có levels.json hợp lệ.
const levels = ref<LevelsFile | null>(null);
const running = ref(false);
const progress = ref<LevelsProgress | null>(null);
const lvError = ref<string | null>(null);
let unlisten: UnlistenFn[] = [];
let dead = false;
/** Đăng ký sự kiện; component đã gỡ trong lúc chờ thì huỷ ngay. */
function keep(u: UnlistenFn) {
  if (dead) u();
  else unlisten.push(u);
}

async function refreshLevels() {
  levels.value = await api.buildLevels().catch(() => null);
}

async function computeLevels() {
  if (!tree.value || running.value) return;
  lvError.value = null;
  running.value = true;
  try {
    await api.computeLevels(JSON.stringify(tree.value));
  } catch (e) {
    running.value = false;
    lvError.value = String(e);
  }
}

async function load() {
  miles.value = await api.buildMilestones().catch(() => []);
  if (miles.value.length) tree.value = await loadTreeJson().catch(() => null);
  await refreshLevels();
  running.value = await api.levelsRunning().catch(() => false);
}

onMounted(async () => {
  watchCharLevel();
  keep(await listen<LevelsProgress>("levels-progress", (ev) => {
    progress.value = ev.payload;
    if (ev.payload.done) {
      running.value = false;
      lvError.value = trRust(ev.payload.error);
      void refreshLevels();
    }
  }));
  keep(await listen("build-changed", () => {
    progress.value = null;
    lvError.value = null;
    void load();
  }));
  await load();
});
onUnmounted(() => {
  dead = true;
  unlisten.forEach((u) => u());
});

const current = computed(() => milestoneAtOrBelow(miles.value, charLevel.value));
const MAX_CHIPS = 5;

const rows = computed(() =>
  miles.value.map((m, i) => {
    const d = diffPassives(tree.value, i > 0 ? miles.value[i - 1] : null, m);
    return {
      m, d,
      chips: d.notables.slice(0, MAX_CHIPS),
      more: Math.max(0, d.notables.length - MAX_CHIPS),
      here: current.value === m,
    };
  }),
);

async function open(r: (typeof rows.value)[number]) {
  const view: MilestoneView = {
    level: r.m.level,
    spec: {
      title: `L${r.m.level}`, treeVersion: null, classId: r.m.classId, ascendClassId: null,
      ascendancyId: r.m.ascendancyId, nodes: r.m.nodes,
    },
    added: r.d.added,
  };
  // localStorage chung origin: cửa sổ Cây đọc khi mở nếu sự kiện tới trước lúc nó nghe.
  localStorage.setItem(MILESTONE_KEY, JSON.stringify(view));
  await emitTo("tree", MILESTONE_EVENT, view).catch(() => {});
  await api.showWindow("tree").catch(() => {});
}
</script>

<template>
  <div v-if="rows.length" class="pm">
    <div class="hd">
      <h2>Passive ở từng mốc level</h2>
      <button v-if="!levels" type="button" title="pob2 thử từng node, mất vài phút" :disabled="running || !tree" @click="computeLevels">{{ running ? "Đang tính…" : "Tính thứ tự" }}</button>
    </div>
    <div v-if="running && progress && progress.last" class="dim">Level {{ progress.level }}/{{ progress.last }}</div>
    <div v-if="lvError" class="error">{{ lvError }}</div>
    <button v-for="r in rows" :key="r.m.level" type="button" class="mr" :class="{ here: r.here }" title="Xem cây ở mốc này" @click="open(r)">
      <b>{{ r.m.level }}</b>
      <span>
        <span class="dim">+{{ r.d.count }} Passive<template v-if="r.d.asc">, +{{ r.d.asc }} Ascendancy</template></span><span v-if="r.here" class="ok"> đang ở đây</span>
        <span v-if="r.chips.length" class="names">{{ r.chips.map((c) => c.name).join(", ") }}<span v-if="r.more" class="dim"> +{{ r.more }}</span></span>
      </span>
    </button>
  </div>
  <div v-else class="dim">Build này không chia mốc theo level.</div>
</template>

<style scoped>
.hd { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); min-height: var(--ctl); margin-bottom: var(--s1); }
.mr { display: grid; grid-template-columns: 28px minmax(0, 1fr); gap: var(--s2); width: 100%; padding: var(--s1) 0; text-align: left; font-weight: 400; background: transparent; border: 0; border-top: 1px solid var(--border-faint); border-radius: 0; }
.mr:hover:not(:disabled) { background: var(--raise); border-color: var(--border-faint); }
.mr.here b { color: var(--ok); }
.names { display: block; }
</style>
