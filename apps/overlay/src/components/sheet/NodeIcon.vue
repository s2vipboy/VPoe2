<script setup lang="ts">
// Icon một node passive, cắt từ tờ icon của cây. Rê chuột: tên và chỉ số. `lack`: nhân vật chưa có node này.
import { computed, onMounted, shallowRef } from "vue";
import { cleanStat } from "../../statVi";
import type { Picked } from "../../tree/summary";
import { loadSkillIcons, type Atlas } from "../../tree/treeData";
import Tip from "../ui/Tip.vue";

const props = withDefaults(defineProps<{ node: Picked; size?: number; lack?: boolean }>(), { size: 28 });
const atlas = shallowRef<Atlas | null>(null);
onMounted(async () => { atlas.value = await loadSkillIcons().catch(() => null); });
const style = computed(() => {
  const a = atlas.value, r = a?.frames[`${props.node.kind}Active:${props.node.icon}`] ?? a?.frames[`normalActive:${props.node.icon}`];
  const box = { width: `${props.size}px`, height: `${props.size}px` };
  if (!a || !r) return box;
  const k = props.size / r.w, img = a.img as HTMLImageElement;
  return { ...box, backgroundImage: `url(${img.src})`, backgroundSize: `${img.naturalWidth * k}px ${img.naturalHeight * k}px`, backgroundPosition: `${-r.x * k}px ${-r.y * k}px` };
});
</script>

<template>
  <Tip>
    <span class="ni" :class="{ lack }" :style="style" role="img" :aria-label="node.name" />
    <template #tip><b>{{ node.name }}</b><div v-for="(s, i) in node.stats" :key="i">{{ cleanStat(s) }}</div><div v-if="lack" class="no">Bạn chưa có</div></template>
  </Tip>
</template>

<style scoped>
.ni { display: block; flex: none; box-sizing: content-box; border: 1px solid var(--rule); border-radius: 50%; background: var(--well) no-repeat; }
.ni.lack { border: 2px solid var(--amber); }
.no { color: var(--amber); }
.ni:hover { border-color: var(--gold); }
</style>
