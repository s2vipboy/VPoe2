<script setup lang="ts">
// Nút ghi phím: bấm rồi nhấn tổ hợp mới. Backspace = bỏ gán, Esc = huỷ (spec 26 §4).
import { onUnmounted, ref } from "vue";

defineProps<{ value: string; label: string }>();
const emit = defineEmits<{ (e: "record", key: string): void; (e: "invalid", why: string): void }>();
const recording = ref(false);

function keyName(code: string): string | null {
  if (/^(Control|Alt|Shift|Meta)(Left|Right)$/.test(code)) return null;
  if (code.startsWith("Key")) return code.slice(3);
  if (code.startsWith("Digit")) return code.slice(5);
  return code;
}
function onKey(e: KeyboardEvent) {
  e.preventDefault();
  e.stopPropagation();
  const bare = !e.ctrlKey && !e.altKey && !e.shiftKey;
  if (bare && e.code === "Escape") return stop();
  if (bare && e.code === "Backspace") {
    stop();
    return emit("record", "");
  }
  const main = keyName(e.code);
  if (!main) return;
  if (bare && !/^F([1-9]|1[0-2])$/.test(main)) return emit("invalid", "Cần Ctrl, Alt hoặc Shift (riêng F1–F12 dùng một mình được)");
  stop();
  emit("record", [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", main].filter(Boolean).join("+"));
}
function start() {
  if (recording.value) return stop();
  recording.value = true;
  window.addEventListener("keydown", onKey, true);
}
function stop() {
  recording.value = false;
  window.removeEventListener("keydown", onKey, true);
}
onUnmounted(stop);
</script>

<template>
  <button type="button" class="kb" :class="{ rec: recording }" :aria-label="`Đổi phím ${label}`" @click="start" @blur="stop">
    {{ recording ? "Bấm phím mới…" : value || "Chưa gán" }}
  </button>
</template>

<style scoped>
.kb { min-width: 140px; font-variant-numeric: tabular-nums; }
.kb.rec { border-color: var(--gold); color: var(--gold); }
</style>
