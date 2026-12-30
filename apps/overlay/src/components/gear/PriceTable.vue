<script setup lang="ts">
// Bảng giá: gõ tên là thấy giá Exalted và Divine. Dữ liệu do trang Currency đưa xuống.
import { computed, nextTick, ref, watch } from "vue";
import { fmtEx, fmtNum, type PriceList } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { gemInfo } from "../../gems";
import { GROUPS, filterPrices } from "../../priceList";
import { divineEx } from "../../ratesStore";
import Empty from "../ui/Empty.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import Segmented from "../ui/Segmented.vue";

const PAGE = 80;
const props = defineProps<{ list: PriceList | null; active: boolean }>();
const q = ref("");
const group = ref("");
const shown = ref(PAGE);
const box = ref<HTMLInputElement | null>(null);
watch(() => props.active, async (a) => { if (a) { await nextTick(); box.value?.focus(); } }, { immediate: true });
watch([q, group], () => (shown.value = PAGE));

const groups = computed(() => [{ id: "", label: "Tất cả" }, ...GROUPS.filter((g) => props.list?.items.some((i) => i.group === g.id))]);
const label = new Map(GROUPS.map((g) => [g.id, g.label]));
const found = computed(() => filterPrices(props.list?.items ?? [], q.value, group.value));
const div = (ex: number) => (divineEx.value && ex >= divineEx.value ? `${fmtNum(ex / divineEx.value, 1)} Div` : null);
/** Đổi dưới 1% thì không ghi. */
const change = (c: number | null) => (c != null && Math.abs(c) >= 1 ? `${c > 0 ? "+" : "−"}${fmtNum(Math.abs(c), 0)}%` : null);
</script>

<template>
  <div class="pt">
    <Empty v-if="list && !list.items.length" icon="coins" text="Chưa có giá nào. Bấm Lấy giá mới để lấy từ poe.ninja."><span /></Empty>
    <template v-else>
      <input ref="box" v-model="q" type="search" placeholder="Gõ tên, ví dụ: divine, omen of whittling" aria-label="Tên currency, rune, gem…" />
      <Segmented v-model="group" :items="groups" label="Nhóm" />
      <Empty v-if="list && !found.length" :text="`Không có món nào tên “${q}”`" :action="group ? 'Tìm ở mọi nhóm' : undefined" @action="group = ''"><span v-if="!group" /></Empty>
      <ul v-else>
        <li v-for="i in found.slice(0, shown)" :key="i.group + i.name">
          <ItemIcon :src="currencyIcon(i.name)" :path="gemInfo(i.name)?.icon" :size="32" />
          <div class="nm"><div>{{ i.name }}</div><div class="dim"><template v-if="!group">{{ label.get(i.group) }}</template> <span v-if="change(i.change7)" :class="i.change7! > 0 ? 'up' : 'down'" title="Giá đổi trong 7 ngày">{{ change(i.change7) }}</span></div></div>
          <div class="ex"><b>{{ fmtEx(i.ex) }} Ex</b><div v-if="div(i.ex)" class="dim">{{ div(i.ex) }}</div></div>
        </li>
      </ul>
      <button v-if="found.length > shown" type="button" class="lk" @click="shown += PAGE">{{ `Xem thêm ${found.length - shown} món` }}</button>
    </template>
  </div>
</template>

<style scoped>
.pt { display: flex; flex-direction: column; gap: var(--s2); }
input { width: 100%; }
ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 0 var(--s5); list-style: none; margin: 0; padding: 0; }
li { display: grid; grid-template-columns: 32px minmax(0, 1fr) auto; align-items: center; gap: var(--s3); min-height: 48px; border-bottom: 1px solid var(--border-faint); }
.nm { overflow-wrap: anywhere; }
.nm > :first-child { color: var(--r-currency); }
.ex { text-align: right; white-space: nowrap; }
.lk { align-self: flex-start; }
</style>
