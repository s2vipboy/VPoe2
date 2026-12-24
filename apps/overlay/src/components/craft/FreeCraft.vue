<script setup lang="ts">
// Craft tự do (spec 22 phần 2): ô → base → ilvl → mod → pob2 craft plan-v2 → lưu thành hướng dẫn.
import { computed, onMounted, ref, watch } from "vue";
import { api, type FreeBases, type FreeFamily, type FreeMods, type FreePlan, type FreeSlot, type FreeSpec } from "../../api";
import { familyChance, pct, weightsNote } from "../../chance";
import Panel from "../ui/Panel.vue";
import Pill from "../ui/Pill.vue";
import Hint from "../ui/Hint.vue";
import Term from "../ui/Term.vue";
import Empty from "../ui/Empty.vue";
import ReadyPrice from "../item/ReadyPrice.vue";
import RouteList from "./RouteList.vue";

const emit = defineEmits<{ (e: "saved", id: string): void; (e: "close"): void }>();

const slots = ref<FreeSlot[]>([]);
const slotKey = ref(localStorage.getItem("freeCraftSlot") ?? "Rings");
const bases = ref<FreeBases>({ bases: [], truncated: false });
const base = ref("");
const ilvl = ref(82);
const mods = ref<FreeMods | null>(null);
const err = ref<string | null>(null);
const busy = ref<"bases" | "mods" | "plan" | "save" | "clip" | null>(null);

// Mod đã chọn: family id → { chế độ, tier tối thiểu }.
type Pick = { mode: "want" | "flex"; tier: number };
const picks = ref<Record<string, Pick>>({});
const flexK = ref(1);
/** pob2 viết một số tóm tắt/cảnh báo bằng tiếng Trung: không hiện nguyên văn. */
const noCjk = (t: string) => !/[\u3400-\u9fff]/.test(t);
const auto = ref(false);
/** Engine không tạo được trọng số trade (lỗi lần trước) → khoá "Lấy từ build" tới khi mở lại app. */
const autoOff = ref(sessionStorage.getItem("freeCraftAutoOff") === "1");

const plan = ref<FreePlan | null>(null);
const saveName = ref("");
const savedId = ref<string | null>(null);

const slot = computed(() => slots.value.find((s) => s.key === slotKey.value) ?? null);
const groups = computed(() => {
  const m = new Map<string, FreeSlot[]>();
  for (const s of slots.value) m.set(s.group, [...(m.get(s.group) ?? []), s]);
  return [...m.entries()];
});
const nWant = computed(() => Object.values(picks.value).filter((p) => p.mode === "want").length);
const nFlex = computed(() => Object.values(picks.value).filter((p) => p.mode === "flex").length);
const canPlan = computed(() => !!base.value.trim() && !!mods.value && (nWant.value > 0 || nFlex.value >= 2 || auto.value) && nFlex.value !== 1);

/** Dòng mod của các mod "phải có" ở tier đã chọn, để tìm món mua sẵn. */
const wantLines = computed(() =>
  [...(mods.value?.prefixes ?? []), ...(mods.value?.suffixes ?? [])].flatMap((f) => {
    const p = picks.value[f.id];
    return p?.mode === "want" ? [f.tiers.find((t) => t.tier === p.tier)?.text ?? ""].filter(Boolean) : [];
  }));

function spec(): FreeSpec {
  const want: FreeSpec["want"] = [];
  const flexMods: FreeSpec["want"] = [];
  for (const [family, p] of Object.entries(picks.value)) (p.mode === "want" ? want : flexMods).push({ family, tier: p.tier });
  return {
    slotKey: slotKey.value,
    base: base.value.trim(),
    ilvl: ilvl.value,
    want,
    flex: flexMods.length >= 2 ? [{ k: Math.min(flexK.value, flexMods.length), mods: flexMods }] : [],
    auto: auto.value,
  };
}

async function loadBases() {
  busy.value = "bases";
  err.value = null;
  try {
    bases.value = await api.craftBases(slotKey.value);
    if (!bases.value.bases.includes(base.value)) base.value = bases.value.bases[0] ?? "";
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = null;
  }
}

let modSeq = 0;
async function loadMods() {
  mods.value = null;
  picks.value = {};
  plan.value = null;
  if (!base.value.trim()) return;
  const my = ++modSeq;
  busy.value = "mods";
  err.value = null;
  try {
    const m = await api.craftMods(base.value.trim(), ilvl.value);
    if (my === modSeq) mods.value = m;
  } catch (e) {
    if (my === modSeq) err.value = String(e);
  } finally {
    if (my === modSeq) busy.value = null;
  }
}

onMounted(async () => {
  try {
    slots.value = await api.craftSlots();
    if (!slots.value.some((s) => s.key === slotKey.value)) slotKey.value = slots.value[0]?.key ?? "Rings";
  } catch (e) {
    err.value = String(e);
    return;
  }
  await loadBases();
  await loadMods();
});
watch(slotKey, async (v) => {
  localStorage.setItem("freeCraftSlot", v);
  await loadBases();
  await loadMods();
});

// Đổi base hoặc ilvl thì nạp lại mod (gõ tay: chờ rời ô nhập).
let lastKey = "";
async function commitBase() {
  const k = `${base.value.trim()}|${ilvl.value}`;
  if (k === lastKey) return;
  lastKey = k;
  await loadMods();
}
watch(() => mods.value, () => { lastKey = `${base.value.trim()}|${ilvl.value}`; });

// "Lấy món đang cầm": 1 lần đọc clipboard, lấy ô + base + ilvl.
async function fromHeld() {
  busy.value = "clip";
  err.value = null;
  try {
    const r = await api.readClipboardOnce();
    const it = r.item;
    if (!it?.baseType) {
      err.value = r.error ?? "Clipboard không có món đồ hợp lệ.";
      return;
    }
    const cls = it.itemClass.toLowerCase().replace(/\s+/g, "_");
    const s = slots.value.find((x) => x.key.toLowerCase() === cls);
    if (!s) {
      err.value = `Chưa hỗ trợ loại đồ "${it.itemClass}".`;
      return;
    }
    if (it.itemLevel) ilvl.value = it.itemLevel;
    if (s.key !== slotKey.value) {
      slotKey.value = s.key;
      await new Promise((res) => setTimeout(res, 0));
      await loadBases();
    }
    base.value = it.baseType;
    await loadMods();
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = null;
  }
}

/** Mod chưa chọn: mọi tier; đã chọn: từ tier đó trở lên. */
const odds = (f: FreeFamily) => familyChance(f, picks.value[f.id]?.tier);
const oddsTip = (f: FreeFamily) =>
  `Một Exalted Orb trên món Rare còn trống ra mod này ${picks.value[f.id] ? `ở T${picks.value[f.id].tier} trở lên` : "ở tier bất kỳ"}.`;
function toggle(f: FreeFamily) {
  const p = picks.value[f.id];
  if (p) delete picks.value[f.id];
  else picks.value[f.id] = { mode: "want", tier: f.tiers[0]?.tier ?? 1 };
  plan.value = null;
}
function toggleFlex(f: FreeFamily) {
  const p = picks.value[f.id];
  if (!p) picks.value[f.id] = { mode: "flex", tier: f.tiers[0]?.tier ?? 1 };
  else p.mode = p.mode === "flex" ? "want" : "flex";
  plan.value = null;
}
function setTier(f: FreeFamily, e: Event) {
  const p = picks.value[f.id];
  if (p) p.tier = Number((e.target as HTMLSelectElement).value);
  plan.value = null;
}

async function findPlan() {
  busy.value = "plan";
  err.value = null;
  plan.value = null;
  savedId.value = null;
  try {
    const sp = spec();
    const p = await api.craftPlanFree(sp);
    if (JSON.stringify(sp) !== JSON.stringify(spec())) return; // đã đổi lựa chọn trong lúc tính
    plan.value = p;
    if (!saveName.value) saveName.value = `${base.value.trim()} ${nWant.value || ""}`.trim();
  } catch (e) {
    err.value = String(e);
    if (auto.value && err.value.includes("Không lấy được mục tiêu từ build")) {
      auto.value = false;
      autoOff.value = true;
      sessionStorage.setItem("freeCraftAutoOff", "1");
    }
  } finally {
    busy.value = null;
  }
}

async function save() {
  if (!plan.value) return;
  busy.value = "save";
  err.value = null;
  try {
    savedId.value = await api.craftSave(saveName.value, spec(), plan.value.raw);
    emit("saved", savedId.value);
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = null;
  }
}

</script>

<template>
  <div class="free">
    <div class="head">
      <b>Craft tự do</b>
      <button @click="emit('close')">Về danh sách</button>
    </div>
    <div v-if="err" class="error">{{ err }}</div>

    <Panel title="Đồ cần craft">
      <div class="row">
        <label>Ô
          <select v-model="slotKey">
            <optgroup v-for="[g, list] in groups" :key="g" :label="g">
              <option v-for="s in list" :key="s.key" :value="s.key">{{ s.label }}</option>
            </optgroup>
          </select>
        </label>
        <label class="grow">Base
          <input v-model="base" list="free-bases" :placeholder="busy === 'bases' ? 'Đang tải…' : 'Tên base'" @change="commitBase" />
          <datalist id="free-bases"><option v-for="b in bases.bases" :key="b" :value="b" /></datalist>
        </label>
        <label>ilvl
          <input v-model.number="ilvl" class="ilvl" type="number" min="1" max="100" @change="commitBase" />
        </label>
      </div>
      <div v-if="bases.truncated" class="dim small">
        Danh sách base có thể thiếu (pob2 chỉ trả 100 dòng) — gõ tên base nếu không thấy.
      </div>
      <div class="row foot">
        <button :disabled="busy === 'clip'" @click="fromHeld">
          Lấy món đang cầm <Hint text="Đọc clipboard 1 lần (Ctrl+C món đồ trong game trước): lấy ô, base và ilvl." />
        </button>
      </div>
    </Panel>

    <Panel title="Mod cần có">
      <template #head>
        <button class="mini" :class="{ on: auto }" :disabled="!slot || autoOff" @click="auto = !auto; plan = null">
          Lấy từ build
        </button>
        <Hint :text="autoOff
          ? 'Tạm khoá: engine PoB2 đang dùng không tính được trọng số trade nên không lấy được mục tiêu từ build. Hãy chọn mod tay.'
          : 'Điền mục tiêu từ trọng số trade của build đang nạp (--auto-target) cho ô này.'" />
      </template>
      <div v-if="busy === 'mods'" class="dim">Đang tải mod…</div>
      <Empty v-else-if="!mods" icon="hammer" text="Chọn base để xem mod" />
      <template v-else>
        <div class="dim small tip">
          <b>%</b> = cơ hội một Exalted Orb ra mod đó. Bấm = phải có (chọn tier tối thiểu). Nút <b>N</b> = vào nhóm "ít nhất k trong các mod này".
          <Hint text="pob2 plan-v2 chưa có cách loại trừ mod nên chưa có 'không được có'." />
        </div>
        <template v-for="side in ['prefixes', 'suffixes'] as const" :key="side">
          <div class="side">
            <Term v-if="side === 'prefixes'" en="Prefix" vi="Tiền tố" /><Term v-else en="Suffix" vi="Hậu tố" />
            <span class="dim small"> · tối đa {{ side === "prefixes" ? mods.maxPrefixes : mods.maxSuffixes }}</span>
          </div>
          <div v-for="f in mods[side]" :key="f.id" class="mod" :class="{ on: picks[f.id], flex: picks[f.id]?.mode === 'flex' }">
            <button class="name" :title="f.tiers[0]?.text" @click="toggle(f)">{{ f.name }}</button>
            <span v-if="odds(f) != null" class="odds" :title="oddsTip(f)">{{ pct(odds(f)!) }}</span>
            <button class="n" :class="{ on: picks[f.id]?.mode === 'flex' }" title="Vào nhóm 'ít nhất k'" @click="toggleFlex(f)">N</button>
            <select v-if="picks[f.id]" :value="picks[f.id].tier" class="tier" @change="setTier(f, $event)">
              <option v-for="t in f.tiers" :key="t.tier" :value="t.tier">T{{ t.tier }} · {{ t.text }}{{ t.chance != null ? ` · ${pct(t.chance)}` : "" }}</option>
            </select>
          </div>
        </template>
        <div class="dim small tip">{{ weightsNote(mods.weights) }}</div>
        <div v-if="nFlex" class="row flexrow">
          <span class="small">Nhóm: cần ít nhất</span>
          <input v-model.number="flexK" class="ilvl" type="number" min="1" :max="Math.max(nFlex, 1)" @change="plan = null" />
          <span class="small">trong {{ nFlex }} mod đã đánh N</span>
          <span v-if="nFlex === 1" class="warn small">cần từ 2 mod</span>
        </div>
      </template>
    </Panel>

    <div class="actions">
      <button :class="{ primary: !plan }" :disabled="!canPlan || busy === 'plan'" @click="findPlan">
        {{ busy === "plan" ? "Đang tính…" : plan ? "Tính lại" : "Tìm lộ trình" }}
      </button>
      <ReadyPrice v-if="wantLines.length" :item-class="slotKey.replace(/_/g, ' ')" :base="base.trim()" :ilvl="ilvl" :lines="wantLines" />
    </div>

    <Panel v-if="plan" title="Lộ trình">
      <div class="goals">
        <Pill v-for="(m, i) in plan.mustHave" :key="'m' + i">{{ m }}</Pill>
        <Pill v-if="plan.flex.length && nFlex >= 2">≥ {{ Math.min(flexK, nFlex) }} / {{ nFlex }} mod</Pill>
      </div>
      <div v-if="!plan.feasible" class="error">{{ plan.infeasibleReason && noCjk(plan.infeasibleReason) ? plan.infeasibleReason : "Không có lộ trình khả thi." }}</div>
      <div v-for="w in plan.warnings.filter(noCjk)" :key="w" class="dim small">{{ w }}</div>
      <RouteList :routes="plan.routes" />
      <div v-if="plan.routes.length" class="row savebar">
        <input v-model="saveName" class="grow" placeholder="Tên (vd. ring-mana-res)" />
        <button class="primary" :disabled="busy === 'save' || !saveName.trim()" @click="save">Lưu</button>
      </div>
      <div v-if="savedId" class="ok small">Đã lưu "{{ savedId }}" vào thư mục craft của build.</div>
    </Panel>
  </div>
</template>

<style scoped>
.head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px; }
.row { display: flex; gap: 8px; align-items: flex-end; flex-wrap: wrap; }
.row label { display: flex; flex-direction: column; gap: 2px; font-size: var(--fs-s); color: var(--dim); }
.row .grow, .row label.grow { flex: 1; min-width: 120px; }
.row select, .row input { min-width: 0; }
.ilvl { width: 64px; }
.foot { margin-top: 8px; }
.small { font-size: var(--fs-s); }
.tip { margin-bottom: 6px; }
.side { margin: 8px 0 3px; font-weight: 600; }
.mod { display: flex; gap: 4px; align-items: center; margin: 2px 0; flex-wrap: wrap; }
.mod .name { flex: 1; min-width: 140px; text-align: left; background: #262522; border: 1px solid var(--border-soft); border-radius: 6px; padding: 3px 8px; color: var(--text); }
.mod.on .name { border-color: var(--ok); }
.mod.flex .name { border-color: var(--amber); }
.mod .odds { min-width: 52px; text-align: right; font-size: var(--fs-s); color: var(--dim); }
.mod.on .odds { color: var(--text); font-weight: 600; }
.mod .n { width: 24px; padding: 2px 0; border: 1px solid var(--border-soft); border-radius: 6px; background: transparent; color: var(--dim); }
.mod .n.on { color: var(--amber); border-color: var(--amber); }
.mod .tier { flex-basis: 100%; min-width: 0; font-size: var(--fs-s); }
.flexrow { margin-top: 8px; align-items: center; }
.warn { color: var(--warn); }
.ok { color: var(--ok); margin-top: 6px; }
.mini { font-size: var(--fs-s); padding: 2px 8px; }
.mini.on { border-color: var(--gold); color: var(--gold); }
.actions { margin: 8px 0; display: flex; flex-wrap: wrap; gap: var(--s2); }
.goals { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 6px; }
.savebar { margin-top: 8px; align-items: center; }
.free :deep(.pnl) { background: #1c1b19; border-radius: 10px; margin: 8px 0; }
.free :deep(.pnl header) { background: transparent; border-bottom: 0; color: var(--text); font-size: var(--fs-m); font-weight: 600; padding: 8px 12px 0; }
.free :deep(.pnl .pbody) { padding: 6px 12px 10px; }
.goals :deep(.pill) { color: var(--text); border-color: var(--border-soft); background: #262522; }
</style>
