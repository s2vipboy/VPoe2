<script setup lang="ts">
// Nút đo bằng pob2, lúc đo, lỗi và những điều pob2 chưa tính đủ. Đi kèm mọi bảng chỉ số.
import { computed, ref } from "vue";
import type { BuildView } from "../../api";
import { goalStats, nowStats } from "../../statsStore";
import Ago from "../ui/Ago.vue";
import GateAsk from "../ui/GateAsk.vue";

/** `who`: có nhân vật để đo. `mode`: trang đang xem, để hiện đúng giờ đo và ghi chú của nó. */
const props = defineProps<{ who: boolean; build: BuildView | null; mode: "now" | "goal" }>();
const now = computed(() => (props.who ? nowStats.sheet.value : null));
const goal = computed(() => (props.build ? goalStats.sheet.value : null));
const busy = computed(() => nowStats.busy.value || goalStats.busy.value);
const err = computed(() => nowStats.err.value ?? goalStats.err.value);
const measured = computed(() => (props.mode === "now" ? now.value : goal.value));
/** Đo cả hai bên: số ghi trong plan của build có thể đo từ lâu, không so được. */
async function run() {
  nowStats.err.value = goalStats.err.value = null;
  if (props.who) await nowStats.run();
  if (props.build && !nowStats.err.value) await goalStats.run();
}
defineExpose({ run });
const notes = computed(() => (props.mode === "now" ? now.value?.warnings ?? [] : [...(props.build?.measured.redText ?? []), ...(goal.value?.warnings ?? [])]));
const open = ref(false);
</script>

<template>
  <div class="mb">
    <GateAsk :err="err" @ok="run"><div v-if="err" class="error" role="alert">{{ err }}</div></GateAsk>
    <div class="ft">
      <button type="button" :class="{ primary: !measured && !err }" :disabled="busy" title="pob2 tính trên máy, khoảng 10 giây" @click="run"><span v-if="busy" class="spin" /> {{ busy ? "Đang đo…" : measured ? "Đo lại" : "Đo bằng pob2" }}</button>
      <span v-if="measured && !busy" class="dim">pob2 đo <Ago :at="measured.measuredAt" /></span>
      <button v-if="notes.length" type="button" class="lk" :aria-expanded="open" @click="open = !open">{{ notes.length }} điều pob2 chưa tính đủ</button>
    </div>
    <div v-if="build && !goal && !busy" class="dim">Số của build là số ghi sẵn, chưa đo trên máy này.</div>
    <ul v-if="open && notes.length" class="dim"><li v-for="(w, i) in notes" :key="i">{{ w }}</li></ul>
  </div>
</template>

<style scoped>
.mb { display: flex; flex-direction: column; gap: var(--s2); }
.ft { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s3); }
ul { margin: 0; padding-left: var(--s4); overflow-wrap: anywhere; }
</style>
