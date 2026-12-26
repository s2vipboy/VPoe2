<script setup lang="ts">
// Instill: tìm passive theo tên hoặc hiệu ứng, hoặc đặt ba emotion đang có để xem ra gì.
import { computed, ref } from "vue";
import { fmtEx } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { byRecipe } from "../../craft/bench";
import data from "../../data/anoints.json";
import CraftPrice from "./CraftPrice.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import StatText from "../ui/StatText.vue";

interface Anoint { name: string; nodeId: number; recipe: string[]; stats: string[] }
const props = defineProps<{ prices: Record<string, number>; /** Passive build đang nhắm tới. */ goal: Set<number>; now: Set<number> }>();
const emit = defineEmits<{ (e: "done", name: string, ex: number | null): void }>();

const list = data.list as Anoint[];
const emotions = data.emotions as { short: string; name: string }[];
const full = new Map(emotions.map((e) => [e.short, e.name]));
const q = ref("");
const slots = ref<string[]>(["", "", ""]);
const open = ref("");
const cost = (a: Anoint) => {
  const xs = a.recipe.map((r) => props.prices[full.get(r) ?? r]);
  return xs.every((x) => x != null) ? xs.reduce((s, x) => s + x, 0) : null;
};
const SHOWN = 30;
const hits = computed(() => {
  const w = q.value.trim().toLowerCase();
  const by = slots.value.some(Boolean) ? byRecipe(list, slots.value.map((s) => s || null)) : list;
  const found = w ? by.filter((a) => a.name.toLowerCase().includes(w) || a.stats.some((s) => s.toLowerCase().includes(w))) : by;
  if (!w && by === list) return found.filter((a) => props.goal.has(a.nodeId) && !props.now.has(a.nodeId));
  return [...found.filter((a) => a.name.toLowerCase().startsWith(w)), ...found.filter((a) => !a.name.toLowerCase().startsWith(w))];
});
const tag = (a: Anoint) => (props.now.has(a.nodeId) ? "Nhân vật đã có passive này" : props.goal.has(a.nodeId) ? "Build có dùng passive này" : "");
</script>

<template>
  <div class="ip">
    <input :value="q" type="search" placeholder="Tên hoặc hiệu ứng của passive" aria-label="Tìm passive" @input="q = ($event.target as HTMLInputElement).value" />
    <div class="dim">Hoặc đặt 3 emotion đang có, đúng thứ tự</div>
    <div class="em">
      <select v-for="i in 3" :key="i" v-model="slots[i - 1]" :aria-label="`Emotion ${i}`">
        <option value="">{{ i }}. trống</option>
        <option v-for="e in emotions" :key="e.short" :value="e.short">{{ e.short }}</option>
      </select>
    </div>
    <div v-if="!hits.length" class="dim">{{ q.trim() || slots.some(Boolean) ? "Không có passive nào khớp." : `Gõ tên hoặc hiệu ứng để tìm trong ${data.list.length} passive.` }}</div>
    <div v-else-if="!q.trim() && !slots.some(Boolean)" class="dim">Passive build có mà nhân vật chưa có:</div>
    <div v-for="a in hits.slice(0, SHOWN)" :key="a.nodeId" class="an" :class="{ on: open === a.name }">
      <button type="button" class="hd" :aria-expanded="open === a.name" @click="open = open === a.name ? '' : a.name">
        <b>{{ a.name }}</b><span class="pr">{{ cost(a) != null ? `${fmtEx(cost(a)!)} Ex` : "chưa có giá" }}</span>
      </button>
      <div class="st"><StatText v-for="(s, i) in a.stats" :key="i" class="l" :text="s" tip /></div>
      <template v-if="open === a.name">
        <div class="rc"><span v-for="(r, i) in a.recipe" :key="i" :title="full.get(r)"><ItemIcon :src="currencyIcon(full.get(r))" :size="20" /><span>{{ r }}<br /><CraftPrice v-if="prices[full.get(r) ?? r] != null" :name="full.get(r) ?? r" :prices="prices" /><span v-else class="dim">?</span></span></span></div>
        <div class="ft"><span class="ok">{{ tag(a) }}</span><button type="button" class="primary" @click="emit('done', a.name, cost(a))">Thêm bước này</button></div>
      </template>
    </div>
    <div v-if="hits.length > SHOWN" class="dim">Còn {{ hits.length - SHOWN }} passive, gõ rõ hơn để thấy.</div>
  </div>
</template>

<style scoped>
.ip { display: flex; flex-direction: column; gap: var(--s2); }
.em { display: grid; grid-template-columns: repeat(auto-fit, minmax(100px, 1fr)); gap: var(--s2); }
.an { padding: var(--s2) var(--s3); border: 1px solid transparent; border-radius: var(--rs); background: var(--raise); }
.an.on { border-color: var(--rule); background: var(--amber-bg); }
.hd { display: flex; justify-content: space-between; gap: var(--s2); width: 100%; min-height: 24px; padding: 0; text-align: left; background: transparent; border: 0; }
.pr { color: var(--gold); font-weight: 400; white-space: nowrap; }
.st { color: var(--mod); }
.l { display: block; }
.rc { display: grid; grid-template-columns: repeat(auto-fit, minmax(100px, 1fr)); gap: var(--s2); margin: var(--s2) 0; }
.rc > span { display: flex; align-items: center; gap: var(--s1); padding: var(--s1); background: var(--well); border-radius: var(--rs); }
.ft { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); }
</style>
