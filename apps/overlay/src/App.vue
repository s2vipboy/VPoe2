<script setup lang="ts">
import { trRust } from "./i18n";
// Cửa sổ chính (spec 26 §4): 5 mục bên trái, mỗi mục vài trang.
import { computed, onMounted, onUnmounted, reactive, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import {
  api, fmtNum, isCurrency,
  type AppState, type BuildView, type ClipRead, type Config, type Incoming, type LogSnapshot, type ParsedItem,
} from "./api";
import { applyPrefs, watchPrefs } from "./theme";
import { currencyIcon, loadCurrencyIcons } from "./currencyIcons";
import { ago } from "./time";
import { divineEx, ratesAt, refreshPrices, refreshSaid, refreshing, useRates } from "./ratesStore";
import Icon, { type IconName } from "./components/icons/Icon.vue";
import Logo from "./components/icons/Logo.vue";
import Disclosure from "./components/Disclosure.vue";
import SetupWizard from "./components/SetupWizard.vue";
import NowPage from "./components/main/NowPage.vue";
import GearPage from "./components/main/GearPage.vue";
import BuildPage from "./components/main/BuildPage.vue";
import GuidePage from "./components/main/GuidePage.vue";
import SettingsPage from "./components/main/SettingsPage.vue";
import PageHeader from "./components/ui/PageHeader.vue";
import { markNews } from "./whatsNew";
import WhatsNew from "./components/ui/WhatsNew.vue";
import NoticeStack, { type NoticeItem } from "./components/ui/NoticeStack.vue";
import { gdUnseen, watchGamedata } from "./gamedata";
import { currencyView, currencyViewOf, gearView, gearViewOf, goTo, pageRequest, resolvePage, sectionOf, upgradeSlot, type Page, type Section } from "./nav";
import { watchPanels } from "./panels";
import { loadCharacter } from "./characterStore";
import { buildRev, goalStats, loadSheet } from "./statsStore";
import { useVisited } from "./visited";

const sections: { id: Section; label: string; icon: IconName; pages?: { id: string; label: string }[] }[] = [
  { id: "now", label: "Bây giờ", icon: "home", pages: [
    { id: "here", label: "Nhân vật" }, { id: "tree", label: "Cây passive" }, { id: "journal", label: "Nhật ký map" },
  ] },
  { id: "gear", label: "Đồ", icon: "chest", pages: [
    { id: "stash", label: "Kho" }, { id: "craft", label: "Craft" }, { id: "currency", label: "Currency" }, { id: "filter", label: "Filter & lọc kho" }, { id: "trades", label: "Mua bán" },
  ] },
  { id: "build", label: "Build", icon: "sword", pages: [
    { id: "overview", label: "Tổng quan" }, { id: "tree", label: "Cây passive" },
    { id: "upgrade", label: "Nâng cấp" }, { id: "library", label: "Chọn build" },
  ] },
  { id: "guide", label: "Hướng dẫn", icon: "map", pages: [{ id: "campaign", label: "Campaign" }, { id: "leveling", label: "Leveling" }, { id: "endgame", label: "Endgame" }, { id: "atlas", label: "Atlas" }] },
  { id: "settings", label: "Cài đặt", icon: "gear", pages: [
    { id: "general", label: "Chung" }, { id: "game", label: "Game" }, { id: "keys", label: "Bảng & phím tắt" }, { id: "data", label: "Dữ liệu & sự cố" }, { id: "legal", label: "Bản quyền" },
  ] },
];

const state = ref<AppState | null>(null);
const build = ref<BuildView | null>(null);
const buildError = ref<string | null>(null);
const snapshot = ref<LogSnapshot | null>(null);

// ---- Trang đang mở + trang cuối của mỗi mục ----
void loadCurrencyIcons();
useRates();
const rate = computed(() => (divineEx.value ? { text: fmtNum(divineEx.value, 0), div: currencyIcon("Divine Orb"), ex: currencyIcon("Exalted Orb") } : null));

const PAGE_KEY = "overlayTab";
const LAST_KEY = "navLast";
function readLast(): Partial<Record<Section, string>> {
  try {
    return JSON.parse(localStorage.getItem(LAST_KEY) ?? "{}") ?? {};
  } catch {
    return {};
  }
}
const last = reactive(readLast());
const page = ref<Page>(resolvePage(localStorage.getItem(PAGE_KEY), last) ?? "now:here");
const section = computed(() => sectionOf(page.value));
const current = computed(() => sections.find((s) => s.id === section.value)!);
/** Trang đang/nên hiện của một mục (mục không mở thì giữ trang cũ). */
function subOf(sec: Section): string {
  if (section.value === sec) return page.value.split(":")[1] ?? "";
  return resolvePage(sec, last)?.split(":")[1] ?? "";
}
const seen = useVisited(() => section.value);
watch(page, (p) => {
  localStorage.setItem(PAGE_KEY, p);
  const [sec, sub] = p.split(":") as [Section, string?];
  if (sub) last[sec] = sub;
  localStorage.setItem(LAST_KEY, JSON.stringify(last));
}, { immediate: true });
// Tên cũ "regex" còn lưu từ bản trước: rơi đúng đoạn Regex.
if (gearViewOf(localStorage.getItem(PAGE_KEY)) === "regex") gearView.value = "regex";
/** asked: tên do nơi khác yêu cầu (bấm đầu trang thì giữ đoạn đã chọn). */
function go(to: string, asked = true) {
  const view = asked ? gearViewOf(to) : null;
  if (view) gearView.value = view;
  currencyView.value = (asked && currencyViewOf(to)) || currencyView.value;
  if (to.startsWith("build:upgrade:")) upgradeSlot.value = to.slice(14);
  const p = resolvePage(to, last);
  if (p) page.value = p;
}
watch(pageRequest, (p) => {
  if (!p) return;
  go(p);
  pageRequest.value = null;
});

const confirmQuit = ref(false);
/** Chưa đồng ý hoặc chưa cài xong thì app chưa có việc gì để chạy nền: X vẫn là thoát. */
const closeToTray = computed(() => !!state.value && state.value.config.closeToTray && !state.value.disclosureNeeded && state.value.config.setupDone);
function closeMain() {
  if (closeToTray.value) void api.hideOverlay();
  else confirmQuit.value = true;
}
const incoming = ref<Incoming | null>(null);
const notice = ref<string | null>(null);
const craftReady = ref(false);
/** Mọi việc cần báo, nặng trước. Trang "Bây giờ" đã nêu phím lỗi và build ở mục "Cần làm". */
const notices = computed<NoticeItem[]>(() => {
  const s = state.value;
  if (!s) return [];
  const out: NoticeItem[] = [];
  const onNow = page.value === "now:here";
  if (s.paused) out.push({ key: "paused", kind: "error", text: `Đang tạm dừng. Bấm ${s.config.hotkeys.panic} để chạy lại.` });
  if (buildError.value && !onNow) out.push({ key: "build", kind: "error", text: buildError.value, action: "Chọn build", run: () => goTo("build:library") });
  if (notice.value) out.push({ key: "notice", kind: "error", text: notice.value });
  if (refreshSaid.value) out.push({ key: "prices", ...refreshSaid.value });
  if (s.hotkeyErrors.length && !onNow && page.value !== "settings:keys") {
    out.push({ key: "keys", kind: "warn", text: `${s.hotkeyErrors.length} phím tắt chưa đăng ký được`, action: "Sửa phím", run: () => goTo("settings:keys") });
  }
  return out;
});
let seq = 0;
let unlisten: UnlistenFn[] = [];

// Lỗi tạm: tự xoá sau 8 s hoặc khi đổi trang.
let noticeTimer: number | undefined;
watch(notice, (v) => {
  window.clearTimeout(noticeTimer);
  if (v) noticeTimer = window.setTimeout(() => (notice.value = null), 8000);
});
watch(page, () => { notice.value = null; });
let saidTimer: number | undefined;
watch(refreshSaid, (v) => {
  window.clearTimeout(saidTimer);
  if (v) saidTimer = window.setTimeout(() => (refreshSaid.value = null), v.kind === "info" ? 4000 : 12000);
});

// Các trang dùng chung một khung cuộn: nhớ vị trí riêng từng trang, trang mới mở thì ở đầu.
const main = ref<HTMLElement | null>(null);
const scrollAt = new Map<Page, number>();
watch(page, (_, old) => { if (main.value) scrollAt.set(old, main.value.scrollTop); }, { flush: "sync" });
watch(page, (p) => { if (main.value) main.value.scrollTop = scrollAt.get(p) ?? 0; }, { flush: "post" });

// Báo backend khi trang Craft đang mở và sẵn sàng nhận món đồ (định tuyến kiểm đồ).
watch([page, craftReady], () => {
  void api.setRouteCraft(page.value === "gear:craft" && craftReady.value).catch(() => {});
});

/** Món đọc từ clipboard trong cửa sổ này (nút bấm) hoặc được backend gửi cho Craft. */
function handleCopied(text: string, item: ParsedItem | null, error: string | null) {
  notice.value = null;
  let target: Incoming["target"] = "build";
  if (isCurrency(item)) target = "stash";
  else if (page.value === "gear:craft" && craftReady.value) target = "craft";
  incoming.value = { seq: ++seq, target, text, item, error };
  go(target === "stash" ? "gear:stash" : target === "craft" ? "gear:craft" : "build:upgrade");
}

function onClip(r: ClipRead) {
  handleCopied(r.text, r.item, r.error);
}

function onSkipped(reason: string) {
  if (reason === "not-game") {
    notice.value = "Chỉ gửi Ctrl+C khi game đang active. Ngoài game dùng nút Kiểm từ clipboard";
  } else if (reason === "timeout") {
    notice.value = "Không copy được: trỏ chuột vào món đồ rồi bấm lại";
  } else {
    notice.value = `Bỏ qua copy: ${reason}`;
  }
}

async function refreshState() {
  state.value = await api.getState();
}

async function refreshBuild() {
  buildError.value = null;
  if (!state.value?.config.buildDir) {
    build.value = null;
    return;
  }
  try {
    build.value = await api.loadBuild();
  } catch (e) {
    build.value = null;
    buildError.value = String(e);
  }
}

async function onAccepted() {
  await refreshState();
  await refreshBuild();
}

/** Vừa cài xong thì mọi thứ đều mới, không cần bảng "Có gì mới". */
async function onSetupDone() {
  markNews();
  await refreshState();
  await refreshBuild();
}

function onSettingsLoaded(b: BuildView) {
  build.value = b;
  buildError.value = null;
  void refreshState();
  go("build:overview");
}

function onPrefs(c: Config) {
  applyPrefs(c);
  if (state.value) state.value = { ...state.value, config: c };
}

async function onDisclosureReset() {
  await refreshState();
  go("now");
}

async function doSync() {
  try {
    const r = await api.levelSync();
    snapshot.value = {
      state: r.state, session: r.session, stageIndex: r.stageIndex, path: r.path,
      readAt: new Date().toISOString(), live: snapshot.value?.live ?? false,
    };
  } catch (e) {
    notice.value = `Đồng bộ Client.txt lỗi: ${e}`;
  }
}

async function onBuildChanged() {
  buildRev.value++;
  void loadCharacter();
  void loadSheet();
  void goalStats.load();
  await refreshState();
  await refreshBuild();
}

function onKey(e: KeyboardEvent) {
  if (e.key !== "Escape") return;
  // Đang gõ: Esc đầu chỉ rời ô nhập, không ẩn overlay.
  const t = e.target as HTMLElement | null;
  if (t && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName))) {
    t.blur();
    return;
  }
  void api.hideOverlay();
}

onMounted(async () => {
  window.addEventListener("keydown", onKey);
  await refreshState();
  if (state.value) applyPrefs(state.value.config);
  unlisten.push(await watchPrefs(), await watchPanels());
  void loadCharacter();
  void loadSheet();
  void goalStats.load();
  await refreshBuild();
  api.getLogSnapshot().then((s) => { if (s) snapshot.value = s; }).catch(() => {});
  unlisten.push(
    await listen<{ action: string }>("hotkey", () => { void refreshState(); }),
    await getCurrentWebviewWindow().listen<{ text: string; item: ParsedItem | null; error?: string | null }>("item-copied", (ev) => {
      // Currency không bao giờ tự cộng: cửa sổ Kiểm giá lo (spec 26 §2).
      if (!isCurrency(ev.payload.item)) handleCopied(ev.payload.text, ev.payload.item, ev.payload.error ?? null);
    }),
    await listen<{ reason: string; mode?: string }>("item-copy-skipped", (ev) => { if (ev.payload.mode !== "translate") onSkipped(trRust(ev.payload.reason)); }),
    await getCurrentWebviewWindow().listen<{ tab: string }>("open-tab", (ev) => go(ev.payload.tab)),
    await listen("build-changed", () => { void onBuildChanged(); }),
    await listen<{ message: string }>("level-sync-error", (ev) => {
      notice.value = `Đọc Client.txt lỗi: ${trRust(ev.payload.message)}`;
    }),
    await listen<LogSnapshot>("log-state", (ev) => { snapshot.value = ev.payload; }),
    await watchGamedata(),
  );
});

onUnmounted(() => {
  window.removeEventListener("keydown", onKey);
  unlisten.forEach((u) => u());
});
</script>

<template>
  <div class="shell">
    <div class="titlebar" data-tauri-drag-region>
      <span class="title"><Logo /><span>VPoe2</span></span>
      <span v-if="build" class="bname dim" data-tauri-drag-region :title="build.name">{{ build.name.split(' (')[0] }}</span>
      <span v-if="confirmQuit" class="tb-actions">
        Thoát hẳn app?
        <button @click="api.quitApp()">Thoát</button>
        <button @click="confirmQuit = false">Huỷ</button>
      </span>
      <span v-else class="tb-actions">
        <span v-if="state?.config.setupDone" class="chip rate" title="Tỉ giá poe.ninja đã lưu: 1 Divine đổi được bao nhiêu Exalted" data-tauri-drag-region>
          <template v-if="rate">
            <img v-if="rate.div" :src="rate.div" alt="Divine" /><template v-else>Divine</template>
            <span>1 = {{ rate.text }}</span>
            <img v-if="rate.ex" :src="rate.ex" alt="Exalted" /><template v-else>Ex</template>
          </template>
          <span v-else class="dim">Chưa có giá</span>
          <span v-if="refreshing" class="prog" role="status"><span class="spin" />{{ refreshing.done }}/{{ refreshing.total || "…" }}</span>
          <button
            v-else class="ibtn" type="button" aria-label="Lấy giá mới từ poe.ninja"
            :title="ratesAt ? `Lấy lại mọi giá từ poe.ninja, khoảng 1 phút. Tỉ giá: ${ago(ratesAt)}` : 'Lấy mọi giá từ poe.ninja, khoảng 1 phút'" @click="refreshPrices"
          ><Icon name="refresh" :size="15" /></button>
        </span>
        <button v-if="state?.config.setupDone" type="button" class="chip find" @click="api.panelOpen('search')"><span class="dim">Tìm nhanh</span><kbd v-if="state.config.hotkeys.search">{{ state.config.hotkeys.search }}</kbd></button>
        <button class="ibtn" title="Ẩn cửa sổ (Esc)" aria-label="Ẩn cửa sổ" @click="api.hideOverlay()"><Icon name="minus" :size="15" /></button>
        <button class="ibtn" :title="closeToTray ? 'Thu xuống chạy nền' : 'Thoát hẳn'" :aria-label="closeToTray ? 'Thu xuống chạy nền' : 'Thoát hẳn'" @click="closeMain"><Icon name="close" :size="15" /></button>
      </span>
    </div>

    <div v-if="!state" class="content dim">Đang tải...</div>
    <div v-else-if="state.disclosureNeeded" class="content">
      <Disclosure :panic-key="state.config.hotkeys.panic" @accepted="onAccepted" />
    </div>
    <div v-else-if="!state.config.setupDone" class="content"><SetupWizard :state="state" @done="onSetupDone" /></div>
    <div v-else class="body">
      <nav class="rail" aria-label="Mục">
        <button
          v-for="s in sections" :key="s.id" class="rbtn" :class="{ active: section === s.id }" :title="s.label"
          :aria-current="section === s.id ? 'page' : undefined" @click="go(s.id)"
        ><Icon :name="s.icon" :size="20" /><span>{{ s.label }}</span><span v-if="s.id === 'settings' && gdUnseen" class="rdot" /></button>
      </nav>
      <main ref="main" class="content main">
        <PageHeader :title="current.label" :pages="current.pages" :page="subOf(section)" @page="go(section + ':' + $event, false)" />
        <NoticeStack :items="notices" />
        <WhatsNew v-if="page !== 'now:tree' && page !== 'build:tree'" />

        <NowPage
          v-if="seen.has('now')" v-show="section === 'now'" :active="section === 'now'" :sub="subOf('now')"
          :state="state" :build="build" :build-error="buildError" :snapshot="snapshot" @sync="doSync" @refresh="refreshState"
        />
        <GearPage
          v-if="seen.has('gear')" v-show="section === 'gear'" :active="section === 'gear'" :sub="subOf('gear')"
          :build="build" :incoming="incoming" @clip="onClip" @ready="craftReady = $event"
        />
        <BuildPage
          v-if="seen.has('build')" v-show="section === 'build'" :active="section === 'build'" :sub="subOf('build')"
          :state="state" :build="build" :incoming="incoming" @clip="onClip" @loaded="onSettingsLoaded" @refresh="refreshState"
        />
        <GuidePage
          v-if="seen.has('guide')" v-show="section === 'guide'" :active="section === 'guide'" :sub="subOf('guide')"
          :build="build" :snapshot="snapshot" :client-log-path="state.config.clientLogPath ?? null" @sync="doSync"
        />
        <SettingsPage
          v-if="section === 'settings'" :sub="subOf('settings')" :state="state"
          @refresh="refreshState" @disclosure-reset="onDisclosureReset" @prefs="onPrefs"
        />
      </main>
    </div>
  </div>
</template>

<style scoped>
.shell { container-type: inline-size; }
.titlebar .tb-actions { gap: var(--s1); }
.chip { display: inline-flex; align-items: center; gap: 6px; height: 28px; padding: 0 10px; box-sizing: border-box; border: 1px solid var(--border-soft); border-radius: var(--rs); background: var(--raise); font-size: var(--fs); font-weight: 400; white-space: nowrap; }
.chip img { width: 18px; height: 18px; object-fit: contain; pointer-events: none; }
.chip span { pointer-events: none; }
.rate { padding-right: 0; }
.prog { display: inline-flex; align-items: center; gap: 6px; padding-right: 10px; font-variant-numeric: tabular-nums; }
.find { margin: 0 var(--s1); }
kbd { padding: 1px 5px; border: 1px solid var(--border); border-radius: var(--rs); color: var(--gold); font: 600 var(--fs) var(--font-head); }
.bname { flex: 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font-size: var(--fs); }
.body { flex: 1; display: flex; min-height: 0; }
.rail { width: 88px; flex: none; display: flex; flex-direction: column; gap: var(--s1); padding: var(--s2) 5px; border-right: 1px solid var(--border-soft); box-sizing: border-box; }
.rbtn {
  position: relative; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; min-height: 54px; padding: var(--s1) 0; font-size: var(--fs); font-weight: 400; letter-spacing: -0.04em; white-space: nowrap;
  background: transparent; border: 1px solid transparent; border-radius: var(--rs); color: var(--dim);
}
.rbtn:hover:not(:disabled) { color: var(--text); background: var(--raise); border-color: transparent; }
.rbtn.active { color: var(--gold); background: var(--raise); border-color: var(--border); }
.rdot { position: absolute; top: 6px; right: 6px; width: 6px; height: 6px; border-radius: 50%; background: var(--ok); }
/* Cột dọc: trang nào cần thì kéo dài cho đầy cửa sổ. */
.main { display: flex; flex-direction: column; min-width: 0; padding: var(--s3); }
.main > * { flex: none; }
@container (max-width: 780px) {
  .rail { width: 52px; }
  .rbtn { min-height: 42px; }
  .rbtn > span:not(.rdot) { display: none; }
  .bname { display: none; }
  .title { flex: 1; }
}
</style>
