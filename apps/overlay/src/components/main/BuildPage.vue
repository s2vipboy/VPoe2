<script setup lang="ts">
// Build = mục tiêu (spec 35): Tổng quan (đồ, chỉ số, skill) · Cây passive · Nâng cấp · Chọn build. Có nhân vật thì mỗi trang nói còn cách bao xa.
import { computed } from "vue";
import { api, type AppState, type BuildView, type ClipRead, type Incoming, type TreeSpec } from "../../api";
import { goTo } from "../../nav";
import { missingGems } from "../../character";
import { character, whole } from "../../characterStore";
import { gemInfo } from "../../gems";
import { buildRev } from "../../statsStore";
import { useVisited } from "../../visited";
import PassiveTree from "../PassiveTree.vue";
import { useSnapshot } from "../../snapshot";
import { useMyTree } from "../../myTree";
import Sheet from "../sheet/Sheet.vue";
import UpgradePage from "../build/UpgradePage.vue";
import PassiveMilestones from "../build/PassiveMilestones.vue";
import BuildSettings from "../settings/BuildSettings.vue";
import Empty from "../ui/Empty.vue";

const props = defineProps<{ active: boolean; sub: string; state: AppState; build: BuildView | null; incoming: Incoming | null }>();
defineEmits<{ (e: "clip", r: ClipRead): void; (e: "loaded", b: BuildView): void; (e: "refresh"): void }>();
const snapshot = useSnapshot();
const seen = useVisited(() => (props.active ? props.sub : null));
const missing = computed(() => (whole.value && props.build ? missingGems(props.build.skills, whole.value.skills, (n) => gemInfo(n)?.support ?? false) : null));
const mine = useMyTree(snapshot);
/** Build có thể kèm cây leveling: đích là cây nhiều node nhất. */
const finalTree = computed(() => (props.build?.trees ?? []).reduce<TreeSpec | null>((a, b) => (a && a.nodes.length >= b.nodes.length ? a : b), null));
const needBuild = computed(() => !props.build && props.sub !== "library");
</script>

<template>
  <div>
    <Empty v-if="needBuild" icon="sword" text="Chưa chọn build" action="Chọn build" @action="goTo('build:library')" />

    <template v-if="build">
      <div v-if="seen.has('overview')" v-show="sub === 'overview'" class="stack">
        <div v-if="!character" class="dim">Nạp nhân vật để thấy bạn còn cách mục tiêu bao xa. <button type="button" class="lk" @click="goTo('now:here')">Nạp nhân vật</button></div>
        <Sheet
          mode="goal" :now="!!character" :build="build" :gear="build.gear" :other="character?.gear ?? null" :skills="build.skills ?? []" :missing="missing" :tree="finalTree" :other-tree="whole?.tree ?? null"
          :who="{ name: build.ascendancy ?? build.class ?? build.name, class: build.class, ascId: finalTree?.ascendancyId ?? null, level: build.measured.level ?? null, mainSkill: build.mainSkill }"
        />
      </div>

      <!-- Cây vẽ theo cỡ khung: dựng lại mỗi lần mở. -->
      <div v-if="sub === 'tree'">
        <Empty v-if="!build.trees?.length" icon="search" text="Không có cây passive (thiếu pobXml)" action="Chọn build khác" @action="goTo('build:library')" />
        <template v-else>
          <Teleport v-if="active" defer to="#page-actions"><button type="button" @click="api.showWindow('tree')">Mở cửa sổ cây lớn</button></Teleport>
          <!-- Có nhân vật thì "Tô màu" tính trên nhân vật: dùng ở Bây giờ → Cây passive. -->
          <div class="tree"><PassiveTree :specs="build.trees" :mine="mine" :allocated="snapshot?.state.allocated" :no-power="!!whole" /></div>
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
/* Lấp phần cửa sổ còn lại, chừa một dải để thấy bên dưới còn mốc passive. */
.tree { height: max(460px, calc(100vh / var(--zoom, 1) - 192px)); display: flex; flex-direction: column; }
</style>
