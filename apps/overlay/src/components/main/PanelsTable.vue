<script setup lang="ts">
// Bảng trong game: nơi người mới thấy app có gì; bật/ghim ngay tại đây.
import { api, type PanelId } from "../../api";
import { panels } from "../../panels";
import Switch from "../ui/Switch.vue";
import Icon from "../icons/Icon.vue";

const DESC: Record<PanelId, string> = {
  bar: "Nút mở mọi bảng, nằm cạnh game",
  quest: "Vùng đang đứng, phần thưởng, đường đi",
  skills: "Gem và passive theo level của bạn",
  endgame: "Nội dung endgame",
  atlas: "Atlas passive",
  shop: "Tìm món trên chợ, đổi currency",
  trade: "Khách nhắn mua, lệnh chat một nút",
  search: "Gõ tên để tra nhanh",
};
</script>

<template>
  <table class="pt"><tbody>
    <tr v-for="p in panels" :key="p.id">
      <td class="n">{{ p.title }}</td>
      <td class="d dim">{{ DESC[p.id] }}</td>
      <td class="k"><kbd v-if="p.hotkey">{{ p.hotkey }}</kbd></td>
      <td class="s"><Switch :model-value="p.open" :label="`Bật bảng ${p.title}`" @update:model-value="api.panelToggle(p.id)" /></td>
      <td class="s">
        <button
          type="button" class="ibtn" :class="{ on: p.pinned }" :aria-pressed="p.pinned" :aria-label="`Ghim ${p.title}`"
          :title="p.pinned ? 'Bỏ ghim: cho tự ẩn khi rời game' : 'Ghim: luôn hiện, mở lại lần sau'"
          @click="api.panelSet(p.id, { pinned: !p.pinned })"
        ><Icon name="pin" :size="15" /></button>
      </td>
    </tr>
  </tbody></table>
</template>

<style scoped>
.pt td { padding: var(--s1) var(--s2) var(--s1) 0; vertical-align: middle; }
.n { white-space: nowrap; }
.d { width: 100%; font-size: var(--fs-s); }
.k { white-space: nowrap; }
.s { width: 1%; }
kbd { font: inherit; font-size: var(--fs-s); border: 1px solid var(--border-soft); border-radius: 4px; padding: 1px 6px; }
</style>
