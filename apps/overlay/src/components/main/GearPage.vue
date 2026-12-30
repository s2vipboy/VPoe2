<script setup lang="ts">
// Đồ: Kho · Craft · Currency · Filter & Regex · Mua bán. Trang nạp lười lần đầu rồi giữ trạng thái.
import { type BuildView, type ClipRead, type Incoming } from "../../api";
import { gearView } from "../../nav";
import { useVisited } from "../../visited";
import StashTab from "../StashTab.vue";
import CraftTab from "../CraftTab.vue";
import RegexTab from "../RegexTab.vue";
import FilterPage from "../filter/FilterPage.vue";
import TradesPage from "../trade/TradesPage.vue";
import CurrencyPage from "../gear/CurrencyPage.vue";
import Segmented from "../ui/Segmented.vue";

const props = defineProps<{ active: boolean; sub: string; build: BuildView | null; incoming: Incoming | null }>();
const VIEWS = [{ id: "look", label: "Kiểu và mức lọc" }, { id: "keep", label: "Món giữ lại" }, { id: "base", label: "Giá base trắng" }, { id: "regex", label: "Lọc trong kho" }];
defineEmits<{ (e: "clip", r: ClipRead): void; (e: "ready", v: boolean): void }>();
const seen = useVisited(() => (props.active ? props.sub : null));
const seenView = useVisited(() => (props.active && props.sub === "filter" ? (gearView.value === "regex" ? "regex" : "filter") : null));
</script>

<template>
  <div>
    <StashTab v-if="seen.has('stash')" v-show="sub === 'stash'" :active="active && sub === 'stash'" :incoming="incoming" @clip="$emit('clip', $event)" />
    <CraftTab
      v-if="seen.has('craft')" v-show="sub === 'craft'" :active="active && sub === 'craft'" :incoming="incoming"
      @ready="$emit('ready', $event)"
    />
    <CurrencyPage v-if="seen.has('currency')" v-show="sub === 'currency'" :active="active && sub === 'currency'" />
    <div v-if="seen.has('filter')" v-show="sub === 'filter'">
      <Segmented v-model="gearView" tabs class="views" :items="VIEWS" label="Phần của Filter" />
      <FilterPage v-if="seenView.has('filter')" v-show="gearView !== 'regex'" :view="gearView" :active="active && sub === 'filter' && gearView !== 'regex'" />
      <RegexTab v-if="seenView.has('regex')" v-show="gearView === 'regex'" :build="build" />
    </div>
    <TradesPage v-if="seen.has('trades')" v-show="sub === 'trades'" :active="active && sub === 'trades'" />
  </div>
</template>

<style scoped>
.views { margin-bottom: var(--s3); }
</style>
