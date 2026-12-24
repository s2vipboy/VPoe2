<script setup lang="ts">
import Icon from "../icons/Icon.vue";
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { api, fmtNum, type Room, type UpgradeDraft, type UpgradeResult } from "../../api";
import Hint from "../ui/Hint.vue";
import GateAsk from "../ui/GateAsk.vue";
import IconBtn from "../ui/IconBtn.vue";
import { nameColor } from "../../rarity";
import StatText from "../ui/StatText.vue";
import { charLevel, watchCharLevel } from "../../charLevel";
import { upgradeSlot } from "../../nav";

const slots = ref<string[]>([]);
const slot = ref("");
const draft = ref<UpgradeDraft | null>(null);
const result = ref<UpgradeResult | null>(null);
const budget = ref<number | null>(50);
const instant = ref(false);
const sortBy = ref<"score" | "ratio">("score");
const busy = ref<"" | "slots" | "draft" | "search">("");
const err = ref<string | null>(null);
const capLevel = ref(true);

async function loadSlots() {
  busy.value = "slots";
  err.value = null;
  try {
    slots.value = await api.upgradeSlots();
    if (!slot.value && slots.value.length) slot.value = slots.value[0];
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = "";
  }
}
onMounted(async () => {
  watchCharLevel();
  await loadSlots();
  takeSlot(upgradeSlot.value);
});
// Tạo ngay trong setup để Vue tự huỷ khi trang dựng lại; chưa có danh sách ô thì để lần gọi ở trên xử lý.
watch(upgradeSlot, (s) => { if (slots.value.length) takeSlot(s); });
/** Ô do cửa sổ Kiểm giá yêu cầu: chọn rồi tính trọng số luôn (pob2 trên máy, chưa gọi chợ). */
function takeSlot(s: string | null) {
  if (!s) return;
  upgradeSlot.value = null;
  if (!slots.value.includes(s)) return;
  slot.value = s;
  void makeDraft();
}
// ---- "Nên nâng ô nào trước": từng ô một, thấy kết quả dần và dừng được ----
const gearSlots = computed(() => slots.value.filter((s) => !/^(Charm|Flask|Jewel)/.test(s)));
const rooms = ref<Room[]>([]);
const roomErrs = ref<string[]>([]);
const ranking = ref<string | null>(null);
const ranked = ref(false);
let stopRank = false;
onUnmounted(() => (stopRank = true));
async function rank() {
  stopRank = false;
  ranked.value = false;
  rooms.value = [];
  roomErrs.value = [];
  for (const s of gearSlots.value) {
    if (stopRank) break;
    ranking.value = s;
    try {
      const r = await api.upgradeRoom(s);
      if (!stopRank) rooms.value = [...rooms.value, r];
    } catch (e) {
      roomErrs.value.push(`${s}: ${e}`);
    }
  }
  ranking.value = null;
  ranked.value = true;
}
const roomSum = (r: Room) => r.dps + r.ehp;
const roomRows = computed(() => [...rooms.value].sort((a, b) => roomSum(b) - roomSum(a)));
const roomMax = computed(() => Math.max(1, ...rooms.value.map(roomSum)));
function pickRoom(r: Room) {
  if (busy.value) return;
  slot.value = r.slot;
  void makeDraft();
}

const maxLevel = computed(() => (charLevel.value != null && capLevel.value ? charLevel.value : null));

async function makeDraft() {
  if (!slot.value) return;
  busy.value = "draft";
  err.value = null;
  result.value = null;
  try {
    draft.value = await api.upgradeDraft(slot.value);
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = "";
  }
}

const budgetVal = computed(() => (budget.value != null && budget.value > 0 ? budget.value : null));

async function search() {
  if (!draft.value) return;
  busy.value = "search";
  err.value = null;
  try {
    result.value = await api.upgradeSearch(draft.value, budgetVal.value, instant.value, maxLevel.value);
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = "";
  }
}

async function openMarket() {
  if (!draft.value) return;
  err.value = null;
  try {
    await api.openMarket(await api.upgradeTradeLink(draft.value, budgetVal.value, instant.value, maxLevel.value));
  } catch (e) {
    err.value = String(e);
  }
}

/** 6 dòng đang bật đầu tiên = nhóm count khi tìm trong app (GUEST_COUNT_MAX ở upgrade.rs). */
const topIds = computed(() => new Set((draft.value?.weights ?? []).filter((w) => w.enabled).slice(0, 6).map((w) => w.id)));
const need = computed(() => Math.min(draft.value?.countMin ?? 1, Math.max(1, topIds.value.size)));
const maxWeight = computed(() => Math.max(0.0001, ...(draft.value?.weights.map((w) => Math.abs(w.weight)) ?? [0])));

function setNum(target: { weight: number } | UpgradeDraft, key: "weight" | "minWeight", ev: Event) {
  const v = parseFloat((ev.target as HTMLInputElement).value);
  if (Number.isFinite(v)) (target as Record<string, number>)[key] = v;
}
function setBudget(ev: Event) {
  const v = parseFloat((ev.target as HTMLInputElement).value);
  budget.value = Number.isFinite(v) ? v : null;
}

const rows = computed(() => {
  const l = [...(result.value?.listings ?? [])];
  const key = (x: (typeof l)[number]) => (sortBy.value === "ratio" ? x.ratio : x.scoreDelta);
  return l.sort((a, b) => {
    const av = a.valid === false ? null : key(a);
    const bv = b.valid === false ? null : key(b);
    if (av == null && bv == null) return 0;
    if (av == null) return 1;
    if (bv == null) return -1;
    return bv - av;
  });
});

function r2(v: number): number {
  return Math.round(v * 100) / 100;
}
/** |v| < 0.05 → "0%" (không hiện "-0%"). */
function pct(v: number | null): string {
  if (v == null) return "—";
  if (Math.abs(v) < 0.05) return "0%";
  return (v > 0 ? "+" : "") + fmtNum(v, 1) + "%";
}
function cls(v: number | null): string {
  return v == null || Math.abs(v) < 0.05 ? "" : v > 0 ? "up" : "down";
}
</script>

<template>
  <div class="panel uf">
    <h3>Nâng cấp</h3>
    <div class="row">
      <button v-if="!ranking" class="primary" :disabled="!!busy || !gearSlots.length" title="pob2 thử từng ô trên máy, không gọi chợ. Khoảng 10 giây mỗi ô." @click="rank">Nên nâng ô nào trước?</button>
      <template v-else>
        <button @click="stopRank = true">Dừng</button>
        <span class="dim" role="status">Đang thử {{ ranking }} ({{ rooms.length + roomErrs.length + 1 }}/{{ gearSlots.length }}), khoảng 10 giây mỗi ô…</span>
      </template>
    </div>
    <div v-if="roomRows.length" class="rooms">
      <button v-for="(r, i) in roomRows" :key="r.slot" type="button" class="room" :class="{ on: draft?.slot === r.slot }" :disabled="!!busy" :title="`Món Rare mẫu:\n${r.mods.join('\n')}\n\nBấm để tìm món cho ô này trên chợ.`" @click="pickRoom(r)">
        <span class="n dim">{{ i + 1 }}</span>
        <span class="nm"><b>{{ r.slot }}</b> <span :style="{ color: nameColor(r.item) }">{{ r.item }}</span></span>
        <template v-if="roomSum(r) >= 1">
          <span class="uf-bar"><span :style="{ width: Math.round((roomSum(r) / roomMax) * 100) + '%' }"></span></span>
          <span class="v"><span :class="cls(r.dps)">DPS {{ pct(r.dps) }}</span> · <span :class="cls(r.ehp)">EHP {{ pct(r.ehp) }}</span></span>
        </template>
        <span v-else class="v dim">Giữ, món này đã tốt{{ r.unique ? " (Unique)" : "" }}</span>
      </button>
      <p class="dim note">Mức tăng nếu đổi sang một món Rare khá: cùng base, 6 mod hợp build nhất, kém tier tốt nhất 2 bậc, giữ nguyên rune. Do pob2 tính, chưa xét giá. Với Unique, phần hiệu ứng pob2 chưa mô phỏng không có trong số này.</p>
    </div>
    <div v-if="ranked && roomErrs.length" class="dim">Chưa thử được: {{ roomErrs.join("; ") }}</div>
    <div class="row">
      <select v-model="slot" :disabled="!!busy || !slots.length" aria-label="Ô cần nâng">
        <option v-for="s in slots" :key="s" :value="s">{{ s }}</option>
      </select>
      <button :disabled="!!busy || !slot" @click="makeDraft">Tính trọng số</button>
      <IconBtn v-if="!slots.length && busy !== 'slots'" icon="refresh" tip="Tải lại danh sách ô" @click="loadSlots" />
    </div>
    <div v-if="busy === 'slots'" class="dim">Đang nạp build vào pob2, lần đầu khoảng 10 giây…</div>
    <div v-if="busy === 'draft'" class="dim">PoB2 đang thử từng mod (~5 s)…</div>
    <GateAsk :err="err" @ok="makeDraft"><div v-if="err" class="error">{{ err }}</div></GateAsk>

    <template v-if="draft">
      <div class="dim">
        {{ draft.slot }}<template v-if="draft.equippedItem"> · <span :style="{ color: nameColor(draft.equippedItem) }">{{ draft.equippedItem }}</span></template>
        <Hint :text="`Điểm = ${draft.stat} + ${draft.ehpWeight}×EHP`" />
      </div>
      <div class="uf-list">
        <div v-for="w in draft.weights" :key="w.id" class="uf-row" :class="{ off: !w.enabled, top: topIds.has(w.id) }">
          <input v-model="w.enabled" type="checkbox" />
          <span class="uf-txt" @click="w.enabled = !w.enabled">
            <StatText :text="w.text" />
          </span>
          <span class="uf-bar"><span :style="{ width: Math.round((Math.abs(w.weight) / maxWeight) * 100) + '%' }"></span></span>
          <input class="uf-num" type="number" step="any" :value="r2(w.weight)" @change="setNum(w, 'weight', $event)" />
        </div>
        <div v-if="!draft.weights.length" class="dim">Không có mod cho ô này.</div>
      </div>
      <div class="row uf-opts">
        <label>Điểm tối thiểu
          <input class="uf-num" type="number" step="any" :value="r2(draft.minWeight)" @change="setNum(draft, 'minWeight', $event)" /></label>
        <label title="Quy đổi ra Exalted, tính cả món rao bằng Chaos và Divine. App chấm 10 món đắt nhất vẫn trong ngân sách; để trống thì chấm 10 món rẻ nhất.">Ngân sách (Ex)
          <input class="uf-num" type="number" min="0" step="any" :value="budget ?? ''" @input="setBudget" /></label>
        <label><input v-model="instant" type="checkbox" /> Chỉ Instant Buyout</label>
        <label v-if="charLevel != null" title="Chỉ món có yêu cầu cấp ≤ cấp nhân vật hiện tại"><input v-model="capLevel" type="checkbox" /> ≤ lv nhân vật ({{ charLevel }})</label>
        <label title="Tìm trong app: món phải có ít nhất bấy nhiêu mod trong 6 mod đầu đang bật (viền vàng)">Ít nhất
          <select :value="need" @change="draft.countMin = Number(($event.target as HTMLSelectElement).value)">
            <option v-for="k in Math.max(1, topIds.size)" :key="k" :value="k">{{ k }}</option>
          </select> / {{ topIds.size }} mod</label>
      </div>
      <div class="row">
        <button :disabled="!!busy" @click="search">Tìm trên chợ</button>
        <IconBtn icon="external" tip="Mở trang chợ của GGG (dùng toàn bộ trọng số, cần đăng nhập ở đó)" :disabled="!!busy" @click="openMarket" />
        <Hint :text="`Tìm trong app (không đăng nhập): chợ GGG không cho khách dùng trọng số, nên app tìm món có ≥ ${need} trong ${topIds.size} mod viền vàng, rồi PoB2 chấm 10 món đắt nhất trong ngân sách. Nút mở chợ dùng toàn bộ trọng số — cần đăng nhập ở trang chợ của GGG.`" />
        <span v-if="busy === 'search'" class="dim">Đang tìm…</span>
        <span v-else-if="result" class="dim">{{ result.league }}<template v-if="result.cached"> (cache)</template></span>
      </div>
    </template>

    <template v-if="result">
      <div v-if="result.warning" class="draft"><Icon name="warning" :size="13" /> {{ result.warning }}</div>
      <div v-if="!result.listings.length" class="dim">Không có tin khớp.</div>
      <template v-else>
        <div class="row">
          <span class="dim">Sắp</span>
          <button :class="{ active: sortBy === 'score' }" @click="sortBy = 'score'">Điểm</button>
          <button :class="{ active: sortBy === 'ratio' }" @click="sortBy = 'ratio'">Điểm/Ex</button>
          <span class="dim">{{ result.total }} tin</span>
        </div>
        <table class="uf-tbl">
          <thead>
            <tr><th>Tên</th><th>Giá</th><th>DPS%</th><th>EHP%</th><th>Điểm/Ex</th></tr>
          </thead>
          <tbody>
            <tr v-for="(l, i) in rows" :key="i" :class="{ off: l.valid === false }" :title="(l.reason ? l.reason + '\n\n' : '') + l.text">
              <td><span :style="{ color: nameColor(l.name) }">{{ l.name }}</span><span v-if="l.ilvl != null" class="dim"> · ilvl {{ l.ilvl }}</span></td>
              <td>{{ fmtNum(l.amount, 1) }} {{ l.currency }}</td>
              <td :class="cls(l.dpsPct)">{{ pct(l.dpsPct) }}</td>
              <td :class="cls(l.ehpPct)">{{ pct(l.ehpPct) }}</td>
              <td>{{ l.ratio != null ? fmtNum(l.ratio, 3) : "—" }}</td>
            </tr>
          </tbody>
        </table>
        <Hint :text="`Điểm do PoB2 tính khi thay món vào ô ${result.slot}; ${result.stat} + 0.5×EHP.`" />
      </template>
    </template>
  </div>
</template>

<style scoped>
.rooms { margin: var(--s2) 0 var(--s3); }
.room { display: grid; grid-template-columns: 1.5em minmax(0, 1fr) 60px auto; align-items: center; gap: var(--s2); width: 100%; min-height: var(--ctl); padding: 2px var(--s2); text-align: left; background: transparent; border-color: transparent; border-bottom-color: var(--border-faint); border-radius: 0; }
.room:hover, .room.on { background: var(--hover); }
.uf .room { white-space: normal; }
.room .nm { overflow-wrap: anywhere; }
.room .v { grid-column: 4; text-align: right; white-space: nowrap; }
.note { margin: var(--s1) 0 0; font-size: var(--fs-s); }
.uf-list { margin: 6px 0; max-height: 300px; overflow: auto; }
.uf-row { display: flex; align-items: center; gap: 6px; padding: 2px 0; }
.uf-row.off .uf-txt, .uf-tbl tr.off { opacity: 0.4; }
.uf-txt { flex: 1; cursor: pointer; font-size: var(--fs-m); }
.uf-bar { width: 60px; height: 6px; background: rgba(255, 255, 255, 0.08); }
.uf-bar span { display: block; height: 100%; background: #b8964f; }
.uf-num { width: 58px; }
.uf-opts label { display: inline-flex; align-items: center; gap: 4px; white-space: nowrap; }
.uf-opts select { width: auto; min-width: 0; }
.uf button { white-space: nowrap; }
.uf-opts { flex-wrap: wrap; gap: 12px; }
.uf-tbl { width: 100%; border-collapse: collapse; font-size: var(--fs-m); }
.uf-tbl th, .uf-tbl td { text-align: left; padding: 2px 6px; }
.uf-row.top { box-shadow: inset 2px 0 0 #c8a24a; }
</style>
