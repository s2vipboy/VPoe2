<script setup lang="ts">
// Bảng Chợ (spec 29): Tìm món · Đổi currency · Theo dõi giá. Chỉ gọi chợ khi người dùng bấm.
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, type QueryDraft, type ShopCatalog } from "../../api";
import { buildItemIndex, buildStatIndex, fillDraft, typeLabel } from "../../shop";
import { loadStatVi, statVi } from "../../statVi";
import { usePrice } from "../item/usePrice";
import PanelShell from "../PanelShell.vue";
import IconBtn from "../ui/IconBtn.vue";
import Notice from "../ui/Notice.vue";
import Segmented from "../ui/Segmented.vue";
import ExchangeTab from "./ExchangeTab.vue";
import FilterForm from "./FilterForm.vue";
import Results from "./Results.vue";
import SavedTab from "./SavedTab.vue";

const TABS = [{ id: "find", label: "Tìm món" }, { id: "exchange", label: "Đổi currency" }, { id: "saved", label: "Theo dõi giá" }];
const tab = ref(TABS.some((t) => t.id === localStorage.getItem("shop.tab")) ? localStorage.getItem("shop.tab")! : "find");
watch(tab, (v) => localStorage.setItem("shop.tab", v));

function stored(): Partial<QueryDraft> | null {
  try {
    return JSON.parse(localStorage.getItem("shop.draft") ?? "null");
  } catch {
    return null;
  }
}
const p = usePrice((d) => api.shopSearch(d));
p.draft = fillDraft(stored());
watch(() => p.draft, (d) => localStorage.setItem("shop.draft", JSON.stringify(d)), { deep: true });

/** Nhóm của base/unique đang chọn (draft không giữ), để gợi ý đúng nút "Hay dùng". */
const group = ref<string | null>(localStorage.getItem("shop.group") || null);
watch(group, (v) => localStorage.setItem("shop.group", v ?? ""));
const label = computed(() => {
  const d = p.draft;
  return d?.name ?? d?.typeLine ?? (d?.category ? typeLabel(d.category)! : (d?.rows[0]?.text ?? "Tìm kiếm"));
});

const catalog = shallowRef<ShopCatalog | null>(null);
const err = ref<string | null>(null);
const viReady = ref(false);
const items = computed(() => buildItemIndex(catalog.value?.items ?? []));
// Chuẩn hoá ~8000 chỉ số một lần, sau khi bảng dịch đã tải.
const stats = computed(() => (viReady.value ? buildStatIndex(catalog.value?.stats ?? [], statVi) : []));
async function load() {
  err.value = null;
  try {
    catalog.value = await api.shopCatalog();
  } catch (e) {
    err.value = String(e);
  }
}
/** Esc: gợi ý đang mở thì đóng gợi ý (Suggest đã chặn), không thì đóng bảng và về game. */
function esc(e: KeyboardEvent) {
  if (e.key === "Escape" && !e.defaultPrevented) void api.panelClose("shop");
}
// Nơi khác mở bảng kèm mục muốn xem (vd ô tìm nhanh → Theo dõi giá).
let unNav: UnlistenFn | null = null;
let dead = false;
function goTab(v: string | null) {
  if (TABS.some((t) => t.id === v)) tab.value = v!;
}
onMounted(async () => {
  const u = await getCurrentWebviewWindow().listen<{ view: string }>("panel-nav", (ev) => goTab(ev.payload.view));
  if (dead) return u();
  unNav = u;
  goTab(await api.panelTakeNav().catch(() => null));
});

const marketErr = ref<string | null>(null);
function openMarket() {
  marketErr.value = null;
  api.openMarket().catch((e) => (marketErr.value = String(e)));
}
onUnmounted(() => {
  dead = true;
  unNav?.();
  window.removeEventListener("keydown", esc);
});
onMounted(() => {
  window.addEventListener("keydown", esc);
  void loadStatVi().then(() => (viReady.value = true));
  void load();
});

function openSaved(d: QueryDraft) {
  p.draft = fillDraft(d);
  group.value = null;
  tab.value = "find";
}
</script>

<template>
  <PanelShell id="shop" title="Chợ" class="shop">
    <template #actions>
      <IconBtn icon="external" tip="Mở trang chợ của GGG (bạn tự đăng nhập và mua)" @click="openMarket" />
    </template>
    <div class="root">
      <Segmented v-model="tab" tabs :items="TABS" label="Mục" />
      <Notice v-if="err" kind="error" action="Thử lại" @action="load">{{ err }}</Notice>
      <Notice v-if="marketErr" kind="error">{{ marketErr }}</Notice>
      <div v-show="tab === 'find'" class="find">
        <div class="col"><FilterForm :p="p" :items="items" :stats="stats" :group="group" @group="group = $event" /></div>
        <div class="col"><Results :p="p" :label="label" /></div>
      </div>
      <div v-show="tab === 'exchange'" class="col"><ExchangeTab :currencies="catalog?.currencies ?? []" /></div>
      <div v-if="tab === 'saved'" class="col"><SavedTab @open="openSaved" /></div>
    </div>
  </PanelShell>
</template>

<style scoped>
/* Bộ lọc và kết quả cuộn riêng: nút Tìm luôn ở đáy cột bộ lọc. */
.shop { container-type: inline-size; }
.shop :deep(.pbody) { overflow: hidden; }
.shop :deep(.pbody > div) { height: 100%; }
.root { display: flex; flex-direction: column; gap: var(--s2); height: 100%; }
.root > .seg { align-self: flex-start; }
.col { flex: 1; min-height: 0; min-width: 0; overflow-y: auto; }
.find { flex: 1; min-height: 0; display: grid; grid-template-columns: 390px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); gap: var(--s4); }
.find > .col { padding-right: var(--s1); }
@container (max-width: 860px) {
  .shop :deep(.pbody) { overflow-y: auto; }
  .shop :deep(.pbody > div), .root { height: auto; }
  .find { display: flex; flex-direction: column; }
  .col { flex: none; overflow: visible; }
}
</style>
