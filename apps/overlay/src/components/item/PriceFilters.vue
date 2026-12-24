<script setup lang="ts">
// Nút Tìm giá luôn thấy; bộ lọc gập lại, còn một dòng tóm tắt các mục đang tick.
import { computed, ref, watch } from "vue";
import type { FilterRow, MiscFilter, ModLine, PriceMode } from "../../api";
import { briefFilter, LISTED, normLine, num } from "../../price";
import Segmented from "../ui/Segmented.vue";
import StatText from "../ui/StatText.vue";
import Icon from "../icons/Icon.vue";
import type { Price } from "./usePrice";

const props = defineProps<{ p: Price; mods: ModLine[]; wantWords: string[] }>();
const draft = computed(() => props.p.draft);

const MODES: { id: PriceMode; label: string }[] = [
  { id: "exact", label: "Sát" },
  { id: "wide", label: "Rộng −10%" },
  { id: "base", label: "Chỉ base" },
];
const TAGS: Record<string, string> = { pseudo: "Tổng", implicit: "I", rune: "R", enchant: "E", crafted: "C", desecrated: "D", fractured: "F" };

function tag(r: FilterRow): string {
  if (TAGS[r.tag]) return TAGS[r.tag];
  const t = normLine(r.text);
  const m = props.mods.find((x) => (x.kind === "prefix" || x.kind === "suffix") && x.text.some((l) => normLine(l) === t));
  return m ? (m.kind === "prefix" ? "P" : "S") : "";
}
const wanted = (r: FilterRow) => props.wantWords.some((w) => r.text.toLowerCase().includes(w));

const read = (e: Event) => num((e.target as HTMLInputElement).value);
/** Cuộn chuột trên ô min/max: ±1, giữ Shift: ±10. */
function wheel(e: WheelEvent, o: FilterRow | MiscFilter, k: "min" | "max", base: number | null) {
  const d = e.deltaY || e.deltaX;
  if (!d) return;
  o[k] = (o[k] ?? base ?? 0) + (d < 0 ? 1 : -1) * (e.shiftKey ? 10 : 1);
}

const isGem = computed(() => draft.value?.category?.startsWith("gem.") ?? false);
const misc = computed(() => {
  const d = draft.value;
  if (!d) return [];
  const out: { label: string; f: MiscFilter }[] = [
    { label: "Item Level", f: d.ilvl },
    { label: "Quality", f: d.quality },
  ];
  if (isGem.value) out.push({ label: "Gem level", f: d.gemLevel });
  return out;
});
const corrupted = computed({
  get: () => (draft.value?.corrupted == null ? "any" : draft.value.corrupted ? "yes" : "no"),
  set: (v: string) => { if (draft.value) draft.value.corrupted = v === "any" ? null : v === "yes"; },
});

const OPEN_KEY = "price.filtersOpen";
const remembered = () => localStorage.getItem(OPEN_KEY) === "1";
/** Mở hay gập là do người dùng chọn, nhớ cho món sau; tìm xong thì tự gập để nhường chỗ cho kết quả. */
const open = ref(remembered());
function toggle() {
  open.value = !open.value;
  localStorage.setItem(OPEN_KEY, open.value ? "1" : "0");
}
watch(() => props.p.result, (r) => { open.value = r ? false : remembered(); });

const ticked = computed(() => draft.value?.rows.filter((r) => r.enabled) ?? []);
const SHOW = 4;
const summary = computed(() => {
  const d = draft.value;
  if (!d) return "";
  const l = [
    ...(d.useType && (d.name ?? d.typeLine) ? [(d.name ?? d.typeLine)!] : []),
    ...ticked.value.map((r) => briefFilter(r.text, r.min, r.max)),
    ...misc.value.filter((m) => m.f.on).map((m) => briefFilter(m.label, m.f.min, m.f.max)),
  ];
  return l.length ? l.slice(0, SHOW).join(" · ") + (l.length > SHOW ? ` · +${l.length - SHOW}` : "") : "cùng loại đồ, chưa tick chỉ số nào";
});
function untickAll() {
  const d = draft.value;
  if (!d) return;
  d.rows.forEach((r) => (r.enabled = false));
  d.ilvl.on = d.quality.on = d.gemLevel.on = false;
}
</script>

<template>
  <div class="pf">
    <div v-if="p.draftErr" class="errbox">{{ p.draftErr }}</div>
    <template v-if="draft">
      <div class="go">
        <button type="button" class="primary find" :disabled="p.busy || p.wait > 0" title="1 lượt tìm trên chợ GGG (Enter)" @click="p.search()">
          {{ p.wait > 0 ? `Chờ ${p.wait} s` : p.busy ? "Đang tìm…" : p.changed ? "Tìm lại" : "Tìm giá" }}
        </button>
        <button type="button" :aria-expanded="open" @click="toggle"><Icon :name="open ? 'chevron-up' : 'chevron-down'" :size="13" /> Bộ lọc ({{ ticked.length }}/{{ draft.rows.length }})</button>
      </div>
      <div v-if="!open" class="sum dim">Tìm theo: {{ summary }}</div>
      <template v-else>
      <div class="top">
        <Segmented :model-value="p.mode" :items="MODES" label="Độ khớp" @update:model-value="p.setMode($event as PriceMode)" />
        <button type="button" class="ibtn untick" title="Bỏ tick hết" @click="untickAll">Bỏ tick hết</button>
      </div>

      <div v-for="r in draft.rows" :key="r.key" class="row-f" :class="{ off: !r.enabled }" @click="r.enabled = !r.enabled">
        <input v-model="r.enabled" type="checkbox" :aria-label="r.text" @click.stop />
        <span class="tag">{{ tag(r) }}</span>
        <span class="txt" :title="r.note ?? ''">
          <StatText :text="r.text" />
          <span v-if="wanted(r)" class="want" title="Build cần mod này (theo mục tiêu craft)"> <Icon name="check" :size="12" /></span>
        </span>
        <span class="val" title="Roll hiện tại">{{ r.value ?? "" }}</span>
        <input
          class="n" type="number" placeholder="min" aria-label="min" :value="r.min ?? ''" @click.stop
          @input="r.min = read($event)" @wheel.prevent="wheel($event, r, 'min', r.value)"
        />
        <input
          class="n" type="number" placeholder="max" aria-label="max" :value="r.max ?? ''" @click.stop
          @input="r.max = read($event)" @wheel.prevent="wheel($event, r, 'max', r.value)"
        />
      </div>

      <div class="misc">
        <span v-for="m in misc" :key="m.label" class="m">
          <label><input v-model="m.f.on" type="checkbox" /> {{ m.label }}</label>
          <input
            class="n" type="number" :aria-label="m.label + ' tối thiểu'" :value="m.f.min ?? ''"
            @input="m.f.min = read($event)" @wheel.prevent="wheel($event, m.f, 'min', null)"
          />
        </span>
        <label class="m">Corrupted
          <select v-model="corrupted">
            <option value="any">Bất kỳ</option>
            <option value="yes">Có</option>
            <option value="no">Không</option>
          </select></label>
        <label v-if="draft.typeLine" class="m"><input v-model="draft.useType" type="checkbox" /> {{ draft.typeLine }}</label>
      </div>

      <div class="bar">
        <select v-model="draft.status" aria-label="Loại tin">
          <option value="available">Tất cả</option>
          <option value="securable">Mua ngay</option>
          <option value="onlineleague">Hẹn gặp</option>
        </select>
        <select v-model="draft.listed" aria-label="Đăng trong">
          <option :value="null">Đăng: bất kỳ</option>
          <option v-for="[v, l] in LISTED" :key="v" :value="v">{{ l }}</option>
        </select>
        <select v-model="draft.priceCurrency" aria-label="Loại tiền">
          <option :value="null">Tiền: bất kỳ</option>
          <option value="exalted_divine">Ex + Divine</option>
          <option value="exalted">Exalted</option>
          <option value="divine">Divine</option>
          <option value="chaos">Chaos</option>
        </select>
      </div>
      </template>
    </template>
  </div>
</template>

<style scoped>
.top { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); flex-wrap: wrap; margin-bottom: var(--s1); }
.ibtn.untick { width: auto; padding: 0 var(--s2); }
.row-f {
  display: grid; grid-template-columns: 21px 2.4em minmax(0, 1fr) auto 3.8em 3.8em; align-items: center; gap: var(--s1);
  min-height: 32px; padding: 3px 2px; border-bottom: 1px solid var(--border-faint); cursor: pointer;
}
.row-f:hover { background: var(--hover); }
.row-f.off .val { color: var(--dim); }
.tag { font-size: var(--fs-s); color: var(--dim); }
.txt { color: var(--mod); overflow-wrap: anywhere; }
/* Dòng chưa tick vẫn phải đọc được để chọn: đổi màu, không làm mờ. */
.row-f.off .txt { color: var(--dim); }
.want { color: var(--gold); }
.val { font-weight: 600; text-align: right; }
input.n { width: 3.8em; padding: 2px 4px; }
.misc { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s3); font-size: var(--fs-s); margin: var(--s1) 0 var(--s2); }
.m, .m label { display: inline-flex; align-items: center; gap: var(--s1); min-height: var(--ctl); }
.m select { width: auto; }
.bar { display: flex; gap: var(--s1); flex-wrap: wrap; }
.bar select { flex: 1; min-width: 100px; width: auto; }
/* Dính trên cùng: bộ lọc dài vẫn bấm được Tìm. */
.go { position: sticky; top: -12px; z-index: 1; display: flex; gap: var(--s2); padding: var(--s2) 0 var(--s1); background: var(--bg-solid); }
.go button { min-height: 32px; display: inline-flex; align-items: center; justify-content: center; gap: var(--s1); }
.find { flex: 1; }
.sum { font-size: var(--fs-s); overflow-wrap: anywhere; margin-bottom: var(--s2); }
</style>
