<script setup lang="ts">
// Chấm cảnh báo + số; bấm mở popover danh sách.
import { onBeforeUnmount, ref, watch } from "vue";

const props = defineProps<{ items: string[]; level?: "warn" | "bad" }>();
const open = ref(false);
const root = ref<HTMLElement | null>(null);

function onDoc(e: MouseEvent) {
  if (root.value && !root.value.contains(e.target as Node)) open.value = false;
}
watch(open, (v) => {
  if (v) document.addEventListener("click", onDoc, true);
  else document.removeEventListener("click", onDoc, true);
});
onBeforeUnmount(() => document.removeEventListener("click", onDoc, true));
</script>

<template>
  <span v-if="props.items.length" ref="root" class="wd" :class="props.level ?? 'warn'" @click.stop>
    <button class="dot" type="button" :aria-label="`${props.items.length} cảnh báo`" @click="open = !open">
      {{ props.items.length }}
    </button>
    <div v-if="open" class="pop">
      <div v-for="(it, i) in props.items" :key="i" class="pi">{{ it }}</div>
    </div>
  </span>
</template>

<style scoped>
.wd { position: relative; display: inline-block; --c: var(--amber); }
.wd.bad { --c: var(--warn); }
.dot {
  min-width: 18px; height: 18px; padding: 0 4px; border-radius: var(--radius); font-size: var(--fs); line-height: 16px;
  background: var(--c); color: var(--accent-ink); border: 0; font-weight: 600; cursor: pointer;
}
.pop {
  position: absolute; right: 0; top: 22px; z-index: 50; width: 240px; max-width: 70vw; padding: 6px 8px;
  background: var(--pop); border: 1px solid var(--c); border-radius: var(--rs); font-size: var(--fs); text-align: left;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.6);
}
.pi + .pi { margin-top: 4px; padding-top: 4px; border-top: 1px dashed var(--border-soft); }
</style>

