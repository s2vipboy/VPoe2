<script setup lang="ts">
// Đổi currency: mỗi lần bấm Tìm = 1 lượt exchange; Hỏi mua = đúng 1 dòng chat.
import { computed, onUnmounted, reactive, ref, shallowRef, watch } from "vue";
import { api, fmtNum, type ExchangeResult, type Offer, type ShopCurrency } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { num, ONLINE, shortCur, since, waitSeconds } from "../../price";
import { fold, search, type Entry } from "../../search/match";
import { buildWhisper, clampLots, langName, maxLots, rate, times } from "../../shop";
import Empty from "../ui/Empty.vue";
import Notice from "../ui/Notice.vue";
import Icon from "../icons/Icon.vue";
import Suggest, { type Option } from "./Suggest.vue";

const props = defineProps<{ currencies: ShopCurrency[] }>();

const KEY = "shop.exchange";
function stored(): { have: string; want: string; minimum: number | null } {
  const def = { have: "exalted", want: "divine", minimum: null };
  try {
    return { ...def, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") };
  } catch {
    return def;
  }
}
const q = reactive(stored());
watch(q, () => localStorage.setItem(KEY, JSON.stringify(q)));

const byId = computed(() => new Map(props.currencies.map((c) => [c.id, c])));
const entries = computed<Entry<ShopCurrency>[]>(() =>
  props.currencies.map((c) => ({ name: fold(c.text), body: fold(`${c.id} ${c.group}`), prio: 0, item: c })));
const name = (id: string) => byId.value.get(id)?.text ?? id;
const icon = (id: string) => currencyIcon(name(id));
function options(text: string): Option<string>[] {
  const hits = text ? search(entries.value, text, 30) : props.currencies.slice(0, 30);
  return hits.map((c) => ({ key: c.id, label: c.text, head: c.group, icon: currencyIcon(c.text), color: "var(--r-currency)", value: c.id }));
}
const COMMON = ["exalted", "divine", "chaos", "regal", "vaal", "annul"];
const SIDES = [{ k: "have", label: "Tôi trả" }, { k: "want", label: "Tôi muốn nhận" }] as const;
function swap() {
  [q.have, q.want] = [q.want, q.have];
}

const result = shallowRef<ExchangeResult | null>(null);
const busy = ref(false);
const err = ref<string | null>(null);
const wait = ref(0);
const lots = ref<Record<string, number>>({});
const asked = ref<Record<string, "sending" | "sent" | "copied">>({});
const sending = ref(false);
const now = ref(Date.now());
let timer = 0;
onUnmounted(() => window.clearInterval(timer));

function fail(e: unknown) {
  err.value = String(e);
  window.clearInterval(timer);
  wait.value = waitSeconds(err.value) ?? 0;
  if (!wait.value) return;
  timer = window.setInterval(() => {
    if (--wait.value <= 0) {
      window.clearInterval(timer);
      err.value = null;
    }
  }, 1000);
}

async function find() {
  if (busy.value || wait.value || !q.have || !q.want) return;
  busy.value = true;
  err.value = null;
  try {
    result.value = await api.exchangeSearch([q.have], [q.want], q.minimum);
    lots.value = {};
    asked.value = {};
    now.value = Date.now();
  } catch (e) {
    result.value = null;
    fail(e);
  } finally {
    busy.value = false;
  }
}

const count = (o: Offer) => lots.value[o.id] ?? 1;
function setLots(o: Offer, e: Event) {
  const el = e.target as HTMLInputElement;
  lots.value = { ...lots.value, [o.id]: clampLots(o, Number(el.value)) };
  delete asked.value[o.id];
  el.value = String(count(o));
}
async function ask(o: Offer) {
  const n = count(o);
  const text = buildWhisper(o, n);
  if (!text || sending.value) return;
  sending.value = true;
  err.value = null;
  asked.value = { ...asked.value, [o.id]: "sending" };
  try {
    const r = await api.chatWhisperListing(text, {
      seller: o.seller, item: `${times(o.getAmount, n)} ${name(o.getCurrency)}`, amount: times(o.payAmount, n), currency: o.payCurrency,
    });
    asked.value = { ...asked.value, [o.id]: r.sent ? "sent" : "copied" };
  } catch (e) {
    const rest = { ...asked.value };
    delete rest[o.id];
    asked.value = rest;
    fail(e);
  } finally {
    sending.value = false;
  }
}
function market() {
  api.openMarket(result.value?.url).catch(fail);
}
</script>

<template>
  <div class="ex">
    <div class="pick">
      <template v-for="(s, i) in SIDES" :key="s.k">
        <button v-if="i" type="button" class="swap" title="Đảo chiều" aria-label="Đảo chiều" @click="swap"><Icon name="exchange" :size="16" /></button>
        <div class="side">
          <div class="h"><img v-if="icon(q[s.k])" :src="icon(q[s.k])!" alt="" />{{ s.label }}</div>
          <Suggest :options="options" :label="s.label" :selected="name(q[s.k])" @pick="q[s.k] = $event" @enter="find" />
          <div class="wrap">
            <button v-for="id in COMMON" :key="id" type="button" class="chip" :class="{ on: q[s.k] === id }" :aria-pressed="q[s.k] === id" :title="name(id)" @click="q[s.k] = id">
              <img v-if="icon(id)" :src="icon(id)!" alt="" />{{ shortCur(name(id)).replace("Orb of ", "") }}
            </button>
          </div>
        </div>
      </template>
    </div>
    <div class="go">
      <label>Số lượng tối thiểu
        <input type="number" min="1" :value="q.minimum ?? ''" @input="q.minimum = num(($event.target as HTMLInputElement).value)" @keydown.enter="find" />
      </label>
      <button type="button" class="primary" :disabled="busy || wait > 0" @click="find">{{ wait > 0 ? `Chờ ${wait} s` : busy ? "Đang tìm…" : "Tìm" }}</button>
    </div>

    <Notice v-if="err" kind="error">{{ wait > 0 ? `Chợ yêu cầu chờ ${wait} giây` : err }}</Notice>
    <template v-if="result && !busy">
      <div class="sum"><span class="dim" :title="result.league">{{ result.total }} tin</span><button type="button" @click="market">Mở trên chợ</button></div>
      <Empty v-if="!result.offers.length" text="Không ai đổi cặp này. Giảm số lượng tối thiểu hoặc đổi loại."><span /></Empty>
      <table v-else>
        <thead><tr><th>Giá 1</th><th>Trả</th><th>Nhận</th><th>Còn</th><th>Người bán</th><th title="Mua mấy lần phần trên">Mua ×</th><th /></tr></thead>
        <tbody>
          <tr v-for="o in result.offers" :key="o.id">
            <td><b>{{ fmtNum(rate(o), 2) }}</b> <img v-if="icon(o.payCurrency)" :src="icon(o.payCurrency)!" :alt="name(o.payCurrency)" /></td>
            <td>{{ fmtNum(times(o.payAmount, count(o)), 2) }} <img v-if="icon(o.payCurrency)" :src="icon(o.payCurrency)!" :alt="name(o.payCurrency)" /></td>
            <td>{{ fmtNum(times(o.getAmount, count(o)), 2) }} <img v-if="icon(o.getCurrency)" :src="icon(o.getCurrency)!" :alt="name(o.getCurrency)" /></td>
            <td>{{ fmtNum(o.stock) }}</td>
            <td class="who">
              <span class="dot" :class="o.online" />{{ o.seller }}
              <div class="dim">{{ ONLINE[o.online] }}<template v-if="langName(o.language)"> · {{ langName(o.language) }}</template> · {{ since(o.indexed, now) }}</div>
            </td>
            <td><input type="number" min="1" :max="maxLots(o)" :value="count(o)" aria-label="Mua mấy lần" title="Mua mấy lần phần bên trái" @change="setLots(o, $event)" /></td>
            <td>
              <button v-if="buildWhisper(o, 1)" type="button" :disabled="sending || asked[o.id] === 'sending'" @click="ask(o)">
                {{ asked[o.id] === "sent" ? "Đã gửi" : asked[o.id] === "copied" ? "Đã chép" : "Hỏi mua" }}
              </button>
              <button v-else type="button" @click="market">Mở chợ</button>
              <div v-if="asked[o.id] === 'copied'" class="note" role="status">Dán vào chat</div>
            </td>
          </tr>
        </tbody>
      </table>
    </template>
    <Empty v-else-if="!err && !busy" text="Chọn thứ bạn trả và thứ muốn nhận rồi bấm Tìm."><span /></Empty>
  </div>
</template>

<style scoped>
.ex { display: flex; flex-direction: column; gap: var(--s2); }
.pick { display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr); gap: var(--s3); }
.side { display: flex; flex-direction: column; gap: var(--s1); }
.h { display: flex; align-items: center; gap: var(--s1); font-weight: 600; min-height: 22px; }
img { width: 18px; height: 18px; object-fit: contain; vertical-align: middle; }
.wrap { display: flex; flex-wrap: wrap; gap: var(--s1); }
.chip { display: inline-flex; align-items: center; gap: var(--s1); min-height: var(--ctl); padding: 0 var(--s2); }
.chip.on { background: var(--active); border-color: var(--gold); color: var(--gold); }
.swap { align-self: center; min-width: var(--ctl); min-height: var(--ctl); }
.go, .sum { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--s2); }
.go label { display: flex; align-items: center; gap: var(--s2); }
.go input { width: 80px; }
.go button { min-width: 140px; }
.go input, .go button, .sum button, td button, td input { min-height: var(--ctl); }
th { text-align: left; font-size: var(--fs-s); font-weight: 600; color: var(--dim); padding: 2px 6px; }
td { white-space: nowrap; }
td input { width: 56px; }
td.who { white-space: normal; overflow-wrap: anywhere; }
td.who div { font-size: var(--fs-s); }
.dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; margin-right: var(--s1); background: var(--border); }
.dot.online { background: var(--ok); }
.dot.afk { background: var(--amber); }
.note { font-size: var(--fs-s); color: var(--amber); }
</style>
