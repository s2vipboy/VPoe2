<script setup lang="ts">
// Bảng Atlas (spec 28 §5): chọn kiểu farm, các bước theo thứ tự, node chưa cộng tô xanh trên cây.
import { computed, onMounted, onUnmounted, ref, shallowRef } from "vue";
import { type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, type TreeSpec } from "../../api";
import plans from "../../data/endgame/atlas-plans.json";
import { useSnapshot } from "../../snapshot";
import { nodesByLogId, pathTo } from "../../tree/progress";
import { loadAtlasTreeAssets, type TreeJson } from "../../tree/treeData";
import PassiveTree from "../PassiveTree.vue";
import Icon from "../icons/Icon.vue";
import Notice from "../ui/Notice.vue";

/** panel: chạy trong bảng rời, nhận plan qua panel-nav. */
const props = defineProps<{ panel?: boolean }>();
const PLAN_KEY = "atlas.plan";

const snapshot = useSnapshot();
const tree = shallowRef<TreeJson | null>(null);
const missing = ref(false);
const view = ref<InstanceType<typeof PassiveTree> | null>(null);
const sideOpen = ref(localStorage.getItem("atlas.side") !== "0");
const planId = ref(localStorage.getItem(PLAN_KEY) ?? plans[0]?.id ?? "");

/** Bước đang mở phần "vì sao". */
const openStep = ref(-1);
function show(i: number, id: string | null) {
  openStep.value = i;
  if (id) view.value?.focus(id);
}
function fitTo(ev: Event) {
  const el = ev.target as HTMLSelectElement;
  if (el.value) view.value?.fitSection(el.value);
  else view.value?.fit();
}
function toggleSide() {
  sideOpen.value = !sideOpen.value;
  localStorage.setItem("atlas.side", sideOpen.value ? "1" : "0");
}
function pick(id: string | null | undefined) {
  if (!id || !plans.some((p) => p.id === id)) return;
  planId.value = id;
  localStorage.setItem(PLAN_KEY, id);
}

// Chuỗi khoá để spec chỉ đổi khi tập node đổi (log cập nhật liên tục).
const realKey = computed(() => (snapshot.value?.state.atlasAllocated ?? []).join(","));
const allocated = computed(() => (realKey.value ? realKey.value.split(",") : []));
// Log ghi id chuỗi "AtlasXxx"; cây vẽ và tìm đường theo khoá node.
const realNodes = computed(() => {
  const m = tree.value ? nodesByLogId(tree.value) : new Map<string, number>();
  return allocated.value.map((a) => m.get(a)).filter((x): x is number => x !== undefined);
});
const specs = computed<TreeSpec[]>(() => [{
  title: "Atlas", treeVersion: null, classId: null, ascendClassId: null, ascendancyId: null,
  nodes: realNodes.value,
}]);

const byName = computed(() => {
  const m = new Map<string, string>();
  for (const [id, n] of Object.entries(tree.value?.nodes ?? {})) if (!m.has(n.n)) m.set(n.n, id);
  return m;
});
const plan = computed(() => plans.find((p) => p.id === planId.value) ?? plans[0]);
const steps = computed(() => {
  const real = new Set(realNodes.value.map(String));
  return (plan.value?.steps ?? []).map((s) => ({
    why: s.why,
    nodes: s.nodes.map((name) => {
      const id = byName.value.get(name) ?? null;
      const done = !!id && real.has(id);
      // chưa có log thì không biết còn thiếu mấy điểm
      const points = id && !done && real.size && tree.value ? pathTo(tree.value, real, id)?.length ?? null : null;
      return { name, id, done, points };
    }),
  }));
});
const todo = computed(() => steps.value.flatMap((s) => s.nodes).flatMap((n) => (n.id && !n.done ? [n.id] : [])));
const sections = computed(() => [...new Set(Object.values(tree.value?.nodes ?? {}).map((n) => n.sec).filter((x): x is string => !!x))]);
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

let unlisten: UnlistenFn | null = null;
let dead = false;
onMounted(async () => {
  loadAtlasTreeAssets().then((a) => { tree.value = a.tree; }).catch(() => { missing.value = true; });
  if (!props.panel) return;
  const u = await getCurrentWebviewWindow().listen<{ view: string }>("panel-nav", (ev) => pick(ev.payload.view));
  if (dead) return u();
  unlisten = u;
  pick(await api.panelTakeNav().catch(() => null));
});
onUnmounted(() => {
  dead = true;
  unlisten?.();
});
</script>

<template>
  <div class="av">
    <aside v-if="sideOpen || missing" class="side" :class="{ wide: missing }">
      <Notice v-if="missing" kind="info">Bản này không kèm hình cây Atlas. Các bước bên dưới vẫn theo được trong game.</Notice>
      <div class="ln">
        <select :value="planId" aria-label="Kiểu farm" @change="pick(($event.target as HTMLSelectElement).value)">
          <option v-for="p in plans" :key="p.id" :value="p.id">{{ p.name }}</option>
        </select>
        <button v-if="!missing" type="button" title="Thu gọn danh sách bước" @click="toggleSide">Ẩn</button>
      </div>
      <div class="dim">{{ plan?.goal }}. {{ allocated.length || missing ? "Thứ tự theo guide, chưa tính đường nối." : "Bật Tự theo dõi để thấy node đã cộng." }}</div>
      <ol>
        <li v-for="(s, i) in steps" :key="i">
          <span class="i dim">{{ i + 1 }}</span>
          <div>
            <button
              v-for="n in s.nodes" :key="n.name" type="button" class="node" :class="{ done: n.done, on: openStep === i }"
              :title="s.why" @click="show(i, n.id)"
            >
              <span>{{ n.name }}</span>
              <Icon v-if="n.done" name="check" :size="14" />
              <span v-else-if="n.points" class="dim pts" title="Số điểm còn phải cộng để tới node">{{ n.points }} điểm</span>
            </button>
            <div v-if="openStep === i" class="dim why">{{ s.why }}</div>
          </div>
        </li>
      </ol>
    </aside>
    <PassiveTree v-if="!missing" ref="view" class="main" kind="atlas" :specs="specs" :allocated="allocated" :highlight="todo" no-power>
      <button v-if="!sideOpen" type="button" @click="toggleSide">Các bước</button>
      <select class="sec" aria-label="Tới nhánh" @change="fitTo">
        <option value="">Cả cây</option>
        <option v-for="s in sections" :key="s" :value="s">{{ cap(s) }}</option>
      </select>
    </PassiveTree>
  </div>
</template>

<style scoped>
.av { display: flex; gap: var(--s4); height: 100%; min-height: 0; flex: 1; }
.side { width: 270px; flex: none; min-height: 0; display: flex; flex-direction: column; gap: var(--s2); }
.side.wide { width: auto; flex: 1; max-width: 540px; }
.ln { display: flex; gap: var(--s2); }
.ln select { flex: 1; min-width: 0; }
.ln button, .sec { flex: none; }
.sec { width: 130px; }
/* Mép dưới mờ dần để hàng cuối không bị cắt ngang chữ. */
ol { flex: 1; min-height: 0; overflow-y: auto; margin: 0; padding: 0 var(--s2) var(--s4) 0; list-style: none; mask-image: linear-gradient(#000 calc(100% - var(--s4)), transparent); }
li { display: grid; grid-template-columns: 16px minmax(0, 1fr); gap: var(--s1); padding: var(--s1) 0; border-top: 1px solid var(--border-faint); }
li:first-child { border-top: 0; }
.i { line-height: 28px; }
.node { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); width: 100%; text-align: left; font-weight: 400; background: transparent; border-color: transparent; padding: 0 var(--s1); }
.node:hover:not(:disabled) { background: var(--raise); border-color: transparent; }
.node.on { color: var(--gold); }
.node.done { color: var(--ok); }
.pts { flex: none; white-space: nowrap; }
.why { padding: 0 var(--s1) var(--s1); }
.main { flex: 1; min-width: 0; }
@container (max-width: 500px) {
  .av { flex-direction: column; }
  .side { width: auto; max-height: 40%; }
}
</style>
