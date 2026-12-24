<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from "vue";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, fmtNum, type AnointFlag, type AnointResult } from "../../api";
import { gdStatus } from "../../gamedata";
import { statViParts } from "../../statVi";
import Hint from "../ui/Hint.vue";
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
function cls(v: number | null): string {
  return v == null || Math.abs(v) < 0.05 ? "" : v > 0 ? "up" : "down";
}
</script>

<template>
  <div class="panel af">
    <h3>Anoint</h3>
    <div class="row">
      <button :disabled="busy" @click="rank">Xếp theo build</button>
      <Hint text="Anoint (Instill amulet): PoB2 thêm 'Allocates <notable>' vào amulet đang đeo rồi tính lại điểm." />
      <span v-if="busy" class="dim">{{ prog.done }}/{{ prog.total }}</span>
    </div>
    <div v-if="busy" class="af-prog"><span :style="{ width: pctBar + '%' }"></span></div>
    <div v-if="err" class="error">{{ err }}</div>

    <template v-if="result">
      <div class="dim">
        <span :style="{ color: nameColor(result.equipped) }">{{ result.equipped }}</span><template v-if="result.currentAnoint"> · {{ result.currentAnoint }}</template>
      </div>
      <table v-if="top.length" class="af-tbl">
        <thead><tr><th>Anoint</th><th>DPS%</th><th>EHP%</th><th>Công thức</th></tr></thead>
        <tbody>
          <tr v-for="r in top" :key="r.nodeId">
            <td>
              <Tip interactive>
                <span class="af-name">{{ r.name }}</span>
                <template #tip="{ replace }">
                  <template v-for="(s, i) in statsOf(r.nodeId)" :key="i">
                    <div class="af-en">{{ s.en }}</div>
                    <KeywordText v-if="s.vi" :parts="s.vi" @resized="replace" />
                  </template>
                </template>
              </Tip><span v-if="flagOf(r.name)" class="af-flag" :title="flagTip(flagOf(r.name)!)">≠</span></td>
            <td :class="cls(r.dpsPct)">{{ pct(r.dpsPct) }}</td>
            <td :class="cls(r.ehpPct)">{{ pct(r.ehpPct) }}</td>
            <td><span v-for="(e, i) in r.recipe" :key="i" class="chip" :title="fullName.get(e)">{{ e }}</span></td>
          </tr>
        </tbody>
      </table>
      <div v-else class="dim">Không anoint nào đổi điểm.</div>
      <Hint :text="`${result.rows.length} anoint có tác dụng · ${result.zero} không đổi · ${result.invalid} không hợp lệ. Điểm = ${result.stat} + 0.5×EHP.`" />
    </template>

    <div class="row">
      <input :value="q" @input="q = ($event.target as HTMLInputElement).value" class="af-q" placeholder="Tìm anoint (tên / stat)…" />
    </div>
    <div v-if="q.trim() && !matches.length" class="dim">Không khớp.</div>
    <div v-for="a in matches" :key="a.nodeId" class="af-item">
      <div>
        <b>{{ a.name }}</b><span v-if="flagOf(a.name)" class="af-flag" :title="flagTip(flagOf(a.name)!)">≠</span>
        <span v-for="(e, i) in a.recipe" :key="i" class="chip" :title="fullName.get(e)">{{ e }}</span>
      </div>
      <div v-for="(s, i) in a.stats" :key="i" class="af-stat">
        <StatText :text="s" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.af-q { flex: 1; }
.af-prog { height: 6px; background: rgba(255, 255, 255, 0.08); margin: 4px 0; }
.af-prog span { display: block; height: 100%; background: #b8964f; }
.af-tbl { width: 100%; border-collapse: collapse; font-size: var(--fs-m); }
.af-tbl th, .af-tbl td { text-align: left; padding: 2px 6px; }
.af-item { padding: 4px 0; border-top: 1px solid rgba(255, 255, 255, 0.06); font-size: var(--fs-m); }
.af-stat { font-size: var(--fs-s); opacity: 0.85; }
.chip { display: inline-block; margin-left: 4px; padding: 0 6px; font-size: var(--fs-s); border: 1px solid rgba(200, 162, 74, 0.5); border-radius: 8px; }
.af-name { cursor: help; }
.af-en { color: var(--mod); }
.af-flag { margin-left: 4px; color: var(--warn); font-weight: 600; cursor: help; }
</style>
