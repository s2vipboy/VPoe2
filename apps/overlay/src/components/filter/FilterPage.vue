<script setup lang="ts">
// Đồ → Filter (spec 30): filter NeverSink + phần VPoe2 thêm cho món từ N Exalted.
import { computed, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, fmtEx, type BaseValue, type Config, type FilterExtra, type FilterStatus, type FilterValued } from "../../api";
import { num } from "../../price";
import Hint from "../ui/Hint.vue";
import Panel from "../ui/Panel.vue";
import Row from "../ui/Row.vue";
import Switch from "../ui/Switch.vue";
import IconBtn from "../ui/IconBtn.vue";

const STRICTNESS = ["Soft", "Regular", "Semi-Strict", "Strict", "Very Strict", "Uber Strict", "Uber Plus Strict"];
const STYLES = ["AURA", "COBALT", "CUSTOMSOUNDS", "DARKMODE", "MYTHIC", "NEBULA", "SUNPRISM", "VAAL", "ZEN"];
const PARTS: { id: "unique" | "currency" | "base" | "highTier" | "build"; label: string; hint: string }[] = [
  { id: "unique", label: "Unique", hint: "Giá poe.ninja. Base có cả unique rẻ thì vẫn hiện, nhặt lên mới biết." },
  { id: "currency", label: "Currency, rune, essence, omen, gem", hint: "Giá poe.ninja" },
  { id: "base", label: "Base trắng bán được", hint: "Theo bảng giá bên dưới, mọi class" },
  { id: "highTier", label: "Magic và Rare chưa nhận dạng, mod tier cao", hint: "Có cơ hội đáng giá, chưa đo được giá trước khi nhận dạng" },
  { id: "build", label: "Base đồ của build đang chơi", hint: "Normal và Magic, ilvl 75 trở lên" },
];

const strict = ref(2);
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
  status.value = await api.filterStatus(false);
}));
let off: UnlistenFn | null = null;
onUnmounted(() => off?.());
const save = (changed = true) => run(async () => {
  if (!extra.value) return;
  await api.setFilterPrefs(strict.value, style.value, auto.value, extra.value);
  if (changed) dirty.value = true;
});
async function install() {
  busy.value = true;
  await run(async () => {
    status.value = await api.filterInstall();
    dirty.value = false;
  });
  busy.value = false;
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
function setMin(v: number | null) {
  if (!extra.value || v == null || v < 0.1) return;
  extra.value.minEx = v;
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
    : status.value.latestTag && status.value.installedTag !== status.value.latestTag ? `Cập nhật lên ${status.value.latestTag}` : "Cài lại theo giá hôm nay");
const shown = computed(() => bases.value.filter((b) => (b.ex ?? 0) >= (extra.value?.minEx ?? 5) || key(b) === measuring.value));
const rest = computed(() => bases.value.filter((b) => !shown.value.includes(b)));
</script>

<template>
  <div class="fp">
    <p class="dim">Filter gốc của NeverSink, thêm phần giữ lại món đáng giá mà filter gốc ẩn hoặc làm mờ.</p>
    <div class="row">
      <label>Mức lọc
        <select v-model.number="strict" @change="save()"><option v-for="(n, i) in STRICTNESS" :key="i" :value="i">{{ n }}</option></select>
      </label>
      <label>Style
        <select v-model="style" @change="save()"><option value="">Default</option><option v-for="s in STYLES" :key="s" :value="s">{{ s }}</option></select>
      </label>
      <button type="button" class="primary" :disabled="busy || !status?.dirExists" @click="install">{{ button }}</button>
    </div>
    <p v-if="dirty && status?.installedFile" class="warnbox" role="status">Đã đổi lựa chọn. Cài lại để áp dụng.</p>
    <p v-if="status && !status.dirExists" class="error">Không thấy thư mục {{ status.dir }}. Mở game một lần để game tạo thư mục.</p>
    <p v-if="err" class="error" role="alert">{{ err }}</p>
    <p v-if="status?.installedFile" class="dim">
      Đã cài bản {{ status.installedTag ?? "?" }}. Trong game: Options → Item Filter, chọn <b>{{ status.installedFile.replace(".filter", "") }}</b> rồi bấm nút tải lại.
    </p>
    <Row label="Tự cập nhật khi mở app" hint="Khi có bản NeverSink mới hoặc giá đã cũ hơn 1 ngày">
      <Switch v-model="auto" label="Tự cập nhật khi mở app" @update:model-value="save(false)" />
    </Row>

    <template v-if="extra">
      <Row label="Giữ lại món đáng giá" hint="Tắt: dùng nguyên filter NeverSink">
        <Switch v-model="extra.on" label="Giữ lại món đáng giá" @update:model-value="save()" />
      </Row>
      <template v-if="extra.on">
        <Row label="Từ bao nhiêu Exalted">
          <input class="n" type="number" min="0.1" step="1" aria-label="Ngưỡng Exalted" :value="extra.minEx" @change="setMin(num(($event.target as HTMLInputElement).value))" />
        </Row>
        <Row v-for="p in PARTS" :key="p.id" :label="p.label" :hint="p.hint">
          <Switch v-model="extra[p.id]" :label="p.label" @update:model-value="save()" />
        </Row>

        <Panel v-if="rep" title="Lần cài gần nhất đã thêm">
          <p v-if="rep.priceError" class="warnbox">Giá poe.ninja chưa đủ: {{ rep.priceError }}. Cài lại sau để có đủ.</p>
          <p v-else-if="!hidden.length && !raised.length" class="dim">NeverSink đã hiện rõ mọi món từ {{ rep.minEx }} Exalted.</p>
          <details v-if="hidden.length" open>
            <summary>{{ hidden.length }} món filter gốc đang ẩn</summary>
            <ul class="vals"><li v-for="v in hidden" :key="v.kind + v.base + v.ilvl"><span :style="{ color: color(v) }">{{ title(v) }}</span><span>{{ fmtEx(v.ex!) }} Ex</span></li></ul>
          </details>
          <details v-if="raised.length">
            <summary>{{ raised.length }} món được làm nổi hơn</summary>
            <ul class="vals"><li v-for="v in raised" :key="v.kind + v.base + v.ilvl"><span :style="{ color: color(v) }">{{ title(v) }}</span><span>{{ fmtEx(v.ex!) }} Ex</span></li></ul>
          </details>
        </Panel>

        <Panel title="Base trắng bán được">
          <template #head><Hint text="Giá ước từ các tin mua ngay rẻ nhất trên chợ. Bấm Đo lại: 1 lượt tìm trên chợ." /></template>
          <table>
            <tr v-for="b in shown" :key="key(b)">
              <td class="nm">{{ b.base }}</td><td class="dim">{{ b.ilvl ? `ilvl ${b.ilvl}+` : "ilvl nào cũng được" }}</td>
              <td class="ex">{{ b.ex != null ? `${fmtEx(b.ex)} Ex` : b.at ? "không có tin" : "chưa đo" }}</td><td class="dim">{{ b.at }}</td>
              <td><button type="button" :disabled="!!measuring" @click="measure(b)">{{ measuring === key(b) ? "Đang đo…" : "Đo lại" }}</button></td>
            </tr>
          </table>
          <details v-if="rest.length">
            <summary>{{ rest.length }} base dưới ngưỡng hoặc chưa đo</summary>
            <table>
              <tr v-for="b in rest" :key="key(b)">
                <td class="nm">{{ b.base }}</td><td class="dim">{{ b.ilvl ? `ilvl ${b.ilvl}+` : "ilvl nào cũng được" }}</td>
                <td class="ex">{{ b.ex != null ? `${fmtEx(b.ex)} Ex` : b.at ? "không có tin" : "chưa đo" }}</td><td class="dim">{{ b.at }}</td>
                <td><button type="button" :disabled="!!measuring" @click="measure(b)">{{ b.at ? "Đo lại" : "Đo" }}</button></td>
              </tr>
            </table>
          </details>
        </Panel>

        <Panel title="Base bạn tự thêm">
          <p v-if="!extra.keep.length" class="dim">Bấm Alt+E lên một món rồi chọn "Luôn hiện base này".</p>
          <div v-for="k in extra.keep" :key="k.base" class="kp">
            <span class="nm">{{ k.base }}</span><span class="dim">ilvl {{ k.ilvl }}+</span>
            <IconBtn icon="close" :tip="`Bỏ ${k.base}`" @click="drop(k.base)" />
          </div>
        </Panel>
      </template>
    </template>
  </div>
</template>

<style scoped>
.fp { max-width: 720px; }
.fp p { margin: var(--s1) 0 var(--s2); }
.row { align-items: end; flex-wrap: wrap; }
.row label { display: flex; flex-direction: column; gap: 2px; color: var(--dim); font-size: var(--fs-s); }
.row select { width: 160px; }
input.n { width: 90px; }
.vals { list-style: none; padding: 0; margin: 0; max-height: 260px; overflow-y: auto; }
.vals li { display: flex; justify-content: space-between; gap: var(--s3); padding: 2px var(--s2) 2px 0; border-bottom: 1px solid var(--border-faint); }
.vals li span:last-child, .ex { white-space: nowrap; font-weight: 600; }
.nm { color: var(--r-normal); }
td:last-child { width: 1%; white-space: nowrap; }
.kp { display: flex; align-items: center; gap: var(--s3); min-height: var(--ctl); }
.kp .dim { flex: 1; }
</style>
