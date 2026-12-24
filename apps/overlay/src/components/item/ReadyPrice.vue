<script setup lang="ts">
// Giá món mua sẵn có đủ các mod đang nhắm, để so với công craft. Mỗi lần bấm = 1 lượt tìm trên chợ.
import { ref, watch } from "vue";
import { api, fmtNum, type PriceResult } from "../../api";
import { countListings, shortCur } from "../../price";

const props = defineProps<{ itemClass: string; base: string; ilvl: number; lines: string[] }>();
const res = ref<PriceResult | null>(null);
const busy = ref(false);
const err = ref<string | null>(null);
let run = 0;
watch(() => JSON.stringify(props), () => {
  run++;
  res.value = err.value = null;
  busy.value = false;
});

async function find() {
  const my = ++run;
  busy.value = true;
  err.value = null;
  try {
    // Món Rare giả chỉ có các mod này, mỗi mod ở mức thấp nhất của tier.
    const low = props.lines.map((l) => l.replace(/\((-?[\d.]+)-[\d.]+\)/g, "$1"));
    const text = [`Item Class: ${props.itemClass}`, "Rarity: Rare", "Target", props.base, "--------", `Item Level: ${props.ilvl}`, "--------", ...low].join("\n");
    const draft = await api.priceDraft(text, "exact");
    draft.useType = false; // base nào cũng được, miễn cùng loại đồ và đủ mod
    // Đúng từng mod đang nhắm, không gộp thành "tổng kháng" như khi định giá món.
    draft.rows.forEach((r) => (r.enabled = r.tag !== "pseudo"));
    if (draft.unmatched.length || !draft.rows.some((r) => r.enabled)) throw `Chợ không lọc được: ${draft.unmatched.join("; ") || "các mod này"}`;
    const r = await api.priceCheck(text, "exact", draft);
    if (my === run) res.value = r;
  } catch (e) {
    if (my === run) err.value = String(e);
  } finally {
    if (my === run) busy.value = false;
  }
}
const money = (x: { amount: number; currency: string }) => `${fmtNum(x.amount, 2)} ${shortCur(x.currency)}`;
</script>

<template>
  <span class="rp">
    <button type="button" :disabled="busy || !lines.length" title="Tìm trên chợ món cùng loại đã có đủ các mod này (1 lượt tìm)" @click="find">{{ busy ? "Đang tìm…" : "Giá mua sẵn" }}</button>
    <span v-if="err" class="down">{{ err }}</span>
    <template v-else-if="res">
      <span v-if="res.cheapest">Rẻ nhất <b>{{ money(res.cheapest) }}</b> · {{ countListings(res.total) }}</span>
      <span v-else>Chưa ai bán món đủ các mod này</span>
      <button type="button" @click="api.openMarket(res.url).catch((e) => (err = String(e)))">Mở trên chợ</button>
    </template>
  </span>
</template>

<style scoped>
.rp { display: inline-flex; flex-wrap: wrap; align-items: center; gap: var(--s2); }
</style>
