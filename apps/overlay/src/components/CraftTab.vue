<script setup lang="ts">
import Icon from "./icons/Icon.vue";
import { computed, onMounted, ref, watch } from "vue";
import { api, fmtNum, type ClipRead, type CraftGuide, type Incoming } from "../api";
import { renderMarkdown } from "../markdown";
import Panel from "./ui/Panel.vue";
import Pill from "./ui/Pill.vue";
import Hint from "./ui/Hint.vue";
import IconBtn from "./ui/IconBtn.vue";
import Empty from "./ui/Empty.vue";
import WarnDot from "./ui/WarnDot.vue";
import StatTile from "./stats/StatTile.vue";
import FreeCraft from "./craft/FreeCraft.vue";
import CurName from "./ui/CurName.vue";

const props = defineProps<{ incoming: Incoming | null; active?: boolean }>();
const emit = defineEmits<{ (e: "ready", v: boolean): void; (e: "clip", r: ClipRead): void }>();

const guides = ref<CraftGuide[]>([]);
const selectedId = ref<string | null>(localStorage.getItem("craftGuide"));
const err = ref<string | null>(null);
const loading = ref(false);
const nexting = ref(false);
const nextErr = ref<string | null>(null);
const nextResult = ref<any>(null);
let lastSeq = 0;

const selected = computed(() => guides.value.find((g) => g.id === selectedId.value) ?? null);
const html = computed(() => (selected.value ? renderMarkdown(selected.value.markdown) : ""));

async function load() {
  loading.value = true;
  err.value = null;
  try {
    guides.value = await api.listCrafts();
    if (!guides.value.some((g) => g.id === selectedId.value)) selectedId.value = guides.value[0]?.id ?? null;
  } catch (e) {
    err.value = String(e);
  } finally {
    loading.value = false;
  }
}
const creating = ref(false);
async function onSaved(id: string) {
  selectedId.value = id;
  await load();
}
onMounted(load);
watch(() => props.active, (v) => { if (v) load(); });

watch(selectedId, (v) => {
  nextSeq++;
  nexting.value = false;
  if (v) localStorage.setItem("craftGuide", v);
  nextResult.value = null;
  nextErr.value = null;
});
watch(
  () => !!selected.value?.target,
  (v) => emit("ready", v),
  { immediate: true },
);

const lastText = ref<string | null>(null);
/** Tăng khi kiểm món khác hoặc đổi hướng dẫn: bỏ kết quả cũ. */
let nextSeq = 0;
async function runNext(text: string) {
  const g = selected.value;
  if (!g) return;
  const my = ++nextSeq;
  lastText.value = text;
  nexting.value = true;
  nextErr.value = null;
  nextResult.value = null;
  try {
    const r = await api.craftNext(g.id, text);
    if (my === nextSeq) nextResult.value = r;
  } catch (e) {
    if (my === nextSeq) nextErr.value = String(e);
  } finally {
    if (my === nextSeq) nexting.value = false;
  }
}

watch(
  () => props.incoming,
  (inc) => {
    if (!inc || inc.target !== "craft" || inc.seq === lastSeq) return;
    lastSeq = inc.seq;
    if (!inc.item) {
      nextErr.value = inc.error ?? "Không đọc được món đồ từ text đã copy.";
      return;
    }
    void runNext(inc.text);
  },
  { immediate: true },
);

async function readClip() {
  nextErr.value = null;
  try {
    const r = await api.readClipboardOnce();
    if (!r.item) {
      nextErr.value = r.error ?? "Clipboard không có món đồ hợp lệ.";
      return;
    }
    await runNext(r.text);
  } catch (e) {
    nextErr.value = String(e);
  }
}

// --- fit: đọc mềm, chấp nhận cả camelCase lẫn snake_case ---
function g(o: any, camel: string): any {
  if (!o) return undefined;
  if (o[camel] !== undefined) return o[camel];
  const snake = camel.replace(/[A-Z]/g, (c) => "_" + c.toLowerCase());
  return o[snake];
}
const fit = computed(() => selected.value?.fit ?? null);
const needs = computed<any[]>(() => g(fit.value, "needs") ?? []);
const steps = computed<any[]>(() => g(fit.value, "steps") ?? []);
// pob2 đôi khi trả cảnh báo tiếng Trung; đổi các mẫu đã biết sang tiếng Việt, còn lại giữ nguyên.
function friendlyWarning(w: string): string {
  if (/confidence=unmeasured/.test(w)) {
    const base = w.match(/`([^`]+)`/)?.[1]?.replace(/_/g, " ");
    return `Trọng số mod${base ? ` của base ${base}` : ""} chưa được đo trong 1.0 — xác suất và chi phí là ước tính.`;
  }
  return w;
}
const fitWarnings = computed<string[]>(() => (g(fit.value, "warnings") ?? []).map(friendlyWarning));
/** -0.0 (pob2 trả âm rất nhỏ) → 0 để khỏi hiện "-0 ex". */
const noNegZero = (v: number | null | undefined) => (v != null && Math.abs(v) < 0.05 ? 0 : v);
const statusLabel: Record<string, string> = { enough: "đủ", if_lucky: "đủ nếu may", missing: "thiếu" };
const wealthState = computed<"ok" | "bad" | undefined>(() => {
  const v = g(fit.value, "wealthVerdict");
  return v ? (v === "short" ? "bad" : "ok") : undefined;
});
const costSub = computed(() => {
  const a = g(fit.value, "p80CostEx"), b = g(fit.value, "p95CostEx");
  const parts: string[] = [];
  if (a != null) parts.push(`P80 ${fmtNum(a, 1)}`);
  if (b != null) parts.push(`P95 ${fmtNum(b, 1)}`);
  return parts.join(" · ") || null;
});
const verdictShort = computed(() => {
  const v = g(fit.value, "wealthVerdict");
  return v === "short" ? "chưa đủ" : v ? "đủ vốn" : null;
});
// --- giá poe.ninja (đã tính ở Rust): cột "Thiếu → giá", tổng, vốn quy đổi, kết luận ---
const pricing = computed(() => selected.value?.pricing ?? null);
const priceByName = computed(() => new Map((pricing.value?.rows ?? []).map((r) => [r.name, r])));
const capitalLabel = computed(() => {
  const p = pricing.value;
  if (!p) return null;
  if (p.capitalVerdict === "short") return `thiếu ${fmtNum(p.shortEx ?? 0, 1)} Ex`;
  return p.capitalVerdict === "enough" ? "đủ" : "đủ nếu may";
});
const capitalTone = computed(() => {
  const v = pricing.value?.capitalVerdict;
  return v === "short" ? "bad" : v === "enough" ? "good" : "mid";
});
const MD_KEY = "craft.mdOpen";
const mdOpen = ref(localStorage.getItem(MD_KEY) === "1");
watch(mdOpen, (v) => localStorage.setItem(MD_KEY, v ? "1" : "0"));

// --- craft_next: tóm tắt từ output `pob2 craft next-v2` (verdict, recommendedProfile, routes[].policySteps[]) ---
const VERDICT_VI: Record<string, string> = {
  stop_loss_restart: "Dừng lỗ — món này không nên craft tiếp, làm lại từ base trắng mới.",
  continue: "Tiếp tục craft theo bước dưới.",
  done: "Món đã đạt mục tiêu.",
};
// pob2 trả một số chuỗi tiếng Trung; đổi các cụm đã biết, phần còn lại giữ nguyên.
function vi(s: unknown): string {
  return String(s ?? "")
    .replace("确定性推进（无失手分支）", "chắc chắn (không có nhánh hỏng)")
    .replace("止损重开（换白底重新起手）", "dừng lỗ, làm lại từ base trắng")
    .replace("推进稀有度/锁词检查点", "nâng độ hiếm / mốc khoá mod")
    .replace("其他失手分支见下方决策树", "nhánh hỏng khác: xem JSON")
    .replace(/抢救\(([^)]*)\)/g, "cứu ($1)")
    .replace(/；/g, "; ");
}
const nextSummary = computed(() => {
  const r = nextResult.value;
  if (!r || typeof r !== "object" || !Array.isArray(r.routes)) return null;
  const route = r.routes.find((x: any) => x.profileId === r.recommendedProfile) ?? r.routes[0];
  return {
    verdict: VERDICT_VI[r.verdict] ?? r.verdict,
    feasible: r.feasible,
    route,
    steps: (route?.policySteps ?? []).map((s: any) => ({
      i: s.stepIndex,
      stage: s.stage,
      action: s.action,
      goal: vi(s.goal),
      p: typeof s.hitProbability === "number" ? Math.round(s.hitProbability * 1000) / 10 : null,
      cost: s.stepCostEx,
      onMiss: vi(s.onMiss),
      unmeasured: s.weightConfidence === "unmeasured",
    })),
  };
});
// --- craft_next: hiện các trường vô hướng ở top-level (dạng output do pob2 quyết định) ---
const nextScalars = computed(() => {
  const r = nextResult.value;
  if (!r || typeof r !== "object") return [];
  return Object.entries(r).filter(([, v]) => v !== null && typeof v !== "object");
});
</script>

<template>
  <div class="craft">
    <div class="topline">
      <select v-if="guides.length" v-model="selectedId">
        <option :value="null" disabled>Chọn hướng dẫn...</option>
        <option v-for="gd in guides" :key="gd.id" :value="gd.id">{{ gd.title || gd.id }}</option>
      </select>
      <IconBtn icon="refresh" tip="Tải lại danh sách" :disabled="loading" @click="load" />
      <button v-if="!creating" title="Tự chọn ô, base và mod rồi tìm lộ trình" @click="creating = true">Mới</button>
    </div>
    <FreeCraft v-if="creating" @close="creating = false" @saved="onSaved" />
    <div v-if="err" class="error">{{ err }}</div>
    <Empty v-if="!creating && !loading && !guides.length && !err" icon="hammer" text="Chưa có hướng dẫn craft">
      <span class="dim small">Bấm "Mới" để tự chọn đồ và mod, hoặc thêm file vào thư mục craft/*.md của build.</span>
    </Empty>

    <template v-if="selected && !creating">
      <div v-if="fit" class="tiles">
        <StatTile
          label="Chi phí" :vi="null" :value="`${fmtNum(g(fit, 'expectedCostEx'), 1)} ex`"
          :sub="costSub" :sub-vi="null"
        />
        <div v-if="g(fit, 'haveExEquivalent') != null">
          <StatTile
            label="Kho có" :vi="null"
            :value="`${fmtNum(noNegZero(g(fit, 'haveExEquivalent')), 1)} ex`" :sub="verdictShort" :sub-vi="null" :sub-tone="wealthState === 'bad' ? 'warn' : null"
          />
        </div>
      </div>

      <Panel title="Mục tiêu">
        <template #head><WarnDot :items="fitWarnings" /></template>
        <template v-if="selected.target">
          <div class="tline">{{ selected.target.slot }} · {{ selected.target.base }} · ilvl {{ selected.target.ilvl }}</div>
          <div class="chips">
            <Pill v-for="(m, i) in selected.target.want" :key="'w' + i"><i class="dot" />{{ m }}</Pill>
            <Pill v-for="(m, i) in selected.target.flex" :key="'f' + i">{{ m }}</Pill>
          </div>
        </template>
        <div v-else class="dim small">Chưa có món mục tiêu <Hint text="Hướng dẫn này chưa ghi món mục tiêu nên chưa kiểm được món đang craft." /></div>
      </Panel>

      <Panel title="Các bước">
        <div v-if="selected.fitError" class="error">{{ selected.fitError }}</div>
        <div v-else-if="!fit" class="dim small">
          Chưa có các bước <Hint text="Hướng dẫn này chưa ghi các bước nên chưa có sơ đồ và so với kho." />
        </div>
        <div v-else-if="steps.length" class="flow">
          <template v-for="(s, i) in steps" :key="i">
            <div v-if="i" class="arrow">↓</div>
            <div class="step">
              <div class="chips"><template v-for="(u, j) in s.uses ?? []" :key="j"><span v-if="j" class="dim">+</span><CurName :name="u" /></template></div>
              <div class="goal">→ {{ s.goal }}
                <b :class="{ low: (s.probability ?? 0) * 100 < 10 }">{{ fmtNum((s.probability ?? 0) * 100, 1) }}%</b>
              </div>
            </div>
          </template>
        </div>
      </Panel>

      <Panel v-if="fit && needs.length" title="Theo kho">
        <table class="needs">
          <tr class="nh">
            <td>Tên</td><td>Cần</td><td>Có</td><td></td>
            <td v-if="pricing">Thiếu → giá <Hint text="Số thiếu × giá poe.ninja (đã lưu), quy ra Exalted." /></td>
          </tr>
          <tr v-for="(n, i) in needs" :key="i">
            <td><CurName :name="n.name" /></td>
            <td>{{ fmtNum(g(n, "needExpected"), 1) }}</td>
            <td>{{ n.have ?? 0 }}</td>
            <td :class="n.status === 'missing' ? 'bad' : n.status === 'enough' ? 'good' : 'mid'">
              {{ statusLabel[n.status] ?? n.status }}<template v-if="n.missing"> +{{ n.missing }}</template>
            </td>
            <td v-if="pricing" class="num">
              <template v-if="!n.missing" />
              <template v-else-if="priceByName.get(n.name)?.costEx != null">{{ fmtNum(priceByName.get(n.name)!.costEx, 1) }} ex</template>
              <span v-else class="dim">chưa có giá</span>
            </td>
          </tr>
          <tr v-if="pricing && pricing.rows.length" class="total">
            <td colspan="4">Cần mua thêm</td>
            <td class="num">
              ≈ {{ fmtNum(pricing.buyEx, 1) }} Ex<template v-if="pricing.buyDiv != null"> (≈ {{ fmtNum(pricing.buyDiv, 2) }} Div)</template>
              <Hint v-if="pricing.unpriced.length" :text="`Chưa tính (chưa có giá): ${pricing.unpriced.join(', ')}`" />
            </td>
          </tr>
        </table>
        <div v-if="pricing" class="dim small pline">
          Vốn quy đổi (cả kho): {{ fmtNum(pricing.capitalEx, 1) }} Ex ·
          <b :class="capitalTone">{{ capitalLabel }}</b>
          <Hint :text="`Toàn bộ currency trong kho theo giá poe.ninja${pricing.capitalUnpriced.length ? '; chưa tính (chưa có giá): ' + pricing.capitalUnpriced.join(', ') : ''}. So với chi phí P50/P80 của lộ trình.`" />
        </div>
        <div v-if="pricing?.conclusion" class="concl">{{ pricing.conclusion }}</div>
        <div v-if="pricing && pricing.rows.length" class="dim small pline">
          Cách mua: đổi ở Currency Exchange theo tỉ giá poe.ninja, gom mua một lần. App không tự mua.
          <Hint text="Gợi ý: số lượng gom = số thiếu × (P80 / P50) để dư phòng may rủi. Đổi trong game, không do app thực hiện." />
        </div>
      </Panel>

      <a class="link small mdh" role="button" tabindex="0" @click="mdOpen = !mdOpen"><Icon :name="mdOpen ? 'chevron-down' : 'chevron-right'" :size="14" /> Hướng dẫn đầy đủ</a>
      <div v-if="mdOpen" class="md" v-html="html"></div>

      <Panel title="Bước kế tiếp">
        <Empty v-if="!selected.target" icon="info" text="Chưa có món mục tiêu" />
        <template v-else>
          <div class="row">
            <button class="primary" :disabled="nexting" @click="readClip">Kiểm món đang craft</button>
            <Hint text="Hoặc đang ở trang này, rê chuột vào món rồi bấm phím Kiểm giá." />
            <IconBtn v-if="lastText" icon="hammer" tip="Mở món này trên Craft of Exile (trình duyệt)" @click="api.openCraftOfExile(lastText).catch((e) => (nextErr = String(e)))" />
          </div>
          <div v-if="nexting" class="dim small">Đang tính bằng pob2… (có thể mất vài giây)</div>
          <div v-if="nextErr" class="error">{{ nextErr }}</div>
          <div v-if="nextResult">
            <template v-if="nextSummary">
              <div class="verdict">{{ nextSummary.verdict }}</div>
              <div v-if="nextSummary.route" class="dim small">
                {{ nextSummary.route.profileId }} · kỳ vọng {{ fmtNum(nextSummary.route.expectedCostEx, 1) }} ex ·
                P50 {{ fmtNum(nextSummary.route.p50CostEx, 1) }} · P80 {{ fmtNum(nextSummary.route.p80CostEx, 1) }} ex ·
                ~{{ fmtNum(nextSummary.route.expectedClicks, 0) }} lần bấm
              </div>
              <div class="flow">
                <template v-for="(s, i) in nextSummary.steps" :key="s.i">
                  <div v-if="i" class="arrow">↓</div>
                  <div class="step">
                    <div><b><CurName :name="s.action" /></b> <span class="dim small">{{ s.stage }}</span></div>
                    <div class="goal">→ {{ s.goal }}
                      <b v-if="s.p !== null" :class="{ low: s.p < 10 }">{{ s.p }}%</b>
                      <span v-if="s.cost != null" class="dim small"> · {{ fmtNum(s.cost, 2) }} ex</span>
                      <Pill v-if="s.unmeasured" color="var(--warn)" title="Xác suất ước tính">ước tính</Pill>
                    </div>
                    <div class="dim small">Nếu hỏng: {{ s.onMiss }}</div>
                  </div>
                </template>
              </div>
            </template>
            <table v-else-if="nextScalars.length">
              <tr v-for="[k, v] in nextScalars" :key="k"><td class="dim">{{ k }}</td><td>{{ v }}</td></tr>
            </table>
            <details>
              <summary>JSON đầy đủ</summary>
              <pre>{{ JSON.stringify(nextResult, null, 2) }}</pre>
            </details>
          </div>
        </template>
      </Panel>
    </template>
  </div>
</template>

<style scoped>
.topline { display: flex; align-items: center; gap: 6px; margin-bottom: 8px; }
.topline select { flex: 1; min-width: 0; }
.tiles { display: grid; grid-template-columns: repeat(2, 1fr); gap: 6px; margin-bottom: 8px; }
.tline { margin-bottom: 4px; }
.chips { display: flex; flex-wrap: wrap; gap: 4px; }
.flow { display: flex; flex-direction: column; align-items: stretch; }
.step { border: 1px solid var(--border-soft); border-radius: 8px; padding: 6px 8px; display: flex; flex-direction: column; gap: 3px; background: var(--bg-raise); }
.arrow { text-align: center; color: var(--dim); line-height: 1.2; }
.dot { display: inline-block; width: 6px; height: 6px; border-radius: 50%; background: var(--ok); margin-right: 5px; vertical-align: middle; }
.craft :deep(.pnl) { background: #1c1b19; border-radius: 10px; margin: 8px 0; }
.craft :deep(.pnl header) { background: transparent; border-bottom: 0; color: var(--text); font-size: var(--fs-m); font-weight: 600; padding: 8px 12px 0; }
.craft :deep(.pnl .pbody) { padding: 6px 12px 10px; }
.chips :deep(.pill) { color: var(--text); border-color: var(--border-soft); background: #262522; }
.needs td { padding: 3px 6px; }
.needs .nh td { font-size: var(--fs-s); color: var(--dim); }
.mdh { color: var(--dim); }
.goal b.low, .low { color: var(--warn); }
.needs { width: 100%; }
.good { color: var(--ok); }
.bad { color: var(--warn); }
.mid { color: var(--amber); }
.num { text-align: right; white-space: nowrap; }
.needs .total td { border-top: 1px solid var(--border-soft); font-weight: 600; }
.pline { margin-top: 6px; }
.concl { margin-top: 6px; font-weight: 600; }
.mdh { display: block; margin: 6px 0; }
.verdict { font-weight: 600; font-size: 1.1em; margin-bottom: 4px; }
.small { font-size: var(--fs-s); }
</style>
