<script setup lang="ts">
// Một lộ trình craft đã lưu (pob2 tính sẵn hoặc file craft/*.md của build): chi phí, các bước, so với kho, bước kế cho món đang cầm.
import { computed, ref, watch } from "vue";
import { api, fmtNum, type CraftGuide, type Incoming } from "../../api";
import { renderMarkdown } from "../../markdown";
import CurName from "../ui/CurName.vue";
import WarnDot from "../ui/WarnDot.vue";

const props = defineProps<{ guide: CraftGuide; incoming: Incoming | null }>();
const html = computed(() => renderMarkdown(props.guide.markdown));
const nexting = ref(false);
const nextErr = ref<string | null>(null);
const nextResult = ref<any>(null);
let lastSeq = 0;
watch(() => props.guide.id, () => {
  nextSeq++;
  nexting.value = false;
  nextResult.value = null;
  nextErr.value = null;
});

const lastText = ref<string | null>(null);
/** Tăng khi kiểm món khác hoặc đổi hướng dẫn: bỏ kết quả cũ. */
let nextSeq = 0;
async function runNext(text: string) {
  const g = props.guide;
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
const fit = computed(() => props.guide.fit ?? null);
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
const verdictShort = computed(() => {
  const v = g(fit.value, "wealthVerdict");
  return v === "short" ? "chưa đủ" : v ? "đủ vốn" : null;
});
// --- giá poe.ninja (đã tính ở Rust): cột "Thiếu → giá", tổng, vốn quy đổi, kết luận ---
const pricing = computed(() => props.guide.pricing ?? null);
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
  <div class="gv">
    <div v-if="fit" class="sums">
      <span>Chi phí <b>{{ fmtNum(g(fit, "expectedCostEx"), 1) }} Ex</b></span>
      <span v-if="g(fit, 'p80CostEx') != null" title="8 trên 10 lần craft tốn không quá mức này">P80 <b>{{ fmtNum(g(fit, "p80CostEx"), 1) }}</b></span>
      <span v-if="g(fit, 'p95CostEx') != null" title="95 trên 100 lần craft tốn không quá mức này">P95 <b>{{ fmtNum(g(fit, "p95CostEx"), 1) }}</b></span>
      <span v-if="g(fit, 'haveExEquivalent') != null">Kho có <b :class="{ low: wealthState === 'bad' }">{{ fmtNum(noNegZero(g(fit, "haveExEquivalent")), 1) }} Ex</b><span v-if="verdictShort" class="dim">, {{ verdictShort }}</span></span>
      <WarnDot :items="fitWarnings" />
    </div>
    <div v-if="guide.target" class="sums">
      <span class="dim">Mục tiêu</span><span>{{ guide.target.slot }}, {{ guide.target.base }}, ilvl {{ guide.target.ilvl }}</span>
      <b v-for="(m, i) in guide.target.want" :key="'w' + i" class="mod">{{ m }}</b><span v-for="(m, i) in guide.target.flex" :key="'f' + i" class="mod">{{ m }}</span>
    </div>
    <div class="cols">
      <section class="pane">
        <h2>Các bước</h2>
        <div v-if="guide.fitError" class="error">{{ guide.fitError }}</div>
        <div v-else-if="!steps.length" class="dim">Hướng dẫn này chưa ghi các bước.</div>
        <ol v-else>
          <li v-for="(s, i) in steps" :key="i">
            <span class="dim">{{ i + 1 }}</span>
            <div><template v-for="(u, j) in s.uses ?? []" :key="j"><span v-if="j" class="dim"> + </span><CurName :name="u" /></template><div class="dim">{{ s.goal }}</div></div>
            <b :class="{ low: (s.probability ?? 0) * 100 < 10 }">{{ fmtNum((s.probability ?? 0) * 100, 1) }}%</b>
          </li>
        </ol>
      </section>
      <section class="pane">
        <h2>Bước kế tiếp</h2>
        <div v-if="!guide.target" class="dim">Hướng dẫn này chưa ghi món mục tiêu nên chưa kiểm được món đang craft.</div>
        <template v-else>
          <div class="ln"><button type="button" class="primary" :disabled="nexting" title="Ctrl+C món trong game trước. Hoặc đang ở trang này, rê chuột vào món rồi bấm phím Kiểm giá." @click="readClip">{{ nexting ? "Đang tính…" : "Kiểm món đang craft" }}</button></div>
          <div v-if="nextErr" class="error">{{ nextErr }}</div>
          <template v-if="nextSummary">
            <b>{{ nextSummary.verdict }}</b>
            <div v-if="nextSummary.route" class="dim">P50 {{ fmtNum(nextSummary.route.p50CostEx, 1) }} Ex, P80 {{ fmtNum(nextSummary.route.p80CostEx, 1) }} Ex, khoảng {{ fmtNum(nextSummary.route.expectedClicks, 0) }} lần bấm</div>
            <ol>
              <li v-for="(s, i) in nextSummary.steps" :key="s.i">
                <span class="dim">{{ i + 1 }}</span>
                <div><CurName :name="s.action" /><div class="dim">{{ s.goal }}<template v-if="s.onMiss">. Nếu hỏng: {{ s.onMiss }}</template></div></div>
                <b v-if="s.p !== null" :class="{ low: s.p < 10 }" :title="s.unmeasured ? 'Xác suất ước tính' : undefined">{{ s.p }}%</b>
              </li>
            </ol>
          </template>
          <table v-else-if="nextScalars.length" class="dt"><tbody><tr v-for="[k, v] in nextScalars" :key="k"><td class="dim">{{ k }}</td><td>{{ v }}</td></tr></tbody></table>
        </template>
      </section>
    </div>
    <section v-if="fit && needs.length" class="pane">
      <h2>Theo kho</h2>
      <table class="dt">
        <thead><tr><th>Tên</th><th class="n">Cần</th><th class="n">Có</th><th class="n">Trạng thái</th><th v-if="pricing" class="n" title="Số thiếu × giá poe.ninja đã lưu">Mua thêm</th></tr></thead>
        <tbody>
          <tr v-for="(n, i) in needs" :key="i">
            <td class="w"><CurName :name="n.name" /></td><td class="n">{{ fmtNum(g(n, "needExpected"), 1) }}</td><td class="n">{{ n.have ?? 0 }}</td>
            <td class="n" :class="n.status === 'missing' ? 'low' : n.status === 'enough' ? 'ok' : 'draft'">{{ statusLabel[n.status] ?? n.status }}{{ n.missing ? ` ${n.missing}` : "" }}</td>
            <td v-if="pricing" class="n">{{ !n.missing ? "" : priceByName.get(n.name)?.costEx != null ? `${fmtNum(priceByName.get(n.name)!.costEx, 1)} Ex` : "chưa có giá" }}</td>
          </tr>
          <tr v-if="pricing && pricing.rows.length">
            <td colspan="4"><b>Cần mua thêm</b><span v-if="pricing.unpriced.length" class="dim"> (chưa tính: {{ pricing.unpriced.join(", ") }})</span></td>
            <td class="n"><b>{{ fmtNum(pricing.buyEx, 1) }} Ex</b></td>
          </tr>
        </tbody>
      </table>
      <div v-if="pricing" class="dim">Cả kho đổi ra {{ fmtNum(pricing.capitalEx, 1) }} Ex: <span :class="capitalTone">{{ capitalLabel }}</span><template v-if="pricing.conclusion">. {{ pricing.conclusion }}</template></div>
    </section>
    <details v-if="guide.markdown.trim()" class="pane"><summary>Hướng dẫn đầy đủ</summary><div class="md" v-html="html"></div></details>
  </div>
</template>

<style scoped>
.gv { display: flex; flex-direction: column; gap: var(--s3); }
.cols { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); align-items: start; gap: var(--s3); }
.mod { color: var(--mod); }
ol { margin: var(--s1) 0 0; padding: 0; list-style: none; }
li { display: grid; grid-template-columns: 16px minmax(0, 1fr) auto; gap: var(--s2); padding: var(--s1) 0; border-top: 1px solid var(--border-faint); }
.ln { margin: var(--s2) 0; }
.w { width: 100%; }
.bad { color: var(--warn); }
.good { color: var(--ok); }
.mid { color: var(--amber); }
</style>
