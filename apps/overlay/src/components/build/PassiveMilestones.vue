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
import Term from "../ui/Term.vue";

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
const MAX_CHIPS = 6;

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
    <h3><Term en="Passive" /> theo level</h3>
    <div v-if="!levels" class="lvcalc">
      <button class="calc" :disabled="running || !tree" @click="computeLevels">
        {{ running ? "Đang tính…" : "Tính thứ tự theo level (pob2, vài phút)" }}
      </button>
      <span v-if="running && progress && progress.last" class="dim small">Level {{ progress.level }}/{{ progress.last }}</span>
      <span v-if="lvError" class="err small">{{ lvError }}</span>
    </div>
    <button v-for="r in rows" :key="r.m.level" class="ms" :class="{ here: r.here }" @click="open(r)">
      <div class="ms-head">
        <span class="ms-lv">L{{ r.m.level }}</span>
        <span class="ms-n">+{{ r.d.count }} <Term en="Passive" /></span>
        <span v-if="r.d.asc" class="ms-n">+{{ r.d.asc }} <Term en="Ascendancy" /></span>
        <span v-if="r.here" class="now">đang ở đây</span>
      </div>
      <div v-if="r.chips.length" class="ms-chips">
        <span v-for="c in r.chips" :key="c.name" class="chip" :class="{ key: c.key }">{{ c.name }}</span>
        <span v-if="r.more" class="dim small">+{{ r.more }}</span>
      </div>
    </button>
  </div>
  <div v-else class="dim">Build này không chia mốc theo level.</div>
</template>

<style scoped>
.pm { margin: 10px 0; display: flex; flex-direction: column; gap: 6px; }
.pm h3 { font-size: var(--fs-m); font-weight: 700; color: var(--text); margin: 0 0 2px; }
.ms { display: block; width: 100%; text-align: left; padding: 8px 10px; background: #1c1b19; border: 1px solid var(--border-soft); border-radius: 10px; font-size: var(--fs-m); cursor: pointer; }
.ms:hover { border-color: var(--border); }
.ms.here { border-color: var(--ok); }
.ms-head { display: flex; align-items: baseline; gap: 8px; }
.ms-lv { color: var(--text); font-weight: 600; }
.ms-n { color: var(--dim); }
.now { margin-left: auto; color: var(--ok); font-size: var(--fs-s); }
.ms-chips { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; margin-top: 6px; }
.chip { padding: 1px 7px; border: 1px solid var(--border-soft); border-radius: 999px; color: var(--text); font-size: var(--fs-s); }
.chip.key { color: var(--k-ascendancy); border-color: var(--k-ascendancy); }
.small { font-size: var(--fs-s); }
.lvcalc { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
.calc { font-size: var(--fs-s); padding: 4px 10px; }
.err { color: var(--warn); }
</style>
