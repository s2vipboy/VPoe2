<script setup lang="ts">
// Một dòng cài đặt: nhãn (+ giải thích ngắn) bên trái, điều khiển bên phải.
defineProps<{ label: string; hint?: string }>();
</script>

<template>
  <div class="r">
    <div class="l">{{ label }}<div v-if="hint" class="dim">{{ hint }}</div></div>
    <div class="c"><slot /></div>
  </div>
</template>

<style scoped>
.r { display: flex; align-items: center; justify-content: space-between; gap: var(--s3); min-height: 36px; padding: var(--s1) 0; box-sizing: border-box; border-top: 1px solid var(--border-faint); }
.l { min-width: 0; }
.c { display: flex; align-items: center; justify-content: flex-end; gap: var(--s2); flex: none; max-width: 65%; }
</style>
