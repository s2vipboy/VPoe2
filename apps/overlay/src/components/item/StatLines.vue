<script setup lang="ts">
// Món vẽ như trong game: đọc tiếng Anh, hiểu nghĩa Việt ngay dưới, bấm dòng nào là tìm theo dòng đó (hàng xanh, sửa min/max bên phải).
import { computed, ref, watch } from "vue";
import { api, type FilterRow, type FreeMods, type MiscFilter, type ModLine, type ParsedItem } from "../../api";
import { isEn } from "../../i18n";
import { familyOf } from "../../itemCompare";
import { briefFilter, normLine, num } from "../../price";
import { statViParts, type StatPart } from "../../statVi";
import KeywordText from "../ui/KeywordText.vue";
import Tip from "../ui/Tip.vue";
import type { Price } from "./usePrice";

const props = defineProps<{ p: Price; item: ParsedItem; mods: ModLine[] }>();
const draft = computed(() => props.p.draft);

const TAGS: Record<string, [string, string]> = {
  equip: ["Σ", "Tính như chợ, ở Quality 20%"], pseudo: ["Σ", "Tổng các dòng cùng loại"], sum: ["Σ", "Tổng các dòng cùng loại"], socket: ["◇", "Augment Socket"],
  implicit: ["I", "Implicit"], rune: ["R", "Rune"], enchant: ["E", "Enchant"], crafted: ["C", "Crafted"], desecrated: ["D", "Desecrated"], fractured: ["F", "Fractured"],
};
interface Line { key: string; row: FilterRow | null; text: string; badge: string; cls: string; tip: string; mod: ModLine | null; vi: StatPart[] | null }
const PSEUDO_VI: [RegExp, string][] = [[/total Elemental Resistance/, "tổng kháng nguyên tố"], [/total Chaos Resistance/, "tổng kháng Chaos"], [/total maximum Life/, "tổng Life tối đa"]];
function vi(text: string, tag: string): StatPart[] | null {
  if (isEn() || tag === "equip") return null;
  const p = PSEUDO_VI.find(([re]) => tag === "pseudo" && re.test(text));
  return p ? [{ text: p[1] }] : statViParts(text);
}
/** Nghĩa Việt, kèm lý do dòng này để trống: "+38% Fire Resistance, đã gộp vào tổng kháng". */
function under(v: StatPart[] | null, r: FilterRow | null): StatPart[] | null {
  if (!r?.note) return v;
  return v ? [...v, { text: `, ${r.note}` }] : [{ text: r.note }];
}
function line(r: FilterRow | null, text: string, key: string): Line {
  const t = normLine(text);
  // Rune và mod có thể cùng chữ, khác số: khớp nguyên văn trước.
  const mod = r && ["pseudo", "equip", "socket", "sum"].includes(r.tag) ? null
    : props.mods.find((x) => x.text.includes(text)) ?? props.mods.find((x) => x.text.some((l) => normLine(l) === t)) ?? null;
  const side = mod?.side ?? (mod?.kind === "prefix" || mod?.kind === "suffix" ? mod.kind : null);
  const own = r ? TAGS[r.tag] : mod ? TAGS[mod.kind] : undefined;
  const name = side === "prefix" ? "Prefix" : side === "suffix" ? "Suffix" : "";
  return {
    key, row: r, text, mod, cls: side ?? r?.tag ?? "", badge: (own?.[0] ?? name[0] ?? "") + (mod?.tier ?? ""),
    tip: [own?.[1], name, mod?.tier ? `tier ${mod.tier}` : "", mod?.rollPct != null ? `roll ${Math.round(mod.rollPct)}%` : ""].filter(Boolean).join(", "),
    vi: under(vi(text, r?.tag ?? ""), r),
  };
}
/** Như trên món: số của món, rồi implicit và rune, rồi mod. Ô còn trống nằm ở phần "Cả món". */
const groups = computed(() => {
  const d = draft.value;
  if (!d) return [];
  const g: Line[][] = [[], [], []];
  for (const r of d.rows) if (r.tag !== "empty") g[["equip", "socket", "pseudo"].includes(r.tag) ? 0 : ["implicit", "rune", "enchant"].includes(r.tag) ? 1 : 2].push(line(r, r.text, r.key));
  d.unmatched.forEach((t, i) => g[2].push(line(null, t, `u${i}`)));
  return g.filter((x) => x.length);
});

const read = (e: Event) => num((e.target as HTMLInputElement).value);
/** Cuộn chuột trên ô min/max: ±1, giữ Shift: ±10. */
function wheel(e: WheelEvent, o: FilterRow | MiscFilter, k: "min" | "max", base: number | null) {
  const d = e.deltaY || e.deltaX;
  if (d) o[k] = (o[k] ?? base ?? 0) + (d < 0 ? 1 : -1) * (e.shiftKey ? 10 : 1);
}
const toggle = (r: FilterRow | null) => { if (r) r.enabled = !r.enabled; };

// ---- Rê chuột vào nhãn P1, S2: mọi tier của mod đó ở ilvl này (pob2, hỏi một lần mỗi món) ----
const tiers = ref<FreeMods | null>(null);
const tiersErr = ref(false);
let asked = "";
watch(() => props.item, () => { tiers.value = null; tiersErr.value = false; asked = ""; });
async function loadTiers(l: Line) {
  const base = draft.value?.typeLine ?? props.item.baseType, ilvl = props.item.itemLevel;
  if (!l.mod?.tier || !base || !ilvl || asked === base) return;
  asked = base;
  const it = props.item;
  try {
    const m = await api.craftMods(base, ilvl);
    if (it === props.item) tiers.value = m;
  } catch { if (it === props.item) tiersErr.value = true; }
}
const family = (l: Line) => (tiers.value && l.mod ? familyOf(tiers.value, l.mod.text) : null);

// ---- Điều kiện của cả món ----
const misc = computed(() => {
  const d = draft.value;
  if (!d) return [];
  return [{ label: "Item Level", f: d.ilvl }, { label: "Quality", f: d.quality }, ...(d.category?.startsWith("gem.") ? [{ label: "Gem level", f: d.gemLevel }] : [])];
});
const corrupted = computed({
  get: () => (draft.value?.corrupted == null ? "any" : draft.value.corrupted ? "yes" : "no"),
  set: (v: string) => { if (draft.value) draft.value.corrupted = v === "any" ? null : v === "yes"; },
});
const empties = computed(() => draft.value?.rows.filter((r) => r.tag === "empty") ?? []);
const also = computed(() => {
  const d = draft.value;
  if (!d) return "";
  return [d.useType && d.typeLine, ...empties.value.filter((r) => r.enabled).map((r) => r.text), ...misc.value.filter((m) => m.f.on).map((m) => briefFilter(m.label, m.f.min, m.f.max)), d.corrupted != null && (d.corrupted ? "Corrupted" : "không Corrupted")].filter(Boolean).join(", ") || "bất kỳ";
});
</script>

<template>
  <section v-if="draft" class="sl">
    <template v-for="(g, gi) in groups" :key="gi">
      <div v-if="gi" class="sep" />
      <div v-for="l in g" :key="l.key" class="r" :class="{ on: l.row?.enabled, dead: !l.row }" :title="l.row ? undefined : 'Chợ không lọc được dòng này'" @click="toggle(l.row)">
        <Tip class="b" @pointerenter="loadTiers(l)">
          <button v-if="l.row" type="button" class="bd" :class="l.cls" role="checkbox" :aria-checked="l.row.enabled" :aria-label="l.text" @click.stop="toggle(l.row)">{{ l.badge }}</button>
          <span v-else class="bd" :class="l.cls">{{ l.badge }}</span>
          <template #tip>
            <div>{{ l.tip || "Chưa rõ Prefix hay Suffix. Bật Copy nâng cao ở Cài đặt → Game." }}</div>
            <table v-if="family(l)" class="ti"><tr v-for="t in family(l)!.tiers" :key="t.tier" :class="{ me: t.tier === l.mod?.tier }"><td>T{{ t.tier }}</td><td>{{ t.text }}</td></tr></table>
            <div v-else-if="l.mod?.tier && !tiers && !tiersErr" class="dim">Đang lấy các tier…</div>
          </template>
        </Tip>
        <div class="tx">
          <div class="en">{{ l.text }}</div>
          <KeywordText v-if="l.vi" class="dim" :parts="l.vi" />
        </div>
        <template v-if="l.row?.enabled">
          <input class="n" type="number" placeholder="min" :aria-label="`${l.text}: min`" :value="l.row.min ?? ''" @click.stop @input="l.row.min = read($event)" @wheel.prevent="wheel($event, l.row, 'min', l.row.value)" />
          <input class="n" type="number" placeholder="max" :aria-label="`${l.text}: max`" :value="l.row.max ?? ''" @click.stop @input="l.row.max = read($event)" @wheel.prevent="wheel($event, l.row, 'max', l.row.value)" />
        </template>
      </div>
    </template>
    <details class="also">
      <summary><span class="dim">Cả món:</span> {{ also }}</summary>
      <div class="misc">
        <label v-if="draft.typeLine"><input v-model="draft.useType" type="checkbox" /> {{ draft.typeLine }}</label>
        <label v-for="r in empties" :key="r.key"><input v-model="r.enabled" type="checkbox" /> {{ r.text }}</label>
        <span v-for="m in misc" :key="m.label">
          <label><input v-model="m.f.on" type="checkbox" /> {{ m.label }}</label>
          <input class="n" type="number" :aria-label="m.label + ' tối thiểu'" :value="m.f.min ?? ''" @input="m.f.min = read($event)" @wheel.prevent="wheel($event, m.f, 'min', null)" />
        </span>
        <label>Corrupted
          <select v-model="corrupted"><option value="any">Bất kỳ</option><option value="yes">Có</option><option value="no">Không</option></select>
        </label>
      </div>
    </details>
  </section>
</template>

<style scoped>
.r { display: grid; grid-template-columns: 34px minmax(0, 1fr) 52px 52px; align-items: center; gap: 0 var(--s2); min-height: 32px; margin: 0 calc(-1 * var(--s2)) 2px; padding: var(--s1) var(--s2); border-radius: var(--rs); cursor: pointer; }
.r:hover { background: var(--raise); }
.r.on { background: var(--pick-bg); box-shadow: inset 3px 0 0 var(--pick); }
.r.dead { cursor: default; }
.b { display: block; }
.bd { min-height: var(--ctl); width: 100%; padding: 0; border: 0; background: transparent; color: var(--dim); font-weight: 600; text-align: left; }
.bd.prefix { color: var(--prefix); }
.bd.suffix { color: var(--suffix); }
/* Chữ nằm giữa như trong game; ô min, max chỉ có ở dòng đang chọn nên chừa sẵn chỗ hai bên. */
.tx { text-align: center; overflow-wrap: anywhere; }
.en { color: var(--mod); }
.r.on .en { color: var(--text); }
.r.dead .en { color: var(--dim); }
.sep { height: 1px; margin: var(--s2) 0; background: linear-gradient(90deg, transparent, var(--rule), transparent); }
.n { width: 52px; padding: 2px 4px; text-align: center; appearance: textfield; }
.n::-webkit-inner-spin-button { display: none; }
.ti { margin-top: var(--s1); }
.ti td { padding: 1px var(--s2) 1px 0; border: 0; color: var(--dim); }
.ti .me td { color: var(--gold); }
.also { margin-top: var(--s2); }
.misc { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s4); padding-top: var(--s1); }
.misc label, .misc > span { display: inline-flex; align-items: center; gap: var(--s2); min-height: var(--ctl); }
.misc select { width: auto; }
</style>
