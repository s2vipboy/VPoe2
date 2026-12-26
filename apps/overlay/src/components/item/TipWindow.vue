<script setup lang="ts">
// Bảng so một tin với món đang xem, trong cửa sổ riêng đứng cạnh Kiểm giá (itemtip.rs). Vẽ xong mới báo cỡ để hiện.
import { nextTick, onMounted, onUnmounted, ref, shallowRef } from "vue";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { api, fmtNum, type TipView } from "../../api";
import { pageZoom } from "../../fitHeight";
import type { CmpRow } from "../../itemCompare";
import { ONLINE } from "../../price";
import { rarityColor } from "../../rarity";
import { applyPrefs, watchPrefs } from "../../theme";

const WIDTH = 480;
const tip = shallowRef<TipView | null>(null); // shallow: `show` so đúng vật vừa nhận
const box = ref<HTMLElement | null>(null);
const width = ref(WIDTH);
const diff = (r: CmpRow) => (r.diff ? `${r.diff > 0 ? "▲" : "▼"} ${fmtNum(Math.abs(r.diff), 1)}${r.unit}` : r.tone === "up" ? "▲" : r.tone === "down" ? "▼" : "");

async function show(v: TipView) {
  tip.value = v;
  width.value = Math.min(WIDTH, Math.floor(v.room / pageZoom()));
  await nextTick();
  const r = box.value?.getBoundingClientRect();
  if (r && tip.value === v) await api.itemTipPlace(v.seq, r.width, r.height).catch(() => {});
}
let unlisten: UnlistenFn[] = [];
onMounted(async () => {
  applyPrefs((await api.getState()).config);
  unlisten = [await watchPrefs(), await getCurrentWebviewWindow().listen<TipView>("item-tip", (ev) => void show(ev.payload))];
  const waiting = await api.itemTipTake().catch(() => null);
  if (waiting && !tip.value) void show(waiting);
});
onUnmounted(() => unlisten.forEach((u) => u()));
</script>

<template>
  <div v-if="tip" ref="box" class="card" :style="{ width: `${width}px` }" role="tooltip">
    <div class="h"><b :style="{ color: rarityColor(tip.data.rarity) ?? undefined }">{{ tip.data.name }}</b><span v-if="tip.data.ilvl != null" class="dim">ilvl {{ tip.data.ilvl }}</span></div>
    <table>
      <tr><th /><th class="n">Món của bạn</th><th class="n">Món này</th><th class="n">Hơn, kém</th></tr>
      <tr v-for="r in tip.data.cmp" :key="r.label" :class="r.tone || 'eq'"><td>{{ r.label }}</td><td class="n">{{ r.mine ?? "—" }}</td><td class="n"><b>{{ r.theirs ?? "—" }}</b></td><td class="n"><b>{{ diff(r) }}</b></td></tr>
    </table>
    <div class="dim f">
      <span v-if="tip.data.corrupted" class="low">Corrupted. </span>Người bán {{ ONLINE[tip.data.online] }}<template v-if="tip.data.fee != null">, phí {{ fmtNum(tip.data.fee) }} Gold</template>
    </div>
  </div>
</template>

<style scoped>
.card { container-type: inline-size; box-sizing: border-box; margin: 0; padding: var(--s2) var(--s2) var(--s3); background: var(--pop); border: 1px solid var(--rule); border-radius: var(--radius); cursor: default; }
.card:hover { background: var(--pop); }
.h { display: flex; justify-content: space-between; gap: var(--s2); padding: 0 var(--s2) var(--s1); }
.n { text-align: right; white-space: nowrap; }
table { border-collapse: separate; border-spacing: 0 2px; }
th { padding: 0 var(--s2); }
td { height: 28px; padding: 0 var(--s2); border: 0; color: var(--dim); }
td:first-child { width: 100%; }
.up td { background: var(--ok-bg); color: var(--ok); }
.down td { background: var(--warn-bg); color: var(--warn); }
/* Màn hình hẹp: màu và hai con số đã nói hơn kém. */
@container (max-width: 380px) { :is(th, td):nth-child(4) { display: none; } }
.f { padding: var(--s1) var(--s2) 0; }
</style>
