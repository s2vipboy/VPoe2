<script setup lang="ts">
// Đang ở hideout: việc kế trong tiến trình và cách chuẩn bị Waystone.
import { computed } from "vue";
import type { JournalRun } from "../../api";
import { nextStep, topMapLevel, waystones } from "../../endgame";
import NoteList from "./NoteList.vue";

const props = defineProps<{ runs: JournalRun[] | null }>();
defineEmits<{ (e: "open", section: "progress" | "waystone"): void }>();
const step = computed(() => (props.runs ? nextStep(props.runs) : null));
const top = computed(() => (props.runs ? topMapLevel(props.runs) : null));
const STEPS = 3;
const revives = waystones.revives;
</script>

<template>
  <section v-if="step">
    <h3>Bước kế: {{ step.title }}</h3>
    <NoteList :items="step.steps.slice(0, STEPS)" />
    <div class="dim">
      <template v-if="top">Đoán theo Client.txt: map cao nhất bạn đã vào là level {{ top }}.</template>
      <template v-else>Đoán theo Client.txt: chưa thấy bạn vào map nào.</template>
      <button type="button" class="lk" @click="$emit('open', 'progress')">Cả lộ trình</button>
    </div>
  </section>
  <section>
    <h3>Trước khi vào map</h3>
    <table class="dt">
      <tbody>
        <tr v-for="r in waystones.rolling" :key="r.tiers"><td class="dim">{{ r.tiers }}</td><td>{{ r.text }}</td></tr>
        <tr><td class="dim">Nên có</td><td>{{ waystones.want[0].text }}</td></tr>
        <tr><td class="dim">Hồi sinh</td><td><template v-for="(r, i) in revives" :key="r.mods">{{ i ? ", " : "" }}{{ r.revives }} lần ({{ r.mods }} mod)</template></td></tr>
      </tbody>
    </table>
    <button type="button" class="lk" @click="$emit('open', 'waystone')">Mod nguy hiểm và mẹo</button>
  </section>
</template>

<style scoped>
.dt { width: 100%; }
.dt td { white-space: normal; height: 28px; }
.dt td:first-child { width: 96px; white-space: nowrap; }
</style>
