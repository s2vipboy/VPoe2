<script setup lang="ts">
// Một tin đăng: mọi thứ cần đọc nằm sẵn trên thẻ, không phải rê chuột.
import { computed } from "vue";
import { api, fmtNum, type PriceListing } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { ONLINE, curName, lineMatches, shortCur, since } from "../../price";
import { rarityColor } from "../../rarity";
import { langName } from "../../shop";
import ItemIcon from "../ui/ItemIcon.vue";
import StatText from "../ui/StatText.vue";
import type { Price } from "../item/usePrice";

const props = defineProps<{ l: PriceListing; p: Price; now: number }>();
const icon = computed(() => currencyIcon(curName(props.l.currency)));
const state = computed(() => props.p.asked[props.l.id]);
const used = computed(() => props.p.result?.used.map((u) => u.text) ?? []);
function market() {
  api.openListing(props.l.id).catch((e) => props.p.fail(e));
}
</script>

<template>
  <article class="lc">
    <ItemIcon v-if="l.icon" class="pic" :src="l.icon" :size="64" />
    <div class="main">
    <div class="top">
      <span class="price"><b>{{ fmtNum(l.amount, 2) }}</b> <img v-if="icon" :src="icon" alt="" /> {{ shortCur(l.currency) }}</span>
      <span class="name" :style="{ color: rarityColor(l.rarity) ?? undefined }">{{ l.name }}</span>
      <span v-if="l.ilvl" class="dim">ilvl {{ l.ilvl }}</span>
    </div>
    <div v-for="(x, i) in l.lines" :key="i" class="mod" :class="[x.kind, { hit: lineMatches(x.text, used) }]"><StatText :text="x.text" /></div>
    <div v-if="l.corrupted" class="low">Corrupted</div>
    <div class="foot">
      <span class="who">
        <span class="dot" :class="l.online" />{{ l.seller || "?" }} · {{ ONLINE[l.online] }}
        <template v-if="langName(l.language)"> · {{ langName(l.language) }}</template>
        <span class="dim"> · {{ since(l.indexed, now) }}<template v-if="l.fee != null"> · phí {{ fmtNum(l.fee) }} Gold</template></span>
      </span>
      <span v-if="state === 'copied'" class="note" role="status">Đã chép, dán vào chat</span>
      <button v-if="!l.instant && l.whisper" type="button" class="act" :disabled="p.sending || state === 'sending'" @click="p.ask(l)">
        {{ state === "sent" ? "Đã gửi" : state === "copied" ? "Đã chép" : "Hỏi mua" }}
      </button>
      <button v-else type="button" class="act" title="Mở trang chợ chỉ có đúng món này, bạn tự bấm mua ở đó" @click="market">Mua</button>
    </div>
    </div>
  </article>
</template>

<style scoped>
.lc { display: flex; gap: var(--s3); padding: var(--s2) var(--s3); margin-top: var(--s2); border: 1px solid var(--border-soft); border-radius: var(--radius); background: var(--bg-raise); }
.main { flex: 1; min-width: 0; }
.pic { align-self: flex-start; }
.top { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s3); margin-bottom: var(--s1); }
/* Rộng cố định để tên các món thẳng hàng. */
.price { min-width: 7em; display: inline-flex; align-items: center; gap: var(--s1); font-size: var(--fs-l); white-space: nowrap; }
.price img { width: 20px; height: 20px; object-fit: contain; }
.name { font: 600 var(--fs-l) var(--font-game); }
.mod { color: var(--mod); padding: 1px 0; }
/* Có tiếng Việt bên cạnh thì xếp hai cột: nửa số dòng, mắt chỉ chạy dọc một cột. */
.mod > :deep(span:has(> .st-vi)) { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); align-items: baseline; gap: var(--s3); }
.mod.enchant, .mod.rune, .mod.crafted { color: var(--m-crafted); }
.mod.fractured { color: var(--m-fractured); }
.mod.desecrated { color: var(--m-desecrated); }
.mod.property { color: var(--dim); }
.mod.hit { color: var(--gold); font-weight: 600; }
.foot { display: flex; align-items: center; gap: var(--s2); margin-top: var(--s1); }
.who { flex: 1; min-width: 0; overflow-wrap: anywhere; font-size: var(--fs-s); }
.dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; margin-right: var(--s1); background: var(--border); }
.dot.online { background: var(--ok); }
.dot.afk { background: var(--amber); }
.note { font-size: var(--fs-s); color: var(--amber); }
.act { min-width: 80px; min-height: var(--ctl); }
</style>
