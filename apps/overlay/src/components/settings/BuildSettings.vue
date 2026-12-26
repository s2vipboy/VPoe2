<script setup lang="ts">
// Build → Chọn build: build đã lưu, tạo build mới, mở thư mục khác.
import { onMounted, ref } from "vue";
import NewBuild from "../build/NewBuild.vue";
import { api, type AppState, type BuildSummary, type BuildView } from "../../api";

const props = defineProps<{ state: AppState }>();
const emit = defineEmits<{ (e: "loaded", b: BuildView): void; (e: "refresh"): void }>();

const root = ref(props.state.config.buildsRoot ?? "");
const builds = ref<BuildSummary[] | null>(null);
const scanErr = ref<string | null>(null);
const single = ref("");
const singleErr = ref<string | null>(null);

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

onMounted(() => {
  if (root.value) void scan();
});
</script>

<template>
  <div class="bs">
    <section class="pane">
      <div class="hd"><h2>Build đã lưu</h2><button type="button" class="r" title="Thư mục chứa các build, mỗi build một thư mục con" @click="browseRoot">Đổi thư mục</button><button type="button" title="Đọc lại thư mục" :disabled="!root" @click="scan">Quét lại</button></div>
      <div v-if="root" class="dim dir">{{ root }}</div>
      <div v-if="scanErr" class="error">{{ scanErr }}</div>
      <div v-if="!root || builds?.length === 0" class="dim">Chưa có build nào. Tạo một build mới bên dưới.</div>
      <table v-if="builds?.length" class="dt">
        <tbody>
          <tr v-for="b in builds" :key="b.dir" :class="{ on: b.dir === state.config.buildDir }">
            <td><b>{{ b.name }}</b> <span class="dim">{{ [b.ascendancy ?? b.class, b.mainSkill].filter(Boolean).join(", ") }}</span></td>
            <td class="n"><span v-if="b.dir === state.config.buildDir" class="gold">Đang dùng</span><button v-else type="button" @click="pick(b.dir)">Dùng build này</button></td>
          </tr>
        </tbody>
      </table>
    </section>
    <section class="pane"><h2>Tạo build mới</h2><NewBuild @created="created" /></section>
    <section class="pane">
      <h2>Mở một thư mục build khác</h2>
      <div class="ln">
        <input v-model="single" type="text" aria-label="Thư mục của một build" placeholder="Thư mục của một build" @keyup.enter="openSingle" />
        <button type="button" @click="browseSingle">Chọn thư mục</button>
        <button type="button" :disabled="!single.trim()" @click="openSingle">Mở</button>
      </div>
      <div v-if="singleErr" class="error">{{ singleErr }}</div>
    </section>
  </div>
</template>

<style scoped>
.bs { display: flex; flex-direction: column; gap: var(--s3); }
.pane > h2 { margin-bottom: var(--s2); }
.hd, .ln { display: flex; align-items: center; gap: var(--s2); }
.r { margin-left: auto; }
.dir { overflow-wrap: anywhere; }
.dt td { height: 40px; }
.gold { color: var(--gold); }
.ln input { flex: 1; min-width: 0; }
.ln button { flex: none; }
</style>
