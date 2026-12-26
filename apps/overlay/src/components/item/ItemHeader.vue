<script setup lang="ts">
// Đầu cửa sổ, vẽ như tên món trong game: tên, base, ilvl; menu ⋯, ghim, đóng. Kéo ở đây để dời.
import { computed, onMounted, onUnmounted, ref } from "vue";
import type { ParsedItem } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { baseOf, itemArt } from "../../itemArt";
import { rarityColor } from "../../rarity";
import Icon from "../icons/Icon.vue";
import ItemIcon from "../ui/ItemIcon.vue";

export interface MenuItem { label: string; run: () => void }
/** `extra`: thêm vào dòng nhỏ dưới tên, vd. "còn trống 1 Prefix". */
const props = defineProps<{ item: ParsedItem | null; extra?: string | null; pinned: boolean; menu: MenuItem[] }>();
defineEmits<{ (e: "pin"): void; (e: "close"): void }>();

const icon = computed(() => {
  const it = props.item;
  if (!it) return null;
  return currencyIcon(it.baseType ?? it.name) ?? (it.name ? currencyIcon(it.name) : null);
});
/** Hình trang bị: Unique theo tên, còn lại theo base. */
const art = computed(() => {
  const it = props.item;
  return it && !icon.value ? itemArt(it.rarity === "Unique" ? it.name : null, it.baseType ?? (it.name ? baseOf(it.name) : null)) : null;
});
const color = computed(() => rarityColor(props.item?.rarity) ?? "var(--text)");
const facts = computed(() => {
  const it = props.item;
  if (!it) return "";
  return [it.itemLevel && `ilvl ${it.itemLevel}`, it.quality && `Quality +${it.quality}%`, it.stackSize && `${it.stackSize[0]} viên`, props.extra].filter(Boolean).join(", ");
});

const open = ref(false);
const box = ref<HTMLElement | null>(null);
function away(e: PointerEvent) { if (!box.value?.contains(e.target as Node)) open.value = false; }
onMounted(() => window.addEventListener("pointerdown", away));
onUnmounted(() => window.removeEventListener("pointerdown", away));
function esc(e: KeyboardEvent) {
  if (!open.value) return;
  e.stopPropagation(); // đóng menu, không đóng cửa sổ
  open.value = false;
}
function pick(m: MenuItem) { open.value = false; m.run(); }
</script>

<template>
  <header class="ih" :style="{ '--rc': color }" data-tauri-drag-region>
    <span class="art" data-tauri-drag-region><img v-if="icon" :src="icon" alt="" /><ItemIcon v-else-if="art" :path="art" :size="44" /></span>
    <div class="t" data-tauri-drag-region>
      <h2 data-tauri-drag-region>{{ item ? item.name ?? item.baseType : "Kiểm giá" }}</h2>
      <div v-if="item?.name && item.baseType" data-tauri-drag-region>{{ item.baseType }}</div>
      <div v-if="item" class="dim" data-tauri-drag-region>{{ facts }}<span v-if="item.corrupted" class="low"> Corrupted</span><span v-if="item.unidentified" class="low"> Unidentified</span></div>
    </div>
    <div class="a">
      <div v-if="menu.length" ref="box" class="mn" @keydown.esc="esc">
        <button type="button" class="ibtn" :aria-expanded="open" aria-haspopup="menu" title="Việc khác với món này" aria-label="Việc khác" @click="open = !open"><Icon name="dots" :size="16" /></button>
        <div v-if="open" class="pop" role="menu"><button v-for="m in menu" :key="m.label" type="button" role="menuitem" @click="pick(m)">{{ m.label }}</button></div>
      </div>
      <button type="button" class="ibtn" :class="{ on: pinned }" :aria-pressed="pinned" :title="pinned ? 'Bỏ ghim' : 'Ghim (không tự đóng)'" aria-label="Ghim" @click="$emit('pin')"><Icon name="pin" :size="16" /></button>
      <button type="button" class="ibtn" title="Đóng (Esc)" aria-label="Đóng" @click="$emit('close')"><Icon name="close" :size="16" /></button>
    </div>
  </header>
</template>

<style scoped>
.ih {
  display: grid; grid-template-columns: 88px minmax(0, 1fr) 88px; align-items: start; padding: var(--s2) var(--s1) var(--s2) var(--s3); border-bottom: 1px solid var(--rule); user-select: none; cursor: move;
  background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--rc) 14%, transparent), transparent), var(--cut);
}
.art img { width: 44px; height: 44px; object-fit: contain; }
.t { text-align: center; }
h2 { color: var(--rc); overflow-wrap: anywhere; }
.a { display: flex; justify-content: flex-end; }
.mn { position: relative; }
.pop { position: absolute; right: 0; top: 100%; z-index: 5; display: flex; flex-direction: column; min-width: 200px; padding: var(--s1); background: var(--pop); border: 1px solid var(--rule); border-radius: var(--radius); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.8); }
.pop button { min-height: 32px; background: transparent; border-color: transparent; font-weight: 400; text-align: left; white-space: nowrap; }
.pop button:hover { background: var(--raise); }
</style>
