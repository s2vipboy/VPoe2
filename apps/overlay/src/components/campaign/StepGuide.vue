<script setup lang="ts">
import Icon from "../icons/Icon.vue";
import { computed, ref, watch } from "vue";
import guide from "../../data/leveling-guide.json";
import { campaign } from "../../campaign";
import { bossNames } from "../../levelingGuide";
import { plainStep, properNames, type StepPart } from "../../stepText";

/** Tên đầy đủ theo campaign.json (Exile-UI hay viết tắt, vd "Clearfell Encamp."). */
const fullAreaName = new Map<string, string>();
for (const act of campaign.acts) for (const a of act.areas) if (a.id) fullAreaName.set(a.id.toLowerCase(), a.name);
function areaName(id: string, fallback: string): string {
  return fullAreaName.get(id.toLowerCase()) ?? fallback;
}

interface Line {
  kind: string;
  parts: StepPart[];
}
interface Page {
  act: number;
  index: number;
  areaId: string | null;
  lines: Line[];
}

/** `limit`: chỉ hiện ngần này dòng đầu (bước hiện tại + các bước kế), có nút mở rộng. */
/** `noOptional`: luôn ẩn dòng tuỳ chọn (loot/hint/league) — cửa sổ Hướng dẫn, đồ nhặt đã có ItemFilter. */
const props = withDefaults(defineProps<{
  areaCode?: string | null; storageKey: string; limit?: number; noOptional?: boolean;
  /** Tiêu đề khối (mặc định "Hướng dẫn từng bước"), nghĩa tiếng Việt khi rê chuột, mở sẵn hay không. */
  title?: string; titleVi?: string; defaultOpen?: boolean;
  /** Bảng nhỏ: dòng tuỳ chọn ẩn cho tới khi người dùng bật. */
  optionalOff?: boolean;
  /** Dòng bước đầu tiên (không tính tuỳ chọn) hiện chữ lớn. */
  lead?: boolean;
}>(), { defaultOpen: true });
const expanded = ref(false);

const pages = computed(() => {
  const code = (props.areaCode ?? "").toLowerCase();
  if (!code) return [] as Page[];
  return (guide.pages as Page[]).filter((p) => p.areaId?.toLowerCase() === code);
});

const OPT_KINDS = new Set(["optional", "hint", "league"]);
/** Dòng tuỳ chọn: loại optional/hint/league, hoặc dòng bắt đầu bằng nhãn "optional" (vd. "optional loot …"). */
const isOptional = (l: { kind: string; parts: { t: string; v?: string }[] }) =>
  OPT_KINDS.has(l.kind) || (l.parts[0]?.t === "quest" && /^optional$/i.test(l.parts[0]?.v ?? ""));
const lsKey = `stepGuide.optional.${props.storageKey}`;
const showOpt = ref(props.optionalOff ? localStorage.getItem(lsKey) === "1" : localStorage.getItem(lsKey) !== "0");
watch(showOpt, (v) => localStorage.setItem(lsKey, v ? "1" : "0"));

const allVisible = computed(() =>
  pages.value.map((p) => ({ ...p, lines: p.lines.filter((l) => (showOpt.value && !props.noOptional) || !isOptional(l)) })),
);
const totalLines = computed(() => allVisible.value.reduce((s, p) => s + p.lines.length, 0));
const capped = computed(() => props.limit != null && !expanded.value && totalLines.value > props.limit);
const visible = computed(() => {
  if (!capped.value) return allVisible.value;
  let left = props.limit!;
  return allVisible.value
    .map((p) => { const lines = p.lines.slice(0, Math.max(0, left)); left -= lines.length; return { ...p, lines }; })
    .filter((p) => p.lines.length);
});
const open = ref(props.defaultOpen);
const leadLine = computed(() => (props.lead ? visible.value.flatMap((p) => p.lines).find((l) => !isOptional(l)) : undefined));
const segs = (l: Line) => {
  const names = bossNames(props.areaCode);
  return plainStep(l.parts, areaName).map((s) => (s.t === "area" ? s : { ...s, v: properNames(s.v, names) }));
};
</script>

<template>
  <div v-if="pages.length" class="sg">
    <div class="sg-head">
      <span class="sg-title" role="button" tabindex="0" @click="open = !open"><Icon :name="open ? 'chevron-down' : 'chevron-right'" :size="14" /> <span :title="titleVi">{{ title ?? "Hướng dẫn từng bước" }}</span></span>
      <label v-if="open && !noOptional" class="sg-opt">
        <input v-model="showOpt" type="checkbox" /> Hiện mục tuỳ chọn
      </label>
    </div>
    <template v-if="open">
      <div v-for="p in visible" :key="p.act + '_' + p.index" class="sg-page">
        <div
          v-for="(l, li) in p.lines"
          :key="li"
          class="sg-line"
          :class="{ small: OPT_KINDS.has(l.kind), info: l.kind === 'info', lead: l === leadLine }"
        >
          <template v-for="(pt, pi) in segs(l)" :key="pi">
            <b v-if="pt.t === 'area'" class="sg-area">{{ pt.v }}</b>
            <i v-else-if="pt.t === 'quest'" class="sg-quest">{{ pt.v }}</i>
            <span v-else>{{ pt.v }}</span>
          </template>
        </div>
      </div>
      <a v-if="limit != null && totalLines > limit" class="link small" role="button" tabindex="0" @click="expanded = !expanded">
        {{ expanded ? "Thu gọn" : `Xem thêm (${totalLines - limit})` }}
      </a>
    </template>
  </div>
</template>

<style scoped>
.sg { margin-top: 8px; }
.sg-head { display: flex; align-items: center; gap: 8px; }
.sg-title { cursor: pointer; font-weight: 700; font-size: var(--fs-m); flex: 1; display: flex; align-items: center; gap: 4px; min-height: 28px; }
.sg-opt { font-size: var(--fs-s); opacity: 0.8; cursor: pointer; }
.sg-page { margin-top: 4px; padding: 3px 0; border-top: 1px dashed var(--border, #444); }
.sg-page:first-of-type { border-top: 0; }
.sg-line { line-height: 1.5; }
.sg-line.small { opacity: 0.6; font-size: var(--fs-s); }
.sg-line.info { color: var(--amber); }
.sg-line.lead { font-size: var(--fs-l); font-weight: 700; }
.sg-area { color: var(--text); }
.sg-quest { opacity: 0.85; }
</style>
