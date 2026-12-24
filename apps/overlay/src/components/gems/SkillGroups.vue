<script setup lang="ts">
import { computed } from "vue";
import type { GemRef, SkillGroup } from "../../api";
import { gemColors, gemInfo } from "../../gems";
import Pill from "../ui/Pill.vue";
import Term from "../ui/Term.vue";
import Tip from "../ui/Tip.vue";
import { gemVi, tagTerms } from "../../terms";
import GemIcon from "./GemIcon.vue";

import SpiritBar from "../stats/SpiritBar.vue";

const props = defineProps<{
  groups: SkillGroup[]; spiritFree?: number | null; spiritTotal?: number | null; mainSkill?: string | null;
}>();

interface View {
  g: SkillGroup;
  main: GemRef | null;
  supports: GemRef[];
  isMain: boolean;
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
      <SpiritBar :total="spiritTotal" :free="spiritFree" />
    </div>
    <div v-else-if="spiritFree != null" class="sg-top"><Pill color="var(--k-spirit)">Spirit dư: {{ spiritFree }}</Pill></div>
    <div class="sg-grid">
      <div v-for="(v, i) in views" :key="i" class="sg-card" :class="{ off: !v.g.enabled }">
        <Tip v-if="v.main" class="sg-tipwrap">
          <div class="sg-head" :class="{ off: !v.main.enabled }">
            <GemIcon :name="v.main.name" :size="24" />
            <span class="sg-name" :style="{ color: color(v.main) }" :class="{ strike: !v.main.enabled }">{{ v.main.name }}</span>
            <span v-if="lq(v.main)" class="sg-lq">{{ lq(v.main) }}</span>
          </div>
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
          <Pill v-if="v.isMain" color="var(--gold)"><Term en="Main Skill" /></Pill>
          <Pill v-if="persistent(v.main)" color="var(--k-spirit)">Spirit</Pill>
          <span v-if="isTrigger(v)" class="sg-trig" title="Gem có tag Trigger (dữ liệu gem PoB2)">(trigger)</span>
          <span v-if="v.g.label" class="dim">{{ v.g.label }}</span>
        </div>
        <div v-if="v.supports.length" class="sg-sup">
          <Tip v-for="(s, j) in v.supports" :key="j" class="sg-tipwrap">
            <div class="sg-s" :class="{ off: !s.enabled }">
              <GemIcon :name="s.name" :size="16" :support="isSupport(s) ? true : undefined" />
              <span class="sg-sn" :class="{ strike: !s.enabled }">{{ s.name }}</span>
              <span v-if="persistent(s)" class="sg-sp">Spirit</span>
            </div>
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
    </div>
  </div>
</template>

<style scoped>
.sg { display: flex; flex-direction: column; gap: 8px; }
.sg-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 8px; align-items: start; }
.sg-card { background: #1c1b19; border: 1px solid var(--border-soft); border-radius: 10px; padding: 8px 10px; min-width: 0; }
.sg-card.off, .off { opacity: 0.4; }
.sg-tipwrap { display: block; min-width: 0; }
.sg-head { display: flex; gap: 6px; align-items: center; min-width: 0; }
.sg-name { font-weight: 700; font-size: var(--fs-m); min-width: 0; flex: 1; overflow-wrap: anywhere; line-height: 1.2; }
.sg-lq { margin-left: auto; font-size: var(--fs-s); color: var(--dim); white-space: nowrap; }
.sg-meta { display: flex; flex-wrap: wrap; gap: 4px 6px; align-items: center; margin-top: 4px; font-size: var(--fs-s); }
.sg-trig { font-style: italic; color: var(--dim); }
.strike { text-decoration: line-through; }
.sg-sup { display: flex; flex-direction: column; gap: 4px; margin-top: 8px; padding-top: 6px; border-top: 1px solid var(--border-soft); }
.sg-s { display: flex; align-items: center; gap: 6px; min-width: 0; }
.sg-sn { font-size: var(--fs-s); line-height: 14px; color: var(--dim); min-width: 0; overflow-wrap: anywhere; }
.sg-sp { font-size: var(--fs-s); color: var(--k-spirit); margin-left: auto; }
.sg-tt { display: flex; flex-direction: column; gap: 2px; }
.sg-tt .dim { color: var(--dim); }
</style>
