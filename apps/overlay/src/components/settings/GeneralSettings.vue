<script setup lang="ts">
import { onMounted, ref } from "vue";
import { showViInline } from "../../uiPrefs";
import { isEn } from "../../i18n";
import LangSwitch from "./LangSwitch.vue";
import Row from "../ui/Row.vue";
import Switch from "../ui/Switch.vue";
import { api, prefsOf, type AppState, type Config, type UiPrefs } from "../../api";

const props = defineProps<{ state: AppState }>();
const emit = defineEmits<{ (e: "prefs", c: Config): void; (e: "refresh"): void }>();

const c = props.state.config;
const opacityPct = ref(Math.round(c.opacity * 100));
const zoomPct = ref(Math.round((c.zoom ?? 1) * 100));
const alwaysOnTop = ref(c.alwaysOnTop);
const showOnStart = ref(c.showOnStart);
const closeItemOnBlur = ref(c.closeItemOnBlur);
const itemKeepsFocus = ref(c.itemKeepsFocus);
const closeToTray = ref(c.closeToTray);
const autoHidePanels = ref(c.autoHidePanels);
const hotkeysOnlyInGame = ref(c.hotkeysOnlyInGame);
const err = ref<string | null>(null);
const info = ref<string | null>(null);

async function save() {
  err.value = null;
  const over: Partial<UiPrefs> = {
    opacity: opacityPct.value / 100,
    zoom: Math.min(2, Math.max(0.5, zoomPct.value / 100)),
    alwaysOnTop: alwaysOnTop.value,
    showOnStart: showOnStart.value,
    closeItemOnBlur: closeItemOnBlur.value,
    itemKeepsFocus: itemKeepsFocus.value,
    closeToTray: closeToTray.value,
    autoHidePanels: autoHidePanels.value,
    hotkeysOnlyInGame: hotkeysOnlyInGame.value,
  };
  try {
    const prefs = { ...prefsOf(props.state.config), ...over };
    await api.setUiPrefs(prefs);
    emit("prefs", { ...props.state.config, ...prefs });
    emit("refresh");
  } catch (e) {
    err.value = String(e);
  }
}

/** Lưu trong Windows chứ không trong config, nên đọc lại mỗi lần mở trang. */
const autostart = ref(false);
onMounted(async () => { autostart.value = await api.autostartGet().catch(() => false); });
async function setAutostart(on: boolean) {
  err.value = null;
  try {
    await api.autostartSet(on);
  } catch (e) {
    err.value = String(e);
  }
  autostart.value = await api.autostartGet().catch(() => false);
}

async function resetPos() {
  err.value = null;
  info.value = null;
  try {
    await api.resetWindowPositions();
    info.value = "Đã đặt lại";
  } catch (e) {
    err.value = String(e);
  }
}
</script>

<template>
  <div class="two">
    <section class="pane">
      <h2>Hiển thị</h2>
      <Row label="Ngôn ngữ · Language"><LangSwitch /></Row>
      <Row :label="`Cỡ chữ: ${zoomPct}%`">
        <input v-model.number="zoomPct" type="range" min="50" max="200" step="10" aria-label="Cỡ chữ" @change="save" />
      </Row>
      <Row :label="`Độ đục nền: ${opacityPct}%`">
        <input v-model.number="opacityPct" type="range" min="60" max="100" step="1" aria-label="Độ đục nền" @change="save" />
      </Row>
      <Row v-if="!isEn()" label="Tiếng Việt bên cạnh thuật ngữ">
        <Switch v-model="showViInline" label="Tiếng Việt bên cạnh thuật ngữ" />
      </Row>
      <Row label="Luôn nằm trên game">
        <Switch v-model="alwaysOnTop" label="Luôn nằm trên game" @update:model-value="save" />
      </Row>
      <Row label="Vị trí cửa sổ và bảng">
        <span v-if="info" class="ok" role="status">{{ info }}</span>
        <button v-else type="button" @click="resetPos">Về mặc định</button>
      </Row>
      <div v-if="err" class="error" role="alert">{{ err }}</div>
    </section>
    <section class="pane">
      <h2>Khi chơi</h2>
      <Row label="Chạy cùng Windows" hint="Nằm chờ ở khay hệ thống để không lỡ khách trade">
        <Switch :model-value="autostart" label="Chạy cùng Windows" @update:model-value="setAutostart" />
      </Row>
      <Row label="Hiện cửa sổ chính khi mở app">
        <Switch v-model="showOnStart" label="Hiện cửa sổ chính khi mở app" @update:model-value="save" />
      </Row>
      <Row label="Nút X chỉ thu xuống chạy nền" hint="Mở lại: bấm icon VPoe2 ở khay hệ thống">
        <Switch v-model="closeToTray" label="Nút X chỉ thu xuống chạy nền" @update:model-value="save" />
      </Row>
      <Row label="Tự ẩn bảng khi rời game" hint="Bảng đã ghim vẫn hiện">
        <Switch v-model="autoHidePanels" label="Tự ẩn bảng khi rời game" @update:model-value="save" />
      </Row>
      <Row label="Phím tắt chỉ chạy trong game" hint="Trừ Cửa sổ chính và Ẩn tất cả">
        <Switch v-model="hotkeysOnlyInGame" label="Phím tắt chỉ chạy trong game" @update:model-value="save" />
      </Row>
      <Row label="Đóng Kiểm giá khi bấm ra ngoài">
        <Switch v-model="closeItemOnBlur" label="Đóng Kiểm giá khi bấm ra ngoài" @update:model-value="save" />
      </Row>
      <Row label="Kiểm giá không làm game mất tiêu điểm" hint="Game không tắt tiếng, nhân vật vẫn điều khiển được. Tắt nếu bấm hay gõ trong Kiểm giá bị lỗi">
        <Switch v-model="itemKeepsFocus" label="Kiểm giá không làm game mất tiêu điểm" @update:model-value="save" />
      </Row>
      <Row v-if="closeToTray" label="Tắt hẳn app">
        <button type="button" @click="api.quitApp()">Thoát VPoe2</button>
      </Row>
    </section>
  </div>
</template>

<style scoped>
input[type="range"] { width: 130px; }
</style>
