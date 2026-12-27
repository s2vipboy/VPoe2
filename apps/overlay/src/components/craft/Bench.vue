<script setup lang="ts">
// Bàn craft (spec 39 K1–K3, K6): trái là món, các bước và tổng tiền; phải là cách craft. Chỉ là mô phỏng, không gửi gì vào game.
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api, fmtEx, type BenchLook, type BenchOut, type ParsedItem } from "../../api";
import { character } from "../../characterStore";
import { currencyIcon } from "../../currencyIcons";
import { ask, blank, blocked, fromParsed, plan, removable, stuck, supported, toText, total, upgraded, type BItem, type BStep, type Method } from "../../craft/bench";
import { readSaved, writeSaved, type SavedCraft } from "../../craft/saved";
import { refreshing, refreshPrices } from "../../ratesStore";
import ImpactLine from "../item/ImpactLine.vue";
import Empty from "../ui/Empty.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import Notice from "../ui/Notice.vue";
import BasePick from "./BasePick.vue";
import BenchItem from "./BenchItem.vue";
import InstillPane from "./InstillPane.vue";
import MethodList from "./MethodList.vue";
import RunePane from "./RunePane.vue";
import StepPane from "./StepPane.vue";

const props = defineProps<{ active: boolean }>();

const item = ref<BItem | null>(null);
const steps = ref<BStep[]>([]);
/** Món trước mỗi bước: để lùi. */
const past = ref<BItem[]>([]);
const err = ref<string | null>(null);
const busy = ref(false);
const prices = ref<Record<string, number>>({});
const method = ref<Method | null>(null);
const omens = ref<string[]>([]);
const gone = ref<number[]>([]);
/** Món đang dở một bước nhiều mod (Alchemy, Greater Exaltation). */
const mid = shallowRef<BItem | null>(null);
const got = ref<string[]>([]);
const look = shallowRef<BenchLook | null>(null);
const lookErr = ref<string | null>(null);

const loadPrices = () => { api.craftPrices().then((p) => (prices.value = p), () => {}); };
let unlisten: (() => void) | undefined;
onMounted(() => { loadPrices(); void listen("rates-changed", loadPrices).then((u) => (unlisten = u)); });
onUnmounted(() => unlisten?.());

// ---- mở món ----
function start(it: BItem, old?: { steps: BStep[]; past: BItem[] }) {
  item.value = it;
  steps.value = old?.steps ?? [];
  past.value = old?.past ?? [];
  back();
  saving.value = false;
  saveName.value = "";
}
async function openText(text: string, parsed: ParsedItem | null) {
  err.value = null;
  if (!parsed) { err.value = "Clipboard không có món đồ hợp lệ."; return; }
  if (parsed.rarity === "Unique" || !["Normal", "Magic", "Rare"].includes(parsed.rarity ?? "")) { err.value = "Chỉ craft được món Normal, Magic hoặc Rare."; return; }
  if (parsed.unidentified) { err.value = "Món chưa nhận dạng. Nhận dạng trong game rồi copy lại."; return; }
  if (!supported(parsed.itemClass)) { err.value = `Chưa hỗ trợ loại đồ "${parsed.itemClass}".`; return; }
  busy.value = true;
  try {
    start(fromParsed(parsed, await api.craftRead(text)));
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = false;
  }
}
async function fromHeld() {
  try {
    const r = await api.readClipboardOnce();
    await openText(r.text, r.item);
  } catch (e) {
    err.value = String(e);
  }
}
defineExpose({ openText, load: (s: SavedCraft) => start(s.item, { steps: s.steps, past: s.past }), fromHeld });

// ---- một bước ----
function back() {
  method.value = null;
  clearPick();
}
function clearPick() {
  gone.value = [];
  got.value = [];
  mid.value = null;
  look.value = null;
  lookErr.value = null;
}
function pick(m: Method, omen?: string) {
  clearPick();
  omens.value = omen ? [omen] : [];
  method.value = m;
}
const need = computed(() => (item.value && method.value ? plan(item.value, method.value, omens.value) : { drop: 0, add: 0 }));
const dropLeft = computed(() => need.value.drop - gone.value.length);
const addLeft = computed(() => need.value.add - got.value.length);
const forced = computed(() => (method.value?.kind === "perfect" ? method.value.prefix : undefined));
const stop = computed(() => (item.value && method.value && !got.value.length ? stuck(item.value, method.value, omens.value) : null));
const can = computed(() => (item.value && method.value && need.value.drop && !got.value.length ? removable(item.value, method.value, omens.value, forced.value) : null));
/** Món sau khi trừ mod đã chọn bỏ, chưa thêm mod mới. */
const rest = computed<BItem | null>(() => {
  const it = item.value, m = method.value;
  if (!it || !m) return null;
  if (mid.value) return mid.value;
  const cut = m.kind === "fracture" ? it.mods : it.mods.filter((_, i) => !gone.value.includes(i));
  const now = { ...it, mods: cut };
  return m.kind === "alchemy" ? upgraded(now, m) : now;
});
const shown = computed(() => (item.value && mid.value ? mid.value : item.value));

// Hỏi pob2 mỗi khi món dở, omen hoặc mod bỏ đổi; nhớ câu trả lời.
const cache = new Map<string, BenchLook>();
let seq = 0;
watch([method, omens, rest, dropLeft], async () => {
  const my = ++seq;
  lookErr.value = null;
  const m = method.value, it = rest.value;
  if (!m || !it || stop.value || addLeft.value <= 0) { look.value = m && addLeft.value <= 0 ? look.value : null; return; }
  const src = m.kind === "perfect" ? item.value! : it;
  const q = ask(src, m, omens.value, dropLeft.value <= 0);
  const key = JSON.stringify([toText(q.item), q.lever, q.omens]);
  const hit = cache.get(key);
  look.value = hit ?? null;
  if (hit) return;
  try {
    const r = await api.craftLook(toText(q.item), q.item.base, q.item.ilvl, q.lever, q.omens);
    cache.set(key, r);
    if (my === seq) look.value = r;
  } catch (e) {
    if (my === seq) lookErr.value = String(e);
  }
});
const chance = computed(() => {
  const c = can.value ? [...new Set(can.value.values())] : [];
  return c.length === 1 && c[0] < 1 ? c[0] : null;
});
function togglePick(i: number) {
  if (gone.value.includes(i)) gone.value = gone.value.filter((x) => x !== i);
  else gone.value = [...gone.value, i].slice(-need.value.drop);
}
const setOmens = (v: string[]) => { clearPick(); omens.value = v; };

function add(o: BenchOut, tier: number) {
  const t = o.tiers.find((x) => x.tier === tier), it = rest.value, m = method.value;
  if (!t || !it || !m) return;
  const up = m.kind === "alchemy" ? it : upgraded(it, m);
  const mods = [...up.mods, { text: t.text, prefix: o.prefix, family: o.family, tier: t.tier, level: t.level, desecrated: m.kind === "bone", crafted: o.pool === "perfect_essence", fresh: true }];
  got.value = [...got.value, t.text];
  mid.value = { ...up, mods };
  if (got.value.length >= need.value.add) commit(mid.value);
}
const cost = (names: string[]) => {
  const xs = names.map((n) => prices.value[n]);
  return xs.every((x) => x != null) ? xs.reduce((a, b) => a + b, 0) : null;
};
/** Bước không cần chọn mod ra: Annulment, Fracturing, Divine, Vaal, Quality, socket. */
const ready = computed(() => !!method.value && !stop.value && need.value.add === 0 && dropLeft.value <= 0);
function commitPlain() {
  const it = item.value, m = method.value;
  if (!it || !m) return;
  const mods = it.mods;
  switch (m.kind) {
    case "remove": return commit({ ...it, mods: mods.filter((_, i) => !gone.value.includes(i)) });
    case "fracture": return commit({ ...it, mods: mods.map((x, i) => (gone.value.includes(i) ? { ...x, fractured: true } : x)) }, "khoá");
    case "vaal": return commit({ ...it, corrupted: true });
    case "quality": return commit({ ...it, quality: 20 }, undefined, null);
    case "socket": return commit({ ...it, sockets: it.sockets + 1 });
    default: return commit(it);
  }
}
function push(next: BItem, step: BStep, keepFresh = false) {
  past.value = [...past.value, item.value!];
  steps.value = [...steps.value, step];
  item.value = keepFresh ? next : { ...next, mods: next.mods.map((x) => ({ ...x, fresh: false })) };
  back();
}
function commit(next: BItem, note?: string, ex?: null) {
  const m = method.value!, before = item.value!;
  const old = m.kind === "alchemy" ? before.mods.map((x) => x.text) : gone.value.map((i) => before.mods[i].text);
  const news = got.value.length;
  push(
    { ...next, mods: next.mods.map((x, i) => ({ ...x, fresh: i >= next.mods.length - news && news > 0 })) },
    { id: m.id, omens: omens.value, lost: note ? [] : old, got: note ? old : got.value, ex: ex === null ? null : cost([m.id, ...omens.value]), note }, true,
  );
}
const instill = (name: string, ex: number | null) => push({ ...item.value!, enchants: [...item.value!.enchants.filter((e) => !/^Allocates /.test(e)), `Allocates ${name}`] }, { id: `Instill ${name}`, omens: [], lost: [], got: [], ex });
const socketed = (name: string, lines: string[], ex: number | null) => {
  const it = item.value!, runes = it.runes.length >= it.sockets ? it.runes.slice(1) : it.runes;
  push({ ...it, runes: [...runes, lines.join("\n")] }, { id: name, omens: [], lost: [], got: lines, ex });
};
function undo() {
  const p = past.value[past.value.length - 1];
  if (!p) return;
  item.value = p;
  past.value = past.value.slice(0, -1);
  steps.value = steps.value.slice(0, -1);
  back();
}
function restart() {
  if (past.value.length) start(past.value[0]);
}
const sum = computed(() => total(steps.value));

// Hai khung cao tới đáy cửa sổ; đầu trang có thể xuống hai hàng nên phải đo.
const box = ref<HTMLElement | null>(null);
const top = ref(100);
const fit = () => { if (box.value && box.value.offsetParent) top.value = box.value.offsetTop; };
const ro = new ResizeObserver(fit);
watch([box, () => props.active], () => { fit(); if (box.value) ro.observe(document.getElementById("page-actions")?.parentElement ?? box.value); }, { flush: "post" });
onUnmounted(() => ro.disconnect());

// ---- đo bằng pob2 khi dừng tay ----
const measure = ref<{ text: string; seq: number } | null>(null);
let timer = 0;
watch([item, () => props.active], () => {
  window.clearTimeout(timer);
  if (!item.value || !props.active) return;
  const text = toText(item.value);
  if (measure.value?.text === text) return;
  measure.value = null;
  if (steps.value.length) timer = window.setTimeout(() => (measure.value = { text, seq: Date.now() }), 1200);
}, { immediate: true });
onUnmounted(() => window.clearTimeout(timer));

// ---- lưu ----
const saving = ref(false);
const saveName = ref("");
function save() {
  const it = item.value;
  if (!it || !saveName.value.trim()) return;
  writeSaved([{ id: String(Date.now()), name: saveName.value.trim(), item: it, steps: steps.value, past: past.value, at: Date.now() }, ...readSaved()]);
  saving.value = false;
}
function askName() {
  saveName.value ||= [item.value?.name ?? item.value?.base, steps.value.length && `${steps.value.length} bước`].filter(Boolean).join(", ");
  saving.value = true;
}

// ---- Instill: passive của build và nhân vật ----
const goal = ref(new Set<number>());
const now = computed(() => new Set((character.value?.tree?.nodes ?? []) as number[]));
watch(() => method.value?.kind === "instill", async (on) => {
  if (!on || goal.value.size) return;
  const b = await api.loadBuild().catch(() => null);
  goal.value = new Set((b?.trees ?? []).reduce<number[]>((a, t) => (t.nodes.length > a.length ? t.nodes : a), []));
});
</script>

<template>
  <div>
    <Notice v-if="err" kind="error">{{ err }}</Notice>
    <div v-if="!item" class="pane none">
      <Empty icon="hammer" text="Craft thử từng bước trên một bản sao của món. App không làm gì trong game.">
        <button type="button" class="primary" :disabled="busy" title="Ctrl+C món trong game trước" @click="fromHeld">{{ busy ? "Đang đọc…" : "Lấy món vừa copy" }}</button>
      </Empty>
      <div class="dim">Hoặc bắt đầu từ base trắng</div>
      <BasePick @pick="(c, b, l) => start(blank(c, b, l))" />
    </div>
    <div v-else ref="box" class="cr" :style="{ '--top': `${top}px` }">
      <section class="pane l">
        <BenchItem class="it" :item="shown!" :can="mid ? null : can" :gone="mid ? [] : gone" :word="method?.kind === 'fracture' ? 'Sẽ khoá' : 'Sẽ mất'" @pick="togglePick" />
        <div class="ft">
          <div class="h"><h2>Các bước</h2><span>Tổng <b class="pr">{{ fmtEx(sum.ex) }} Ex</b><span v-if="sum.missing" class="dim">, {{ sum.missing }} bước chưa có giá</span></span></div>
          <div v-if="item.mods.some((m) => m.tier == null)" class="draft">pob2 không nhận ra mod ghi "?", nên tỉ lệ có thể lệch.</div>
          <div v-if="!steps.length" class="dim">Chọn một cách craft bên phải.</div>
          <ol v-else>
            <li v-for="(s, i) in steps" :key="i" :title="[...s.omens, ...s.lost.map((x) => `− ${x}`), ...s.got.map((x) => `+ ${x}`)].join('\n')">
              <span class="dim">{{ i + 1 }}</span><ItemIcon :src="currencyIcon(s.id)" :size="20" />
              <span class="nm">{{ s.id }}<span v-if="s.omens.length" class="dim"> + {{ s.omens.map((o) => o.replace(/^Omen of (the )?/, "")).join(", ") }}</span></span>
              <span class="pr">{{ s.ex == null ? "" : `${fmtEx(s.ex)} Ex` }}</span>
            </li>
          </ol>
          <ImpactLine v-if="measure" :text="measure.text" :seq="measure.seq" />
          <form v-if="saving" class="bt" @submit.prevent="save"><input v-model="saveName" type="text" aria-label="Tên craft" maxlength="60" /><button type="submit" :disabled="!saveName.trim()">Lưu</button><button type="button" @click="saving = false">Huỷ</button></form>
          <div v-else class="bt">
            <button type="button" :disabled="!steps.length" @click="undo">Lùi 1 bước</button>
            <button type="button" :disabled="!steps.length" @click="restart">Làm lại</button>
            <button type="button" class="r" @click="askName">Lưu</button>
          </div>
        </div>
      </section>
      <section class="pane r2"><div class="rs">
        <template v-if="!method">
          <MethodList :item="item" :prices="prices" @pick="pick" />
          <button type="button" class="lk" :disabled="!!refreshing" @click="refreshPrices">{{ refreshing ? "Đang lấy giá…" : "Lấy giá mới từ poe.ninja" }}</button>
        </template>
        <template v-else-if="method.kind === 'instill' || method.kind === 'rune'">
          <div class="h2"><button type="button" title="Chọn cách khác" @click="back">Quay lại</button><h2>{{ method.id }}</h2></div>
          <InstillPane v-if="method.kind === 'instill'" :prices="prices" :goal="goal" :now="now" @done="instill" />
          <RunePane v-else :item="item" :prices="prices" @done="socketed" />
        </template>
        <StepPane
          v-else :item="item" :method="method" :omens="omens" :prices="prices" :outcomes="look?.outcomes ?? null" :weights="look?.weights ?? null" :err="lookErr ?? blocked(item, method)"
          :drop-left="Math.max(0, dropLeft)" :add-left="Math.max(0, addLeft)" :chance="chance" :ready="ready" :stop="blocked(item, method) ? null : stop"
          @back="back" @omens="setOmens" @add="add" @commit="commitPlain"
        />
      </div></section>
    </div>
  </div>
</template>

<style scoped>
.none { display: flex; flex-direction: column; gap: var(--s3); }
/* Hai khung cao đúng cửa sổ, tự cuộn riêng: món, các bước và tổng tiền luôn thấy. */
.cr { display: grid; grid-template-columns: minmax(0, 11fr) minmax(0, 12fr); gap: var(--s3); height: max(440px, calc(100vh / var(--zoom, 1) - 24px - var(--top))); }
.l { display: flex; flex-direction: column; min-height: 0; }
.it { flex: 1; min-height: 0; overflow-y: auto; padding-bottom: var(--s3); mask-image: linear-gradient(#000 calc(100% - var(--s3)), transparent); }
.r2 { min-height: 0; display: flex; padding-bottom: 0; padding-right: var(--s2); }
.rs { flex: 1; min-width: 0; overflow-y: auto; padding: 0 var(--s2) var(--s4) 0; mask-image: linear-gradient(#000 calc(100% - var(--s4)), transparent); }
.ft { flex: none; max-height: 45%; display: flex; flex-direction: column; min-height: 0; border-top: 1px solid var(--rule); padding-top: var(--s2); }
.h, .h2, .bt { display: flex; align-items: center; gap: var(--s2); }
.h { justify-content: space-between; }
.h2 { margin-bottom: var(--s2); }
.pr { color: var(--gold); white-space: nowrap; }
ol { margin: var(--s1) 0; padding: 0; list-style: none; overflow-y: auto; min-height: 28px; }
li { display: grid; grid-template-columns: 16px 20px minmax(0, 1fr) auto; align-items: center; gap: var(--s2); min-height: 28px; }
.nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.bt { margin-top: var(--s2); }
.bt input { flex: 1; min-width: 0; }
.bt .r { margin-left: auto; }
.rs > .lk { margin-top: var(--s2); }
@container (max-width: 600px) {
  .cr { grid-template-columns: minmax(0, 1fr); height: auto; }
  .it, .rs { overflow: visible; }
  .ft { max-height: none; }
}
</style>
