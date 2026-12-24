<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { api, fmtEx, fmtNum, type CurrencyQuote, type ParsedItem } from "../../api";
import { ago } from "../../time";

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
  <div>
    <div v-if="busy && !quote" class="dim">Đang lấy giá…</div>
    <div v-if="err" class="errbox">{{ err }}</div>
    <div v-if="quote" class="q">
      <img v-if="quote.image" :src="quote.image" alt="" />
      <div>
        <template v-if="quote.unitExalted != null">
          <div>1 viên ≈ <b>{{ fmtEx(quote.unitExalted) }} Ex</b><span v-if="perDivine != null" class="pd">· 1 Divine ≈ {{ fmtNum(perDivine, perDivine < 10 ? 1 : 0) }} viên</span><template v-else-if="quote.divineExalted"> ≈ {{ fmtNum(quote.unitExalted / quote.divineExalted, 2) }} Divine</template></div>
          <div v-if="stack > 1">Cả chồng {{ stack }} ≈ <b>{{ fmtEx(quote.unitExalted * stack) }} Ex</b><template v-if="quote.divineExalted"> ≈ {{ fmtNum((quote.unitExalted * stack) / quote.divineExalted, 2) }} Divine</template></div>
        </template>
        <div v-else class="dim">Không đủ tin đáng tin để định giá.</div>
        <div class="dim src">
          <template v-if="quote.at">{{ ago(quote.at) }} · </template>{{ quote.source === "ninja" ? "poe.ninja" : `${quote.samples} mẫu` }}<template v-if="quote.fromCache"> · từ cache</template>
        </div>
        <div v-if="quote.thin" class="dim src">Loại này ít người đổi, giá dễ lệch.</div>
      </div>
    </div>
    <div class="acts">
      <button type="button" :disabled="busy" @click="load(true)">{{ busy ? "Đang cập nhật…" : "Cập nhật giá" }}</button>
      <button type="button" class="primary" @click="emit('add')">Thêm vào kho<template v-if="stack > 1"> (+{{ stack }})</template></button>
    </div>
  </div>
</template>

<style scoped>
.pd { margin-left: 0.35em; }
.q { display: flex; align-items: center; gap: var(--s2); margin-bottom: var(--s2); }
.q img { width: 36px; height: 36px; object-fit: contain; }
.src { font-size: var(--fs-s); }
.acts { display: flex; gap: var(--s2); flex-wrap: wrap; }
</style>
