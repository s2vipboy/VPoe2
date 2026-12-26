<script setup lang="ts">
// Cây mục tiêu so với cây đang có: còn thiếu node nào, đang thừa node nào.
import { computed, onMounted, ref } from "vue";
import type { TreeSpec } from "../../api";
import { treeDiff } from "../../character";
import { nodeInfo } from "../../tree/levelPlan";
import { loadTreeJson, type TreeJson } from "../../tree/treeData";

const props = defineProps<{ goal: TreeSpec; now: TreeSpec }>();
const tree = ref<TreeJson | null>(null);
onMounted(async () => { tree.value = await loadTreeJson().catch(() => null); });
const d = computed(() => treeDiff(props.goal.nodes, props.now.nodes));
const names = (ids: number[]) => ids.map((id) => tree.value && nodeInfo(tree.value, props.goal.classId, id)).filter((n) => n && (n.kind === "notable" || n.kind === "keystone")).map((n) => n!.name);
const MAX = 10;
const lists = computed(() => [
  { label: "Còn thiếu", n: d.value.missing.length, names: names(d.value.missing) },
  { label: "Đang cộng khác mục tiêu", n: d.value.extra.length, names: names(d.value.extra) },
].filter((l) => l.n));
</script>

<template>
  <div class="tg">
    <div v-if="!lists.length" class="ok">Cây của bạn đã khớp mục tiêu.</div>
    <div v-for="l in lists" :key="l.label" :title="l.names.join(', ')">
      {{ l.label }}: <b>{{ l.n }}</b> node<span v-if="l.names.length" class="dim"> ({{ l.names.slice(0, MAX).join(", ") }}<template v-if="l.names.length > MAX"> +{{ l.names.length - MAX }}</template>)</span>
    </div>
  </div>
</template>

<style scoped>
.tg { margin-bottom: var(--s2); }
</style>
