<script setup lang="ts">
defineProps<{ color?: string; title?: string }>();
</script>

<template>
  <span class="pill" :style="{ '--pc': color ?? 'var(--border)' }" :title="title"><slot /></span>
</template>

<style scoped>
.pill {
  display: inline-block; padding: 1px 8px; border-radius: var(--rs); font-size: var(--fs); font-weight: 600; line-height: 20px;
  color: var(--pc); background: color-mix(in srgb, var(--pc) 16%, transparent); white-space: nowrap;
}
</style>
