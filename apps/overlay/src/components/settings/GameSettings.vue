<script setup lang="ts">
import { ref } from "vue";
import Hint from "../ui/Hint.vue";
import IconBtn from "../ui/IconBtn.vue";
import { api, prefsOf, type AppState, type Config, type TradePrefs, type UiPrefs } from "../../api";
import { goTo } from "../../nav";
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
    if (candidates.value.length === 1) logPath.value = candidates.value[0];
  } catch (e) {
    err.value = String(e);
  }
}

async function browse() {
  err.value = null;
  ok.value = null;
  try {
    const p = await api.pickClientLog();
    if (p) {
      logPath.value = p;
      await saveLog();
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
  <div>
    <h3>Game</h3>
    <div class="dim">Client.txt</div>
    <div class="row">
      <input v-model="logPath" type="text" placeholder="C:\Program Files (x86)\...\Path of Exile 2\logs\Client.txt" />
      <button title="Chọn file bằng hộp thoại" @click="browse">Duyệt…</button>
      <IconBtn icon="search" tip="Tự tìm" @click="find" />
      <button class="primary" @click="saveLog">Lưu</button>
    </div>
    <div v-if="candidates && candidates.length === 0" class="dim">Không thấy Client.txt</div>
    <div v-for="p in candidates ?? []" :key="p" class="card" role="button" tabindex="0" @click="logPath = p">{{ p }}</div>

    <label class="check">
      <input v-model="advancedCopy" type="checkbox" @change="savePrefs" /> Copy nâng cao
      <Hint text="Ctrl+Alt+C: có tier và % roll; vẫn chỉ 1 lần copy mỗi lần bấm." />
    </label>
    <label class="check">
      <input v-model="autoFollow" type="checkbox" @change="savePrefs" /> Tự theo dõi Client.txt
      <Hint text="Đọc phần mới của file log mỗi giây (không đọc bộ nhớ game). Tắt sẵn; khi tắt, Client.txt chỉ đọc lúc bạn bấm phím đồng bộ." />
    </label>
    <label class="check" :style="{ opacity: autoFollow ? 1 : 0.5 }">
      <input v-model="guideAutoShow" type="checkbox" :disabled="!autoFollow" @change="savePrefs" /> Tự mở bảng Nhiệm vụ theo vùng
      <Hint text="Mở ở vùng campaign, đóng ở hideout/map. Bảng đã ghim không bị đóng." />
    </label>
    <div class="dim">
      League chợ
      <Hint text="Để trống = trang chợ mặc định. Cửa sổ Chợ là trang chính thức của GGG: bạn tự đăng nhập và tự mua; app không đọc trang, không dùng phiên đăng nhập. Nếu đăng nhập Google bị chặn, dùng email/mật khẩu hoặc Steam." />
    </div>
    <div class="row">
      <input v-model="marketLeague" type="text" placeholder="vd: Standard" @change="savePrefs" />
      <button type="button" @click="openMarket">Mở trang chợ</button>
    </div>
    <div v-if="err" class="error">{{ err }}</div>
    <div v-if="ok" class="ok">{{ ok }}</div>

    <h3>Trade</h3>
    <label class="check">
      <input v-model="chatEnabled" type="checkbox" @change="saveTrade" /> Gửi lệnh chat khi bấm nút
      <Hint text="Mỗi lần bấm gửi đúng 1 dòng. Tắt: nút chỉ chép câu vào clipboard để bạn tự dán." />
    </label>
    <label class="check">
      <input :checked="panelOf('trade')?.open" type="checkbox" @change="api.panelToggle('trade').catch((e) => (tradeErr = String(e)))" /> Bật Trade: tự hiện khi có khách hoặc khi bạn hỏi mua
      <Hint :text="`Bật/tắt nhanh bằng ${panelOf('trade')?.hotkey ?? 'nút Trade'}. Cần bật Tự theo dõi Client.txt. Bảng không lấy focus của game.`" />
    </label>
    <label class="check">
      <input v-model="sound" type="checkbox" @change="saveTrade" /> Kêu một tiếng khi có khách mới
      <Hint text="Chỉ kêu khi có người hỏi mua món mới, kể cả lúc bảng Trade đang tắt. Cần bật Tự theo dõi Client.txt." />
    </label>
    <div v-if="sound" class="row vol">
      <span>Âm lượng {{ volume }}%</span>
      <input v-model.number="volume" type="range" min="5" max="100" step="5" aria-label="Âm lượng tiếng báo khách" @change="saveTrade(); testSound()" />
      <button type="button" @click="testSound">Nghe thử</button>
    </div>
    <label class="check">
      <input v-model="autoLang" type="checkbox" @change="saveTrade" /> Nhắn bằng ngôn ngữ của người kia
      <Hint text="Người bán: biết chắc, vì chợ viết câu hỏi mua theo ngôn ngữ của họ. Khách mua: đoán qua chữ trong tên và câu họ gõ, chưa rõ thì dùng tiếng Anh. Đổi tay được trên từng thẻ. Câu của các thứ tiếng khác do app soạn sẵn." />
    </label>
    <div class="dim">Câu tiếng Anh:</div>
    <label v-for="[k, label] in MESSAGES" :key="k" class="msg">
      <span class="dim">{{ label }}</span>
      <input v-model="messages[k]" type="text" maxlength="200" @change="saveTrade" />
    </label>
    <div class="dim"><code>{item}</code> và <code>{price}</code> được thay theo món đang trade.</div>
    <div v-if="tradeErr" class="error">{{ tradeErr }}</div>

    <h3>Item Filter</h3>
    <button type="button" @click="goTo('gear:filter')">Mở trang Filter</button>
  </div>
</template>

<style scoped>
.vol { align-items: center; margin-left: 24px; }
.vol input { flex: none; width: 160px; }
.msg { display: grid; grid-template-columns: 72px 1fr; align-items: center; gap: var(--s2); margin: var(--s1) 0; }
</style>
