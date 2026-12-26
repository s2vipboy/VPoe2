<script setup lang="ts">
// Đang ở trong map: lưu ý của map, các lượt trước, mod đáng lo của Waystone soi gần nhất.
import { computed, onMounted, onUnmounted, ref } from "vue";
import type { JournalRun } from "../../api";
import { lastWaystone, WAYSTONE_KEY } from "../../death";
import { mapFacts, mapHistory } from "../../endgame";
import { duration } from "../../journal";
import Ago from "../ui/Ago.vue";
import Pill from "../ui/Pill.vue";

const props = defineProps<{ zone: string; code: string; map: boolean; /** null = chưa đọc được log */ runs: JournalRun[] | null }>();
const facts = computed(() => mapFacts(props.zone));
const past = computed(() => (props.runs ? mapHistory(props.runs, props.code) : null));

const seen = ref(lastWaystone());
const onStore = (e: StorageEvent) => { if (e.key === WAYSTONE_KEY) seen.value = lastWaystone(); };
onMounted(() => window.addEventListener("storage", onStore));
onUnmounted(() => window.removeEventListener("storage", onStore));
const skips = computed(() => seen.value?.skips ?? (seen.value?.verdict === "skip" ? 1 : 0));
</script>

<template>
  <section>
    <h3>{{ map ? "Map này" : "Vùng này" }}</h3>
    <div v-for="f in facts" :key="f.text" :class="{ low: f.warn }">{{ f.text }} <Pill v-if="f.low" color="var(--amber)">ít nguồn</Pill></div>
    <div v-if="past && past.runs" class="dim">
      Bạn đã chạy {{ past.runs }} lần, thường mất {{ duration(past.typical) }}, <span v-if="past.deaths" class="low">chết {{ past.deaths }} lần</span><template v-else>chưa chết lần nào</template>.
    </div>
    <div v-else-if="past" class="dim">Lần đầu bạn vào đây, theo Client.txt.</div>
  </section>
  <section v-if="map">
    <h3>Waystone bạn soi gần nhất</h3>
    <template v-if="seen">
      <div class="dim"><template v-if="seen.tier">Tier {{ seen.tier }}, </template><Ago :at="new Date(seen.at).toISOString()" />. Có thể không phải viên của map này.</div>
      <div v-for="(x, i) in seen.reasons" :key="x"><b :class="i < skips ? 'bad' : 'care'">{{ i < skips ? "Nguy hiểm" : "Cẩn thận" }}</b> {{ x }}</div>
      <div v-if="!seen.reasons.length">Không có mod đáng lo.</div>
      <div v-if="seen.reasons.length && seen.calm" class="dim">{{ seen.calm }} mod khác không đáng ngại.</div>
    </template>
    <div v-else class="dim">Chưa soi Waystone nào. Trỏ vào Waystone rồi bấm phím Kiểm giá trước khi vào map.</div>
  </section>
</template>

<style scoped>
.bad { color: var(--warn); }
.care { color: var(--amber); }
</style>
