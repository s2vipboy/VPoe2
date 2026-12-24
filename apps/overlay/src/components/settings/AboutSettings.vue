<script setup lang="ts">
import { onMounted, ref } from "vue";
import { getVersion } from "@tauri-apps/api/app";
import Hint from "../ui/Hint.vue";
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
  <div>
    <h3>Phiên bản</h3>
    <div>
      v{{ version || "?" }}
      <Hint>
        <div>Overlay cho Path of Exile 2: kiểm đồ theo build (pob2), theo dõi leveling và campaign từ Client.txt, kho &amp; craft, tổng quan phiên chơi.</div>
      </Hint>
    </div>

    <h3>Luật GGG <Hint>
      <div>Mỗi lần bấm phím: tối đa 1 lần gửi phím copy và 1 lần đọc clipboard, chỉ khi game đang active.</div>
      <div>Client.txt chỉ đọc khi bấm phím, trừ khi bạn tự bật Tự theo dõi.</div>
      <div>Không đọc bộ nhớ game, không chèn code, không bắt gói mạng, không ghi vào thư mục game.</div>
      <div>Dữ liệu chỉ nằm trên máy.</div>
    </Hint></h3>
    <div class="row">
      <button @click="reviewDisclosure">Màn giới thiệu</button>
      <button @click="rerunSetup">Thiết lập lại</button>
    </div>
    <div v-if="err" class="error">{{ err }}</div>
  </div>
</template>
