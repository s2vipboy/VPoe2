<script setup lang="ts">
// Craft tự do (spec 22 phần 2): ô → base → ilvl → mod → pob2 craft plan-v2 → lưu thành hướng dẫn.
import { computed, onMounted, ref, watch } from "vue";
import { api, type FreeBases, type FreeFamily, type FreeMods, type FreePlan, type FreeSlot, type FreeSpec } from "../../api";
import { familyChance, pct, weightsNote } from "../../chance";
import Pill from "../ui/Pill.vue";
import Hint from "../ui/Hint.vue";
import Empty from "../ui/Empty.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import IconBtn from "../ui/IconBtn.vue";
import { itemArt } from "../../itemArt";
import ChancePanel from "./ChancePanel.vue";
import ReadyPrice from "../item/ReadyPrice.vue";
import RouteList from "./RouteList.vue";

const emit = defineEmits<{ (e: "saved", id: string): void }>();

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
const baseEx = ref(1);
/** Phần chọn ô/base/ilvl và danh sách mod để thêm: gập được. */
const showBase = ref(false);
const showAdd = ref(true);

const slot = computed(() => slots.value.find((s) => s.key === slotKey.value) ?? null);
const groups = computed(() => {
  const m = new Map<string, FreeSlot[]>();
  for (const s of slots.value) m.set(s.group, [...(m.get(s.group) ?? []), s]);
  return [...m.entries()];
});
const nWant = computed(() => Object.values(picks.value).filter((p) => p.mode === "want").length);
const nFlex = computed(() => Object.values(picks.value).filter((p) => p.mode === "flex").length);
/** Mod đã chọn, tiền tố trước. */
const chosen = computed(() => (["prefixes", "suffixes"] as const).flatMap((side) =>
  (mods.value?.[side] ?? []).filter((f) => picks.value[f.id]).map((f) => ({ f, side }))));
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
  showAdd.value = true;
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
  showBase.value = !base.value.trim();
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
    <div v-if="err" class="error">{{ err }}</div>

    <div class="cr">
      <div class="want pane">
        <div class="basecard">
          <span class="art"><ItemIcon :path="itemArt(null, base.trim())" :size="50" /></span>
          <div class="bname">
            <b>{{ base.trim() || "Chưa chọn base" }}</b>
            <div class="dim">{{ slot?.label }}, ilvl {{ ilvl }}</div>
          </div>
        </div>
        <div class="btns">
          <button type="button" :aria-expanded="showBase" @click="showBase = !showBase">Đổi base</button>
          <button type="button" :disabled="busy === 'clip'" title="Đọc clipboard 1 lần (Ctrl+C món đồ trong game trước): lấy ô, base và ilvl." @click="fromHeld">Lấy món đang cầm</button>
        </div>
        <div v-if="showBase" class="basepick">
          <label class="wide">Ô
            <select v-model="slotKey">
              <optgroup v-for="[g, list] in groups" :key="g" :label="g">
                <option v-for="s in list" :key="s.key" :value="s.key">{{ s.label }}</option>
              </optgroup>
            </select>
          </label>
          <label>Base
            <input v-model="base" list="free-bases" :placeholder="busy === 'bases' ? 'Đang tải…' : 'Tên base'" @change="commitBase" />
            <datalist id="free-bases"><option v-for="b in bases.bases" :key="b" :value="b" /></datalist>
          </label>
          <label>ilvl
            <input v-model.number="ilvl" type="number" min="1" max="100" @change="commitBase" />
          </label>
          <div v-if="bases.truncated" class="wide dim small">
            Danh sách base có thể thiếu (pob2 chỉ trả 100 dòng) — gõ tên base nếu không thấy.
          </div>
        </div>

        <div class="mhead">
          <h3>Mod phải có</h3>
          <span>
            <button type="button" class="lk" :aria-pressed="auto" :disabled="!slot || autoOff" @click="auto = !auto; plan = null">Lấy từ build</button>
            <Hint :text="autoOff
              ? 'Tạm khoá: engine PoB2 đang dùng không tính được trọng số trade nên không lấy được mục tiêu từ build. Hãy chọn mod tay.'
              : 'Điền mục tiêu từ trọng số trade của build đang nạp (--auto-target) cho ô này.'" />
          </span>
        </div>
        <div v-if="busy === 'mods'" class="dim">Đang tải mod…</div>
        <Empty v-else-if="!mods" icon="hammer" text="Chọn base để xem mod" />
        <template v-else>
          <div v-for="{ f, side } in chosen" :key="f.id" class="pick">
            <div class="pline">
              <span class="modtag" :class="side === 'prefixes' ? 'prefix' : 'suffix'" :title="side === 'prefixes' ? 'Prefix' : 'Suffix'">{{ side === "prefixes" ? "P" : "S" }}</span>
              <span class="pname" :title="f.tiers[0]?.text">{{ f.name }}</span>
              <span v-if="odds(f) != null" class="dim small" :title="oddsTip(f)">{{ pct(odds(f)!) }}</span>
              <button type="button" class="n" :aria-pressed="picks[f.id].mode === 'flex'" title="Vào nhóm 'ít nhất k'" @click="toggleFlex(f)">N</button>
              <IconBtn icon="close" :tip="`Bỏ ${f.name}`" @click="toggle(f)" />
            </div>
            <select :value="picks[f.id].tier" class="tier" :aria-label="`Tier của ${f.name}`" @change="setTier(f, $event)">
              <option v-for="t in f.tiers" :key="t.tier" :value="t.tier">T{{ t.tier }} · {{ t.text }}{{ t.chance != null ? ` · ${pct(t.chance)}` : "" }}</option>
            </select>
          </div>
          <div v-if="nFlex" class="flexrow small">
            <span>Nhóm: cần ít nhất</span>
            <input v-model.number="flexK" type="number" min="1" :max="Math.max(nFlex, 1)" @change="plan = null" />
            <span>trong {{ nFlex }} mod đã đánh N</span>
            <span v-if="nFlex === 1" class="warn">cần từ 2 mod</span>
          </div>
          <button type="button" class="add" :aria-expanded="showAdd" @click="showAdd = !showAdd">Thêm mod</button>
          <div v-if="showAdd" class="list">
            <div class="dim">Bấm mod để thêm vào "phải có", bấm N để thêm vào nhóm "ít nhất vài mod". Số %: cơ hội một Exalted Orb ra mod đó.</div>
            <template v-for="side in ['prefixes', 'suffixes'] as const" :key="side">
              <div class="side">
                {{ side === "prefixes" ? "Prefix" : "Suffix" }}
                <span class="dim"> {{ `(tối đa ${side === "prefixes" ? mods.maxPrefixes : mods.maxSuffixes})` }}</span>
              </div>
              <div v-for="f in mods[side]" :key="f.id" class="mod" :class="{ on: picks[f.id], flex: picks[f.id]?.mode === 'flex' }">
                <button type="button" class="name" :title="f.tiers[0]?.text" :aria-pressed="!!picks[f.id]" @click="toggle(f)">{{ f.name }}</button>
                <span v-if="odds(f) != null" class="odds" :title="oddsTip(f)">{{ pct(odds(f)!) }}</span>
                <button type="button" class="n" :aria-pressed="picks[f.id]?.mode === 'flex'" title="Vào nhóm 'ít nhất k'" @click="toggleFlex(f)">N</button>
              </div>
            </template>
          </div>
          <div class="dim small">{{ weightsNote(mods.weights) }}</div>
        </template>

        <label class="price">Base trắng giá <span><input v-model.number="baseEx" type="number" min="0" step="0.5" /> Ex</span></label>
      </div>

      <div class="res">
        <ChancePanel :spec="spec()" :base-ex="baseEx" :weights="mods?.weights ?? null" :ready="!!mods && !!base.trim()" />
        <div class="actions">
          <button type="button" :disabled="!canPlan || busy === 'plan'" @click="findPlan">
            {{ busy === "plan" ? "Đang tính…" : plan ? "Tính lại" : "Tìm lộ trình" }}
          </button>
          <ReadyPrice v-if="wantLines.length" :item-class="slotKey.replace(/_/g, ' ')" :base="base.trim()" :ilvl="ilvl" :lines="wantLines" />
        </div>

        <section v-if="plan" class="pane">
          <h3>Lộ trình</h3>
          <div class="goals">
            <Pill v-for="(m, i) in plan.mustHave" :key="'m' + i">{{ m }}</Pill>
            <Pill v-if="plan.flex.length && nFlex >= 2">≥ {{ Math.min(flexK, nFlex) }} / {{ nFlex }} mod</Pill>
          </div>
          <div v-if="!plan.feasible" class="error">{{ plan.infeasibleReason && noCjk(plan.infeasibleReason) ? plan.infeasibleReason : "Không có lộ trình khả thi." }}</div>
          <div v-for="w in plan.warnings.filter(noCjk)" :key="w" class="dim small">{{ w }}</div>
          <RouteList :routes="plan.routes" />
          <div v-if="plan.routes.length" class="savebar">
            <input v-model="saveName" placeholder="Tên (vd. ring-mana-res)" />
            <button type="button" :disabled="busy === 'save' || !saveName.trim()" @click="save">Lưu</button>
          </div>
          <div v-if="savedId" class="ok small">Đã lưu "{{ savedId }}" vào thư mục craft của build.</div>
        </section>
      </div>
    </div>
  </div>
</template>

<style scoped>
.free { width: 100%; }
.cr { display: grid; grid-template-columns: 300px minmax(0, 1fr); gap: var(--s3); align-items: start; }
@container (max-width: 780px) { .cr { grid-template-columns: minmax(0, 1fr); } }
.want, .res { display: flex; flex-direction: column; gap: var(--s2); min-width: 0; }
h3 { margin: 0; }
.small { font-size: var(--fs); }
.basecard { display: flex; align-items: center; gap: var(--s3); }
.art { flex: none; width: 60px; height: 60px; display: grid; place-items: center; border: 1px solid var(--border-soft); border-radius: var(--radius); background: var(--well); }
.bname { min-width: 0; }
.btns { display: flex; flex-wrap: wrap; gap: var(--s2); }
.basepick { display: grid; grid-template-columns: minmax(0, 1fr) 72px; gap: var(--s2); }
.basepick label { display: flex; flex-direction: column; gap: var(--s1); min-width: 0; font-size: var(--fs); color: var(--dim); }
.basepick input { width: 100%; min-width: 0; }
.wide { grid-column: 1 / -1; }
.mhead, .price { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: var(--s2); }
.lk[aria-pressed="true"] { text-decoration: underline; text-underline-offset: 3px; }
.pick { display: flex; flex-direction: column; gap: var(--s1); border-top: 1px solid var(--border-soft); padding-top: var(--s2); }
.pline { display: flex; align-items: center; gap: var(--s2); }
.pname { flex: 1; min-width: 0; color: var(--mod); overflow-wrap: anywhere; }
.tier { width: 100%; font-size: var(--fs); }
.n { flex: none; width: 28px; padding: 0; background: transparent; color: var(--dim); }
.n[aria-pressed="true"] { color: var(--amber); border-color: var(--amber); }
.flexrow { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1); }
.flexrow input { width: 56px; }
.list { max-height: 260px; overflow-y: auto; padding: 0 var(--s1) var(--s4) 0; mask-image: linear-gradient(#000 calc(100% - var(--s4)), transparent); }
.side { margin: var(--s2) 0 var(--s1); }
.mod { display: flex; gap: var(--s1); align-items: center; margin: 2px 0; }
.mod .name { flex: 1; min-width: 0; text-align: left; font-weight: 400; padding: 3px var(--s2); }
.mod.on .name { border-color: var(--ok); }
.mod.flex .name { border-color: var(--amber); }
.odds { min-width: 44px; text-align: right; font-size: var(--fs); color: var(--dim); }
.mod.on .odds { color: var(--text); font-weight: 600; }
.price { margin-top: var(--s1); }
.price input { width: 72px; }
.warn { color: var(--warn); }
.ok { color: var(--ok); margin-top: var(--s1); }
.actions { display: flex; flex-wrap: wrap; gap: var(--s2); }
.goals { display: flex; flex-wrap: wrap; gap: var(--s1); margin: var(--s1) 0; }
.goals :deep(.pill) { color: var(--text); border-color: var(--border-soft); background: var(--up); }
.savebar { display: flex; gap: var(--s2); margin-top: var(--s2); }
.savebar input { flex: 1; min-width: 0; }
</style>
