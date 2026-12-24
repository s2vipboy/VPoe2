<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { api, fmtNum } from "../../api";
import { countListings, shortCur } from "../../price";
import IconBtn from "../ui/IconBtn.vue";
import ListingRow from "./ListingRow.vue";
import type { Price } from "./usePrice";

const props = defineProps<{ p: Price; label: string }>();

const now = ref(Date.now());
let timer = 0;
onMounted(() => (timer = window.setInterval(() => (now.value = Date.now()), 15000)));
onUnmounted(() => window.clearInterval(timer));

const watched = ref(false);
watch(() => props.p.result, () => {
  watched.value = false;
  now.value = Date.now();
});
async function follow() {
  const r = props.p.result;
  if (!r) return;
  try {
    await api.watchAdd(props.label, r.draft);
    watched.value = true;
  } catch (e) {
    props.p.fail(e);
  }
}
const fmt = (x: { amount: number; currency: string }) => `${fmtNum(x.amount, 2)} ${shortCur(x.currency)}`;
</script>

<template>
  <div>
    <div v-if="p.err" class="errbox" role="alert">{{ p.wait > 0 ? `Chợ yêu cầu chờ ${p.wait} giây` : p.err }}</div>
    <template v-if="p.result">
      <div class="sum">
        <span v-if="p.result.cheapest">Rẻ nhất <b>{{ fmt(p.result.cheapest) }}</b></span>
        <span v-if="p.result.median" class="dim">Trung vị {{ fmt(p.result.median) }}</span>
        <span class="dim" :title="p.result.league">{{ countListings(p.result.total) }}</span>
        <span class="right"><IconBtn icon="external" tip="Mở trên chợ" @click="p.openMarket()" /></span>
      </div>
      <div v-if="!p.listings.length" class="dim">Không có tin nào khớp. Mở Bộ lọc, bỏ bớt tick hoặc chọn Chỉ base.</div>
      <ListingRow v-for="l in p.listings" :key="l.id" :l="l" :p="p" :now="now" />
      <div class="acts">
        <button v-if="p.fetched < p.result.ids.length" type="button" :disabled="p.moreBusy || p.wait > 0" @click="p.more()">
          {{ p.moreBusy ? "Đang lấy…" : "Xem thêm 10 tin" }}
        </button>
        <button type="button" :disabled="watched" @click="follow">{{ watched ? "Đã theo dõi, xem ở Chợ" : "Theo dõi giá" }}</button>
      </div>
      <details v-if="p.result.unmatched.length" class="dim">
        <summary>{{ p.result.unmatched.length }} dòng không tìm theo được</summary>
        <div v-for="(u, i) in p.result.unmatched" :key="i">{{ u }}</div>
      </details>
    </template>
  </div>
</template>

<style scoped>
.sum { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s3); margin: var(--s1) 0; }
.right { margin-left: auto; }
.acts { display: flex; gap: var(--s2); margin: var(--s2) 0; flex-wrap: wrap; }
</style>
