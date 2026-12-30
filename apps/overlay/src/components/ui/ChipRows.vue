<script setup lang="ts">
// Hàng tên notable, keystone: tối đa hai hàng nguyên, còn lại sau nút "Xem đủ". Không cắt ngang chữ.
import { nextTick, onMounted, onUnmounted, ref, watch } from "vue";

export interface Chip { id: string; name: string; keystone?: boolean; color?: string; /** viền quanh chấm màu */ ring?: string; title?: string; note?: string }
const props = defineProps<{ items: Chip[] }>();
defineEmits<{ (e: "pick", id: string, keyboard: boolean): void }>();

const ROWS = 2;
const box = ref<HTMLElement | null>(null);
const all = ref(false);
const limit = ref(Infinity);

/** Hàng thứ mấy của từng phần tử con, theo mép trên. */
function rows(): number[] {
  const tops: number[] = [];
  return [...(box.value?.children ?? [])].map((e) => {
    const t = (e as HTMLElement).offsetTop;
    if (!tops.includes(t)) tops.push(t);
    return tops.indexOf(t);
  });
}
async function measure() {
  if (!box.value?.offsetWidth || all.value) return;
  limit.value = Infinity;
  await nextTick();
  const over = rows().findIndex((x) => x >= ROWS);
  if (over < 0) return;
  // Bớt dần cho tới khi nút "Xem đủ" cũng nằm trong hai hàng.
  for (let n = over; n > 0; n--) {
    limit.value = n;
    await nextTick();
    if (Math.max(...rows()) < ROWS) return;
  }
}
let width = 0;
const ro = new ResizeObserver(() => {
  const w = box.value?.offsetWidth ?? 0;
  if (w !== width) {
    width = w;
    void measure();
  }
});
onMounted(() => { if (box.value) ro.observe(box.value); });
onUnmounted(() => ro.disconnect());
watch(() => props.items, () => void nextTick(measure));
async function toggle() {
  all.value = !all.value;
  if (!all.value) await measure();
}
</script>

<template>
  <div ref="box" class="nc">
    <button v-for="c in all ? items : items.slice(0, limit)" :key="c.id" type="button" :class="{ ks: c.keystone }" :title="c.title" @click="$emit('pick', c.id, $event.detail === 0)">
      <i v-if="c.color" :style="{ background: c.color, outline: c.ring ? `2px solid ${c.ring}` : undefined }" />{{ c.name }}<span v-if="c.note" class="dim">{{ c.note }}</span>
    </button>
    <button v-if="all || limit < items.length" type="button" class="more" @click="toggle">{{ all ? "Thu gọn" : `Xem đủ ${items.length}` }}</button>
  </div>
</template>

<style scoped>
.nc { flex: none; position: relative; display: flex; flex-wrap: wrap; gap: var(--s1); max-height: 180px; overflow-y: auto; }
button { display: inline-flex; align-items: center; gap: 6px; padding: 0 var(--s2); font-weight: 400; color: var(--text); background: var(--cut); border-color: var(--border-soft); }
button:hover { background: var(--raise); }
i { width: 8px; height: 8px; border-radius: 50%; }
.ks, .more { color: var(--gold); }
.more { background: transparent; border-color: transparent; }
</style>
