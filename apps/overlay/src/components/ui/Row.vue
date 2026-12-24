<script setup lang="ts">
// Một dòng cài đặt: nhãn (+ giải thích ngắn) bên trái, điều khiển bên phải.
defineProps<{ label: string; hint?: string }>();
</script>

<template>
  <div class="r">
    <div class="l">
      <div>{{ label }}</div>
      <div v-if="hint" class="h">{{ hint }}</div>
    </div>
    <div class="c"><slot /></div>
  </div>
</template>

<style scoped>
/* Hẹp để nhãn và công tắc nằm gần nhau. */
.r { max-width: 540px; display: flex; align-items: center; justify-content: space-between; gap: var(--s4); padding: var(--s2) 0; border-bottom: 1px solid var(--border-faint); }
.l { min-width: 0; }
.h { color: var(--dim); font-size: var(--fs-s); max-width: 65ch; }
.c { display: flex; align-items: center; justify-content: flex-end; gap: var(--s2); flex: none; max-width: 65%; flex-wrap: wrap; }
</style>
