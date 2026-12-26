<script setup lang="ts">
// Bảng Endgame: tự hiện đúng phần cần ở nơi đang đứng, theo mã vùng trong Client.txt (spec 38 §3.2).
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, prefsOf, type JournalRun } from "../../api";
import { bosses, parseView, placeOf, SECTIONS, type Section } from "../../endgame";
import { useSnapshot } from "../../snapshot";
import BossCard from "../endgame/BossCard.vue";
import HomeCard from "../endgame/HomeCard.vue";
import MapCard from "../endgame/MapCard.vue";
import SectionView from "../endgame/SectionView.vue";
import TrialView from "../endgame/TrialView.vue";
import Icon from "../icons/Icon.vue";
import PanelShell from "../PanelShell.vue";
import Notice from "../ui/Notice.vue";

const snapshot = useSnapshot();
const st = computed(() => snapshot.value?.state ?? null);
const place = computed(() => placeOf(st.value));
const boss = computed(() => { const p = place.value; return p?.kind === "boss" ? bosses.find((b) => b.id === p.id) ?? null : null; });
const floor = computed(() => (place.value?.kind === "sekhemas" ? place.value.floor : null));

// ---- Tự bấm mục khác thì ngừng tự chuyển, tới khi đổi vùng ----
const chosen = ref<{ section: Section; id?: string; n: number } | null>(null);
const menu = ref(false);
let n = 0;
function choose(section: Section, id?: string) {
  chosen.value = { section, id, n: ++n };
  menu.value = false;
}
function follow() {
  chosen.value = null;
  menu.value = false;
}
function go(view: string) {
  const t = parseView(view);
  if (t) choose(t.section, t.id);
}
watch(() => st.value?.areaCode, (code, before) => { if (code && before) follow(); });

const title = computed(() => {
  if (chosen.value) return SECTIONS.find((s) => s.id === chosen.value!.section)!.label;
  switch (place.value?.kind) {
    case "sekhemas": return "Trial of the Sekhemas";
    case "chaos": return "Trial of Chaos";
    case "boss": return boss.value?.name ?? "";
    case "map": return st.value?.zone ?? "Đang vào map";
    case "home": return "Đang ở hideout";
    default: return st.value?.zone ?? "Chưa biết vùng";
  }
});
const sub = computed(() => {
  if (chosen.value || !place.value || place.value.kind === "home") return "";
  const lv = st.value?.areaLevel;
  return [
    boss.value ? st.value?.zone ?? boss.value.area : floor.value ? `tầng ${floor.value}` : null,
    lv ? `lv ${lv}` : null,
  ].filter(Boolean).join(", ");
});

// ---- Các lượt trước, đọc từ Client.txt khi vào map hoặc về hideout ----
const runs = ref<JournalRun[] | null>(null);
watch(() => [place.value?.kind, st.value?.areaCode, st.value?.zoneAt], async ([kind]) => {
  if (kind !== "map" && kind !== "home") return;
  runs.value = await api.mapJournal().then((j) => j.runs, () => null);
}, { immediate: true });

// ---- Tự theo dõi Client.txt đang tắt thì bảng không biết bạn đổi vùng ----
const followLog = ref(true);
const err = ref<string | null>(null);
async function turnOn() {
  err.value = null;
  try {
    const s = await api.getState();
    await api.setUiPrefs({ ...prefsOf(s.config), autoFollow: true });
    followLog.value = true;
  } catch (e) {
    err.value = String(e);
  }
}

let un: UnlistenFn | null = null;
let dead = false;
onMounted(async () => {
  void api.getState().then((s) => { followLog.value = s.config.autoFollow; }, () => {});
  const u = await getCurrentWebviewWindow().listen<{ view: string }>("panel-nav", (ev) => go(ev.payload.view));
  if (dead) return u();
  un = u;
  const first = await api.panelTakeNav().catch(() => null);
  if (first) go(first);
});
onUnmounted(() => {
  dead = true;
  un?.();
});
</script>

<template>
  <PanelShell id="endgame" title="Endgame" auto-height :share="0.6">
    <template #tabs>
      <button
        type="button" class="hb" :class="{ on: !chosen }" :aria-pressed="!chosen"
        :title="chosen ? 'Quay về phần của vùng đang đứng' : 'Bảng tự đổi theo vùng bạn đang đứng'" @click="follow"
      >Theo vùng</button>
      <button type="button" class="hb" :class="{ on: menu || !!chosen }" :aria-expanded="menu" @click="menu = !menu">Mục khác <Icon :name="menu ? 'chevron-down' : 'chevron-right'" :size="14" /></button>
    </template>
    <div class="ep">
      <div v-if="menu" class="menu">
        <button v-for="s in SECTIONS" :key="s.id" type="button" :class="{ on: chosen?.section === s.id }" @click="choose(s.id)">{{ s.label }}</button>
      </div>
      <Notice v-if="!followLog" kind="info" action="Bật" @action="turnOn">Tự theo dõi Client.txt đang tắt nên bảng không biết bạn đổi vùng.</Notice>
      <div v-if="err" class="error">{{ err }}</div>
      <div class="hd"><h2>{{ title }}</h2><span class="dim">{{ sub }}</span></div>
      <SectionView v-if="chosen" :key="chosen.n" :section="chosen.section" :id="chosen.id" />
      <TrialView v-else-if="place?.kind === 'sekhemas' || place?.kind === 'chaos'" :key="place.kind" :trial="place.kind" :floor="floor" brief />
      <BossCard v-else-if="boss" :key="boss.id" :boss="boss" brief />
      <MapCard v-else-if="place?.kind === 'map'" :zone="st?.zone ?? ''" :code="st?.areaCode ?? ''" :map="place.map" :runs="runs" />
      <HomeCard v-else-if="place?.kind === 'home'" :runs="runs" @open="choose" />
      <div v-else class="dim">Ở đây chưa có gì của endgame. Vào Trial, map, phòng boss hoặc hideout thì bảng tự hiện phần cần dùng; muốn đọc trước thì bấm Mục khác.</div>
    </div>
  </PanelShell>
</template>

<style scoped>
.ep { display: flex; flex-direction: column; gap: var(--s3); }
.ep :deep(section:not(.fold) + section:not(.fold)) { border-top: 1px solid var(--border-faint); padding-top: var(--s2); }
.hd { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 var(--s2); }
.hb { flex: none; display: inline-flex; align-items: center; gap: 2px; min-height: 28px; padding: 0 var(--s1); background: transparent; border-color: transparent; color: var(--dim); font-size: var(--fs); }
.hb:hover { color: var(--text); }
.hb.on { color: var(--gold); }
.menu { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: var(--s1); }
.menu button { padding: 0 var(--s1); font-size: var(--fs); }
.menu .on { color: var(--gold); }
</style>
