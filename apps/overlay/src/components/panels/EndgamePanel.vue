<script setup lang="ts">
// Bảng Endgame: nhận panel-nav và tự chuyển mục theo vùng đang đứng.
import { onMounted, onUnmounted, ref, watch } from "vue";
import { type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api } from "../../api";
import { zoneTarget } from "../../endgame";
import { useSnapshot } from "../../snapshot";
import EndgameView from "../endgame/EndgameView.vue";
import PanelShell from "../PanelShell.vue";

const nav = ref<{ view: string; n: number } | null>(null);
let n = 0;
const go = (view: string) => { nav.value = { view, n: ++n }; };

/** Người dùng vừa bấm trong 30 s thì không tự chuyển. */
let touched = 0;
const touch = () => { touched = Date.now(); };

const snapshot = useSnapshot();
watch(() => snapshot.value?.state.zone, (zone) => {
  const t = zoneTarget(zone);
  if (t && Date.now() - touched > 30_000) go(`${t.tab}:${t.id}`);
});

let un: UnlistenFn | null = null;
let dead = false;
onMounted(async () => {
  const u = await getCurrentWebviewWindow().listen<{ view: string }>("panel-nav", (ev) => go(ev.payload.view));
  if (dead) return u();
  un = u;
  const first = await api.panelTakeNav().catch(() => null);
  if (first) {
    touch(); // mở đúng mục được yêu cầu, không để vùng đang đứng đè lên
    go(first);
  }
});
onUnmounted(() => {
  dead = true;
  un?.();
});
</script>

<template>
  <PanelShell id="endgame" title="Endgame" auto-height :share="0.6">
    <div @pointerdown="touch" @keydown="touch"><EndgameView :nav="nav" /></div>
  </PanelShell>
</template>
