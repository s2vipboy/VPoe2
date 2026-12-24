<script setup lang="ts">
import Segmented from "./Segmented.vue";
defineProps<{ title: string; pages?: { id: string; label: string; dot?: boolean }[]; page?: string }>();
defineEmits<{ (e: "page", id: string): void }>();
</script>

<template>
  <header class="ph">
    <h1>{{ title }}</h1>
    <Segmented v-if="pages?.length" :model-value="page ?? ''" :items="pages" :label="title" @update:model-value="$emit('page', $event)" />
    <div class="a"><slot /></div>
  </header>
</template>

<style scoped>
/* Dính trên cùng: cuộn tới đâu cũng đổi được trang. Bù lại lề trong của .content. */
.ph {
  position: sticky; top: calc(-1 * var(--s4)); z-index: 5; display: flex; align-items: center; flex-wrap: wrap; gap: var(--s2) var(--s3);
  margin: calc(-1 * var(--s4)) calc(-1 * var(--s4)) var(--s2); padding: var(--s3) var(--s4); background: var(--bg-solid);
}
h1 { margin: 0; font: 600 var(--fs-xl) var(--font-head); }
.a { margin-left: auto; display: flex; gap: var(--s2); align-items: center; }
</style>
