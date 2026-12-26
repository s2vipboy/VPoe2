<script setup lang="ts">
// Thử craft hàng nghìn lần (spec 36 §7): chạy lần lượt từng cách qua pob2, xếp theo chi phí cho một món đạt.
import { computed, ref, watch } from "vue";
import { api, fmtNum, type CraftMethod, type CraftTry, type FreeSpec } from "../../api";
import { pct, weightsNote } from "../../chance";
import { itemArt } from "../../itemArt";
import { currencyIcon } from "../../currencyIcons";
import ItemIcon from "../ui/ItemIcon.vue";

/** `baseEx` là chuỗi rỗng khi ô giá bị xoá trống. */
const props = defineProps<{ spec: FreeSpec; baseEx: number | string; weights: string | null; ready: boolean }>();

/** Cách người dùng tự chọn xem; chưa chọn thì xem cách rẻ nhất. */
const picked = ref<string | null>(null);
const methods = ref<CraftMethod[]>([]);
const results = ref<Record<string, CraftTry>>({});
const errors = ref<Record<string, string>>({});
const err = ref<string | null>(null);
const current = ref<string | null>(null);
const running = ref(false);
const stopping = ref(false);
let seq = 0;

// Đổi base, mod hay giá base thì bỏ kết quả cũ.
watch(
  () => JSON.stringify([props.spec.slotKey, props.spec.base, props.spec.ilvl, props.spec.want, props.baseEx]),
  () => {
    seq++;
    methods.value = [];
    results.value = {};
    errors.value = {};
    err.value = current.value = null;
    running.value = stopping.value = false;
    picked.value = null;
  },
);

const canRun = computed(() => props.ready && props.spec.want.length > 0 && typeof props.baseEx === "number" && props.baseEx >= 0);

async function run() {
  const my = ++seq;
  const spec = props.spec;
  const price = props.baseEx as number;
  results.value = {};
  errors.value = {};
  err.value = null;
  running.value = true;
  stopping.value = false;
  try {
    const list = await api.craftMethods(spec);
    if (my !== seq) return;
    methods.value = list;
    for (const m of list) {
      if (stopping.value) break;
      current.value = m.id;
      try {
        const r = await api.craftTry(spec, m.id, price);
        if (my !== seq) return;
        results.value[m.id] = r;
      } catch (e) {
        if (my !== seq) return;
        errors.value[m.id] = String(e);
      }
    }
  } catch (e) {
    if (my === seq) err.value = String(e);
  }
  if (my !== seq) return;
  running.value = false;
  current.value = null;
}

/** Có số thì rẻ trước, rồi cách đang/chưa chạy, cách lỗi ở cuối. */
const cards = computed(() => {
  const rank = (id: string) => results.value[id]?.costEx ?? (errors.value[id] ? Infinity : Number.MAX_VALUE);
  return [...methods.value].sort((a, b) => (rank(a.id) === rank(b.id) ? 0 : rank(a.id) - rank(b.id)));
});
const cheapest = computed(() => (Object.keys(results.value).length > 1 ? cards.value[0]?.id : null));
/** Số base của cả những cách đã ra kết quả. */
const tried = computed(() => Object.values(results.value).reduce((s, r) => s + r.tried, 0));
const exIcon = computed(() => currencyIcon("Exalted Orb"));
const selected = computed(() => {
  const id = picked.value && results.value[picked.value] ? picked.value : cards.value.find((m) => results.value[m.id])?.id;
  const m = methods.value.find((x) => x.id === id);
  return m ? { m, r: results.value[m.id] } : null;
});
/** Các bước của cách đang chọn; chi phí của một currency chỉ ghép vào lần xuất hiện đầu. */
const rows = computed(() => {
  if (!selected.value) return [];
  const left = new Map(selected.value.r.spend.map((s) => [s.lever, s]));
  const list = selected.value.m.steps.map((s) => {
    const spend = left.get(s.lever);
    left.delete(s.lever);
    return { lever: s.lever, note: s.note, spend };
  });
  return [...list, ...[...left.values()].map((spend) => ({ lever: spend.lever, note: "", spend }))];
});
const num = (n: number) => fmtNum(n, n < 10 ? 1 : 0);
const drops = (r: CraftTry) => [
  { label: "Bỏ khi còn Magic", p: r.dropMagic },
  { label: "Đầy mod mà vẫn thiếu", p: r.dropFull },
];
</script>

<template>
  <section class="chance">
    <div v-if="!methods.length" class="pane focus empty">
      <h3>Thử từng cách trên máy bạn</h3>
      <p class="dim">pob2 craft thử 300 lần mỗi cách rồi so tỉ lệ và chi phí. Mất khoảng 45 giây.</p>
      <div v-if="running" class="wait dim small"><span class="spin" />Đang xem có những cách nào…</div>
      <button v-if="running" type="button" :disabled="stopping" @click="stopping = true">Dừng</button>
      <button v-else type="button" class="primary" :disabled="!canRun" @click="run">Thử mọi cách</button>
      <div v-if="ready && !spec.want.length" class="dim small">Chọn ít nhất một mod phải có.</div>
      <div v-if="spec.flex.length" class="dim small">Phần thử này chỉ tính mod phải có, không tính nhóm N.</div>
      <div v-if="err" class="error">{{ err }}</div>
    </div>

    <template v-else>
      <div class="colh dim small"><span>Cách làm</span><span>được 1 món</span><span>tốn trung bình</span></div>
      <button
        v-for="m in cards" :key="m.id" type="button" class="way" :class="{ on: selected?.m.id === m.id, failed: errors[m.id] }"
        :disabled="!results[m.id]" :aria-pressed="selected?.m.id === m.id" @click="picked = m.id"
      >
        <span class="name">{{ m.label }} <span v-if="cheapest === m.id" class="tag">Rẻ nhất</span></span>
        <template v-if="results[m.id]">
          <span class="onein">1 trên {{ fmtNum(results[m.id].oneIn, 0) }}</span>
          <b class="cost">≈ {{ fmtNum(results[m.id].costEx, 0) }} <ItemIcon v-if="exIcon" :src="exIcon" :size="18" /><template v-else>Ex</template></b>
        </template>
        <span v-else-if="errors[m.id]" class="why small">{{ errors[m.id] }}</span>
        <span v-else class="state dim small">
          <template v-if="current === m.id"><span class="spin" /> Đang thử…</template><template v-else>Chưa chạy</template>
        </span>
      </button>
      <div v-if="spec.flex.length" class="dim small">Phần thử này chỉ tính mod phải có, không tính nhóm N.</div>
      <div v-if="err" class="error">{{ err }}</div>

      <div class="pane focus detail">
        <div class="dhead">
          <h3>{{ selected?.m.label }}</h3>
          <button v-if="running" type="button" :disabled="stopping" @click="stopping = true">Dừng</button>
          <button v-else type="button" :disabled="!canRun" @click="run">Thử lại</button>
        </div>
        <template v-if="selected">
          <div class="sub dim small"><span>Làm lần lượt</span><span>trung bình cho một món đạt</span></div>
          <ol>
            <li v-for="(s, i) in rows" :key="i" class="st">
              <ItemIcon :src="currencyIcon(s.lever)" :size="32" />
              <div class="what"><b class="cur-name">{{ s.lever }}</b><div class="dim small">{{ s.note }}</div></div>
              <div v-if="s.spend" class="spent"><span class="dim small">{{ num(s.spend.clicks) }} lần bấm</span> <b>{{ num(s.spend.costEx) }} Ex</b></div>
            </li>
            <li class="st">
              <ItemIcon :path="itemArt(null, spec.base)" :size="32" />
              <div class="what"><b>Base trắng</b></div>
              <div class="spent"><span class="dim small">{{ fmtNum(selected.r.oneIn, 0) }} cái</span> <b>{{ fmtNum(selected.r.oneIn * Number(baseEx), 0) }} Ex</b></div>
            </li>
          </ol>
          <div class="sub dim small">Hỏng ở đâu</div>
          <div v-for="d in drops(selected.r)" :key="d.label" class="drop small">
            <span>{{ d.label }}</span>
            <span class="track"><span class="fill" :style="{ width: `${d.p * 100}%` }" /></span>
            <span class="num">{{ pct(d.p) }}</span>
          </div>
          <div v-if="selected.r.p50Ex != null && selected.r.p80Ex != null" class="note dim small" title="P50: một nửa số lần craft tốn không quá mức này. P80: tám trên mười lần.">
            Một nửa số lần tốn không quá {{ fmtNum(selected.r.p50Ex, 0) }} Ex, 8 trên 10 lần không quá {{ fmtNum(selected.r.p80Ex, 0) }} Ex.
          </div>
        </template>
        <div v-else-if="running" class="wait dim small"><span class="spin" />Đang thử…</div>
        <template v-if="tried">
          <div class="note dim small">{{ weightsNote(weights) }}</div>
          <div class="dim small">Đã thử {{ fmtNum(tried, 0) }} base trắng</div>
        </template>
      </div>
    </template>
  </section>
</template>

<style scoped>
.chance { display: flex; flex-direction: column; gap: var(--s1); min-width: 0; }
h3 { margin: 0; font-size: var(--fs-h); color: var(--text); }
.small { font-size: var(--fs); }
.empty { display: flex; flex-direction: column; align-items: center; gap: var(--s2); padding: var(--s5) var(--s3); text-align: center; }
.empty p { margin: 0; max-width: 46ch; }
.wait { display: flex; align-items: center; justify-content: center; gap: var(--s2); }
.colh, .way { display: grid; grid-template-columns: minmax(0, 1fr) 96px 96px; gap: 0 var(--s2); align-items: center; }
.colh { padding: 0 11px; }
.colh span + span, .onein, .cost { text-align: right; }
.way { width: 100%; min-height: 38px; text-align: left; font-weight: 400; background: var(--raise); border-color: var(--border-soft); }
.way.on { background: var(--up); border-color: var(--gold); }
.way.failed:disabled { opacity: 1; }
.name { font-weight: 600; min-width: 0; }
.tag { display: inline-block; font-size: var(--fs); color: var(--ok); margin-left: var(--s1); }
.cost { display: inline-flex; align-items: center; justify-content: flex-end; gap: var(--s1); color: var(--gold); }
.state, .why { grid-column: 2 / -1; text-align: right; }
.why { color: var(--warn); }
.detail { display: flex; flex-direction: column; gap: var(--s1); margin-top: var(--s1); }
.dhead, .sub { display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: var(--s2); }
.sub { margin-top: var(--s1); }
ol { margin: 0; padding: 0; list-style: none; }
.st { display: flex; align-items: center; gap: var(--s2); border-top: 1px solid var(--border-soft); padding: var(--s1) 0; }
.what { flex: 1; min-width: 0; }
.spent { flex: none; text-align: right; }
.spent span { margin-right: var(--s1); white-space: nowrap; }
.spent b { white-space: nowrap; }
.drop { display: grid; grid-template-columns: minmax(0, 1fr) minmax(60px, 1fr) 52px; gap: var(--s2); align-items: center; }
.track { height: 6px; background: var(--well); border-radius: var(--rs); overflow: hidden; }
.fill { display: block; height: 100%; background: var(--warn); }
.num { text-align: right; }
.note { margin-top: var(--s1); }
@container (max-width: 780px) {
  .colh, .way { grid-template-columns: minmax(0, 1fr) 80px 80px; }
  .spent span { display: block; margin: 0; }
}
</style>
