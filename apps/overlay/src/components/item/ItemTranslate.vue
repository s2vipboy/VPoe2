<script setup lang="ts">
// "Dịch món": dòng gốc như trong game, câu Việt ngay dưới, từ khoá bấm được. Không gọi chợ, poe.ninja hay pob2.
import { computed, ref } from "vue";
import { isCurrency, type ParsedItem } from "../../api";
import { isEn } from "../../i18n";
import { itemLines, splitSlot } from "../../itemLines";
import { statViParts } from "../../statVi";
import KeywordText from "../ui/KeywordText.vue";

const props = defineProps<{ item: ParsedItem; text: string }>();
defineEmits<{ price: [] }>();

type Use = { v: string; w?: string };
const uses = ref<Record<string, Use>>({});
if (!isEn()) import("../../data/wiki-vi.json").then((m) => { uses.value = (m.default as { items: Record<string, Use> }).items; }).catch(() => {});
const use = computed(() => uses.value[props.item.baseType ?? props.item.name ?? ""] ?? null);

function vi(line: string) {
  const all = statViParts(line);
  if (all) return all;
  const slot = props.item.stackSize ? splitSlot(line) : null;
  const rest = slot && statViParts(slot[1]);
  return rest && [{ text: `${slot![0]}: ` }, ...rest];
}
const lines = computed(() => itemLines(props.text, props.item).map((l) => ({ ...l, vi: vi(l.text) })));
/** Đã có công dụng tiếng Việt thì không cần báo dòng mô tả thiếu bản dịch. */
const missing = computed(() => (use.value ? 0 : lines.value.filter((l) => !l.vi).length));
</script>

<template>
  <div class="itr">
    <div v-if="isEn()" class="dim">Dịch món dịch chỉ số sang tiếng Việt. Muốn dùng thì đổi ngôn ngữ app ở Cài đặt.</div>
    <div v-if="item.unidentified" class="dim">Món chưa Identify nên chưa có chỉ số để dịch.</div>
    <div v-for="(l, i) in lines" :key="text + i" class="ln">
      <div class="en"><span>{{ l.text }}</span><span v-if="l.tag" class="tag">{{ l.tag }}</span></div>
      <KeywordText v-if="l.vi" class="vi" :parts="l.vi" />
    </div>
    <div v-if="use" class="use">
      <div>{{ use.v }}</div>
      <div v-if="use.w" class="dim">{{ use.w }}</div>
    </div>
    <div v-if="!lines.length && !use && !item.unidentified" class="dim">Món này không có dòng chỉ số.</div>
    <div v-else-if="missing && !isEn()" class="dim">{{ missing }} dòng chưa có bản dịch.</div>
    <button type="button" class="go" @click="$emit('price')">{{ isCurrency(item) ? "Xem giá" : "Kiểm giá món này" }}</button>
  </div>
</template>

<style scoped>
.itr { display: flex; flex-direction: column; gap: var(--s2); }
.ln { padding-bottom: var(--s2); border-bottom: 1px solid var(--border-faint); }
.en { display: flex; justify-content: space-between; gap: var(--s2); color: var(--mod); }
.tag { flex: none; font-size: var(--fs-s); color: var(--dim); }
.vi { margin-top: 2px; }
.dim { font-size: var(--fs-s); }
.go { align-self: flex-start; min-height: 28px; }
</style>
