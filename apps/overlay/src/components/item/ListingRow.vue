<script setup lang="ts">
import { computed } from "vue";
import { api, fmtNum, type PriceListing } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { ONLINE, curName, lineMatches, shortCur, since } from "../../price";
import { rarityColor } from "../../rarity";
import Tip from "../ui/Tip.vue";
import type { Price } from "./usePrice";

const props = defineProps<{ l: PriceListing; p: Price; now: number }>();
const icon = computed(() => currencyIcon(curName(props.l.currency)));
const state = computed(() => props.p.asked[props.l.id]);
const whisper = computed(() => (!props.l.instant && props.l.whisper) || null);
const used = computed(() => props.p.result?.used.map((u) => u.text) ?? []);
function market() {
  api.openListing(props.l.id).catch((e) => props.p.fail(e));
}
</script>

<template>
  <div class="lr">
    <Tip class="info">
      <div class="cells" tabindex="0">
        <span class="price">
          <b>{{ fmtNum(l.amount, 2) }}</b>
          <img v-if="icon" :src="icon" alt="" />&nbsp;{{ shortCur(l.currency) }}
        </span>
        <span class="kind">{{ l.instant ? "Mua ngay" : "Hẹn gặp" }}</span>
        <span class="who"><span class="dot" :class="l.online" :title="ONLINE[l.online]" />{{ l.seller || "?" }}</span>
        <span class="dim age">{{ since(l.indexed, now) }}</span>
      </div>
      <template #tip>
        <div><b :style="{ color: rarityColor(l.rarity) ?? undefined }">{{ l.name }}</b><template v-if="l.ilvl != null"> · ilvl {{ l.ilvl }}</template></div>
        <div v-for="(x, i) in l.lines" :key="i" class="line" :class="{ hit: lineMatches(x.text, used) }">
          <span v-if="x.tier" class="dim">{{ x.tier }} </span>{{ x.text }}
        </div>
        <div v-if="l.corrupted" class="low">Corrupted</div>
        <div v-if="l.fee != null" class="dim">Phí {{ fmtNum(l.fee) }} Gold</div>
      </template>
    </Tip>
    <Tip v-if="whisper" :text="whisper">
      <button type="button" class="act" :disabled="p.sending || state === 'sending'" @click="p.ask(l)">
        {{ state === "sent" ? "Đã gửi" : state === "copied" ? "Đã chép" : "Hỏi mua" }}
      </button>
    </Tip>
    <button v-else type="button" class="act" title="Mở trang chợ chỉ có đúng món này, bạn tự bấm mua ở đó" @click="market">Mua</button>
    <div v-if="state === 'copied'" class="note" role="status">Đã chép, dán vào chat</div>
  </div>
</template>

<style scoped>
.lr { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); padding: 2px 0; border-bottom: 1px solid var(--border-faint); }
.info { flex: 1; min-width: 0; }
.cells { display: grid; grid-template-columns: 8em 5em minmax(0, 1fr) auto; align-items: center; gap: var(--s2); min-height: var(--ctl); }
.price { white-space: nowrap; display: inline-flex; align-items: center; gap: 2px; }
.price img { width: 18px; height: 18px; object-fit: contain; }
.kind, .age { font-size: var(--fs-s); white-space: nowrap; }
.who { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; margin-right: var(--s1); background: var(--border); }
.dot.online { background: var(--ok); }
.dot.afk { background: var(--amber); }
.act { min-width: 72px; }
.note { width: 100%; text-align: right; font-size: var(--fs-s); color: var(--amber); }
.line { color: var(--mod); }
.line.hit { color: var(--gold); font-weight: 600; }
</style>
