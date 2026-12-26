<script setup lang="ts">
// Instill cho Amulet: passive nào hợp build nhất (pob2 đo), và tra công thức ba emotion.
import { computed, onBeforeUnmount, ref, watch } from "vue";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, fmtNum, type AnointFlag, type AnointResult } from "../../api";
import { gdStatus } from "../../gamedata";
import { statViParts } from "../../statVi";
import { currencyIcon } from "../../currencyIcons";
import { deltaClass } from "../../price";
import { nameColor } from "../../rarity";
import KeywordText from "../ui/KeywordText.vue";
import StatText from "../ui/StatText.vue";
import Tip from "../ui/Tip.vue";
import data from "../../data/anoints.json";

interface Emotion { short: string; name: string }
interface Anoint { name: string; nodeId: number; recipe: string[]; stats: string[] }

const emotions = data.emotions as Emotion[];
const list = data.list as Anoint[];
const fullName = new Map(emotions.map((e) => [e.short, e.name]));
const byNode = new Map(list.map((a) => [a.nodeId, a]));
const statsOf = (nodeId: number) => (byNode.get(nodeId)?.stats ?? []).map((en) => ({ en, vi: statViParts(en) }));

// Spec 18: anoint mà ExileDB (bản đang dùng) không có hoặc ghi công thức khác → cờ ≠ cạnh tên.
const flags = ref<Map<string, AnointFlag>>(new Map());
watch(() => gdStatus.value?.build, async () => {
  try {
    const f = await api.gamedataAnointFlags();
    flags.value = new Map(f.filter((x) => x.kind !== "onlyExile").map((x) => [x.name.toLowerCase(), x]));
  } catch {
    flags.value = new Map();
  }
}, { immediate: true });
function flagOf(name: string): AnointFlag | undefined {
  return flags.value.get(name.toLowerCase());
}
function flagTip(f: AnointFlag): string {
  const src = `ExileDB ${gdStatus.value?.patch ?? ""}`.trim();
  return f.kind === "recipe"
    ? `Công thức theo ${src}: ${f.exile}\nPoB2: ${f.pob}\nKiểm trong game trước khi dùng.`
    : `${src} không có anoint này — có thể đã đổi tên hoặc bị bỏ.\nKiểm trong game trước khi dùng.`;
}

const q = ref("");
const busy = ref(false);
const err = ref<string | null>(null);
const result = ref<AnointResult | null>(null);
const prog = ref({ done: 0, total: list.length });

const matches = computed(() => {
  const s = q.value.trim().toLowerCase();
  if (!s) return [];
  return list.filter((a) => a.name.toLowerCase().includes(s) || a.stats.some((t) => t.toLowerCase().includes(s))).slice(0, 40);
});

const top = computed(() => (result.value?.rows ?? []).slice(0, 20));
const pctBar = computed(() => (prog.value.total ? Math.round((prog.value.done / prog.value.total) * 100) : 0));

let un: UnlistenFn | null = null;
onBeforeUnmount(() => un?.());

async function rank() {
  busy.value = true;
  err.value = null;
  prog.value = { done: 0, total: list.length };
  un?.();
  un = await getCurrentWebviewWindow().listen<{ done: number; total: number }>("anoint-progress", (e) => (prog.value = e.payload));
  try {
    result.value = await api.anointRank();
  } catch (e) {
    err.value = String(e);
  } finally {
    un?.();
    un = null;
    busy.value = false;
  }
}

function pct(v: number | null): string {
  if (v == null) return "—";
  if (Math.abs(v) < 0.05) return "0%";
  return (v > 0 ? "+" : "") + fmtNum(v, 1) + "%";
}
</script>

<template>
  <section class="pane af">
    <div class="hd">
      <button type="button" :class="{ primary: !result }" :disabled="busy" title="pob2 thêm từng passive vào Amulet đang đeo rồi tính lại, khoảng 1 phút." @click="rank">{{ busy ? `Đang thử ${prog.done}/${prog.total}` : result ? "Xếp lại" : "Passive nào hợp build?" }}</button>
      <input :value="q" type="search" placeholder="Tìm passive theo tên hoặc hiệu ứng" aria-label="Tìm passive theo tên hoặc hiệu ứng" @input="q = ($event.target as HTMLInputElement).value" />
    </div>
    <div v-if="busy" class="bar"><i :style="{ width: `${pctBar}%` }" /></div>
    <div v-if="err" class="error">{{ err }}</div>

    <template v-if="q.trim()">
      <div v-if="!matches.length" class="dim">Không có passive nào khớp.</div>
      <div v-for="a in matches" :key="a.nodeId" class="it">
        <div><b>{{ a.name }}</b><span v-if="flagOf(a.name)" class="flag" :title="flagTip(flagOf(a.name)!)">≠</span><div v-for="(s, i) in a.stats" :key="i" class="mod"><StatText :text="s" /></div></div>
        <div class="em"><span v-for="(e, i) in a.recipe" :key="i" :title="fullName.get(e)"><img v-if="currencyIcon(fullName.get(e))" :src="currencyIcon(fullName.get(e))!" alt="" />{{ e }}</span></div>
      </div>
    </template>
    <template v-else-if="result">
      <div><span class="dim">Amulet đang đeo</span> <b :style="{ color: nameColor(result.equipped) }">{{ result.equipped }}</b><span v-if="result.currentAnoint" class="dim">, đang có {{ result.currentAnoint }}</span></div>
      <table v-if="top.length" class="dt">
        <thead><tr><th>Passive</th><th class="n">DPS</th><th class="n">EHP</th><th>Ba emotion, đúng thứ tự</th></tr></thead>
        <tbody>
          <tr v-for="r in top" :key="r.nodeId">
            <td>
              <Tip interactive>
                <span class="nm">{{ r.name }}</span>
                <template #tip="{ replace }">
                  <template v-for="(s, i) in statsOf(r.nodeId)" :key="i">
                    <div class="mod">{{ s.en }}</div>
                    <KeywordText v-if="s.vi" :parts="s.vi" @resized="replace" />
                  </template>
                </template>
              </Tip><span v-if="flagOf(r.name)" class="flag" :title="flagTip(flagOf(r.name)!)">≠</span>
            </td>
            <td class="n" :class="deltaClass(r.dpsPct ?? 0)">{{ pct(r.dpsPct) }}</td>
            <td class="n" :class="deltaClass(r.ehpPct ?? 0)">{{ pct(r.ehpPct) }}</td>
            <td><div class="em"><span v-for="(e, i) in r.recipe" :key="i" :title="fullName.get(e)"><img v-if="currencyIcon(fullName.get(e))" :src="currencyIcon(fullName.get(e))!" alt="" />{{ e }}</span></div></td>
          </tr>
        </tbody>
      </table>
      <div v-else class="dim">Không passive nào làm build mạnh hơn.</div>
    </template>
    <div v-else-if="!busy" class="dim">Bấm nút để pob2 thử {{ list.length }} passive trên Amulet đang đeo, hoặc gõ tên để xem công thức.</div>
  </section>
</template>

<style scoped>
.af { display: flex; flex-direction: column; gap: var(--s2); }
.hd { display: flex; align-items: center; gap: var(--s3); }
.hd button { flex: none; }
.bar { height: 8px; border-radius: var(--rs); background: var(--well); overflow: hidden; }
.bar i { display: block; height: 100%; background: var(--gold); }
.it { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: start; gap: var(--s3); padding: var(--s2) 0; border-top: 1px solid var(--border-faint); }
.mod { color: var(--mod); }
.em { display: grid; grid-template-columns: repeat(3, 104px); }
.em span { display: inline-flex; align-items: center; gap: var(--s1); white-space: nowrap; }
.em img { width: 20px; height: 20px; object-fit: contain; }
.nm { cursor: help; }
.flag { margin-left: var(--s1); color: var(--warn); font-weight: 600; cursor: help; }
</style>
