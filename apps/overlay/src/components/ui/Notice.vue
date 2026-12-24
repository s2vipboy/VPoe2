<script setup lang="ts">
import Icon from "../icons/Icon.vue";
defineProps<{ kind?: "error" | "warn" | "info"; action?: string }>();
defineEmits<{ (e: "action"): void }>();
</script>

<template>
  <div class="n" :class="kind ?? 'warn'" :role="kind === 'error' ? 'alert' : 'status'">
    <Icon :name="kind === 'info' ? 'info' : 'warning'" :size="16" />
    <span class="t"><slot /></span>
    <button v-if="action" type="button" @click="$emit('action')">{{ action }}</button>
  </div>
</template>

<style scoped>
.n { display: flex; align-items: center; gap: var(--s2); padding: var(--s1) var(--s2); border-radius: var(--radius); margin-bottom: var(--s2); border: 1px solid var(--border-soft); }
.n svg { flex: none; }
.t { flex: 1; min-width: 0; overflow-wrap: anywhere; padding: var(--s1) 0; }
.warn { background: rgba(232, 180, 90, 0.1); }
.warn svg { color: var(--amber); }
.error { background: rgba(236, 111, 90, 0.12); }
.error svg { color: var(--warn); }
.info svg { color: var(--ok); }
</style>
