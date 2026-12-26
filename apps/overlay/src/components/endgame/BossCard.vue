<script setup lang="ts">
// Một boss. `brief`: đang đứng ở phòng boss, chỉ hiện đòn và phần thưởng một dòng.
import { computed, ref } from "vue";
import type { Boss } from "../../data/endgame/types";
import { nameColor } from "../../rarity";
import Pill from "../ui/Pill.vue";
import MoveTable from "./MoveTable.vue";

const props = defineProps<{ boss: Boss; brief?: boolean }>();
const all = ref(false);
const full = computed(() => !props.brief || all.value);
const access = computed(() => [...props.boss.access, ...(props.boss.attempts ? [`Số lần thử: ${props.boss.attempts}`] : [])]);
const DROPS = 3;
const drops = computed(() => (full.value ? props.boss.drops : props.boss.drops.slice(0, DROPS)));
</script>

<template>
  <div class="bc">
    <MoveTable v-if="boss.moves.length" :moves="boss.moves" />
    <div v-else class="dim">Chưa có nguồn nào tả đòn của boss này.</div>
    <section v-if="full && boss.ready.length">
      <h3>Cần chuẩn bị</h3>
      <ul><li v-for="x in boss.ready" :key="x">{{ x }}</li></ul>
    </section>
    <section v-if="full">
      <h3>Vào thế nào</h3>
      <ul><li v-for="x in access" :key="x">{{ x }}</li></ul>
    </section>
    <div class="ft">
      <Pill v-if="boss.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
      <span v-if="boss.atlasPoints != null"><span class="dim">Thắng được</span> {{ boss.atlasPoints }} điểm atlas.</span>
      <span v-if="drops.length"><span class="dim">Rơi:</span> <template v-for="(x, i) in drops" :key="x">{{ i ? ", " : " " }}<span :style="{ color: nameColor(x) }">{{ x }}</span></template></span>
      <button v-if="brief" type="button" class="lk" @click="all = !all">{{ all ? "Thu gọn" : "Xem đủ" }}</button>
    </div>
  </div>
</template>

<style scoped>
.bc { display: flex; flex-direction: column; gap: var(--s2); }
ul { margin: 0; padding-left: var(--s4); }
.ft { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s2); min-height: var(--ctl); }
</style>
