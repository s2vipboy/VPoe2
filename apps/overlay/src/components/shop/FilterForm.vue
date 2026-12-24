<script setup lang="ts">
// Cột bộ lọc của tab Tìm món. Sửa thẳng draft; chỉ tìm khi bấm Tìm hoặc Enter trong ô số.
import { computed, ref } from "vue";
import type { ExtraFilter, FilterRow, MiscFilter, ShopStat } from "../../api";
import { LISTED, num } from "../../price";
import { search, type Entry } from "../../search/match";
import {
  addStat, applyPick, chipOn, chipsFor, EXTRA_LABELS, getExtra, GROUPS, groupOf, newDraft, removeExtra, setExtra,
  toggleChip, typeLabel, type ItemPick, type ShopDraft,
} from "../../shop";
import { itemArt } from "../../itemArt";
import { rarityColor } from "../../rarity";
import { statVi } from "../../statVi";
import { showViInline } from "../../uiPrefs";
import type { Price } from "../item/usePrice";
import Icon from "../icons/Icon.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import Segmented from "../ui/Segmented.vue";
import StatText from "../ui/StatText.vue";
import Suggest, { type Option } from "./Suggest.vue";

const props = defineProps<{ p: Price; items: Entry<ItemPick>[]; stats: Entry<ShopStat>[]; group: string | null }>();
const emit = defineEmits<{ (e: "group", g: string | null): void }>();
const d = computed(() => props.p.draft as ShopDraft);

const picked = computed(() => d.value.name ?? d.value.typeLine ?? (d.value.category ? typeLabel(d.value.category)! : ""));
const art = computed(() => itemArt(d.value.name, d.value.typeLine));
function itemOptions(q: string): Option<ItemPick>[] {
  // Loại đồ có 2 mục (tìm bằng tên Anh và Việt): giữ một.
  return [...new Set(search(props.items, q, 40))].slice(0, 30)
    .map((x) => ({ key: `${x.sub}|${x.label}`, label: x.label, sub: x.sub, art: x.category ? undefined : itemArt(x.name, x.typeLine), color: rarityColor(x.sub), value: x }));
}
function statOptions(q: string): Option<ShopStat>[] {
  return search(props.stats, q, 30).map((s) => {
    const vi = statVi(s.text);
    return { key: s.id, label: s.text, sub: vi && showViInline.value ? `${s.type} · ${vi}` : s.type, tip: vi, value: s };
  });
}
function pick(x: ItemPick | null) {
  applyPick(d.value, x);
  opened.value = null;
  emit("group", x?.group ?? null);
}

const opened = ref<string | null>(null);
const active = computed(() => opened.value ?? groupOf(d.value.category));
const types = computed(() => GROUPS.find((g) => g.id === active.value)?.types ?? []);
function openGroup(id: string) {
  const g = GROUPS.find((x) => x.id === id)!;
  if (g.types.length === 1) return setCategory(g.types[0].id);
  opened.value = opened.value === id ? null : id;
}
function setCategory(id: string) {
  const on = d.value.category === id;
  applyPick(d.value, null);
  d.value.category = on ? null : id;
  emit("group", on ? null : groupOf(id));
}

const chips = computed(() => chipsFor(d.value.category, d.value.category ? groupOf(d.value.category) : props.group));
/** Dòng thêm bằng nút "Hay dùng" mà không phải stat (pDPS, Armour…). */
const extraLines = computed(() => d.value.extra.filter((x) => x.id !== "lvl" && x.id !== "rune_sockets"));

const read = (e: Event) => num((e.target as HTMLInputElement).value);
const go = () => void props.p.search();
function setMisc(f: MiscFilter, k: "min" | "max", v: number | null) {
  f[k] = v;
  f.on = f.min != null || f.max != null;
}
const extraValue = (id: string, k: "min" | "max") => getExtra(d.value, id)?.[k] ?? "";
const put = (x: ExtraFilter, k: "min" | "max", e: Event) => setExtra(d.value, x.group, x.id, k, read(e), true);
function setMode(m: string) {
  d.value.statMode = m as "and" | "count";
  d.value.statMin = m === "count" ? (d.value.statMin ?? 1) : null;
}
function removeRow(r: FilterRow) {
  d.value.rows = d.value.rows.filter((x) => x !== r);
}
const corrupted = computed({
  get: () => (d.value.corrupted == null ? "any" : d.value.corrupted ? "yes" : "no"),
  set: (v: string) => { d.value.corrupted = v === "any" ? null : v === "yes"; },
});
function clear() {
  props.p.draft = newDraft();
  opened.value = null;
  emit("group", null);
}

const MONEY = [
  ["exalted_divine", "Ex + Divine"], ["exalted", "Exalted"], ["divine", "Divine"], ["chaos", "Chaos"], ["regal", "Regal"], ["vaal", "Vaal"],
  ["alch", "Alchemy"], ["annul", "Annulment"], ["aug", "Augmentation"], ["transmute", "Transmutation"], ["mirror", "Mirror"],
];
</script>

<template>
  <div class="ff">
    <div class="item">
      <ItemIcon v-if="art" :path="art" :size="56" />
      <Suggest :options="itemOptions" label="Tên món, base hoặc loại đồ" :selected="picked" clearable @pick="pick" @clear="pick(null)" @enter="go" />
    </div>

    <div class="wrap">
      <button v-for="g in GROUPS" :key="g.id" type="button" class="chip" :class="{ on: active === g.id }" :aria-pressed="active === g.id" :title="g.vi" @click="openGroup(g.id)">{{ g.label }}</button>
    </div>
    <div v-if="types.length > 1" class="wrap sub">
      <button v-for="x in types" :key="x.id" type="button" class="chip" :class="{ on: d.category === x.id }" :aria-pressed="d.category === x.id" :title="x.vi" @click="setCategory(x.id)">{{ x.label }}</button>
    </div>

    <template v-if="chips.length">
      <div class="h">Hay dùng</div>
      <div class="wrap">
        <button v-for="c in chips" :key="c.label" type="button" class="chip" :class="{ on: chipOn(d, c) }" :aria-pressed="chipOn(d, c)" @click="toggleChip(d, c)">{{ c.label }}</button>
      </div>
    </template>

    <div class="h">Chỉ số</div>
    <div v-for="x in extraLines" :key="x.id" class="line">
      <span class="name">{{ EXTRA_LABELS[x.id] ?? x.id }}</span>
      <input class="n" type="number" placeholder="min" aria-label="min" :value="x.min ?? ''" @input="put(x, 'min', $event)" @keydown.enter="go" />
      <input class="n" type="number" placeholder="max" aria-label="max" :value="x.max ?? ''" @input="put(x, 'max', $event)" @keydown.enter="go" />
      <button type="button" class="ibtn" title="Xoá dòng" aria-label="Xoá dòng" @click="removeExtra(d, x.id)"><Icon name="close" :size="14" /></button>
    </div>
    <div v-for="r in d.rows" :key="r.key" class="line" :class="{ off: !r.enabled }">
      <label class="name">
        <input v-model="r.enabled" type="checkbox" />
        <StatText :text="r.text" />
      </label>
      <input class="n" type="number" placeholder="min" aria-label="min" :value="r.min ?? ''" @input="r.min = read($event)" @keydown.enter="go" />
      <input class="n" type="number" placeholder="max" aria-label="max" :value="r.max ?? ''" @input="r.max = read($event)" @keydown.enter="go" />
      <button type="button" class="ibtn" title="Xoá dòng" aria-label="Xoá dòng" @click="removeRow(r)"><Icon name="close" :size="14" /></button>
    </div>
    <Suggest :options="statOptions" label="Thêm chỉ số" @pick="addStat(d, $event)" @enter="go" />
    <div v-if="d.rows.length > 1" class="mode">
      <Segmented :model-value="d.statMode" :items="[{ id: 'and', label: 'Đủ mọi dòng' }, { id: 'count', label: 'Ít nhất N dòng' }]" label="Cách khớp" @update:model-value="setMode" />
      <input v-if="d.statMode === 'count'" class="n" type="number" min="1" aria-label="Số dòng tối thiểu" :value="d.statMin ?? ''" @input="d.statMin = read($event)" @keydown.enter="go" />
    </div>

    <div class="h">Giá và tin đăng</div>
    <div class="pair">
      <input type="number" min="0" placeholder="Giá tối đa" aria-label="Giá tối đa" :value="d.price.max ?? ''" @input="setMisc(d.price, 'max', read($event))" @keydown.enter="go" />
      <select v-model="d.priceCurrency" aria-label="Loại tiền">
        <option :value="null">Tiền: bất kỳ</option>
        <option v-for="[v, l] in MONEY" :key="v" :value="v">{{ l }}</option>
      </select>
    </div>
    <div class="pair">
      <select v-model="d.status" aria-label="Loại tin">
        <option value="available">Tất cả</option>
        <option value="securable">Mua ngay</option>
        <option value="onlineleague">Hẹn gặp</option>
      </select>
      <select v-model="d.listed" aria-label="Đăng trong">
        <option :value="null">Đăng: bất kỳ</option>
        <option v-for="[v, l] in LISTED" :key="v" :value="v">Đăng trong {{ l }}</option>
      </select>
    </div>

    <details>
      <summary>Thêm</summary>
      <div class="more">
        <label>Item Level từ <input class="n" type="number" :value="d.ilvl.min ?? ''" @input="setMisc(d.ilvl, 'min', read($event))" @keydown.enter="go" /></label>
        <label>Requires Level tối đa <input class="n" type="number" :value="extraValue('lvl', 'max')" @input="setExtra(d, 'req_filters', 'lvl', 'max', read($event))" @keydown.enter="go" /></label>
        <label>Quality từ <input class="n" type="number" :value="d.quality.min ?? ''" @input="setMisc(d.quality, 'min', read($event))" @keydown.enter="go" /></label>
        <label>Rune Sockets từ <input class="n" type="number" :value="extraValue('rune_sockets', 'min')" @input="setExtra(d, 'equipment_filters', 'rune_sockets', 'min', read($event))" @keydown.enter="go" /></label>
        <label>Corrupted
          <select v-model="corrupted"><option value="any">Bất kỳ</option><option value="yes">Có</option><option value="no">Không</option></select>
        </label>
        <label>Rarity
          <select v-model="d.rarity">
            <option :value="null">Bất kỳ</option><option value="normal">Normal</option><option value="magic">Magic</option>
            <option value="rare">Rare</option><option value="unique">Unique</option><option value="nonunique">Không phải Unique</option>
          </select>
        </label>
      </div>
    </details>

    <div class="go">
      <button type="button" class="primary find" :disabled="p.busy || p.wait > 0" @click="go">
        {{ p.wait > 0 ? `Chờ ${p.wait} s` : p.busy ? "Đang tìm…" : p.changed ? "Tìm lại" : "Tìm" }}
      </button>
      <button type="button" @click="clear">Xoá bộ lọc</button>
    </div>
  </div>
</template>

<style scoped>
.ff { display: flex; flex-direction: column; gap: var(--s2); }
.item { display: flex; align-items: center; gap: var(--s2); }
.item > .sg { flex: 1; min-width: 0; }
.wrap { display: flex; flex-wrap: wrap; gap: var(--s1); }
.sub { padding-left: var(--s2); border-left: 2px solid var(--border-soft); }
.chip { min-height: var(--ctl); padding: 0 var(--s2); }
.chip.on { background: var(--active); border-color: var(--gold); color: var(--gold); }
.h { margin-top: var(--s1); padding-top: var(--s2); border-top: 1px solid var(--border-faint); color: var(--dim); font-weight: 600; }
.line { padding: 2px 0; border-bottom: 1px solid var(--border-faint); display: grid; grid-template-columns: minmax(0, 1fr) 4em 4em 28px; align-items: center; gap: var(--s1); }
.line.off .name { color: var(--dim); }
.name { display: flex; align-items: center; gap: var(--s2); min-height: var(--ctl); overflow-wrap: anywhere; }
input.n { width: 4em; min-height: var(--ctl); padding: 2px 4px; }
.mode { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); }
.pair { display: grid; grid-template-columns: 1fr 1fr; gap: var(--s1); }
.pair > * { width: 100%; min-width: 0; min-height: var(--ctl); box-sizing: border-box; }
.more { display: flex; flex-direction: column; gap: var(--s1); }
.more label { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); min-height: var(--ctl); }
.more select { width: 150px; }
.go { position: sticky; bottom: 0; z-index: 1; display: flex; gap: var(--s2); padding: var(--s2) 0; background: var(--bg-solid); }
.find { flex: 1; }
</style>
