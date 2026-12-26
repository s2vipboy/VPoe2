<script setup lang="ts">
// Tìm nhanh (spec 28 §7): gõ tên hoặc câu hỏi, đọc câu trả lời ngay trong danh sách. Dữ liệu trên máy, không gọi mạng.
import { computed, nextTick, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { api, type CurrencyQuote } from "../../api";
import { findArea } from "../../campaign";
import { rarityColor } from "../../rarity";
import { find, loadSearch, type Hit } from "../../search/index";
import type { Entry } from "../../search/match";
import { useSnapshot } from "../../snapshot";
import PanelShell from "../PanelShell.vue";
import Empty from "../ui/Empty.vue";
import Icon from "../icons/Icon.vue";

const entries = shallowRef<Entry<Hit>[] | null>(null);
const err = ref<string | null>(null);
const q = ref("");
const input = ref<HTMLInputElement | null>(null);
const list = ref<HTMLElement | null>(null);
const at = ref(0);
const open = ref<string | null>(null);

// ---- vừa xem ----
const KEY = "search.recent";
const recent = ref<string[]>(read());
function read(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(v) ? v.filter((x) => typeof x === "string") : [];
  } catch {
    return [];
  }
}
function remember(id: string) {
  recent.value = [id, ...recent.value.filter((x) => x !== id)].slice(0, 6);
  localStorage.setItem(KEY, JSON.stringify(recent.value));
}

const snapshot = useSnapshot();
const byId = computed(() => new Map((entries.value ?? []).map((e) => [e.item.id, e.item])));
const zone = computed(() => {
  const a = findArea(snapshot.value?.state)?.area;
  return a ? (byId.value.get(`zone:${a.id ?? a.name}`) ?? null) : null;
});
const typed = computed(() => q.value.trim() !== "");
const hits = computed<Hit[]>(() => {
  if (!entries.value) return [];
  if (typed.value) return find(entries.value, q.value);
  const last = recent.value.map((id) => byId.value.get(id)).filter((h): h is Hit => !!h && h.id !== zone.value?.id);
  return zone.value ? [zone.value, ...last] : last;
});
watch(q, () => { at.value = 0; open.value = null; });

// ---- chọn, mở ----
function toggle(i: number) {
  const h = hits.value[i];
  if (!h) return;
  at.value = i;
  err.value = null;
  if (open.value === h.id) { open.value = null; return; }
  open.value = h.id;
  // Lúc chưa gõ, danh sách chính là "vừa xem": không đảo thứ tự ngay dưới tay người dùng.
  if (typed.value) remember(h.id);
  void nextTick(() => row(i)?.scrollIntoView({ block: "start" }));
}
const row = (i: number) => list.value?.children[i] as HTMLElement | undefined;
function move(d: number) {
  if (!hits.value.length) return;
  at.value = (at.value + d + hits.value.length) % hits.value.length;
  void nextTick(() => row(at.value)?.scrollIntoView({ block: "nearest" }));
}
async function go(h: Hit | undefined) {
  if (!h?.target) return;
  try {
    if ("page" in h.target) await api.showMainTab(h.target.page);
    else await api.panelOpen(h.target.panel, h.target.view);
    await api.panelClose("search");
  } catch (e) {
    err.value = String(e);
  }
}
function onKey(e: KeyboardEvent) {
  if (e.key === "Escape") {
    if (open.value) open.value = null;
    else void api.panelClose("search");
  } else if (e.key === "ArrowDown") move(1);
  else if (e.key === "ArrowUp") move(-1);
  else if (e.key === "Enter" && e.target === input.value) {
    if (e.ctrlKey) void go(hits.value[at.value]);
    else toggle(at.value);
  } else return;
  e.preventDefault();
}

// ---- giá: chỉ hỏi khi bấm ----
const quote = ref<{ id: string; q?: CurrencyQuote; busy?: boolean; err?: string } | null>(null);
async function price(h: Hit) {
  quote.value = { id: h.id, busy: true };
  const done = await api.currencyQuote(h.price!).then((v) => ({ id: h.id, q: v }), (e) => ({ id: h.id, err: String(e) }));
  if (quote.value?.id === h.id) quote.value = done;
}
const num = (v: number) => v.toLocaleString("en-US", { maximumFractionDigits: v < 10 ? 2 : 0 });
function priceText(v: CurrencyQuote): string {
  if (v.unitExalted == null) return "Chưa có giá";
  const div = v.divineExalted && v.unitExalted >= v.divineExalted ? ` (${num(v.unitExalted / v.divineExalted)} Divine)` : "";
  return `${num(v.unitExalted)} Exalted${div}`;
}

/** Trang PoE2DB theo tên tiếng Anh; mục tiếng Việt thì không có. */
const DB_KINDS = new Set(["Currency", "Omen", "Essence", "Rune", "Unique", "Skill gem", "Support gem"]);
const dbUrl = (h: Hit) => (DB_KINDS.has(h.kind) ? `https://poe2db.tw/us/${encodeURIComponent(h.title.replace(/['’]/g, "").replace(/ /g, "_"))}` : null);
/** `h.wiki` là tên bài: mở đúng bài gốc để đọc tiếp. */
const wikiUrl = (title: string) => `https://www.poe2wiki.net/wiki/${encodeURIComponent(title.replace(/ /g, "_"))}`;
function link(url: string) {
  api.openLink(url).catch((e) => { err.value = String(e); });
}

function focusInput() {
  input.value?.focus();
  input.value?.select();
}
async function load() {
  err.value = null;
  try {
    entries.value = await loadSearch();
  } catch (e) {
    err.value = `Không nạp được dữ liệu tìm: ${e}`;
  }
}
onMounted(() => {
  window.addEventListener("focus", focusInput);
  focusInput();
  void load();
});
onUnmounted(() => window.removeEventListener("focus", focusInput));
</script>

<template>
  <PanelShell id="search" title="Tìm nhanh">
    <div class="sp" @keydown="onKey">
      <div class="box">
        <Icon name="search" :size="16" />
        <input
          ref="input" :value="q" @input="q = ($event.target as HTMLInputElement).value" type="text" spellcheck="false" autocomplete="off" placeholder="Tên boss, currency, gem, node hoặc câu hỏi"
          aria-label="Tìm nhanh" role="combobox" aria-controls="sp-list" :aria-expanded="hits.length > 0"
          :aria-activedescendant="hits.length ? `sp-${at}` : undefined"
        />
      </div>
      <div v-if="err" class="error">{{ err }}</div>

      <div v-if="!entries && !err" class="dim pad">Đang nạp dữ liệu...</div>
      <Empty v-else-if="typed && !hits.length" icon="search" :text="`Không thấy '${q.trim()}' trong dữ liệu 1.0 trên máy`">
        <button type="button" @click="link('https://poe2db.tw/us/')">Mở PoE2DB</button>
      </Empty>
      <div v-else-if="!typed && !hits.length" class="dim pad">Thử: "arbiter", "khang toi da", "chaos orb", "phim tat". Gõ không dấu cũng được.</div>

      <div v-if="!typed && hits.length" class="dim cap">{{ zone ? "Vùng đang đứng và vừa xem" : "Vừa xem" }}</div>
      <ul v-if="hits.length" id="sp-list" ref="list" role="listbox" aria-label="Kết quả">
        <li v-for="(h, i) in hits" :id="`sp-${i}`" :key="h.id" role="option" :aria-selected="i === at" :class="{ at: i === at }">
          <div class="r" @click="toggle(i)" @mouseenter="at = i">
            <Icon class="ic" :name="h.icon" :size="16" />
            <span class="t" :style="{ color: rarityColor(h.kind) ?? undefined }">{{ h.title }}</span>
            <span class="k dim">{{ h.kind }}</span>
            <span v-if="open !== h.id" class="l">{{ h.line }}</span>
          </div>
          <div v-if="open === h.id" class="d">
            <div v-for="(m, mi) in h.more" :key="mi" class="sec">
              <div v-if="m.h" class="dim">{{ m.h }}</div>
              <p v-for="(x, xi) in m.lines" :key="xi">{{ x }}</p>
            </div>
            <p v-if="!h.more.length">{{ h.line }}</p>
            <div class="acts">
              <button v-if="h.target" type="button" class="primary" title="Ctrl+Enter" @click="go(h)">{{ h.targetLabel ?? "Mở" }}</button>
              <template v-if="h.price">
                <b v-if="quote?.id === h.id && quote.q">{{ priceText(quote.q) }}</b>
                <span v-else-if="quote?.id === h.id && quote.err" class="low">{{ quote.err }}</span>
                <button v-else type="button" :disabled="quote?.id === h.id && quote.busy" @click="price(h)">Xem giá</button>
              </template>
              <button v-if="dbUrl(h)" type="button" @click="link(dbUrl(h)!)">PoE2DB</button>
              <button v-if="h.wiki" type="button" @click="link(wikiUrl(h.wiki))">PoE2 Wiki</button>
            </div>
          </div>
        </li>
      </ul>
    </div>
  </PanelShell>
</template>

<style scoped>
.sp { display: flex; flex-direction: column; gap: var(--s2); }
.box { position: sticky; top: 0; z-index: 1; display: flex; align-items: center; gap: var(--s2); padding: 0 var(--s3); background: var(--pop); border: 1px solid var(--border); border-radius: var(--radius); color: var(--dim); }
.box:focus-within { border-color: var(--gold); }
.box input { flex: 1; min-width: 0; height: 38px; padding: 0; background: transparent; border: 0; outline: 0; color: var(--text); font-size: var(--fs-h); }
.pad { padding: var(--s2) var(--s1); }
ul { list-style: none; margin: 0; padding: 0; }
li { border-radius: var(--radius); scroll-margin: 48px 0 var(--s2); } /* chừa ô tìm dính trên cùng */
li.at { background: var(--raise); }
.r { display: grid; grid-template-columns: 16px minmax(0, 1fr) auto; align-items: center; column-gap: var(--s2); padding: var(--s1) var(--s2); cursor: pointer; }
.ic { color: var(--gold); }
.t { font-weight: 600; overflow-wrap: anywhere; }
.l { grid-column: 2 / 4; color: var(--dim); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.d { padding: 0 var(--s2) var(--s2) 32px; user-select: text; }
.sec + .sec { margin-top: var(--s2); }
.d p { margin: 0; overflow-wrap: anywhere; }
.acts { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); margin-top: var(--s2); }
</style>
