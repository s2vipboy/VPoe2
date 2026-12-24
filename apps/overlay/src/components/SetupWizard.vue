<script setup lang="ts">
// Thiết lập lần đầu (spec 26 §4): kiểm máy → chọn build → thử phím. Bước nào cũng bỏ qua được.
import { computed, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, prefsOf, type AppState, type BuildSummary, type Diagnostics, type HotkeyAction } from "../api";
import NewBuild from "./build/NewBuild.vue";
import Row from "./ui/Row.vue";
import Switch from "./ui/Switch.vue";
import KeyButton from "./ui/KeyButton.vue";
import Icon from "./icons/Icon.vue";

const props = defineProps<{ state: AppState }>();
const emit = defineEmits<{ (e: "done"): void }>();

const step = ref(1);
const err = ref<string | null>(null);
async function run(fn: () => Promise<unknown>) {
  err.value = null;
  try {
    await fn();
  } catch (e) {
    err.value = String(e);
  }
}

// ---- 1. Kiểm máy ----
/** Lệnh cài chính thức trong README của pob4agents. */
const POB2_INSTALL = "irm https://raw.githubusercontent.com/Path-of-Agents/pob4agents/main/install-poe2.ps1 | iex";
const copied = ref(false);
const copyInstall = () => run(async () => {
  await api.copyText(POB2_INSTALL);
  copied.value = true;
});
const diag = ref<Diagnostics | null>(null);
const checking = ref(false);
const logPath = ref(props.state.config.clientLogPath ?? "");
const candidates = ref<string[]>([]);
const autoFollow = ref(props.state.config.autoFollow);
async function useLog(p: string) {
  await api.setClientLogPath(p);
  logPath.value = p;
  candidates.value = [];
}
async function check() {
  checking.value = true;
  await run(async () => {
    if (!logPath.value) {
      candidates.value = await api.findClientLogs();
      if (candidates.value.length === 1) await useLog(candidates.value[0]);
    }
    diag.value = await api.diagnostics();
  });
  checking.value = false;
}
const browseLog = () => run(async () => {
  const p = await api.pickClientLog();
  if (p) await useLog(p);
});
const saveAuto = () => run(() => api.setUiPrefs({ ...prefsOf(props.state.config), autoFollow: autoFollow.value }));

// ---- 2. Chọn build ----
const root = ref(props.state.config.buildsRoot ?? "");
const builds = ref<BuildSummary[] | null>(null);
const currentBuild = ref(props.state.config.buildDir);
const scan = () => run(async () => {
  builds.value = root.value ? await api.listBuilds(root.value) : null;
});
const browseRoot = () => run(async () => {
  const p = await api.pickFolder();
  if (!p) return;
  root.value = p;
  await scan();
});
const pick = (b: BuildSummary) => run(async () => {
  await api.setBuildDir(b.dir);
  currentBuild.value = b.dir;
});

const created = () => run(async () => {
  const c = (await api.getState()).config;
  root.value = c.buildsRoot ?? "";
  await scan();
  currentBuild.value = c.buildDir;
});

// ---- 3. Thử phím ----
const actions = ref<HotkeyAction[]>([]);
const quest = computed(() => actions.value.find((a) => a.id === "quest") ?? null);
const heard = ref(false);
const rebind = (key: string) => run(async () => {
  heard.value = false;
  actions.value = await api.setHotkey("quest", key);
});

async function next() {
  step.value++;
  if (step.value === 2) await scan();
  if (step.value === 3) await run(async () => { actions.value = await api.hotkeyActions(); });
}
const finish = () => run(async () => {
  await api.setSetupDone(true);
  emit("done");
});

let un: UnlistenFn | null = null;
let dead = false;
onMounted(async () => {
  const u = await listen<{ action: string }>("hotkey", (ev) => {
    if (ev.payload.action === "quest") heard.value = true;
  });
  if (dead) return u();
  un = u;
  await check();
});
onUnmounted(() => {
  dead = true;
  un?.();
});
</script>

<template>
  <div class="wiz">
    <h2>Thiết lập · bước {{ step }}/3</h2>

    <section v-if="step === 1">
      <h3>Kiểm máy</h3>
      <Row label="pob2" hint="Tính DPS, EHP, kháng">
        <span v-if="diag" :class="diag.pob2.found ? 'ok' : 'error'">{{ diag.pob2.found ? "Đạt" : "Chưa cài" }}</span>
      </Row>
      <div v-if="diag && !diag.pob2.found" class="pob">
        <div>Không có pob2 thì app vẫn chạy, chỉ thiếu DPS, EHP và phần so với build. Để cài: mở PowerShell, dán lệnh này, nhấn Enter, đợi xong rồi bấm Kiểm lại.</div>
        <code>{{ POB2_INSTALL }}</code>
        <div class="row">
          <button @click="copyInstall">{{ copied ? "Đã chép" : "Chép lệnh" }}</button>
          <button @click="run(() => api.openLink('https://github.com/Path-of-Agents/pob4agents'))">Trang của pob2</button>
        </div>
      </div>
      <Row label="Client.txt" :hint="logPath || 'Để biết vùng và level'">
        <span v-if="logPath" class="ok">Đạt</span>
        <span v-else class="error">Thiếu</span>
        <button @click="browseLog">Chọn file</button>
      </Row>
      <button v-for="p in candidates" :key="p" class="opt" @click="run(() => useLog(p))">{{ p }}</button>
      <Row label="Game" hint="Nên để Windowed Fullscreen">
        <span v-if="diag" :class="diag.gameRunning ? 'ok' : 'dim'">{{ diag.gameRunning ? "Đang chạy" : "Chưa mở (mở sau cũng được)" }}</span>
      </Row>
      <Row label="Tự theo dõi Client.txt" hint="Đọc phần mới của file log mỗi giây để tự cập nhật vùng">
        <Switch v-model="autoFollow" label="Tự theo dõi Client.txt" @update:model-value="saveAuto" />
      </Row>
      <div class="row"><button :disabled="checking" @click="check">{{ checking ? "Đang kiểm…" : "Kiểm lại" }}</button></div>
    </section>

    <section v-else-if="step === 2">
      <h3>Tạo build mới</h3>
      <NewBuild @created="created" />
      <h3>Hoặc dùng build có sẵn</h3>
      <div class="row">
        <button @click="browseRoot"><Icon name="folder" :size="14" /> Chọn thư mục build</button>
        <span class="dim path-s">{{ root }}</span>
      </div>
      <div v-if="builds && !builds.length" class="dim">Thư mục này không có build nào.</div>
      <button v-for="b in builds ?? []" :key="b.dir" class="opt" :class="{ active: b.dir === currentBuild }" @click="pick(b)">
        <b>{{ b.name }}</b> <span v-if="b.dir === currentBuild" class="ok">đang chọn</span>
        <span class="dim sub">{{ b.class ?? "?" }} / {{ b.ascendancy ?? "?" }} · {{ b.mainSkill ?? "?" }}</span>
      </button>
    </section>

    <section v-else>
      <h3>Thử phím</h3>
      <template v-if="quest">
        <p v-if="!quest.key">Phím bảng Nhiệm vụ chưa gán. Gán một phím để thử.</p>
        <p v-else>Bấm <b>{{ quest.key }}</b> ngay bây giờ (bảng Nhiệm vụ).</p>
        <p role="status" :class="heard ? 'ok' : 'dim'">{{ heard ? "Đạt: app nhận được phím" : "Đang chờ phím…" }}</p>
        <div v-if="quest.error" class="error">{{ quest.error }}</div>
        <Row label="Không ăn? Đổi phím khác">
          <KeyButton :value="quest.key" label="Nhiệm vụ" @record="rebind" @invalid="err = $event" />
        </Row>
      </template>
    </section>

    <div v-if="err" class="error" role="alert">{{ err }}</div>
    <div class="row nav">
      <button v-if="step > 1" @click="step--">Quay lại</button>
      <button v-if="step < 3" class="primary" @click="next">Tiếp</button>
      <button v-else class="primary" @click="finish">Xong</button>
      <button class="skip" @click="finish">Bỏ qua thiết lập</button>
    </div>
  </div>
</template>

<style scoped>
.wiz { max-width: 640px; }
.opt { display: block; width: 100%; text-align: left; margin: var(--s1) 0; padding: var(--s2) var(--s3); overflow-wrap: anywhere; }
.pob { max-width: 540px; padding: var(--s2) 0 var(--s3); border-bottom: 1px solid var(--border-faint); }
.pob code { display: block; margin-top: var(--s2); padding: var(--s2); background: rgba(0, 0, 0, 0.4); overflow-wrap: anywhere; user-select: text; }
.sub { display: block; font-size: var(--fs-s); }
.path-s { overflow-wrap: anywhere; align-self: center; }
.nav { margin-top: var(--s4); }
.skip { margin-left: auto; background: transparent; border-color: transparent; color: var(--dim); }
</style>
