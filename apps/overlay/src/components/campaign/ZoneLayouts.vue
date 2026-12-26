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
  <section v-if="areaCode" class="zl">
    <div class="hd">
      <button type="button" class="fold" :aria-expanded="open" @click="toggle"><Icon :name="open ? 'chevron-down' : 'chevron-right'" :size="14" />Bố cục vùng</button>
      <span v-if="open && files.length" class="r">
        <button v-if="path" type="button" class="lk" @click="up">Quay lại</button>
        <button type="button" class="lk" @click="big = '/zones/explanation.jpg'">Chú giải</button>
      </span>
    </div>
    <template v-if="open">
      <div v-if="!files.length" class="dim">Chưa có ảnh bố cục cho vùng này</div>
      <div v-else class="imgs">
        <button v-for="n in items" :key="areaCode + n" type="button" :class="{ kids: hasKids(n) }" :title="hasKids(n) ? 'Bấm để xem chi tiết hơn' : 'Bấm để phóng to'" @click="click(n)"><img :src="url(n)" loading="lazy" alt="" /></button>
      </div>
    </template>
    <div v-if="big" class="over" role="button" tabindex="0" aria-label="Đóng ảnh" @click="big = null" @keydown.esc="big = null">
      <img :src="big" alt="" />
    </div>
  </section>
</template>

<style scoped>
.zl { border-top: 1px solid var(--border-faint); padding-top: var(--s1); }
.hd, .r { display: flex; align-items: center; gap: var(--s3); }
.r { margin-left: auto; }
.fold { display: inline-flex; align-items: center; gap: var(--s1); padding: 0; background: transparent; border-color: transparent; }
.fold:hover:not(:disabled) { border-color: transparent; color: var(--gold); }
.imgs { display: flex; gap: var(--s2); overflow-x: auto; padding: var(--s1) 0; }
.imgs button { flex: none; height: 96px; padding: 0; overflow: hidden; cursor: zoom-in; background: var(--well); }
.imgs button.kids { cursor: pointer; border-color: var(--gold); }
.imgs img { display: block; height: 100%; }
.over { position: fixed; inset: 0; z-index: 1000; background: rgba(0, 0, 0, 0.88); display: flex; align-items: center; justify-content: center; overflow: auto; cursor: zoom-out; }
.over img { max-width: 100%; max-height: 100%; object-fit: contain; }
</style>
