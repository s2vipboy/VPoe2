<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { api } from "../../api";
import PriceCard from "../item/PriceCard.vue";
import type { Price } from "../item/usePrice";
import Empty from "../ui/Empty.vue";
import Notice from "../ui/Notice.vue";
import ListingCard from "./ListingCard.vue";

const props = defineProps<{ p: Price; label: string }>();

const now = ref(Date.now());
let timer = 0;
onMounted(() => (timer = window.setInterval(() => (now.value = Date.now()), 15000)));
onUnmounted(() => window.clearInterval(timer));

const saved = ref(false);
watch(() => props.p.result, () => { saved.value = false; now.value = Date.now(); });
async function save() {
  const r = props.p.result;
  if (!r) return;
  try {
    await api.watchAdd(props.label, r.draft);
    saved.value = true;
  } catch (e) {
    props.p.fail(e);
  }
}
</script>

<template>
  <div class="rs">
    <Notice v-if="p.err" kind="error">{{ p.wait > 0 ? `Chợ yêu cầu chờ ${p.wait} giây` : p.err }}</Notice>
    <div v-if="p.busy" class="dim state" role="status">Đang tìm…</div>
    <template v-else-if="p.result">
      <PriceCard class="pane" :p="p" />
      <div class="sum">
        <button type="button" :disabled="saved" @click="save">{{ saved ? "Đã lưu" : "Lưu tìm kiếm" }}</button>
        <button type="button" @click="p.openMarket()">Mở trên chợ</button>
      </div>
      <Empty v-if="!p.listings.length" text="Không có tin nào khớp. Bỏ bớt bộ lọc rồi tìm lại."><span /></Empty>
      <ListingCard v-for="l in p.listings" :key="l.id" :l="l" :p="p" :now="now" />
      <button v-if="p.fetched < p.result.ids.length" type="button" class="more" :disabled="p.moreBusy || p.wait > 0" @click="p.more()">
        {{ p.moreBusy ? "Đang lấy…" : "Xem thêm 10 tin" }}
      </button>
    </template>
    <Empty v-else-if="!p.err" text="Chọn món hoặc chỉ số bên bộ lọc rồi bấm Tìm."><span /></Empty>
  </div>
</template>

<style scoped>
.rs { display: flex; flex-direction: column; gap: var(--s2); }
.rs > .pane { padding: var(--s2) var(--s3); }
.state { padding: var(--s4); text-align: center; }
.sum { display: flex; flex-wrap: wrap; gap: var(--s2); }
</style>
