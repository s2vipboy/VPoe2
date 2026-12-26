<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { api, fmtEx, fmtNum, type CurrencyQuote, type ParsedItem } from "../../api";
import { ago } from "../../time";
import IconBtn from "../ui/IconBtn.vue";

const props = defineProps<{ item: ParsedItem; seq: number }>();
const emit = defineEmits<{ (e: "value", stackEx: number | null): void; (e: "add"): void }>();

const quote = ref<CurrencyQuote | null>(null);
const busy = ref(false);
const err = ref<string | null>(null);
const stack = computed(() => props.item.stackSize?.[0] ?? 1);
/** Loại rẻ hơn Divine: hiện "1 Divine đổi được bao nhiêu viên" như bảng đổi trong game. */
const perDivine = computed(() => {
  const u = quote.value?.unitExalted, d = quote.value?.divineExalted;
  return u && d && u < d ? d / u : null;
});
let seq = 0;

async function load(force: boolean) {
  const my = ++seq;
  if (!force) quote.value = null;
  err.value = null;
  const name = props.item.name ?? props.item.baseType;
  if (!name) return;
  busy.value = true;
  try {
    const q = await api.currencyQuote(name, force);
    if (my === seq) quote.value = q;
  } catch (e) {
    if (my === seq) err.value = String(e);
  } finally {
    if (my === seq) busy.value = false;
  }
}
watch(() => props.seq, () => void load(false), { immediate: true });
watch(quote, (q) => emit("value", q?.unitExalted != null ? q.unitExalted * stack.value : null), { immediate: true });
</script>

<template>
  <section>
    <div v-if="busy && !quote" class="dim">Đang lấy giá…</div>
    <div v-if="err" class="errbox">{{ err }}</div>
    <template v-if="quote">
      <div v-if="quote.unitExalted != null" class="ln">
        <b class="big">{{ fmtEx(quote.unitExalted) }} Ex</b><span class="dim">một viên</span>
        <span v-if="perDivine != null" class="dim">1 Divine đổi {{ fmtNum(perDivine, perDivine < 10 ? 1 : 0) }} viên</span>
        <span v-else-if="quote.divineExalted" class="dim">{{ fmtNum(quote.unitExalted / quote.divineExalted, 2) }} Divine</span>
      </div>
      <div v-else class="dim">Không đủ tin đáng tin để định giá.</div>
      <div v-if="stack > 1 && quote.unitExalted != null">Cả chồng {{ stack }}: <b>{{ fmtEx(quote.unitExalted * stack) }} Ex</b><span v-if="quote.divineExalted" class="dim"> ({{ fmtNum((quote.unitExalted * stack) / quote.divineExalted, 2) }} Divine)</span></div>
      <div v-if="quote.thin" class="amber">Loại này ít người đổi, giá dễ lệch.</div>
    </template>
    <div class="ln ft">
      <button type="button" @click="emit('add')">Thêm vào kho<template v-if="stack > 1"> (+{{ stack }})</template></button>
      <span v-if="quote?.at" class="dim at">{{ quote.source === "ninja" ? "poe.ninja" : `${quote.samples} mẫu` }}, {{ ago(quote.at) }}</span>
      <IconBtn icon="refresh" tip="Cập nhật giá" :disabled="busy" @click="load(true)" />
    </div>
  </section>
</template>

<style scoped>
.ln { display: flex; align-items: center; gap: var(--s2) var(--s3); flex-wrap: wrap; }
.big { color: var(--gold); font-size: var(--fs-xl); }
.amber { color: var(--amber); }
.ft { margin-top: var(--s2); }
.at { margin-left: auto; }
</style>
