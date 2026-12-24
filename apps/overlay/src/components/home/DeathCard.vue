<script setup lang="ts">
// Lần chết gần nhất: chỗ yếu của build và mod waystone vừa soi. Không nói đòn nào giết vì log không ghi.
import { computed, onMounted, ref, watch } from "vue";
import type { SessionEvent } from "../../api";
import { deathReport, lastWaystone } from "../../death";
import { loadSheet, sheet } from "../../statsStore";
import Ago from "../ui/Ago.vue";

const props = defineProps<{ events: SessionEvent[]; hasBuild: boolean }>();
const seen = ref(lastWaystone());
onMounted(() => { if (!sheet.value) void loadSheet(); });
watch(() => props.events, () => {
  seen.value = lastWaystone();
  if (!sheet.value) void loadSheet(); // có thể vừa đo ở cửa sổ Kiểm giá
});
const r = computed(() => deathReport(props.events, sheet.value, seen.value));
</script>

<template>
  <section v-if="r" class="dc">
    <h2>Vì sao chết</h2>
    <div class="where"><b>{{ r.zone ?? "Chưa rõ vùng" }}</b><span v-if="r.level" class="dim"> lv {{ r.level }}</span> <span class="dim"><Ago :at="r.at" /></span><span v-if="r.timesHere > 1" class="low"> · đã chết {{ r.timesHere }} lần ở đây</span></div>
    <ul v-if="r.waystone.length || r.build.length">
      <li v-for="x in r.waystone" :key="x"><span class="dim">Waystone:</span> {{ x }}</li>
      <li v-for="x in r.build" :key="x"><span class="dim">Build:</span> {{ x }}</li>
    </ul>
    <p v-if="!sheet" class="dim">{{ hasBuild ? "Chưa đo build nên chưa biết chỗ yếu. Mở Build → Chỉ số để đo." : "Chọn build để xem kháng và sức chịu đòn." }}</p>
    <p v-else-if="!r.build.length && !r.waystone.length" class="dim">Không thấy chỗ yếu rõ trong kháng và mod waystone.</p>
    <p class="dim note">Client.txt chỉ ghi là đã chết, không ghi đòn nào. Đây là các chỗ yếu đo được, chưa chắc là nguyên nhân.</p>
  </section>
</template>

<style scoped>
h2 { margin: 0 0 var(--s2); }
ul { margin: var(--s1) 0; padding-left: 18px; }
p { margin: var(--s1) 0 0; }
.note { font-size: var(--fs-s); max-width: 65ch; }
</style>
