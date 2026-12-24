<script setup lang="ts">
// Nhiệm vụ: vùng đang đứng, vùng kế, phần thưởng, các bước và sơ đồ vùng (spec 26 §3).
import { computed, onMounted, ref } from "vue";
import { api } from "../../api";
import { findArea, nextArea } from "../../campaign";
import { firstStepText } from "../../levelingGuide";
import { useSnapshot } from "../../snapshot";
import PanelShell from "../PanelShell.vue";
import RewardList from "../campaign/RewardList.vue";
import StepGuide from "../campaign/StepGuide.vue";
import ZoneLayouts from "../campaign/ZoneLayouts.vue";
import IconBtn from "../ui/IconBtn.vue";
import Empty from "../ui/Empty.vue";
import Pill from "../ui/Pill.vue";

const snapshot = useSnapshot();
const st = computed(() => snapshot.value?.state ?? null);
const area = computed(() => findArea(st.value));
const next = computed(() => nextArea(area.value));
const step = computed(() => firstStepText(st.value?.areaCode));
const areaLevel = computed(() => st.value?.areaLevel ?? area.value?.area.level ?? null);

const syncKey = ref("");
const err = ref<string | null>(null);
async function sync() {
  err.value = null;
  try {
    const r = await api.levelSync();
    snapshot.value = { ...r, readAt: new Date().toISOString(), live: snapshot.value?.live ?? false };
  } catch (e) {
    err.value = String(e);
  }
}
onMounted(async () => {
  syncKey.value = (await api.getState().catch(() => null))?.config.hotkeys.levelSync ?? "";
});
</script>

<template>
  <PanelShell id="quest" title="Nhiệm vụ" text-mode auto-height>
    <template #actions>
      <IconBtn icon="external" tip="Mở Campaign trong cửa sổ chính" @click="api.showMainTab('guide:campaign')" />
    </template>
    <template #default="{ compact }">
      <Empty
        v-if="!snapshot || !(st?.zone || area)" icon="map"
        :text="'Chưa biết vùng. Bật Tự theo dõi hoặc đọc Client.txt' + (syncKey ? ` (${syncKey})` : '')"
        action="Đọc Client.txt" @action="sync"
      />
      <template v-else>
        <div class="head">
          <span class="aname">{{ area?.area.name ?? st?.zone }}</span>
          <Pill v-if="areaLevel != null" color="var(--gold)">lv {{ areaLevel }}</Pill>
          <span v-if="next" class="nx dim" title="Vùng kế tiếp">Kế: {{ next.area.name }}</span>
        </div>
        <div v-if="compact && step" class="step1">{{ step }}</div>
        <StepGuide v-if="!compact" :area-code="st?.areaCode" storage-key="quest" optional-off lead />
        <RewardList :at="area" :compact="compact" />
        <ZoneLayouts v-if="!compact" :area-code="st?.areaCode" storage-key="quest" :default-open="false" />
      </template>
      <div v-if="err" class="error">{{ err }}</div>
    </template>
  </PanelShell>
</template>

<style scoped>
.head { display: flex; align-items: center; gap: var(--s2); flex-wrap: wrap; }
.aname { font: 600 var(--fs-l) var(--font-head); }
.nx { margin-left: auto; font-size: var(--fs-s); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.step1 { font-weight: 600; margin-top: var(--s1); }
</style>
