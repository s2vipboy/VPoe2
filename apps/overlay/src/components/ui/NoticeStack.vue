<script lang="ts">
export interface NoticeItem {
  key: string;
  kind: "error" | "warn" | "info";
  text: string;
  action?: string;
  run?: () => void;
}
</script>

<script setup lang="ts">
// Một khung cho mọi việc cần báo, mỗi việc một dòng; danh sách xếp nặng → nhẹ.
import { computed } from "vue";
import Icon from "../icons/Icon.vue";

const props = defineProps<{ items: NoticeItem[] }>();
const worst = computed(() => (["error", "warn", "info"] as const).find((k) => props.items.some((i) => i.kind === k)));
</script>

<template>
  <div v-if="items.length" class="ns" :class="`k-${worst}`" :role="worst === 'error' ? 'alert' : 'status'">
    <div v-for="it in items" :key="it.key" class="row1" :class="`k-${it.kind}`">
      <Icon :name="it.kind === 'info' ? 'info' : 'warning'" :size="16" />
      <span class="t">{{ it.text }}</span>
      <button v-if="it.action" type="button" @click="it.run?.()">{{ it.action }}</button>
    </div>
  </div>
</template>

<style scoped>
.ns { border: 1px solid var(--border-soft); border-radius: var(--radius); margin-bottom: var(--s2); }
.ns.k-error { border-color: var(--warn); background: rgba(236, 111, 90, 0.08); }
.ns.k-warn { border-color: var(--amber); background: rgba(232, 180, 90, 0.08); }
.row1 { display: flex; align-items: center; gap: var(--s2); padding: var(--s1) var(--s2); }
.row1 + .row1 { border-top: 1px solid var(--border-faint); }
.row1 svg { flex: none; }
.row1.k-error svg { color: var(--warn); }
.row1.k-warn svg { color: var(--amber); }
.row1.k-info svg { color: var(--ok); }
.t { flex: 1; min-width: 0; overflow-wrap: anywhere; padding: var(--s1) 0; }
button { min-height: var(--ctl); }
</style>
