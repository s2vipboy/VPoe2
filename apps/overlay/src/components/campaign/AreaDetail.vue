<script setup lang="ts">
// Phần mở ra dưới một vùng: việc cần làm, thưởng đủ chữ, bố cục và ghi chú của người chơi.
import type { Area } from "../../campaign";
import { isEn } from "../../i18n";
import StepGuide from "./StepGuide.vue";
import ZoneLayouts from "./ZoneLayouts.vue";

defineProps<{ area: Area; note: string; color: (k: Area["rewards"][number]["kind"]) => string }>();
defineEmits<{ (e: "note", text: string): void }>();
</script>

<template>
  <div class="ad">
    <div class="col">
      <div v-for="s in area.steps" :key="s">{{ s }}</div>
      <div v-for="(r, i) in area.rewards" :key="i" class="rw"><i :style="{ background: color(r.kind) }" /><span>{{ r.label }}<span v-if="r.vi && !isEn()" class="dim vi">{{ r.vi }}</span></span></div>
      <div v-if="area.waypoint" class="dim">Có Waypoint</div>
      <StepGuide :area-code="area.id" storage-key="campaign" title="Từng bước" optional-off />
    </div>
    <div class="col">
      <ZoneLayouts :area-code="area.id" storage-key="campaign" />
      <textarea rows="2" placeholder="Ghi chú riêng cho vùng này" aria-label="Ghi chú riêng cho vùng này" :value="note" @input="$emit('note', ($event.target as HTMLTextAreaElement).value)" />
    </div>
  </div>
</template>

<style scoped>
.ad { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: var(--s2) var(--s4); padding: var(--s2) var(--s3) var(--s3); white-space: normal; }
.col { min-width: 0; display: flex; flex-direction: column; gap: var(--s1); }
.rw { display: flex; align-items: baseline; gap: var(--s2); }
.vi { margin-left: var(--s1); }
i { flex: none; width: 8px; height: 8px; border-radius: 50%; }
textarea { width: 100%; box-sizing: border-box; }
</style>
