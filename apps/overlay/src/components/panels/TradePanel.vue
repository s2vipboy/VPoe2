<script setup lang="ts">
// Bảng Trade (spec 27 §7). Không có đường nào tự gửi: mọi lệnh đi từ một cú bấm.
import { computed, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, prefsOf, type ChatResult, type QuickCmd, type TradeCard, type TradesState } from "../../api";
import type { CardButton } from "../../trade";
import { useSnapshot } from "../../snapshot";
import PanelShell from "../PanelShell.vue";
import Notice from "../ui/Notice.vue";
import Icon from "../icons/Icon.vue";
import TradeCardRow from "../trade/TradeCardRow.vue";

const cards = ref<TradeCard[]>([]);
const lastFrom = ref<string | null>(null);
const snapshot = useSnapshot();
const ownName = computed(() => snapshot.value?.state.charName ?? null);
const following = ref(true);
/** Trade đang Bật (tự hiện) hay Tắt. */
const on = ref(true);
const autoLang = ref(true);
const key = ref<string | null>(null);
const hasLog = ref(true);
const busy = ref(false);
const sent = ref<Record<number, string | null>>({});
const note = ref<string | null>(null);
const err = ref<string | null>(null);
const armed = ref(false);
const now = ref(Date.now());
let timer = 0;
let armTimer = 0;
let unlisten: UnlistenFn[] = [];
let dead = false;

function apply(s: TradesState) {
  cards.value = s.cards;
  lastFrom.value = s.lastWhisperFrom;
}
async function loadState() {
  const s = await api.getState().catch(() => null);
  if (!s) return;
  following.value = s.config.autoFollow;
  hasLog.value = !!s.config.clientLogPath;
  on.value = s.config.tradeAutoOpen;
  autoLang.value = s.config.tradeAutoLang;
  key.value = s.config.hotkeys.trade || null;
}
async function follow() {
  err.value = null;
  try {
    const s = await api.getState();
    await api.setUiPrefs({ ...prefsOf(s.config), autoFollow: true });
  } catch (e) {
    err.value = String(e);
  }
}

/** Một lệnh một lúc: khoá mọi nút gửi tới khi backend trả lời. */
async function send(run: () => Promise<ChatResult>): Promise<ChatResult | null> {
  if (busy.value) return null;
  busy.value = true;
  err.value = null;
  note.value = null;
  try {
    const r = await run();
    if (!r.sent) note.value = "Đã chép, dán vào chat";
    return r;
  } catch (e) {
    err.value = String(e);
    return null;
  } finally {
    busy.value = false;
  }
}

async function press(c: TradeCard, b: CardButton) {
  if (b.status) {
    err.value = null;
    await api.tradeSet(c.id, b.status).catch((e) => (err.value = String(e)));
    return;
  }
  const action = b.action!;
  const r = await send(() => api.chatTrade(action, c.id));
  if (r) {
    // Lệnh chat đang tắt: chỉ chép câu, nên Xong đóng thẻ luôn.
    if (action === "thanks" && !r.sent) await api.tradeSet(c.id, "done").catch((e) => (err.value = String(e)));
    sent.value = { ...sent.value, [c.id]: action };
    window.setTimeout(() => (sent.value = { ...sent.value, [c.id]: null }), 1000);
  }
}
const quick = (id: QuickCmd) => send(() => api.chatQuick(id));
/** Thoát ra cần hai lần bấm để khỏi nhầm. */
function exit() {
  window.clearTimeout(armTimer);
  if (!armed.value) {
    armed.value = true;
    armTimer = window.setTimeout(() => (armed.value = false), 3000);
    return;
  }
  armed.value = false;
  void quick("cmdExit");
}

onMounted(async () => {
  timer = window.setInterval(() => (now.value = Date.now()), 5000);
  const subs = [
    await listen<TradesState>("trades-changed", (ev) => { now.value = Date.now(); apply(ev.payload); }),
    await listen("prefs-changed", () => void loadState()),
  ];
  if (dead) return subs.forEach((u) => u());
  unlisten = subs;
  api.tradesState().then(apply).catch((e) => (err.value = String(e)));
  void loadState();
});
onUnmounted(() => {
  dead = true;
  unlisten.forEach((u) => u());
  window.clearInterval(timer);
  window.clearTimeout(armTimer);
});
</script>

<template>
  <PanelShell id="trade" title="Trade" auto-height :fixed="490">
    <template #tabs>
      <button type="button" class="ibtn" title="Về hideout của mình (/hideout)" :disabled="busy" aria-label="Về hideout của mình" @click="quick('cmdHideout')"><Icon name="home" :size="16" /></button>
      <button
        type="button" class="ibtn" :title="lastFrom ? `Trả lời ${lastFrom}: mở chat sẵn, bạn tự gõ tiếp` : 'Trả lời người nhắn cuối (chưa có ai nhắn)'"
        :disabled="busy || !lastFrom" aria-label="Trả lời người nhắn cuối" @click="quick('cmdReply')"
      ><Icon name="reply" :size="16" /></button>
      <button
        type="button" class="ibtn" :class="{ arm: armed }" :title="armed ? 'Bấm lần nữa để thoát' : 'Thoát ra màn hình chọn nhân vật (/exit), bấm hai lần'"
        :disabled="busy" aria-label="Thoát ra màn hình chọn nhân vật" @click="exit"
      ><Icon name="logout" :size="16" /></button>
      <span v-if="armed" class="low sure">Bấm lần nữa</span>
    </template>
    <template #actions>
      <button type="button" class="ibtn" title="Lịch sử mua bán" aria-label="Lịch sử mua bán" @click="api.showMainTab('gear:trades')">
        <Icon name="clock" :size="15" />
      </button>
    </template>

    <Notice v-if="!on" kind="info">{{ `Trade đã tắt, bảng không tự hiện nữa.${key ? ` ${key} để bật lại.` : ""}` }}</Notice>
    <Notice v-if="err" kind="error">{{ err }}</Notice>
    <Notice v-if="note" kind="info">{{ note }}</Notice>

    <TradeCardRow
      v-for="c in cards" :key="c.id" :card="c" :own-name="ownName" :now="now" :busy="busy" :sent="sent[c.id] ?? null" :auto-lang="autoLang"
      @press="press(c, $event)" @lang="api.tradeLang(c.id, $event).catch((e) => (err = String(e)))"
    />
    <div v-if="on && !cards.length" class="none dim">
      <template v-if="following">Đang bật, tự hiện khi có khách hoặc khi bạn hỏi mua.</template>
      <template v-else>
        Cần theo dõi Client.txt để thấy tin trade
        <button v-if="hasLog" type="button" class="primary" @click="follow">Bật theo dõi</button>
        <button v-else type="button" class="primary" @click="api.showMainTab('settings:game')">Chọn Client.txt</button>
      </template>
    </div>
  </PanelShell>
</template>

<style scoped>
.none { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); min-height: 28px; }
.ibtn.arm { border-color: var(--warn); color: var(--warn); }
.sure { font-size: var(--fs-s); white-space: nowrap; }
</style>
