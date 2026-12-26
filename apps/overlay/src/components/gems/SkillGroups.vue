<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { GemRef, SkillGroup } from "../../api";
import { gemColors, gemInfo } from "../../gems";
import Pill from "../ui/Pill.vue";
import Tip from "../ui/Tip.vue";
import { gemVi, tagTerms } from "../../terms";
import GemDetail from "./GemDetail.vue";
import GemIcon from "./GemIcon.vue";

import { spiritBar } from "../../meters";
import Meter from "../stats/Meter.vue";

const props = defineProps<{
  groups: SkillGroup[]; spiritFree?: number | null; spiritTotal?: number | null; mainSkill?: string | null;
  /** Gem nhân vật chưa có, dạng "nhóm:vị trí" (`missingGems`). */
  missing?: Set<string> | null;
}>();
const lacks = (i: number, v: View, g: GemRef) => !!props.missing?.has(`${i}:${v.g.gems.indexOf(g)}`);

interface View {
  g: SkillGroup;
  main: GemRef | null;
  supports: GemRef[];
  isMain: boolean;
}

/** Gem đang mở chỉ số: "<nhóm>:<vị trí>", gem chính ở vị trí -1. */
const open = ref<string | null>(null);
const toggle = (k: string) => { open.value = open.value === k ? null : k; };
watch(() => JSON.stringify(props.groups), () => { open.value = null; });
function opened(v: View, i: number): GemRef | null {
  const [g, j] = (open.value ?? "").split(":").map(Number);
  return g !== i || !open.value ? null : j < 0 ? v.main : (v.supports[j] ?? null);
}

const isSupport = (g: GemRef) => gemInfo(g.name)?.support ?? false;

const views = computed<View[]>(() => {
  let marked = false;
  return props.groups.map((g) => {
    const main = g.gems.find((x) => !isSupport(x)) ?? null;
    const supports = g.gems.filter((x) => x !== main);
    const isMain =
      !marked && !!props.mainSkill && g.gems.some((x) => x.name.toLowerCase() === props.mainSkill!.toLowerCase());
    if (isMain) marked = true;
    return { g, main, supports, isMain };
  });
});

function color(g: GemRef | null): string {
  const i = g && gemInfo(g.name);
  return i ? gemColors(i)[0] : "var(--text)";
}
function stat(g: GemRef): string {
  return [g.level != null ? `Lv ${g.level}` : "", g.quality ? `Q ${g.quality}%` : ""].filter(Boolean).join(" · ");
}
// "level / quality" gọn cho đầu thẻ
function lq(g: GemRef): string {
  return [g.level != null ? String(g.level) : "", g.quality ? `${g.quality}%` : ""].filter(Boolean).join(" / ");
}
function isTrigger(v: View): boolean {
  const tags = gemInfo(v.main?.name ?? "")?.tags ?? "";
  return /trigger/i.test(tags) || /trigger/i.test(v.g.label ?? "") || /^(trigger|cast on)\b/i.test(v.main?.name ?? "");
}
function tags(g: GemRef): string {
  return tagTerms(gemInfo(g.name)?.tags).map((t) => (t.vi ? `${t.en} (${t.vi})` : t.en)).join(", ");
}
const persistent = (g: GemRef) => { const i = gemInfo(g.name); return !!i?.persistent && !i.support; };
</script>

<template>
  <div class="sg">
    <div v-if="spiritTotal != null && spiritFree != null" class="sg-top">
      <div v-if="spiritTotal != null" class="meters"><Meter v-bind="spiritBar(spiritTotal, spiritFree)" /></div>
    </div>
    <div v-else-if="spiritFree != null" class="sg-top"><Pill color="var(--k-spirit)">Spirit dư: {{ spiritFree }}</Pill></div>
    <div class="sg-grid">
      <template v-for="(v, i) in views" :key="i">
      <div class="sg-card" :class="{ off: !v.g.enabled }">
        <Tip v-if="v.main" class="sg-tipwrap" :disabled="open === `${i}:-1`">
          <button type="button" class="sg-b sg-head" :class="{ off: !v.main.enabled }" :aria-expanded="open === `${i}:-1`" @click="toggle(`${i}:-1`)">
            <GemIcon :name="v.main.name" :size="24" />
            <span class="sg-name" :style="{ color: color(v.main) }" :class="{ strike: !v.main.enabled }">{{ v.main.name }}</span>
            <span v-if="lacks(i, v, v.main)" class="sg-no">thiếu</span>
            <span v-if="lq(v.main)" class="sg-lq">{{ lq(v.main) }}</span>
          </button>
          <template #tip>
            <div class="sg-tt">
              <b>{{ v.main.name }}</b>
              <div v-if="gemVi(v.main.name)">{{ gemVi(v.main.name) }}</div>
              <div v-if="stat(v.main)" class="dim">{{ stat(v.main) }}</div>
              <div v-if="tags(v.main)" class="dim">{{ tags(v.main) }}</div>
            </div>
          </template>
        </Tip>
        <div v-if="v.main && (v.isMain || persistent(v.main) || isTrigger(v) || v.g.label)" class="sg-meta">
          <Pill v-if="v.isMain" color="var(--gold)">Main Skill</Pill>
          <Pill v-if="persistent(v.main)" color="var(--k-spirit)">Spirit</Pill>
          <span v-if="isTrigger(v)" class="sg-trig" title="Gem có tag Trigger (dữ liệu gem PoB2)">(trigger)</span>
          <span v-if="v.g.label" class="dim">{{ v.g.label }}</span>
        </div>
        <div v-if="v.supports.length" class="sg-sup">
          <Tip v-for="(s, j) in v.supports" :key="j" class="sg-tipwrap" :disabled="open === `${i}:${j}`">
            <button type="button" class="sg-b sg-s" :class="{ off: !s.enabled }" :aria-expanded="open === `${i}:${j}`" @click="toggle(`${i}:${j}`)">
              <GemIcon :name="s.name" :size="16" :support="isSupport(s) ? true : undefined" />
              <span class="sg-sn" :class="{ strike: !s.enabled }">{{ s.name }}</span>
              <span v-if="lacks(i, v, s)" class="sg-no">thiếu</span>
              <span v-if="persistent(s)" class="sg-sp">Spirit</span>
            </button>
            <template #tip>
              <div class="sg-tt">
                <b>{{ s.name }}</b>
                <div v-if="gemVi(s.name)">{{ gemVi(s.name) }}</div>
                <div v-if="stat(s)" class="dim">{{ stat(s) }}</div>
                <div v-if="tags(s)" class="dim">{{ tags(s) }}</div>
              </div>
            </template>
          </Tip>
        </div>
      </div>
      <GemDetail v-if="opened(v, i)" class="sg-det" :name="opened(v, i)!.name" :level="opened(v, i)!.level" @close="open = null" />
      </template>
    </div>
  </div>
</template>

<style scoped>
.sg { display: flex; flex-direction: column; gap: 8px; }
.sg-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(210px, 1fr)); gap: 8px; align-items: start; }
.sg-card { background: var(--cut); border: 1px solid var(--border-soft); border-radius: var(--radius); padding: 8px 10px; min-width: 0; }
.sg-card.off, .off { opacity: 0.4; }
.sg-det { grid-column: 1 / -1; }
.sg-b { width: 100%; min-height: 28px; padding: 0; border: 0; background: none; color: inherit; font: inherit; text-align: left; cursor: pointer; }
.sg-b:hover .sg-sn, .sg-b[aria-expanded="true"] .sg-sn { color: var(--text); }
.sg-b:hover .sg-name, .sg-b:hover .sg-sn { text-decoration: underline dotted; text-underline-offset: 3px; }
.sg-tipwrap { display: block; min-width: 0; }
.sg-head { display: flex; flex-wrap: wrap; gap: 2px 6px; align-items: center; min-width: 0; }
.sg-name { font-weight: 600; font-size: var(--fs); min-width: min-content; flex: 1 1 96px; line-height: 1.2; }
.sg-lq { margin-left: auto; font-size: var(--fs); color: var(--dim); white-space: nowrap; }
.sg-meta { display: flex; flex-wrap: wrap; gap: 4px 6px; align-items: center; margin-top: 4px; font-size: var(--fs); }
.sg-trig { font-style: italic; color: var(--dim); }
.strike { text-decoration: line-through; }
.sg-sup { display: flex; flex-direction: column; margin-top: 8px; padding-top: 6px; border-top: 1px solid var(--border-soft); }
.sg-s { display: flex; align-items: center; gap: 6px; min-width: 0; }
.sg-sn { font-size: var(--fs); line-height: 1.2; padding: 3px 0; color: var(--dim); min-width: min-content; }
.sg-sp { font-size: var(--fs); color: var(--k-spirit); margin-left: auto; }
.sg-no { flex: none; font-size: var(--fs); color: var(--amber); }
.sg-tt { display: flex; flex-direction: column; gap: 2px; }
.sg-tt .dim { color: var(--dim); }
</style>
