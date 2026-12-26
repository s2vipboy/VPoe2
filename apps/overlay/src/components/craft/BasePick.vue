<script setup lang="ts">
// Chọn ô, base trắng và ilvl để bắt đầu craft.
import { onMounted, ref, watch } from "vue";
import { api, type FreeSlot } from "../../api";

const emit = defineEmits<{ (e: "pick", itemClass: string, base: string, ilvl: number): void }>();
const slots = ref<FreeSlot[]>([]);
const slot = ref(localStorage.getItem("freeCraftSlot") ?? "Rings");
const bases = ref<string[]>([]);
const base = ref("");
const ilvl = ref(82);
const err = ref<string | null>(null);
async function load() {
  err.value = null;
  try {
    const r = await api.craftBases(slot.value);
    bases.value = r.bases;
    base.value = r.bases[0] ?? "";
  } catch (e) {
    err.value = String(e);
  }
}
onMounted(async () => {
  try {
    slots.value = await api.craftSlots();
    if (!slots.value.some((s) => s.key === slot.value)) slot.value = slots.value[0]?.key ?? "Rings";
  } catch (e) {
    err.value = String(e);
  }
  await load();
});
watch(slot, (v) => { localStorage.setItem("freeCraftSlot", v); void load(); });
</script>

<template>
  <form class="bp" @submit.prevent="base.trim() && emit('pick', slot.replace(/_/g, ' '), base.trim(), Math.min(100, Math.max(1, Number(ilvl) || 1)))">
    <label>Ô đồ<select v-model="slot"><option v-for="s in slots" :key="s.key" :value="s.key">{{ s.label }}</option></select></label>
    <label class="g">Base<input v-model="base" type="text" list="bench-bases" /><datalist id="bench-bases"><option v-for="b in bases" :key="b" :value="b" /></datalist></label>
    <label>ilvl<input v-model.number="ilvl" type="number" min="1" max="100" /></label>
    <button type="submit" :disabled="!base.trim()">Bắt đầu</button>
    <div v-if="err" class="error">{{ err }}</div>
  </form>
</template>

<style scoped>
.bp { display: flex; flex-wrap: wrap; align-items: flex-end; gap: var(--s2); }
label { display: flex; flex-direction: column; gap: var(--s1); color: var(--dim); }
label select { width: 150px; }
label input[type="number"] { width: 72px; }
.g { flex: 1; min-width: 160px; }
</style>
