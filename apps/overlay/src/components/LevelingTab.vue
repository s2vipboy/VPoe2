<script setup lang="ts">
import { trRust } from "../i18n";
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, type BuildView, type GemAt, type LevelSync, type SkillGroup } from "../api";
import GemIcon from "./gems/GemIcon.vue";
import { gemInfo } from "../gems";
import { gemVi } from "../terms";
import { charLevel, watchCharLevel } from "../charLevel";
import Term from "./ui/Term.vue";
import Tip from "./ui/Tip.vue";
import Hint from "./ui/Hint.vue";
import IconBtn from "./ui/IconBtn.vue";
import Empty from "./ui/Empty.vue";
import SkillGroups from "./gems/SkillGroups.vue";
import PassiveMilestones from "./build/PassiveMilestones.vue";

const props = defineProps<{ build: BuildView | null; clientLogPath: string | null }>();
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
/** "lv nhân vật 30: gem tối đa lv 8 · 11 Mana" — rỗng khi chưa có dữ liệu ExileDB. */
function gemLevelLine(x: string): string {
  const g = gemsAt.value.get(x.toLowerCase());
  if (!g?.maxLevel) return "";
  const who = charLevel.value != null ? `lv nhân vật ${charLevel.value}` : `lv ${stage.value?.levelTo ?? "?"}`;
  return `${who}: gem tối đa lv ${g.maxLevel}${g.cost ? " · " + g.cost : ""}`;
}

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
  <div>
    <div class="panel">
      <div class="row">
        <IconBtn icon="refresh" tip="Đồng bộ từ Client.txt" :disabled="syncing" @click="doSync" />
        <span v-if="syncing" class="dim">Đang đọc...</span>
        <Hint v-if="!clientLogPath && !sync" text="Chưa đặt đường dẫn Client.txt — chọn ở Cài đặt → Game." />
        <a v-if="!clientLogPath && !sync" class="link" role="button" tabindex="0" @click="emit('open-settings')">Cài đặt</a>
      </div>
      <div v-if="syncErr" class="error">{{ syncErr }}</div>
      <div v-if="sync" class="lv-sync">
        <b>{{ sync.state.zone ?? "?" }}</b>
        <span v-if="sync.state.areaLevel" class="dim">Lv {{ sync.state.areaLevel }}</span>
        <span v-if="sync.state.act" class="dim">Act {{ sync.state.act }}</span>
        <Tip :text="`Vùng lúc ${sync.state.zoneAt ?? '?'} · level lúc ${sync.state.levelAt ?? '?'}`">
          <span class="dim">
            {{ sync.state.charName ?? "?" }}<template v-if="sync.state.charClass"> ({{ sync.state.charClass }})</template>
            · lv <b>{{ sync.state.charLevel ?? "?" }}</b>
          </span>
        </Tip>
      </div>
    </div>

    <Empty v-if="!build" icon="map" text="Chưa nạp build" />
    <div v-else-if="!stage" class="dim">Build này không có lộ trình leveling.</div>
    <div v-else>
      <div class="row">
        <button :disabled="idx <= 0" @click="prev">◀</button>
        <span>{{ Math.min(idx, count - 1) + 1 }}/{{ count }}</span>
        <button :disabled="idx >= count - 1" @click="next">▶</button>
        <Tip v-if="!stage.simulated" text="Bản nháp, chưa đo"><span class="draft">nháp</span></Tip>
      </div>
      <h3>Lv {{ stage.levelFrom ?? "?" }}–{{ stage.levelTo ?? "?" }} · {{ stage.zoneHint ?? stage.id }}</h3>
      <div v-if="stage.mainSkill" class="lv-skill">
        <GemIcon v-if="gemInfo(stage.mainSkill)" :name="stage.mainSkill" :size="22" />
        <Term :en="stage.mainSkill" :vi="[gemVi(stage.mainSkill), gemLevelLine(stage.mainSkill)].filter(Boolean).join('\n') || null" />
      </div>
      <SkillGroups v-if="stageGroups.length" class="lv-groups" :groups="stageGroups" :main-skill="stage.mainSkill" />
      <div v-if="stage.gear.length" class="lv-chips">
        <span v-for="(g, i) in stage.gear" :key="i" class="chip">{{ g }}</span>
      </div>
      <ul v-if="stage.tips.length" class="lv-tips">
        <li v-for="(t, i) in stage.tips" :key="i">{{ t }}</li>
      </ul>
    </div>
    <!-- Passive theo mốc level (nhóm skill của build hoàn chỉnh đã có ở trang Build) -->
    <PassiveMilestones v-if="build" />
  </div>
</template>

<style scoped>
.lv-sync,
.lv-skill {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}
.lv-tips { margin: 6px 0 0 16px; padding: 0; color: var(--dim); font-size: var(--fs-s); }
.lv-tips li { margin: 2px 0; }
.lv-chips {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  margin: 6px 0;
}
</style>