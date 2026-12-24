<script setup lang="ts">
// Một nút kiểm và cập nhật mọi thứ app dùng.
import { watch } from "vue";
import { api, type UpdateStep } from "../../api";
import { useUpdates } from "../../updates";
import Hint from "../ui/Hint.vue";

const emit = defineEmits<{ (e: "done"): void }>();
const { steps, busy, err, run } = useUpdates();
const ROWS: [UpdateStep["id"], string, string][] = [
  ["app", "VPoe2", "Chỉ kiểm. Có bản mới thì bạn tự tải và cài."],
  ["pob2", "pob2", "Tính DPS và EHP. Chưa có thì cài mới, khoảng 60 MB, từ GitHub của pob4agents."],
  ["data", "Dữ liệu game", "Gem, unique, base, rune, anoint, lấy từ ExileDB. Trang này thường cập nhật chậm vài ngày sau patch."],
  ["prices", "Giá", "Currency và unique từ poe.ninja."],
  ["filter", "Item filter", "Chỉ cập nhật filter bạn đã cài từ app."],
];
const WORD: Record<UpdateStep["state"], string> = {
  run: "Đang làm", ok: "Mới nhất", done: "Đã cập nhật", new: "Có bản mới", wait: "Chờ nguồn", skip: "Bỏ qua", error: "Lỗi",
};
// Theo `busy` chứ không theo cú bấm: trang có thể đã dựng lại giữa chừng.
watch(busy, (b) => { if (!b) emit("done"); });
const openRelease = () => api.openAppRelease().catch((e) => (err.value = String(e)));
</script>

<template>
  <section>
    <h3>
      Cập nhật
      <Hint text="Bấm khi game có patch mới, hoặc khi app báo thiếu pob2. Đang chơi vẫn bấm được, nhưng lúc cài pob2 thì tạm chưa so món được." />
    </h3>
    <button type="button" class="primary" :disabled="busy" @click="run('all')">{{ busy ? "Đang cập nhật…" : "Cập nhật tất cả" }}</button>
    <div v-if="err" class="error">{{ err }}</div>
    <ul class="rows" role="status">
      <li v-for="[id, name, hint] in ROWS" :key="id">
        <b>{{ name }}</b> <Hint :text="hint" />
        <template v-if="steps[id]">
          <span :class="['st', steps[id]!.state]">{{ WORD[steps[id]!.state] }}</span>
          <span class="dim note">{{ steps[id]!.note }}</span>
          <button v-if="steps[id]!.state === 'new'" type="button" @click="openRelease">Mở trang tải</button>
        </template>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.rows { list-style: none; margin: 8px 0 12px; padding: 0; }
.rows li { display: flex; align-items: center; gap: 6px; min-height: 28px; }
.rows b { flex: none; }
.note { min-width: 0; overflow-wrap: anywhere; }
.st { flex: none; }
.st.ok, .st.done { color: var(--ok); }
.st.new, .st.run, .st.wait { color: var(--amber); }
.st.skip { color: var(--dim); }
.st.error { color: var(--warn); }
</style>
