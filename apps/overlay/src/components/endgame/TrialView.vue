<script setup lang="ts">
// Một loại Trial. `brief`: đang đứng trong Trial, chỉ hiện thứ cần lúc đó và boss của đúng tầng.
import { computed, onMounted, ref } from "vue";
import { GRADE_LABEL, searchTrial, trialEntries, trials, type Effects, type Grade, type TrialEntry, type TrialKind } from "../../endgame";
import Pill from "../ui/Pill.vue";
import Fold from "./Fold.vue";
import MoveTable from "./MoveTable.vue";
import NoteList from "./NoteList.vue";
import { loadEffects } from "./stored";

const props = defineProps<{ trial: TrialKind; floor?: number | null; brief?: boolean }>();
const COLOR: Record<Grade, string> = {
  take: "var(--ok)", good: "var(--ok)", ok: "var(--dim)", build: "var(--amber)", bad: "var(--amber)", avoid: "var(--warn)",
};
const effects = ref<Effects | null>(null);
onMounted(async () => { effects.value = await loadEffects(); });

const query = ref("");
const entries = computed(() => trialEntries(effects.value));
const hits = computed(() => searchTrial(entries.value, query.value, props.trial));

const pick = (grades: Grade[]) =>
  entries.value.filter((e) => e.trial === props.trial && e.rating && grades.includes(e.rating.r))
    .sort((a, b) => grades.indexOf(a.rating!.r) - grades.indexOf(b.rating!.r));
const FEW = 4;
const more = ref<Record<string, boolean>>({});
const columns = computed(() => (props.trial === "sekhemas"
  ? [{ id: "take", title: "Nên lấy", good: true, list: pick(["take", "good"]).filter((e) => e.kind === "boon") }, { id: "avoid", title: "Nên tránh", good: false, list: pick(["avoid", "bad"]) }]
  : [{ id: "take", title: "Chọn được", good: true, list: pick(["ok"]) }, { id: "avoid", title: "Nên tránh", good: false, list: pick(["avoid"]) }]));
const shown = (c: { id: string; list: TrialEntry[] }) => (more.value[c.id] ? c.list : c.list.slice(0, FEW));
const depends = computed(() => pick(["build"]));
const why = (e: TrialEntry) => e.rating?.why.replace(/\.$/, "") ?? "";

const s = trials.sekhemas;
const c = trials.chaos;
const rooms = (v: "safe" | "ok" | "avoid") => s.rooms.filter((r) => r.verdict === v);
const bosses = computed(() => (props.trial === "sekhemas" ? s.bosses : c.bosses));
/** Sekhemas: mỗi tầng một boss, đúng thứ tự trong dữ liệu. */
const floorBoss = computed(() => (props.trial === "sekhemas" && props.floor ? s.bosses[props.floor - 1] ?? null : null));
const placeholder = computed(() => (props.trial === "sekhemas" ? "Gõ tên boon hoặc affliction vừa hiện ra" : "Gõ tên modifier vừa hiện ra"));
</script>

<template>
  <div class="tv">
    <input :value="query" type="search" :placeholder="placeholder" :aria-label="placeholder" @input="query = ($event.target as HTMLInputElement).value" />
    <section v-if="query.trim()">
      <div v-if="!hits.length" class="dim">Không có trong dữ liệu.</div>
      <div v-for="e in hits" :key="e.kind + e.name" class="hit">
        <div class="hh">
          <b>{{ e.name }}</b>
          <Pill v-if="e.rating" :color="COLOR[e.rating.r]">{{ GRADE_LABEL[e.rating.r] }}</Pill>
          <Pill v-else color="var(--dim)">chưa chấm</Pill>
          <span class="dim">{{ e.kind }}</span>
        </div>
        <div v-if="e.rating">{{ why(e) }}</div>
        <div v-for="x in e.stats" :key="x" class="stat">{{ x }}</div>
      </div>
    </section>
    <template v-else>
      <section class="cols">
        <div v-for="k in columns" :key="k.id">
          <h3>{{ k.title }}</h3>
          <div v-for="e in shown(k)" :key="e.name" :title="e.stats.join('\n') || undefined"><b :class="k.good ? 'good' : 'bad'">{{ e.name }}</b> <span class="dim">{{ why(e) }}</span></div>
          <button v-if="k.list.length > FEW" type="button" class="lk" @click="more[k.id] = !more[k.id]">{{ more[k.id] ? "Thu gọn" : `Xem đủ ${k.list.length}` }}</button>
        </div>
      </section>
      <section v-if="trial === 'sekhemas'">
        <h3>Phòng</h3>
        <div><span class="good">Vào:</span> <template v-for="(r, i) in rooms('safe')" :key="r.name">{{ i ? ", " : "" }}{{ r.name }}</template></div>
        <div><span class="bad">Tránh:</span> <template v-for="(r, i) in rooms('avoid')" :key="r.name">{{ i ? ", " : "" }}{{ r.name }}</template></div>
        <div v-for="r in rooms('ok')" :key="r.name" class="dim">{{ r.name }}: {{ r.why }}</div>
      </section>
      <section v-else>
        <h3>Mục tiêu phòng</h3>
        <div>{{ c.objectives.map((o) => o.text).join(" ") }}</div>
      </section>

      <section v-if="brief && floorBoss">
        <h3>Boss tầng {{ floor }}: {{ floorBoss.name }} <Pill v-if="floorBoss.conf === 'low'" color="var(--amber)">ít nguồn</Pill></h3>
        <MoveTable :moves="floorBoss.moves" />
      </section>
      <section v-else>
        <h3>Boss</h3>
        <Fold v-for="(b, i) in bosses" :key="b.name" :k="`tb:${b.name}`" :title="b.name" :meta="trial === 'sekhemas' ? `tầng ${i + 1}` : undefined">
          <MoveTable :moves="b.moves" />
          <Pill v-if="b.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
        </Fold>
        <Fold v-if="trial === 'chaos'" k="tb:trialmaster" :title="c.trialmaster.name">
          <NoteList :items="c.trialmaster.access" />
          <MoveTable :moves="c.trialmaster.moves" />
          <Pill v-if="c.trialmaster.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
        </Fold>
      </section>

      <section>
        <Fold v-if="depends.length" :k="`${trial}:build`" title="Tuỳ build" :meta="String(depends.length)">
          <div v-for="e in depends" :key="e.name"><b>{{ e.name }}</b> <span class="dim">{{ why(e) }}</span></div>
        </Fold>
        <template v-if="trial === 'sekhemas'">
          <Fold k="sekhemas:honour" title="Honour"><NoteList :items="s.honour" /></Fold>
          <Fold k="sekhemas:tips" title="Mẹo"><NoteList :items="s.tips" /></Fold>
          <Fold k="sekhemas:relics" title="Relic"><NoteList :items="s.relics" /></Fold>
          <Fold k="sekhemas:points" title="Điểm ascendancy"><NoteList :items="s.points" /></Fold>
          <Fold k="sekhemas:entry" title="Vào và số tầng"><NoteList :items="[...s.entry, ...s.floors]" /></Fold>
        </template>
        <template v-else>
          <Fold k="chaos:wagers" title="Wager"><NoteList :items="c.wagers" /></Fold>
          <Fold k="chaos:tips" title="Mẹo"><NoteList :items="c.tips" /></Fold>
          <Fold k="chaos:points" title="Điểm ascendancy"><NoteList :items="c.points" /></Fold>
          <Fold k="chaos:entry" title="Vào và số round"><NoteList :items="[...c.entry, ...c.rounds]" /></Fold>
        </template>
        <Fold k="trial:order" title="Thứ tự nên làm"><NoteList :items="trials.order" /></Fold>
      </section>
    </template>
  </div>
</template>

<style scoped>
.tv { display: flex; flex-direction: column; gap: var(--s3); }
input { width: 100%; }
.hit { padding: var(--s2) 0; border-bottom: 1px solid var(--border-faint); }
.hh { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); }
.stat { color: var(--mod); white-space: pre-line; }
.cols { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: var(--s2) var(--s4); }
.good { color: var(--ok); }
.bad { color: var(--warn); }
</style>
