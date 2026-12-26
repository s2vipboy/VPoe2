<script setup lang="ts">
// Đồ → Craft: bàn craft từng bước; "Đã lưu" gồm craft đã lưu và lộ trình pob2; "Tìm lộ trình" để pob2 tự tìm.
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { api, type CraftGuide, type Incoming } from "../api";
import { HANDOFF, takeOver, type SavedCraft } from "../craft/saved";
import Bench from "./craft/Bench.vue";
import FreeCraft from "./craft/FreeCraft.vue";
import GuideView from "./craft/GuideView.vue";
import SavedCrafts from "./craft/SavedCrafts.vue";

const props = defineProps<{ incoming: Incoming | null; active?: boolean }>();
const emit = defineEmits<{ (e: "ready", v: boolean): void }>();

const mode = ref<"bench" | "saved" | "guide" | "free">("bench");
const bench = ref<InstanceType<typeof Bench> | null>(null);
const guides = ref<CraftGuide[]>([]);
const guideId = ref("");
const guide = computed(() => guides.value.find((g) => g.id === guideId.value) ?? null);
const err = ref<string | null>(null);
async function load() {
  err.value = null;
  try {
    guides.value = await api.listCrafts();
  } catch (e) {
    err.value = String(e);
  }
}
function openGuide(id: string) {
  guideId.value = id;
  mode.value = "guide";
}
async function openSaved(s: SavedCraft) {
  mode.value = "bench";
  await nextTick();
  bench.value?.load(s);
}
async function found(id: string) {
  await load();
  openGuide(id);
}
/** Món gửi từ Kiểm giá ("Craft tiếp món này"). */
async function take() {
  const v = takeOver();
  if (!v) return;
  mode.value = "bench";
  await nextTick();
  await bench.value?.openText(v.text, v.item);
}
const onStorage = (e: StorageEvent) => { if (e.key === HANDOFF && e.newValue) void take(); };
onMounted(() => {
  void load();
  void take();
  window.addEventListener("storage", onStorage);
});
onUnmounted(() => window.removeEventListener("storage", onStorage));
watch(() => props.active, (v) => { if (v) void load(); });
// Đang xem một lộ trình có mục tiêu: phím Kiểm giá gửi món vào đây để tính bước kế.
watch(() => mode.value === "guide" && !!guide.value?.target, (v) => emit("ready", v), { immediate: true });
</script>

<template>
  <div>
    <Teleport v-if="active" defer to="#page-actions">
      <template v-if="mode === 'bench'">
        <button type="button" title="Chọn mod muốn có, pob2 tìm cách craft và chi phí" @click="mode = 'free'">Tìm lộ trình</button>
        <button type="button" @click="mode = 'saved'">Đã lưu</button>
        <button type="button" title="Ctrl+C món trong game trước" @click="bench?.fromHeld()">Lấy món</button>
      </template>
      <template v-else>
        <button v-if="mode === 'guide'" type="button" @click="mode = 'saved'">Đã lưu</button>
        <button type="button" @click="mode = 'bench'">Về món đang craft</button>
      </template>
    </Teleport>
    <div v-if="err" class="error">{{ err }}</div>
    <Bench v-show="mode === 'bench'" ref="bench" :active="!!active && mode === 'bench'" />
    <SavedCrafts v-if="mode === 'saved'" :guides="guides" @open="openSaved" @guide="openGuide" />
    <GuideView v-else-if="mode === 'guide' && guide" :guide="guide" :incoming="incoming" />
    <FreeCraft v-else-if="mode === 'free'" @saved="found" />
  </div>
</template>
