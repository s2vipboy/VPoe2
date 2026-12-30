<script setup lang="ts">
// Keystone có tên, notable là hàng icon; bấm mở tên. Cây đủ nằm ở trang Cây passive.
import { computed, ref } from "vue";
import type { TreeSummary } from "../../tree/summary";
import NodeIcon from "./NodeIcon.vue";

/** `owned`: node nhân vật đã có; có thì đánh dấu node còn thiếu. */
const props = defineProps<{ sum: TreeSummary; owned?: Set<string> | null }>();
const names = ref(false);
const lack = (id: string) => !!props.owned && !props.owned.has(id);
const left = computed(() => (props.owned ? [...props.sum.keystones, ...props.sum.notables].filter((n) => lack(n.id)).length : 0));
</script>

<template>
  <div class="pl">
    <div v-if="left" class="dim">Còn thiếu {{ left }} keystone và notable, có viền vàng.</div>
    <div v-if="sum.keystones.length" class="ks"><span v-for="n in sum.keystones" :key="n.id" class="k"><NodeIcon :node="n" :size="32" :lack="lack(n.id)" /><b>{{ n.name }}</b><span v-if="lack(n.id)" class="no">thiếu</span></span></div>
    <template v-if="sum.notables.length">
      <button type="button" class="lk" :aria-expanded="names" @click="names = !names">{{ names ? `Ẩn tên ${sum.notables.length} notable` : `Hiện tên ${sum.notables.length} notable` }}</button>
      <div v-if="names" class="nn"><span v-for="n in sum.notables" :key="n.id" class="k"><NodeIcon :node="n" :size="22" :lack="lack(n.id)" />{{ n.name }}<span v-if="lack(n.id)" class="no">thiếu</span></span></div>
      <div v-else class="ns"><NodeIcon v-for="n in sum.notables" :key="n.id" :node="n" :lack="lack(n.id)" /></div>
    </template>
  </div>
</template>

<style scoped>
.pl { display: flex; flex-direction: column; align-items: flex-start; gap: var(--s2); }
.ks { display: flex; flex-wrap: wrap; gap: var(--s2) var(--s5); }
.k { display: flex; align-items: center; gap: var(--s2); min-width: 0; }
.ns { display: flex; flex-wrap: wrap; gap: var(--s1); }
.nn { width: 100%; display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: var(--s1) var(--s4); }
.no { color: var(--amber); }
</style>
