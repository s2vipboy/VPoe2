<script setup lang="ts">
// Nút mua của một tin, dùng chung cho Alt+E và Chợ. Instant Buyout: mở trang chợ có đúng món đó. In Person: gửi đúng một dòng chat.
import { api, type PriceListing } from "../../api";
import { askLabel } from "../../price";
import type { Price } from "./usePrice";

const props = defineProps<{ l: PriceListing; p: Price }>();
const market = () => void api.openListing(props.l.id).catch((e) => props.p.fail(e));
</script>

<template>
  <button v-if="l.instant || !l.whisper" type="button" class="buy" title="Mở trang chợ chỉ có đúng món này, bạn tự bấm mua ở đó" @click="market">Mua ngay</button>
  <button v-else type="button" class="buy" :disabled="p.sending || p.asked[l.id] === 'sending'" title="Gửi một tin nhắn hỏi mua trong game" @click="p.ask(l)">{{ askLabel(p.asked[l.id]) }}</button>
</template>

<style scoped>
.buy { min-width: 96px; white-space: nowrap; }
</style>
