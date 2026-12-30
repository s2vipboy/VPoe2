<script setup lang="ts">
// Đồ → Filter (spec 30): filter NeverSink + phần VPoe2 thêm cho món từ N Exalted.
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, fmtEx, type BaseValue, type Config, type FilterExtra, type FilterStatus, type FilterValued } from "../../api";
import { num } from "../../price";
import Ago from "../ui/Ago.vue";
import Hint from "../ui/Hint.vue";
import Switch from "../ui/Switch.vue";
import IconBtn from "../ui/IconBtn.vue";
import Notice from "../ui/Notice.vue";
import FilterPreview from "./FilterPreview.vue";
import FilterStyles from "./FilterStyles.vue";

/** `active`: trang đang thật sự mở, chỉ lúc đó mới đặt nút cài lên đầu trang. */
const props = defineProps<{ active: boolean; view: string }>();

const STRICTNESS = ["Soft", "Regular", "Semi-Strict", "Strict", "Very Strict", "Uber Strict", "Uber Plus Strict"];
const STYLES = [
  { id: "", label: "Default" }, { id: "AURA", label: "Aura" }, { id: "COBALT", label: "Cobalt" }, { id: "CUSTOMSOUNDS", label: "Custom Sounds" },
  { id: "DARKMODE", label: "Dark Mode" }, { id: "MYTHIC", label: "Mythic" }, { id: "NEBULA", label: "Nebula" }, { id: "SUNPRISM", label: "Sunprism" },
  { id: "VAAL", label: "Vaal" }, { id: "ZEN", label: "Zen" },
];
/** `name`: tên đầy đủ, khi nhãn trên trang là bản rút gọn. */
const PARTS: { id: "unique" | "currency" | "base" | "highTier" | "buildBases"; label: string; name?: string; hint: string }[] = [
  { id: "unique", label: "Unique", hint: "Giá poe.ninja. Base có cả unique rẻ thì vẫn hiện, nhặt lên mới biết." },
  { id: "currency", label: "Currency, rune, omen, gem", name: "Currency, rune, essence, omen, gem", hint: "Giá poe.ninja" },
  { id: "base", label: "Chỉ hiện base trắng bán được", hint: "Theo bảng ở tab Giá base trắng. Base trắng khác bị ẩn ở map, trừ món thừa socket, quality hoặc để dùng Orb of Chance. Tắt: như filter gốc." },
  { id: "highTier", label: "Chưa nhận dạng, mod tier cao", name: "Magic và Rare chưa nhận dạng, mod tier cao", hint: "Có cơ hội đáng giá, chưa đo được giá trước khi nhận dạng" },
  { id: "buildBases", label: "Base đồ của build đang chơi", hint: "Normal và Magic, ilvl 75 trở lên, kể cả base rẻ" },
];

const STAGE_NAMES = ["Campaign", "Map tier 1–10", "Map tier 11+"];
const strict = ref(2);
/** Mức của ba chặng khi tự chặt dần; null = một mức. */
const stages = ref<[number, number, number] | null>(null);
/** Tăng sau mỗi lần cài để khung xem trước đọc lại file. */
const installs = ref(0);
/** Mức, style, chặng đã lưu xong: khung xem trước tải lại theo đó. */
const picked = ref("");
/** Lựa chọn của bản đã cài; ngưỡng giá đổi thì khung xem trước vẫn đọc bản đã cài. */
const applied = ref("");
const style = ref("");
const auto = ref(false);
const extra = ref<FilterExtra | null>(null);
const status = ref<FilterStatus | null>(null);
const bases = ref<BaseValue[]>([]);
const busy = ref(false);
const measuring = ref<string | null>(null);
const err = ref<string | null>(null);
/** Đã đổi lựa chọn sau lần cài gần nhất. */
const dirty = ref(false);

const run = async (f: () => Promise<unknown>) => {
  err.value = null;
  try {
    await f();
  } catch (e) {
    err.value = String(e);
  }
};
onMounted(() => run(async () => {
  const c = (await api.getState()).config;
  strict.value = c.filterStrictness ?? 2;
  style.value = c.filterStyle ?? "";
  stages.value = c.filterStages ?? null;
  applied.value = pick();
  auto.value = c.filterAutoUpdate ?? false;
  extra.value = c.filterExtra;
  bases.value = await api.filterBases();
  // "Luôn hiện base này" bấm ở cửa sổ Kiểm giá trong lúc trang này đang mở.
  off = await listen<Config>("prefs-changed", (ev) => {
    const keep = ev.payload.filterExtra?.keep;
    if (!extra.value || !keep || JSON.stringify(keep) === JSON.stringify(extra.value.keep)) return;
    extra.value.keep = keep;
    dirty.value = true;
  });
  await readStatus();
}));
let off: UnlistenFn | null = null;
onUnmounted(() => { off?.(); window.removeEventListener("focus", refocus); });
async function readStatus() {
  status.value = await api.filterStatus(false);
  dirty.value = !!status.value.installedFile && !status.value.applied;
}
/** Vừa đổi filter trong game rồi quay lại app: đọc lại filter game đang chọn. */
const refocus = () => { if (props.active && !busy.value) void readStatus().catch(() => {}); };
window.addEventListener("focus", refocus);
watch(() => props.active, refocus);

/** Game chỉ đọc file lúc tải lại: đã cài mà chưa bấm tải lại thì nhắc. */
const waiting = ref(false);
const said = ref<string | null>(null);
const inGame = computed(() => !!status.value?.installedFile && status.value.inGame === status.value.installedFile);
const reload = () => run(async () => {
  said.value = null;
  const r = await api.chatQuick("cmdReloadFilter");
  if (r.sent) waiting.value = false;
  said.value = r.sent ? "Đã gửi lệnh tải lại filter vào chat của game." : `Đã chép ${r.text}, dán vào ô chat trong game.`;
});
/** Mức, style, chặng: những thứ quyết định file NeverSink nào. */
const pick = () => JSON.stringify([strict.value, style.value, stages.value]);
const save = (changed = true) => run(async () => {
  if (!extra.value) return;
  await api.setFilterPrefs(strict.value, style.value, auto.value, extra.value, stages.value);
  picked.value = pick();
  if (changed) dirty.value = true;
});
async function install() {
  busy.value = true;
  await run(async () => {
    status.value = await api.filterInstall();
    dirty.value = false;
    waiting.value = true;
    said.value = null;
    applied.value = pick();
    installs.value++;
  });
  busy.value = false;
}
function setStyle(v: string) {
  style.value = v;
  void save();
}
function setLevel(v: string) {
  if (v === "auto") stages.value = [2, 3, 4];
  else {
    stages.value = null;
    strict.value = Number(v);
  }
  void save();
}
const key = (b: BaseValue) => `${b.base}|${b.ilvl}`;
async function measure(b: BaseValue) {
  measuring.value = key(b);
  await run(async () => {
    const v = await api.filterBaseMeasure(b.base, b.ilvl);
    bases.value = bases.value.map((x) => (key(x) === key(v) ? v : x));
    dirty.value = true;
  });
  measuring.value = null;
}
function setMin(k: "minEx" | "baseMinEx", v: number | null) {
  if (!extra.value || v == null || v < 0.1) return;
  extra.value[k] = v;
  void save();
}
function setGem(v: number | null) {
  if (!extra.value) return;
  extra.value.skillGemMin = Math.min(20, Math.max(0, Math.floor(v ?? 0)));
  void save();
}
const drop = (base: string) => run(async () => {
  const next = await api.filterKeep(base, 0, false);
  if (extra.value) extra.value.keep = next.keep;
  dirty.value = true;
});

const rep = computed(() => status.value?.extra ?? null);
const byPrice = (l: FilterValued[]) => [...l].filter((x) => x.ex != null).sort((a, b) => b.ex! - a.ex!);
const hidden = computed(() => byPrice(rep.value?.hidden ?? []));
const raised = computed(() => byPrice(rep.value?.raised ?? []));
const color = (v: FilterValued) => ({ unique: "var(--r-unique)", currency: "var(--r-currency)", base: "var(--r-normal)", keep: "var(--r-normal)" })[v.kind];
const title = (v: FilterValued) => (v.kind === "unique" ? `${v.label} (${v.base})` : v.base);
const button = computed(() =>
  busy.value ? "Đang cài, khoảng 1 phút…" : !status.value?.installedFile ? "Cài filter"
    : newer.value ? `Cập nhật lên ${status.value.latestTag}` : dirty.value ? "Cài lại để áp dụng" : "Cài lại theo giá hôm nay");
const newer = computed(() => !!status.value?.latestTag && status.value.installedTag !== status.value.latestTag);
const shown = computed(() => bases.value.filter((b) => (b.ex ?? 0) >= (extra.value?.baseMinEx ?? 10) || key(b) === measuring.value));
const rest = computed(() => bases.value.filter((b) => !shown.value.includes(b)));
/** Bảng dài chia đôi thành hai cột. */
const halves = (l: BaseValue[]) => (l.length ? [l.slice(0, Math.ceil(l.length / 2)), l.slice(Math.ceil(l.length / 2))].filter((x) => x.length) : []);
/** "2026-12-22" → hôm nay, hôm qua, 3 ngày. */
function age(at: string | null): string {
  if (!at) return "Đo";
  const [y, m, d] = at.split("-").map(Number), now = new Date();
  const days = Math.round((new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime() - new Date(y, m - 1, d).getTime()) / 86_400_000);
  return days <= 0 ? "hôm nay" : days === 1 ? "hôm qua" : `${days} ngày`;
}
</script>

<template>
  <div class="fp">
    <Teleport v-if="active" defer to="#page-actions">
      <button v-if="inGame" type="button" :class="{ primary: waiting && !dirty }" title="Gửi /reloaditemfilter vào chat của game" :disabled="busy" @click="reload">Tải lại trong game</button>
      <button type="button" :class="{ primary: !status?.installedFile || dirty || newer }" :disabled="busy || !status?.dirExists" @click="install">{{ button }}</button>
    </Teleport>

    <Notice v-if="status && !status.dirExists" kind="error">Không thấy thư mục {{ status.dir }}. Mở game một lần để game tạo thư mục.</Notice>
    <Notice v-if="err" kind="error">{{ err }}</Notice>
    <Notice v-if="status?.installedFile && !inGame" kind="warn"><template v-if="status.inGame">Game đang dùng <b>{{ status.inGame.replace(".filter", "").trim() }}</b>.</template> Trong game, vào Options → Item Filter, chọn <b>VPoe2</b> một lần. Từ đó đổi gì cũng chỉ cần bấm nút Tải lại trong game.</Notice>
    <Notice v-else-if="dirty" kind="warn">Lựa chọn mới chưa có trong filter. Bấm Cài lại để áp dụng.</Notice>
    <Notice v-else-if="waiting" kind="info">Đã ghi filter mới, giá lấy trong vòng một giờ qua. Bấm Tải lại trong game để thấy thay đổi.</Notice>
    <Notice v-if="said" kind="info">{{ said }}</Notice>

    <div v-show="view === 'look'">
      <div class="pane look">
        <FilterPreview
          v-if="status" :title="STYLES.find((s) => s.id === style)?.label ?? style"
          :installed="!picked || picked === applied" :rev="`${picked}|${installs}`"
        >
          <label class="lv"><span class="dim">Mức lọc</span>
            <select :value="stages ? 'auto' : String(strict)" @change="setLevel(($event.target as HTMLSelectElement).value)">
              <option value="auto">Tự chặt dần</option>
              <option v-for="(n, i) in STRICTNESS" :key="i" :value="String(i)">{{ n }}</option>
            </select>
          </label>
        </FilterPreview>
        <div v-if="stages" class="stages" title="Vào vùng nào thì filter tự đổi mức, không phải tải lại trong game.">
          <label v-for="(s, k) in STAGE_NAMES" :key="s"><span class="dim">{{ s }}</span>
            <select v-model.number="stages[k]" @change="save()"><option v-for="(n, i) in STRICTNESS" :key="i" :value="i">{{ n }}</option></select>
          </label>
        </div>
      </div>
      <FilterStyles :model-value="style" :items="STYLES" @update:model-value="setStyle" />
      <p v-if="status?.installedFile" class="dim">Đã cài NeverSink {{ status.installedTag ?? "?" }}<template v-if="rep">, <Ago :at="new Date(rep.at * 1000).toISOString()" /></template>.</p>
      <p v-else-if="status" class="dim">Chưa cài filter nào. Chọn style rồi bấm nút cài.</p>
    </div>

    <div v-if="extra" v-show="view === 'keep'" class="cols">
      <section class="pane">
        <div class="h">
          <h2>Giữ lại món đáng giá <Hint text="Filter gốc của NeverSink, thêm phần giữ lại món đáng giá mà filter gốc ẩn hoặc làm mờ." /></h2>
          <Switch v-model="extra.on" label="Giữ lại món đáng giá" @update:model-value="save()" />
        </div>
        <p v-if="!extra.on" class="dim">Tắt: dùng nguyên filter NeverSink</p>
        <template v-else>
          <div v-for="p in PARTS" :key="p.id" class="h ln">
            <span>{{ p.label }} <Hint :text="p.hint" /></span>
            <Switch v-model="extra[p.id]" :label="p.name ?? p.label" @update:model-value="save()" />
          </div>
        </template>
      </section>

      <div class="stack">
        <section v-if="extra.on" class="pane">
          <h2>Ngưỡng</h2>
          <label class="h" title="Unique, currency từ bao nhiêu Exalted">Unique, currency từ
            <span class="num"><input type="number" min="0.1" step="1" aria-label="Ngưỡng Exalted" :value="extra.minEx" @change="setMin('minEx', num(($event.target as HTMLInputElement).value))" /><span>Ex</span></span>
          </label>
          <label v-if="extra.base" class="h ln" title="Base trắng từ bao nhiêu Exalted">Base trắng từ
            <span class="num"><input type="number" min="0.1" step="1" aria-label="Ngưỡng Exalted của base trắng" :value="extra.baseMinEx" @change="setMin('baseMinEx', num(($event.target as HTMLInputElement).value))" /><span>Ex</span></span>
          </label>
          <div class="h ln">
            <span>Uncut Skill Gem từ level <Hint text="Ẩn level thấp hơn ở map; lúc chơi Campaign vẫn hiện. 0: như filter gốc." /></span>
            <span class="num"><input type="number" min="0" max="20" step="1" aria-label="Uncut Skill Gem từ level" :value="extra.skillGemMin" @change="setGem(num(($event.target as HTMLInputElement).value))" /><span /></span>
          </div>
        </section>
        <section class="pane">
          <h2>Base luôn hiện</h2>
          <div v-for="k in extra.keep" :key="k.base" class="h">
            <span><span class="nm">{{ k.base }}</span> <span class="dim">ilvl {{ k.ilvl }}+</span></span>
            <IconBtn icon="close" :tip="`Bỏ ${k.base}`" @click="drop(k.base)" />
          </div>
          <p class="dim">Bấm Alt+E lên một món rồi chọn "Luôn hiện base này".</p>
        </section>
      </div>

      <section class="pane wide">
        <div class="h">
          <h2>Lần cài gần nhất</h2>
          <label class="auto"><span class="dim">Tự cập nhật khi mở app</span> <Hint text="Khi có bản NeverSink mới hoặc giá đã cũ hơn 1 ngày" /> <Switch v-model="auto" label="Tự cập nhật khi mở app" @update:model-value="save(false)" /></label>
        </div>
        <p v-if="!extra.on || !rep" class="dim">Chưa thêm món nào vào filter gốc.</p>
        <template v-else>
          <p v-if="rep.whiteOnly" class="dim">Đã ẩn base trắng ngoài danh sách bán được.</p>
          <p v-if="rep.priceError" class="warnbox">Giá poe.ninja chưa đủ: {{ rep.priceError }}. Cài lại sau để có đủ.</p>
          <p v-else-if="!hidden.length && !raised.length" class="dim">NeverSink đã hiện rõ mọi món từ {{ rep.minEx }} Exalted.</p>
          <details v-if="hidden.length">
            <summary>{{ hidden.length }} món filter gốc đang ẩn</summary>
            <ul class="vals"><li v-for="v in hidden" :key="v.kind + v.base + v.ilvl"><span :style="{ color: color(v) }">{{ title(v) }}</span><b>{{ fmtEx(v.ex!) }} Ex</b></li></ul>
          </details>
          <details v-if="raised.length">
            <summary>{{ raised.length }} món được làm nổi hơn</summary>
            <ul class="vals"><li v-for="v in raised" :key="v.kind + v.base + v.ilvl"><span :style="{ color: color(v) }">{{ title(v) }}</span><b>{{ fmtEx(v.ex!) }} Ex</b></li></ul>
          </details>
        </template>
      </section>
    </div>

    <div v-show="view === 'base'">
      <Notice v-if="extra && !(extra.on && extra.base)" kind="info">Phần base trắng đang tắt ở tab Món giữ lại, bảng này chưa được dùng.</Notice>
      <component :is="g.folded ? 'details' : 'div'" v-for="g in [{ list: shown, folded: false }, { list: rest, folded: true }]" :key="String(g.folded)">
        <summary v-if="g.folded && g.list.length">{{ g.list.length }} base dưới ngưỡng hoặc chưa đo</summary>
        <div class="cols">
          <section v-for="(half, i) in halves(g.list)" :key="i" class="pane">
            <table class="dt bt">
              <thead><tr><th>Base</th><th class="n">ilvl</th><th class="n">Giá</th><th class="n">Đã đo</th></tr></thead>
              <tbody>
                <tr v-for="b in half" :key="key(b)">
                  <td class="nm" :title="b.base">{{ b.base }}</td>
                  <td class="n dim">{{ b.ilvl ? `${b.ilvl}+` : "bất kỳ" }}</td>
                  <td class="n"><b v-if="b.ex != null">{{ fmtEx(b.ex) }} Ex</b><span v-else class="dim">{{ b.at ? "không có tin" : "chưa đo" }}</span></td>
                  <td class="n"><button type="button" class="lk ms" :disabled="!!measuring" :title="b.at ? `Đo ngày ${b.at}. Bấm để đo lại: 1 lượt tìm trên chợ` : 'Bấm để đo: 1 lượt tìm trên chợ'" @click="measure(b)">{{ measuring === key(b) ? "đang đo…" : age(b.at) }}</button></td>
                </tr>
              </tbody>
            </table>
          </section>
        </div>
      </component>
      <p class="dim">{{ shown.length }} base từ {{ extra?.baseMinEx ?? 10 }} Ex. Giá ước từ các tin mua ngay rẻ nhất trên chợ; bấm vào cột Đã đo để đo lại một dòng.</p>
    </div>
  </div>
</template>

<style scoped>
.fp { container-type: inline-size; }
p { margin: var(--s2) 0 0; }
.look { padding: 0; overflow: hidden; margin-bottom: var(--s3); }
.lv { display: flex; align-items: center; gap: var(--s2); margin-left: auto; }
.lv select { width: 150px; }
.stages { display: flex; flex-wrap: wrap; gap: var(--s2) var(--s4); padding: var(--s2) var(--s4); border-top: 1px solid var(--border-faint); }
.stages label { display: flex; align-items: center; gap: var(--s2); }
.stages select { width: 112px; }
.cols { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--s3); align-items: start; }
.stack { display: flex; flex-direction: column; gap: var(--s3); min-width: 0; }
.wide { grid-column: 1 / -1; }
@container (max-width: 620px) { .cols { grid-template-columns: minmax(0, 1fr); } }
.h { display: flex; align-items: center; justify-content: space-between; gap: var(--s3); min-height: 32px; }
.h > :first-child { min-width: 0; }
.ln { border-top: 1px solid var(--border-faint); }
.auto { display: flex; align-items: center; gap: var(--s1); }
.num { display: flex; align-items: center; gap: var(--s1); flex: none; }
.num input { width: 64px; text-align: right; }
.num span { width: 18px; }
.vals { columns: 2; column-gap: var(--s5); list-style: none; padding: 0; margin: 0; }
.vals li { display: flex; justify-content: space-between; gap: var(--s3); min-height: 28px; align-items: center; border-bottom: 1px solid var(--border-faint); break-inside: avoid; }
.vals b { white-space: nowrap; }
.nm { color: var(--r-normal); }
.bt { width: 100%; }
.bt td { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.bt td.nm { width: 100%; max-width: 0; }
.bt .n { padding-left: var(--s2); }
.ms { color: var(--dim); font-weight: 400; }
tr:hover .ms, .ms:focus-visible { color: var(--gold); }
details .cols { margin-top: var(--s2); }
</style>
