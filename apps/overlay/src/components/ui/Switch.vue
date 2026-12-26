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
.sw:hover:not(:disabled) { border-color: transparent; }
.sw:hover:not(:disabled) .track { border-color: var(--gold); }
.track { box-sizing: border-box; width: 34px; height: 20px; border: 1px solid var(--dim); border-radius: var(--radius); position: relative; transition: background-color 140ms ease-out; }
.knob { position: absolute; top: 3px; left: 3px; width: 12px; height: 12px; border-radius: 50%; background: var(--dim); transition: transform 140ms ease-out; }
.on .track { background: var(--gold); border-color: var(--gold); }
.on .knob { transform: translateX(14px); background: var(--accent-ink); }
</style>
