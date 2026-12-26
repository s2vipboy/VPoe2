<script setup lang="ts">
// Theo dõi giá = các tìm kiếm đã lưu (watch_*). Chỉ gọi chợ khi bấm "Xem lại giá".
import { onMounted } from "vue";
import { fmtEx, fmtNum, type QueryDraft, type Watch } from "../../api";
import { itemArt } from "../../itemArt";
import { shortCur, since } from "../../price";
import { sparkPoints } from "../../trade";
import { lastPoint as last, useWatches } from "../../watches";
import Empty from "../ui/Empty.vue";
import IconBtn from "../ui/IconBtn.vue";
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
    <table v-else-if="w$.list" class="dt">
      <thead><tr><th colspan="2">Tên tìm kiếm</th><th class="n">Rẻ nhất</th><th class="n">So với lần trước</th><th class="sp">Các lần xem</th><th class="n">Đã xem</th><th /></tr></thead>
      <tbody>
        <tr v-for="w in w$.list" :key="w.id">
          <td class="pic"><ItemIcon :path="itemArt(w.draft.name, w.draft.typeLine)" :size="32" /></td>
          <td class="name"><input type="text" :value="w.label" aria-label="Tên tìm kiếm" @change="w$.rename(w, $event)" /></td>
          <td class="n" :title="last(w)?.exalted != null && last(w).currency !== 'exalted' ? `≈ ${fmtEx(last(w).exalted)} Ex` : undefined">
            <b v-if="last(w)?.amount != null">{{ fmtNum(last(w).amount!, 2) }} {{ shortCur(last(w).currency ?? "") }}</b>
            <span v-else class="dim">{{ last(w) ? "không có tin" : "chưa xem giá" }}</span>
          </td>
          <td class="n"><b v-if="change(w)" :class="change(w)! < 0 ? 'up' : 'down'">{{ change(w)! > 0 ? "+" : "" }}{{ change(w) }}%</b></td>
          <td class="sp">
            <svg width="96" height="26" viewBox="0 -1 96 26" role="img" aria-label="Giá rẻ nhất qua các lần xem (Exalted)">
              <polyline :points="points(w)" fill="none" stroke="var(--gold)" stroke-width="1.5" />
            </svg>
          </td>
          <td class="n dim">{{ last(w) ? since(last(w).at) : "" }}</td>
          <td class="n act">
            <template v-if="w$.confirming !== w.id">
              <button type="button" :disabled="!!w$.busy" @click="w$.refresh(w)">{{ w$.busy === w.id ? "Đang xem…" : "Xem lại giá" }}</button>
              <button type="button" @click="emit('open', w.draft)">Mở bộ lọc</button>
              <IconBtn icon="trash" tip="Xoá" @click="w$.confirming = w.id" />
            </template>
            <template v-else>
              <button type="button" class="danger" @click="w$.remove(w)">Xoá thật</button>
              <button type="button" @click="w$.confirming = null">Giữ lại</button>
            </template>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
.dt td { height: 44px; }
.pic { width: 32px; }
.act { white-space: nowrap; }
.act > * { vertical-align: middle; }
.act > * + * { margin-left: var(--s1); }
svg { display: block; }
button.danger { color: var(--warn); border-color: var(--warn); }
/* Cửa sổ hẹp: bỏ đường giá, giữ con số và nút. */
@container (max-width: 860px) { .sp { display: none; } }
</style>
