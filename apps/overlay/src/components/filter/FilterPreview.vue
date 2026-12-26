<script setup lang="ts">
// Xem trước nhãn đồ rơi: file đã cài, hoặc filter gốc tải thử cho lựa chọn chưa cài (spec 36 §6, 37 §7).
import { computed, onMounted, ref, watch } from "vue";
import { api, type FilterPreviewData } from "../../api";
import Segmented from "../ui/Segmented.vue";

const props = defineProps<{ title: string; installed: boolean; rev: string }>();
const AREAS = [
  { id: "40", label: "Campaign" },
  { id: "70", label: "Tier 1–10" },
  { id: "80", label: "Tier 11+" },
];
const area = ref("80");
/** null: đang tải hoặc lỗi. */
const data = ref<FilterPreviewData | null>(null);
const err = ref<string | null>(null);
/** Trả lời về trễ của lựa chọn cũ thì bỏ. */
let seq = 0;

async function load() {
  const mine = ++seq;
  err.value = null;
  try {
    const got = await api.filterPreview(Number(area.value), props.installed);
    if (mine === seq) data.value = got;
  } catch (e) {
    if (mine !== seq) return;
    data.value = null;
    err.value = String(e);
  }
}
onMounted(load);
watch(area, load);
watch(() => `${props.installed}|${props.rev}`, () => {
  data.value = null;
  void load();
});
// Món có cột sáng đứng trước, để cột không chen giữa các hàng nhãn.
const drops = computed(() => (data.value?.items ?? []).filter((i) => i.show).sort((a, b) => Number(!!b.beam) - Number(!!a.beam)));
const hidden = computed(() => (data.value?.items ?? []).filter((i) => !i.show).map((i) => i.label).join(", "));
/** Cỡ chữ trong game (18–45) thu về cỡ trên trang, không dưới 12px. */
const px = (size: number) => `${Math.max(12, Math.round(size * 0.4))}px`;
</script>

<template>
  <header>
    <h2>{{ title }}</h2>
    <slot />
    <Segmented v-model="area" :items="AREAS" label="Xem trước" />
  </header>
  <div class="ground">
    <p v-if="err" class="error" role="alert">{{ err }}</p>
    <p v-else-if="!data" class="dim" role="status"><span class="spin" /> Đang tải mẫu…</p>
    <template v-else>
      <ul>
        <li v-for="(it, i) in drops" :key="i">
          <span v-if="it.beam" class="beam" :style="{ background: `linear-gradient(to top, ${it.beam}, transparent)` }" />
          <span class="tag" :style="{ fontSize: px(it.fontSize), color: it.text, background: it.background, borderColor: it.border }">{{ it.label }}</span>
        </li>
      </ul>
      <p v-if="hidden" class="dim">Đang ẩn: {{ hidden }}</p>
      <p v-else class="dim">Chặng này không ẩn món nào trong mẫu.</p>
      <p v-if="!data.installed" class="dim">Xem trước filter gốc, chưa gồm phần VPoe2 thêm.</p>
    </template>
  </div>
</template>

<style scoped>
header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--s2) var(--s3); padding: var(--s2) var(--s4); }
h2 { margin: 0; color: var(--gold); }
.ground { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s2); min-height: 230px; padding: var(--s3) var(--s2); background: var(--well); text-align: center; }
.ground p { margin: 0; font-size: var(--fs); }
ul { display: flex; flex-wrap: wrap; justify-content: center; align-items: flex-end; gap: var(--s1); max-width: 440px; list-style: none; margin: 0; padding: 0; }
li { display: flex; flex-direction: column; align-items: center; max-width: 100%; }
.beam { width: 4px; height: 36px; filter: blur(1px); }
.tag { padding: 0.25em 0.6em; border: 1px solid transparent; font-family: "Palatino Linotype", Georgia, serif; font-weight: 600; line-height: 1.1; }
</style>
