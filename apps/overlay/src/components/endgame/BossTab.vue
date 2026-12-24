<script setup lang="ts">
import { computed, ref } from "vue";
import { filterBosses } from "../../endgame";
import { nameColor } from "../../rarity";
import type { Boss } from "../../data/endgame/types";
import Pill from "../ui/Pill.vue";
import Fold from "./Fold.vue";
import Moves from "./Moves.vue";

const GROUPS: Record<Boss["group"], string> = {
  arbiter: "Arbiter", citadel: "Citadel", halls: "Halls", league: "League", ritual: "Ritual", temple: "Temple", conquerors: "Conquerors",
};
const query = ref("");
const groups = computed(() => {
  const found = filterBosses(query.value);
  return Object.entries(GROUPS)
    .map(([id, title]) => ({ id, title, list: found.filter((b) => b.group === id) }))
    .filter((g) => g.list.length);
});
const access = (b: Boss) => [
  ...b.access,
  ...(b.attempts ? [`Số lần thử: ${b.attempts}`] : []),
  ...(b.atlasPoints != null ? [`Điểm atlas: ${b.atlasPoints}`] : []),
];
</script>

<template>
  <div>
    <input :value="query" @input="query = ($event.target as HTMLInputElement).value" type="search" placeholder="Tên boss hoặc arena" aria-label="Tìm boss" />
    <p v-if="!groups.length" class="dim">Không thấy boss này.</p>
    <div v-for="g in groups" :key="g.id">
      <h3>{{ g.title }}</h3>
      <Fold v-for="b in g.list" :key="b.id" :k="`boss:${b.id}`" :title="b.name" :meta="b.level != null ? `lv ${b.level}` : undefined">
        <div class="dim">{{ b.area }}</div>
        <template v-if="access(b).length">
          <h3>Vào thế nào</h3>
          <ul><li v-for="x in access(b)" :key="x">{{ x }}</li></ul>
        </template>
        <template v-if="b.ready.length">
          <h3>Cần chuẩn bị</h3>
          <ul><li v-for="x in b.ready" :key="x">{{ x }}</li></ul>
        </template>
        <template v-if="b.moves.length">
          <h3>Đòn nguy hiểm</h3>
          <Moves :moves="b.moves" />
        </template>
        <template v-if="b.drops.length">
          <h3>Đồ rơi</h3>
          <ul><li v-for="x in b.drops" :key="x" :style="{ color: nameColor(x) }">{{ x }}</li></ul>
        </template>
        <Pill v-if="b.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
      </Fold>
    </div>
  </div>
</template>

<style scoped>
input { margin-bottom: var(--s1); }
h3 { margin-top: var(--s2); }
</style>
