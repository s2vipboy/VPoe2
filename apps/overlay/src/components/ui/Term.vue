<script setup lang="ts">
// Thuật ngữ game: tiếng Anh; bản Việt trong tooltip (gạch chân chấm mờ). Công tắc "Hiện tiếng Việt bên cạnh"
// hoặc prop `inline` → kiểu cũ (chữ Việt nhỏ, mờ bên cạnh / bên dưới khi `stack`).
import { computed } from "vue";
import { vi as lookup } from "../../terms";
import { showViInline } from "../../uiPrefs";
import Tip from "./Tip.vue";

const props = defineProps<{ en: string; vi?: string | null; stack?: boolean; inline?: boolean }>();
const viText = computed(() => (props.vi !== undefined ? props.vi : lookup(props.en)));
const old = computed(() => props.inline || showViInline.value);
</script>

<template>
  <span v-if="old || !viText" class="term" :class="{ stack }"><span class="en">{{ en }}</span><span v-if="viText" class="vi">{{ viText }}</span></span>
  <Tip v-else :text="viText"><span class="term hasvi"><span class="en">{{ en }}</span></span></Tip>
</template>

<style scoped>
.term { display: inline; }
.term .vi { margin-left: 0.4em; font-size: var(--fs-s); color: var(--dim); font-weight: normal; font-family: inherit; text-transform: none; letter-spacing: 0; }
.term.stack { display: inline-flex; flex-direction: column; align-items: inherit; line-height: 1.15; }
.term.stack .vi { margin-left: 0; }
.term.hasvi .en { text-decoration: underline dotted rgba(160, 150, 130, 0.45); text-underline-offset: 3px; cursor: help; }
</style>
