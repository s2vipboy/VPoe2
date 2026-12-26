<script setup lang="ts">
// Nội dung một mục của Endgame, dùng chung cho bảng và trang Hướng dẫn (spec 38 §3.2).
import { nextTick, onMounted, ref } from "vue";
import type { Section } from "../../endgame";
import BossTab from "./BossTab.vue";
import FarmTab from "./FarmTab.vue";
import ProgressTab from "./ProgressTab.vue";
import TrialView from "./TrialView.vue";
import { open } from "./stored";

/** `id`: mở sẵn và cuộn tới mục con này. Muốn mở lại thì đổi `key`. */
const props = defineProps<{ section: Section; id?: string }>();
const root = ref<HTMLElement | null>(null);
onMounted(async () => {
  if (!props.id) return;
  const key = `${props.section}:${props.id}`;
  open.value[key] = true;
  await nextTick();
  root.value?.querySelector(`[data-nav="${CSS.escape(key)}"]`)?.scrollIntoView({ block: "start" });
});
</script>

<template>
  <div ref="root" class="sv">
    <ProgressTab v-if="section === 'progress'" />
    <TrialView v-else-if="section === 'sekhemas' || section === 'chaos'" :trial="section" />
    <BossTab v-else-if="section === 'boss'" />
    <FarmTab v-else :section="section" />
  </div>
</template>

<style scoped>
.sv :deep([data-nav]) { scroll-margin-top: var(--s2); }
</style>
