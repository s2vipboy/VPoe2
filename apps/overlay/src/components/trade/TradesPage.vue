<script setup lang="ts">
// Trang Mua bán: lịch sử giao dịch đã xong và tổng quy Exalted theo ngày.
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, fmtEx, fmtNum, type HistoryEntry } from "../../api";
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
const time = (at: number) => new Date(at * 1000).toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit", hour12: false });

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
  <div>
    <div class="head">
      <Segmented v-model="filter" label="Lọc" :items="[{ id: 'all', label: 'Tất cả' }, { id: 'in', label: 'Bán' }, { id: 'out', label: 'Mua' }]" />
      <span v-if="entries.length" class="right">
        <template v-if="confirming">
          Xoá hết lịch sử?
          <button type="button" class="danger" @click="clear">Xoá</button>
          <button type="button" @click="confirming = false">Huỷ</button>
        </template>
        <button v-else type="button" @click="confirming = true">Xoá lịch sử</button>
      </span>
    </div>
    <Notice v-if="err" kind="error">{{ err }}</Notice>
    <Empty v-if="!days.length" icon="trade" text="Chưa có giao dịch nào" />
    <section v-for="d in days" :key="d.day">
      <h3>
        {{ d.day }}
        <span v-if="d.sold" class="up">Bán {{ fmtEx(d.sold) }} Ex</span>
        <span v-if="d.bought" class="down">Mua {{ fmtEx(d.bought) }} Ex</span>
        <span v-if="d.unpriced">{{ d.unpriced }} chưa quy được</span>
      </h3>
      <table>
        <tr v-for="e in d.rows" :key="e.key">
          <td class="dim">{{ time(e.at) }}</td>
          <td>{{ e.dir === "in" ? "Bán" : "Mua" }}</td>
          <td :style="{ color: nameColor(e.item) }">{{ e.item ?? "Không rõ món" }}</td>
          <td>{{ e.player }}</td>
          <td><template v-if="e.amount != null">{{ fmtNum(e.amount, 2) }} {{ shortCur(e.currency ?? "") }}</template></td>
          <td class="dim">{{ e.exalted != null ? `${fmtEx(e.exalted)} Ex` : "" }}</td>
        </tr>
      </table>
    </section>
  </div>
</template>

<style scoped>
.head { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); margin-bottom: var(--s2); }
.right { margin-left: auto; display: inline-flex; align-items: center; gap: var(--s2); }
button.danger { color: var(--warn); border-color: var(--warn); }
h3 { display: flex; flex-wrap: wrap; gap: var(--s3); margin-top: var(--s3); }
</style>
