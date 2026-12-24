<script setup lang="ts">
import Tip from "./Tip.vue";
defineProps<{ text?: string }>();
</script>

<template>
  <Tip :text="text">
    <span class="hint-i" tabindex="0" aria-label="Giải thích">i
    </span>
    <template #tip><slot><span class="tip-text">{{ text }}</span></slot></template>
  </Tip>
</template>

<style scoped>
.hint-i {
  display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; border-radius: 50%;
  border: 1px solid var(--dim, #888); color: var(--dim, #888); font-size: var(--fs-s); font-style: italic; font-family: serif;
  line-height: 1; cursor: help; vertical-align: middle;
}
.hint-i:hover, .hint-i:focus { color: var(--gold); border-color: var(--gold); outline: none; }
</style>

