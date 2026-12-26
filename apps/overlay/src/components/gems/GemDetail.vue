<script setup lang="ts">
// Chỉ số của một gem ở đúng level: dòng gốc, câu Việt ngay dưới, từ khoá bấm được. Dữ liệu ExileDB đã tải về máy, không gọi mạng.
import { computed, ref, watch } from "vue";
import { api } from "../../api";
import { gemRows, pickLevel, type GemRec } from "../../gemLines";
import { statViParts } from "../../statVi";
import KeywordText from "../ui/KeywordText.vue";
import IconBtn from "../ui/IconBtn.vue";

/** `level`: level gem trong build. Không có thì lấy level cao nhất dùng được ở `charLevel`. */
const props = defineProps<{ name: string; level?: number | null; charLevel?: number | null }>();
defineEmits<{ close: [] }>();

const rec = ref<GemRec | null>(null);
const loading = ref(true);
let seq = 0;
watch(() => props.name, async (n) => {
  const my = ++seq;
  loading.value = true;
  const r = (await api.gamedataLookup("gems", n).catch(() => null)) as GemRec | null;
  if (my !== seq) return;
  rec.value = r;
  loading.value = false;
}, { immediate: true });

const lv = computed(() => (rec.value ? pickLevel(rec.value.levels, props) : null));
const many = computed(() => (rec.value?.levels.length ?? 0) > 1);
const facts = computed(() => (lv.value ? [`Level ${lv.value.level}`, lv.value.cost ?? ""].filter(Boolean).join(" · ") : ""));
const short = computed(() => many.value && props.level != null && lv.value != null && lv.value.level !== props.level);
const rows = computed(() => (lv.value?.lines ?? [])
  .flatMap((l) => gemRows(l, (s) => !!statViParts(s)))
  .map((r, i, a) => ({ ...r, vi: statViParts(r.text), head: r.part && r.part !== a[i - 1]?.part ? r.part : "" })));
</script>

<template>
  <div class="gd">
    <div class="gd-h">
      <b>{{ name }}</b><span class="dim">{{ facts }}</span>
      <IconBtn class="gd-x" icon="close" tip="Đóng" @click="$emit('close')" />
    </div>
    <div v-if="loading" class="dim">Đang tải…</div>
    <div v-else-if="!lv" class="dim">Chưa có chỉ số của gem này. Vào Cài đặt → Dữ liệu &amp; sự cố để tải dữ liệu game.</div>
    <template v-else>
      <div v-if="short" class="dim">Dữ liệu không có level {{ level }}, đang hiện level {{ lv.level }}.</div>
      <div v-if="many && level == null && charLevel != null" class="dim">Level gem cao nhất dùng được khi nhân vật level {{ charLevel }}.</div>
      <div v-for="(r, i) in rows" :key="`${lv.level}:${i}`">
        <div v-if="r.head" class="gd-part">{{ r.head }}</div>
        <div class="gd-en">{{ r.text }}</div>
        <KeywordText v-if="r.vi" :parts="r.vi" />
      </div>
      <div v-if="!rows.length" class="dim">Gem này không có dòng chỉ số.</div>
      <div class="dim gd-f">
        Chỉ số gốc của gem, chưa tính Quality, support và đồ.
        <button v-if="rec?.page" type="button" class="gd-src" @click="api.openExiledb(rec.page).catch(() => {})">Nguồn: ExileDB</button>
      </div>
    </template>
  </div>
</template>

<style scoped>
.gd { display: flex; flex-direction: column; gap: 6px; padding: 8px 10px; background: var(--pop); border: 1px solid var(--border); border-radius: var(--radius); font-size: var(--fs); }
.gd-h { display: flex; align-items: center; gap: 8px; font-size: var(--fs); }
.gd-x { margin-left: auto; }
.gd-part { margin-top: 4px; color: var(--gold); font-weight: 600; }
.gd-en { color: var(--mod); }
.gd-f { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; }
.gd-src { min-height: 28px; font-size: var(--fs); }
</style>
