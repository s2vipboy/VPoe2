<script setup lang="ts">
defineProps<{ modelValue: boolean; label: string; disabled?: boolean }>();
defineEmits<{ (e: "update:modelValue", v: boolean): void }>();
</script>

<template>
  <button
    type="button" role="switch" class="sw" :class="{ on: modelValue }" :aria-checked="modelValue" :aria-label="label"
    :title="label" :disabled="disabled" @click="$emit('update:modelValue', !modelValue)"
  ><span class="track"><span class="knob" /></span></button>
</template>

<style scoped>
.sw { display: inline-flex; align-items: center; justify-content: center; padding: 0 2px; background: transparent; border-color: transparent; flex: none; }
.sw:hover:not(:disabled) { background: var(--hover); border-color: transparent; }
.track { width: 34px; height: 18px; border-radius: 9px; background: #3a3731; position: relative; transition: background-color 140ms ease-out; }
.knob { position: absolute; top: 2px; left: 2px; width: 14px; height: 14px; border-radius: 50%; background: var(--text); transition: transform 140ms ease-out; }
.on .track { background: var(--gold); }
.on .knob { transform: translateX(16px); background: var(--accent-ink); }
</style>
