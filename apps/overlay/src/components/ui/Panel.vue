<script setup lang="ts">
defineProps<{ title?: string }>();
</script>

<template>
  <section class="pnl">
    <header v-if="title || $slots.head"><span class="sc">{{ title }}</span><slot name="head" /></header>
    <div class="pbody"><slot /></div>
  </section>
</template>

<style scoped>
.pnl { border: 1px solid var(--border-soft); border-radius: 3px; background: var(--bg-raise); margin: 6px 0; }
header {
  display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 3px 8px;
  border-bottom: 1px solid var(--border-faint); color: var(--text); font-size: var(--fs-m); font-weight: 600;
  background: var(--bg-raise);
}
.pbody { padding: 5px 8px; }
</style>
