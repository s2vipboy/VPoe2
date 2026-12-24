<script setup lang="ts">
// Giá unique từ poe.ninja, hiện ngay khi Alt+E (giữ 12 giờ, không đụng chợ GGG).
import { computed, ref, watch } from "vue";
import { api, fmtEx, fmtNum, type ParsedItem, type UniqueQuote } from "../../api";
import { since } from "../../price";

const props = defineProps<{ item: ParsedItem; seq: number }>();
/** Chỉ báo giá khi chắc là đúng một unique. */
const emit = defineEmits<{ (e: "value", v: { ex: number; listings: number } | null): void }>();
const q = ref<UniqueQuote | null>(null);
const busy = ref(false);
const err = ref<string | null>(null);
let run = 0;

watch(() => props.seq, async () => {
  const my = ++run;
  q.value = err.value = null;
  busy.value = true;
  try {
    const it = props.item;
    const r = await api.uniquePrice(it.unidentified ? null : it.name ?? null, it.baseType ?? it.name ?? "", it.itemClass);
    if (my === run) q.value = r;
  } catch (e) {
    if (my === run) err.value = String(e);
  } finally {
    if (my === run) busy.value = false;
  }
}, { immediate: true });
const one = computed(() => (q.value?.matches.length === 1 ? q.value.matches[0] : null));
watch(one, (m) => emit("value", m && { ex: m.ex, listings: m.listings }));

const SHOW = 5;
const money = (ex: number) => {
  const d = q.value?.divine;
  return d && ex >= d ? `${fmtNum(ex / d, 1)} Divine (${fmtEx(ex)} Ex)` : `${fmtEx(ex)} Ex`;
};
const TIP = "Giá chung của unique này trên poe.ninja. Chưa tính roll và Corrupted của món bạn đang cầm: bấm Tìm giá để so món cùng roll.";
</script>

<template>
  <div class="uq">
    <div v-if="busy" class="dim">Đang lấy giá poe.ninja…</div>
    <template v-else-if="q">
      <div v-if="one" :title="TIP"><b class="big">≈ {{ money(one.ex) }}</b></div>
      <template v-else>
        <div>{{ item.unidentified ? "Chưa nhận dạng, có thể là:" : "Có nhiều bản cùng tên:" }}</div>
        <div v-for="m in q.matches.slice(0, SHOW)" :key="m.name + m.base" class="m"><span class="u">{{ m.name }}</span><b>≈ {{ money(m.ex) }}</b></div>
        <div v-if="q.matches.length > SHOW" class="dim">và {{ q.matches.length - SHOW }} unique rẻ hơn</div>
      </template>
      <div class="dim src" :title="TIP">poe.ninja<template v-if="one"> · {{ fmtNum(one.listings) }} tin</template> · {{ since(q.at) }} trước · chưa tính roll</div>
    </template>
    <div v-else class="dim">{{ err ? `Không lấy được giá poe.ninja: ${err}` : "poe.ninja chưa có giá unique này." }}</div>
  </div>
</template>

<style scoped>
.uq { margin-bottom: var(--s2); }
.big { font-size: var(--fs-xl); }
.m { display: flex; justify-content: space-between; gap: var(--s3); }
.u { color: var(--r-unique); }
.src { font-size: var(--fs-s); }
</style>
