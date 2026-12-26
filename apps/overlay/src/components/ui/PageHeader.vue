<script setup lang="ts">
import Segmented from "./Segmented.vue";
defineProps<{ title: string; pages?: { id: string; label: string; dot?: boolean }[]; page?: string }>();
defineEmits<{ (e: "page", id: string): void }>();
</script>

<template>
  <header class="ph">
    <h1>{{ title }}</h1>
    <Segmented v-if="pages?.length" tabs :model-value="page ?? ''" :items="pages" :label="title" @update:model-value="$emit('page', $event)" />
    <!-- Trang con đặt nút của mình lên đây bằng <Teleport defer to="#page-actions">. -->
    <div id="page-actions" class="a"><slot /></div>
  </header>
</template>

<style scoped>
/* Dính trên cùng: cuộn tới đâu cũng đổi được trang. Bù lại lề trong của .content. */
.ph {
  position: sticky; top: calc(-1 * var(--s3)); z-index: 5; display: flex; align-items: center; flex-wrap: wrap; gap: var(--s2) var(--s3);
  margin: calc(-1 * var(--s3)) calc(-1 * var(--s3)) 0; padding: 10px var(--s3); background: var(--slab); background-attachment: fixed;
}
h1 { margin: 0; font-size: var(--fs-xl); font-weight: 600; line-height: 1.25; letter-spacing: 0; }
.a :deep(button) { font-size: var(--fs); }
.a { margin-left: auto; display: flex; flex-wrap: wrap; gap: var(--s2); align-items: center; }
</style>
