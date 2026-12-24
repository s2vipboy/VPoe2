<script setup lang="ts">
// Giờ tương đối; tooltip = giờ đầy đủ. Nhận ISO hoặc "YYYY/MM/DD HH:MM:SS" (Client.txt).
import { computed, onBeforeUnmount, ref } from "vue";
import Tip from "./Tip.vue";

const props = defineProps<{ at: string | null | undefined }>();
const now = ref(Date.now());
const timer = window.setInterval(() => (now.value = Date.now()), 30000);
onBeforeUnmount(() => window.clearInterval(timer));

const date = computed<Date | null>(() => {
  const s = props.at?.trim();
  if (!s) return null;
  const m = /^(\d{4})\/(\d{2})\/(\d{2}) (\d{2}):(\d{2}):(\d{2})$/.exec(s);
  const d = m ? new Date(+m[1], +m[2] - 1, +m[3], +m[4], +m[5], +m[6]) : new Date(s);
  return Number.isNaN(d.getTime()) ? null : d;
});

const pad = (n: number) => String(n).padStart(2, "0");
const text = computed(() => {
  const d = date.value;
  if (!d) return "—";
  const diff = Math.max(0, now.value - d.getTime());
  const min = Math.floor(diff / 60000);
  if (min < 1) return "vừa xong";
  if (min < 60) return `${min} phút trước`;
  const startToday = new Date(now.value);
  startToday.setHours(0, 0, 0, 0);
  if (d.getTime() >= startToday.getTime()) return `${Math.floor(min / 60)} giờ trước`;
  if (d.getTime() >= startToday.getTime() - 86400000) return "hôm qua";
  return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}`;
});
const full = computed(() => (date.value ? date.value.toLocaleString("vi-VN", { hour12: false }) : ""));
</script>

<template>
  <Tip :text="full" :disabled="!full"><span class="ago">{{ text }}</span></Tip>
</template>
