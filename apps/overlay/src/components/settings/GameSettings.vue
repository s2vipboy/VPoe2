<script setup lang="ts">
import { ref } from "vue";
import Row from "../ui/Row.vue";
import Switch from "../ui/Switch.vue";
import { api, prefsOf, type AppState, type Config, type TradePrefs, type UiPrefs } from "../../api";
import { panelOf } from "../../panels";

const props = defineProps<{ state: AppState }>();
const emit = defineEmits<{ (e: "prefs", c: Config): void; (e: "refresh"): void }>();

const c = props.state.config;
const logPath = ref(c.clientLogPath ?? "");
const candidates = ref<string[] | null>(null);
const advancedCopy = ref(c.advancedCopy);
const autoFollow = ref(c.autoFollow);
const guideAutoShow = ref(c.guideAutoShow);
const marketLeague = ref(c.marketLeague ?? "");
const err = ref<string | null>(null);
const ok = ref<string | null>(null);

async function find() {
  err.value = null;
  ok.value = null;
  try {
    candidates.value = await api.findClientLogs();
    if (candidates.value.length === 1) await use(candidates.value[0]);
  } catch (e) {
    err.value = String(e);
  }
}

async function use(p: string) {
  logPath.value = p;
  await saveLog();
}

async function browse() {
  err.value = null;
  ok.value = null;
  try {
    const p = await api.pickClientLog();
    if (p) {
      await use(p);
    }
  } catch (e) {
    err.value = String(e);
  }
}

async function saveLog() {
  err.value = null;
  ok.value = null;
  try {
    if (logPath.value.trim()) await api.setClientLogPath(logPath.value.trim());
    ok.value = "Đã lưu đường dẫn.";
    candidates.value = null;
    emit("refresh");
  } catch (e) {
    err.value = String(e);
  }
}

async function openMarket() {
  err.value = null;
  ok.value = null;
  try {
    await api.openMarket();
  } catch (e) {
    err.value = String(e);
  }
}

async function savePrefs() {
  err.value = null;
  const over: Partial<UiPrefs> = {
    advancedCopy: advancedCopy.value,
    autoFollow: autoFollow.value,
    guideAutoShow: guideAutoShow.value,
    marketLeague: marketLeague.value.trim() || null,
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

// ---- Spec 27: lệnh chat và câu nhắn trade ----
const chatEnabled = ref(c.chatEnabled);
const messages = ref({ ...c.tradeMessages });
const tradeErr = ref<string | null>(null);
const autoLang = ref(c.tradeAutoLang);
const sound = ref(c.tradeSound);
const volume = ref(c.tradeVolume);
const MESSAGES = [["ask", "Hỏi còn hàng"], ["wait", "Đợi chút"], ["thanks", "Cảm ơn"], ["sold", "Đã bán"]] as const;
const testSound = () => api.tradeSoundTest(volume.value).catch((e) => (tradeErr.value = String(e)));
async function saveTrade() {
  tradeErr.value = null;
  const prefs: TradePrefs = { chatEnabled: chatEnabled.value, tradeAutoLang: autoLang.value, tradeMessages: { ...messages.value }, tradeSound: sound.value, tradeVolume: volume.value };
  try {
    await api.setTradePrefs(prefs);
    emit("prefs", { ...props.state.config, ...prefs });
  } catch (e) {
    tradeErr.value = String(e);
  }
}
</script>

<template>
  <div class="stack">
    <section class="pane">
      <h2>Client.txt</h2>
      <div class="ln">
        <input v-model="logPath" type="text" aria-label="Đường dẫn Client.txt" placeholder="C:\Program Files (x86)\...\Path of Exile 2\logs\Client.txt" @change="saveLog" />
        <button type="button" @click="browse">Chọn file</button>
        <button type="button" @click="find">Tự tìm</button>
      </div>
      <div v-if="err" class="error" role="alert">{{ err }}</div>
      <div v-else-if="ok" class="ok" role="status">{{ ok }}</div>
      <div v-if="candidates && candidates.length === 0" class="dim">Không thấy Client.txt</div>
      <button v-for="p in candidates ?? []" :key="p" type="button" class="lk cand" @click="use(p)">{{ p }}</button>
      <Row label="Tự theo dõi Client.txt" hint="Đọc phần mới của file log mỗi giây. Tắt thì chỉ đọc khi bạn bấm phím đồng bộ.">
        <Switch v-model="autoFollow" label="Tự theo dõi Client.txt" @update:model-value="savePrefs" />
      </Row>
      <Row label="Tự mở bảng Nhiệm vụ theo vùng" :hint="autoFollow ? 'Mở ở vùng campaign, đóng ở hideout và map. Bảng đã ghim không bị đóng.' : 'Cần bật Tự theo dõi Client.txt.'">
        <Switch v-model="guideAutoShow" label="Tự mở bảng Nhiệm vụ theo vùng" :disabled="!autoFollow" @update:model-value="savePrefs" />
      </Row>
    </section>
    <div class="two">
      <section class="pane">
        <h2>Trade</h2>
        <Row label="Bảng Trade tự hiện" hint="Khi có khách hoặc khi bạn hỏi mua. Cần Tự theo dõi Client.txt.">
          <Switch :model-value="!!panelOf('trade')?.open" label="Bảng Trade tự hiện" @update:model-value="api.panelToggle('trade').catch((e) => (tradeErr = String(e)))" />
        </Row>
        <Row label="Gửi lệnh chat khi bấm nút" hint="Mỗi lần bấm đúng 1 dòng. Tắt thì nút chỉ chép câu để bạn tự dán.">
          <Switch v-model="chatEnabled" label="Gửi lệnh chat khi bấm nút" @update:model-value="saveTrade" />
        </Row>
        <Row label="Nhắn bằng ngôn ngữ của người kia" hint="Khách mua thì đoán qua tên và câu họ gõ. Đổi tay được trên từng thẻ.">
          <Switch v-model="autoLang" label="Nhắn bằng ngôn ngữ của người kia" @update:model-value="saveTrade" />
        </Row>
        <Row label="Kêu một tiếng khi có khách mới">
          <Switch v-model="sound" label="Kêu một tiếng khi có khách mới" @update:model-value="saveTrade" />
        </Row>
        <Row v-if="sound" :label="`Âm lượng ${volume}%`">
          <input v-model.number="volume" type="range" min="5" max="100" step="5" aria-label="Âm lượng tiếng báo khách" @change="saveTrade(); testSound()" />
          <button type="button" @click="testSound">Nghe thử</button>
        </Row>
        <div v-if="tradeErr" class="error" role="alert">{{ tradeErr }}</div>
      </section>
        <section class="pane">
          <h2>Kiểm giá, chợ</h2>
          <Row label="Copy nâng cao" hint="Có tier và % roll. Vẫn chỉ 1 lần copy mỗi lần bấm.">
            <Switch v-model="advancedCopy" label="Copy nâng cao" @update:model-value="savePrefs" />
          </Row>
          <Row label="League"><input v-model="marketLeague" class="lg" type="text" placeholder="Theo trang chợ" aria-label="League chợ" @change="savePrefs" /></Row>
          <Row label="Trang chợ của GGG" hint="Bạn tự đăng nhập, app không đọc trang này. Google bị chặn thì dùng email hoặc Steam.">
            <button type="button" @click="openMarket">Mở</button>
          </Row>
        </section>
    </div>
    <section class="pane">
      <h2>Câu nhắn tiếng Anh</h2>
      <label v-for="[k, label] in MESSAGES" :key="k" class="msg">
        <span>{{ label }}</span>
        <input v-model="messages[k]" type="text" maxlength="200" @change="saveTrade" />
      </label>
      <div class="dim">{{ "{item} và {price} được thay theo món đang trade." }}</div>
    </section>
  </div>
</template>

<style scoped>
.ln { display: flex; gap: var(--s2); margin-bottom: var(--s2); }
.ln input { flex: 1; min-width: 0; }
.ln button { flex: none; }
.cand { display: block; max-width: 100%; text-align: left; overflow-wrap: anywhere; font-weight: 400; }
.lg { width: 150px; }
input[type="range"] { width: 90px; }
.msg { display: grid; grid-template-columns: 112px minmax(0, 1fr); align-items: center; gap: var(--s2); margin-bottom: var(--s1); }
</style>
