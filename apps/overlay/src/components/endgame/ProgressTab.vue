<script setup lang="ts">
// Tiến trình endgame: chỉ liệt kê các bước, không tick (spec 32 §1).
import { computed } from "vue";
import { progress } from "../../endgame";
import { useSnapshot } from "../../snapshot";
import Pill from "../ui/Pill.vue";
import Fold from "./Fold.vue";

const snapshot = useSnapshot();
const nodes = computed(() => snapshot.value?.state.atlasAllocated?.length ?? 0);
</script>

<template>
  <div>
    <p class="dim">{{ nodes ? `Log thấy ${nodes} node atlas đã cộng` : "Log chưa thấy node atlas nào" }}</p>
    <Fold v-for="(g, i) in progress" :key="g.id" :k="`progress:${g.id}`" :title="g.title" :meta="g.when" :default-open="i === 0">
      <ul>
        <li v-for="s in g.steps" :key="s.text">
          {{ s.text }} <Pill v-if="s.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
          <span v-if="s.note" class="dim note">{{ s.note }}</span>
        </li>
      </ul>
    </Fold>
  </div>
</template>

<style scoped>
p { margin: 0 0 var(--s1); font-size: var(--fs-s); }
ul { margin: 0; padding-left: var(--s4); }
li { padding: var(--s1) 0; }
.note { display: block; font-size: var(--fs-s); }
</style>
