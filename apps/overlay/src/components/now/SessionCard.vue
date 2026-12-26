<script setup lang="ts">
// Phiên đang chơi: số tổng, vì sao chết, dòng thời gian.
import { computed } from "vue";
import type { LogSnapshot } from "../../api";
import { minSec, sessionSpan } from "../../session";
import Tip from "../ui/Tip.vue";
import DeathCard from "../home/DeathCard.vue";
import SessionTimeline from "../session/SessionTimeline.vue";

const props = defineProps<{ snapshot: LogSnapshot; syncKey: string | undefined; hasBuild: boolean }>();
const s = computed(() => props.snapshot.session);
const span = computed(() => sessionSpan(props.snapshot));
</script>

<template>
  <div class="ses">
    <div class="sums">
      <Tip :text="span.tip"><span>Thời gian <b>{{ span.text }}</b></span></Tip>
      <span>Map <b>{{ s.mapsCount }}</b></span>
      <span>Trung bình <b>{{ minSec(s.avgMapSeconds) }}</b></span>
      <span>Chết <b :class="{ low: s.deaths > 0 }">{{ s.deaths }}</b></span>
      <span>Lên level <b>{{ s.levelUps }}</b></span>
    </div>
    <div class="cols">
      <section class="pane"><h2>Dòng thời gian</h2><SessionTimeline :events="s.events ?? []" :sync-key="syncKey" /></section>
      <DeathCard v-if="s.deaths" class="pane" :events="s.events ?? []" :has-build="hasBuild" />
    </div>
  </div>
</template>

<style scoped>
.ses { display: flex; flex-direction: column; gap: var(--s3); }
.cols { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); align-items: start; gap: var(--s3); }
h2 { margin-bottom: var(--s1); }
</style>
