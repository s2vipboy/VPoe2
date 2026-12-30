<script setup lang="ts">
// Skill & Passive: mốc gem/passive theo level nhân vật (spec 26 §3).
import { api } from "../../api";
import { useSnapshot } from "../../snapshot";
import PanelShell from "../PanelShell.vue";
import LevelMilestone from "../campaign/LevelMilestone.vue";
import PassiveMilestones from "../build/PassiveMilestones.vue";
import IconBtn from "../ui/IconBtn.vue";

const snapshot = useSnapshot();
</script>

<template>
  <PanelShell id="skills" title="Skill & Passive" text-mode auto-height>
    <template #actions>
      <IconBtn icon="external" tip="Mở Build trong cửa sổ chính" @click="api.showMainTab('build:overview')" />
    </template>
    <template #default="{ compact }">
      <LevelMilestone :char-level="snapshot?.state.charLevel" :allocated="snapshot?.state.allocated" :compact="compact" />
      <details v-if="!compact" class="miles">
        <summary class="dim">Mốc passive của build</summary>
        <PassiveMilestones />
      </details>
    </template>
  </PanelShell>
</template>

<style scoped>
.miles { margin-top: var(--s3); border-top: 1px solid var(--border-faint); }
</style>
