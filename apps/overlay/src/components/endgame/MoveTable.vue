<script setup lang="ts">
// Đòn của boss: thấy dấu hiệu gì thì làm gì. Đứng giữa trận liếc một cái là đủ.
import { computed } from "vue";
import type { Move } from "../../data/endgame/types";

const props = defineProps<{ moves: Move[] }>();
const NO_SOURCE = "Chưa có nguồn mô tả cách né.";
/** Đòn chưa biết cách né đứng cuối. */
const rows = computed(() => [...props.moves].sort((a, b) => Number(a.do === NO_SOURCE) - Number(b.do === NO_SOURCE)));
const old = computed(() => props.moves.some((m) => m.patch && m.patch !== "1.0"));
</script>

<template>
  <table class="dt mv">
    <thead><tr><th>Khi thấy</th><th>Làm gì</th></tr></thead>
    <tbody>
      <tr v-for="m in rows" :key="m.name" :title="m.name">
        <td><b>{{ m.tell }}</b></td>
        <td :class="{ dim: m.do === NO_SOURCE }">{{ m.do === NO_SOURCE ? "Chưa có nguồn nói cách né" : m.do.replace(/\.$/, "") }}</td>
      </tr>
    </tbody>
  </table>
  <div v-if="old" class="dim">Có đòn lấy từ nguồn viết cho bản 0.x, có thể đã đổi.</div>
</template>

<style scoped>
.mv { width: 100%; table-layout: fixed; }
.mv :is(th, td) { text-align: left; vertical-align: top; overflow-wrap: anywhere; white-space: normal; }
.mv td { height: auto; padding-top: 6px; padding-bottom: 6px; }
.mv th:first-child { width: 44%; }
</style>
