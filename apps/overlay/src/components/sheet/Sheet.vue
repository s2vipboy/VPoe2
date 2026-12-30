<script lang="ts">
/** Tên, class và skill chính của trang đang xem. */
export interface Who { name: string; class: string | null; ascId: string | null; level: number | null; mainSkill: string | null }
</script>

<script setup lang="ts">
// Cả một nhân vật trên một trang: số lớn, đồ, kháng, skill, passive. Dùng chung cho Bây giờ (`now`) và Build → Tổng quan (`goal`).
import { computed, ref, shallowRef, watch } from "vue";
import type { BuildView, GearItem, SkillGroup, TreeSpec } from "../../api";
import { gearProgress } from "../../character";
import { goTo } from "../../nav";
import { goalStats, nowStats } from "../../statsStore";
import { treeSummary, type TreeSummary } from "../../tree/summary";
import { loadTreeJson } from "../../tree/treeData";
import GearDoll from "../gear/GearDoll.vue";
import SkillGroups from "../gems/SkillGroups.vue";
import Hero from "./Hero.vue";
import KindTable from "./KindTable.vue";
import MeasureBar from "./MeasureBar.vue";
import MoreStats from "./MoreStats.vue";
import PassiveList from "./PassiveList.vue";

/** `now`: có nhân vật để đo. `other`, `otherTree`: đồ và cây của bên kia. `partial`: mới biết vài ô đồ. `missing`: gem nhân vật chưa có. */
const props = defineProps<{
  mode: "now" | "goal"; who: Who; now: boolean; build: BuildView | null; gear: GearItem[]; other: GearItem[] | null; partial?: boolean;
  skills: SkillGroup[]; missing?: Set<string> | null; tree: TreeSpec | null; otherTree?: TreeSpec | null;
}>();
const bar = ref<InstanceType<typeof MeasureBar> | null>(null);
defineExpose({ run: () => bar.value?.run() });

const sheet = computed(() => (props.mode === "now" ? nowStats : goalStats).sheet.value);
const have = computed(() => (props.mode === "goal" && props.gear.length && props.other ? gearProgress(props.gear, props.other) : null));
const sum = shallowRef<TreeSummary | null>(null);
watch(() => props.tree, async (spec) => {
  sum.value = null;
  if (!spec) return;
  const json = await loadTreeJson().catch(() => null);
  if (json && props.tree === spec) sum.value = treeSummary(json, spec);
}, { immediate: true });
const owned = computed(() => (props.mode === "goal" && props.otherTree ? new Set(props.otherTree.nodes.map(String)) : null));
</script>

<template>
  <div class="sheet">
    <Hero :mode="mode" :who="who" :now="now" :build="build" :ascendancy="sum?.ascendancy ?? []" />
    <div class="cols">
      <section class="pane">
        <GearDoll :gear="gear" :other="other" :mode="mode" :partial="partial"><h2>Đồ</h2></GearDoll>
        <div v-if="!gear.length" class="dim">Build này không có dữ liệu đồ (thiếu pobXml).</div>
        <div v-else-if="have">Bạn đã có <b>{{ have.done.size }}/{{ have.total }}</b> món của build.</div>
      </section>
      <section class="pane">
        <h2>Chỉ số</h2>
        <KindTable :mode="mode" :now="now" :build="build" />
        <MeasureBar ref="bar" :who="now" :build="build" :mode="mode" />
      </section>
    </div>
    <MoreStats :sheet="sheet" />
    <!-- Khối riêng của từng trang. -->
    <slot />
    <section v-if="skills.length" class="pane">
      <div class="hd"><h2>Skill</h2><span v-if="missing" :class="missing.size ? 'dim' : 'ok'">{{ missing.size ? `Còn thiếu ${missing.size} gem so với mục tiêu` : "Bạn đã có đủ gem của build." }}</span></div>
      <slot name="skills" />
      <SkillGroups :groups="skills" :main-skill="who.mainSkill" :missing="missing" />
    </section>
    <section v-if="sum && (sum.keystones.length || sum.notables.length)" class="pane">
      <div class="hd"><h2>Cây passive</h2><button type="button" class="lk" @click="goTo(mode === 'now' ? 'now:tree' : 'build:tree')">Mở cây</button></div>
      <PassiveList :sum="sum" :owned="owned" />
    </section>
  </div>
</template>

<style scoped>
.sheet { display: flex; flex-direction: column; gap: var(--s3); }
.cols { display: grid; grid-template-columns: minmax(0, 1fr) minmax(min-content, 1fr); gap: var(--s3); }
.cols > .pane { display: flex; flex-direction: column; gap: var(--s2); }
.hd { display: flex; align-items: center; justify-content: space-between; gap: var(--s3); margin-bottom: var(--s1); }
@container (max-width: 760px) { .cols { grid-template-columns: minmax(0, 1fr); } }
</style>
