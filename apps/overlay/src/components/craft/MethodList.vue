<script setup lang="ts">
// Các cách craft dùng được cho món này, chia nhóm, có ô tìm. Cách không dùng được thì mờ và nói lý do.
import { computed, ref } from "vue";
import { currencyIcon } from "../../currencyIcons";
import { ARTIFICER, blocked, bonesFor, classKey, essencesFor, maxSockets, omensFor, ORBS, qualityFor, type BItem, type Method } from "../../craft/bench";
import CraftPrice from "./CraftPrice.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import Segmented from "../ui/Segmented.vue";

const props = defineProps<{ item: BItem; prices: Record<string, number> }>();
const emit = defineEmits<{ (e: "pick", m: Method, omen?: string): void }>();

const RUNE: Method = { id: "Rune", group: "socket", kind: "rune", does: "Gắn rune, soul core hoặc idol vào socket" };
const INSTILL: Method = { id: "Instill", group: "instill", kind: "instill", does: "Ba emotion cho Amulet một passive" };
const q = ref("");
const tab = ref("orb");
const hasSocket = computed(() => maxSockets(props.item.itemClass) > 0 || props.item.sockets > 0);
const amulet = computed(() => classKey(props.item.itemClass) === "Amulets");
const tabs = computed(() => [
  { id: "orb", label: "Orb" }, { id: "omen", label: "Omen" }, { id: "essence", label: "Essence" }, { id: "bone", label: "Desecrate" },
  ...(amulet.value ? [{ id: "more", label: "Instill" }] : hasSocket.value ? [{ id: "more", label: "Socket" }] : []),
]);
const all = computed<Method[]>(() => [
  ...ORBS, ...essencesFor(props.item.itemClass), ...bonesFor(props.item.itemClass), ...qualityFor(props.item.itemClass),
  ...(hasSocket.value ? [ARTIFICER, RUNE] : []), ...(amulet.value ? [INSTILL] : []),
]);
interface Row { key: string; name: string; does: string; m: Method; omen?: string; why: string | null }
/** Mỗi omen một dòng, kèm orb rẻ nhất dùng được với nó. */
const omenRows = computed<Row[]>(() => all.value.filter((m) => !/^(Greater|Perfect|Ancient|Gnawed) /.test(m.id) || m.kind === "perfect").flatMap((m) =>
  omensFor(m, props.item.itemClass).map((o) => ({ key: o.id, name: o.id, does: `${m.kind === "perfect" ? "Perfect Essence" : m.id}: ${o.does}`, m, omen: o.id, why: blocked(props.item, m) })))
  .filter((r, i, xs) => xs.findIndex((x) => x.key === r.key) === i));
const rows = computed<Row[]>(() => {
  const w = q.value.trim().toLowerCase();
  const methods = all.value.map((m) => ({ key: m.id, name: m.id, does: m.floor ? `Mod mới từ level ${m.floor}` : m.does, m, why: blocked(props.item, m) }));
  const list: Row[] = w ? [...methods, ...omenRows.value].filter((r) => `${r.name} ${r.does}`.toLowerCase().includes(w)) : tab.value === "omen" ? omenRows.value : methods.filter((r) => (tab.value === "more" ? !["orb", "essence", "bone"].includes(r.m.group) : r.m.group === tab.value));
  return [...list.filter((r) => !r.why), ...list.filter((r) => r.why)];
});
</script>

<template>
  <div class="ml">
    <input :value="q" type="search" placeholder="Tìm orb, omen, essence" aria-label="Tìm cách craft" @input="q = ($event.target as HTMLInputElement).value" />
    <Segmented v-if="!q.trim()" v-model="tab" tabs :items="tabs" label="Nhóm cách craft" />
    <div v-if="!rows.length" class="dim">Không có cách nào khớp.</div>
    <button v-for="r in rows" :key="r.key" type="button" class="mt" :disabled="!!r.why" @click="emit('pick', r.m, r.omen)">
      <ItemIcon :src="currencyIcon(r.name)" :size="28" />
      <span class="t"><b>{{ r.name }}</b><span class="dim d">{{ r.why ?? r.does }}</span></span>
      <CraftPrice v-if="r.m.kind !== 'rune' && r.m.kind !== 'instill'" :name="r.name" :prices="prices" />
    </button>
  </div>
</template>

<style scoped>
.ml { display: flex; flex-direction: column; align-items: stretch; gap: 0; }
.ml > :deep(.tabs) { margin: var(--s1) 0; }
.mt { display: grid; grid-template-columns: 28px minmax(0, 1fr) auto; align-items: center; gap: var(--s3); min-height: 48px; padding: var(--s1) var(--s2); text-align: left; font-weight: 400; background: transparent; border: 0; border-top: 1px solid var(--border-faint); border-radius: 0; }
.mt:hover:not(:disabled) { background: var(--up); border-color: var(--border-faint); }
.d { display: block; }
</style>
