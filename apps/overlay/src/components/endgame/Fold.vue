<script setup lang="ts">
// Mục gập: nhớ mở/đóng theo `k`.
import { computed } from "vue";
import Icon from "../icons/Icon.vue";
import { open } from "./stored";

const props = defineProps<{ k: string; title: string; meta?: string; defaultOpen?: boolean; warn?: boolean }>();
const isOpen = computed(() => open.value[props.k] ?? !!props.defaultOpen);
</script>

<template>
  <section class="fold" :data-nav="k">
    <button type="button" class="fh" :class="{ warn }" :aria-expanded="isOpen" @click="open[k] = !isOpen">
      <Icon :name="isOpen ? 'chevron-down' : 'chevron-right'" :size="14" />
      <span class="ft">{{ title }}</span>
      <slot name="meta"><span v-if="meta" class="fm">{{ meta }}</span></slot>
    </button>
    <div v-if="isOpen" class="fb"><slot /></div>
  </section>
</template>

<style scoped>
.fold { border-bottom: 1px solid var(--border-faint); }
.fh {
  display: flex; align-items: center; flex-wrap: wrap; gap: var(--s1) var(--s2); width: 100%; text-align: left;
  background: transparent; border: 0; padding: var(--s1); min-height: 32px;
}
.fh svg { flex: none; color: var(--dim); }
.ft { flex: 1; min-width: 100px; font-weight: 600; }
.fh.warn .ft, .fh.warn svg { color: var(--warn); }
.fm { display: inline-flex; flex-wrap: wrap; align-items: center; gap: var(--s2); color: var(--dim); font-size: var(--fs-s); font-weight: 400; }
.fb { padding: 0 var(--s1) var(--s2) 22px; overflow-wrap: anywhere; }
</style>
