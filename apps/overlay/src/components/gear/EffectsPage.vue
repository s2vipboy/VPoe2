<script setup lang="ts">
// Tìm hiệu ứng (spec 36 §5): rune, soul core, idol và unique có hiệu ứng muốn tìm, kèm giá poe.ninja đã lưu.
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { api, fmtEx, type EffectCatalog, type EffectItem, type QueryDraft } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { AUGMENT_SLOTS, UNIQUE_SLOTS, filterEffects, type EffectHit, type EffectKind } from "../../effects";
import { itemArt } from "../../itemArt";
import { goTo } from "../../nav";
import { since } from "../../price";
import { rarityColor } from "../../rarity";
import { newDraft } from "../../shop";
import { loadStatVi, statVi } from "../../statVi";
import { usePrice } from "../item/usePrice";
import Results from "../shop/Results.vue";
import Empty from "../ui/Empty.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import Notice from "../ui/Notice.vue";
import Segmented from "../ui/Segmented.vue";
import StatText from "../ui/StatText.vue";

const PAGE = 60;
/** Số lựa chọn không khớp hiện ra trước khi gom lại. */
const CHOICES = 3;
const KINDS = [{ id: "augment", label: "Rune & Augment" }, { id: "unique", label: "Unique" }];

const props = defineProps<{ active: boolean }>();

const catalog = shallowRef<EffectCatalog | null>(null);
const err = ref<string | null>(null);
const priceErr = ref<string | null>(null);
const fetching = ref(false);
const kind = ref("augment");
const q = ref("");
const slot = ref("");
const maxEx = ref<number | string>("");
const maxLevel = ref<number | string>("");
const shown = ref(PAGE);
const now = ref(Date.now());

async function load() {
  err.value = null;
  try {
    catalog.value = await api.effectCatalog();
  } catch (e) {
    err.value = String(e);
  }
}
async function fetchPrices() {
  fetching.value = true;
  priceErr.value = null;
  try {
    catalog.value = await api.effectPrices();
    now.value = Date.now();
  } catch (e) {
    priceErr.value = String(e);
  } finally {
    fetching.value = false;
  }
}

let timer = 0;
onMounted(() => {
  void load();
  void loadStatVi();
  timer = window.setInterval(() => (now.value = Date.now()), 60000);
});
onUnmounted(() => window.clearInterval(timer));
// Quay lại trang: dữ liệu hoặc giá có thể vừa được tải ở nơi khác.
watch(() => props.active, (a) => { if (a && !fetching.value) void load(); });

const slots = computed(() => (kind.value === "unique" ? UNIQUE_SLOTS : AUGMENT_SLOTS));
const num = (v: number | string) => (v === "" ? null : Number(v));
const found = computed(() => filterEffects(
  catalog.value?.items ?? [],
  { q: q.value, kind: kind.value as EffectKind, slot: slot.value, maxEx: num(maxEx.value), maxLevel: num(maxLevel.value) },
  statVi,
));
watch(kind, () => (slot.value = ""));
watch([kind, q, slot, maxEx, maxLevel], () => (shown.value = PAGE));

/** Lựa chọn của unique có thể vài chục dòng: chỉ giữ dòng khớp, không khớp dòng nào thì vài dòng đầu. */
function view(g: EffectHit["groups"][number]) {
  if (!g.choice) return { lines: g.lines, more: 0 };
  const hit = g.lines.filter((l) => l.hit);
  const lines = hit.length ? hit : g.lines.slice(0, CHOICES);
  return { lines, more: g.lines.length - lines.length };
}
const searching = computed(() => !!q.value.trim());

// Một bảng tin chợ, mở dưới món đang chọn; mỗi lần bấm đúng 1 lượt tìm.
const price = usePrice((d: QueryDraft) => api.shopSearch(d));
const open = ref("");
const keyOf = (i: EffectItem) => `${i.name}|${i.base ?? ""}`;
function listings(i: EffectItem) {
  if (open.value === keyOf(i)) {
    open.value = "";
    return;
  }
  open.value = keyOf(i);
  price.reset("");
  price.draft = { ...newDraft(), name: i.name, typeLine: i.base, rarity: "unique" };
  void price.search();
}
</script>

<template>
  <div class="effects">
    <Empty v-if="err" :text="err">
      <div class="acts">
        <button type="button" class="primary" @click="goTo('settings:data')">Mở Cài đặt → Dữ liệu</button>
        <button type="button" @click="load">Thử lại</button>
      </div>
    </Empty>
    <div v-else-if="!catalog" class="dim state" role="status">Đang đọc dữ liệu…</div>
    <template v-else>
      <Teleport v-if="active" defer to="#page-actions">
        <button type="button" :disabled="fetching" title="Chỉ lấy lại nhóm giá đã cũ hơn 12 giờ" @click="fetchPrices">
          {{ fetching ? "Đang lấy, khoảng 1 phút…" : "Lấy giá mới" }}
        </button>
      </Teleport>
      <Notice v-if="priceErr" kind="error">{{ priceErr }}</Notice>
      <Notice v-else-if="catalog.warning" kind="warn">{{ catalog.warning }}</Notice>

      <div class="ln">
        <Segmented v-model="kind" :items="KINDS" label="Rune & Augment hoặc Unique" />
        <span class="dim" role="status">{{ found.hits.length }} món<template v-if="found.unpriced">, ẩn {{ found.unpriced }} món chưa có giá</template></span>
        <span class="dim r">{{ catalog.pricesAt ? `Giá poe.ninja, lấy ${since(catalog.pricesAt, now)} trước` : "Chưa có giá poe.ninja" }}</span>
      </div>
      <div class="ln filters">
        <input v-model="q" type="search" placeholder="ví dụ: fire resistance" aria-label="Hiệu ứng muốn tìm" />
        <select v-model="slot" aria-label="Ô đồ">
          <option value="">Mọi ô đồ</option>
          <option v-for="s in slots" :key="s.id" :value="s.id">{{ s.label }}</option>
        </select>
        <label>Tối đa <input v-model="maxEx" type="number" min="0" step="any" /> Ex</label>
        <label>Tới level <input v-model="maxLevel" type="number" min="0" max="100" /></label>
      </div>

      <Empty v-if="!found.hits.length" text="Không có món nào khớp. Bỏ bớt từ hoặc nới ô lọc."><span /></Empty>
      <ul v-else class="list">
        <li v-for="h in found.hits.slice(0, shown)" :key="keyOf(h.item)">
          <div class="it">
            <ItemIcon
              :src="h.item.kind === 'Unique' ? null : currencyIcon(h.item.name)"
              :path="h.item.kind === 'Unique' ? itemArt(h.item.name, h.item.base) : null" :size="40"
            />
            <div>
              <b :style="{ color: rarityColor(h.item.kind === 'Unique' ? 'unique' : 'currency') ?? undefined }">{{ h.item.name }}</b>
              <span class="dim">&ensp;{{ h.item.base ?? h.item.kind }}<template v-if="h.item.level">, level {{ h.item.level }}</template></span>
              <template v-for="(g, gi) in h.groups" :key="gi">
                <div v-if="g.choice && g.lines.length" class="dim">Có thể roll:</div>
                <div v-for="(l, li) in view(g).lines" :key="li" class="line" :class="{ hit: l.hit, faded: searching && !l.hit, slot: h.item.kind !== 'Unique' }">
                  <span v-if="h.item.kind !== 'Unique'" class="dim">{{ li || g.slot === h.groups[gi - 1]?.slot ? "" : g.slot }}</span>
                  <StatText :text="l.text" wide />
                </div>
                <div v-if="view(g).more" class="dim">… {{ view(g).more }} lựa chọn khác</div>
              </template>
            </div>
            <div class="side">
              <b v-if="h.item.ex != null">{{ fmtEx(h.item.ex) }} Ex</b>
              <span v-else class="dim">chưa có giá</span>
              <button
                v-if="h.item.kind === 'Unique'" type="button" :aria-expanded="open === keyOf(h.item)"
                :disabled="open !== keyOf(h.item) && (price.busy || price.wait > 0)" @click="listings(h.item)"
              >{{ open === keyOf(h.item) ? "Đóng tin" : "Xem tin rẻ nhất" }}</button>
            </div>
          </div>
          <Results v-if="open === keyOf(h.item)" class="found" :p="price" :label="h.item.name" />
        </li>
      </ul>
      <button v-if="found.hits.length > shown" type="button" class="lk" @click="shown += PAGE">Xem thêm</button>
    </template>
  </div>
</template>

<style scoped>
.effects { display: flex; flex-direction: column; gap: var(--s2); }
.acts { display: flex; flex-wrap: wrap; gap: var(--s2); }
.ln { display: flex; align-items: center; gap: var(--s2) var(--s3); }
.r { margin-left: auto; }
.filters input[type="search"] { flex: 1; min-width: 140px; }
.filters select { flex: none; width: 160px; }
.filters label { flex: none; white-space: nowrap; }
.filters input[type="number"] { width: 64px; margin: 0 var(--s1); }
.state { padding: var(--s4); text-align: center; }
.list { list-style: none; margin: 0; padding: 0; }
.list li { border-top: 1px solid var(--border-faint); padding: var(--s2) 0; }
.it { display: grid; grid-template-columns: 40px minmax(0, 1fr) auto; gap: var(--s3); align-items: start; }
.line { overflow-wrap: anywhere; }
.line.slot { display: grid; grid-template-columns: 124px minmax(0, 1fr); gap: var(--s2); }
.line.hit { color: var(--gold); }
.line.faded { opacity: 0.6; }
.side { display: flex; flex-direction: column; align-items: flex-end; gap: var(--s1); white-space: nowrap; }
.found { margin-top: var(--s2); }
.lk { align-self: flex-start; }
@container (max-width: 640px) { .ln { flex-wrap: wrap; } }
</style>
