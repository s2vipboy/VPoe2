<script setup lang="ts">
// Dòng chỉ số: tiếng Anh nguyên gốc như trong game; rê chuột mới hiện câu tiếng Việt, từ khoá trong đó bấm được ra thẻ giải thích.
// Bật "Tiếng Việt bên cạnh thuật ngữ" trong Cài đặt thì hiện luôn bên dưới.
import { computed } from "vue";
import { keywordCard, statViParts } from "../../statVi";
import { showViInline } from "../../uiPrefs";
import KeywordText from "./KeywordText.vue";
import Tip from "./Tip.vue";

const props = defineProps<{ text: string }>();
const parts = computed(() => statViParts(props.text));
const hasCard = computed(() => !!parts.value?.some((p) => p.key && keywordCard(p.key)));
</script>

<template>
  <Tip v-if="parts && !showViInline" :interactive="hasCard">
    <span class="tvi">{{ text }}</span>
    <template #tip="{ replace }"><KeywordText :parts="parts" @resized="replace" /></template>
  </Tip>
  <span v-else>{{ text }}<span v-if="parts" class="st-vi"><KeywordText :parts="parts" /></span></span>
</template>

<style scoped>
.st-vi { display: block; font-weight: 400; font-size: var(--fs-s); color: var(--dim); }
</style>
