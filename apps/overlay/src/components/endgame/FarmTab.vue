<script setup lang="ts">
import { api } from "../../api";
import { farms, maps, planFor, tablets, waystones } from "../../endgame";
import type { Conf } from "../../data/endgame/types";
import Pill from "../ui/Pill.vue";
import Fold from "./Fold.vue";
import NoteList from "./NoteList.vue";

defineProps<{ section: "farm" | "waystone" | "tablet" | "map" }>();
const DOTS = [["Vốn", "invest"], ["Thưởng", "reward"]] as const;
const MAPS = [
  { id: "oneTry", title: "Chết là mất", warn: true },
  { id: "noLeagueDrops", title: "Không rơi đồ league" },
  { id: "good", title: "Map dễ chạy" },
  { id: "weak", title: "Map khó chạy" },
] as const;
const named = (list: { name: string; why: string; src: string[]; conf: Conf }[]) => list.map((m) => ({ ...m, text: m.why }));
const want = waystones.want;
const rolling = waystones.rolling.map((r) => ({ ...r, name: r.tiers }));
const tiers = waystones.tiers.map((t) => ({ ...t, name: t.tier, text: `area level ${t.areaLevel}` }));
const revives = waystones.revives.map((r) => ({ ...r, name: `${r.mods} mod`, text: `${r.revives} revive` }));
const dangerous = waystones.dangerous.map((d) => ({ ...d, name: d.group, text: d.mods.join(", ") }));
const uniques = tablets.uniques.map((u) => ({ ...u, text: `${u.uses} lần dùng` }));
const atlas = (plan: string) => api.panelOpen("atlas", plan).catch(() => {});
</script>

<template>
  <div>
    <template v-if="section === 'farm'">
      <Fold v-for="f in farms" :key="f.id" :k="`farm:${f.id}`" :title="f.name">
        <template #meta>
          <span class="meta">
            <span class="who">{{ f.forWho }}</span>
            <span v-for="[label, field] in DOTS" :key="field" class="rate" :title="f[field] == null ? `${label}: chưa rõ` : `${label} ${f[field]}/5`">
              {{ label }}
              <span v-if="f[field] == null">chưa rõ</span>
              <span v-else class="dots" role="img" :aria-label="`${f[field]} trên 5`"><i v-for="n in 5" :key="n" :class="{ on: n <= f[field]! }" /></span>
            </span>
          </span>
        </template>
        <dl>
          <template v-for="[title, list] in ([['Cách chạy', f.how], ['Rơi gì', f.drops], ['Rủi ro', f.risks], ['Tablet', f.tablets], ['Waystone', f.waystone], ['Node atlas', f.nodes], ['Map', f.biomes], ['Master', f.master ? [f.master] : []]] as const)" :key="title">
            <template v-if="list.length"><dt>{{ title }}</dt><dd><div v-for="x in list" :key="x">{{ x }}</div></dd></template>
          </template>
        </dl>
        <button v-if="planFor(f.id)" type="button" class="go" @click="atlas(planFor(f.id)!)">Xem trên Atlas</button>
        <Pill v-if="f.conf === 'low'" color="var(--amber)">ít nguồn</Pill>
      </Fold>
    </template>
    <template v-else-if="section === 'waystone'">
      <Fold k="way:want" title="Mod nên có" default-open><NoteList :items="want" /></Fold>
      <Fold k="way:revives" title="Số revive theo số mod" default-open><NoteList :items="revives" /></Fold>
      <Fold k="way:dangerous" title="Mod nguy hiểm"><NoteList :items="dangerous" /></Fold>
      <Fold k="way:rolling" title="Roll theo tier"><NoteList :items="rolling" /></Fold>
      <Fold k="way:tiers" title="Area level"><NoteList :items="tiers" /></Fold>
      <Fold k="way:tips" title="Mẹo"><NoteList :items="waystones.tips" /></Fold>
    </template>
    <template v-else-if="section === 'tablet'">
      <Fold k="tab:types" title="Loại Tablet" default-open><NoteList :items="tablets.types" /></Fold>
      <Fold k="tab:sources" title="Kiếm ở đâu"><NoteList :items="tablets.sources" /></Fold>
      <Fold k="tab:uses" title="Số lần dùng"><NoteList :items="tablets.uses" /></Fold>
      <Fold k="tab:mods" title="Mod"><NoteList :items="tablets.mods" /></Fold>
      <Fold k="tab:uniques" title="Tablet unique"><NoteList :items="uniques" /></Fold>
    </template>
    <template v-else>
      <Fold
        v-for="m in MAPS" :key="m.id" :k="`map:${m.id}`" :title="m.title" :warn="'warn' in m" :default-open="m.id === 'oneTry'"
        :meta="String(maps[m.id].length)"
      ><NoteList :items="named(maps[m.id])" /></Fold>
    </template>
  </div>
</template>

<style scoped>
.meta { padding-left: 22px; display: flex; flex-wrap: wrap; flex-basis: 100%; gap: 0 var(--s3); color: var(--dim); font-size: var(--fs); font-weight: 400; }
.who { flex-basis: 100%; }
.rate { display: inline-flex; align-items: center; gap: var(--s1); }
.dots { display: inline-flex; gap: 2px; }
.dots i { width: 6px; height: 6px; border-radius: 50%; background: var(--border); }
.dots i.on { background: var(--gold); }
dl { display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: var(--s1) var(--s3); margin: 0; }
dt { color: var(--dim); }
dd { margin: 0; }
.go { margin-top: var(--s2); }
</style>
