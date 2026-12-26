<script setup lang="ts">
// Thẻ món cạnh ô đồ. Rê chuột: chỉ để đọc. Bấm ô: thẻ đứng yên, có bảng so với bộ đồ kia và nút tìm món.
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import type { GearItem } from "../../api";
import { pairRows, sameItem, slotLabel } from "../../character";
import { pageZoom } from "../../fitHeight";
import { pageRequest } from "../../nav";
import { rarityColor } from "../../rarity";
import IconBtn from "../ui/IconBtn.vue";
import GearCard from "./GearCard.vue";

/** `mode`: `item` là đồ đang mặc hay đồ của build; `twin` là món cùng ô bên kia; `compare`: có bộ bên kia để so. */
const props = defineProps<{ item: GearItem; twin: GearItem | null; compare: boolean; mode: "now" | "goal"; anchor: HTMLElement; pinned: boolean }>();
const emit = defineEmits<{ (e: "close"): void }>();

const same = computed(() => sameItem(props.item, props.twin));
const rows = computed(() => (props.pinned && props.twin && !same.value ? (props.mode === "now" ? pairRows(props.item, props.twin) : pairRows(props.twin, props.item)) : []));
/** Trang Nâng cấp chỉ tìm được các ô này. */
const canUpgrade = computed(() => !/^(Charm|Flask|Jewel)/.test(props.item.slot));
function upgrade() {
  pageRequest.value = `build:upgrade:${props.item.slot}`;
  emit("close");
}

const box = ref<HTMLElement | null>(null);
const pos = ref({ left: 0, top: 0 });
/** Bên phải ô, hết chỗ thì bên trái; luôn nằm trọn trong cửa sổ. */
async function place() {
  await nextTick();
  if (!box.value) return;
  const z = pageZoom(), r = props.anchor.getBoundingClientRect(), w = box.value.offsetWidth, h = box.value.offsetHeight;
  const vw = window.innerWidth / z, vh = window.innerHeight / z;
  const right = r.right / z + 8, left = r.left / z - w - 8;
  pos.value = { left: right + w <= vw - 4 ? right : left >= 4 ? left : vw - w - 4, top: Math.max(4, Math.min(r.top / z, vh - h - 4)) };
}
// Nghĩa tiếng Việt và hình tải sau làm thẻ cao thêm: đo lại mỗi khi đổi cỡ.
const ro = new ResizeObserver(() => void place());
onMounted(() => { if (box.value) ro.observe(box.value); });
onBeforeUnmount(() => ro.disconnect());
watch(() => [props.item, props.pinned, props.anchor], place);

function outside(e: PointerEvent) {
  const t = e.target as Node;
  if (props.pinned && !box.value?.contains(t) && !props.anchor.contains(t)) emit("close");
}
function key(e: KeyboardEvent) {
  if (e.key !== "Escape" || !props.pinned) return;
  e.stopPropagation(); // Esc của cửa sổ là ẩn app
  emit("close");
  props.anchor.focus();
}
onMounted(() => { document.addEventListener("pointerdown", outside); window.addEventListener("keydown", key, true); });
onBeforeUnmount(() => { document.removeEventListener("pointerdown", outside); window.removeEventListener("keydown", key, true); });
</script>

<template>
  <Teleport to="body">
    <div ref="box" class="itip" :class="{ pinned }" :role="pinned ? 'dialog' : 'tooltip'" :aria-label="item.name" :style="{ left: `${pos.left}px`, top: `${pos.top}px`, '--rc': rarityColor(item.rarity) ?? 'var(--border)' }">
      <IconBtn v-if="pinned" class="x" icon="close" tip="Đóng" @click="emit('close')" />
      <GearCard :item="item" />
      <div v-if="compare" class="cmp">
        <div v-if="same" class="ok">{{ mode === "now" ? "Giống build mục tiêu" : "Bạn đang mặc món này" }}</div>
        <div v-else-if="twin"><span class="dim">{{ mode === "now" ? "Build dùng" : "Bạn đang mặc" }}</span> <b :style="{ color: rarityColor(twin.rarity) ?? undefined }">{{ twin.name }}</b></div>
        <div v-else class="dim">{{ mode === "now" ? "Build không dùng ô này" : "Bạn chưa có món ở ô này" }}</div>
        <table v-if="rows.length" class="dt">
          <thead><tr><th /><th class="n">Bây giờ</th><th class="n">Mục tiêu</th></tr></thead>
          <tbody><tr v-for="r in rows" :key="r.label"><td>{{ r.label }}</td><td class="n" :class="{ dim: !r.now }">{{ r.now ?? "—" }}</td><td class="n" :class="{ dim: !r.item }">{{ r.item ?? "—" }}</td></tr></tbody>
        </table>
      </div>
      <button v-if="pinned && canUpgrade" type="button" title="Mở Build → Nâng cấp cho ô này. Chưa gọi chợ cho tới khi bạn bấm Tìm." @click="upgrade">Tìm {{ slotLabel(item.slot) }} tốt hơn</button>
    </div>
  </Teleport>
</template>

<style scoped>
.itip {
  position: fixed; z-index: 10000; width: 340px; max-height: calc(100vh / var(--zoom, 1) - 8px); box-sizing: border-box; overflow: hidden; padding: var(--s3) var(--s4);
  background: var(--pop); border: 1px solid var(--rc); border-radius: var(--radius); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.8); line-height: 1.43; pointer-events: none;
}
.itip.pinned { overflow-y: auto; pointer-events: auto; }
.x { position: absolute; top: var(--s1); right: var(--s1); }
.cmp { margin-top: var(--s2); padding-top: var(--s2); border-top: 1px solid var(--border-soft); text-align: center; overflow-wrap: anywhere; }
.dt td:first-child { text-align: left; color: var(--mod); }
.dt td { height: 28px; }
.itip > button { width: 100%; margin-top: var(--s2); }
</style>
