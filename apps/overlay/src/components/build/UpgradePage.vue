<script setup lang="ts">
// Build → Nâng cấp: ô nào nên nâng trước (bấm một ô thì sang tìm món cho ô đó), so một món, Instill cho Amulet.
import { ref, watch } from "vue";
import type { BuildView, ClipRead, Incoming } from "../../api";
import { upgradeSlot } from "../../nav";
import Segmented from "../ui/Segmented.vue";
import AnointFinder from "./AnointFinder.vue";
import ItemCheck from "./ItemCheck.vue";
import SlotRank from "./SlotRank.vue";
import UpgradeSearch from "./UpgradeSearch.vue";

const props = defineProps<{ build: BuildView; incoming: Incoming | null }>();
defineEmits<{ (e: "clip", r: ClipRead): void }>();
const TABS = [{ id: "slots", label: "Nâng ô nào trước" }, { id: "item", label: "So một món" }, { id: "instill", label: "Instill Amulet" }];
const tab = ref("slots");
/** Ô đang tìm món; null = bảng các ô. */
const slot = ref<string | null>(null);
// Ô do nơi khác yêu cầu (thẻ món, Alt+E): sang tìm luôn, pob2 tính trên máy, chưa gọi chợ.
watch(upgradeSlot, (s) => {
  if (!s) return;
  tab.value = "slots";
  slot.value = s;
  upgradeSlot.value = null;
}, { immediate: true });
watch(() => props.incoming?.seq, () => { if (props.incoming?.target === "build") tab.value = "item"; }, { immediate: true });
</script>

<template>
  <div class="ug">
    <Segmented v-model="tab" tabs :items="TABS" label="Nâng cấp" />
    <div v-show="tab === 'slots'">
      <SlotRank v-show="!slot" :build="build" @pick="slot = $event" />
      <UpgradeSearch v-if="slot" :key="slot" :slot-name="slot" @back="slot = null" />
    </div>
    <ItemCheck v-show="tab === 'item'" :incoming="incoming" @clip="$emit('clip', $event)" />
    <AnointFinder v-if="tab === 'instill'" />
  </div>
</template>

<style scoped>
.ug { display: flex; flex-direction: column; gap: var(--s3); }
.ug > .tabs { align-self: flex-start; }
</style>
