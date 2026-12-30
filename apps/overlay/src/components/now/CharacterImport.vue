<script setup lang="ts">
// Nạp nhân vật đang chơi: link poe.ninja, mã PoB2 hoặc file .xml. Đã nạp bằng link thì một nút Cập nhật.
import { ref } from "vue";
import { api, type CharacterView } from "../../api";
import { since } from "../../price";
import Hint from "../ui/Hint.vue";

defineProps<{ who: CharacterView | null; active: boolean }>();
const emit = defineEmits<{ (e: "loaded"): void }>();
const text = ref("");
const busy = ref<"" | "read" | "update" | "file" | "clear">("");
const err = ref<string | null>(null);
const open = ref(false);

/** Trang nhận nhân vật mới qua sự kiện `build-changed`. */
async function run(what: typeof busy.value, f: () => Promise<unknown>) {
  if (busy.value) return;
  busy.value = what;
  err.value = null;
  try {
    await f();
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = "";
  }
}
const read = () => run("read", async () => { await api.characterImport(text.value.trim()); text.value = ""; open.value = false; emit("loaded"); });
const update = () => run("update", async () => { await api.characterImport(null); emit("loaded"); });
const file = () => run("file", async () => { const p = await api.pickPobXml(); if (p) { await api.pobImportFile(p); open.value = false; emit("loaded"); } });
/** Nạp lại link cũ; nạp bằng mã hoặc file thì mở ô để dán mã mới. */
function reload(link: boolean) {
  if (link) void update();
  else open.value = true;
}
defineExpose({ reload });
const clear = () => run("clear", async () => { await api.pobCurrentClear(); open.value = false; });
</script>

<template>
  <div class="ci">
    <Teleport v-if="active && who" defer to="#page-actions">
      <button v-if="who.hasLink" type="button" :disabled="!!busy" :title="`Nạp lại link đã dùng, lần trước cách đây ${since(who.at)}`" @click="update">{{ busy === "update" ? "Đang nạp…" : "Nạp lại" }}</button>
      <button type="button" :aria-expanded="open" @click="open = !open">{{ who.worn ? "Nạp cả nhân vật" : "Đổi nhân vật" }}</button>
    </Teleport>
    <template v-if="!who || open">
      <div class="row">
        <input v-model="text" type="text" aria-label="Link poe.ninja hoặc mã PoB2 của bạn" placeholder="Link poe.ninja hoặc mã PoB2 của bạn" :disabled="!!busy" @keyup.enter="text.trim() && read()" />
        <button class="nowrap" :class="{ primary: !who || who.worn }" :disabled="!!busy || !text.trim()" @click="read">{{ busy === "read" ? "Đang nạp…" : "Nạp nhân vật" }}</button>
        <Hint text="Mở nhân vật của bạn trên poe.ninja rồi chép link, hoặc bấm Copy PoB Code. Game không cho app đọc gem và cây trực tiếp. Dữ liệu chỉ nằm trên máy này." />
      </div>
      <div class="row">
        <button type="button" :disabled="!!busy" @click="file">Chọn file .xml…</button>
        <button v-if="who" type="button" :disabled="!!busy" @click="clear">{{ who.worn ? "Bỏ các món đã thay" : "Bỏ nhân vật này" }}</button>
      </div>
    </template>
    <div v-if="err" class="error" role="alert">{{ err }}</div>
  </div>
</template>

<style scoped>
.ci:not(:has(.row, .error)) { display: none; }
.row { align-items: center; flex-wrap: wrap; margin: 0 0 var(--s2); }
.row input { flex: 1; min-width: 220px; width: auto; }
</style>
