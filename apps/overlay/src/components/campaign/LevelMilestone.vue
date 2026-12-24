<script setup lang="ts">
// Bảng Skill & Passive (spec 28 §3): 5 node cộng tiếp, lệch kế hoạch, gem hiện tại và gem đổi trong [charLevel, charLevel+5].
// Chế độ chữ (compact) là bản tóm tắt ngắn.
// Passive: mốc build (builds/<build>/milestones) trong khoảng; không có thì 1 dòng mốc kế gần nhất.
// Gem: stage leveling của plan (levelFrom/levelTo) nếu khác nhau giữa đầu và cuối khoảng; không thì gem của mốc.
import { computed, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, type BuildView, type LevelsFile, type Milestone } from "../../api";
import { loadTreeJson, type TreeJson } from "../../tree/treeData";
import { buildLevelPlan, nodeInfo } from "../../tree/levelPlan";
import { passiveProgress } from "../../tree/progress";
import { MILESTONE_EVENT, MILESTONE_KEY, type MilestoneView } from "../../tree/milestoneView";
import { cleanStat } from "../../statVi";
import { emitTo } from "@tauri-apps/api/event";
import { diffPassives } from "../../tree/milestoneDiff";
import Term from "../ui/Term.vue";
import GemDetail from "../gems/GemDetail.vue";
import GemIcon from "../gems/GemIcon.vue";
import { gemInfo } from "../../gems";

const props = defineProps<{ charLevel: number | null | undefined; compact?: boolean; allocated?: string[] }>();
const WINDOW = 5;

const miles = ref<Milestone[]>([]);
const tree = ref<TreeJson | null>(null);
const treeErr = ref(false);
const build = ref<BuildView | null>(null);
const levels = ref<LevelsFile | null>(null);

async function load() {
  miles.value = await api.buildMilestones().catch(() => []);
  levels.value = await api.buildLevels().catch(() => null);
  build.value = await api.loadBuild().catch(() => null);
  if (miles.value.length || finalSpec.value) tree.value = await loadTreeJson().catch(() => { treeErr.value = true; return null; });
}

let unlisten: UnlistenFn | null = null;
let dead = false;
onMounted(() => {
  void listen("build-changed", () => { void load(); }).then((u) => {
    if (dead) u();
    else unlisten = u;
  });
  void load();
});
onUnmounted(() => {
  dead = true;
  unlisten?.();
});

const lv = computed(() => props.charLevel ?? null);
const prevOf = (m: Milestone) => {
  const i = miles.value.indexOf(m);
  return i > 0 ? miles.value[i - 1] : null;
};

/** Mốc nằm trong [lv, lv+5]; không có thì mốc kế gần nhất (> lv+5). */
const inWindow = computed(() => (lv.value == null ? [] : miles.value.filter((m) => m.level >= lv.value! && m.level <= lv.value! + WINDOW)));
const nextFar = computed(() => (lv.value == null ? null : miles.value.find((m) => m.level > lv.value! + WINDOW) ?? null));

const win = computed(() => inWindow.value.map((m) => ({ m, d: diffPassives(tree.value, prevOf(m), m) })));
const far = computed(() => (nextFar.value ? { m: nextFar.value, d: diffPassives(tree.value, prevOf(nextFar.value), nextFar.value) } : null));

const MAX_CHIPS = 4;

/** Từng level trong [lv, lv+5]: tên node, gộp trùng "Attack Damage ×2"; notable/keystone đánh dấu. */
const rows = computed(() => {
  const f = levels.value, l = lv.value;
  if (!f || l == null || !tree.value) return [];
  const cid = miles.value[0]?.classId ?? null;
  return f.levels
    .filter((e) => e.level >= l && e.level <= l + WINDOW && e.add.length)
    .map((e) => {
      const m = new Map<string, { name: string; n: number; key: boolean; tip: string }>();
      for (const a of e.add) {
        const k = nodeInfo(tree.value!, cid, a.id)?.kind ?? "normal";
        const tip = `DPS ${a.dpsPct?.toFixed(1) ?? "—"}% · EHP ${a.ehpPct?.toFixed(1) ?? "—"}%`;
        const cur = m.get(a.name);
        if (cur) cur.n++;
        else m.set(a.name, { name: a.name, n: 1, key: k === "notable" || k === "keystone", tip });
      }
      return { level: e.level, nodes: [...m.values()] };
    });
});

/** Kế hoạch theo level: như cửa sổ Cây (levels.json nếu có, không thì ước tính giữa các mốc). */
const lastMile = computed(() => miles.value[miles.value.length - 1] ?? null);
const finalSpec = computed(() => {
  const ts = build.value?.trees ?? [];
  return ts.length ? ts.reduce((a, b) => (b.nodes.length > a.nodes.length ? b : a)) : null;
});
/** Build không có mốc theo level: coi cả cây là một mốc ở level của build, thứ tự đi theo đường nối từ ô bắt đầu. */
const stops = computed(() => {
  const f = finalSpec.value;
  if (miles.value.length) return miles.value.map((m) => ({ level: m.level, nodes: m.nodes }));
  return f?.nodes.length ? [{ level: build.value?.measured?.level ?? 100, nodes: f.nodes }] : [];
});
const classId = computed(() => lastMile.value?.classId ?? finalSpec.value?.classId ?? null);
const plan = computed(() => {
  const last = stops.value[stops.value.length - 1];
  if (!tree.value || !last) return null;
  return buildLevelPlan(
    tree.value, classId.value, stops.value,
    finalSpec.value?.nodes ?? null, Math.max(build.value?.measured?.level ?? 100, last.level), levels.value,
  );
});
const progress = computed(() =>
  tree.value && plan.value && lv.value != null ? passiveProgress(tree.value, plan.value, lv.value, props.allocated) : null,
);
const named = (id: number) => {
  const i = tree.value ? nodeInfo(tree.value, classId.value, id) : null;
  return {
    id, name: i?.name ?? String(id), key: i?.kind === "notable" || i?.kind === "keystone",
    tip: (i?.stats ?? []).map(cleanStat).join("\n"),
  };
};
const next = computed(() => progress.value?.next.map((n) => ({ ...named(n.id), level: n.level })) ?? []);
const extra = computed(() => progress.value?.extra.map(named) ?? []);

async function openTree() {
  const p = plan.value, l = lv.value;
  if (!p || l == null) return;
  const ids = progress.value?.extra ?? [];
  const view: MilestoneView = {
    level: l,
    spec: {
      title: `L${l}`, treeVersion: null, classId: classId.value, ascendClassId: null,
      ascendancyId: lastMile.value?.ascendancyId ?? finalSpec.value?.ascendancyId ?? null, nodes: [...p.nodesAt(l), ...ids],
    },
    added: ids,
  };
  localStorage.setItem(MILESTONE_KEY, JSON.stringify(view));
  await emitTo("tree", MILESTONE_EVENT, view).catch(() => {});
  await api.showWindow("tree").catch(() => {});
}

/** Skill của stage leveling ứng với level hiện tại: skill chính + support, mỗi nhóm 1 dòng. */
const skills = computed(() => {
  const l = lv.value;
  if (l == null || !build.value) return [];
  const st = build.value.stages[stageIdx(l)];
  if (!st) return [];
  return st.gems.filter((g) => g.length).map((g) => ({ main: g[0], sup: g.slice(1) }));
});

/** Gem đang mở chỉ số trong danh sách, theo tên và nhóm. */
const gemOpen = ref<{ i: number; name: string } | null>(null);
const isOpen = (i: number, name: string) => gemOpen.value?.i === i && gemOpen.value.name === name;
const openGem = (i: number, name: string) => { gemOpen.value = isOpen(i, name) ? null : { i, name }; };

const names = (d: ReturnType<typeof diffPassives>) => d.notables.map((c) => c.name);
const chips = computed(() => win.value.flatMap((w) => w.d.notables.map((c) => ({ ...c, lvl: w.m.level }))));

function mileGems(m: Milestone | null): Set<string> {
  const s = new Set<string>();
  for (const g of m?.gems ?? []) { s.add(g.skill); g.supports.forEach((x) => s.add(x)); }
  return s;
}
function stageGems(i: number): Set<string> {
  const st = build.value?.stages[i];
  return new Set([st?.mainSkill, ...(st?.gems.flat() ?? [])].filter((x): x is string => !!x));
}
const stageIdx = (l: number) => build.value?.stages.findIndex((s) => s.levelFrom != null && s.levelTo != null && l >= s.levelFrom && l <= s.levelTo) ?? -1;

/** Gem thêm/bỏ trong khoảng; nguồn "stage" (có level cụ thể) ưu tiên, "mốc" là dự phòng. */
const gems = computed(() => {
  const l = lv.value;
  if (l == null) return null;
  const a = stageIdx(l), b = stageIdx(l + WINDOW);
  if (a >= 0 && b >= 0 && a !== b) {
    const x = stageGems(a), y = stageGems(b);
    return { src: "stage", at: build.value!.stages[b].levelFrom, add: [...y].filter((n) => !x.has(n)), del: [...x].filter((n) => !y.has(n)) };
  }
  const m = inWindow.value[0] ?? null;
  if (!m) return null;
  const x = mileGems(prevOf(m)), y = mileGems(m);
  return { src: "mốc", at: m.level, add: [...y].filter((n) => !x.has(n)), del: [...x].filter((n) => !y.has(n)) };
});
const short = (xs: string[]) => (xs.length > 3 ? `${xs.slice(0, 3).join(", ")} +${xs.length - 3}` : xs.join(", "));
const gemTip = computed(() => [
  gems.value?.add.length ? `Thêm: ${gems.value.add.join(", ")}` : "",
  gems.value?.del.length ? `Bỏ: ${gems.value.del.join(", ")}` : "",
  gems.value ? `Nguồn: ${gems.value.src} L${gems.value.at}` : "",
].filter(Boolean).join("\n"));
</script>

<template>
  <div v-if="!compact" class="sp">
    <div v-if="lv == null" class="dim">Chưa biết level nhân vật. Bật Tự theo dõi hoặc đọc Client.txt.</div>
    <template v-else>
      <section v-if="progress">
        <div class="sp-hd">
          <h3>Passive: cộng tiếp</h3>
          <span class="dim">{{ progress.fromLog ? "theo log" : "Log chưa đủ, tính theo level" }}</span>
        </div>
        <ol v-if="next.length" class="nx">
          <li v-for="n in next" :key="n.id" :class="{ key: n.key }" :title="n.tip">
            <span class="nx-l">L{{ n.level }}</span><span>{{ n.name }}</span>
          </li>
        </ol>
        <div v-else class="dim">Đã cộng hết kế hoạch.</div>
        <div v-if="!plan?.real && next.length" class="dim">{{ miles.length ? "Thứ tự giữa các mốc là ước tính." : "Thứ tự ước tính, đi theo đường nối trên cây của build." }}</div>
        <div v-if="extra.length" class="off">
          <span :title="extra.map((e) => e.name).join(', ')">Lệch kế hoạch: {{ extra.slice(0, 3).map((e) => e.name).join(", ") }}</span>
          <button type="button" @click="openTree">Xem trên cây</button>
        </div>
      </section>
      <div v-else-if="stops.length" class="dim">{{ treeErr ? "Thiếu dữ liệu cây passive (public/tree)." : "Đang tải cây passive…" }}</div>
      <div v-else class="dim">Build này không có cây passive.</div>
      <section v-if="skills.length || gems?.add.length || gems?.del.length">
        <h3>Gem</h3>
        <div v-for="(s, i) in skills" :key="i" class="sg-row">
          <button type="button" class="gb ms-skrow" :aria-expanded="isOpen(i, s.main)" @click="openGem(i, s.main)">
            <GemIcon v-if="gemInfo(s.main)" :name="s.main" :size="18" />
            <span class="ms-sk gem-name">{{ s.main }}</span>
          </button>
          <div v-if="s.sup.length" class="sup">
            <button v-for="x in s.sup" :key="x" type="button" class="gb ms-g gem-name" :aria-expanded="isOpen(i, x)" @click="openGem(i, x)"><GemIcon v-if="gemInfo(x)" :name="x" :size="14" />{{ x }}</button>
          </div>
          <GemDetail v-if="gemOpen?.i === i && [s.main, ...s.sup].includes(gemOpen.name)" :name="gemOpen.name" :char-level="lv" @close="gemOpen = null" />
        </div>
        <div v-if="gems && (gems.add.length || gems.del.length)" class="ms-gems" :title="gemTip">
          Đổi ở L{{ gems.at }}:
          <span v-if="gems.add.length" class="add">+ {{ short(gems.add) }}</span>
          <span v-if="gems.add.length && gems.del.length">, </span>
          <span v-if="gems.del.length" class="del">− {{ short(gems.del) }}</span>
        </div>
      </section>
    </template>
  </div>
  <div v-if="compact && lv != null && (rows.length || skills.length || win.length || far || gems?.add.length || gems?.del.length)" class="ms">
   <div class="ms-col">
    <template v-if="rows.length">
      <div class="ms-title" title="Thứ tự do pob2 tính"><Term en="Passive" /></div>
      <div v-for="r in rows" :key="r.level" class="ms-row" :class="{ now: r.level === lv }">
        <span class="ms-l">{{ r.level }}</span>
        <span class="ms-nodes">
          <span v-for="(n, i) in r.nodes" :key="n.name" :class="{ key: n.key }" :title="n.tip">{{ n.name }}<template v-if="n.n > 1"> ×{{ n.n }}</template><template v-if="i < r.nodes.length - 1">, </template></span>
        </span>
      </div>
    </template>
    <template v-else-if="win.length">
      <div class="ms-head">
        <span class="ms-lv">Lv {{ lv }}–{{ lv + WINDOW }}</span>
        <span v-if="win.some((w) => w.d.count)" class="ms-n">+{{ win.reduce((s, w) => s + w.d.count, 0) }} <Term en="Passive" /></span>
        <span v-if="win.some((w) => w.d.asc)" class="ms-n">+{{ win.reduce((s, w) => s + w.d.asc, 0) }} <Term en="Ascendancy" /></span>
      </div>
      <div v-if="chips.length" class="ms-chips">
        <span v-for="c in chips.slice(0, MAX_CHIPS)" :key="c.name" class="chip" :class="{ key: c.key }">{{ c.name }}</span>
        <span v-if="chips.length > MAX_CHIPS" class="dim small">+{{ chips.length - MAX_CHIPS }}</span>
      </div>
    </template>
    <div v-else-if="far && far.d.count" class="ms-far dim" :title="names(far.d).join(', ')">
      L{{ far.m.level }}: +{{ far.d.count }} <Term en="Passive" /><template v-if="far.d.notables.length"> · {{ far.d.notables[0].name }}</template>
    </div>
   </div>
   <div class="ms-col">
    <template v-if="skills.length">
      <div class="ms-title"><Term en="Skill" /></div>
      <div v-for="(s, i) in skills" :key="i" class="ms-sg">
        <div class="ms-skrow">
          <GemIcon v-if="gemInfo(s.main)" :name="s.main" :size="18" />
          <span class="ms-sk gem-name">{{ s.main }}</span>
        </div>
        <div v-if="s.sup.length" class="ms-sup">
          <span v-for="x in s.sup" :key="x" class="ms-g gem-name"><GemIcon v-if="gemInfo(x)" :name="x" :size="14" />{{ x }}</span>
        </div>
      </div>
    </template>
    <div v-if="gems && (gems.add.length || gems.del.length)" class="ms-gems" :title="gemTip">
      <Term en="Gem" />:
      <span v-if="gems.add.length" class="add">+ {{ short(gems.add) }}</span>
      <span v-if="gems.add.length && gems.del.length">, </span>
      <span v-if="gems.del.length" class="del">− {{ short(gems.del) }}</span>
    </div>
   </div>
  </div>
</template>

<style scoped>
/* 2 cột dọc cạnh nhau: Passive | Skill */
.ms { margin: 8px 0; display: grid; grid-template-columns: 1fr 1fr; gap: 6px; font-size: var(--fs-m); }
.ms-col { min-width: 0; padding: 8px 10px; background: #1c1b19; border: 1px solid var(--border-soft); border-radius: 10px; }
.ms-col:empty { display: none; }
.ms-head { display: flex; align-items: baseline; gap: 8px; }
.ms-lv { color: var(--text); font-weight: 600; }
.ms-n { color: var(--dim); }
.ms-far { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.ms-chips { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; margin-top: 6px; }
.chip { padding: 1px 7px; border: 1px solid var(--border-soft); border-radius: 999px; color: var(--text); font-size: var(--fs-s); }
.chip.key { color: var(--k-ascendancy); border-color: var(--k-ascendancy); }
.ms-gems { margin-top: 6px; color: var(--dim); }
.ms-title { color: var(--dim); font-size: var(--fs-s); margin: 6px 0 2px; }
.ms-title:first-child { margin-top: 0; }
.ms-row { display: flex; gap: 8px; line-height: 1.45; }
.ms-row.now .ms-l { color: var(--ok); }
.ms-l { flex: none; width: 20px; text-align: right; color: var(--dim); font-variant-numeric: tabular-nums; }
.ms-nodes { color: var(--text); }
.ms-nodes .key { color: var(--k-ascendancy); }
.ms-sk { flex: none; color: var(--text); font-weight: 600; }
.ms-sg { margin: 3px 0; }
.ms-skrow { display: flex; align-items: center; gap: 6px; }
.ms-sup { display: flex; flex-direction: column; gap: 1px; margin: 1px 0 0 22px; color: var(--dim); font-size: var(--fs-s); }
.ms-g { display: inline-flex; align-items: center; gap: 3px; }
.add { color: var(--ok); }
.del { color: var(--warn); }
.small { font-size: var(--fs-s); }
.sp { display: flex; flex-direction: column; gap: var(--s3); font-size: var(--fs-m); }
.sp section + section { border-top: 1px solid var(--border-faint); padding-top: var(--s2); }
.sp h3 { margin: 0; color: var(--text); }
.sp-hd { display: flex; align-items: baseline; justify-content: space-between; flex-wrap: wrap; gap: var(--s2); }
.sp-hd .dim { font-size: var(--fs-s); }
.nx { list-style: none; margin: var(--s1) 0; padding: 0; }
.nx li { display: flex; gap: var(--s2); padding: 2px 0; }
.nx li:first-child { font-size: var(--fs-l); font-weight: 600; }
.nx li.key { color: var(--k-ascendancy); }
.nx-l { flex: none; width: 34px; color: var(--dim); font-variant-numeric: tabular-nums; }
.off { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: var(--s2); margin-top: var(--s1); }
.off button { min-height: 28px; }
.gb { min-height: 28px; padding: 0; border: 0; background: none; color: inherit; font: inherit; text-align: left; cursor: pointer; }
.gb:hover, .gb[aria-expanded="true"] { color: var(--text); text-decoration: underline dotted; text-underline-offset: 3px; }
.sg-row { margin: var(--s1) 0; }
.sup { display: flex; flex-wrap: wrap; gap: 2px 10px; margin-left: 24px; color: var(--dim); font-size: var(--fs-s); }
</style>
