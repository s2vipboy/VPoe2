<script setup lang="ts">
import StashCell, { type GridCell } from "./StashCell.vue";

defineProps<{ cells: GridCell[]; hot?: string | null }>();
defineEmits<{ (e: "select", name: string): void }>();
</script>

<template>
  <div class="grid">
    <StashCell v-for="c in cells" :key="c.name" :cell="c" :hot="hot === c.name" @select="$emit('select', $event)" />
  </div>
</template>

<style scoped>
.grid { display: grid; grid-template-columns: repeat(auto-fill, 48px); gap: 3px; padding: 4px 0; }
</style>
