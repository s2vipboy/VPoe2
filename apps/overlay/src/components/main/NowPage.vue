<script setup lang="ts">
import { locale } from "../../i18n";
// Bây giờ: việc cần làm · đang ở đâu · nhân vật · phiên chơi (spec 26 §4).
import { computed, onMounted, ref, watch } from "vue";
import SessionTimeline from "../session/SessionTimeline.vue";
import { api, fmtNum, prefsOf, xpStatus, type AppState, type BuildView, type GamedataChanges, type LogSnapshot } from "../../api";
import Tip from "../ui/Tip.vue";
import Term from "../ui/Term.vue";
import Ago from "../ui/Ago.vue";
import NoticeStack, { type NoticeItem } from "../ui/NoticeStack.vue";
import Empty from "../ui/Empty.vue";
import Icon from "../icons/Icon.vue";
import GemIcon from "../gems/GemIcon.vue";
import CharacterCard from "../home/CharacterCard.vue";
import DeathCard from "../home/DeathCard.vue";
import { buildRev } from "../../statsStore";
import { firstStepText } from "../../levelingGuide";
import { findArea, nextArea } from "../../campaign";
import { changeCount, gdStatus, gdUnseen } from "../../gamedata";
import { goTo } from "../../nav";

const props = defineProps<{ state: AppState; build: BuildView | null; buildError?: string | null; snapshot: LogSnapshot | null }>();
const emit = defineEmits<{ (e: "sync"): void; (e: "refresh"): void }>();

// Client.txt 1.0 có thể chỉ ghi mã vùng ("G1_town") mà không có "You have entered …" → lấy tên từ lộ trình.
const zoneName = computed(() => st.value?.zone ?? findArea(st.value)?.area.name ?? null);
// Level nhân vật thật (Client.txt) trước, level của build PoB sau.
const whoLevel = computed(() => st.value?.charLevel ?? props.build?.measured.level ?? null);

// ---- Cần làm: mỗi dòng một nút sửa ngay tại chỗ ----
const todoErr = ref<string | null>(null);
async function pickLog() {
  todoErr.value = null;
  try {
    const p = await api.pickClientLog();
    if (!p) return;
    await api.setClientLogPath(p);
    emit("refresh");
  } catch (e) {
    todoErr.value = String(e);
  }
}
async function followLog() {
  todoErr.value = null;
  try {
    await api.setUiPrefs({ ...prefsOf(props.state.config), autoFollow: true });
    emit("refresh");
  } catch (e) {
    todoErr.value = String(e);
  }
}
const pob2Missing = ref(false);
onMounted(async () => {
  const d = await api.diagnostics().catch(() => null);
  pob2Missing.value = !!d && !d.pob2.found;
});
function openQuest() {
  api.panelOpen("quest").catch((e) => { todoErr.value = String(e); });
}

const st = computed(() => props.snapshot?.state ?? null);
const session = computed(() => props.snapshot?.session ?? null);

const TL_KEY = "home.timelineOpen";
const tlOpen = ref(localStorage.getItem(TL_KEY) === "1");
watch(tlOpen, (v) => localStorage.setItem(TL_KEY, v ? "1" : "0"));

const xp = computed(() => {
  const s = st.value;
  if (!s || s.charLevel == null || s.areaLevel == null) return null;
  const r = xpStatus(s.charLevel, s.areaLevel);
  const label = r.status === "ok" ? "XP đủ" : r.status === "too-high" ? "Vùng quá cao" : "Quá level";
  const color = r.status === "ok" ? "var(--ok)" : r.status === "too-high" ? "var(--warn)" : "var(--amber)";
  const tip = `Chênh ${r.diff >= 0 ? "+" : ""}${r.diff} (ngưỡng an toàn ±${r.safe}). Công thức PoE1, chưa xác nhận cho PoE2.`;
  return { label, color, tip };
});

const stage = computed(() => {
  const i = props.snapshot?.stageIndex;
  if (i == null || !props.build) return null;
  return props.build.stages[i] ?? null;
});
const stageGems = computed(() => stage.value?.gems[0] ?? []);

const next = computed(() => {
  const s = st.value;
  if (!s?.zone) return null;
  const step = firstStepText(s.areaCode);
  if (step) return step;
  const n = nextArea(findArea(s));
  return n ? n.area.name : null;
});

const resTile = computed(() => {
  const r = props.build?.measured.resists;
  if (!r || (r.fire == null && r.cold == null && r.lightning == null && r.chaos == null)) return null;
  const missing: { k: string; d: number }[] = [];
  for (const [k, v] of [["Fire", r.fire], ["Cold", r.cold], ["Lightning", r.lightning]] as const) {
    if (v != null && v < 75) missing.push({ k, d: v - 75 });
  }
  if (r.chaos != null && r.chaos < 0) missing.push({ k: "Chaos", d: r.chaos });
  missing.sort((a, b) => a.d - b.d);
  if (!missing.length) return { value: "OK", sub: "75%", state: "ok" as const, missing: "" };
  const miss = missing.map((m) => `${m.k === "Lightning" ? "Light" : m.k} ${m.d}`.replace("-", "−")).join(" · ");
  const names = new Set(missing.map((m) => m.k));
  const vals = { Fire: r.fire, Cold: r.cold, Lightning: r.lightning } as Record<string, number | null | undefined>;
  const okList = ["Fire", "Cold", "Lightning"]
    .filter((k) => !names.has(k) && vals[k] != null)
    .map((k) => `${k === "Lightning" ? "Light" : k} ${vals[k]}`);
  return { value: "Thiếu", sub: okList.join(" · "), state: "bad" as const, missing: miss };
});

const spirit = computed(() => props.build?.measured.spiritFree ?? null);

function mmss(sec: number | null | undefined) {
  if (sec == null) return "?";
  const s = Math.round(sec);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}
// Thời gian phiên = từ lúc bắt đầu tới sự kiện cuối trong Client.txt (không tới "bây giờ":
// log cũ hoặc đã thoát game thì đếm tới hiện tại sẽ sai).
const lastEventMs = computed(() => {
  const s = session.value;
  if (!s) return NaN;
  const stamps = [
    ...(s.events ?? []).map((e) => e.at),
    ...s.maps.map((m) => m.enteredAt),
    st.value?.zoneAt,
    st.value?.levelAt,
  ];
  let best = NaN;
  for (const a of stamps) {
    const t = a ? new Date(a).getTime() : NaN;
    if (!Number.isNaN(t) && !(t <= best)) best = t;
  }
  return best;
});
const elapsed = computed(() => {
  const t = session.value?.startedAt ? new Date(session.value.startedAt).getTime() : NaN;
  const end = lastEventMs.value;
  if (Number.isNaN(t) || Number.isNaN(end)) return "?";
  const min = Math.max(0, Math.floor((end - t) / 60000));
  return min >= 60 ? `${Math.floor(min / 60)}h${String(min % 60).padStart(2, "0")}` : `${min}m`;
});
function hm(ms: number) {
  return Number.isNaN(ms) ? "?" : new Date(ms).toLocaleTimeString(locale(), { hour: "2-digit", minute: "2-digit", hour12: false });
}
const elapsedTip = computed(() => {
  const s = session.value?.startedAt ? new Date(session.value.startedAt).getTime() : NaN;
  return `Phiên: ${hm(s)} → ${hm(lastEventMs.value)} (sự kiện cuối)`;
});

const gdChanges = ref<GamedataChanges | null>(null);
watch(gdUnseen, async (v) => {
  gdChanges.value = null;
  if (!v) return;
  try { gdChanges.value = await api.gamedataChanges(); } catch { /* bỏ qua */ }
}, { immediate: true });
const gdTotal = computed(() =>
  Object.values(gdChanges.value?.sections ?? {}).reduce((a, s) => a + changeCount(s), 0));

const todos = computed<NoticeItem[]>(() => {
  const c = props.state.config;
  const out: NoticeItem[] = [];
  if (pob2Missing.value) out.push({ key: "pob2", kind: "error", text: "Không thấy pob2: chưa tính được DPS, EHP", action: "Kiểm tra", run: () => goTo("settings:data") });
  // Build hỏng thì nói luôn lý do (App không lặp lại ở trang này).
  if (props.buildError) out.push({ key: "build", kind: "error", text: props.buildError, action: "Chọn build", run: () => goTo("build:library") });
  if (!c.clientLogPath) out.push({ key: "log", kind: "warn", text: "Chưa nối Client.txt nên chưa biết bạn đang ở đâu", action: "Chọn file", run: pickLog });
  if (props.state.hotkeyErrors.length) out.push({ key: "keys", kind: "warn", text: `${props.state.hotkeyErrors.length} phím tắt bị app khác giữ`, action: "Sửa phím", run: () => goTo("settings:keys") });
  if (!props.build && !props.buildError) out.push({ key: "build", kind: "warn", text: "Chưa chọn build", action: "Chọn build", run: () => goTo("build:library") });
  if (c.clientLogPath && !c.autoFollow) out.push({ key: "follow", kind: "info", text: "Tự theo dõi Client.txt đang tắt", action: "Bật", run: followLog });
  if (gdUnseen.value) {
    const touched = gdChanges.value?.touched.length;
    out.push({
      key: "patch", kind: "info", action: "Xem", run: () => goTo("settings:data"),
      text: `Patch ${gdChanges.value?.to.patch || gdStatus.value?.patch}: ${gdTotal.value} thay đổi${touched ? `, ${touched} chạm build` : ""}`,
    });
  }
  return out;
});
</script>

<template>
  <div class="now">
    <section v-if="todos.length || todoErr">
      <h2>Cần làm</h2>
      <NoticeStack :items="todos" />
      <div v-if="todoErr" class="error">{{ todoErr }}</div>
    </section>

    <section>
      <h2>Đang ở</h2>
      <div class="line">
        <b class="zone">{{ zoneName ?? "Chưa biết vùng" }}</b>
        <span v-if="st?.areaLevel != null" class="dim">vùng lv {{ st.areaLevel }}</span>
        <span v-if="st?.charName || whoLevel != null" class="dim">{{ st?.charName ?? "Nhân vật" }}<template v-if="whoLevel != null"> lv {{ whoLevel }}</template></span>
        <Tip v-if="xp" :text="xp.tip"><span :style="{ color: xp.color }">{{ xp.label }}</span></Tip>
      </div>
      <div v-if="next">Tiếp: <b>{{ next }}</b></div>
      <div v-if="stageGems.length" class="gems"><GemIcon v-for="g in stageGems" :key="g" :name="g" :size="28" /></div>
      <div class="acts">
        <button class="primary" @click="openQuest">Mở bảng Nhiệm vụ</button>
        <button @click="goTo('settings:keys')">Bật/tắt bảng</button>
        <button v-if="state.config.clientLogPath" @click="emit('sync')">Đọc Client.txt</button>
        <button @click="api.showWindow('item')">Kiểm giá<template v-if="state.config.hotkeys.price"> ({{ state.config.hotkeys.price }})</template></button>
        <span v-if="snapshot" class="dim small">{{ snapshot.live ? "Đang theo dõi" : "Đọc" }} <Ago :at="snapshot.readAt" /></span>
      </div>
    </section>

    <section>
      <h2>Nhân vật</h2>
      <Empty v-if="!build" icon="sword" text="Chọn build để xem DPS, EHP, kháng" action="Chọn build" @action="goTo('build:library')" />
      <template v-else>
        <div class="line stats" role="button" tabindex="0" title="Xem chỉ số đầy đủ" @click="goTo('build:stats')">
          <span><Term en="DPS" /> <b>{{ fmtNum(build.measured.dps) }}</b></span>
          <span><Term en="EHP" /> <b>{{ fmtNum(build.measured.ehp) }}</b></span>
          <span><Term en="Resist" :vi="null" />
            <b v-if="resTile?.state === 'bad'" class="low">{{ resTile.missing }}</b>
            <b v-else :class="{ ok: resTile?.state === 'ok' }">{{ resTile?.value ?? "—" }}</b></span>
          <span><Term en="Spirit" /> <b :class="{ low: spirit != null && spirit < 0 }">{{ spirit ?? "—" }}</b></span>
        </div>
        <div v-if="build.measured.redText.length" class="warnbox" :title="build.measured.redText.join('\n')">
          {{ build.measured.redText.length }} cơ chế PoB2 chưa mô phỏng
        </div>
        <CharacterCard :char-level="st?.charLevel" :build-key="buildRev" />
      </template>
    </section>

    <DeathCard v-if="session?.deaths" :events="session.events ?? []" :has-build="!!build" />

    <section v-if="session">
      <h2>Phiên chơi</h2>
      <div class="line">
        <Tip :text="elapsedTip"><span>Thời gian <b>{{ elapsed }}</b></span></Tip>
        <span>Map <b>{{ session.mapsCount }}</b></span>
        <span>Trung bình <b>{{ mmss(session.avgMapSeconds) }}</b></span>
        <span>Chết <b :class="{ low: session.deaths > 0 }">{{ session.deaths }}</b></span>
        <span>Lên level <b>{{ session.levelUps }}</b></span>
      </div>
      <button type="button" class="jbtn" @click="goTo('now:journal')">Nhật ký map</button>
      <button type="button" class="fold" :aria-expanded="tlOpen" @click="tlOpen = !tlOpen">
        <Icon :name="tlOpen ? 'chevron-down' : 'chevron-right'" :size="14" /> Dòng thời gian
      </button>
      <SessionTimeline v-if="tlOpen" :events="session.events ?? []" :sync-key="state.config.hotkeys.levelSync" />
    </section>
  </div>
</template>

<style scoped>
.now { display: flex; flex-direction: column; gap: var(--s5); max-width: 860px; }
h2 { margin: 0 0 var(--s2); }
.line { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--s1) var(--s4); font-variant-numeric: tabular-nums; }
.zone { font-size: var(--fs-l); }
.stats { cursor: pointer; border-radius: 6px; }
.stats:hover { background: var(--hover); }
.stats b { font-size: var(--fs-l); margin-left: var(--s1); }
.gems { display: flex; flex-wrap: wrap; gap: var(--s1); margin-top: var(--s2); }
.acts { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); margin-top: var(--s3); }
.small { font-size: var(--fs-s); }
.jbtn { margin: var(--s2) var(--s2) 0 0; }
.fold { display: inline-flex; align-items: center; gap: var(--s1); margin-top: var(--s2); background: transparent; border-color: transparent; color: var(--dim); }
</style>
