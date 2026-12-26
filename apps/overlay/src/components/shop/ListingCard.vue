<script setup lang="ts">
// Một tin đăng: mọi thứ cần đọc nằm sẵn trên thẻ, không phải rê chuột. Hàng đầu chung một lưới cột giữa các thẻ.
import { computed } from "vue";
import { fmtNum, type PriceListing } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { ONLINE, SALE, curName, lineMatches, shortCur, since } from "../../price";
import { rarityColor } from "../../rarity";
import { langName } from "../../shop";
import ItemIcon from "../ui/ItemIcon.vue";
import StatText from "../ui/StatText.vue";
import BuyButton from "../item/BuyButton.vue";
import type { Price } from "../item/usePrice";

const props = defineProps<{ l: PriceListing; p: Price; now: number }>();
const icon = computed(() => currencyIcon(curName(props.l.currency)));
const used = computed(() => props.p.result?.used.map((u) => u.text) ?? []);
</script>

<template>
  <article class="lc">
    <header>
      <span class="price"><b>{{ fmtNum(l.amount, 2) }}</b> <img v-if="icon" :src="icon" :alt="shortCur(l.currency)" /><template v-else>{{ shortCur(l.currency) }}</template></span>
      <b class="name" :style="{ color: rarityColor(l.rarity) ?? undefined }">{{ l.name }}</b>
      <span>{{ l.instant ? SALE.instant : SALE.person }}</span>
      <span class="n dim">{{ since(l.indexed, now) }}</span>
      <BuyButton :l="l" :p="p" />
    </header>
    <div class="body">
      <ItemIcon v-if="l.icon" :src="l.icon" :size="64" />
      <div class="mods">
        <div v-for="(x, i) in l.lines" :key="i" class="mod" :class="[x.kind, { hit: lineMatches(x.text, used) }]"><StatText :text="x.text" /></div>
        <div class="dim who">
          <span class="dot" :class="l.online" />{{ l.seller || "?" }}, {{ ONLINE[l.online] }}<template v-if="langName(l.language)">, {{ langName(l.language) }}</template><template v-if="l.ilvl">, ilvl {{ l.ilvl }}</template><template v-if="l.fee != null">, phí {{ fmtNum(l.fee) }} Gold</template><span v-if="l.corrupted" class="low">, Corrupted</span>
          <span v-if="p.asked[l.id] === 'copied'" class="note" role="status"> Dán vào chat để gửi.</span>
        </div>
      </div>
    </div>
  </article>
</template>

<style scoped>
.lc { padding: var(--s2) var(--s3); border: 1px solid var(--border-soft); border-radius: var(--radius); background: var(--cut); }
header { display: grid; grid-template-columns: 56px minmax(0, 1fr) 108px 56px 96px; align-items: center; gap: var(--s2); }
.price { display: flex; align-items: center; gap: var(--s1); white-space: nowrap; }
.price img { width: 20px; height: 20px; object-fit: contain; }
.name { overflow-wrap: anywhere; }
.n { text-align: right; white-space: nowrap; }
.body { display: grid; grid-template-columns: 56px minmax(0, 1fr); gap: var(--s2); margin-top: var(--s1); }
.mods { grid-column: 2; }
.mod { color: var(--mod); padding: 1px 0; }
/* Có tiếng Việt bên cạnh thì xếp hai cột: nửa số dòng, mắt chỉ chạy dọc một cột. */
.mod > :deep(span:has(> .st-vi)) { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); align-items: baseline; gap: var(--s3); }
.mod.enchant, .mod.rune, .mod.crafted { color: var(--m-crafted); }
.mod.fractured { color: var(--m-fractured); }
.mod.desecrated { color: var(--m-desecrated); }
.mod.property { color: var(--dim); }
.mod.hit { color: var(--gold); }
.who { overflow-wrap: anywhere; }
.dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: var(--s1); background: var(--border); }
.dot.online { background: var(--ok); }
.dot.afk { background: var(--amber); }
.note { color: var(--amber); }
</style>
