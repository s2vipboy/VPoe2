<script setup lang="ts">
// Dòng chỉ số: tiếng Anh nguyên gốc như trong game; rê chuột mới hiện giải thích tiếng Việt.
// Bật "Tiếng Việt bên cạnh thuật ngữ" trong Cài đặt thì hiện luôn bên dưới.
import { computed } from "vue";
import { statVi } from "../../statVi";
import { showViInline } from "../../uiPrefs";
import Tip from "./Tip.vue";

const props = defineProps<{ text: string }>();
const vi = computed(() => statVi(props.text));
</script>

<template>
  <Tip v-if="vi && !showViInline" :text="vi"><span class="tvi">{{ text }}</span></Tip>
  <span v-else>{{ text }}<span v-if="vi" class="st-vi">{{ vi }}</span></span>
</template>

<style scoped>
.st-vi { display: block; font-weight: 400; font-size: var(--fs-s); color: var(--dim); }
</style>
