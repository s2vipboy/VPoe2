<script setup lang="ts">
// Gắn rune, soul core, idol vào socket: chỉ liệt kê thứ hợp loại đồ, kèm giá.
import { computed, onMounted, ref, shallowRef } from "vue";
import { api, type EffectCatalog } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { runeSlots, type BItem } from "../../craft/bench";
import CraftPrice from "./CraftPrice.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import StatText from "../ui/StatText.vue";

const props = defineProps<{ item: BItem; prices: Record<string, number> }>();
const emit = defineEmits<{ (e: "done", name: string, lines: string[], ex: number | null): void }>();
const data = shallowRef<EffectCatalog | null>(null);
const err = ref<string | null>(null);
const q = ref("");
onMounted(() => api.effectCatalog().then((c) => (data.value = c), (e) => (err.value = String(e))));
const price = computed<Record<string, number>>(() => ({ ...Object.fromEntries((data.value?.items ?? []).flatMap((i) => (i.ex != null ? [[i.name, i.ex]] : []))), ...props.prices }));
const SHOWN = 40;
const rows = computed(() => {
  const ok = new Set(runeSlots(props.item.itemClass)), w = q.value.trim().toLowerCase();
  return (data.value?.items ?? []).filter((i) => i.kind !== "Unique" && i.level <= props.item.ilvl).flatMap((i) => {
    const g = i.effects.find((e) => ok.has(e.slot));
    return g && `${i.name} ${g.lines.join(" ")}`.toLowerCase().includes(w) ? [{ name: i.name, lines: g.lines }] : [];
  });
});
</script>

<template>
  <div class="rp">
    <input :value="q" type="search" placeholder="Tên hoặc hiệu ứng" aria-label="Tìm rune" @input="q = ($event.target as HTMLInputElement).value" />
    <div v-if="item.runes.length >= item.sockets" class="dim">Mọi socket đã có rune: gắn viên mới sẽ thay viên đầu.</div>
    <div v-if="err" class="error">{{ err }}</div>
    <div v-else-if="!data" class="dim">Đang đọc dữ liệu…</div>
    <div v-else-if="!rows.length" class="dim">Không có rune nào khớp.</div>
    <button v-for="r in rows.slice(0, SHOWN)" :key="r.name" type="button" class="rw" @click="emit('done', r.name, r.lines, price[r.name] ?? null)">
      <ItemIcon :src="currencyIcon(r.name)" :size="28" />
      <span><b class="cur-name">{{ r.name }}</b><StatText v-for="(l, i) in r.lines" :key="i" class="l" :text="l" tip /></span>
      <CraftPrice :name="r.name" :prices="price" />
    </button>
    <div v-if="rows.length > SHOWN" class="dim">Còn {{ rows.length - SHOWN }} viên, gõ rõ hơn để thấy.</div>
  </div>
</template>

<style scoped>
.rp { display: flex; flex-direction: column; gap: var(--s2); }
.rw { display: grid; grid-template-columns: 28px minmax(0, 1fr) auto; align-items: center; gap: var(--s3); padding: var(--s1) var(--s2); text-align: left; font-weight: 400; background: var(--raise); }
.l { display: block; }
</style>
