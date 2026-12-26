<script setup lang="ts">
// "Nên nâng ô nào trước": pob2 thử từng ô trên máy, thay bằng món của build và bằng một món Rare khá. Không gọi chợ.
import { computed, onUnmounted, ref, watch } from "vue";
import { api, fmtNum, type BuildView, type Room, type SlotGain } from "../../api";
import { sameItem, slotLabel } from "../../character";
import { character } from "../../characterStore";
import { gate } from "../../gate";
import { gearArt } from "../../itemArt";
import { deltaClass } from "../../price";
import { rarityColor } from "../../rarity";
import GateAsk from "../ui/GateAsk.vue";
import ItemIcon from "../ui/ItemIcon.vue";

const props = defineProps<{ build: BuildView }>();
const emit = defineEmits<{ (e: "pick", slot: string): void }>();

/** Thứ tự như bảng trang bị: vũ khí theo từng set, rồi giáp, rồi trang sức. */
const ORDER = ["Weapon 1", "Weapon 2", "Weapon 1 Swap", "Weapon 2 Swap", "Weapon 1 Set 3", "Weapon 2 Set 3", "Helmet", "Body Armour", "Gloves", "Boots", "Belt", "Amulet", "Ring 1", "Ring 2", "Ring 3"];
const rank = (s: string) => { const i = ORDER.indexOf(s); return i < 0 ? ORDER.length : i; };
const SMALL = /^(Charm|Flask|Jewel)/;
const worn = computed(() => character.value?.gear ?? null);
const cells = computed(() => {
  const now = new Map((worn.value ?? props.build.gear).map((g) => [g.slot, g]));
  const goal = new Map(worn.value ? props.build.gear.map((g) => [g.slot, g]) : []);
  // Mới biết vài món đang mặc thì chỉ xét các ô đó.
  const names = character.value?.worn ? [...now.keys()] : [...new Set([...now.keys(), ...goal.keys()])];
  return names.filter((s) => !SMALL.test(s)).sort((a, b) => rank(a) - rank(b)).map((slot) => {
    const a = now.get(slot) ?? null, b = goal.get(slot) ?? null;
    return { slot, now: a, goal: b, same: sameItem(a, b) };
  });
});
const hasGoal = computed(() => !!worn.value && props.build.gear.length > 0);

const gains = ref<Record<string, SlotGain>>({});
const rooms = ref<Record<string, Room>>({});
const errs = ref<Record<string, string>>({});
const err = ref<string | null>(null);
const at = ref<{ slot: string; n: number; total: number } | null>(null);
/** Đã thử hết mọi ô: không còn gì để đo tiếp. */
const full = ref(false);
let gen = 0;
/** Đổi đồ hoặc đổi build: bỏ lượt đang đo, lấy số đã lưu của đúng cặp mới. */
watch(() => [worn.value, props.build], async () => {
  const my = ++gen;
  at.value = err.value = null;
  errs.value = {};
  rooms.value = {};
  full.value = false;
  const g = await api.slotGains().catch(() => ({}));
  if (my === gen) gains.value = g;
}, { immediate: true });
onUnmounted(() => gen++);

/** Gặp hiệu ứng pob2 chưa mô phỏng thì dừng để hỏi; đồng ý xong bấm chạy tiếp là làm nốt phần còn lại. */
async function run() {
  const my = ++gen;
  err.value = null;
  errs.value = {};
  const swaps = hasGoal.value ? cells.value.filter((c) => c.goal && !c.same && !gains.value[c.slot]).map((c) => c.slot) : [];
  at.value = { slot: "", n: 0, total: swaps.length + cells.value.length };
  try {
    const open = (await api.upgradeSlots()).filter((s) => !SMALL.test(s) && !rooms.value[s]);
    if (my !== gen) return;
    const jobs = [
      ...swaps.map((slot) => ({ slot, go: async () => { const g = await api.slotGain(slot); return () => { gains.value = { ...gains.value, [slot]: g }; }; } })),
      ...open.map((slot) => ({ slot, go: async () => { const r = await api.upgradeRoom(slot); return () => { rooms.value = { ...rooms.value, [slot]: r }; }; } })),
    ];
    for (const [n, j] of jobs.entries()) {
      at.value = { slot: j.slot, n: n + 1, total: jobs.length };
      try {
        const put = await j.go();
        if (my !== gen) return;
        put();
      } catch (e) {
        if (my !== gen) return;
        if (gate.value?.message === String(e)) throw e;
        errs.value = { ...errs.value, [j.slot]: String(e) };
      }
    }
    full.value = true;
  } catch (e) {
    if (my === gen) err.value = String(e);
  }
  if (my === gen) at.value = null;
}
function stop() {
  gen++;
  at.value = null;
}

const sum = (x?: { dps: number; ehp: number }) => (x ? x.dps + x.ehp : null);
const have = computed(() => new Set(cells.value.filter((c) => c.same).map((c) => c.slot)));
const score = (s: string) => { const l = [have.value.has(s) ? null : sum(gains.value[s]), sum(rooms.value[s])].filter((x) => x != null); return l.length ? Math.max(...l) : null; };
const measured = computed(() => cells.value.some((c) => score(c.slot) != null));
/** Đang đo thì giữ thứ tự, để bảng không nhảy dưới chuột. */
const rows = computed(() => (at.value || !measured.value ? cells.value : [...cells.value].sort((a, b) => (score(b.slot) ?? -1e9) - (score(a.slot) ?? -1e9))));
const best = computed(() => (at.value || !measured.value ? null : (score(rows.value[0].slot) ?? 0) > 0.1 ? rows.value[0].slot : null));
const pct = (v: number) => (Math.abs(v) < 0.05 ? "0%" : `${v > 0 ? "+" : "−"}${fmtNum(Math.abs(v), Math.abs(v) < 10 ? 1 : 0)}%`);
</script>

<template>
  <section class="pane sr">
    <div class="hd">
      <template v-if="at">
        <span class="spin" /><span role="status">Đang thử {{ slotLabel(at.slot) || "nạp build" }} ({{ at.n }}/{{ at.total }})</span>
        <button type="button" @click="stop">Dừng</button>
      </template>
      <template v-else-if="measured">
        <h2>{{ best ? `Nên nâng ${slotLabel(best)} trước` : "Không ô nào nâng được rõ rệt" }}</h2>
        <button v-if="!full" type="button" @click="run">Đo tiếp</button>
      </template>
      <button v-else type="button" :class="{ primary: !err }" title="pob2 thử từng ô trên máy, không gọi chợ. Khoảng 10 giây mỗi ô." @click="run">Nên nâng ô nào trước?</button>
    </div>
    <GateAsk :err="err" @ok="run"><div v-if="err" class="error" role="alert">{{ err }}</div></GateAsk>
    <table class="dt">
      <thead>
        <tr><th rowspan="2" colspan="3">Đang mặc</th><th v-if="hasGoal" colspan="2" class="g" title="Thay riêng món này bằng món cùng ô của build. Không cộng các ô lại được.">Thay món của build</th><th colspan="2" class="g" title="Thay bằng một món Rare mẫu: cùng base, 6 mod hợp build nhất, kém tier tốt nhất 2 bậc, giữ nguyên rune. Chưa xét giá.">Thay món Rare khá</th><th rowspan="2" /></tr>
        <tr><template v-if="hasGoal"><th class="n">DPS</th><th class="n">EHP</th></template><th class="n">DPS</th><th class="n">EHP</th></tr>
      </thead>
      <tbody>
        <tr v-for="r in rows" :key="r.slot" :class="{ on: r.slot === best }">
          <td class="pic"><ItemIcon v-if="r.now" :path="gearArt(r.now)" :size="24" /></td>
          <td class="sl">{{ slotLabel(r.slot) }}</td>
          <td class="nm"><b v-if="r.now" :style="{ color: rarityColor(r.now.rarity) ?? undefined }">{{ r.now.name }}</b><span v-else class="dim">đang trống</span></td>
          <template v-if="hasGoal">
            <td v-if="r.same" colspan="2" class="n dim">đã có</td>
            <td v-else-if="!r.goal" colspan="2" class="n dim">không dùng</td>
            <template v-else-if="gains[r.slot]"><td class="n" :class="deltaClass(gains[r.slot].dps)" :title="r.goal.name">{{ pct(gains[r.slot].dps) }}</td><td class="n" :class="deltaClass(gains[r.slot].ehp)" :title="r.goal.name">{{ pct(gains[r.slot].ehp) }}</td></template>
            <td v-else colspan="2" class="n dim" :title="errs[r.slot]">{{ errs[r.slot] ? "không đo được" : "—" }}</td>
          </template>
          <template v-if="rooms[r.slot]"><td class="n" :class="deltaClass(rooms[r.slot].dps)" :title="rooms[r.slot].mods.join('\n')">{{ pct(rooms[r.slot].dps) }}</td><td class="n" :class="deltaClass(rooms[r.slot].ehp)" :title="rooms[r.slot].mods.join('\n')">{{ pct(rooms[r.slot].ehp) }}</td></template>
          <td v-else colspan="2" class="n dim" :title="errs[r.slot]">{{ errs[r.slot] ? "không đo được" : "—" }}</td>
          <td class="n"><button type="button" :class="{ primary: r.slot === best }" @click="emit('pick', r.slot)">Tìm món</button></td>
        </tr>
      </tbody>
    </table>
    <div v-if="measured" class="dim">Mỗi ô đo riêng, không cộng lại được. Với Unique, hiệu ứng pob2 chưa mô phỏng không có trong số này.</div>
  </section>
</template>

<style scoped>
.sr { display: flex; flex-direction: column; gap: var(--s2); }
.hd { display: flex; align-items: center; gap: var(--s3); min-height: 32px; }
.dt td { white-space: nowrap; }
.pic { width: 24px; }
.dt td.sl { padding-left: var(--s2); }
.dt td.nm { width: 100%; padding-left: var(--s2); white-space: normal; line-height: 1.3; }
.g { text-align: right; }
.dt .n { min-width: 56px; }
.dt .primary { min-height: var(--ctl); padding: 0 var(--s2); }
.on td { background: var(--raise); }
@container (max-width: 700px) { .pic { width: 0; } .pic > * { display: none; } .dt .n { min-width: 44px; padding-left: var(--s2); } .dt td.sl { padding-left: 0; white-space: normal; } }
</style>
