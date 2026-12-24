<script setup lang="ts">
defineProps<{ color?: string; title?: string }>();
</script>

<template>
  <span class="pill" :style="{ '--pc': color ?? 'var(--border)' }" :title="title"><slot /></span>
</template>

<style scoped>
.pill {
  display: inline-block; padding: 0 6px; border-radius: 9px; font-size: var(--fs-s); line-height: 17px;
  color: var(--pc); border: 1px solid var(--pc); background: rgba(0, 0, 0, 0.35); white-space: nowrap;
}
</style>
