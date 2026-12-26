<script setup lang="ts">
// Một món từ PoB XML, vẽ như tooltip trong game: tên, base, chỉ số, rồi từng dòng mod theo màu của loại mod.
import { computed } from "vue";
import type { GearItem } from "../../api";
import { slotLabel } from "../../character";
import { baseOf } from "../../itemArt";
import { rarityColor } from "../../rarity";
import StatText from "../ui/StatText.vue";

const props = defineProps<{ item: GearItem }>();
const base = computed(() => { const b = props.item.base ?? baseOf(props.item.name); return b === props.item.name ? null : b; });
/** Trước đường kẻ: thứ có sẵn trên món; sau: mod của món. */
const groups = computed(() => {
  const own = (m: GearItem["mods"][number]) => !["rune", "enchant", "implicit"].includes(m.kind);
  return [props.item.mods.filter((m) => !own(m)), props.item.mods.filter(own)].filter((l) => l.length);
});
const runes = computed(() => {
  const n = new Map<string, number>();
  for (const r of props.item.runes) n.set(r, (n.get(r) ?? 0) + 1);
  const free = props.item.sockets - props.item.runes.length;
  return [...[...n].map(([r, k]) => (k > 1 ? `${r} ×${k}` : r)), free > 0 && `${free} ổ trống`].filter(Boolean).join(", ");
});
const facts = computed(() => {
  const g = props.item;
  return [slotLabel(g.slot), g.itemLevel && `ilvl ${g.itemLevel}`, g.quality && `Quality +${g.quality}%`, g.reqLevel && `Level ${g.reqLevel}`].filter(Boolean).join(", ");
});
</script>

<template>
  <article class="gc" :style="{ '--rc': rarityColor(item.rarity) ?? 'var(--text)' }">
    <header><b>{{ item.name }}</b><div v-if="base">{{ base }}</div></header>
    <div v-if="item.props.length"><div v-for="[k, v] in item.props" :key="k"><span class="dim">{{ k }}:</span> <b>{{ v }}</b></div></div>
    <div v-for="(l, i) in groups" :key="i"><div v-for="(m, j) in l" :key="j" :class="m.kind"><StatText :text="m.text" /></div></div>
    <div class="dim">{{ facts }}<div v-if="runes">{{ runes }}</div><div v-if="item.corrupted" class="low">Corrupted</div></div>
  </article>
</template>

<style scoped>
.gc { text-align: center; overflow-wrap: anywhere; }
.gc > * { padding: var(--s2) 0; }
.gc > * + * { border-top: 1px solid var(--border-soft); }
.gc > :first-child { padding-top: 0; }
.gc > :last-child { padding-bottom: 0; }
header { color: var(--rc); }
header b { font-size: var(--fs-h); }
.explicit { color: var(--mod); }
.implicit { color: var(--text); }
.rune, .enchant, .crafted { color: var(--m-crafted); }
.fractured { color: var(--m-fractured); }
.desecrated { color: var(--m-desecrated); }
</style>
