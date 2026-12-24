<script setup lang="ts">
// Thẻ kết luận của món (luật cứng ở advisor.rs, số do pob2 và chợ/poe.ninja tính), tác động lên build, "Build khác dùng được".
import { computed, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  api, fmtNum, isCurrency,
  type Advice, type AdviceInput, type CheckResult, type DeltaRow, type FitResult, type GearStatus, type ParsedItem, type SlotResult, type UniqueInfo, type WearSlot,
} from "../../api";
import { deltaClass, gearText, verdictOf } from "../../price";
import { statTerm } from "../../terms";
import Term from "../ui/Term.vue";
import Hint from "../ui/Hint.vue";
import GateAsk from "../ui/GateAsk.vue";
import Pill from "../ui/Pill.vue";
import Icon from "../icons/Icon.vue";

const props = defineProps<{
  text: string;
  item: ParsedItem;
  /** Tăng khi có món mới hoặc đổi build. */
  seq: number;
  /** Kết quả chợ đúng với bộ lọc đang chọn, hoặc giá poe.ninja của unique. */
  price: AdviceInput["price"];
  stackEx: number | null;
  /** Đang có thẻ Phôi craft: nó đã trả lời "bỏ hay giữ", đừng nói "Bán NPC" bên dưới. */
  craft?: boolean;
}>();
const emit = defineEmits<{ (e: "unique", u: UniqueInfo | null): void }>();

const currency = computed(() => isCurrency(props.item));
const pct = (before: number, after: number) => (before ? ((after - before) / Math.abs(before)) * 100 : 0);
const sgn = (v: number) => (v >= 0.05 ? "+" : "") + fmtNum(Math.abs(v) < 0.05 ? 0 : v, 1);
const verdict = (s: SlotResult) => verdictOf(pct(s.dpsBefore, s.dpsAfter), pct(s.ehpBefore, s.ehpAfter));
const ROWS = [
  { en: "DPS", b: "dpsBefore", a: "dpsAfter" },
  { en: "EHP", b: "ehpBefore", a: "ehpAfter" },
  { en: "Life", b: "lifeBefore", a: "lifeAfter" },
] as const;

const checking = ref(false);
const checkError = ref<string | null>(null);
const result = ref<CheckResult | null>(null);
const open = ref(false);
/** Đồ đang so; null = build mẫu. */
const gear = ref<GearStatus | null>(null);
let checkSeq = 0;

const fit = ref<FitResult | null>(null);
const fitBusy = ref(false);
const fitErr = ref<string | null>(null);
let fitSeq = 0;
const canFit = computed(() => {
  const it = props.item;
  return !!result.value?.results.length && (it.rarity === "Unique" || it.rarity === "Rare");
});

async function runCheck() {
  const my = ++checkSeq;
  result.value = null;
  checkError.value = null;
  checking.value = !!props.text && !currency.value;
  if (!checking.value) return;
  api.pobCurrentStatus().then((g) => { if (my === checkSeq) gear.value = g; }).catch(() => {});
  try {
    const r = await api.checkItem(props.text);
    if (my === checkSeq) result.value = r;
  } catch (e) {
    if (my === checkSeq) checkError.value = String(e);
  } finally {
    if (my === checkSeq) checking.value = false;
  }
}
async function runFit() {
  if (!props.text || fitBusy.value) return;
  const my = ++fitSeq;
  fit.value = null;
  fitErr.value = null;
  fitBusy.value = true;
  try {
    const r = await api.buildsThatUse(props.text);
    if (my === fitSeq) fit.value = r;
  } catch (e) {
    if (my === fitSeq) fitErr.value = String(e);
  } finally {
    if (my === fitSeq) fitBusy.value = false;
  }
}
watch(() => props.seq, () => {
  fitSeq++;
  fit.value = null;
  fitErr.value = null;
  fitBusy.value = false;
  void runCheck();
}, { immediate: true });

/** Slot đáng xem nhất: tổng ΔDPS%+ΔEHP% cao nhất. */
const best = computed<SlotResult | null>(() => {
  const sc = (s: SlotResult) => pct(s.dpsBefore, s.dpsAfter) + pct(s.ehpBefore, s.ehpAfter);
  return [...(result.value?.results ?? [])].sort((a, b) => sc(b) - sc(a))[0] ?? null;
});
function top(rows: DeltaRow[], dir: 1 | -1): DeltaRow[] {
  return rows.filter((r) => r.delta * dir > 0).sort((a, b) => Math.abs(b.deltaPct) - Math.abs(a.deltaPct)).slice(0, 6);
}

const OLD_DAYS = 3;
const gearOld = computed(() => gear.value != null && !gear.value.worn && Date.now() / 1000 - gear.value.at > OLD_DAYS * 86400);

// ---- "Tôi đang mặc món này": thay đúng một ô trong đồ đang so ----
const wearable = computed(() => !props.item.unidentified && !!result.value?.results.length);
const wearing = ref(false);
const wearErr = ref<string | null>(null);
/** Có nhiều ô hợp: đang chờ người chơi chọn. */
const choices = ref<WearSlot[] | null>(null);
const wornAt = ref<string | null>(null);
async function wear(slot?: string) {
  if (wearing.value) return;
  wearing.value = true;
  wearErr.value = null;
  try {
    if (!slot) {
      const list = await api.wearSlots(props.text);
      if (list.length > 1) { choices.value = list; return; }
      slot = list[0]?.slot;
      if (!slot) { wearErr.value = "Chưa hỗ trợ ô của món này."; return; }
    }
    await api.wearItem(props.text, slot);
    choices.value = null;
    wornAt.value = slot;
  } catch (e) {
    wearErr.value = String(e);
  } finally {
    wearing.value = false;
  }
}
async function undoWear() {
  wearErr.value = null;
  try {
    await api.wearUndo();
    wornAt.value = null;
  } catch (e) {
    wearErr.value = String(e);
  }
}

// ---- Kết luận ----
const advice = ref<Advice | null>(null);
let adviceSeq = 0;
const adviceInput = computed<AdviceInput | null>(() => {
  const it = props.item;
  const cur = currency.value;
  if (!cur && checking.value) return null; // chờ pob2 xong rồi mới kết luận
  const b = best.value;
  return {
    rarity: it.rarity ?? null,
    itemClass: it.itemClass ?? "",
    currency: cur,
    corrupted: !!it.corrupted,
    reqLevel: it.reqLevel ?? null,
    impact: b ? { slot: b.slot, dpsPct: pct(b.dpsBefore, b.dpsAfter), ehpPct: pct(b.ehpBefore, b.ehpAfter) } : null,
    price: props.price,
    stackValueEx: cur ? props.stackEx : null,
    name: it.name ?? null,
    explicits: it.rarity === "Unique" ? it.explicits : [],
  };
});
/** Tỉ giá mới: giá quy đổi có thể khác nên kết luận lại. */
const rates = ref(0);
let off: UnlistenFn | null = null;
let dead = false;
void listen("rates-changed", () => rates.value++).then((u) => (dead ? u() : (off = u)));
onUnmounted(() => {
  dead = true;
  off?.();
});
watch(() => JSON.stringify([adviceInput.value, rates.value]), async () => {
  const my = ++adviceSeq;
  const inp = adviceInput.value;
  if (!inp) { advice.value = null; return; }
  try {
    const a = await api.adviseItem(inp);
    if (my === adviceSeq) advice.value = a;
  } catch {
    if (my === adviceSeq) advice.value = null;
  }
}, { immediate: true });
watch(advice, (a) => emit("unique", a?.unique ?? null));

const TONE: Record<Advice["tone"], string> = {
  ok: "var(--ok)", warn: "var(--warn)", amber: "var(--amber)", dim: "var(--dim)", gold: "var(--gold)",
};
const shown = computed(() => {
  const a = advice.value;
  if (!a || (props.craft && ["vendor", "need_price"].includes(a.verdict))) return null;
  // "Cần giá" mà không có gì để nói thêm (vd Waystone): nút Tìm giá ngay dưới đã đủ.
  return a.verdict === "need_price" && !best.value && !a.reasons.length ? null : a;
});
const color = computed(() => (shown.value ? TONE[shown.value.tone] : "var(--border)"));
/** Món thua món đang mặc: chỉ đường tìm món tốt hơn cho đúng ô đó. */
const upgradeSlot = computed(() => (best.value && advice.value && !["wear", "wear_later", "consider"].includes(advice.value.verdict) ? best.value.slot : null));
</script>

<template>
  <div class="bi">
    <section v-if="shown || checking || checkError || best" class="res" :style="{ borderLeftColor: color }">
      <div v-if="checking" class="dim">Đang so với build… <Hint text="Tính bằng pob2, mất 2–30 giây." /></div>
      <template v-if="shown">
        <div class="head">
          <b class="lbl" :style="{ color }">{{ shown.label }}</b>
          <Hint text="Kết luận theo luật cố định: DPS và EHP từ pob2, giá từ chợ GGG hoặc poe.ninja. Ngưỡng chỉnh ở Build → Chọn build." />
        </div>
        <ul v-if="shown.reasons.length"><li v-for="r in shown.reasons" :key="r">{{ r }}</li></ul>
      </template>
      <GateAsk :err="checkError" @ok="runCheck"><div v-if="checkError" class="errbox">{{ checkError }}</div></GateAsk>
      <template v-if="best">
        <button type="button" class="line" :aria-expanded="open" title="Xem mọi chỉ số thay đổi" @click="open = !open">
          <Icon :name="open ? 'chevron-down' : 'chevron-right'" :size="13" />
          <b>{{ best.slot }}</b>
          <span v-for="r in ROWS" :key="r.en" :class="deltaClass(pct(best[r.b], best[r.a]))">{{ r.en }} {{ sgn(pct(best[r.b], best[r.a])) }}%</span>
        </button>
        <div class="vs" :class="{ old: gearOld }">
          <span>{{ gearText(gear) }}</span>
          <button v-if="!gear || gear.worn || gearOld" type="button" @click="api.showMainTab('build:library')">{{ gearOld ? "Nạp lại" : "Nạp cả nhân vật" }}</button>
        </div>
      </template>

      <template v-if="result && open">
        <div v-for="s in result.results" :key="s.slot" class="slot">
          <div class="sh"><b>{{ s.slot }}</b><Pill :color="verdict(s).color">{{ verdict(s).label }}</Pill></div>
          <table>
            <tr v-for="r in ROWS" :key="r.en">
              <td class="dim"><Term :en="r.en" /></td>
              <td>{{ fmtNum(s[r.b]) }} → {{ fmtNum(s[r.a]) }}</td>
              <td :class="deltaClass(pct(s[r.b], s[r.a]))">{{ sgn(pct(s[r.b], s[r.a])) }}%</td>
            </tr>
          </table>
          <div class="lists">
            <div v-for="d in ([1, -1] as const)" :key="d">
              <div class="lh" :class="d > 0 ? 'up' : 'down'">{{ d > 0 ? "Tăng" : "Giảm" }}</div>
              <div v-for="r in top(s.deltas, d)" :key="r.key" class="dr">
                <span><Term :en="statTerm(r.key).en" :vi="statTerm(r.key).vi" /></span>
                <span :class="deltaClass(r.deltaPct)">{{ d > 0 ? "+" : "" }}{{ fmtNum(r.delta, 1) }} ({{ sgn(r.deltaPct) }}%)</span>
              </div>
              <div v-if="!top(s.deltas, d).length" class="dim">—</div>
            </div>
          </div>
          <div v-for="(w, i) in s.warnings" :key="i" class="warnbox"><Icon name="warning" :size="13" /> {{ w }}</div>
        </div>
      </template>

      <div v-if="wornAt" class="acts" role="status">
        <span class="up">Đã đổi {{ wornAt }} thành món này.</span>
        <button type="button" @click="undoWear">Hoàn tác</button>
      </div>
      <div v-else-if="choices" class="acts pick">
        <span>Đang mặc ở ô nào?</span>
        <button v-for="s in choices" :key="s.slot" type="button" :disabled="wearing" @click="wear(s.slot)"><b>{{ s.slot }}</b> <span class="dim">{{ s.item ? `thay ${s.item}` : "đang trống" }}</span></button>
        <button type="button" :disabled="wearing" @click="choices = null">Huỷ</button>
      </div>
      <div v-if="wearing" class="dim">Đang thay món trong build…</div>
      <div v-if="wearErr" class="errbox">{{ wearErr }}</div>
      <div v-if="upgradeSlot || canFit || wearable" class="acts">
        <button v-if="wearable && !wornAt && !choices" type="button" :disabled="wearing" title="Thay đúng ô này trong đồ đang so. Kiểm giá, Nâng cấp, Waystone sẽ tính theo món mới. Không chạm vào game." @click="wear()">Tôi đang mặc món này</button>
        <button v-if="upgradeSlot" type="button" title="Mở Build → Nâng cấp cho ô này. Chưa gọi chợ cho tới khi bạn bấm Tìm." @click="api.showMainTab(`build:upgrade:${upgradeSlot}`)">Tìm {{ upgradeSlot }} tốt hơn</button>
        <button v-if="canFit" type="button" :disabled="fitBusy" title="So món này với các build đã lưu (tối đa 4, mỗi build 1 lần pob2)" @click="runFit">{{ fitBusy ? "Đang tính…" : "Build khác dùng được" }}</button>
      </div>
      <div v-if="fitErr" class="down">{{ fitErr }}</div>
      <div v-else-if="fit && !fit.builds.length" class="dim">Chưa lưu build nào khác để so.</div>
      <div v-for="b in fit?.builds ?? []" :key="b.dir" class="fit-row" :class="{ off: b.error }" :title="b.error ?? ''">
        <span class="fit-name">{{ b.name }}<template v-if="b.ascendancy"> · {{ b.ascendancy }}</template></span>
        <template v-if="!b.error">
          <span :class="deltaClass(b.dpsPct)">DPS {{ sgn(b.dpsPct) }}%</span>
          <span :class="deltaClass(b.ehpPct)">EHP {{ sgn(b.ehpPct) }}%</span>
          <span class="dim">{{ b.bestSlot }}</span>
        </template>
        <span v-else class="dim">lỗi</span>
      </div>
    </section>
  </div>
</template>

<style scoped>
.res { border: 1px solid var(--border-soft); border-left-width: 3px; border-radius: var(--radius); padding: var(--s2) var(--s3); margin: 0 0 var(--s2); background: var(--bg-raise); }
.head { display: flex; align-items: center; gap: var(--s2); }
.lbl { font-size: var(--fs-xl); }
ul { margin: var(--s1) 0; padding-left: 18px; }
.line { display: flex; flex-wrap: wrap; align-items: center; gap: 0 var(--s3); width: 100%; min-height: var(--ctl); padding: 0; text-align: left; background: transparent; border-color: transparent; }
.vs { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); font-size: var(--fs-s); color: var(--dim); }
.vs.old { color: var(--amber); }
.slot { border-top: 1px solid var(--border-faint); padding: var(--s1) 0 var(--s2); }
.sh { display: flex; justify-content: space-between; align-items: center; }
.lists { display: grid; grid-template-columns: 1fr 1fr; gap: var(--s3); margin-top: var(--s1); }
.lh { font-size: var(--fs-s); font-weight: 600; }
.dr { display: flex; justify-content: space-between; gap: var(--s2); }
.acts { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); margin-top: var(--s2); }
.fit-row { display: flex; gap: var(--s3); align-items: baseline; flex-wrap: wrap; padding: 1px 0; }
.fit-row.off { opacity: 0.5; }
.fit-name { flex: 1; min-width: 120px; }
</style>
