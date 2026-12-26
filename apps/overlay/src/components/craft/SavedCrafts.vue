<script setup lang="ts">
// Craft đã lưu và lộ trình pob2 tính sẵn, chung một trang.
import { computed, ref } from "vue";
import { fmtEx, fmtNum, type CraftGuide } from "../../api";
import { total } from "../../craft/bench";
import { readSaved, writeSaved, type SavedCraft } from "../../craft/saved";
import { itemArt } from "../../itemArt";
import { dayLabel } from "../../journal";
import { rarityColor } from "../../rarity";
import Icon from "../icons/Icon.vue";
import ItemIcon from "../ui/ItemIcon.vue";

defineProps<{ guides: CraftGuide[] }>();
const emit = defineEmits<{ (e: "open", s: SavedCraft): void; (e: "guide", id: string): void }>();
const list = ref(readSaved());
const menu = ref("");
const rename = ref("");
const name = ref("");
const sure = ref("");
const put = (l: SavedCraft[]) => { list.value = l; writeSaved(l); };
const rows = computed(() => list.value.map((s) => ({ s, sum: total(s.steps) })));
const day = (at: number) => { const d = new Date(at), p = (n: number) => String(n).padStart(2, "0"); return dayLabel(`${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())}`, Date.now()); };
function setName(s: SavedCraft) {
  if (name.value.trim()) put(list.value.map((x) => (x.id === s.id ? { ...x, name: name.value.trim() } : x)));
  rename.value = menu.value = "";
}
function remove(s: SavedCraft) {
  if (sure.value !== s.id) { sure.value = s.id; return; }
  put(list.value.filter((x) => x.id !== s.id));
  menu.value = sure.value = "";
}
</script>

<template>
  <div class="sv">
    <section class="pane">
      <h2>Craft đã lưu</h2>
      <div v-if="!rows.length" class="dim">Chưa lưu craft nào. Bấm Lưu ở món đang craft để giữ lại.</div>
      <table v-else class="dt">
        <tbody>
          <tr v-for="{ s, sum } in rows" :key="s.id">
            <td class="ic"><ItemIcon :path="itemArt(null, s.item.base)" :size="32" /></td>
            <td class="w">
              <form v-if="rename === s.id" @submit.prevent="setName(s)"><input v-model="name" type="text" maxlength="60" aria-label="Tên mới" @keydown.esc="rename = ''" /></form>
              <b v-else>{{ s.name }}</b>
              <div class="dim"><span :style="{ color: rarityColor(s.item.rarity) ?? undefined }">{{ s.item.name ?? s.item.rarity }}</span>, {{ s.item.base }}</div>
            </td>
            <td class="n dim">{{ s.steps.length }} bước</td>
            <td class="n"><span class="pr">{{ fmtEx(sum.ex) }} Ex</span></td>
            <td class="n dim">{{ day(s.at) }}</td>
            <td class="n">
              <template v-if="menu === s.id">
                <button type="button" @click="rename = s.id; name = s.name">Đổi tên</button>
                <button type="button" :class="{ low: sure === s.id }" @click="remove(s)">{{ sure === s.id ? "Xoá thật?" : "Xoá" }}</button>
              </template>
              <button v-else type="button" @click="emit('open', s)">Mở</button>
              <button type="button" class="ibtn" :title="menu === s.id ? 'Đóng' : 'Đổi tên, xoá'" :aria-expanded="menu === s.id" aria-label="Việc khác" @click="menu = menu === s.id ? '' : s.id; sure = rename = ''"><Icon :name="menu === s.id ? 'close' : 'dots'" :size="16" /></button>
            </td>
          </tr>
        </tbody>
      </table>
    </section>
    <section class="pane">
      <h2>Lộ trình pob2 tính sẵn</h2>
      <div v-if="!guides.length" class="dim">Chưa có. Bấm Tìm lộ trình để pob2 dựng một lộ trình theo mod bạn chọn.</div>
      <table v-else class="dt">
        <tbody>
          <tr v-for="g in guides" :key="g.id">
            <td class="w"><b>{{ g.title || g.id }}</b><span v-if="g.target" class="dim">&ensp;{{ g.target.base }}, ilvl {{ g.target.ilvl }}</span></td>
            <td class="n dim">{{ g.fit?.steps?.length ? `${g.fit.steps.length} bước` : "" }}</td>
            <td class="n"><span v-if="g.fit" class="pr">{{ fmtNum(g.fit.expectedCostEx ?? g.fit.expected_cost_ex, 1) }} Ex</span></td>
            <td class="n"><button type="button" @click="emit('guide', g.id)">Mở</button></td>
          </tr>
        </tbody>
      </table>
    </section>
  </div>
</template>

<style scoped>
.sv { display: flex; flex-direction: column; gap: var(--s3); }
h2 { margin-bottom: var(--s1); }
.ic { width: 32px; }
.dt td { padding-top: var(--s1); padding-bottom: var(--s1); }
.w { width: 100%; }
.pr { color: var(--gold); }
.n .ibtn { margin-left: var(--s1); vertical-align: middle; }
</style>
