<script setup lang="ts">
import Icon from "../icons/Icon.vue";
import { computed, ref, watch } from "vue";

const props = defineProps<{ areaCode: string | null | undefined; storageKey?: string; defaultOpen?: boolean }>();

type ZoneIndex = Record<string, string[]>;
let indexPromise: Promise<ZoneIndex> | null = null;
function loadIndex(): Promise<ZoneIndex> {
  indexPromise ??= fetch("/zones/index.json")
    .then((r) => (r.ok ? r.json() : { zones: {} }))
    .then((j) => (j?.zones ?? {}) as ZoneIndex)
    .catch(() => ({}) as ZoneIndex);
  return indexPromise;
}

const zones = ref<ZoneIndex>({});
loadIndex().then((z) => (zones.value = z));

const path = ref(""); // "" = cấp 1; "2" / "2_1" = đang xem con của ảnh đó
const big = ref<string | null>(null);

const files = computed(() => zones.value[(props.areaCode ?? "").toUpperCase()] ?? []);
watch(
  () => props.areaCode,
  () => {
    path.value = "";
    big.value = null;
  },
);

const isX = (n: string) => /^x(_x)*$/i.test(n);
const depth = computed(() => (path.value ? path.value.split("_").length : 0));

// Cấp 1: "<n>", "x", "y"; cấp sâu hơn: con trực tiếp "<P>_<m>" và ảnh tổng "x(_x){depth}".
const items = computed(() => {
  const p = path.value;
  const lo = files.value.map((f) => f.toLowerCase());
  const set = new Set(lo);
  if (!p) return lo.filter((n) => /^(\d+|x|y)$/.test(n));
  const kids = lo.filter((n) => n.startsWith(p + "_") && !n.slice(p.length + 1).includes("_"));
  const sum = "x" + "_x".repeat(depth.value);
  return set.has(sum) ? [...kids, sum] : kids;
});

function hasKids(n: string): boolean {
  if (isX(n) || n === "y") return false;
  return files.value.some((f) => f.toLowerCase().startsWith(n + "_"));
}
function url(n: string): string {
  return `/zones/${(props.areaCode ?? "").toLowerCase()}__${n}.jpg`;
}
function click(n: string) {
  if (hasKids(n)) path.value = n;
  else big.value = url(n);
}
function up() {
  const i = path.value.lastIndexOf("_");
  path.value = i < 0 ? "" : path.value.slice(0, i);
}

const lsKey = `zoneLayouts.open.${props.storageKey ?? "default"}`;
const saved = localStorage.getItem(lsKey);
const open = ref(saved == null ? props.defaultOpen !== false : saved === "1");
function toggle() {
  open.value = !open.value;
  localStorage.setItem(lsKey, open.value ? "1" : "0");
}
</script>

<template>
  <div v-if="areaCode" class="zl">
    <div class="zl-head">
      <span class="zl-title" role="button" tabindex="0" @click="toggle"><Icon :name="open ? 'chevron-down' : 'chevron-right'" :size="14" /> Bố cục vùng</span>
      <template v-if="open && files.length">
        <button v-if="path" class="zl-btn" @click="up">◀ Quay lại</button>
        <button class="zl-btn" title="Chú giải ký hiệu" @click="big = '/zones/explanation.jpg'">?</button>
      </template>
    </div>
    <template v-if="open">
      <div v-if="!files.length" class="zl-empty">Chưa có ảnh bố cục cho vùng này</div>
      <template v-else>
        <div class="zl-row">
          <img
            v-for="n in items"
            :key="areaCode + n"
            :src="url(n)"
            :class="{ kids: hasKids(n) }"
            :title="hasKids(n) ? 'Bấm để xem chi tiết hơn' : 'Bấm để phóng to'"
            loading="lazy"
            role="button"
            tabindex="0"
            @click="click(n)"
          />
        </div>
      </template>
    </template>
    <div v-if="big" class="zl-over" role="button" tabindex="0" aria-label="Đóng ảnh" @click="big = null">
      <img :src="big" />
    </div>
  </div>
</template>

<style scoped>
.zl { margin-top: 8px; }
.zl-head { display: flex; align-items: center; gap: 6px; }
.zl-title { cursor: pointer; font-weight: 600; flex: 1; }
.zl-btn { padding: 0 6px; font-size: var(--fs-s); }
.zl-empty { opacity: 0.5; font-size: var(--fs-s); margin-top: 4px; }
.zl-row { display: flex; gap: 6px; overflow-x: auto; margin-top: 4px; padding-bottom: 4px; }
.zl-row img { height: 96px; flex: none; cursor: zoom-in; border: 1px solid var(--border, #444); border-radius: 3px; }
.zl-row img.kids { cursor: pointer; border-color: var(--gold, #c9a227); }
.zl-over {
  position: fixed; inset: 0; z-index: 1000; background: rgba(0, 0, 0, 0.88);
  display: flex; align-items: center; justify-content: center; overflow: auto; cursor: zoom-out;
}
.zl-over img { max-width: 100%; max-height: 100%; object-fit: contain; }
</style>
