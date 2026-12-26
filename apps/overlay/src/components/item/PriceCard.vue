<script setup lang="ts">
// Giá thường gặp: con số to nhất của lượt tìm và khoảng giá (spec 36 §2).
import { computed } from "vue";
import { fmtEx } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { curName, nice, shortCur } from "../../price";
import { divineEx } from "../../ratesStore";
import type { Price } from "./usePrice";

const props = defineProps<{ p: Price }>();
const e = computed(() => props.p.est);
const money = (v: number) => nice(v, e.value!.unit, divineEx.value);
const mid = computed(() => money(e.value!.mid));
const icon = computed(() => currencyIcon(curName(mid.value.currency)));
const range = computed(() => {
  const [a, b] = [money(e.value!.low), money(e.value!.high)];
  const unit = (m: { currency: string }) => shortCur(m.currency);
  if (a.amount === b.amount && a.currency === b.currency) return `${fmtEx(a.amount)} ${unit(a)}`;
  return a.currency === b.currency ? `${fmtEx(a.amount)} đến ${fmtEx(b.amount)} ${unit(b)}` : `${fmtEx(a.amount)} ${unit(a)} đến ${fmtEx(b.amount)} ${unit(b)}`;
});
const say = (v: number) => { const m = money(v); return `${fmtEx(m.amount)} ${shortCur(m.currency)}`; };
</script>

<template>
  <section v-if="e" aria-label="Giá thường gặp" title="Giá giữa của 5 giá rẻ nhất, mỗi người bán tính một giá, quy đổi theo tỉ giá poe.ninja.">
    <div class="ln">
      <b class="big">{{ fmtEx(mid.amount) }}</b>
      <img v-if="icon" :src="icon" :alt="shortCur(mid.currency)" /><span v-else>{{ shortCur(mid.currency) }}</span>
      <span class="dim">thường từ {{ range }}</span>
      <span class="dim who">{{ e.sellers }} người bán</span>
    </div>
    <div v-if="e.trust === 'low'" class="amber">Ít tin hoặc giá chênh nhiều, xem từng tin trước khi đặt giá.</div>
    <div v-if="e.bait != null" class="dim">Đã bỏ tin {{ say(e.bait) }}: rẻ bất thường, có thể là tin mồi.</div>
  </section>
</template>

<style scoped>
.ln { display: flex; align-items: center; gap: var(--s2); }
.ln img { width: 28px; height: 28px; object-fit: contain; }
.big { color: var(--gold); font-size: var(--fs-xl); }
.who { margin-left: auto; white-space: nowrap; }
.amber { color: var(--amber); }
</style>
