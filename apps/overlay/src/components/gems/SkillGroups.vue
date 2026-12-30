<script setup lang="ts">
// Nhóm skill: tên skill là dòng đầu có nền, chữ trắng đậm; support thụt vào sau một vạch, chữ theo màu gem. Bấm một gem để xem chỉ số.
import { computed, ref, watch } from "vue";
import type { GemRef, SkillGroup } from "../../api";
import { gemColors, gemInfo } from "../../gems";
import { gemVi, tagTerms } from "../../terms";
import Tip from "../ui/Tip.vue";
import GemDetail from "./GemDetail.vue";
import GemIcon from "./GemIcon.vue";

const props = defineProps<{
  groups: SkillGroup[]; mainSkill?: string | null;
  /** Gem nhân vật chưa có, dạng "nhóm:vị trí" (`missingGems`). */
  missing?: Set<string> | null;
}>();

interface View { g: SkillGroup; at: number; main: GemRef | null; supports: GemRef[]; isMain: boolean }
const isSupport = (g: GemRef) => gemInfo(g.name)?.support ?? false;
const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** Skill chính đứng đầu, nhiều support trước để các hàng cao bằng nhau, nhóm đang tắt xuống cuối. */
const views = computed<View[]>(() => {
  const l = props.groups.map((g, at): View => {
    const main = g.gems.find((x) => !isSupport(x)) ?? null;
    return { g, at, main, supports: g.gems.filter((x) => x !== main), isMain: false };
  }).filter((v) => v.g.gems.length);
  const top = l.find((v) => !!props.mainSkill && v.g.gems.some((x) => same(x.name, props.mainSkill!)));
  if (top) top.isMain = true;
  const rank = (v: View) => (v.isMain ? 0 : v.g.enabled ? 1 : 2);
  return l.sort((a, b) => rank(a) - rank(b) || b.supports.length - a.supports.length);
});
const lacks = (v: View, g: GemRef) => !!props.missing?.has(`${v.at}:${v.g.gems.indexOf(g)}`);

/** Gem đang mở chỉ số: "<nhóm>:<vị trí>", vị trí theo `gems` của nhóm. */
const open = ref<string | null>(null);
const key = (v: View, g: GemRef) => `${v.at}:${v.g.gems.indexOf(g)}`;
const toggle = (k: string) => { open.value = open.value === k ? null : k; };
watch(() => JSON.stringify(props.groups), () => { open.value = null; });
const opened = (v: View): GemRef | null => v.g.gems.find((g) => key(v, g) === open.value) ?? null;

const color = (g: GemRef) => { const i = gemInfo(g.name); return i ? gemColors(i)[0] : "var(--text)"; };
const stat = (g: GemRef) => [g.level != null ? `Lv ${g.level}` : "", g.quality ? `Q ${g.quality}%` : ""].filter(Boolean).join(" · ");
const tags = (g: GemRef) => tagTerms(gemInfo(g.name)?.tags).map((t) => (t.vi ? `${t.en} (${t.vi})` : t.en)).join(", ");
const persistent = (g: GemRef) => { const i = gemInfo(g.name); return !!i?.persistent && !i.support; };
const isTrigger = (v: View) => /trigger/i.test(gemInfo(v.main?.name ?? "")?.tags ?? "") || /trigger/i.test(v.g.label ?? "") || /^(trigger|cast on)\b/i.test(v.main?.name ?? "");
</script>

<template>
  <div class="sg">
    <template v-for="v in views" :key="v.at">
      <div class="g" :class="{ off: !v.g.enabled }">
        <template v-for="x in v.main ? [v.main, ...v.supports] : v.supports" :key="key(v, x)">
          <Tip class="t" :class="x === v.main ? 'skill' : 'sup'" :disabled="open === key(v, x)">
            <button type="button" class="b" :class="{ off: !x.enabled }" :style="{ '--g': color(x) }" :aria-expanded="open === key(v, x)" @click="toggle(key(v, x))">
              <GemIcon :name="x.name" :size="x === v.main ? 32 : 18" :support="x === v.main ? undefined : true" />
              <span class="tx">
                <span class="nm" :class="{ strike: !x.enabled }">{{ x.name }}</span> <span v-if="lacks(v, x)" class="no">thiếu</span>
                <span v-if="x === v.main" class="meta">
                  <span v-if="v.isMain" class="mn">Main Skill</span>
                  <span v-if="persistent(x)" class="sp">Spirit</span>
                  <span v-if="stat(x)">{{ stat(x) }}</span>
                  <span v-if="isTrigger(v)" title="Gem có tag Trigger (dữ liệu gem PoB2)">Trigger</span>
                  <span v-if="v.g.label">{{ v.g.label }}</span>
                </span>
              </span>
            </button>
            <template #tip>
              <b>{{ x.name }}</b>
              <div v-if="gemVi(x.name)">{{ gemVi(x.name) }}</div>
              <div v-if="stat(x)" class="dim">{{ stat(x) }}</div>
              <div v-if="tags(x)" class="dim">{{ tags(x) }}</div>
            </template>
          </Tip>
        </template>
      </div>
      <GemDetail v-if="opened(v)" class="det" :name="opened(v)!.name" :level="opened(v)!.level" @close="open = null" />
    </template>
  </div>
</template>

<style scoped>
/* dense: chỉ số của gem đang mở chiếm cả hàng, nhóm sau lấp chỗ trống bên cạnh. */
.sg { display: grid; grid-template-columns: repeat(auto-fill, minmax(210px, 1fr)); grid-auto-flow: row dense; gap: var(--s3); align-items: start; }
.det { grid-column: 1 / -1; }
.g { min-width: 0; }
.off { opacity: 0.45; }
.t { display: block; }
.b { display: flex; align-items: center; gap: var(--s2); width: 100%; min-height: 28px; padding: 2px 0; border: 0; border-radius: 0; background: none; box-shadow: none; color: var(--text); font: inherit; line-height: 1.25; text-align: left; white-space: normal; cursor: pointer; }
.b > :first-child { flex: none; }
.tx { min-width: 0; }
.b:is(:hover, [aria-expanded="true"]) .nm { text-decoration: underline dotted; text-underline-offset: 3px; }
.skill .b { min-height: 44px; padding: 4px var(--s2) 4px 4px; margin-bottom: 2px; border-radius: var(--rs); background: var(--raise); }
.skill .nm { font-size: var(--fs-h); font-weight: 600; }
.meta { display: flex; flex-wrap: wrap; gap: 0 var(--s2); color: var(--dim); }
.mn { color: var(--gold); }
.sp { color: var(--k-spirit); }
/* Vạch nối support vào skill, thẳng giữa icon skill. */
.sup { margin-left: 20px; padding-left: var(--s3); border-left: 2px solid var(--border); }
.sup .nm { color: color-mix(in srgb, var(--g) 70%, white); }
.no { flex: none; color: var(--amber); }
.strike { text-decoration: line-through; }
</style>
