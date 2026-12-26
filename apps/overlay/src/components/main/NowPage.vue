<script setup lang="ts">
// Bây giờ (spec 35): nhân vật đang chơi. Đồ và chỉ số · Skill · Cây passive · Nhật ký map. Build mục tiêu nằm ở mục Build.
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { api, prefsOf, xpStatus, type AppState, type BuildView, type GamedataChanges, type LogSnapshot } from "../../api";
import { character, loadCharacter, whole } from "../../characterStore";
import { mainSkillOf } from "../../character";
import { gemInfo } from "../../gems";
import { nowStats } from "../../statsStore";
import { firstStepText } from "../../levelingGuide";
import { findArea, nextArea } from "../../campaign";
import { changeCount, gdStatus, gdUnseen } from "../../gamedata";
import { goTo } from "../../nav";
import { gemVi } from "../../terms";
import { useVisited } from "../../visited";
import CharacterImport from "../now/CharacterImport.vue";
import GearDoll from "../gear/GearDoll.vue";
import SkillGroups from "../gems/SkillGroups.vue";
import PassiveTree from "../PassiveTree.vue";
import JournalPage from "../session/JournalPage.vue";
import StatsPanel from "../stats/StatsPanel.vue";
import StatsTable from "../stats/StatsTable.vue";
import Ago from "../ui/Ago.vue";
import Empty from "../ui/Empty.vue";
import NoticeStack, { type NoticeItem } from "../ui/NoticeStack.vue";
import Term from "../ui/Term.vue";
import Tip from "../ui/Tip.vue";

const props = defineProps<{ active: boolean; sub: string; state: AppState; build: BuildView | null; buildError?: string | null; snapshot: LogSnapshot | null }>();
const emit = defineEmits<{ (e: "sync"): void; (e: "refresh"): void }>();
const seen = useVisited(() => (props.active ? props.sub : null));

const st = computed(() => props.snapshot?.state ?? null);
// Client.txt 1.0 có thể chỉ ghi mã vùng ("G1_town") mà không có "You have entered …" → lấy tên từ lộ trình.
const zoneName = computed(() => st.value?.zone ?? findArea(st.value)?.area.name ?? null);

// ---- Nhân vật ----
const isSupport = (n: string) => gemInfo(n)?.support ?? false;
const skills = computed(() => whole.value?.skills ?? []);
const mainSkill = computed(() => mainSkillOf(skills.value, isSupport));
const level = computed(() => Math.max(whole.value?.level ?? 0, st.value?.charLevel ?? 0) || null);
/** Đã lên level từ lúc nạp: đồ, gem, cây ở đây có thể cũ. */
const behind = computed(() => {
  const a = whole.value?.level, b = st.value?.charLevel;
  return a && b && b > a ? b - a : 0;
});
/** Gem 1.0 mới mà mã của poe.ninja không ghi: nhóm chỉ còn support. */
const lost = computed(() => skills.value.filter((g) => g.enabled && g.gems.every((x) => isSupport(x.name))).length);
/** Người chơi vừa bấm nạp: đo luôn, khỏi phải bấm thêm. */
const stats = ref<InstanceType<typeof StatsTable> | null>(null);
async function measureNew() {
  await loadCharacter();
  await nextTick();
  void stats.value?.run();
}
watch([() => character.value?.at, () => props.build], () => { nowStats.err.value = null; });
const who = computed(() => [whole.value?.ascendancy ?? whole.value?.class ?? st.value?.charClass ?? "Nhân vật", level.value && `lv ${level.value}`].filter(Boolean).join(", "));
const tree = computed(() => (whole.value?.tree ? [whole.value.tree] : []));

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

const xp = computed(() => {
  const s = st.value;
  if (!s || s.charLevel == null || s.areaLevel == null) return null;
  const r = xpStatus(s.charLevel, s.areaLevel);
  const label = r.status === "ok" ? "XP đủ" : r.status === "too-high" ? "Vùng quá cao" : "Quá level";
  const color = r.status === "ok" ? "var(--ok)" : r.status === "too-high" ? "var(--warn)" : "var(--amber)";
  const tip = `Chênh ${r.diff >= 0 ? "+" : ""}${r.diff} (ngưỡng an toàn ±${r.safe}). Công thức PoE1, chưa xác nhận cho PoE2.`;
  return { label, color, tip };
});
const next = computed(() => {
  const s = st.value;
  if (!s?.zone) return null;
  const step = firstStepText(s.areaCode);
  if (step) return step;
  const n = nextArea(findArea(s));
  return n ? n.area.name : null;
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
  if (!props.build && !props.buildError) out.push({ key: "build", kind: "warn", text: "Chưa chọn build mục tiêu", action: "Chọn build", run: () => goTo("build:library") });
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
  <div class="page">
    <div v-show="sub === 'here'" class="now">
      <section v-if="todos.length || todoErr">
        <NoticeStack :items="todos" />
        <div v-if="todoErr" class="error">{{ todoErr }}</div>
      </section>

      <section class="where">
        <span class="line">
          <span class="dim">Đang ở</span> <b :title="snapshot?.live ? 'Đang theo dõi Client.txt' : undefined">{{ zoneName ?? "Chưa biết vùng" }}</b>
          <span v-if="st?.areaLevel != null" class="dim">lv {{ st.areaLevel }}</span>
          <Tip v-if="xp" :text="xp.tip"><span :style="{ color: xp.color }">{{ xp.label }}</span></Tip>
          <template v-if="next"><span class="dim">Tiếp</span> <b>{{ next }}</b></template>
          <span v-if="snapshot && !snapshot.live" class="dim">đọc <Ago :at="snapshot.readAt" /></span>
        </span>
        <span class="acts">
          <button v-if="state.config.clientLogPath && !snapshot?.live" type="button" @click="emit('sync')">Đọc Client.txt</button>
          <button type="button" title="Mở bảng Nhiệm vụ" @click="openQuest">Nhiệm vụ</button>
          <button type="button" @click="api.showWindow('item')">{{ `Kiểm giá ${state.config.hotkeys.price ?? ""}`.trim() }}</button>
        </span>
      </section>

      <section v-if="!character" class="pane focus none">
        <h2>Chưa có nhân vật của bạn</h2>
        <p class="dim">Nạp nhân vật của bạn để thấy đồ, chỉ số, skill và cây passive hiện tại.</p>
        <CharacterImport :who="null" :active="false" @loaded="measureNew" />
        <p class="dim">Hoặc trỏ vào một món trong game, bấm {{ state.config.hotkeys.price || "phím Kiểm giá" }} rồi chọn "Tôi đang mặc món này".</p>
      </section>
      <template v-else>
        <div v-if="character.worn" class="warnbox">Mới biết {{ character.gear.length }} món bạn đã bấm "Tôi đang mặc món này", chỉ số còn lại tính theo build mục tiêu. Nạp cả nhân vật để có đủ đồ, skill và cây passive.</div>
        <div v-else-if="behind" class="warnbox">Bạn đã lên {{ behind }} level từ lúc nạp. Bấm Nạp lại để có đồ và cây mới.</div>
        <CharacterImport :who="character" :active="active && sub === 'here'" @loaded="measureNew" />
        <div class="cols">
          <section class="pane">
            <GearDoll :gear="character.gear" :other="build?.gear.length ? build.gear : null" mode="now" :partial="!!character.worn">
              <h2>{{ who }}</h2>
              <div v-if="mainSkill" class="dim"><Term :en="mainSkill" :vi="gemVi(mainSkill)" /></div>
            </GearDoll>
          </section>
          <section class="pane"><h2>Chỉ số</h2><StatsTable ref="stats" who :build="build" /></section>
        </div>
        <StatsPanel v-if="nowStats.sheet.value" :sheet="nowStats.sheet.value" />
        <p class="dim">Vừa đổi một món: trỏ vào món đó trong game, bấm {{ state.config.hotkeys.price || "phím Kiểm giá" }} rồi chọn "Tôi đang mặc món này".</p>
      </template>
    </div>

    <div v-if="seen.has('skills')" v-show="sub === 'skills'">
      <Empty v-if="!skills.length" icon="search" text="Chưa biết bạn đang dùng gem nào" action="Nạp nhân vật" @action="goTo('now:here')" />
      <template v-else>
        <div v-if="lost" class="warnbox">{{ lost }} nhóm thiếu skill chính: nguồn chưa nhận ra gem mới của bản 1.0. Xuất mã từ PoB2 rồi nạp lại nếu cần đủ.</div>
        <SkillGroups :groups="skills" :spirit-free="nowStats.sheet.value?.spiritUnreserved ?? null" :spirit-total="nowStats.sheet.value?.spirit ?? null" :main-skill="mainSkill" />
      </template>
    </div>

    <!-- Cây vẽ theo cỡ khung: dựng lại mỗi lần mở. -->
    <div v-if="sub === 'tree' && active">
      <Empty v-if="!tree.length" icon="search" text="Chưa biết cây passive của bạn" action="Nạp nhân vật" @action="goTo('now:here')" />
      <div v-else class="tree"><PassiveTree :specs="tree" /></div>
    </div>

    <div v-if="seen.has('journal')" v-show="sub === 'journal'">
      <JournalPage :active="active && sub === 'journal'" :has-log="!!state.config.clientLogPath" :has-build="!!build || !!character" :sync-key="state.config.hotkeys.levelSync" :snapshot="snapshot" />
    </div>
  </div>
</template>

<style scoped>
.page { flex: 1 0 auto; display: flex; flex-direction: column; }
.page > * { width: 100%; }
.now { flex: 1 0 auto; display: flex; flex-direction: column; gap: var(--s3); }
p { margin: 0; }
.where { display: flex; align-items: center; justify-content: space-between; gap: var(--s1) var(--s3); }
.line { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 var(--s2); min-width: 0; }
.acts { flex: none; display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--s1) var(--s2); }
.none { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s2); padding: var(--s5); text-align: center; }
.none > .ci { width: 100%; }
.cols { display: grid; grid-template-columns: minmax(0, 1fr) minmax(min-content, 1fr); gap: var(--s3); }
.cols > .pane { display: flex; flex-direction: column; }
.tree { height: max(420px, calc(100vh / var(--zoom, 1) - 120px)); display: flex; flex-direction: column; }
@container (max-width: 600px) {
  .where { flex-wrap: wrap; }
  .cols { grid-template-columns: minmax(0, 1fr); }
}
</style>
