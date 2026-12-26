<script setup lang="ts">
// Danh sách tin. Cột "So với món này" đếm dòng hơn, kém; rê chuột (hoặc Tab) vào một tin thì hiện bảng so từng dòng.
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { api, fmtNum, type ParsedItem } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { compareSides, itemTexts, type Side } from "../../itemCompare";
import { SALE, curName, shortCur, since } from "../../price";
import BuyButton from "./BuyButton.vue";
import type { Price } from "./usePrice";

const props = defineProps<{ p: Price; item: ParsedItem }>();

const now = ref(Date.now());
let timer = 0;
onMounted(() => (timer = window.setInterval(() => (now.value = Date.now()), 15000)));
onUnmounted(() => window.clearInterval(timer));
watch(() => props.p.result, () => { now.value = Date.now(); hide(); });

/** "Physical DPS 412" → tên và số, để so với số chợ tính cho từng tin. */
const mine = computed<Side>(() => ({
  equip: (props.p.draft?.rows ?? []).filter((r) => r.tag === "equip" && r.value != null).map((r) => [r.text.replace(/ [\d.]+$/, ""), r.value!]),
  lines: itemTexts(props.item),
}));
const rows = computed(() => props.p.listings.map((l) => {
  const cmp = compareSides(mine.value, { equip: l.equip, lines: l.lines.filter((x) => x.kind !== "property").map((x) => x.text) });
  return { l, cmp, up: cmp.filter((c) => c.tone === "up").length, down: cmp.filter((c) => c.tone === "down").length };
}));

// ---- Bảng so: cửa sổ riêng đứng cạnh Kiểm giá, nên không che danh sách ----
const hot = ref<string | null>(null);
let seq = Date.now(); // tăng dần cả khi trang nạp lại
function show(id: string, e: Event) {
  const r = rows.value.find((x) => x.l.id === id);
  if (!r) return;
  hot.value = id;
  const { name, rarity, ilvl, corrupted, online, fee } = r.l;
  void api.itemTipShow(++seq, { name, rarity, ilvl, corrupted, online, fee, cmp: r.cmp }, (e.currentTarget as HTMLElement).getBoundingClientRect().top).catch(() => {});
}
function hide() {
  if (hot.value) void api.itemTipHide(++seq).catch(() => {});
  hot.value = null;
}
onMounted(() => { void api.itemTipWarm().catch(() => {}); });
onUnmounted(hide);
</script>

<template>
  <section v-if="p.result" class="pr" @mouseleave="hide">
    <div v-if="!p.listings.length" class="dim">Không có tin nào khớp. Bấm Sửa rồi bỏ bớt dòng xanh.</div>
    <table v-else class="dt">
      <thead><tr><th>Giá</th><th>Loại</th><th>So với món này</th><th class="n">Đăng</th><th /></tr></thead>
      <tbody>
        <tr v-for="{ l, up, down } in rows" :key="l.id" :class="{ on: hot === l.id }" @mouseenter="show(l.id, $event)" @focusin="show(l.id, $event)" @focusout="hide">
          <td class="price"><b>{{ fmtNum(l.amount, 2) }}</b> <img v-if="currencyIcon(curName(l.currency))" :src="currencyIcon(curName(l.currency))!" :alt="shortCur(l.currency)" /><template v-else>{{ shortCur(l.currency) }}</template></td>
          <td>{{ l.instant ? SALE.instant : SALE.person }}</td>
          <td class="ud"><b v-if="up" class="up">▲{{ up }}</b> <b v-if="down" class="down">▼{{ down }}</b><span v-if="!up && !down" class="dim">như nhau</span></td>
          <td class="n dim">{{ since(l.indexed, now) }}</td>
          <td class="n"><BuyButton :l="l" :p="p" /></td>
        </tr>
      </tbody>
    </table>
    <button v-if="p.fetched < p.result.ids.length" type="button" class="lk" :disabled="p.moreBusy || p.wait > 0" @click="p.more()">{{ p.moreBusy ? "Đang lấy…" : "Xem thêm 10 tin" }}</button>
  </section>
</template>

<style scoped>
.pr { position: relative; container-type: inline-size; }
.n { text-align: right; white-space: nowrap; }
.dt td { height: 36px; white-space: nowrap; }
.dt :is(th, td):first-child { padding-left: var(--s2); }
.dt .on td { background: var(--raise); }
/* Hẹp hoặc chữ to: bỏ cột Loại, nút Mua ngay / Gặp mua đã nói loại tin. */
@container (max-width: 440px) { .dt :is(th, td):nth-child(2) { display: none; } }
.price img { width: 20px; height: 20px; object-fit: contain; vertical-align: -4px; }
</style>
