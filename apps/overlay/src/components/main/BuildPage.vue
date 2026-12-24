<script setup lang="ts">
// Build: Chỉ số · Skill · Cây passive · Nâng cấp · Chọn build.
import { computed } from "vue";
import { api, type AppState, type BuildView, type ClipRead, type Incoming } from "../../api";
import { goTo } from "../../nav";
import { buildRev, sheet } from "../../statsStore";
import { gemVi } from "../../terms";
import { useVisited } from "../../visited";
import PassiveTree from "../PassiveTree.vue";
import { useSnapshot } from "../../snapshot";
import SkillGroups from "../gems/SkillGroups.vue";
import StatsPanel from "../stats/StatsPanel.vue";
import UpgradeFinder from "../build/UpgradeFinder.vue";
import AnointFinder from "../build/AnointFinder.vue";
import PassiveMilestones from "../build/PassiveMilestones.vue";
import ItemCheck from "../build/ItemCheck.vue";
import BuildSettings from "../settings/BuildSettings.vue";
import Term from "../ui/Term.vue";
import Empty from "../ui/Empty.vue";

const props = defineProps<{ active: boolean; sub: string; state: AppState; build: BuildView | null; incoming: Incoming | null }>();
defineEmits<{ (e: "clip", r: ClipRead): void; (e: "loaded", b: BuildView): void; (e: "refresh"): void }>();
const snapshot = useSnapshot();
const seen = useVisited(() => (props.active ? props.sub : null));
const needBuild = computed(() => !props.build && props.sub !== "library");
</script>

<template>
  <div>
    <Empty v-if="needBuild" icon="sword" text="Chưa chọn build" action="Chọn build" @action="goTo('build:library')" />
    <div v-if="build && sub !== 'library'" class="who dim">
      {{ build.class }} / {{ build.ascendancy }}<template v-if="build.mainSkill"> · <Term :en="build.mainSkill" :vi="gemVi(build.mainSkill)" /></template>
    </div>

    <template v-if="build">
      <StatsPanel v-if="seen.has('stats')" v-show="sub === 'stats'" :build="build" />

      <div v-if="seen.has('skills')" v-show="sub === 'skills'">
        <Empty v-if="!build.skills?.length" icon="search" text="Build này không có dữ liệu gem" action="Chọn build khác" @action="goTo('build:library')" />
        <SkillGroups
          v-else :groups="build.skills" :spirit-free="sheet?.spiritUnreserved ?? build.measured.spiritFree"
          :spirit-total="sheet?.spirit ?? null" :main-skill="build.mainSkill"
        />
      </div>

      <!-- Cây vẽ theo cỡ khung: dựng lại mỗi lần mở. -->
      <div v-if="sub === 'tree'">
        <Empty v-if="!build.trees?.length" icon="search" text="Không có cây passive (thiếu pobXml)" action="Chọn build khác" @action="goTo('build:library')" />
        <template v-else>
          <div class="row"><button @click="api.showWindow('tree')">Mở cửa sổ cây lớn</button></div>
          <div class="tree"><PassiveTree :specs="build.trees" :allocated="snapshot?.state.allocated" compact /></div>
        </template>
        <PassiveMilestones />
      </div>

      <!-- Đổi build hoặc đồ thật: dựng lại để không còn kết quả của build cũ. -->
      <div v-if="seen.has('upgrade')" v-show="sub === 'upgrade'" :key="buildRev" class="tools">
        <ItemCheck :incoming="incoming" @clip="$emit('clip', $event)" />
        <UpgradeFinder />
        <AnointFinder />
      </div>
    </template>

    <BuildSettings v-if="seen.has('library')" v-show="sub === 'library'" :state="state" @loaded="$emit('loaded', $event)" @refresh="$emit('refresh')" />
  </div>
</template>

<style scoped>
.who { margin-bottom: var(--s3); }
/* Lấp phần cửa sổ còn lại, chừa một dải để thấy bên dưới còn mốc passive. */
.tree { height: max(420px, calc(100vh / var(--zoom, 1) - 270px)); display: flex; flex-direction: column; }
.tools { display: flex; flex-direction: column; gap: var(--s3); }
.tools :deep(.panel) { margin: 0; }
.tools :deep(.panel h3) { color: var(--text); }
</style>
