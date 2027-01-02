<script setup lang="ts">
import { trRust } from "../i18n";
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";
import { api, isCurrency, type AppState, type ModLine, type ParsedItem } from "../api";
import { handOver } from "../craft/saved";
import { pageZoom, wantHeight } from "../fitHeight";
import { useKeyboardLoan } from "../keyboardLoan";
import { applyPrefs, watchPrefs } from "../theme";
import { loadCurrencyIcons } from "../currencyIcons";
import Empty from "./ui/Empty.vue";
import CraftBaseCard from "./item/CraftBaseCard.vue";
import CurrencyQuote from "./item/CurrencyQuote.vue";
import ImpactLine from "./item/ImpactLine.vue";
import ItemHeader, { type MenuItem } from "./item/ItemHeader.vue";
import ItemTranslate from "./item/ItemTranslate.vue";
import PriceCard from "./item/PriceCard.vue";
import PriceResults from "./item/PriceResults.vue";
import SearchBar from "./item/SearchBar.vue";
import StatLines from "./item/StatLines.vue";
import UniquePrice from "./item/UniquePrice.vue";
import WaystoneInfo from "./item/WaystoneInfo.vue";
import { loadSheet } from "../statsStore";
import { usePrice } from "./item/usePrice";

void loadCurrencyIcons();

const state = ref<AppState | null>(null);
const text = ref("");
const item = ref<ParsedItem | null>(null);
const itemError = ref<string | null>(null);
const skipNotice = ref<string | null>(null);
const pinned = ref(false);
const msg = ref<string | null>(null);
/** Tăng mỗi món mới. */
const itemSeq = ref(0);
/** Tăng thêm cả khi đổi build: tính lại pob2. */
const checkSeq = ref(0);
const price = usePrice();
/** Đã có kết quả: danh sách chỉ số thu lại, bấm Sửa mới mở. */
const editing = ref(false);
const impact = ref<InstanceType<typeof ImpactLine> | null>(null);
let unlisten: UnlistenFn[] = [];

const mods = computed<ModLine[]>(() => item.value?.mods ?? []);
const currency = computed(() => !!item.value && isCurrency(item.value));
const isWaystone = computed(() => (item.value?.itemClass ?? "").toLowerCase() === "waystones");
const waystoneLines = computed(() => {
  const it = item.value;
  if (!it) return [];
  if (it.mods?.length) return it.mods.flatMap((m) => m.text);
  return [...it.enchants, ...it.runes, ...it.implicits, ...it.explicits, ...it.crafted];
});

function setItem(t: string, it: ParsedItem | null, err: string | null) {
  text.value = t;
  item.value = it;
  itemError.value = err && trRust(err);
  skipNotice.value = null;
  msg.value = null;
  added.value = null;
  editing.value = false;
  itemSeq.value++;
  checkSeq.value++;
  price.reset(it && !isCurrency(it) ? t : "");
}
watch(() => price.result, (r) => { if (r) editing.value = false; });

function onSkipped(reason: string) {
  if (reason === "not-game") skipNotice.value = "Game không ở phía trước. Bấm vào game, rê chuột vào món rồi bấm lại.";
  else if (reason === "timeout") skipNotice.value = "Không copy được. Rê chuột đúng vào món đồ rồi bấm lại.";
  else skipNotice.value = `Bỏ qua copy: ${reason}`;
}

async function paste() {
  try {
    const c = await api.readClipboardOnce();
    setItem(c.text, c.item, c.error);
  } catch (e) {
    itemError.value = String(e);
  }
}

async function togglePin() {
  pinned.value = !pinned.value;
  await api.setItemPinned(pinned.value).catch(() => {});
}
const close = () => api.hideWindow("item");
/** Phôi: trang bị Normal/Magic còn craft được. */
const isBase = computed(() => {
  const it = item.value;
  return !!it && !currency.value && !isWaystone.value && !it.corrupted && !it.unidentified && ["Normal", "Magic"].includes(it.rarity ?? "")
    && !/flask|charm|jewel|tablet|relic|gem/i.test(it.itemClass);
});
const say = (p: Promise<unknown>, ok: string) => p.then(() => { msg.value = ok; }, (e) => { msg.value = String(e); });
let msgTimer = 0;
watch(msg, (m) => { window.clearTimeout(msgTimer); if (m) msgTimer = window.setTimeout(() => (msg.value = null), 6000); });
/** Vừa cộng một chồng currency: số trong Kho bây giờ, để thấy khi bấm trùng và sửa lại bằng một nút. */
const added = ref<{ name: string; stack: number; total: number } | null>(null);
async function addToStash() {
  const it = item.value, seq = itemSeq.value;
  const name = it?.baseType ?? it?.name;
  if (!it || !isCurrency(it) || !name) return say(api.addItemText(text.value, ""), "Đã thêm vào kho.");
  try {
    const inv = await api.addItemText(text.value, "");
    if (seq !== itemSeq.value) return;
    msg.value = null;
    const stack = it.stackSize?.[0] ?? 1;
    added.value = { name, stack, total: inv.currency.find((c) => c.name.toLowerCase() === name.toLowerCase())?.count ?? stack };
  } catch (e) {
    msg.value = String(e);
  }
}
async function setStash() {
  const a = added.value;
  if (!a) return;
  try {
    await api.applyCurrency(a.name, a.stack, "set");
    if (added.value === a) added.value = { ...a, total: a.stack };
  } catch (e) {
    msg.value = String(e);
  }
}
const isUnique = computed(() => item.value?.rarity === "Unique");
/** Trang bị, jewel: thứ có mod để đọc và so. */
const gear = computed(() => !!item.value && !currency.value && !isWaystone.value);
/** Việc ít dùng nằm sau nút ⋯. */
const menu = computed<MenuItem[]>(() => {
  const it = item.value;
  if (!it) return [];
  const base = price.draft?.typeLine ?? it.baseType;
  const l: MenuItem[] = [];
  if (gear.value && !it.unidentified) l.push({ label: "Tôi đang mặc món này", run: () => void impact.value?.wear() });
  l.push({ label: "Thêm vào kho", run: addToStash });
  if (price.result) l.push({ label: "Theo dõi giá", run: () => void say(api.watchAdd(it.name ?? it.baseType ?? it.itemClass, price.result!.draft), "Đã theo dõi, xem ở Chợ.") });
  if (!currency.value) l.push({ label: "Mở trên chợ", run: () => void price.openMarket() });
  if (gear.value && !isUnique.value && base) l.push({ label: "Luôn hiện base này trong filter", run: () => void say(api.filterKeep(base, Math.min(it.itemLevel ?? 1, 75), true), "Đã thêm. Có hiệu lực từ lần cài filter kế tiếp.") });
  if (gear.value && !isUnique.value && !it.unidentified) l.push({ label: "Craft tiếp món này", run: () => { handOver(text.value, it); void say(api.showMainTab("gear:craft"), "Đã gửi sang Đồ → Craft."); } });
  if (gear.value && !isUnique.value) l.push({ label: "Mở Craft of Exile", run: () => void say(api.openCraftOfExile(text.value), "Đã mở trình duyệt.") });
  return l;
});
/** Số Prefix, Suffix còn trống, lấy từ dòng "Empty Prefix" của bản nháp. */
const free = computed(() => {
  const l = (price.draft?.rows ?? []).filter((r) => r.tag === "empty").map((r) => r.text.replace("Empty ", ""));
  return l.length ? `còn trống ${l.join(", ")}` : null;
});
const CRAFT_KEY = "price.craftOpen";
const craftOpen = ref(localStorage.getItem(CRAFT_KEY) === "1");
watch(craftOpen, (v) => localStorage.setItem(CRAFT_KEY, v ? "1" : "0"));

function onKey(e: KeyboardEvent) {
  const t = e.target as HTMLElement | null;
  // Enter = Tìm; trên nút và danh sách chọn thì giữ hành vi của chúng.
  if (e.key === "Enter") {
    if (!e.repeat && !t?.closest("button, select, textarea, summary, [role=button]")) void price.search();
    return;
  }
  if (e.key !== "Escape") return;
  // Đang gõ: Esc chỉ rời ô nhập, không đóng cửa sổ.
  if (t && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName))) {
    t.blur();
    return;
  }
  void close();
}

// Đang chơi thì cửa sổ không lấy tiêu điểm của game (itemwin.rs); tự đóng cũng do bên đó lo.
const { loan } = useKeyboardLoan();

// ---- Cửa sổ cao vừa nội dung. Nở ngay, co chậm lại để không giật lúc đang tải. ----
const root = ref<HTMLElement | null>(null);
const body = ref<HTMLElement | null>(null);
const inner = ref<HTMLElement | null>(null);
let fitTimer = 0;
let lastH = 0;
function want() {
  const r = root.value, b = body.value, i = inner.value;
  return r && b && i ? wantHeight({
    shell: r.offsetHeight, body: b.offsetHeight, content: i.scrollHeight, pad: 0, zoom: pageZoom(),
    availHeight: window.screen.availHeight, screenY: 0, share: 0.85, min: 160,
  }) : lastH;
}
async function applyHeight() {
  const h = want();
  if (Math.abs(h - lastH) < 2) return;
  lastH = h;
  const win = getCurrentWindow();
  await win.setSize(new LogicalSize(window.innerWidth, h));
  // Mở gần mép dưới màn hình rồi nở ra: đẩy lên cho khỏi bị khuất.
  const [pos, sf, mon] = await Promise.all([win.outerPosition(), win.scaleFactor(), currentMonitor()]);
  if (!mon) return;
  const y = Math.max(mon.position.y, Math.min(pos.y, mon.position.y + mon.size.height - Math.round(h * sf)));
  if (y !== pos.y) await win.setPosition(new PhysicalPosition(pos.x, y));
}
function fit() {
  window.clearTimeout(fitTimer);
  fitTimer = window.setTimeout(() => void applyHeight().catch(() => {}), want() > lastH ? 0 : 400);
}
const ro = new ResizeObserver(fit);

onMounted(async () => {
  if (inner.value) ro.observe(inner.value);
  window.addEventListener("keydown", onKey);
  state.value = await api.getState();
  applyPrefs(state.value.config);
  unlisten.push(
    await listen("build-changed", () => {
      void loadSheet();
      checkSeq.value++; // kết quả pob2 đang hiện là của build cũ
    }),
    await watchPrefs(),
    await getCurrentWebviewWindow().listen<{ text: string; item: ParsedItem | null; error?: string | null }>("item-copied", (ev) => {
      setItem(ev.payload.text, ev.payload.item, ev.payload.error ?? null);
    }),
    await listen<{ reason: string }>("item-copy-skipped", (ev) => onSkipped(trRust(ev.payload.reason))),
    await listen("prefs-changed", () => { void api.getState().then((s) => (state.value = s)); }),
  );
  const last = await api.getLastItem().catch(() => null);
  if (last) setItem(last.text, last.item, last.error);
});
onUnmounted(() => {
  ro.disconnect();
  window.clearTimeout(fitTimer);
  window.clearTimeout(msgTimer);
  window.removeEventListener("keydown", onKey);
  unlisten.forEach((u) => u());
});
</script>

<template>
  <div ref="root" class="shell" v-on="loan">
    <ItemHeader :item="item" :extra="free" :pinned="pinned" :menu="menu" @pin="togglePin" @close="close" />
    <div ref="body" class="content"><div ref="inner" class="secs">
      <div v-if="skipNotice" class="warnbox">{{ skipNotice }}</div>
      <div v-if="itemError"><div class="errbox">{{ itemError }}</div></div>
      <Empty v-if="!item" icon="tag" text="Rê chuột vào món đồ rồi bấm Alt+E">
        <button type="button" @click="paste">Dán món từ clipboard</button>
      </Empty>

      <template v-else-if="currency">
        <CurrencyQuote :item="item" :seq="itemSeq" @add="addToStash" />
        <div v-if="added" class="added" role="status">
          <span class="ok">Trong Kho: {{ added.total }} {{ added.name }}</span>
          <button v-if="added.total !== added.stack" type="button" title="Dùng khi bạn đếm lại cả chồng, không phải nhặt thêm" @click="setStash">Đặt = {{ added.stack }}</button>
        </div>
        <ItemTranslate :key="itemSeq" :item="item" :text="text" />
      </template>
      <template v-else>
        <WaystoneInfo v-if="isWaystone" :lines="waystoneLines" :text="text" />
        <UniquePrice v-if="isUnique && !price.result" :item="item" :seq="itemSeq" />
        <PriceCard v-if="price.result" :p="price" />
        <SearchBar v-if="price.result" v-model:editing="editing" again :p="price" />
        <StatLines v-if="price.result ? editing : !isWaystone" :p="price" :item="item" :mods="mods" />
        <PriceResults v-if="price.result" :p="price" :item="item" />
        <SearchBar v-else :p="price" />
        <ImpactLine v-if="gear && !item.unidentified" ref="impact" :key="itemSeq" :text="text" :seq="checkSeq" />
        <details v-if="isBase" :open="craftOpen" @toggle="craftOpen = ($event.target as HTMLDetailsElement).open">
          <summary>Craft món này</summary>
          <CraftBaseCard v-if="craftOpen" :item-class="item.itemClass" :text="text" :seq="checkSeq" />
        </details>
      </template>
      <div v-if="msg" class="dim" role="status">{{ msg }}</div>
    </div></div>
  </div>
</template>

<style scoped>
.content { padding: 0; background: var(--cut); }
/* Mỗi thành phần là một đoạn, ngăn bằng một đường kẻ; đoạn chưa có gì để hiện thì không chiếm chỗ. */
.secs > :deep(*) { padding: var(--s3) var(--s4); }
.secs > :deep(* + *) { border-top: 1px solid var(--border-faint); }
.secs > :deep(:empty) { display: none; }
.added { display: flex; align-items: center; gap: var(--s2) var(--s3); flex-wrap: wrap; }
</style>
