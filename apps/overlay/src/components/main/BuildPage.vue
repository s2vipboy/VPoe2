<script setup lang="ts">
// Build = mục tiêu (spec 35): Tổng quan (đồ và chỉ số) · Skill · Cây passive · Nâng cấp · Chọn build. Có nhân vật thì mỗi trang nói còn cách bao xa.
import { computed } from "vue";
import { api, type AppState, type BuildView, type ClipRead, type Incoming, type TreeSpec } from "../../api";
import { goTo } from "../../nav";
import { gearProgress, missingGems } from "../../character";
import { character, whole } from "../../characterStore";
import { gemInfo } from "../../gems";
import { buildRev, goalStats } from "../../statsStore";
import { gemVi } from "../../terms";
import GearDoll from "../gear/GearDoll.vue";
import TreeGap from "../build/TreeGap.vue";
import { useVisited } from "../../visited";
import PassiveTree from "../PassiveTree.vue";
import { useSnapshot } from "../../snapshot";
import SkillGroups from "../gems/SkillGroups.vue";
import StatsPanel from "../stats/StatsPanel.vue";
import StatsTable from "../stats/StatsTable.vue";
import UpgradePage from "../build/UpgradePage.vue";
import PassiveMilestones from "../build/PassiveMilestones.vue";
import BuildSettings from "../settings/BuildSettings.vue";
import Term from "../ui/Term.vue";
import Empty from "../ui/Empty.vue";

const props = defineProps<{ active: boolean; sub: string; state: AppState; build: BuildView | null; incoming: Incoming | null }>();
defineEmits<{ (e: "clip", r: ClipRead): void; (e: "loaded", b: BuildView): void; (e: "refresh"): void }>();
const snapshot = useSnapshot();
const seen = useVisited(() => (props.active ? props.sub : null));
const sheet = goalStats.sheet;
const missing = computed(() => (whole.value && props.build ? missingGems(props.build.skills, whole.value.skills, (n) => gemInfo(n)?.support ?? false) : null));
/** Vòng trắng trên cây: node đã cộng, theo Client.txt và theo nhân vật đã nạp. */
const allocated = computed(() => [...(snapshot.value?.state.allocated ?? []), ...(whole.value?.tree?.nodes ?? []).map(String)]);
/** Build có thể kèm cây leveling: đích là cây nhiều node nhất. */
const finalTree = computed(() => (props.build?.trees ?? []).reduce<TreeSpec | null>((a, b) => (a && a.nodes.length >= b.nodes.length ? a : b), null));
const have = computed(() => (props.build?.gear.length && character.value ? gearProgress(props.build.gear, character.value.gear) : null));
const needBuild = computed(() => !props.build && props.sub !== "library");
</script>

<template>
  <div>
    <Empty v-if="needBuild" icon="sword" text="Chưa chọn build" action="Chọn build" @action="goTo('build:library')" />

    <template v-if="build">
      <div v-if="seen.has('overview')" v-show="sub === 'overview'" class="stack">
        <div class="cols">
          <section class="pane">
            <GearDoll :gear="build.gear" :other="character?.gear ?? null" mode="goal">
              <h2>{{ build.ascendancy ?? build.class }}<template v-if="build.measured.level">, lv {{ build.measured.level }}</template></h2>
              <div v-if="build.mainSkill" class="dim"><Term :en="build.mainSkill" :vi="gemVi(build.mainSkill)" /></div>
            </GearDoll>
            <div v-if="!build.gear.length" class="dim nogear">Build này không có dữ liệu đồ (thiếu pobXml).</div>
            <div v-else-if="have" class="nogear">Bạn đã có <b>{{ have.done.size }}/{{ have.total }}</b> món của build.</div>
          </section>
          <section class="pane">
            <h2>Chỉ số</h2>
            <StatsTable :who="!!character" :build="build" />
            <div v-if="!character" class="dim nogear">Nạp nhân vật để thấy bạn còn cách mục tiêu bao xa. <button type="button" class="lk" @click="goTo('now:here')">Nạp nhân vật</button></div>
          </section>
        </div>
        <template v-if="sheet"><h2>Chỉ số chi tiết của build</h2><StatsPanel :sheet="sheet" /></template>
      </div>

      <div v-if="seen.has('skills')" v-show="sub === 'skills'">
        <Empty v-if="!build.skills?.length" icon="search" text="Build này không có dữ liệu gem" action="Chọn build khác" @action="goTo('build:library')" />
        <template v-else>
          <div v-if="missing" class="gap" :class="{ ok: !missing.size }">{{ missing.size ? `Còn thiếu ${missing.size} gem so với mục tiêu` : "Bạn đã có đủ gem của build." }}</div>
          <SkillGroups
            :groups="build.skills" :spirit-free="sheet?.spiritUnreserved ?? build.measured.spiritFree"
            :spirit-total="sheet?.spirit ?? null" :main-skill="build.mainSkill" :missing="missing"
          />
        </template>
      </div>

      <!-- Cây vẽ theo cỡ khung: dựng lại mỗi lần mở. -->
      <div v-if="sub === 'tree'">
        <Empty v-if="!build.trees?.length" icon="search" text="Không có cây passive (thiếu pobXml)" action="Chọn build khác" @action="goTo('build:library')" />
        <template v-else>
          <TreeGap v-if="whole?.tree" :goal="finalTree!" :now="whole.tree" />
          <Teleport v-if="active" defer to="#page-actions"><button type="button" @click="api.showWindow('tree')">Mở cửa sổ cây lớn</button></Teleport>
          <!-- Có nhân vật thì "Tô màu" tính trên nhân vật: dùng ở Bây giờ → Cây passive. -->
          <div class="tree"><PassiveTree :specs="build.trees" :allocated="allocated" :no-power="!!whole" /></div>
        </template>
        <PassiveMilestones />
      </div>

      <!-- Đổi build hoặc đồ thật: dựng lại để không còn kết quả của build cũ. -->
      <UpgradePage v-if="seen.has('upgrade')" v-show="sub === 'upgrade'" :key="buildRev" :build="build" :incoming="incoming" @clip="$emit('clip', $event)" />
    </template>

    <BuildSettings v-if="seen.has('library')" v-show="sub === 'library'" :state="state" @loaded="$emit('loaded', $event)" @refresh="$emit('refresh')" />
  </div>
</template>

<style scoped>
.stack { display: flex; flex-direction: column; gap: var(--s3); }
.cols { display: grid; grid-template-columns: minmax(0, 1fr) minmax(min-content, 1fr); gap: var(--s3); }
.cols > .pane { display: flex; flex-direction: column; }
.nogear { margin-top: var(--s2); }
@container (max-width: 600px) { .cols { grid-template-columns: minmax(0, 1fr); } }
.gap { margin-bottom: var(--s2); }
/* Lấp phần cửa sổ còn lại, chừa một dải để thấy bên dưới còn mốc passive. */
.tree { height: max(420px, calc(100vh / var(--zoom, 1) - 232px)); display: flex; flex-direction: column; }
</style>
