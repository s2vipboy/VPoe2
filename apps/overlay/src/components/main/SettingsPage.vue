<script setup lang="ts">
import type { AppState, Config } from "../../api";
import GeneralSettings from "../settings/GeneralSettings.vue";
import GameSettings from "../settings/GameSettings.vue";
import HotkeySettings from "../settings/HotkeySettings.vue";
import DataSettings from "../settings/DataSettings.vue";
import TroubleshootSettings from "../settings/TroubleshootSettings.vue";
import AboutSettings from "../settings/AboutSettings.vue";
import LegalSettings from "../settings/LegalSettings.vue";
import PanelsTable from "./PanelsTable.vue";

defineProps<{ sub: string; state: AppState }>();
defineEmits<{ (e: "refresh"): void; (e: "disclosure-reset"): void; (e: "prefs", c: Config): void }>();
</script>

<template>
  <div class="settings">
    <GeneralSettings v-if="sub === 'general'" :state="state" @prefs="$emit('prefs', $event)" @refresh="$emit('refresh')" />
    <GameSettings v-else-if="sub === 'game'" :state="state" @prefs="$emit('prefs', $event)" @refresh="$emit('refresh')" />
    <template v-else-if="sub === 'keys'">
      <h3 class="top">Bảng trong game</h3>
      <PanelsTable />
      <h3>Phím tắt</h3>
      <HotkeySettings @refresh="$emit('refresh')" />
    </template>
    <LegalSettings v-else-if="sub === 'legal'" />
    <template v-else>
      <TroubleshootSettings />
      <DataSettings />
      <AboutSettings @disclosure-reset="$emit('disclosure-reset')" @refresh="$emit('refresh')" />
    </template>
  </div>
</template>

<style scoped>
.settings { max-width: 720px; }
.settings :deep(h3) { margin: var(--s5) 0 var(--s2); font-size: var(--fs-l); color: var(--text); }
.settings :deep(> div:first-child > h3:first-child) { margin-top: 0; }
.settings :deep(h3.top) { margin-top: 0; }
</style>
