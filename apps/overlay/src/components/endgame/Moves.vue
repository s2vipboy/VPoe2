<script setup lang="ts">
// Đòn nguy hiểm: dấu hiệu → cách né.
import type { Move } from "../../data/endgame/types";
import Pill from "../ui/Pill.vue";

defineProps<{ moves: Move[] }>();
const NO_SOURCE = "Chưa có nguồn mô tả cách né.";
</script>

<template>
  <ul>
    <li v-for="m in moves" :key="m.name">
      <b>{{ m.name }}</b> <Pill v-if="m.patch && m.patch !== '1.0'" color="var(--dim)">theo bản 0.x</Pill>
      <div class="dim">{{ m.tell }}</div>
      <div :class="{ dim: m.do === NO_SOURCE }">{{ m.do }}</div>
    </li>
  </ul>
</template>

<style scoped>
ul { list-style: none; padding: 0; }
li { margin: var(--s2) 0; }
</style>
