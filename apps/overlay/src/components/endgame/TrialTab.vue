<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { GRADE_LABEL, searchTrial, trialEntries, trials, type Effects, type Grade, type TrialEntry, type TrialKind } from "../../endgame";
import Notice from "../ui/Notice.vue";
import Pill from "../ui/Pill.vue";
import Segmented from "../ui/Segmented.vue";
import Fold from "./Fold.vue";
import Moves from "./Moves.vue";
import NoteList from "./NoteList.vue";
import { loadEffects, open, trialSeg } from "./stored";

const SEGS = [{ id: "sekhemas", label: "Sekhemas" }, { id: "chaos", label: "Chaos" }];
const COLOR: Record<Grade, string> = {
  take: "var(--ok)", good: "var(--ok)", ok: "var(--dim)", build: "var(--amber)", bad: "var(--amber)", avoid: "var(--warn)",
};
const ROOM = { safe: ["An toàn", "var(--ok)"], ok: ["Được", "var(--dim)"], avoid: ["Tránh", "var(--warn)"] } as const;

const effects = ref<Effects | null>(null);
const loaded = ref(false);
onMounted(async () => {
  effects.value = await loadEffects();
  loaded.value = true;
});

const query = ref("");
const entries = computed(() => trialEntries(effects.value));
const hits = computed(() => searchTrial(entries.value, query.value, trialSeg.value as TrialKind));

const pick = (trial: TrialKind, grades: Grade[]) =>
  entries.value.filter((e) => e.trial === trial && e.rating && grades.includes(e.rating.r))
    .sort((a, b) => grades.indexOf(a.rating!.r) - grades.indexOf(b.rating!.r));
const columns = computed(() => (trialSeg.value === "sekhemas"
  ? [{ title: "Nên lấy", list: pick("sekhemas", ["take", "good"]).filter((e) => e.kind === "boon") }, { title: "Nên tránh", list: pick("sekhemas", ["avoid", "bad"]) }]
  : [{ title: "Chọn được", list: pick("chaos", ["ok"]) }, { title: "Nên tránh", list: pick("chaos", ["avoid"]) }]));
const depends = computed(() => pick(trialSeg.value as TrialKind, ["build"]));
const why = (e: TrialEntry) => [e.rating?.why, e.rating?.build].filter(Boolean).join(" ");
</script>

<template>
  <div>
    <input :value="query" @input="query = ($event.target as HTMLInputElement).value" type="search" placeholder="Tên boon / affliction / modifier" aria-label="Tìm boon, affliction, modifier" />
    <Notice v-if="loaded && !effects" kind="info">Bản này không kèm mô tả hiệu ứng. Rê chuột trong game hoặc tra PoE2DB để xem.</Notice>
    <template v-if="query.trim()">
      <p v-if="!hits.length" class="dim">Không thấy trong dữ liệu.</p>
      <div v-for="e in hits" :key="e.kind + e.name" class="hit">
        <div class="hh">
          <Pill v-if="e.rating" :color="COLOR[e.rating.r]">{{ GRADE_LABEL[e.rating.r] }}</Pill>
          <Pill v-else color="var(--dim)">chưa chấm</Pill>
          <b>{{ e.name }}</b>
          <span class="dim">{{ e.kind }}</span>
        </div>
        <div v-if="e.rating">{{ why(e) }}</div>
        <div v-for="s in e.stats" :key="s" class="stat">{{ s }}</div>
      </div>
    </template>
    <template v-else>
      <Segmented v-model="trialSeg" :items="SEGS" label="Loại trial" />
      <div class="cols">
        <div v-for="c in columns" :key="c.title">
          <h3>{{ c.title }}</h3>
          <div v-for="e in c.list" :key="e.name">
            <button type="button" class="name" :aria-expanded="!!open[`r:${e.name}`]" :style="{ color: COLOR[e.rating!.r] }" @click="open[`r:${e.name}`] = !open[`r:${e.name}`]">{{ e.name }}</button>
            <div v-if="open[`r:${e.name}`]" class="why">
              {{ why(e) }}
              <div v-for="s in e.stats" :key="s" class="stat">{{ s }}</div>
            </div>
          </div>
        </div>
      </div>
      <Fold v-if="depends.length" :k="`${trialSeg}:build`" title="Tuỳ build" :meta="String(depends.length)">
        <p v-for="e in depends" :key="e.name"><b>{{ e.name }}</b>: {{ why(e) }}</p>
      </Fold>

      <template v-if="trialSeg === 'sekhemas'">
        <Fold k="sekhemas:rooms" title="Phòng">
          <p v-for="r in trials.sekhemas.rooms" :key="r.name">
            <Pill :color="ROOM[r.verdict][1]">{{ ROOM[r.verdict][0] }}</Pill> <b>{{ r.name }}</b>: {{ r.why }}
          </p>
        </Fold>
        <Fold k="sekhemas:points" title="Điểm ascendancy"><NoteList :items="trials.sekhemas.points" /></Fold>
        <Fold k="sekhemas:honour" title="Honour"><NoteList :items="trials.sekhemas.honour" /></Fold>
        <Fold k="sekhemas:entry" title="Vào và số tầng"><NoteList :items="[...trials.sekhemas.entry, ...trials.sekhemas.floors]" /></Fold>
        <Fold k="sekhemas:relics" title="Relic"><NoteList :items="trials.sekhemas.relics" /></Fold>
        <Fold k="sekhemas:tips" title="Mẹo"><NoteList :items="trials.sekhemas.tips" /></Fold>
      </template>
      <template v-else>
        <Fold k="chaos:points" title="Điểm ascendancy"><NoteList :items="trials.chaos.points" /></Fold>
        <Fold k="chaos:entry" title="Vào và số round"><NoteList :items="[...trials.chaos.entry, ...trials.chaos.rounds]" /></Fold>
        <Fold k="chaos:objectives" title="Mục tiêu phòng"><NoteList :items="trials.chaos.objectives" /></Fold>
        <Fold k="chaos:wagers" title="Wager"><NoteList :items="trials.chaos.wagers" /></Fold>
        <Fold k="chaos:tips" title="Mẹo"><NoteList :items="trials.chaos.tips" /></Fold>
      </template>
      <Fold k="trial:order" title="Thứ tự nên làm"><NoteList :items="trials.order" /></Fold>

      <h3 class="bh">Boss</h3>
      <Fold v-for="b in trialSeg === 'sekhemas' ? trials.sekhemas.bosses : trials.chaos.bosses" :key="b.name" :k="`tb:${b.name}`" :title="b.name">
        <Moves :moves="b.moves" />
        <Pill v-if="b.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
      </Fold>
      <Fold v-if="trialSeg === 'chaos'" k="tb:trialmaster" :title="trials.chaos.trialmaster.name">
        <NoteList :items="trials.chaos.trialmaster.access" />
        <Moves :moves="trials.chaos.trialmaster.moves" />
        <Pill v-if="trials.chaos.trialmaster.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
      </Fold>
    </template>
  </div>
</template>

<style scoped>
input { margin-bottom: var(--s2); }
.hit { padding: var(--s2) 0; border-bottom: 1px solid var(--border-faint); }
.hh { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); }
.hh b { font-size: var(--fs-l); }
.stat { color: var(--mod); font-size: var(--fs-s); white-space: pre-line; }
.cols { display: flex; flex-wrap: wrap; gap: var(--s1) var(--s3); margin: var(--s2) 0; }
.cols > div { flex: 1 1 170px; min-width: 0; }
.name { display: block; width: 100%; text-align: left; background: transparent; border: 0; padding: 0 var(--s1); }
.why { padding: 0 var(--s1) var(--s1); font-size: var(--fs-s); color: var(--dim); }
.bh { margin-top: var(--s3); }
p { margin: var(--s1) 0; }
</style>
