<script setup lang="ts">
import PanelShell from "../PanelShell.vue";
import AtlasView from "../atlas/AtlasView.vue";
</script>

<template>
  <PanelShell id="atlas" title="Atlas">
    <AtlasView panel />
  </PanelShell>
</template>

<style scoped>
/* Cây Atlas vẽ theo cỡ bảng nên khung nội dung phải cao hết cỡ. */
:deep(.pbody > div) { height: 100%; display: flex; flex-direction: column; }
</style>
