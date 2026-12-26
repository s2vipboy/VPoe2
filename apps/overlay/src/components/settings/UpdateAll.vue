<script setup lang="ts">
// Một nút kiểm và cập nhật mọi thứ app dùng.
import { api, type UpdateStep } from "../../api";
import { useUpdates } from "../../updates";

const { steps, busy, err, run } = useUpdates();
const ROWS: [UpdateStep["id"], string, string][] = [
  ["app", "VPoe2", "Có bản mới thì bạn tự tải và cài"],
  ["pob2", "pob2", "Tính DPS và EHP. Cài mới khoảng 60 MB"],
  ["data", "Dữ liệu game", "Từ ExileDB, thường chậm vài ngày sau patch"],
  ["prices", "Giá", "Currency và unique từ poe.ninja"],
  ["filter", "Item filter", "Chỉ filter bạn đã cài từ app"],
];
const WORD: Record<UpdateStep["state"], string> = {
  run: "Đang làm", ok: "Mới nhất", done: "Đã cập nhật", new: "Có bản mới", wait: "Chờ nguồn", skip: "Bỏ qua", error: "Lỗi",
};
const openRelease = () => api.openAppRelease().catch((e) => (err.value = String(e)));
</script>

<template>
  <section class="pane">
    <div class="hd">
      <div><h2>Cập nhật</h2><span class="dim">Bấm khi có patch mới, hoặc khi app báo thiếu pob2.</span></div>
      <button type="button" class="primary" :disabled="busy" @click="run('all')">{{ busy ? "Đang cập nhật…" : "Cập nhật tất cả" }}</button>
    </div>
    <div v-if="err" class="error" role="alert">{{ err }}</div>
    <table class="dt" role="status">
      <tbody>
        <tr v-for="[id, name, desc] in ROWS" :key="id">
          <td class="nm">{{ name }}</td>
          <td class="d dim">{{ steps[id]?.note || desc }}</td>
          <td class="n">
            <button v-if="steps[id]?.state === 'new'" type="button" @click="openRelease">Mở trang tải</button>
            <span v-else-if="steps[id]" :class="['st', steps[id]!.state]">{{ WORD[steps[id]!.state] }}</span>
          </td>
        </tr>
      </tbody>
    </table>
  </section>
</template>

<style scoped>
.hd { display: flex; align-items: center; justify-content: space-between; gap: var(--s3); margin-bottom: var(--s2); }
.hd button { flex: none; }
.nm { white-space: nowrap; }
.d { width: 100%; overflow-wrap: anywhere; }
.st.ok, .st.done { color: var(--ok); }
.st.run, .st.wait { color: var(--amber); }
.st.skip { color: var(--dim); }
.st.error { color: var(--warn); }
</style>
