<script setup lang="ts">
// Hỏi người chơi trước khi pob2 tính một build có hiệu ứng nó chưa mô phỏng. Bọc quanh chỗ hiện lỗi: lỗi khác thì hiện slot.
import { computed, ref } from "vue";
import { api } from "../../api";
import { gate } from "../../gate";

const props = defineProps<{ err: string | null }>();
const emit = defineEmits<{ (e: "ok"): void }>();
const mine = computed(() => (gate.value && gate.value.message === props.err ? gate.value : null));
const fail = ref<string | null>(null);

async function accept() {
  const g = mine.value;
  if (!g) return;
  fail.value = null;
  try {
    await api.pob2GateAccept(g.key);
    gate.value = null;
    emit("ok");
  } catch (e) {
    fail.value = String(e);
  }
}
</script>

<template>
  <div v-if="mine" class="card gate">
    <div>pob2 bỏ qua các hiệu ứng này, nên DPS và EHP thật có thể khác:</div>
    <ul>
      <li v-for="(x, i) in mine.effects" :key="i">{{ x }}</li>
    </ul>
    <button type="button" class="primary" @click="accept">Tôi hiểu, cứ tính</button>
    <span class="dim">App nhớ lựa chọn này. Build có hiệu ứng khác thì hỏi lại.</span>
    <div v-if="fail" class="error">{{ fail }}</div>
  </div>
  <slot v-else />
</template>

<style scoped>
.gate { border-color: var(--amber); margin: 6px 0; }
.gate ul { margin: 4px 0 8px 18px; padding: 0; overflow-wrap: anywhere; }
.gate button { margin-right: 8px; }
</style>
