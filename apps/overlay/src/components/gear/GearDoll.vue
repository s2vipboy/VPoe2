<script setup lang="ts">
// Đồ xếp như bảng trang bị trong game, rune nằm trong ổ. Rê chuột vào ô: thẻ món. Bấm: thẻ đứng yên.
import { computed, ref, shallowRef, watch } from "vue";
import type { GearItem } from "../../api";
import { gearProgress, sameItem, slotLabel, weaponSets, weaponSlot, type SetNo } from "../../character";
import Segmented from "../ui/Segmented.vue";
import GearSlot from "./GearSlot.vue";
import ItemTip from "./ItemTip.vue";

/** `other`: bộ đồ bên kia để so (build mục tiêu, hoặc đồ đang mặc). `partial`: mới biết vài ô. */
const props = defineProps<{ gear: GearItem[]; other: GearItem[] | null; mode: "now" | "goal"; partial?: boolean }>();

const set = ref<SetNo>(1);
const sets = computed(() => weaponSets(props.gear));
watch(sets, (s) => { if (!s.includes(set.value)) set.value = 1; });
const ROMAN = { 1: "I", 2: "II", 3: "III" };
const at = computed(() => new Map(props.gear.map((g) => [g.slot, g])));
/** Dấu tích chỉ cho đồ của build: món nào bạn đã có. */
const done = computed(() => (props.mode === "goal" && props.other ? gearProgress(props.gear, props.other).done : null));

const body = computed(() => [
  { slot: weaponSlot(1, set.value), area: "w" }, { slot: weaponSlot(2, set.value), area: "o" }, { slot: "Helmet", area: "h" }, { slot: "Amulet", area: "a" },
  { slot: "Body Armour", area: "b" }, { slot: "Ring 1", area: "l" }, { slot: "Ring 2", area: "r" }, { slot: "Gloves", area: "g" }, { slot: "Boots", area: "s" }, { slot: "Belt", area: "e" },
  ...(at.value.has("Ring 3") ? [{ slot: "Ring 3", area: "t" }] : []),
]);
/** Có chỗ cố định; Jewel và ô lạ (unique cho thêm ô) xếp nối sau Charm. */
const KNOWN = /^(Weapon [12]( Swap| Set 3)?|Helmet|Amulet|Body Armour|Ring [123]|Gloves|Boots|Belt|Flask [12]|Charm \d)$/;
const low = computed<{ slot: string; area?: string }[]>(() => {
  const n = Math.max(3, ...props.gear.map((g) => Number(/^Charm (\d)$/.exec(g.slot)?.[1] ?? 0)));
  return ["Flask 1", "Flask 2", ...Array.from({ length: n }, (_, i) => `Charm ${i + 1}`), ...props.gear.filter((g) => !KNOWN.test(g.slot)).map((g) => g.slot)].map((slot) => ({ slot }));
});
const say = (slot: string) => `${slotLabel(slot)}: ${at.value.get(slot)?.name ?? (props.partial ? "chưa nạp" : "trống")}`;

// ---- Thẻ món ----
const tip = shallowRef<{ slot: string; el: HTMLElement; pinned: boolean } | null>(null);
const shown = computed(() => (tip.value ? at.value.get(tip.value.slot) ?? null : null));
const twin = computed(() => {
  const g = shown.value;
  if (!g || !props.other) return null;
  // Jewel nằm ổ khác vẫn là cùng một viên.
  return (g.node != null ? props.other.find((x) => x.node != null && sameItem(x, g)) : null) ?? props.other.find((x) => x.slot === g.slot) ?? null;
});
watch(() => props.gear, () => { tip.value = null; });
watch(set, () => { tip.value = null; });
function over(slot: string, e: Event) {
  if (at.value.has(slot) && !tip.value?.pinned) tip.value = { slot, el: e.currentTarget as HTMLElement, pinned: false };
}
function out() {
  if (!tip.value?.pinned) tip.value = null;
}
function press(slot: string, e: Event) {
  if (!at.value.has(slot)) return;
  tip.value = tip.value?.pinned && tip.value.slot === slot ? null : { slot, el: e.currentTarget as HTMLElement, pinned: true };
}
</script>

<template>
  <div class="doll">
    <div class="top">
      <div class="ttl"><slot /></div>
      <Segmented v-if="sets.length > 1" tabs :model-value="String(set)" :items="sets.map((n) => ({ id: String(n), label: ROMAN[n] }))" label="Weapon Set" title="Weapon Set" @update:model-value="set = Number($event) as SetNo" />
    </div>
    <div v-for="(row, i) in [body, low]" :key="i" :class="i ? 'line' : 'grid'" :style="i ? { '--n': Math.max(7, Math.min(8, row.length)) } : undefined">
      <GearSlot
        v-for="c in row" :key="c.slot" :style="{ gridArea: c.area }" :item="at.get(c.slot) ?? null" :label="say(c.slot)" :wide="c.area === 'e'" :sel="tip?.pinned && tip.slot === c.slot" :done="done?.has(c.slot)"
        @mouseenter="over(c.slot, $event)" @mouseleave="out" @focus="over(c.slot, $event)" @blur="out" @click="press(c.slot, $event)"
      />
    </div>
    <ItemTip v-if="tip && shown" :item="shown" :twin="twin" :compare="!!other" :mode="mode" :anchor="tip.el" :pinned="tip.pinned" @close="tip = null" />
  </div>
</template>

<style scoped>
.doll { flex: 1; display: flex; flex-direction: column; gap: var(--s3); min-width: 0; }
.top { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--s2); }
.ttl { min-width: 0; }
.top :deep(.tabs) { gap: 0 var(--s3); }
.top :deep(.tabs button) { min-height: 24px; min-width: 16px; }
.grid {
  flex: 1 1 300px; min-height: 300px; max-height: 380px; display: grid; gap: var(--s1); grid-template-columns: 1.9fr 1fr 1.9fr 1fr 1.9fr; grid-template-rows: repeat(6, minmax(0, 1fr));
  grid-template-areas: "w . h . o" "w t h a o" "w l b r o" "g . b . s" "g . b . s" "g . e . s";
}
.line { display: grid; grid-template-columns: repeat(var(--n), minmax(0, 1fr)); grid-auto-rows: 40px; gap: var(--s1); margin-top: calc(var(--s1) - var(--s3)); }
</style>
