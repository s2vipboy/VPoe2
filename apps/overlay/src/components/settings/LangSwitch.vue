<script setup lang="ts">
// Đổi ngôn ngữ: Rust lưu rồi báo mọi cửa sổ nạp lại (main.ts).
import { ref } from "vue";
import { api } from "../../api";
import { isEn, type Lang } from "../../i18n";
import Segmented from "../ui/Segmented.vue";

const err = ref<string | null>(null);
// Tên ngôn ngữ luôn viết bằng chính ngôn ngữ đó.
const items = [{ id: "vi", label: "Tiếng Việt" }, { id: "en", label: "English" }];
async function pick(id: string) {
  err.value = null;
  try {
    await api.setLang(id as Lang);
  } catch (e) {
    err.value = String(e);
  }
}
</script>

<template>
  <span>
    <Segmented :model-value="isEn() ? 'en' : 'vi'" :items="items" label="Language" @update:model-value="pick" />
    <span v-if="err" class="error">{{ err }}</span>
  </span>
</template>
