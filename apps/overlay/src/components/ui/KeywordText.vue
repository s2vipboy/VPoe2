<script setup lang="ts">
// Câu dịch của một dòng chỉ số: từ khoá có thẻ thì bấm (hoặc Enter) để mở thẻ ngay bên dưới; bấm từ liên quan để đi tiếp.
import { computed, ref } from "vue";
import { keywordCard, type StatPart } from "../../statVi";

defineProps<{ parts: StatPart[] }>();
const emit = defineEmits<{ resized: [] }>();

const open = ref<string | null>(null);
const card = computed(() => (open.value ? keywordCard(open.value) : null));
const related = computed(() => (card.value?.related ?? []).flatMap((k) => { const c = keywordCard(k); return c ? [{ key: k, term: c.term }] : []; }));

/** Bấm vào từ khoá hay thẻ giải thích thì không lan ra ngoài; bấm chữ thường vẫn tới dòng chứa nó. */
function hold(e: MouseEvent) {
  if (!(e.target as HTMLElement).closest(".kw, .kwt-card")) return;
  e.stopPropagation();
  e.preventDefault();
}
function pick(key: string) {
  open.value = open.value === key ? null : key;
  emit("resized");
}
</script>

<template>
  <span class="kwt" @click="hold">
    <span class="kwt-line">
      <template v-for="(p, i) in parts" :key="i">
        <button
          v-if="p.key && keywordCard(p.key)" type="button" class="kw" :class="{ on: open === p.key }"
          :aria-expanded="open === p.key" @click="pick(p.key)"
        >{{ p.text }}</button>
        <template v-else>{{ p.text }}</template>
      </template>
    </span>
    <span v-if="card" class="kwt-card">
      <b class="kwt-term">{{ card.term }}</b>
      <span class="kwt-p">{{ card.short }}</span>
      <span v-for="(n, i) in card.notes" :key="i" class="kwt-p note">{{ n }}</span>
      <span v-if="related.length" class="kwt-rel">
        <span class="kwt-dim">Liên quan</span>
        <button v-for="r in related" :key="r.key" type="button" class="kw" @click="pick(r.key)">{{ r.term }}</button>
      </span>
      <span class="kwt-dim">Bản {{ card.patch }}, kiểm {{ card.checkedAt }}</span>
    </span>
  </span>
</template>

<style scoped>
.kwt { display: block; }
.kwt-line { display: block; }
.kw {
  display: inline; min-height: 0; padding: 0; border: 0; background: none; color: inherit; font: inherit; line-height: inherit; text-align: left;
  text-decoration: underline dotted; text-underline-offset: 3px; cursor: pointer;
}
.kw:hover, .kw.on { color: var(--gold); }
.kwt-card { display: block; margin-top: 6px; padding-top: 6px; border-top: 1px solid var(--border-soft); color: var(--text); }
.kwt-term { display: block; color: var(--gold); }
.kwt-p { display: block; margin-top: 3px; }
.kwt-p.note { padding-left: 10px; text-indent: -10px; }
.kwt-p.note::before { content: "• "; }
.kwt-rel { display: flex; flex-wrap: wrap; gap: 4px 12px; margin-top: 6px; }
.kwt-rel .kw { min-height: 28px; }
.kwt-rel .kwt-dim { align-self: center; }
.kwt-dim { color: var(--dim); }
.kwt-card > .kwt-dim { display: block; margin-top: 4px; }
</style>
