<script setup lang="ts">
// Theo dõi giá = các tìm kiếm đã lưu (watch_*). Chỉ gọi chợ khi bấm "Xem lại giá".
import { onMounted } from "vue";
import { fmtEx, fmtNum, type QueryDraft, type Watch } from "../../api";
import { itemArt } from "../../itemArt";
import { shortCur, since } from "../../price";
import { sparkPoints } from "../../trade";
import { lastPoint as last, useWatches } from "../../watches";
import Empty from "../ui/Empty.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import Notice from "../ui/Notice.vue";

const emit = defineEmits<{ (e: "open", draft: QueryDraft): void }>();
const w$ = useWatches();
onMounted(w$.load);

const points = (w: Watch) => sparkPoints(w.history.flatMap((p) => (p.exalted == null ? [] : [p.exalted])), 96, 24);

/** Phần trăm đổi so với lần trước, quy về Exalted. */
function change(w: Watch): number | null {
  const a = w.history[w.history.length - 2]?.exalted, b = last(w)?.exalted;
  return a && b != null ? Math.round(((b - a) / a) * 100) : null;
}
</script>

<template>
  <div>
    <Notice v-if="w$.err" kind="error">{{ w$.err }}</Notice>
    <Empty v-if="w$.list && !w$.list.length" text="Chưa theo dõi món nào. Tìm một món rồi bấm Lưu tìm kiếm."><span /></Empty>
    <div v-for="w in w$.list ?? []" :key="w.id" class="w">
      <ItemIcon :path="itemArt(w.draft.name, w.draft.typeLine)" :size="36" />
      <input type="text" class="name" :value="w.label" aria-label="Tên tìm kiếm" @change="w$.rename(w, $event)" />
      <span class="price">
        <template v-if="last(w)">
          <b v-if="last(w).amount != null">{{ fmtNum(last(w).amount!, 2) }} {{ shortCur(last(w).currency ?? "") }}</b>
          <span v-if="last(w).exalted != null && last(w).currency !== 'exalted'" class="dim"> ≈ {{ fmtEx(last(w).exalted) }} Ex</span>
          <span v-else-if="last(w).amount == null" class="dim">không có tin</span>
          <span v-if="change(w)" :class="change(w)! < 0 ? 'up' : 'down'">&nbsp;{{ change(w)! > 0 ? "+" : "" }}{{ change(w) }}%</span>
          <span class="dim"> · {{ since(last(w).at) }} trước</span>
        </template>
        <span v-else class="dim">chưa xem giá</span>
      </span>
      <svg width="96" height="26" viewBox="0 -1 96 26" role="img" aria-label="Giá rẻ nhất qua các lần xem (Exalted)">
        <polyline :points="points(w)" fill="none" stroke="var(--gold)" stroke-width="1.5" />
      </svg>
      <button type="button" @click="emit('open', w.draft)">Mở bộ lọc</button>
      <button type="button" :disabled="!!w$.busy" @click="w$.refresh(w)">{{ w$.busy === w.id ? "Đang xem…" : "Xem lại giá" }}</button>
      <button v-if="w$.confirming !== w.id" type="button" @click="w$.confirming = w.id">Xoá</button>
      <template v-else>
        <button type="button" class="danger" @click="w$.remove(w)">Xoá thật</button>
        <button type="button" @click="w$.confirming = null">Giữ lại</button>
      </template>
    </div>
  </div>
</template>

<style scoped>
.w { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); padding: var(--s2) 0; border-bottom: 1px solid var(--border-faint); }
.name { flex: 1; min-width: 180px; }
.name, button { min-height: var(--ctl); }
.price { min-width: 180px; }
button.danger { color: var(--warn); border-color: var(--warn); }
</style>
