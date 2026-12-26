<script setup lang="ts">
import type { AppState, Config } from "../../api";
import GeneralSettings from "../settings/GeneralSettings.vue";
import GameSettings from "../settings/GameSettings.vue";
import HotkeySettings from "../settings/HotkeySettings.vue";
import DataSettings from "../settings/DataSettings.vue";
import UpdateAll from "../settings/UpdateAll.vue";
import TroubleshootSettings from "../settings/TroubleshootSettings.vue";
import AboutSettings from "../settings/AboutSettings.vue";
import LegalSettings from "../settings/LegalSettings.vue";

defineProps<{ sub: string; state: AppState }>();
defineEmits<{ (e: "refresh"): void; (e: "disclosure-reset"): void; (e: "prefs", c: Config): void }>();
</script>

<template>
  <div class="settings">
    <GeneralSettings v-if="sub === 'general'" :state="state" @prefs="$emit('prefs', $event)" @refresh="$emit('refresh')" />
    <GameSettings v-else-if="sub === 'game'" :state="state" @prefs="$emit('prefs', $event)" @refresh="$emit('refresh')" />
    <HotkeySettings v-else-if="sub === 'keys'" @refresh="$emit('refresh')" />
    <LegalSettings v-else-if="sub === 'legal'" />
    <template v-else>
      <UpdateAll />
      <TroubleshootSettings />
      <DataSettings />
      <AboutSettings @disclosure-reset="$emit('disclosure-reset')" @refresh="$emit('refresh')" />
    </template>
  </div>
</template>

<style scoped>
.settings { display: flex; flex-direction: column; gap: var(--s3); }
.settings :deep(.two) { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); align-items: start; gap: var(--s3); }
.settings :deep(.pane > h2) { margin-bottom: var(--s1); }
.settings :deep(.stack) { display: flex; flex-direction: column; gap: var(--s3); min-width: 0; }
</style>
