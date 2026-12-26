<script setup lang="ts">
// Trang Hướng dẫn → Endgame: mọi mục trên một hàng tab. Bảng trong game tự chọn mục (panels/EndgamePanel.vue).
import { SECTIONS } from "../../endgame";
import Segmented from "../ui/Segmented.vue";
import SectionView from "./SectionView.vue";
import { section } from "./stored";
</script>

<template>
  <div class="eg">
    <Segmented v-model="section" tabs :items="[...SECTIONS]" label="Phần Endgame" />
    <div class="body"><SectionView :key="section" :section="section" /></div>
  </div>
</template>

<style scoped>
.eg { max-width: 720px; }
.body { margin-top: var(--s3); }
</style>
