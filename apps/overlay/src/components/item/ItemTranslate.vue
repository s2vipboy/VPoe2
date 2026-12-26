<script setup lang="ts">
// Dòng mô tả của currency, rune, gem…: tiếng Anh như trong game, nghĩa Việt ngay dưới. Không gọi mạng hay pob2.
import { computed, ref } from "vue";
import type { ParsedItem } from "../../api";
import { isEn } from "../../i18n";
import { itemLines, splitSlot } from "../../itemLines";
import { statViParts } from "../../statVi";
import KeywordText from "../ui/KeywordText.vue";

const props = defineProps<{ item: ParsedItem; text: string }>();

type Use = { v: string; w?: string };
const uses = ref<Record<string, Use>>({});
if (!isEn()) import("../../data/wiki-vi.json").then((m) => { uses.value = (m.default as { items: Record<string, Use> }).items; }).catch(() => {});
const use = computed(() => uses.value[props.item.baseType ?? props.item.name ?? ""] ?? null);

function vi(line: string) {
  if (isEn()) return null;
  const all = statViParts(line);
  if (all) return all;
  const slot = splitSlot(line);
  const rest = slot && statViParts(slot[1]);
  return rest && [{ text: `${slot![0]}: ` }, ...rest];
}
const lines = computed(() => itemLines(props.text, props.item).map((l) => ({ ...l, vi: vi(l.text) })));
</script>

<template>
  <section v-if="lines.length || use" class="itr">
    <div v-for="(l, i) in lines" :key="text + i">
      <div class="en">{{ l.text }}</div>
      <KeywordText v-if="l.vi" class="dim" :parts="l.vi" />
    </div>
    <div v-if="use">{{ use.v }}<div v-if="use.w" class="dim">{{ use.w }}</div></div>
  </section>
</template>

<style scoped>
.itr { display: flex; flex-direction: column; gap: var(--s2); text-align: center; }
.en { color: var(--mod); }
</style>
