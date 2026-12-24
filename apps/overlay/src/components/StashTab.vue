<script setup lang="ts">
import { rarityColor } from "../rarity";
import Icon from "./icons/Icon.vue";
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, fmtEx, isCurrency, type ClipRead, type Incoming, type Inventory, type PriceView, type PriceViewItem } from "../api";
import Ago from "./ui/Ago.vue";
import IconBtn from "./ui/IconBtn.vue";
import Hint from "./ui/Hint.vue";
import Empty from "./ui/Empty.vue";
import { currencyGroup, currencyIcon, loadCurrencyIcons } from "../currencyIcons";
import StashGrid from "./stash/StashGrid.vue";
import StashLayout from "./stash/StashLayout.vue";
import stashLayouts from "../data/stash-layouts.json";
import type { GridCell } from "./stash/StashCell.vue";

const view = ref<"grid" | "table" | "tab">((() => {
  const v = localStorage.getItem("stash.view");
  return v === "table" || v === "tab" ? v : "grid";
})());
const TABS: [string, string][] = [
  ["currency1", "Currency"], ["essences", "Essences"], ["runes1", "Runes 1"], ["runes2", "Runes 2"],
  ["soulcores", "Soul Cores"], ["fragments", "Fragments"], ["breach", "Breach"], ["delirium", "Delirium"],
  ["ritual", "Ritual"], ["abyss", "Abyss"], ["idols", "Idols"], ["expedition", "Expedition"],
];
const layoutTab = ref(localStorage.getItem("stash.layoutTab") ?? "");
function setLayoutTab(t: string) {
  layoutTab.value = t;
  try { localStorage.setItem("stash.layoutTab", t); } catch { /* bỏ qua */ }
}
const bestTab = computed(() => {
  const own = new Set(cells.value.map((c) => c.name.toLowerCase()));
  let best = "currency1", n = -1;
  for (const [id] of TABS) {
    const k = stashLayouts.tabs[id as keyof typeof stashLayouts.tabs].cells.filter((c) => own.has(c.name.toLowerCase())).length;
    if (k > n) { n = k; best = id; }
  }
  return best;
});
const curTab = computed(() => (TABS.some(([id]) => id === layoutTab.value) ? layoutTab.value : bestTab.value));
function setView(v: "grid" | "table" | "tab") {
  view.value = v;
  try { localStorage.setItem("stash.view", v); } catch { /* bỏ qua */ }
}
const hot = ref<string | null>(null);
let hotTimer: number | undefined;
function selectCell(name: string) {
  hot.value = name;
  window.clearTimeout(hotTimer);
  hotTimer = window.setTimeout(() => (hot.value = null), 1800);
  if (view.value === "grid") setView("table");
  nextTick(() => document.getElementById(rowId(name))?.scrollIntoView({ block: "center", behavior: "smooth" }));
}
const rowId = (name: string) => "stash-row-" + name.replace(/[^A-Za-z0-9]+/g, "_");

interface ParsedCard { rarity: string; name: string; base: string }
function parseCard(text: string): ParsedCard {
  const lines = text.split(/\r?\n/).map((l) => l.trim()).filter((l) => l && !l.startsWith("---")).slice(0, 4);
  let rarity = "";
  const rest: string[] = [];
  for (const l of lines) {
    const m = l.match(/^Rarity:\s*(.+)$/i);
    if (m) rarity = m[1];
    else if (!/^Item Class:/i.test(l)) rest.push(l);
  }
  return { rarity, name: rest[0] ?? "?", base: rest[1] ?? "" };
}

const props = defineProps<{ incoming: Incoming | null; active?: boolean }>();
const emit = defineEmits<{ (e: "clip", r: ClipRead): void }>();

const inv = ref<Inventory>({ currency: [], items: [] });
const err = ref<string | null>(null);
const msg = ref<string | null>(null);
const dirty = ref(false);
const pending = ref<{ name: string; count: number } | null>(null);
let lastSeq = 0;

const prices = ref<PriceView | null>(null);
const priceBusy = ref(false);
const priceErr = ref<string | null>(null);

async function loadPrices() {
  try {
    prices.value = await api.getStashPrices();
  } catch {
    // chưa có kho/giá: bỏ qua, bảng hiện "—"
  }
}
async function refreshPrices() {
  priceBusy.value = true;
  priceErr.value = null;
  try {
    prices.value = await api.refreshStashPrices();
  } catch (e) {
    priceErr.value = String(e);
  } finally {
    priceBusy.value = false;
  }
}
const byName = computed(() => {
  const m = new Map<string, PriceViewItem>();
  for (const it of prices.value?.items ?? []) m.set(it.name, it);
  return m;
});
const cells = computed<GridCell[]>(() => {
  const out: GridCell[] = [];
  const seen = new Set<string>();
  for (const it of prices.value?.items ?? []) {
    seen.add(it.name);
    out.push({
      name: it.name, count: it.count, icon: it.image ?? currencyIcon(it.name), id: it.id,
      group: currencyGroup(it.name), unitExalted: it.unitExalted, totalExalted: it.totalExalted,
    });
  }
  for (const c of inv.value.currency) {
    if (!c.name || seen.has(c.name) || !(c.count > 0)) continue;
    out.push({
      name: c.name, count: c.count, icon: currencyIcon(c.name), id: null,
      group: currencyGroup(c.name), unitExalted: null, totalExalted: null,
    });
  }
  return out.sort((a, b) => {
    const pa = a.totalExalted != null, pb = b.totalExalted != null;
    if (pa !== pb) return pa ? -1 : 1;
    if (pa && pb) return (b.totalExalted ?? 0) - (a.totalExalted ?? 0);
    return b.count - a.count;
  });
});
const totalEx = computed(() => prices.value?.totalExalted ?? 0);
const divineEx = computed(() => prices.value?.divineExalted ?? null);
const rateUsed = computed(() => divineEx.value ?? 0);
const totalDiv = computed(() => (rateUsed.value > 0 ? totalEx.value / rateUsed.value : null));
const headVal = computed(() =>
  totalDiv.value != null && totalDiv.value >= 1 ? `${fmtEx(totalDiv.value)} Divine` : `${fmtEx(totalEx.value)} Exalted`);
const headSub = computed(() =>
  totalDiv.value != null && totalDiv.value >= 1 ? `${fmtEx(totalEx.value)} Exalted`
    : totalDiv.value != null ? `${fmtEx(totalDiv.value)} Divine` : null);
const hasNinja = computed(() => (prices.value?.items ?? []).some((i) => i.source === "ninja"));
const hasTrade = computed(() => (prices.value?.items ?? []).some((i) => i.source === "trade"));
/** Mốc hiển thị: lần lấy poe.ninja nếu có, không thì lần cập nhật cuối. */
const priceAt = computed(() => prices.value?.ninjaAt ?? prices.value?.updatedAt ?? null);
const hintText = computed(() => {
  const p = prices.value;
  const parts: string[] = [];
  parts.push(p?.updatedAt ? `Giá: ${hasNinja.value ? "poe.ninja" : "chợ đổi GGG"} · ${p.league}` : 'Chưa có giá — bấm "Cập nhật giá"');
  if (divineEx.value != null) parts.push(`1 Divine ≈ ${fmtEx(divineEx.value)} Ex`);
  else if (totalDiv.value != null) parts.push("tỉ giá nhập tay");
  parts.push("poe.ninja: trung bình theo giao dịch trên Currency Exchange, trễ khoảng 1 giờ.");
  if (hasTrade.value || !hasNinja.value)
    parts.push("Món poe.ninja không có (chấm xám): giá chào bán thấp nhất trên chợ đổi GGG, đã bỏ tin mồi — currency rẻ thường bị tính cao hơn thực tế.");
  parts.push(`Kho: ${inv.value.league ?? "chưa rõ league"}${inv.value.updatedAt ? " · sửa " + short(inv.value.updatedAt) : ""}`);
  return parts.join("\n");
});
/** Mũi tên xu hướng 7 ngày khi đổi > 10%. */
function trend(it: PriceViewItem | undefined): { up: boolean; tip: string } | null {
  const c = it?.change7;
  if (c == null || !Number.isFinite(c) || Math.abs(c) <= 10) return null;
  return { up: c > 0, tip: `7 ngày: ${c > 0 ? "+" : ""}${Math.round(c)}%` };
}
/** Giá + xu hướng của từng dòng kho, tính 1 lần cho mỗi dòng (template khỏi gọi lại nhiều lần). */
const rows = computed(() => inv.value.currency.map((c) => {
  const p = byName.value.get(c.name);
  return { p, trend: trend(p) };
}));
function srcTip(it: PriceViewItem | undefined): string {
  if (!it?.source) return "Đơn giá, quy ra Exalted";
  return it.source === "ninja" ? "poe.ninja" : "Chợ đổi GGG (poe.ninja không có)";
}

// Tự lưu: 500 ms sau lần sửa cuối, và ngay khi rời tab. Các lần ghi xếp hàng nối tiếp.
let version = 0;
let saveTimer: number | undefined;
let saving: Promise<void> = Promise.resolve();
function touch() {
  dirty.value = true;
  version++;
  window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(() => void flush(), 500);
}
function flush(): Promise<void> {
  window.clearTimeout(saveTimer);
  saving = saving.then(async () => {
    if (!dirty.value) return;
    const v = version;
    // ô số bị xoá trắng cho ra "" → backend cần số nguyên
    const currency = inv.value.currency.map((c) => ({ ...c, count: Math.max(0, Math.floor(Number(c.count) || 0)) }));
    try {
      await api.saveInventory({ ...inv.value, currency });
      if (v === version) dirty.value = false;
      void loadPrices();
    } catch (e) {
      err.value = String(e);
    }
  });
  return saving;
}

async function load() {
  await flush();
  if (!dirty.value) {
    const v = version;
    try {
      const fresh = await api.getInventory();
      if (v === version) inv.value = fresh;
    } catch (e) {
      err.value = String(e);
    }
  }
  await loadPrices();
}

onMounted(async () => {
  void loadCurrencyIcons();
  try {
  } catch {
    // giữ 0
  }
  await load();
});
watch(() => props.active, (v) => { void (v ? load() : flush()); });

// Đổi build = đổi file kho: bỏ hoàn tác của kho cũ rồi nạp lại.
let unlistenBuild: UnlistenFn | null = null;
let unlistenInv: UnlistenFn | null = null;
let unlistenRates: UnlistenFn | null = null;
let dead = false;
onMounted(async () => {
  const u = await listen("build-changed", () => {
    removed.value = [];
    lastAdd.value = null;
    void load();
  });
  if (dead) u();
  else unlistenBuild = u;
  // Tỉ giá vừa tự cập nhật: tính lại tổng giá trị kho.
  const r = await listen("rates-changed", () => void loadPrices());
  if (dead) r();
  else unlistenRates = r;
  // Kho bị sửa từ nơi khác (nút "Thêm vào kho" ở Kiểm giá): nạp lại.
  const i = await listen("inventory-changed", () => { void load(); });
  if (dead) i();
  else unlistenInv = i;
});
onUnmounted(() => {
  dead = true;
  unlistenBuild?.();
  unlistenInv?.();
  unlistenRates?.();
  void flush();
});

watch(
  () => props.incoming,
  (inc) => {
    if (!inc || inc.target !== "stash" || inc.seq === lastSeq) return;
    lastSeq = inc.seq;
    err.value = null;
    msg.value = null;
    if (inc.item && isCurrency(inc.item)) {
      // Cộng ngay (không cần bấm duyệt); panel sau đó cho đổi thành "Đặt =" hoặc hoàn tác.
      pending.value = {
        name: inc.item.baseType ?? inc.item.name ?? "?",
        count: inc.item.stackSize?.[0] ?? 1,
      };
      void apply("add");
    } else {
      pending.value = null;
      err.value = inc.error ?? "Không nhận ra currency trong text đã copy.";
    }
  },
  { immediate: true },
);

/** Lần cộng gần nhất: để đổi thành "Đặt =" hoặc hoàn tác (đặt lại số cũ). */
const lastAdd = ref<{ name: string; count: number; before: number } | null>(null);

async function apply(mode: "set" | "add") {
  if (!pending.value) return;
  err.value = null;
  const { name, count } = pending.value;
  await flush();
  if (dirty.value) return; // lưu lỗi: không ghi đè phần đang sửa
  try {
    // Hỏi file: trang có thể vừa mở, chưa nạp xong kho.
    const before = (await api.getInventory()).currency.find((c) => c.name === name)?.count ?? 0;
    const next = await api.applyCurrency(name, count, mode);
    version++; // lượt nạp đang chạy dở là bản cũ
    inv.value = next;
    msg.value = null;
    lastAdd.value = mode === "add" ? { name, count, before } : null;
    if (mode === "set") msg.value = `Đã đặt ${name} = ${count}.`;
    pending.value = null;
    await loadPrices();
  } catch (e) {
    err.value = String(e);
  }
}

async function fixLast(to: "set" | "undo") {
  const l = lastAdd.value;
  if (!l) return;
  err.value = null;
  await flush();
  if (dirty.value) return;
  try {
    inv.value = await api.applyCurrency(l.name, to === "set" ? l.count : l.before, "set");
    msg.value = to === "set" ? `Đã đặt ${l.name} = ${l.count}.` : `Đã hoàn tác ${l.name} (= ${l.before}).`;
    lastAdd.value = null;
    await loadPrices();
  } catch (e) {
    err.value = String(e);
  }
}

// Ctrl+V khi đang ở trang Kho (không gõ trong ô nhập) = dán món đồ/currency từ clipboard, đọc 1 lần.
function onKey(e: KeyboardEvent) {
  if (!props.active || !e.ctrlKey || e.shiftKey || e.altKey || e.key.toLowerCase() !== "v") return;
  const t = e.target as HTMLElement | null;
  if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable)) return;
  e.preventDefault();
  void pasteItem();
}
onMounted(() => window.addEventListener("keydown", onKey));
onUnmounted(() => window.removeEventListener("keydown", onKey));

function addRow() {
  setView("table"); // dòng trống chỉ thấy và sửa được ở dạng bảng
  inv.value.currency.push({ name: "", count: 0, source: "manual", readAt: new Date().toISOString() });
  touch();
}
/** Các dòng/món vừa xoá, hoàn tác theo thứ tự ngược. */
const removed = ref<{ label: string; restore: () => void }[]>([]);
function removeRow(i: number) {
  const [c] = inv.value.currency.splice(i, 1);
  removed.value.push({ label: c.name || "dòng trống", restore: () => inv.value.currency.splice(i, 0, c) });
  touch();
}
function undoRemove() {
  removed.value.pop()?.restore();
  touch();
}
async function save() {
  err.value = null;
  msg.value = null;
  await flush();
  if (!dirty.value) msg.value = "Đã lưu kho.";
}

async function pasteItem() {
  err.value = null;
  msg.value = null;
  try {
    const r = await api.readClipboardOnce();
    if (r.item && isCurrency(r.item)) {
      emit("clip", r);
      return;
    }
    if (!r.item) {
      err.value = r.error ?? "Clipboard không có món đồ hợp lệ.";
      return;
    }
    await flush();
    if (dirty.value) return;
    inv.value = await api.addItemText(r.text, "");
    msg.value = "Đã thêm món đồ.";
  } catch (e) {
    err.value = String(e);
  }
}

function removeItem(i: number) {
  const [it] = inv.value.items.splice(i, 1);
  removed.value.push({ label: parseCard(it.text).name, restore: () => inv.value.items.splice(i, 0, it) });
  touch();
}
function short(s: string | null | undefined): string {
  return s ? s.replace("T", " ").slice(0, 16) : "";
}
</script>

<template>
  <div>
    <div v-if="lastAdd" class="panel">
      Đã cộng <b class="cur-name">{{ lastAdd.name }} +{{ lastAdd.count }}</b> (= {{ lastAdd.before + lastAdd.count }})
      <button @click="fixLast('set')">Đặt = {{ lastAdd.count }}</button>
      <button @click="fixLast('undo')">Hoàn tác</button>
    </div>
    <div v-if="removed.length" class="panel">
      Đã xoá <b>{{ removed[removed.length - 1].label }}</b>
      <button @click="undoRemove">Hoàn tác</button>
    </div>
    <div v-if="err" class="error">{{ err }}</div>
    <div v-if="msg" class="ok">{{ msg }}</div>

    <div class="tot">
      <span class="dim">Tổng kho</span> <b class="sum">{{ headVal }}</b> <span v-if="headSub" class="dim">≈ {{ headSub }}</span>
      <span class="src dim">
        <span v-if="priceAt" class="small">{{ hasNinja ? "poe.ninja · " : "" }}<Ago :at="priceAt" /></span>
        <IconBtn icon="refresh" :tip="priceBusy ? 'Đang lấy giá…' : 'Cập nhật giá'" :disabled="priceBusy" @click="refreshPrices" />
        <Hint :text="hintText" />
      </span>
    </div>
    <div v-if="priceErr" class="errbox">{{ priceErr }}</div>
    <div v-if="prices?.note" class="dim">{{ prices.note }}</div>
    <div class="seg">
      <button :class="{ on: view === 'grid' }" @click="setView('grid')">Lưới</button>
      <button :class="{ on: view === 'table' }" @click="setView('table')">Bảng</button>
      <button :class="{ on: view === 'tab' }" title="Bố cục như tab kho trong game" @click="setView('tab')">Tab</button>
    </div>
    <template v-if="view === 'tab'">
      <select class="tabsel" :value="curTab" @change="setLayoutTab(($event.target as HTMLSelectElement).value)">
        <option v-for="[id, label] in TABS" :key="id" :value="id">{{ label }}</option>
      </select>
      <StashLayout :tab="curTab" :cells="cells" :hot="hot" @select="selectCell" />
      <div v-if="!inv.currency.length" class="dim hintline">Ctrl+C chồng currency trong game để thêm</div>
    </template>
    <StashGrid v-if="view === 'grid' && cells.length" :cells="cells" :hot="hot" @select="selectCell" />
    <table v-if="view === 'table' && inv.currency.length">
      <tr>
        <th>Currency</th><th>SL</th><th title="Đơn giá, quy ra Exalted">Giá</th><th title="Tổng, quy ra Exalted">Tổng</th><th></th>
      </tr>
      <tr
        v-for="(c, i) in inv.currency"
        :key="i"
        :id="rowId(c.name)"
        :class="{ hotrow: hot === c.name }"
        :title="`${c.source} · ${short(c.readAt)}`"
      >
        <td class="cname">
          <img v-if="rows[i]?.p?.image" :src="rows[i].p!.image!" width="20" height="20" loading="lazy" alt="" />
          <input v-model="c.name" type="text" class="cur-name" @input="touch" />
        </td>
        <td class="num"><input v-model.number="c.count" class="cnt-in" type="number" min="0" @input="touch" /></td>
        <td class="num dim" :title="srcTip(rows[i]?.p)">
          <span v-if="rows[i]?.p?.source === 'trade'" class="ggg-dot" />{{ fmtEx(rows[i]?.p?.unitExalted) }}
          <span v-if="rows[i]?.trend" :class="['trend', rows[i].trend!.up ? 'up' : 'down']" :title="rows[i].trend!.tip"><Icon :name="rows[i].trend!.up ? 'chevron-up' : 'chevron-down'" :size="12" /></span>
        </td>
        <td class="num">{{ fmtEx(rows[i]?.p?.totalExalted) }}</td>
        <td><IconBtn icon="trash" tip="Xoá dòng" @click="removeRow(i)" /></td>
      </tr>
    </table>
    <Empty v-else-if="!inv.currency.length && view !== 'tab'" icon="chest" text="Kho trống" />
    <div v-if="prices?.unknown.length" class="dim">Không có trên chợ đổi: {{ prices.unknown.join(", ") }}</div>
    <div class="row">
      <IconBtn icon="plus" tip="Thêm dòng" @click="addRow" />
      <IconBtn icon="save" :tip="dirty ? 'Lưu' : 'Chưa có gì để lưu'" :disabled="!dirty" @click="save" />
      <IconBtn icon="refresh" tip="Tải lại từ file" @click="load" />
    </div>

    <h3>Món đồ</h3>
    <div class="row">
      <button class="primary" @click="pasteItem">Dán món đồ từ clipboard</button>
      <Hint text="Hoặc bấm Ctrl+V khi đang ở trang Kho. Currency được cộng ngay vào kho." />
    </div>
    <Empty v-if="!inv.items.length" icon="sword" text="Chưa có món đồ" />
    <div v-for="(it, i) in inv.items" :key="i" class="card itemcard tcard">
      <div class="icname" :style="{ color: rarityColor(parseCard(it.text).rarity) ?? undefined }">
        {{ parseCard(it.text).name }}
        <span v-if="parseCard(it.text).rarity" class="dim rar">{{ parseCard(it.text).rarity }}</span>
      </div>
      <div v-if="parseCard(it.text).base" class="dim">{{ parseCard(it.text).base }}</div>
      <div class="row">
        <input v-model="it.note" type="text" placeholder="ghi chú" @input="touch" />
        <IconBtn icon="trash" tip="Xoá" @click="removeItem(i)" />
      </div>
      <div class="dim">{{ it.source }} · {{ short(it.readAt) }}</div>
    </div>
  </div>
</template>

<style scoped>
.tot { display: flex; align-items: center; flex-wrap: wrap; gap: 0 var(--s2); }
.sum { font-size: var(--fs-l); }
.src { display: inline-flex; align-items: center; gap: var(--s1); margin-left: auto; }
.src .small { font-size: var(--fs-s); }
.hintline { font-size: var(--fs-s); margin: 6px 0; }
.tabsel { display: block; margin: 2px 0 6px; }
.seg { display: inline-flex; margin: 4px 0 8px; background: #1c1b19; border: 1px solid var(--border-soft); border-radius: 8px; padding: 2px; gap: 2px; }
.seg button { background: transparent; border: 0; border-radius: 6px; color: var(--dim); padding: 3px 12px; }
.seg button:hover { background: var(--hover); }
.seg button.on { background: var(--active); color: var(--text); }
.tcard { background: #1c1b19; border-radius: 10px; }
.tcard:hover { background: #1c1b19; }
.hotrow { outline: 1px solid var(--r-currency); background: rgba(200, 170, 110, 0.15); }
.icname {
  font-family: var(--font-game); font-weight: bold; overflow-wrap: anywhere;
  display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden;
}
table { width: 100%; border-collapse: collapse; }
th { font-size: var(--fs-s); font-weight: normal; color: var(--dim); text-align: left; padding: 2px 4px; }
td { padding: 2px 4px; }
.cname { display: flex; align-items: center; gap: 4px; }
.cname input { flex: 1; min-width: 0; }
.cnt-in { width: 58px; }
.rar { font-size: var(--fs-s); font-weight: normal; margin-left: 6px; }
.ggg-dot { display: inline-block; width: 6px; height: 6px; border-radius: 50%; background: var(--dim); margin-right: 4px; vertical-align: middle; }
.trend { font-size: var(--fs-s); margin-left: 3px; }
.trend.up { color: var(--ok); }
.trend.down { color: var(--warn); }
</style>
