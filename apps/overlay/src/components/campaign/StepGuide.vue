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
  /** Tiêu đề khối (mặc định "Các bước"), nghĩa tiếng Việt khi rê chuột, mở sẵn hay không. */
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
const hasOptional = computed(() => pages.value.some((p) => p.lines.some(isOptional)));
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
  <section v-if="pages.length" class="steps">
    <div class="hd">
      <button type="button" class="fold" :aria-expanded="open" :title="titleVi" @click="open = !open"><Icon :name="open ? 'chevron-down' : 'chevron-right'" :size="14" />{{ title ?? "Các bước" }}</button>
      <label v-if="open && !noOptional && hasOptional" class="dim opt"><input v-model="showOpt" type="checkbox" /> Mục tuỳ chọn</label>
    </div>
    <template v-if="open">
      <ol v-for="p in visible" :key="p.act + '_' + p.index">
        <li v-for="(l, li) in p.lines" :key="li" :class="{ dim: OPT_KINDS.has(l.kind), info: l.kind === 'info', lead: l === leadLine }">
          <template v-for="(pt, pi) in segs(l)" :key="pi"><b v-if="pt.t === 'area'">{{ pt.v }}</b><template v-else>{{ pt.v }}</template></template>
        </li>
      </ol>
      <button v-if="limit != null && totalLines > limit" type="button" class="lk" @click="expanded = !expanded">{{ expanded ? "Thu gọn" : `Xem thêm (${totalLines - limit})` }}</button>
    </template>
  </section>
</template>

<style scoped>
.hd { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); }
.fold { display: inline-flex; align-items: center; gap: var(--s1); padding: 0; background: transparent; border-color: transparent; }
.fold:hover:not(:disabled) { border-color: transparent; color: var(--gold); }
.opt { display: inline-flex; align-items: center; gap: var(--s2); cursor: pointer; }
ol { margin: 0; padding: var(--s1) 0; list-style: none; }
ol + ol { border-top: 1px solid var(--border-faint); }
li { padding: 2px 0; }
.info { color: var(--amber); }
.lead { font-size: var(--fs-h); font-weight: 600; }
</style>
