<script setup lang="ts">
import { trRust } from "../i18n";
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, type BuildView, type GemAt, type LevelSync, type SkillGroup } from "../api";
import { charLevel, watchCharLevel } from "../charLevel";
import Tip from "./ui/Tip.vue";
import Icon from "./icons/Icon.vue";
import Notice from "./ui/Notice.vue";
import Empty from "./ui/Empty.vue";
import SkillGroups from "./gems/SkillGroups.vue";
import PassiveMilestones from "./build/PassiveMilestones.vue";

const props = defineProps<{ active?: boolean; build: BuildView | null; clientLogPath: string | null }>();
const emit = defineEmits<{ (e: "open-settings"): void }>();
const KEY = "levelingStage";
const idx = ref(Number(localStorage.getItem(KEY) ?? "0") || 0);

const count = computed(() => props.build?.stages.length ?? 0);
// Build khác có ít mốc hơn: về mốc cuối của nó.
watch(count, (n) => { if (n) idx.value = Math.min(idx.value, n - 1); }, { immediate: true });
const stage = computed(() => props.build?.stages[Math.min(idx.value, count.value - 1)] ?? null);
/** Gem của mốc dưới dạng nhóm skill (cùng cách trình bày với trang Build). */
const stageGroups = computed<SkillGroup[]>(() =>
  (stage.value?.gems ?? []).filter((g) => g.length).map((g) => ({
    label: null, enabled: true,
    // level = gem tối đa ở level nhân vật/mốc (ExileDB), không có thì để trống
    gems: g.map((name) => ({ name, gemId: null, level: gemsAt.value.get(name.toLowerCase())?.maxLevel ?? null, quality: null, enabled: true })),
  })),
);

watch(idx, (v) => localStorage.setItem(KEY, String(v)));

// Spec 18: level gem tối đa ở level nhân vật hiện tại (dữ liệu ExileDB). Thiếu dữ liệu → không hiện gì.
const gemsAt = ref<Map<string, GemAt>>(new Map());
async function loadGemsAt() {
  const st = stage.value;
  if (!st) { gemsAt.value = new Map(); return; }
  const names = [st.mainSkill, ...st.gems.flat()].filter((x): x is string => !!x);
  const lv = charLevel.value ?? st.levelTo ?? st.levelFrom ?? null;
  if (!names.length || lv == null) { gemsAt.value = new Map(); return; }
  try {
    const r = await api.gamedataGemsAt([...new Set(names)], lv);
    gemsAt.value = new Map(r.map((g) => [g.name.toLowerCase(), g]));
  } catch {
    gemsAt.value = new Map();
  }
}
watch([stage, charLevel], () => void loadGemsAt(), { immediate: true });
function prev() {
  if (idx.value > 0) idx.value--;
}
function next() {
  if (idx.value < count.value - 1) idx.value++;
}

// --- Đồng bộ từ Client.txt ---
const sync = ref<LevelSync | null>(null);
const syncErr = ref<string | null>(null);
const syncing = ref(false);
let unlisten: UnlistenFn[] = [];

function applySync(s: LevelSync) {
  sync.value = s;
  syncErr.value = null;
  if (s.stageIndex !== null && s.stageIndex !== undefined) idx.value = s.stageIndex;
}

async function doSync() {
  syncing.value = true;
  syncErr.value = null;
  try {
    applySync(await api.levelSync());
  } catch (e) {
    syncErr.value = String(e);
  } finally {
    syncing.value = false;
  }
}

onMounted(async () => {
  watchCharLevel();
  unlisten.push(
    await listen<LevelSync>("level-sync", (ev) => applySync(ev.payload)),
    await listen<{ message: string }>("level-sync-error", (ev) => {
      syncErr.value = trRust(ev.payload.message);
    }),
  );
});
onUnmounted(() => unlisten.forEach((u) => u()));
</script>

<template>
  <div class="lv">
    <Teleport v-if="active" defer to="#page-actions">
      <button v-if="clientLogPath" type="button" title="Lấy level và vùng, rồi tự chọn mốc" :disabled="syncing" @click="doSync">{{ syncing ? "Đang đọc…" : "Đọc Client.txt" }}</button>
      <button v-else type="button" @click="emit('open-settings')">Chọn Client.txt</button>
    </Teleport>
    <Notice v-if="syncErr" kind="error">{{ syncErr }}</Notice>
    <div v-if="sync" class="sums">
      <span><span class="dim">Đang ở</span> <b>{{ sync.state.zone ?? "?" }}</b> <span class="dim">{{ [sync.state.act && `Act ${sync.state.act}`, sync.state.areaLevel && `lv ${sync.state.areaLevel}`].filter(Boolean).join(", ") }}</span></span>
      <Tip :text="`Vùng lúc ${sync.state.zoneAt ?? '?'} · level lúc ${sync.state.levelAt ?? '?'}`"><span><span class="dim">{{ sync.state.charName ?? "?" }}</span> <b>lv {{ sync.state.charLevel ?? "?" }}</b></span></Tip>
    </div>

    <Empty v-if="!build" icon="map" text="Chưa nạp build" />
    <div v-else class="cols">
      <section v-if="stage" class="pane">
        <div class="hd">
          <h2>Lv {{ stage.levelFrom ?? "?" }}–{{ stage.levelTo ?? "?" }}<span class="dim zone">{{ stage.zoneHint ?? stage.id }}</span></h2>
          <span v-if="count > 1" class="nav">
            <button type="button" title="Mốc trước" aria-label="Mốc trước" :disabled="idx <= 0" @click="prev"><Icon name="chevron-left" :size="14" /></button>
            <span class="dim">{{ Math.min(idx, count - 1) + 1 }}/{{ count }}</span>
            <button type="button" title="Mốc sau" aria-label="Mốc sau" :disabled="idx >= count - 1" @click="next"><Icon name="chevron-right" :size="14" /></button>
          </span>
        </div>
        <div v-if="!stage.simulated" class="dim">Bản nháp, chưa đo bằng pob2.</div>
        <SkillGroups v-if="stageGroups.length" :groups="stageGroups" :main-skill="stage.mainSkill" />
        <template v-if="stage.gear.length">
          <h3>Đồ</h3>
          <ul><li v-for="(g, i) in stage.gear" :key="i">{{ g }}</li></ul>
        </template>
        <template v-if="stage.tips.length">
          <h3>Lưu ý</h3>
          <ul><li v-for="(t, i) in stage.tips" :key="i">{{ t }}</li></ul>
        </template>
      </section>
      <section v-else class="pane dim">Build này không có lộ trình leveling.</section>
      <!-- Passive theo mốc level (nhóm skill của build hoàn chỉnh đã có ở trang Build) -->
      <section class="pane"><PassiveMilestones /></section>
    </div>
  </div>
</template>

<style scoped>
.lv { display: flex; flex-direction: column; gap: var(--s3); }
.cols { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); align-items: start; gap: var(--s3); }
.cols > .pane { display: flex; flex-direction: column; gap: var(--s2); }
.hd { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); }
.zone { margin-left: var(--s2); font-size: var(--fs); font-weight: 400; }
.nav { flex: none; display: inline-flex; align-items: center; gap: var(--s2); }
.nav button { width: 28px; padding: 0; display: inline-flex; align-items: center; justify-content: center; }
ul { margin: 0; }
</style>
