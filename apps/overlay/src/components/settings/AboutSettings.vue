<script setup lang="ts">
import { onMounted, ref } from "vue";
import { getVersion } from "@tauri-apps/api/app";
import { api } from "../../api";

const emit = defineEmits<{ (e: "disclosure-reset"): void; (e: "refresh"): void }>();
const version = ref("");
const err = ref<string | null>(null);

async function reviewDisclosure() {
  err.value = null;
  try {
    await api.resetDisclosure();
    emit("disclosure-reset");
  } catch (e) {
    err.value = String(e);
  }
}

async function rerunSetup() {
  err.value = null;
  try {
    await api.setSetupDone(false);
    emit("refresh");
  } catch (e) {
    err.value = String(e);
  }
}

onMounted(async () => {
  try {
    version.value = await getVersion();
  } catch (e) {
    err.value = String(e);
  }
});
</script>

<template>
  <section class="pane">
    <div class="hd">
      <h2>VPoe2 <span class="dim v">{{ version || "?" }}</span></h2>
      <button type="button" @click="reviewDisclosure">Màn giới thiệu</button>
      <button type="button" @click="rerunSetup">Thiết lập lại</button>
    </div>
    <details>
      <summary>App làm gì và không làm gì trong game</summary>
      <ul>
        <li>Mỗi lần bấm phím: tối đa 1 lần gửi phím copy và 1 lần đọc clipboard, chỉ khi game đang active.</li>
        <li>Client.txt chỉ đọc khi bấm phím, trừ khi bạn tự bật Tự theo dõi.</li>
        <li>Không đọc bộ nhớ game, không chèn code, không bắt gói mạng, không ghi vào thư mục game.</li>
        <li>Dữ liệu chỉ nằm trên máy.</li>
      </ul>
    </details>
    <div v-if="err" class="error" role="alert">{{ err }}</div>
  </section>
</template>

<style scoped>
.hd { display: flex; align-items: center; gap: var(--s2); }
.hd h2 { margin-right: auto; }
.v { font-size: var(--fs); font-weight: 400; }
</style>
