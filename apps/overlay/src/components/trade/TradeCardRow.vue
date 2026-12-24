<script setup lang="ts">
// Một thẻ trade, hai hàng (spec 27 §7). Mỗi nút gửi = đúng 1 lệnh, chỉ khi người chơi bấm.
import { computed, ref } from "vue";
import { api, fmtEx, fmtNum, type TradeCard } from "../../api";
import { shortCur, since } from "../../price";
import { nameColor } from "../../rarity";
import { cardButtons, LANGS, mainAction, saysMessage, type CardButton } from "../../trade";
import Icon from "../icons/Icon.vue";

const props = defineProps<{ card: TradeCard; ownName: string | null; now: number; busy: boolean; sent: string | null; autoLang: boolean }>();
const emit = defineEmits<{ (e: "press", b: CardButton): void; (e: "lang", code: string): void }>();

const seen = ref(false);
const buttons = computed(() => cardButtons(props.card, props.ownName));
const main = computed(() => mainAction(props.card));
const inTier = (t: CardButton["tier"]) => buttons.value.filter((b) => b.tier === t);
const more = ref(false);
/** Nút sau "⋯" bấm xong thì về hàng nút thường. */
function press(b: CardButton) {
  if (b.tier === "more") more.value = false;
  emit("press", b);
}
/** Luôn một hàng nút: "⋯" đổi hàng thường lấy hàng ít dùng, thẻ không cao thêm. */
const row = computed(() => (more.value ? inTier("more") : [...inTier("main"), ...inTier("side")]));
const previews = ref<Record<string, string>>({});
const key = (b: CardButton) => b.action ?? b.status!;

/** Chú thích = đúng câu sẽ gửi; hỏi backend mỗi lần rê vào để không cũ. */
async function preview(b: CardButton) {
  if (!b.action) return;
  try {
    previews.value = { ...previews.value, [b.action]: await api.chatPreview(b.action, props.card.id) };
  } catch (e) {
    previews.value = { ...previews.value, [b.action]: String(e) };
  }
}
const lang = computed(() => (props.autoLang ? props.card.lang : "en"));
/** Dùng `title`: bảng chỉ cao vừa thẻ, chú thích vẽ trong bảng sẽ bị cắt. */
const tip = (b: CardButton) =>
  `${b.label}${saysMessage(b) ? ` · ${LANGS[lang.value] ?? lang.value}` : ""}\n${b.action ? previews.value[b.action] ?? "" : "Không gửi gì vào chat"}`.trim();
const picking = ref(false);
const langTip = computed(() => {
  const name = LANGS[props.card.lang] ?? props.card.lang;
  return props.card.langKnown ? `Nhắn bằng ${name}. Bấm để đổi.` : `Chưa rõ ngôn ngữ, đang nhắn bằng ${name}. Bấm để đổi.`;
});
function pick(code: string) {
  picking.value = false;
  previews.value = {};
  emit("lang", code);
}
const pos = computed(() => {
  const c = props.card;
  return [c.tab, c.x != null ? `trái ${c.x}` : null, c.y != null ? `trên ${c.y}` : null].filter(Boolean).join(" · ");
});
</script>

<template>
  <div class="tc" :class="{ fresh: card.status === 'new' && !seen }" @mouseenter="seen = true" @pointerdown="seen = true" @focusin="seen = true">
    <div class="l1">
      <span class="dir" :class="card.dir">{{ card.dir === "in" ? "Bán" : "Mua" }}</span>
      <span class="item" :title="card.raw" :style="{ color: nameColor(card.item) }">{{ card.item ?? card.raw }}</span>
      <span v-if="card.amount != null" class="price">
        <b>{{ fmtNum(card.amount, 2) }} {{ shortCur(card.currency ?? "") }}</b>
        <span v-if="card.exalted != null && card.currency !== 'exalted'" class="dim"> ≈ {{ fmtEx(card.exalted) }} Ex</span>
      </span>
      <span class="dim age" title="Đã chờ">{{ since(card.at, now) }}</span>
    </div>
    <div class="l2">
      <span class="who">{{ card.player }}</span>
      <button v-if="autoLang" type="button" class="lang" :class="{ guess: !card.langKnown }" :title="langTip" :aria-expanded="picking" :aria-label="langTip" @click="picking = !picking">{{ card.lang.toUpperCase() }}</button>
      <span v-if="card.inArea" class="here"><span class="dot" />Đang ở đây</span>
      <span v-if="pos" class="dim">{{ pos }}</span>
      <span v-if="card.status === 'done'" class="ok">Xong</span>
    </div>
    <div v-if="picking" class="langs" role="group" aria-label="Ngôn ngữ để nhắn">
      <button v-for="(name, code) in LANGS" :key="code" type="button" :class="{ on: code === card.lang }" :title="name" :aria-label="name" @click="pick(code)">
        {{ code.toUpperCase() }}
      </button>
    </div>
    <div class="btns">
      <button
        v-for="b in row" :key="key(b)" type="button" :title="tip(b)"
        :class="[b.tier === 'side' ? 'ic' : 'txt', { primary: !!b.action && b.action === main, sent: sent === key(b), quiet: !b.action }]"
        :disabled="busy && !!b.action" :aria-label="b.label" @mouseenter="preview(b)" @focus="preview(b)" @click="press(b)"
      ><Icon :name="b.icon" :size="16" /><span v-if="b.tier !== 'side'">{{ b.short }}</span></button>
      <button
        type="button" class="ic quiet end" :class="{ on: more }" :aria-label="more ? 'Về các nút chính' : 'Lệnh khác'"
        :title="more ? 'Về các nút chính' : 'Lệnh khác'" :aria-expanded="more" @click="more = !more"
      >
        <Icon name="dots" :size="16" />
      </button>
    </div>
  </div>
</template>

<style scoped>
/* Mỗi giao dịch một khối, khối sau xếp dưới khối trước. */
.tc { border: 1px solid var(--border-soft); border-left-width: 3px; border-radius: var(--radius); padding: var(--s1) var(--s2) var(--s2); }
.tc + .tc { margin-top: var(--s2); }
.tc.fresh { border-left-color: var(--gold); background: rgba(224, 166, 61, 0.07); }
.l1, .l2 { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px var(--s2); }
.dir { font-weight: 600; }
.dir.in { color: var(--ok); }
.dir.out { color: var(--amber); }
.item { flex: 1; min-width: 80px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.age, .l2 { font-size: var(--fs-s); }
.who { font-weight: 600; }
.dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; background: var(--ok); margin-right: var(--s1); }
.btns { display: flex; flex-wrap: wrap; gap: var(--s1); margin-top: var(--s1); }
.ic, .btns .txt { height: 30px; flex: none; display: inline-flex; align-items: center; justify-content: center; }
.ic { width: 32px; padding: 0; }
.btns .txt { gap: var(--s1); padding: 0 6px; white-space: nowrap; }
.lang { min-height: 20px; padding: 0 5px; font-size: var(--fs-s); line-height: 18px; }
.lang.guess { color: var(--dim); border-style: dashed; }
.langs { display: flex; flex-wrap: wrap; gap: 2px; margin-top: var(--s1); }
.langs button { min-width: 34px; padding: 0 4px; font-size: var(--fs-s); }
.langs button.on { color: var(--gold); border-color: var(--gold); }
.btns .end { margin-left: auto; }
.btns .end.on { color: var(--gold); border-color: var(--gold); }
button.quiet { background: transparent; }
button.sent { opacity: 0.4; }
</style>
