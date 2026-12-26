<script setup lang="ts">
// Giá một currency quy ra Exalted; chưa có thì nói rõ.
import { fmtEx } from "../../api";
defineProps<{ name: string; prices: Record<string, number> }>();
</script>

<template><span v-if="prices[name] != null" class="cp">{{ fmtEx(prices[name]) }} Ex</span><span v-else class="dim cp">chưa có giá</span></template>

<style scoped>
.cp { white-space: nowrap; color: var(--gold); }
.cp.dim { color: var(--dim); }
</style>
