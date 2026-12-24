<script setup lang="ts">
import { isEn } from "../../i18n";
// Phần thưởng theo vùng hiện tại (Client.txt): vùng này, rồi 3 vùng có thưởng kế tiếp (gập sẵn).
// Chỉ liệt kê: nhãn thưởng, vùng, cách lấy rút gọn (phần trước "→" của bước).
import { computed } from "vue";
import { campaign, type AreaRef, type Reward, type RewardKind } from "../../campaign";

const props = defineProps<{ at: AreaRef | null; compact?: boolean }>();
const AHEAD = 3;

const KIND_COLOR: Record<RewardKind, string> = {
  passive: "var(--k-passive)", spirit: "var(--k-spirit)", resist: "var(--k-resist)",
  gem: "var(--k-gem)", ascendancy: "var(--k-ascendancy)", other: "var(--k-other)",
};

interface Row { id: string; area: string; here: boolean; how: string; rewards: Reward[] }

/** "Giết Beira of the Rotten Pack → +10% kháng lạnh" → "Giết Beira of the Rotten Pack". */
const howOf = (step: string) => step.split("→")[0].replace(/^\((?:Tuỳ chọn|Optional)[^)]*\)\s*/i, "").trim();

const rows = computed<Row[]>(() => {
  const at = props.at;
  if (!at) return [];
  const out: Row[] = [];
  let seen = 0;
  for (let ai = at.actIndex; ai < campaign.acts.length && seen <= AHEAD; ai++) {
    const areas = campaign.acts[ai].areas;
    for (let zi = ai === at.actIndex ? at.areaIndex : 0; zi < areas.length && seen <= AHEAD; zi++) {
      const a = areas[zi];
      if (!a.rewards.length) continue;
      const here = ai === at.actIndex && zi === at.areaIndex;
      const step = a.steps.find((s) => s.includes("→")) ?? a.steps[0] ?? "";
      out.push({ id: `${a.id ?? a.name}`, area: a.name, here, how: howOf(step), rewards: a.rewards });
      seen++;
    }
  }
  return out;
});
/** Chế độ chữ: 3 dòng đầu. */
const shown = computed(() => (props.compact ? rows.value.slice(0, 3) : rows.value));
/** Bản đầy đủ: thưởng vùng này tách khỏi các vùng sau (gập sẵn). Bản chữ: một khối. */
const groups = computed(() => {
  const list = props.compact
    ? [{ later: false, rows: shown.value }]
    : [{ later: false, rows: shown.value.filter((r) => r.here) }, { later: true, rows: shown.value.filter((r) => !r.here) }];
  return list.filter((g) => g.rows.length);
});
</script>

<template>
  <div v-if="shown.length" class="rc" :class="{ compact }">
    <component :is="g.later ? 'details' : 'div'" v-for="g in groups" :key="String(g.later)">
      <summary v-if="g.later">Thưởng các vùng sau ({{ g.rows.length }})</summary>
      <div v-for="r in g.rows" :key="r.id" class="rc-row" :class="{ here: r.here }">
        <span class="rc-rew">
          <span v-for="(w, i) in r.rewards" :key="i" class="rc-pill" :title="isEn() ? undefined : w.vi">
            <span class="dot" :style="{ background: KIND_COLOR[w.kind] }" />{{ w.label }}
          </span>
        </span>
        <span class="rc-how"><b>{{ r.area }}</b><template v-if="r.how"> · {{ r.how }}</template></span>
      </div>
    </component>
  </div>
</template>

<style scoped>
.rc { margin: 8px 0; padding: 6px 10px; background: #1c1b19; border: 1px solid var(--border-soft); border-radius: 10px; font-size: var(--fs-m); }
.rc-row { display: flex; flex-direction: column; gap: 2px; padding: 4px 0; }
.rc-row + .rc-row { border-top: 1px solid var(--border-faint); }
summary { min-height: 28px; line-height: 28px; cursor: pointer; color: var(--dim); }
.rc-rew { display: flex; flex-wrap: wrap; gap: 4px 10px; color: var(--text); font-weight: 600; }
.rc-pill { display: inline-flex; align-items: center; gap: 5px; }
.dot { width: 6px; height: 6px; border-radius: 50%; flex: none; }
.rc-how { color: var(--dim); font-size: var(--fs-s); }
.rc-how b { color: var(--text); font-weight: 500; }
.rc-row.here .rc-how b { color: var(--ok); }
.rc.compact { background: transparent; border: none; padding: 0 4px; margin: 2px 0; }
.rc.compact .rc-row { padding: 1px 0; }
.rc.compact .rc-row + .rc-row { border-top: none; }
</style>
