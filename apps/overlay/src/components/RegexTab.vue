<script setup lang="ts">
// Lọc nhanh bằng ô tìm của kho/vendor trong game: chọn mục → câu lọc tự tạo → dán.
import { onUnmounted, ref, watch } from "vue";
import { api, type BuildView, type RegexOut } from "../api";
import Hint from "./ui/Hint.vue";
import IconBtn from "./ui/IconBtn.vue";
import Icon from "./icons/Icon.vue";
import Notice from "./ui/Notice.vue";
import Segmented from "./ui/Segmented.vue";

const props = defineProps<{ build: BuildView | null }>();
const copied = ref<string | null>(null);

/** Backend giữ regex gần nhất cho phím lệnh "dán vào ô tìm kho". */
const remember = (text: string) => { if (text) api.setStashRegex(text).catch(() => {}); };
watch(() => props.build?.vendorRegex, (r) => remember(r ?? ""), { immediate: true });

const pasted = ref<string | null>(null);
const pasteErr = ref<string | null>(null);
const pasting = ref(false);
async function paste(text: string) {
  if (!text || pasting.value) return;
  pasting.value = true;
  pasteErr.value = null;
  remember(text);
  try {
    await api.pasteStashSearch(text);
    pasted.value = text;
    setTimeout(() => {
      if (pasted.value === text) pasted.value = null;
    }, 1500);
  } catch (e) {
    pasteErr.value = String(e);
  } finally {
    pasting.value = false;
  }
}

async function copy(text: string) {
  remember(text);
  try {
    await navigator.clipboard.writeText(text);
    copied.value = text;
    setTimeout(() => {
      if (copied.value === text) copied.value = null;
    }, 1500);
  } catch {
    copied.value = null;
  }
}

// ---- Tạo regex bằng pob2 (vendor leveling / waystone) ----
const VENDOR: { k: string; en: string }[] = [
  { k: "movement_speed", en: "Movement Speed" }, { k: "max_life", en: "Maximum Life" },
  { k: "elemental_res", en: "Elemental Resistance" }, { k: "sockets", en: "Sockets" },
  { k: "spirit", en: "Spirit" }, { k: "skill_level", en: "+Level of Skills" },
  { k: "attack_speed", en: "Attack Speed" }, { k: "cast_speed", en: "Cast Speed" },
];
// Mod waystone nên tránh (pob2 regex waystone --list).
const WAYSTONE: { k: string; en: string }[] = [
  { k: "no_regen", en: "No Regeneration" }, { k: "less_recovery", en: "Less Recovery Rate" },
  { k: "minus_max_res", en: "-Max Resistances" }, { k: "ele_pen", en: "Elemental Penetration" },
  { k: "crit_multi", en: "Monster Crit Damage" }, { k: "monster_crit", en: "Monster Crit Chance" },
  { k: "extra_chaos", en: "Extra Chaos Damage" }, { k: "monster_speed", en: "Monster Speed" },
  { k: "temporal_chains", en: "Temporal Chains" }, { k: "ele_weakness", en: "Elemental Weakness" },
  { k: "enfeeble", en: "Enfeeble" }, { k: "vulnerability", en: "Vulnerability" },
  { k: "burning_ground", en: "Ignited Ground" }, { k: "shocked_ground", en: "Shocked Ground" },
  { k: "chilled_ground", en: "Chilled Ground" }, { k: "ailment_threshold", en: "Ailment Threshold" },
  { k: "stun_buildup", en: "Stun Buildup" }, { k: "less_armour", en: "Less Armour" },
  { k: "less_evasion", en: "Less Evasion" }, { k: "armor_break", en: "Armour Break" },
  { k: "cooldown_recovery", en: "Less Cooldown Recovery" }, { k: "random_mods", en: "Additional Random Mod" },
  { k: "abyss_invulnerable", en: "Abyssal Invulnerability" },
];

const KEY = "regex.gen";
const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<{
  kind: "vendor" | "waystone"; want: string[]; maxLevel: number | null; avoid: string[]; minQuant: number | null; minPack: number | null;
}>;
const kind = ref<"vendor" | "waystone">(saved.kind ?? "waystone");
const want = ref<string[]>(saved.want ?? ["movement_speed", "max_life", "elemental_res", "sockets"]);
const maxLevel = ref<number | null>(saved.maxLevel ?? null);
const avoid = ref<string[]>(saved.avoid ?? ["no_regen", "minus_max_res"]);
const minQuant = ref<number | null>(saved.minQuant ?? null);
const minPack = ref<number | null>(saved.minPack ?? null);
watch([kind, want, maxLevel, avoid, minQuant, minPack], () => {
  localStorage.setItem(KEY, JSON.stringify({ kind: kind.value, want: want.value, maxLevel: maxLevel.value, avoid: avoid.value, minQuant: minQuant.value, minPack: minPack.value }));
  schedule();
}, { deep: true });

const out = ref<RegexOut | null>(null);
const genErr = ref<string | null>(null);
const busy = ref(false);
const KINDS = [{ id: "waystone", label: "Waystone" }, { id: "vendor", label: "Đồ ở vendor" }];
const num = (v: number | string | null) => (v === null || v === "" || Number.isNaN(Number(v)) ? null : Math.max(0, Math.round(Number(v))));
const flip = (list: string[], k: string) => (list.includes(k) ? list.filter((x) => x !== k) : [...list, k]);
const labelOf = (k: string) => [...VENDOR, ...WAYSTONE].find((x) => x.k === k)?.en ?? k;
// Đổi lựa chọn thì tạo lại ngay (pob2 chạy tại chỗ, không cần mạng).
let timer = 0;
let seq = 0;
function schedule() {
  window.clearTimeout(timer);
  timer = window.setTimeout(() => void generate(), 250);
}
async function generate() {
  const my = ++seq;
  genErr.value = null;
  const none = kind.value === "vendor" ? !want.value.length : !avoid.value.length && !num(minQuant.value) && !num(minPack.value);
  if (none) {
    out.value = null;
    return;
  }
  busy.value = true;
  try {
    const r = await api.regexMake(kind.value === "vendor"
      ? { kind: "vendor", want: want.value, maxLevel: num(maxLevel.value) }
      : { kind: "waystone", avoid: avoid.value, minQuant: num(minQuant.value), minPack: num(minPack.value) });
    if (my !== seq) return;
    out.value = r;
    remember(r.regex);
  } catch (e) {
    if (my !== seq) return;
    out.value = null;
    genErr.value = String(e);
  } finally {
    if (my === seq) busy.value = false;
  }
}
schedule();
onUnmounted(() => window.clearTimeout(timer));

// "starter (movement speed, life, …)" -> nhãn + phần giải thích trong ngoặc
function splitLabel(label: string): { name: string; note: string | null } {
  const m = /^(.*?)\s*\((.*)\)\s*$/.exec(label);
  return m && m[1] ? { name: m[1], note: m[2] } : { name: label, note: null };
}
</script>

<template>
 <!-- Một gốc duy nhất: App ẩn/hiện tab bằng v-show, component nhiều gốc sẽ lọt sang tab khác. -->
 <div class="rx">
  <p class="what">Game có ô tìm ở kho và ở vendor. Dán câu lọc vào đó thì <b>món hợp sáng lên, món khác tối đi</b>, khỏi rê chuột từng món.</p>
  <Notice v-if="pasteErr" kind="error">{{ pasteErr }}</Notice>

  <Segmented v-model="kind" :items="KINDS" label="Lọc gì" />
  <template v-if="kind === 'vendor'">
    <h3>1. Muốn món có gì?</h3>
    <div class="chips">
      <button v-for="v in VENDOR" :key="v.k" type="button" class="chip" :class="{ on: want.includes(v.k) }" :aria-pressed="want.includes(v.k)" @click="want = flip(want, v.k)">{{ v.en }}</button>
    </div>
    <label class="field">Level món tối đa <input v-model="maxLevel" type="number" min="1" max="100" placeholder="—" /></label>
  </template>
  <template v-else>
    <h3>1. Tránh mod nào?</h3>
    <div class="chips">
      <button v-for="v in WAYSTONE" :key="v.k" type="button" class="chip" :class="{ on: avoid.includes(v.k) }" :aria-pressed="avoid.includes(v.k)" @click="avoid = flip(avoid, v.k)">{{ v.en }}</button>
    </div>
    <div class="row2">
      <label class="field">Quant tối thiểu <input v-model="minQuant" type="number" min="0" placeholder="—" /></label>
      <label class="field">Pack size tối thiểu <input v-model="minPack" type="number" min="0" placeholder="—" /></label>
    </div>
  </template>

  <h3>2. {{ kind === "vendor" ? "Mở vendor" : "Mở kho" }} trong game, rồi bấm Dán</h3>
  <Notice v-if="genErr" kind="error">{{ genErr }}</Notice>
  <div v-if="out?.regex" class="go">
    <button type="button" class="primary" :disabled="pasting || busy" @click="paste(out.regex)">
      <Icon :name="pasted === out.regex ? 'check' : 'paste'" :size="16" /> {{ pasted === out.regex ? "Đã dán" : "Dán vào ô tìm" }}
    </button>
    <button type="button" :disabled="busy" @click="copy(out.regex)">{{ copied === out.regex ? "Đã chép" : "Chép" }}</button>
    <code class="rx-code">{{ out.regex }}</code>
  </div>
  <div v-else class="dim">{{ busy ? "Đang tạo câu lọc…" : "Chọn ít nhất một mục ở trên." }}</div>
  <p v-if="out?.regex" class="what">
    {{ kind === "vendor" ? "Món sáng là món có ít nhất một mục đã chọn." : "Waystone sáng là waystone không có mod bạn tránh." }}
    <span v-if="out.omitted.length" class="low">Ô tìm chỉ chứa {{ out.maxChars }} ký tự nên bỏ bớt: {{ out.omitted.map(labelOf).join(", ") }}.</span>
  </p>

  <details v-if="build && (build.regexLines.length || build.vendorRegex)" class="ready">
    <summary>Câu lọc có sẵn của build</summary>
    <div v-for="(r, i) in [...build.regexLines, ...(build.vendorRegex ? [{ label: 'Vendor', pattern: build.vendorRegex }] : [])]" :key="i" class="regex-line">
      <div class="rx-label">{{ splitLabel(r.label).name }} <Hint v-if="splitLabel(r.label).note" :text="splitLabel(r.label).note!" /></div>
      <div class="rx-row">
        <code class="rx-code">{{ r.pattern }}</code>
        <IconBtn :icon="copied === r.pattern ? 'check' : 'copy'" :tip="copied === r.pattern ? 'Đã chép' : 'Chép'" @click="copy(r.pattern)" />
        <IconBtn :icon="pasted === r.pattern ? 'check' : 'paste'" tip="Dán vào ô tìm" :disabled="pasting" @click="paste(r.pattern)" />
      </div>
    </div>
  </details>
 </div>
</template>

<style scoped>
.rx { display: flex; flex-direction: column; align-items: flex-start; gap: var(--s2); }
.what { margin: 0; line-height: 1.45; }
h3 { margin: var(--s2) 0 0; font-size: var(--fs); }
.go { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); }
.go .primary { display: inline-flex; align-items: center; gap: var(--s1); }
.rx-row { display: flex; align-items: center; gap: 6px; }
.rx-code { min-width: 0; word-break: break-all; color: var(--dim); }
.rx-label { display: flex; align-items: center; gap: 6px; }
.chips { display: flex; flex-wrap: wrap; gap: var(--s1); }
.chip { min-height: 28px; padding: 2px 10px; border-radius: var(--rs); background: transparent; color: var(--dim); }
.chip.on { color: var(--text); border-color: var(--gold); }
.field { display: inline-flex; align-items: center; gap: 6px; }
.field input { width: 64px; }
.row2 { display: flex; gap: 12px; align-items: center; flex-wrap: wrap; }
.ready { width: 100%; margin-top: var(--s2); }
</style>
