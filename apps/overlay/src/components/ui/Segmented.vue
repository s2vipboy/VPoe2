<script setup lang="ts">
// Dải lựa chọn một-trong-nhiều; phím trái/phải chuyển mục (spec 26 §4).
import { nextTick, ref } from "vue";

const props = defineProps<{ modelValue: string; items: { id: string; label: string; dot?: boolean }[]; label?: string }>();
const emit = defineEmits<{ (e: "update:modelValue", v: string): void }>();
const root = ref<HTMLElement | null>(null);

async function step(e: KeyboardEvent, d: number) {
  e.preventDefault();
  const n = props.items.length;
  const i = (props.items.findIndex((x) => x.id === props.modelValue) + d + n) % n;
  emit("update:modelValue", props.items[i].id);
  await nextTick();
  root.value?.querySelectorAll("button")[i]?.focus();
}
</script>

<template>
  <div ref="root" class="seg" role="tablist" :aria-label="label" @keydown.left="step($event, -1)" @keydown.right="step($event, 1)">
    <button
      v-for="it in items" :key="it.id" type="button" role="tab" :aria-selected="modelValue === it.id"
      :tabindex="modelValue === it.id ? 0 : -1" :class="{ on: modelValue === it.id }" @click="emit('update:modelValue', it.id)"
    >{{ it.label }}<span v-if="it.dot" class="dot" /></button>
  </div>
</template>

<style scoped>
.seg { display: inline-flex; flex-wrap: wrap; gap: 2px; padding: 2px; border: 1px solid var(--border-soft); border-radius: var(--radius); }
.seg button { background: transparent; border: 0; color: var(--dim); padding: 0 var(--s3); white-space: nowrap; }
.seg button:hover { background: var(--hover); color: var(--text); }
.seg button.on { background: var(--active); color: var(--gold); }
.dot { display: inline-block; width: 6px; height: 6px; border-radius: 50%; background: var(--ok); margin-left: var(--s1); vertical-align: super; }
</style>
