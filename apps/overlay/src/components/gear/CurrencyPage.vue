<script setup lang="ts">
// Đồ → Currency: bảng giá poe.ninja để tra nhanh, và tìm rune, unique theo hiệu ứng. Một nút lấy lại mọi giá.
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api, type PriceList } from "../../api";
import { currencyView } from "../../nav";
import { since } from "../../price";
import { refreshing, refreshPrices } from "../../ratesStore";
import { useVisited } from "../../visited";
import Segmented from "../ui/Segmented.vue";
import EffectsPage from "./EffectsPage.vue";
import PriceTable from "./PriceTable.vue";

const props = defineProps<{ active: boolean }>();
const VIEWS = [{ id: "prices", label: "Bảng giá" }, { id: "effects", label: "Tìm theo hiệu ứng" }];
const seen = useVisited(() => (props.active ? currencyView.value : null));

const list = shallowRef<PriceList | null>(null);
const now = ref(Date.now());
async function load() {
  list.value = await api.priceList().catch(() => list.value ?? { items: [], at: null });
  now.value = Date.now();
}
let timer = 0;
let off: (() => void) | undefined;
onMounted(() => {
  void load();
  void listen("rates-changed", load).then((u) => (off = u));
  timer = window.setInterval(() => (now.value = Date.now()), 60_000);
});
onUnmounted(() => { window.clearInterval(timer); off?.(); });
watch(() => props.active, (a) => { if (a) void load(); });
const step = computed(() => refreshing.value && (refreshing.value.total ? `Đang lấy ${refreshing.value.done}/${refreshing.value.total}…` : "Đang lấy giá…"));
// Giá hiện dần theo từng nhóm vừa lấy xong.
watch(() => refreshing.value?.done, (d) => { if (d && props.active) void load(); });
</script>

<template>
  <div class="cp">
    <div class="top">
      <Segmented v-model="currencyView" tabs :items="VIEWS" label="Phần của Currency" />
      <span v-if="list?.at" class="dim r">Giá poe.ninja, lấy {{ since(list.at, now) }} trước</span>
      <button type="button" :class="{ r: !list?.at, primary: list && !list.at }" :disabled="!!refreshing" title="Lấy lại giá mọi currency và unique, khoảng một phút" @click="refreshPrices">{{ step || "Lấy giá mới" }}</button>
    </div>
    <PriceTable v-if="seen.has('prices')" v-show="currencyView === 'prices'" :list="list" :active="active && currencyView === 'prices'" />
    <EffectsPage v-if="seen.has('effects')" v-show="currencyView === 'effects'" :active="active && currencyView === 'effects'" />
  </div>
</template>

<style scoped>
.cp { display: flex; flex-direction: column; gap: var(--s3); }
.top { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s3); }
.r { margin-left: auto; }
</style>
