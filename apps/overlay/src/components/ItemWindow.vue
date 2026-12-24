<script setup lang="ts">
import { trRust } from "../i18n";
import { computed, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";
import { api, isCurrency, type AppState, type ModLine, type ParsedItem, type UniqueInfo } from "../api";
import { pageZoom, wantHeight } from "../fitHeight";
import { applyPrefs, watchPrefs } from "../theme";
import { loadCurrencyIcons } from "../currencyIcons";
import Empty from "./ui/Empty.vue";
import IconBtn from "./ui/IconBtn.vue";
import ItemHeader from "./item/ItemHeader.vue";
import PriceFilters from "./item/PriceFilters.vue";
import PriceResults from "./item/PriceResults.vue";
import BuildImpact from "./item/BuildImpact.vue";
import CraftBaseCard from "./item/CraftBaseCard.vue";
import CurrencyQuote from "./item/CurrencyQuote.vue";
import UniquePrice from "./item/UniquePrice.vue";
import WaystoneInfo from "./item/WaystoneInfo.vue";
import ItemTranslate from "./item/ItemTranslate.vue";
import { loadSheet } from "../statsStore";
import { usePrice } from "./item/usePrice";

void loadCurrencyIcons();

const state = ref<AppState | null>(null);
/** "translate" (phím Dịch món): chỉ hiện bản dịch, không nạp giá, không gọi pob2. */
type Mode = "price" | "translate";
const mode = ref<Mode>("price");
const text = ref("");
const item = ref<ParsedItem | null>(null);
const itemError = ref<string | null>(null);
const skipNotice = ref<string | null>(null);
const pinned = ref(false);
const msg = ref<string | null>(null);
const wantWords = ref<string[]>([]);
const unique = ref<UniqueInfo | null>(null);
const stackEx = ref<number | null>(null);
/** Giá poe.ninja của món Unique; có kết quả chợ thì dùng kết quả chợ. */
const uniqueEx = ref<{ ex: number; listings: number } | null>(null);
/** Tăng mỗi món mới. */
const itemSeq = ref(0);
/** Tăng thêm cả khi đổi build: tính lại pob2. */
const checkSeq = ref(0);
const price = usePrice();
let unlisten: UnlistenFn[] = [];

const STOP = new Set([
  "maximum", "increased", "reduced", "more", "less", "adds", "with", "your", "that", "from", "per",
  "while", "when", "have", "gain", "also", "grants", "taken", "other", "enemies", "yours",
  "damage", "attack", "attacks", "skills", "level", "chance", "rate", "total",
]);
async function loadWantWords() {
  try {
    const words = new Set<string>();
    for (const c of await api.listCrafts()) {
      for (const s of [...(c.target?.want ?? []), ...(c.target?.flex ?? [])]) {
        for (const w of s.toLowerCase().match(/[a-z]{4,}/g) ?? []) if (!STOP.has(w)) words.add(w);
      }
    }
    wantWords.value = [...words];
  } catch {
    wantWords.value = [];
  }
}

const mods = computed<ModLine[]>(() => item.value?.mods ?? []);
const currency = computed(() => !!item.value && isCurrency(item.value));
const isWaystone = computed(() => (item.value?.itemClass ?? "").toLowerCase() === "waystones");
const waystoneLines = computed(() => {
  const it = item.value;
  if (!it) return [];
  if (it.mods?.length) return it.mods.flatMap((m) => m.text);
  return [...it.enchants, ...it.runes, ...it.implicits, ...it.explicits, ...it.crafted];
});

function setItem(t: string, it: ParsedItem | null, err: string | null, m: Mode = "price") {
  mode.value = m;
  text.value = t;
  item.value = it;
  itemError.value = err;
  skipNotice.value = null;
  msg.value = null;
  unique.value = null;
  stackEx.value = uniqueEx.value = null;
  itemSeq.value++;
  checkSeq.value++;
  price.reset(m === "price" && it && !isCurrency(it) ? t : "");
  if (m === "price") void loadWantWords();
}

function onSkipped(reason: string) {
  if (reason === "not-game") skipNotice.value = "Game không ở phía trước. Bấm vào game, rê chuột vào món rồi bấm lại.";
  else if (reason === "timeout") skipNotice.value = "Không copy được. Rê chuột đúng vào món đồ rồi bấm lại.";
  else skipNotice.value = `Bỏ qua copy: ${reason}`;
}

async function paste() {
  try {
    const c = await api.readClipboardOnce();
    setItem(c.text, c.item, c.error, mode.value);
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
const canCoe = computed(() => !!item.value && !currency.value && ["Normal", "Magic", "Rare"].includes(item.value.rarity ?? ""));
const openCoe = () => api.openCraftOfExile(text.value).catch((e) => { msg.value = String(e); });
async function addToStash() {
  try { await api.addItemText(text.value, ""); msg.value = "Đã thêm vào kho."; } catch (e) { msg.value = String(e); }
}
async function copyIt() {
  try { await api.copyText(text.value); msg.value = "Đã copy text."; } catch (e) { msg.value = String(e); }
}
const isUnique = computed(() => item.value?.rarity === "Unique");
const advicePrice = computed(() => {
  const r = price.changed ? null : price.result;
  if (r) return { cheapest: r.cheapest ?? null, median: r.median ?? null, total: r.total };
  const u = uniqueEx.value;
  const ex = u && { amount: u.ex, currency: "exalted" };
  return u && { cheapest: ex, median: ex, total: u.listings };
});

function onKey(e: KeyboardEvent) {
  const t = e.target as HTMLElement | null;
  // Enter = Tìm; trên nút và danh sách chọn thì giữ hành vi của chúng.
  if (e.key === "Enter") {
    if (mode.value === "price" && !e.repeat && !t?.closest("button, select, textarea, summary, [role=button]")) void price.search();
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

// ---- Cửa sổ cao vừa nội dung. Nở ngay, co chậm lại để không giật lúc đang tải. ----
const root = ref<HTMLElement | null>(null);
const body = ref<HTMLElement | null>(null);
const inner = ref<HTMLElement | null>(null);
let fitTimer = 0;
let lastH = 0;
function want() {
  const r = root.value, b = body.value, i = inner.value;
  return r && b && i ? wantHeight({
    shell: r.offsetHeight, body: b.offsetHeight, content: i.scrollHeight, pad: 24, zoom: pageZoom(),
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
      void loadWantWords();
      void loadSheet();
      checkSeq.value++; // kết quả pob2 đang hiện là của build cũ
    }),
    await watchPrefs(),
    await getCurrentWebviewWindow().listen<{ text: string; item: ParsedItem | null; error?: string | null; mode?: Mode }>("item-copied", (ev) => {
      setItem(ev.payload.text, ev.payload.item, ev.payload.error ?? null, ev.payload.mode);
    }),
    await listen<{ reason: string; mode?: Mode }>("item-copy-skipped", (ev) => {
      if (!item.value) mode.value = ev.payload.mode ?? "price";
      onSkipped(trRust(ev.payload.reason));
    }),
    await listen("prefs-changed", () => { void api.getState().then((s) => (state.value = s)); }),
    await getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (!focused && !pinned.value && state.value?.config.closeItemOnBlur) void close();
    }),
  );
  const last = await api.getLastItem().catch(() => null);
  if (last) setItem(last.text, last.item, last.error);
});
onUnmounted(() => {
  ro.disconnect();
  window.clearTimeout(fitTimer);
  window.removeEventListener("keydown", onKey);
  unlisten.forEach((u) => u());
});
</script>

<template>
  <div ref="root" class="shell">
    <ItemHeader :item="item" :unique="unique" :pinned="pinned" :title="mode === 'translate' ? 'Dịch món' : 'Kiểm giá'" @pin="togglePin" @close="close" />

    <div ref="body" class="content"><div ref="inner">
      <div v-if="skipNotice" class="warnbox">{{ skipNotice }}</div>
      <div v-if="itemError" class="errbox">{{ itemError }}</div>
      <Empty v-if="!item" icon="tag" :text="mode === 'translate' ? 'Rê chuột vào món đồ rồi bấm phím Dịch món' : 'Rê chuột vào món đồ rồi bấm Alt+E'">
        <button type="button" @click="paste">Dán món từ clipboard</button>
      </Empty>

      <ItemTranslate v-if="item && mode === 'translate'" :key="itemSeq" :item="item" :text="text" @price="setItem(text, item, null)" />
      <template v-else-if="item">
        <WaystoneInfo v-if="isWaystone" :lines="waystoneLines" :text="text" />
        <CurrencyQuote v-if="currency" :item="item" :seq="itemSeq" @value="stackEx = $event" @add="addToStash" />
        <CraftBaseCard v-if="isBase" :item-class="item.itemClass" :text="text" :seq="checkSeq" />
        <UniquePrice v-if="isUnique" :item="item" :seq="itemSeq" @value="uniqueEx = $event" />
        <BuildImpact :key="itemSeq" :text="text" :item="item" :seq="checkSeq" :price="advicePrice" :stack-ex="stackEx" :craft="isBase" @unique="unique = $event" />
        <template v-if="!currency">
          <PriceFilters :p="price" :mods="mods" :want-words="wantWords" />
          <PriceResults :p="price" :label="item.name ?? item.baseType ?? item.itemClass" />
          <div v-if="!item.advanced" class="dim tip">Bật Copy nâng cao ở Cài đặt → Game để thấy P/S.</div>
        </template>
      </template>
    </div></div>

    <div class="foot">
      <IconBtn icon="chest" tip="Thêm vào kho" :disabled="!text" @click="addToStash" />
      <IconBtn icon="copy" tip="Copy text" :disabled="!text" @click="copyIt" />
      <IconBtn icon="sword" tip="Mở Build trong cửa sổ chính" @click="api.showMainTab('build:stats')" />
      <IconBtn v-if="canCoe" icon="hammer" tip="Mở trên Craft of Exile (trình duyệt)" @click="openCoe" />
      <span v-if="msg" class="dim fmsg" role="status">{{ msg }}</span>
    </div>
  </div>
</template>

<style scoped>
.tip { font-size: var(--fs-s); margin-top: var(--s2); }
.foot { display: flex; gap: 6px; align-items: center; padding: 5px 8px; border-top: 1px solid var(--border-soft); }
.fmsg { font-size: var(--fs-s); margin-left: auto; }
</style>
