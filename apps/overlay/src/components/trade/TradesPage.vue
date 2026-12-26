<script setup lang="ts">
// Trang Mua bán: lịch sử giao dịch đã xong và tổng quy Exalted theo ngày.
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, fmtEx, fmtNum, type HistoryEntry } from "../../api";
import { locale } from "../../i18n";
import { shortCur } from "../../price";
import { nameColor } from "../../rarity";
import { byDay } from "../../trade";
import Empty from "../ui/Empty.vue";
import Notice from "../ui/Notice.vue";
import Segmented from "../ui/Segmented.vue";

const props = defineProps<{ active: boolean }>();
const entries = ref<HistoryEntry[]>([]);
const filter = ref("all");
const confirming = ref(false);
const err = ref<string | null>(null);
const days = computed(() => byDay(entries.value.filter((e) => filter.value === "all" || e.dir === filter.value)));
const time = (at: number) => new Date(at * 1000).toLocaleTimeString(locale(), { hour: "2-digit", minute: "2-digit", hour12: false });

async function load() {
  try {
    entries.value = await api.tradeHistory(500);
    err.value = null;
  } catch (e) {
    err.value = String(e);
  }
}
async function clear() {
  confirming.value = false;
  try {
    await api.tradeHistoryClear();
    await load();
  } catch (e) {
    err.value = String(e);
  }
}
watch(() => props.active, (a) => { if (a) void load(); }, { immediate: true });
let un: UnlistenFn | null = null;
let dead = false;
onMounted(async () => {
  const u = await listen("trades-changed", () => { if (props.active) void load(); });
  if (dead) return u();
  un = u;
});
onUnmounted(() => {
  dead = true;
  un?.();
});
</script>

<template>
  <div class="tr">
    <Segmented v-model="filter" label="Lọc" :items="[{ id: 'all', label: 'Tất cả' }, { id: 'in', label: 'Bán' }, { id: 'out', label: 'Mua' }]" />
    <Teleport v-if="active && entries.length" defer to="#page-actions">
      <template v-if="confirming">
        Xoá hết lịch sử?
        <button type="button" class="danger" @click="clear">Xoá</button>
        <button type="button" @click="confirming = false">Huỷ</button>
      </template>
      <button v-else type="button" @click="confirming = true">Xoá lịch sử</button>
    </Teleport>
    <Notice v-if="err" kind="error">{{ err }}</Notice>
    <Empty v-if="!days.length" icon="trade" text="Chưa có giao dịch nào" />
    <table v-else class="dt pane">
      <thead><tr><th>Giờ</th><th>Loại</th><th class="w">Món</th><th>Người</th><th class="n">Giá</th><th class="n">Quy đổi</th></tr></thead>
      <tbody v-for="d in days" :key="d.day">
        <tr class="day">
          <td colspan="3"><b>{{ d.day }}</b><span v-if="d.unpriced" class="dim"> · {{ d.unpriced }} chưa quy được</span></td>
          <td colspan="3" class="n">
            <span v-if="d.sold">Bán <b class="up">{{ fmtEx(d.sold) }} Ex</b></span>
            <span v-if="d.bought">Mua <b class="down">{{ fmtEx(d.bought) }} Ex</b></span>
          </td>
        </tr>
        <tr v-for="e in d.rows" :key="e.key">
          <td class="dim">{{ time(e.at) }}</td>
          <td>{{ e.dir === "in" ? "Bán" : "Mua" }}</td>
          <td class="w" :style="{ color: nameColor(e.item) }" :title="e.item ?? undefined">{{ e.item ?? "Không rõ món" }}</td>
          <td class="pl" :title="e.player">{{ e.player }}</td>
          <td class="n"><template v-if="e.amount != null">{{ fmtNum(e.amount, 2) }} {{ shortCur(e.currency ?? "") }}</template></td>
          <td class="n dim">{{ e.exalted != null ? `${fmtEx(e.exalted)} Ex` : "" }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
.tr { display: flex; flex-direction: column; align-items: flex-start; gap: var(--s3); }
.tr > :not(:first-child) { align-self: stretch; }
button.danger { color: var(--warn); }
.dt { padding: var(--s2) var(--s4); border-collapse: separate; border-spacing: 0; }
.w { width: 100%; max-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.pl { max-width: 150px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.day td { height: 40px; vertical-align: bottom; padding-bottom: var(--s1); }
.day span + span { margin-left: var(--s4); }
</style>
