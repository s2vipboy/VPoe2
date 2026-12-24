<script setup lang="ts">
import { onMounted, ref } from "vue";
import NewBuild from "../build/NewBuild.vue";
import Hint from "../ui/Hint.vue";
import IconBtn from "../ui/IconBtn.vue";
import { api, type GearStatus, type AppState, type BuildSummary, type BuildView } from "../../api";
import { gearText } from "../../price";

const props = defineProps<{ state: AppState }>();
const emit = defineEmits<{ (e: "loaded", b: BuildView): void; (e: "refresh"): void }>();

const root = ref(props.state.config.buildsRoot ?? "");
const builds = ref<BuildSummary[] | null>(null);
const scanErr = ref<string | null>(null);
const single = ref("");
const singleErr = ref<string | null>(null);
const rateErr = ref<string | null>(null);
const rateOk = ref<string | null>(null);
const sellThreshold = ref(props.state.config.advisor?.sellThresholdEx ?? 1);
const keepGain = ref(props.state.config.advisor?.keepGainPct ?? 1);

async function scan() {
  scanErr.value = null;
  builds.value = null;
  try {
    builds.value = await api.listBuilds(root.value.trim());
    emit("refresh");
  } catch (e) {
    scanErr.value = String(e);
  }
}

async function pick(dir: string) {
  scanErr.value = null;
  try {
    emit("loaded", await api.setBuildDir(dir));
  } catch (e) {
    scanErr.value = String(e);
  }
}

/** Build vừa tạo đã được chọn; thư mục gốc có thể vừa được đặt lần đầu. */
async function created(b: BuildView) {
  emit("loaded", b);
  const s = await api.getState();
  root.value = s.config.buildsRoot ?? root.value;
  gear.value = await api.pobCurrentStatus().catch(() => null);
  await scan();
}

async function browseRoot() {
  scanErr.value = null;
  try {
    const p = await api.pickFolder();
    if (p) {
      root.value = p;
      await scan();
    }
  } catch (e) {
    scanErr.value = String(e);
  }
}

async function browseSingle() {
  singleErr.value = null;
  try {
    const p = await api.pickFolder();
    if (p) {
      single.value = p;
      await openSingle();
    }
  } catch (e) {
    singleErr.value = String(e);
  }
}

async function openSingle() {
  singleErr.value = null;
  try {
    emit("loaded", await api.setBuildDir(single.value.trim()));
  } catch (e) {
    singleErr.value = String(e);
  }
}

async function saveRate() {
  rateErr.value = null;
  rateOk.value = null;
  try {
    await api.setAdvisorPrefs(Math.max(0, sellThreshold.value || 0), Math.max(0, keepGain.value || 0));
    rateOk.value = "Đã lưu.";
    emit("refresh");
  } catch (e) {
    rateErr.value = String(e);
  }
}

const pobCode = ref("");
const gear = ref<GearStatus | null>(null);
const pobErr = ref<string | null>(null);


async function pobRun(f: () => Promise<GearStatus | null>) {
  pobErr.value = null;
  try {
    gear.value = await f();
  } catch (e) {
    pobErr.value = String(e);
  }
}

async function importCode() {
  await pobRun(() => api.pobImportCode(pobCode.value));
  if (!pobErr.value) pobCode.value = "";
}

async function importFile() {
  pobErr.value = null;
  try {
    const p = await api.pickPobXml();
    if (p) await pobRun(() => api.pobImportFile(p));
  } catch (e) {
    pobErr.value = String(e);
  }
}

const clearPob = () => pobRun(() => api.pobCurrentClear());

onMounted(() => {
  void api.pobCurrentStatus().then((g) => (gear.value = g), () => (gear.value = null));
  if (root.value) void scan();
});
</script>

<template>
  <div>
    <h3>Build</h3>
    <div class="dim">Thư mục build</div>
    <div class="row">
      <input v-model="root" type="text" placeholder="Thư mục chứa các build" @keyup.enter="scan" />
      <IconBtn icon="folder" tip="Chọn thư mục…" @click="browseRoot" />
      <IconBtn icon="refresh" tip="Quét" @click="scan" />
    </div>
    <div v-if="scanErr" class="error">{{ scanErr }}</div>
    <div v-if="builds && builds.length === 0" class="dim">
      Không thấy build <Hint text="Mỗi build là một thư mục con. Chưa có thì tạo ở mục Tạo build mới bên dưới." />
    </div>
    <div v-for="b in builds ?? []" :key="b.dir" class="card" role="button" tabindex="0" @click="pick(b.dir)">
      <b>{{ b.name }}</b>
      <div class="dim">{{ b.class ?? "?" }} / {{ b.ascendancy ?? "?" }} · {{ b.mainSkill ?? "?" }}</div>
    </div>
    <h3>Tạo build mới</h3>
    <NewBuild @created="created" />

    <div class="dim">Mở một thư mục build có sẵn</div>
    <div class="row">
      <input v-model="single" type="text" placeholder="Thư mục của một build" @keyup.enter="openSingle" />
      <IconBtn icon="folder" tip="Chọn thư mục…" @click="browseSingle" />
      <IconBtn icon="check" tip="Mở" @click="openSingle" />
    </div>
    <div v-if="singleErr" class="error">{{ singleErr }}</div>

    <h3>Đồ thật <Hint text="Nạp nhân vật đang chơi từ PoB2 để Kiểm giá so với đồ đang mặc thay vì build mẫu." /></h3>
    <div class="row">
      <input v-model="pobCode" type="text" placeholder="Mã build PoB2" @keyup.enter="importCode" />
      <button class="nowrap" :disabled="!pobCode.trim()" @click="importCode">Nạp từ PoB2</button>
    </div>
    <div class="row">
      <button @click="importFile">Chọn file .xml…</button>
      <button v-if="gear" title="Trở về build mẫu" @click="clearPob">Bỏ</button>
    </div>
    <div class="dim">{{ gearText(gear) }}. Đổi một món: Alt+E lên món đó rồi bấm "Tôi đang mặc món này".</div>
    <div v-if="pobErr" class="error">{{ pobErr }}</div>

    <h3>Cố vấn món đồ <Hint text="Kết luận trong cửa sổ Kiểm giá dùng 2 ngưỡng này." /></h3>
    <label class="keyrow">
      <span>Bán NPC nếu giá dưới (Ex)</span>
      <input v-model.number="sellThreshold" type="number" min="0" step="0.5" />
    </label>
    <label class="keyrow">
      <span>Mặc nếu DPS/EHP tăng từ (%)</span>
      <input v-model.number="keepGain" type="number" min="0" step="0.5" />
    </label>
    <div class="row"><button class="primary" @click="saveRate">Lưu</button></div>
    <div v-if="rateErr" class="error">{{ rateErr }}</div>
    <div v-if="rateOk" class="ok">{{ rateOk }}</div>
  </div>
</template>
