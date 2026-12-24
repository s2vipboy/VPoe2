<script setup lang="ts">
// Nội dung Endgame, dùng chung cho bảng và trang Hướng dẫn (spec 28 §4).
import { nextTick, ref, watch } from "vue";
import { parseView, TABS } from "../../endgame";
import Segmented from "../ui/Segmented.vue";
import BossTab from "./BossTab.vue";
import FarmTab from "./FarmTab.vue";
import ProgressTab from "./ProgressTab.vue";
import TrialTab from "./TrialTab.vue";
import { farmSeg, open, tab, trialSeg } from "./stored";

/** `nav.n` đổi mỗi lần được yêu cầu, để mở lại cùng một mục. */
const props = defineProps<{ nav?: { view: string; n: number } | null; wide?: boolean }>();
const root = ref<HTMLElement | null>(null);

watch(() => props.nav, async (nav) => {
  const t = parseView(nav?.view);
  if (!t) return;
  tab.value = t.tab;
  if (!t.id) return;
  if (t.tab === "trial") {
    if (t.id === "sekhemas" || t.id === "chaos") trialSeg.value = t.id;
    return;
  }
  if (t.tab === "farm") {
    const seg = ["waystone", "tablet", "map"].includes(t.id);
    farmSeg.value = seg ? t.id : "farms";
    if (seg) return;
  }
  const key = `${t.tab}:${t.id}`;
  open.value[key] = true;
  await nextTick();
  root.value?.querySelector(`[data-nav="${CSS.escape(key)}"]`)?.scrollIntoView({ block: "start" });
}, { immediate: true, flush: "post" });
</script>

<template>
  <div ref="root" class="eg" :class="{ wide }">
    <Segmented v-model="tab" :items="[...TABS]" label="Phần Endgame" />
    <!-- key theo nav: xoá ô tìm để mục được yêu cầu chắc chắn hiện -->
    <div :key="nav?.n ?? 0" class="body">
      <ProgressTab v-if="tab === 'progress'" />
      <FarmTab v-else-if="tab === 'farm'" />
      <TrialTab v-else-if="tab === 'trial'" />
      <BossTab v-else />
    </div>
  </div>
</template>

<style scoped>
.wide { max-width: 640px; }
.body { margin-top: var(--s2); }
.eg :deep([data-nav]) { scroll-margin-top: var(--s2); }
</style>
