<script setup lang="ts">
// Đầu cửa sổ: tên, base, ilvl, chất lượng, corrupted; ghim, đóng. Kéo ở đây để dời.
import { computed, ref, watch } from "vue";
import { api, isCurrency, type ParsedItem, type UniqueInfo } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { rarityColor } from "../../rarity";
import Icon from "../icons/Icon.vue";
import Tip from "../ui/Tip.vue";

const props = defineProps<{ item: ParsedItem | null; unique: UniqueInfo | null; pinned: boolean; title: string }>();
defineEmits<{ (e: "pin"): void; (e: "close"): void }>();

const icon = computed(() => {
  const it = props.item;
  if (!it) return null;
  return currencyIcon(it.baseType ?? it.name) ?? (it.name ? currencyIcon(it.name) : null);
});
const color = computed(() => rarityColor(props.item?.rarity) ?? "var(--text)");
const facts = computed(() => {
  const it = props.item;
  if (!it) return "";
  const p = [it.name ? it.baseType : it.itemClass];
  if (it.itemLevel) p.push(`ilvl ${it.itemLevel}`);
  if (it.quality) p.push(`Quality +${it.quality}%`);
  if (it.reqLevel) p.push(`Level ${it.reqLevel}`);
  if (it.sockets) p.push(`Socket ${it.sockets}`);
  p.push(...it.properties.filter((q) => q[0] !== "Quality" && q[0] !== "Sockets").map((q) => `${q[0]} ${q[1]}`));
  return p.filter(Boolean).join(" · ");
});

// ---- Spec 18: base chuẩn từ ExileDB (đọc cache trên máy, không mạng) ----
interface BaseRec { name: string; level?: number | null; implicits?: string[] | null; page?: string }
const base = ref<BaseRec | null>(null);
let seq = 0;
watch(() => (props.item && !isCurrency(props.item) ? props.item.baseType : null), async (b) => {
  const my = ++seq;
  base.value = null;
  if (!b) return;
  try {
    const r = (await api.gamedataLookup("bases", b)) as BaseRec | null;
    if (my === seq) base.value = r;
  } catch { /* chưa có dữ liệu ExileDB */ }
}, { immediate: true });
const baseTip = computed(() => {
  const b = base.value;
  if (!b) return "";
  const out = [b.name];
  if (b.level) out.push(`Base level ${b.level}`);
  if (b.implicits?.length) out.push("Implicit chuẩn:", ...b.implicits.map((x) => "  " + x));
  out.push("Dữ liệu: ExileDB");
  return out.join("\n");
});
const uniqueTip = computed(() => {
  const u = props.unique;
  if (!u) return "";
  const out = [u.name];
  if (u.source) out.push(u.source);
  if (u.league) out.push(`League: ${u.league}`);
  if (u.legacy) out.push("ExileDB đánh dấu legacy");
  if (u.rollPct != null) out.push(`Roll trung bình ${Math.round(u.rollPct)}% (vị trí trong khoảng hiện tại)`);
  const odd = [...u.unmatched, ...u.outOfRange];
  if (u.matched > 0 && odd.length) out.push("Khác bản hiện tại:", ...odd.map((x) => "  " + x));
  out.push("Dữ liệu: ExileDB");
  return out.join("\n");
});
const open = (page: string | null | undefined) => { if (page) api.openExiledb(page).catch(() => {}); };
</script>

<template>
  <header class="ih" data-tauri-drag-region>
    <img v-if="icon" :src="icon" alt="" />
    <div class="t" data-tauri-drag-region>
      <div class="name" :style="{ color }" data-tauri-drag-region>{{ item ? item.name ?? item.baseType : title }}</div>
      <div v-if="item" class="facts">
        {{ facts }}
        <span v-if="item.corrupted" class="low">Corrupted</span>
        <span v-if="item.unidentified" class="low">Unidentified</span>
        <Tip v-if="base" :text="baseTip"><button type="button" class="ext" @click="open(base.page)">base</button></Tip>
        <Tip v-if="unique" :text="uniqueTip"><button type="button" class="ext" @click="open(unique.page)">unique</button></Tip>
      </div>
    </div>
    <button type="button" class="ibtn" :class="{ on: pinned }" :aria-pressed="pinned" :title="pinned ? 'Bỏ ghim' : 'Ghim (không tự đóng)'" aria-label="Ghim" @click="$emit('pin')">
      <Icon name="pin" :size="15" />
    </button>
    <button type="button" class="ibtn" title="Đóng (Esc)" aria-label="Đóng" @click="$emit('close')"><Icon name="close" :size="15" /></button>
  </header>
</template>

<style scoped>
.ih { display: flex; align-items: flex-start; gap: var(--s2); padding: var(--s2) var(--s2) var(--s2) var(--s3); border-bottom: 1px solid var(--border-faint); user-select: none; cursor: move; }
.ih img { width: 28px; height: 28px; object-fit: contain; }
.t { flex: 1; min-width: 0; }
.name { font: 600 var(--fs-l) var(--font-game); line-height: 28px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.facts { font-size: var(--fs-s); color: var(--dim); cursor: default; }
.ext { padding: 0 var(--s2); font-size: var(--fs-s); margin-left: var(--s1); }
</style>
