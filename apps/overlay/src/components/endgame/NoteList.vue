<script setup lang="ts">
// Danh sách dòng chữ; dòng ít nguồn xác nhận thì có nhãn.
import type { Conf } from "../../data/endgame/types";
import Pill from "../ui/Pill.vue";

defineProps<{ items: { name?: string; text: string; note?: string; src: string[]; conf: Conf }[] }>();
</script>

<template>
  <ul>
    <li v-for="(n, i) in items" :key="i">
      <b v-if="n.name">{{ n.name }}: </b>{{ n.text }}
      <Pill v-if="n.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
      <div v-if="n.note" class="dim">{{ n.note }}</div>
    </li>
  </ul>
</template>

<style scoped>
li { margin: var(--s1) 0; }
.dim { font-size: var(--fs-s); }
</style>
