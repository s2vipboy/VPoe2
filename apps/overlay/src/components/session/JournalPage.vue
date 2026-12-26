<script setup lang="ts">
// Nhật ký map (spec 32): đọc lại Client.txt khi mở trang; không lưu gì.
import { computed, onMounted, ref, watch } from "vue";
import { api, type Journal, type LogSnapshot } from "../../api";
import { dayLabel, duration, GLANCE_SECONDS, journalView, sortPlaces, type Period, type SortBy } from "../../journal";
import { goTo } from "../../nav";
import SessionCard from "../now/SessionCard.vue";
import Empty from "../ui/Empty.vue";
import Segmented from "../ui/Segmented.vue";

const props = defineProps<{ active: boolean; hasLog: boolean; hasBuild: boolean; syncKey: string | undefined; snapshot: LogSnapshot | null }>();

const data = ref<Journal | null>(null);
const now = ref(Date.now());
const err = ref<string | null>(null);
const busy = ref(false);
async function load() {
  if (!props.hasLog || busy.value) return;
  busy.value = true;
  err.value = null;
  try {
    data.value = await api.mapJournal();
    now.value = Date.now();
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = false;
  }
}
onMounted(load);
// Mở lại trang, đổi vùng, chết hoặc đổi file log: đọc lại nếu trang đang hiện.
watch(
  () => [props.active, props.hasLog, props.snapshot?.path, props.snapshot?.state.zoneAt, props.snapshot?.session.deaths],
  () => { if (props.active) void load(); },
);

function stored<T extends string>(key: string, ok: readonly T[]) {
  const v = localStorage.getItem(key) as T | null;
  const r = ref(v && ok.includes(v) ? v : ok[0]);
  watch(r, (x) => localStorage.setItem(key, x as string));
  return r;
}
const period = stored<Period | "session">("journal.period", ["session", "week", "today", "all"]);
const sortBy = stored<SortBy>("journal.sort", ["runs", "deaths", "time"]);
const PERIODS = [{ id: "session", label: "Phiên này" }, { id: "today", label: "Hôm nay" }, { id: "week", label: "7 ngày" }, { id: "all", label: "Tất cả" }];
const SORTS: [SortBy, string][] = [["runs", "Lượt"], ["time", "Lâu"], ["deaths", "Chết"]];

const v = computed(() => (data.value && period.value !== "session" ? journalView(data.value, period.value as Period, now.value) : null));

const PLACES = 11;
const allPlaces = ref(false);
const places = computed(() => sortPlaces(v.value?.places ?? [], sortBy.value as SortBy));
const RUNS = 10;
const shownRuns = ref(RUNS);
watch(period, () => { shownRuns.value = RUNS; });
const totalRuns = computed(() => v.value?.days.reduce((a, d) => a + d.runs.length, 0) ?? 0);
const days = computed(() => {
  let left = shownRuns.value;
  return (v.value?.days ?? []).flatMap((d) => {
    const runs = d.runs.slice(0, Math.max(0, left));
    left -= runs.length;
    return runs.length ? [{ ...d, runs }] : [];
  });
});
const since = computed(() => data.value?.since?.slice(0, 10).split("/").reverse().join("/") ?? null);
const foot = computed(() => [
  v.value?.campaign.worst && `Lúc đi campaign: chết ${v.value.campaign.deaths} lần, nhiều nhất ở ${v.value.campaign.worst.zone} (${v.value.campaign.worst.n}).`,
  since.value && `Client.txt có từ ${since.value}; xoá file đó thì nhật ký cũng mất.`,
  "Log không ghi map đã xong hay chưa.",
  v.value?.glances && `Bỏ ${v.value.glances} lần chỉ ghé qua dưới ${GLANCE_SECONDS} giây.`,
].filter(Boolean).join(" "));
</script>

<template>
  <div class="jr">
    <Empty v-if="!hasLog" icon="map" text="Nhật ký đọc từ Client.txt, chưa nối file này" action="Chọn file" @action="goTo('settings:game')" />
    <template v-else>
      <Teleport v-if="active" defer to="#page-actions"><button type="button" title="Đọc lại Client.txt" :disabled="busy" @click="load">Đọc lại</button></Teleport>
      <Segmented v-model="period" class="per" :items="PERIODS" label="Khoảng thời gian" />
      <div v-if="err" class="error">{{ err }}</div>

      <template v-if="period === 'session'">
        <SessionCard v-if="snapshot" :snapshot="snapshot" :sync-key="syncKey" :has-build="hasBuild" />
        <Empty v-else icon="map" text="Chưa đọc phiên chơi này" action="Bật Tự theo dõi" @action="goTo('settings:game')" />
      </template>
      <div v-else-if="!v && !err" class="dim">Đang đọc…</div>

      <template v-else-if="v">
        <div v-if="totalRuns" class="sums">
          <span>Map <b>{{ v.maps }}</b></span>
          <span v-if="v.typical != null" title="Trung vị: một nửa số map nhanh hơn, một nửa chậm hơn">Thường mất <b>{{ duration(v.typical) }}</b></span>
          <span title="Gồm cả Trial và các điểm không phải map; không tính lúc ở hideout">Tổng <b>{{ duration(v.totalSeconds) }}</b></span>
          <span>Chết <b :class="{ low: v.deaths > 0 }">{{ v.deaths }}</b></span>
          <span v-if="v.worst.length" class="dim">Nhiều nhất ở {{ v.worst[0].zone }} ({{ v.worst[0].n }})</span>
        </div>
        <Empty v-else icon="map" text="Chưa có lượt chạy nào trong khoảng này" />

        <div v-if="totalRuns" class="cols">
          <section class="pane">
            <table class="dt">
              <thead><tr>
                <th>Nơi</th>
                <th v-for="[id, label] in SORTS" :key="id" class="n" :aria-sort="sortBy === id ? 'descending' : 'none'"><button type="button" class="sort" :class="{ on: sortBy === id }" :title="id === 'time' ? 'Thời gian thường mất. Bấm để xếp theo cột này' : 'Bấm để xếp theo cột này'" @click="sortBy = id">{{ label }}</button></th>
              </tr></thead>
              <tbody>
                <tr v-for="p in allPlaces ? places : places.slice(0, PLACES)" :key="p.name">
                  <td class="nm" :title="p.name">{{ p.name }}</td><td class="n">{{ p.runs }}</td><td class="n">{{ duration(p.typical) }}</td>
                  <td class="n" :class="{ low: p.deaths > 0 }">{{ p.deaths || "" }}</td>
                </tr>
              </tbody>
            </table>
            <button v-if="places.length > PLACES" type="button" class="lk" @click="allPlaces = !allPlaces">{{ allPlaces ? "Thu gọn" : `Xem đủ ${places.length} nơi` }}</button>
          </section>

          <section class="pane">
            <table class="dt">
              <tbody v-for="d in days" :key="d.day">
                <tr><th colspan="4">{{ dayLabel(d.day, now) }}</th></tr>
                <tr v-for="r in d.runs" :key="r.at">
                  <td class="dim">{{ r.at.slice(11, 16) }}</td>
                  <td class="nm" :title="r.name">{{ r.name }} <span class="dim">lv {{ r.level }}</span></td>
                  <td class="n low">{{ r.deaths ? `chết ${r.deaths}` : "" }}</td>
                  <td class="n">{{ duration(r.seconds) }}</td>
                </tr>
              </tbody>
            </table>
            <button v-if="totalRuns > shownRuns" type="button" class="lk" @click="shownRuns += 40">Xem thêm ({{ totalRuns - shownRuns }})</button>
          </section>
        </div>

        <p class="dim">{{ foot }}</p>
      </template>
    </template>
  </div>
</template>

<style scoped>
.jr { display: flex; flex-direction: column; gap: var(--s3); }
.per { align-self: flex-start; }
.cols { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); align-items: start; gap: var(--s3); }
.nm { width: 100%; max-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.dt td:last-child { min-width: 44px; }
.sort { min-height: 24px; padding: 0; background: transparent; border-color: transparent; color: var(--dim); font-weight: 400; }
.sort:hover:not(:disabled) { border-color: transparent; color: var(--text); }
.sort.on { color: var(--gold); }
p { margin: 0; max-width: 75ch; }
</style>
