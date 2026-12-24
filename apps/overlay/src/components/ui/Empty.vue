<script setup lang="ts">
import Icon, { type IconName } from "../icons/Icon.vue";
defineProps<{ icon?: IconName; text: string; action?: string }>();
defineEmits<{ (e: "action"): void }>();
</script>

<template>
  <div class="empty">
    <span class="eic"><Icon :name="icon ?? 'search'" :size="28" /></span>
    <div class="et">{{ text }}</div>
    <slot><button v-if="action" class="primary" @click="$emit('action')">{{ action }}</button></slot>
  </div>
</template>

<style scoped>
.empty { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 14px 8px; text-align: center; }
.eic { color: var(--dim, #888); opacity: 0.8; display: inline-flex; }
.et { color: var(--dim, #999); }
</style>
