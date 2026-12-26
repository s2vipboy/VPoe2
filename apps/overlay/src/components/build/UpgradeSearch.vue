<script setup lang="ts">
// Tìm món nâng cấp cho một ô: pob2 cho biết mod nào đáng, app tìm trên chợ (1 search + 1 fetch mỗi lần bấm) rồi pob2 chấm từng tin.
import { computed, onMounted, onUnmounted, ref } from "vue";
import { api, fmtNum, type UpgradeDraft, type UpgradeResult } from "../../api";
import { charLevel, watchCharLevel } from "../../charLevel";
import { slotLabel } from "../../character";
import { currencyIcon } from "../../currencyIcons";
import { curName, deltaClass, SALE, shortCur, since } from "../../price";
import { nameColor, rarityColor } from "../../rarity";
import BuyButton from "../item/BuyButton.vue";
import { usePrice } from "../item/usePrice";
import GateAsk from "../ui/GateAsk.vue";
import Segmented from "../ui/Segmented.vue";
import StatText from "../ui/StatText.vue";

const props = defineProps<{ slotName: string }>();
const emit = defineEmits<{ (e: "back"): void }>();

const draft = ref<UpgradeDraft | null>(null);
const result = ref<UpgradeResult | null>(null);
const busy = ref<"" | "draft" | "search">("");
const err = ref<string | null>(null);
const budget = ref<number | string>(50);
const instant = ref(false);
const capLevel = ref(true);
const sortBy = ref("score");
const all = ref(false);
/** Chỉ mượn phần gửi dòng chat hỏi mua và trạng thái nút của nó. */
const buy = usePrice();
const now = ref(Date.now());
let timer = 0;
onMounted(() => {
  watchCharLevel();
  timer = window.setInterval(() => (now.value = Date.now()), 60000);
  void makeDraft();
});
onUnmounted(() => window.clearInterval(timer));

async function step<T>(what: "draft" | "search", f: () => Promise<T>, put: (v: T) => void) {
  busy.value = what;
  err.value = null;
  try {
    put(await f());
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = "";
  }
}
const makeDraft = () => step("draft", () => api.upgradeDraft(props.slotName), (d) => { draft.value = d; });
const maxLevel = computed(() => (charLevel.value != null && capLevel.value ? charLevel.value : null));
const money = computed(() => { const v = Number(budget.value); return budget.value !== "" && v > 0 ? v : null; });
const search = () => step("search", () => api.upgradeSearch(draft.value!, money.value, instant.value, maxLevel.value), (r) => { result.value = r; now.value = Date.now(); });
const openMarket = () => step("search", async () => api.openMarket(await api.upgradeTradeLink(draft.value!, money.value, instant.value, maxLevel.value)), () => {});
/** Hỏi lại đúng việc vừa bị chặn. */
const retry = () => (draft.value ? search() : makeDraft());

/** Sáu dòng đang bật đầu tiên = nhóm count khi tìm trong app (GUEST_COUNT_MAX ở upgrade.rs). */
const FIRST = 8;
const used = computed(() => new Set((draft.value?.weights ?? []).filter((w) => w.enabled).slice(0, 6).map((w) => w.id)));
const need = computed(() => Math.min(draft.value?.countMin ?? 1, Math.max(1, used.value.size)));
const shown = computed(() => (all.value ? draft.value?.weights : draft.value?.weights.slice(0, FIRST)) ?? []);
const top = computed(() => Math.max(0.0001, ...(draft.value?.weights.map((w) => Math.abs(w.weight)) ?? [0])));
const r2 = (v: number) => Math.round(v * 100) / 100;
function setNum(e: Event, put: (v: number) => void) {
  const v = parseFloat((e.target as HTMLInputElement).value);
  if (Number.isFinite(v)) put(v);
}

/** Món pob2 không chấm được đứng cuối. */
const rows = computed(() => {
  const key = (x: UpgradeResult["listings"][number]) => (x.valid === false ? null : sortBy.value === "ratio" ? x.ratio : x.scoreDelta) ?? -Infinity;
  return [...(result.value?.listings ?? [])].sort((a, b) => key(b) - key(a) || 0);
});
const pct = (v: number | null) => (v == null ? "—" : Math.abs(v) < 0.05 ? "0%" : `${v > 0 ? "+" : ""}${fmtNum(v, 1)}%`);
const tone = (v: number | null) => (v == null ? "dim" : deltaClass(v));
</script>

<template>
  <section class="pane us">
    <div class="hd">
      <button type="button" @click="emit('back')">‹ Các ô</button>
      <h2>Tìm {{ slotLabel(slotName) }}</h2>
      <span v-if="draft?.equippedItem" class="dim">đang mặc <span :style="{ color: nameColor(draft.equippedItem) }">{{ draft.equippedItem }}</span></span>
    </div>
    <div v-if="busy === 'draft'" class="ln"><span class="spin" /> pob2 đang thử từng mod, khoảng 5 giây…</div>
    <GateAsk :err="err" @ok="retry"><div v-if="err" class="error" role="alert">{{ err }}</div></GateAsk>
    <button v-if="!draft && !busy" type="button" @click="makeDraft">Thử lại</button>

    <template v-if="draft">
      <div class="dim">Mod có lợi nhất đứng trên. Tìm theo các dòng xanh, tối đa 6; bấm một dòng để bỏ hoặc lấy lại.</div>
      <div class="rows">
        <div v-for="w in shown" :key="w.id" class="r" :class="{ on: used.has(w.id), off: !w.enabled }" role="checkbox" tabindex="0" :aria-checked="w.enabled" @click="w.enabled = !w.enabled" @keydown.space.prevent="w.enabled = !w.enabled">
          <span class="t"><StatText :text="w.text" /></span>
          <span class="bar"><i :style="{ width: `${(Math.abs(w.weight) / top) * 100}%` }" /></span>
          <input type="number" step="any" aria-label="Trọng số" title="Trọng số do pob2 tính, sửa được" :value="r2(w.weight)" @click.stop @keydown.stop @change="setNum($event, (v) => (w.weight = v))" />
        </div>
        <div v-if="!draft.weights.length" class="dim">Không có mod nào làm ô này mạnh hơn.</div>
        <button v-if="draft.weights.length > FIRST" type="button" class="lk" @click="all = !all">{{ all ? "Thu gọn" : `Xem đủ ${draft.weights.length} dòng` }}</button>
      </div>
      <div class="opts">
        <label>Có ít nhất <select :value="need" @change="draft.countMin = Number(($event.target as HTMLSelectElement).value)"><option v-for="k in Math.max(1, used.size)" :key="k" :value="k">{{ k }}</option></select> trong {{ used.size }} dòng</label>
        <label title="Quy đổi ra Exalted, tính cả món rao bằng Chaos và Divine. Có ngân sách thì chấm 10 món đắt nhất trong tầm; để trống thì 10 món rẻ nhất.">Ngân sách <input v-model="budget" type="number" min="0" step="any" /> Ex</label>
        <label><input v-model="instant" type="checkbox" /> Chỉ {{ SALE.instant }}</label>
        <label v-if="charLevel != null"><input v-model="capLevel" type="checkbox" /> Mặc được ở lv {{ charLevel }}</label>
      </div>
      <div class="ln">
        <button type="button" class="primary" :disabled="!!busy || !used.size" title="1 lượt tìm trên chợ, rồi pob2 chấm 10 tin" @click="search">{{ busy === "search" ? "Đang tìm…" : result ? "Tìm lại" : "Tìm trên chợ" }}</button>
        <button type="button" :disabled="!!busy" title="Trang chợ của GGG dùng đủ mọi trọng số, cần đăng nhập ở đó" @click="openMarket">Mở trên chợ</button>
        <label class="min" title="Chỉ dùng cho nút Mở trên chợ">Điểm tối thiểu <input type="number" step="any" :value="r2(draft.minWeight)" @change="setNum($event, (v) => (draft!.minWeight = v))" /></label>
      </div>
    </template>
  </section>

  <section v-if="result" class="pane us">
    <div v-if="result.warning" class="warnbox">{{ result.warning }}</div>
    <div v-if="buy.err" class="error" role="alert">{{ buy.err }}</div>
    <div v-if="!result.listings.length" class="dim">Không có tin khớp. Giảm số dòng phải có hoặc tăng ngân sách.</div>
    <template v-else>
      <div class="hd"><h2>{{ rows.length }} món pob2 đã chấm</h2><span class="dim">trên tổng {{ result.total }} tin</span><Segmented v-model="sortBy" class="sort" :items="[{ id: 'score', label: 'Mạnh nhất' }, { id: 'ratio', label: 'Đáng tiền nhất' }]" label="Sắp theo" /></div>
      <table class="dt">
        <thead><tr><th>Giá</th><th>Món</th><th class="n">DPS</th><th class="n">EHP</th><th>Loại</th><th class="n">Đăng</th><th /></tr></thead>
        <tbody>
          <tr v-for="l in rows" :key="l.id" :class="{ off: l.valid === false }" :title="[l.reason, l.lines.map((x) => x.text).join('\n')].filter(Boolean).join('\n\n')">
            <td class="pr"><b>{{ fmtNum(l.amount, 1) }}</b> <img v-if="currencyIcon(curName(l.currency))" :src="currencyIcon(curName(l.currency))!" :alt="shortCur(l.currency)" /><template v-else>{{ shortCur(l.currency) }}</template></td>
            <td class="nm" :style="{ color: rarityColor(l.rarity) ?? undefined }">{{ l.name }}</td>
            <td class="n" :class="tone(l.dpsPct)">{{ pct(l.dpsPct) }}</td>
            <td class="n" :class="tone(l.ehpPct)">{{ pct(l.ehpPct) }}</td>
            <td>{{ l.instant ? SALE.instant : SALE.person }}</td>
            <td class="n dim">{{ since(l.indexed, now) }}</td>
            <td class="n"><BuyButton :l="l" :p="buy" /></td>
          </tr>
        </tbody>
      </table>
    </template>
  </section>
</template>

<style scoped>
.us { display: flex; flex-direction: column; gap: var(--s2); }
.us + .us { margin-top: var(--s3); }
.hd, .ln { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2) var(--s3); }
.sort { margin-left: auto; }
.rows { display: flex; flex-direction: column; gap: 2px; }
.rows > .lk { align-self: flex-start; }
.r { display: grid; grid-template-columns: minmax(0, 1fr) 80px 72px; align-items: center; gap: var(--s3); min-height: 32px; padding: 0 var(--s2) 0 var(--s3); border-left: 2px solid transparent; border-radius: var(--rs); cursor: pointer; }
.r:hover { background: var(--raise); }
.r.on { background: var(--pick-bg); border-color: var(--pick); }
.r.off { color: var(--dim); }
/* Nghĩa tiếng Việt đi cùng dòng, không xuống hàng. */
.t :deep(:is(.st-vi, .st-vi *)) { display: inline; }
.t :deep(.st-vi) { margin-left: var(--s2); }
.bar { height: 8px; border-radius: var(--rs); background: var(--well); overflow: hidden; }
.bar i { display: block; height: 100%; border-radius: var(--rs); background: var(--gold); }
.r input { width: 100%; min-height: 24px; text-align: right; }
.opts { display: flex; flex-wrap: wrap; gap: var(--s1) var(--s4); }
.opts label, .min { display: inline-flex; align-items: center; gap: var(--s2); min-height: var(--ctl); white-space: nowrap; }
.opts select { width: auto; }
.opts input[type="number"], .min input { width: 72px; }
.min { margin-left: auto; color: var(--dim); }
.dt td { height: 36px; white-space: nowrap; }
.dt td.nm { white-space: normal; overflow-wrap: anywhere; line-height: 1.3; }
.pr img { width: 20px; height: 20px; object-fit: contain; vertical-align: -4px; }
tr.off { opacity: 0.5; }
</style>
