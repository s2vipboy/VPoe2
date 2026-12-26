<script setup lang="ts">
// Một ô trang bị: hình món, rune trong ổ, dấu tích khi đã có. Ô trống chỉ là khung mờ, tên nằm ở tooltip.
import type { GearItem } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { gearArt } from "../../itemArt";
import { rarityColor } from "../../rarity";
import Icon from "../icons/Icon.vue";
import ItemIcon from "../ui/ItemIcon.vue";

/** `wide`: ô dẹt (Belt), ổ rune xếp ngang. */
defineProps<{ item: GearItem | null; label: string; wide?: boolean; sel?: boolean; done?: boolean }>();
</script>

<template>
  <button v-if="item" type="button" class="slot" :class="{ sel }" :style="{ '--rc': rarityColor(item.rarity) ?? 'var(--border)' }" :aria-label="label" :aria-pressed="!!sel">
    <ItemIcon fill :path="gearArt(item)" />
    <span v-if="item.sockets" class="socks" :class="{ wide }" aria-hidden="true"><i v-for="k in item.sockets" :key="k"><img v-if="currencyIcon(item.runes[k - 1])" :src="currencyIcon(item.runes[k - 1])!" alt="" /></i></span>
    <span v-if="done" class="same"><Icon name="check" :size="10" /></span>
  </button>
  <span v-else class="slot none" role="img" :aria-label="label" :title="label" />
</template>

<style scoped>
.slot {
  position: relative; min-width: 0; min-height: 0; padding: 0; border-radius: var(--rs); overflow: hidden; background: var(--well);
  border: 1px solid color-mix(in srgb, var(--rc, var(--border)) 45%, var(--border-soft));
}
button.slot:hover, .slot.sel { border-color: var(--rc); }
.slot.sel { box-shadow: inset 0 0 0 1px var(--rc); }
.slot.none { border: 1px dashed var(--border-soft); background: transparent; }
.slot :deep(.ii) { position: absolute; inset: 4px; }
.same { position: absolute; right: 2px; bottom: 2px; width: 16px; height: 16px; box-sizing: border-box; display: grid; place-items: center; border: 1px solid var(--ok); border-radius: 50%; background: var(--pop); color: var(--ok); }
/* Ổ rune nằm giữa món như trong game; ổ trống là vòng tròn. */
.socks { position: absolute; inset: 0; display: flex; flex-flow: column wrap; align-items: center; align-content: center; justify-content: center; gap: 2px; pointer-events: none; }
.socks.wide { flex-direction: row; }
.socks i { width: 24px; height: 24px; box-sizing: border-box; border: 1px solid var(--rule); border-radius: 50%; background: rgba(0, 0, 0, 0.45); overflow: hidden; }
.socks img { display: block; width: 100%; height: 100%; object-fit: contain; }
</style>
