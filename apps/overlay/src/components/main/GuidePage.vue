<script setup lang="ts">
// Hướng dẫn: Campaign · Leveling · Endgame · Atlas.
import { type BuildView, type LogSnapshot } from "../../api";
import { goTo } from "../../nav";
import { useVisited } from "../../visited";
import AtlasView from "../atlas/AtlasView.vue";
import CampaignTab from "../CampaignTab.vue";
import EndgameView from "../endgame/EndgameView.vue";
import LevelingTab from "../LevelingTab.vue";

const props = defineProps<{ active: boolean; sub: string; build: BuildView | null; snapshot: LogSnapshot | null; clientLogPath: string | null }>();
defineEmits<{ (e: "sync"): void }>();
const seen = useVisited(() => (props.active ? props.sub : null));
</script>

<template>
  <div>
    <CampaignTab v-if="seen.has('campaign')" v-show="sub === 'campaign'" :active="active && sub === 'campaign'" :snapshot="snapshot" @sync="$emit('sync')" />
    <EndgameView v-if="seen.has('endgame')" v-show="sub === 'endgame'" />
    <div v-if="seen.has('atlas')" v-show="sub === 'atlas'" class="atlas"><AtlasView /></div>
    <LevelingTab
      v-if="seen.has('leveling')" v-show="sub === 'leveling'" :active="active && sub === 'leveling'" :build="build" :client-log-path="clientLogPath"
      @open-settings="goTo('settings:game')"
    />
  </div>
</template>

<style scoped>
.atlas { display: flex; height: max(300px, calc(100vh / var(--zoom, 1) - 116px)); }
</style>
