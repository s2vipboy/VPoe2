<script setup lang="ts">
// Chọn style bằng hình: mỗi thẻ có nhãn mẫu Exalted đúng màu của style.
import data from "../../data/filter-styles.json";

defineProps<{ modelValue: string; items: { id: string; label: string }[] }>();
defineEmits<{ (e: "update:modelValue", v: string): void }>();
type Look = { text: string; bg: string | null; border: string | null };
const looks = data.styles as Record<string, { divine: Look; exalt: Look }>;
const css = (l: Look) => ({ color: l.text, background: l.bg ?? "rgba(0, 0, 0, 0.9)", borderColor: l.border ?? "transparent" });
</script>

<template>
  <div class="sty" role="group" aria-label="Style">
    <button v-for="s in items" :key="s.id" type="button" :class="{ on: modelValue === s.id }" :aria-pressed="modelValue === s.id" :title="s.id === 'CUSTOMSOUNDS' ? 'Màu như Default, khác âm thanh' : undefined" @click="$emit('update:modelValue', s.id)">
      <template v-if="looks[s.id]">
        <span class="lb" :style="css(looks[s.id].exalt)">Exalted</span>
      </template>
      <span>{{ s.label }}</span>
    </button>
  </div>
</template>

<style scoped>
.sty { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: var(--s2); }
button { display: flex; flex-direction: column; align-items: center; gap: var(--s1); min-width: 0; padding: var(--s2) var(--s2) 6px; background: var(--well); border-color: var(--border-soft); color: var(--dim); font-size: var(--fs); font-weight: 400; line-height: 1.2; overflow-wrap: anywhere; }
button.on { border-color: var(--gold); color: var(--gold); font-weight: 600; }
.lb { align-self: stretch; padding: 1px 4px; border: 1px solid transparent; font-family: "Palatino Linotype", Georgia, serif; font-weight: 600; }
</style>
