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
      <IconBtn icon="external" tip="Mở Build trong cửa sổ chính" @click="api.showMainTab('build:skills')" />
    </template>
    <template #default="{ compact }">
      <LevelMilestone :char-level="snapshot?.state.charLevel" :allocated="snapshot?.state.allocated" :compact="compact" />
      <details v-if="!compact" class="miles">
        <summary>Mốc passive của build, tính thứ tự bằng pob2</summary>
        <PassiveMilestones />
      </details>
    </template>
  </PanelShell>
</template>

<style scoped>
.miles summary { color: var(--dim); font-size: var(--fs-s); }
</style>
