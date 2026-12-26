<script setup lang="ts">
import { computed, ref } from "vue";
import { filterBosses } from "../../endgame";
import type { Boss } from "../../data/endgame/types";
import BossCard from "./BossCard.vue";
import Fold from "./Fold.vue";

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
</script>

<template>
  <div>
    <input :value="query" @input="query = ($event.target as HTMLInputElement).value" type="search" placeholder="Tên boss hoặc arena" aria-label="Tìm boss" />
    <p v-if="!groups.length" class="dim">Không thấy boss này.</p>
    <div v-for="g in groups" :key="g.id">
      <h3>{{ g.title }}</h3>
      <Fold v-for="b in g.list" :key="b.id" :k="`boss:${b.id}`" :title="b.name" :meta="b.level != null ? `${b.area}, lv ${b.level}` : b.area">
        <BossCard :boss="b" />
      </Fold>
    </div>
  </div>
</template>

<style scoped>
input { margin-bottom: var(--s1); }
h3 { margin-top: var(--s2); }
</style>
