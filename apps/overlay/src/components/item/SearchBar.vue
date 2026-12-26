<script setup lang="ts">
// Nút Tìm giá. Chưa tìm: nút lớn và độ khớp. Đã tìm: một dòng "Tìm theo N dòng", ba ô lọc tin, nút Tìm lại sáng lên khi bộ lọc đổi.
import { computed } from "vue";
import type { PriceMode } from "../../api";
import { LISTED, STATUS } from "../../price";
import type { Price } from "./usePrice";

const props = defineProps<{ p: Price; again?: boolean }>();
const editing = defineModel<boolean>("editing", { default: false });
const MODES: [PriceMode, string][] = [["exact", "Sát"], ["wide", "Rộng −10%"], ["base", "Chỉ base"]];
const n = computed(() => {
  const d = props.p.draft;
  return d ? d.rows.filter((r) => r.enabled).length + [d.ilvl, d.quality, d.gemLevel].filter((m) => m.on).length : 0;
});
const label = computed(() => (props.p.wait > 0 ? `Chờ ${props.p.wait} giây` : props.p.busy ? "Đang tìm…" : props.again ? "Tìm lại" : n.value ? `Tìm giá (${n.value})` : "Tìm giá"));
const off = computed(() => props.p.busy || props.p.wait > 0);
</script>

<template>
  <section class="sb">
    <div v-if="p.draftErr" class="errbox">{{ p.draftErr }}</div>
    <div v-if="p.err && !p.wait" class="errbox" role="alert">{{ p.err }}</div>
    <template v-if="p.draft">
      <div class="ln">
        <template v-if="again">
          <span>Tìm theo <b>{{ n }}</b> dòng</span>
          <button type="button" class="lk" :aria-expanded="editing" @click="editing = !editing">{{ editing ? "Xong" : "Sửa" }}</button>
          <button type="button" class="re" :class="{ primary: p.changed }" :disabled="off" title="1 lượt tìm trên chợ (Enter)" @click="p.search()">{{ label }}</button>
        </template>
        <template v-else>
          <button type="button" class="primary big" :disabled="off" title="1 lượt tìm trên chợ (Enter)" @click="p.search()">{{ label }}</button>
          <select class="mode" :value="p.mode" aria-label="Độ khớp" @change="p.setMode(($event.target as HTMLSelectElement).value as PriceMode)">
            <option v-for="[v, l] in MODES" :key="v" :value="v">{{ l }}</option>
          </select>
        </template>
      </div>
      <div v-if="again" class="ln">
        <select v-model="p.draft.priceCurrency" aria-label="Loại tiền">
          <option :value="null">Mọi loại tiền</option>
          <option value="exalted_divine">Exalted, Divine</option>
          <option value="exalted">Exalted</option>
          <option value="divine">Divine</option>
          <option value="chaos">Chaos</option>
        </select>
        <select v-model="p.draft.status" aria-label="Loại tin">
          <option v-for="[v, l] in STATUS" :key="v" :value="v">{{ l }}</option>
        </select>
        <select v-model="p.draft.listed" aria-label="Đăng trong">
          <option :value="null">Đăng lúc nào</option>
          <option v-for="[v, l] in LISTED" :key="v" :value="v">trong {{ l }}</option>
        </select>
      </div>
    </template>
  </section>
</template>

<style scoped>
.sb { display: flex; flex-direction: column; gap: var(--s2); }
.ln { display: flex; align-items: center; gap: var(--s2); }
.big { flex: 1; min-height: 36px; font-size: var(--fs-h); }
.mode { width: auto; min-height: 36px; }
.re { margin-left: auto; }
.re.primary { min-height: var(--ctl); }
</style>
