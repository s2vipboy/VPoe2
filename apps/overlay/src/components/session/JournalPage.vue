<script setup lang="ts">
// Nhật ký map (spec 32): đọc lại Client.txt khi mở trang; không lưu gì.
import { computed, onMounted, ref, watch } from "vue";
import { api, type Journal, type LogSnapshot } from "../../api";
import { dayLabel, duration, GLANCE_SECONDS, journalView, sortPlaces, type Period, type SortBy } from "../../journal";
import { goTo } from "../../nav";
import Empty from "../ui/Empty.vue";
import IconBtn from "../ui/IconBtn.vue";
import Segmented from "../ui/Segmented.vue";

const props = defineProps<{ active: boolean; hasLog: boolean; snapshot: LogSnapshot | null }>();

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
const period = stored<Period>("journal.period", ["week", "today", "all"]);
const sortBy = stored<SortBy>("journal.sort", ["runs", "deaths", "time"]);
const PERIODS = [{ id: "today", label: "Hôm nay" }, { id: "week", label: "7 ngày" }, { id: "all", label: "Tất cả" }];
const SORTS = [{ id: "runs", label: "Nhiều lượt" }, { id: "deaths", label: "Chết nhiều" }, { id: "time", label: "Lâu nhất" }];

const v = computed(() => (data.value ? journalView(data.value, period.value as Period, now.value) : null));

const PLACES = 8;
const allPlaces = ref(false);
const places = computed(() => sortPlaces(v.value?.places ?? [], sortBy.value as SortBy));
const RUNS = 20;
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
</script>

<template>
  <div class="jr">
    <Empty v-if="!hasLog" icon="map" text="Nhật ký đọc từ Client.txt, chưa nối file này" action="Chọn file" @action="goTo('settings:game')" />
    <template v-else>
      <div class="top">
        <Segmented v-model="period" :items="PERIODS" label="Khoảng thời gian" />
        <IconBtn icon="refresh" tip="Đọc lại Client.txt" :disabled="busy" @click="load" />
      </div>
      <div v-if="err" class="error">{{ err }}</div>
      <div v-if="!v && !err" class="dim">Đang đọc…</div>

      <template v-if="v">
        <div v-if="totalRuns" class="sum">
          <span>Map <b>{{ v.maps }}</b></span>
          <span v-if="v.typical != null" title="Trung vị: một nửa số map nhanh hơn, một nửa chậm hơn">Thường mất <b>{{ duration(v.typical) }}</b></span>
          <span title="Gồm cả Trial và các điểm không phải map; không tính lúc ở hideout">Tổng <b>{{ duration(v.totalSeconds) }}</b></span>
          <span>Chết <b :class="{ low: v.deaths > 0 }">{{ v.deaths }}</b></span>
        </div>
        <Empty v-else icon="map" text="Chưa có lượt chạy nào trong khoảng này" />

        <section v-if="v.worst.length">
          <h2>Chết nhiều nhất ở</h2>
          <ul class="worst"><li v-for="w in v.worst" :key="w.zone"><b>{{ w.zone }}</b> <span class="low">{{ w.n }} lần</span></li></ul>
        </section>

        <div v-if="v.campaign.worst" class="dim">Lúc đi campaign: chết {{ v.campaign.deaths }} lần, nhiều nhất ở {{ v.campaign.worst.zone }} ({{ v.campaign.worst.n }}).</div>

        <section v-if="places.length">
          <div class="top">
            <h2>Theo từng nơi</h2>
            <Segmented v-model="sortBy" :items="SORTS" label="Thứ tự" />
          </div>
          <table>
            <thead><tr><th>Nơi</th><th class="n">Lượt</th><th class="n">Thường mất</th><th class="n">Chết</th></tr></thead>
            <tbody>
              <tr v-for="p in allPlaces ? places : places.slice(0, PLACES)" :key="p.name">
                <td>{{ p.name }}</td><td class="n">{{ p.runs }}</td><td class="n">{{ duration(p.typical) }}</td>
                <td class="n" :class="{ low: p.deaths > 0 }">{{ p.deaths || "—" }}</td>
              </tr>
            </tbody>
          </table>
          <button v-if="places.length > PLACES" type="button" class="more" @click="allPlaces = !allPlaces">{{ allPlaces ? "Thu gọn" : `Xem đủ ${places.length} nơi` }}</button>
        </section>

        <section v-if="days.length">
          <h2>Từng lượt</h2>
          <template v-for="d in days" :key="d.day">
            <h3>{{ dayLabel(d.day, now) }}</h3>
            <div v-for="r in d.runs" :key="r.at" class="run">
              <span class="dim n">{{ r.at.slice(11, 16) }}</span>
              <span class="nm">{{ r.name }} <span class="dim">lv {{ r.level }}</span></span>
              <span v-if="r.deaths" class="low">chết {{ r.deaths }}</span>
              <span class="n">{{ duration(r.seconds) }}</span>
            </div>
          </template>
          <button v-if="totalRuns > shownRuns" type="button" class="more" @click="shownRuns += 40">Xem thêm ({{ totalRuns - shownRuns }})</button>
        </section>

        <p class="dim note">
          <template v-if="since">Client.txt có từ {{ since }}; xoá file đó thì nhật ký cũng mất. </template>Log không ghi map đã xong hay chưa.
          <template v-if="v.glances">Bỏ {{ v.glances }} lần chỉ ghé qua dưới {{ GLANCE_SECONDS }} giây.</template>
        </p>
      </template>
    </template>
  </div>
</template>

<style scoped>
.jr { display: flex; flex-direction: column; gap: var(--s4); max-width: 720px; }
.top { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: var(--s2); margin-bottom: var(--s1); }
.sum { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--s1) var(--s5); }
.sum b { font-size: var(--fs-xl); margin-left: var(--s1); font-variant-numeric: tabular-nums; }
.worst { display: flex; flex-wrap: wrap; gap: var(--s1) var(--s5); margin: var(--s1) 0 0; padding: 0; list-style: none; }
th { text-align: left; color: var(--dim); font-size: var(--fs-s); font-weight: 600; }
th, td { padding: var(--s1) var(--s2); border-bottom: 1px solid var(--border-faint); }
.n { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
.run { display: grid; grid-template-columns: 44px minmax(0, 1fr) auto 64px; gap: var(--s2); align-items: baseline; padding: var(--s1) 0; border-bottom: 1px solid var(--border-faint); }
.run > :last-child { grid-column: 4; }
.nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.more { margin-top: var(--s2); }
.note { margin: 0; font-size: var(--fs-s); }
</style>
