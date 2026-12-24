<script setup lang="ts">
// Nhân vật thật: đọc từ mã PoB2 đã nạp (current.xml, Build → Chọn build → Đồ thật). Game không cho đọc gem/cây trực tiếp,
// nên người chơi xuất mã PoB2 của nhân vật (PoB2 › Import › nhân vật) rồi dán vào đây.
import { computed, onMounted, ref, watch } from "vue";
import { api, type LevelsFile, type Milestone } from "../../api";
import { loadTreeJson, type TreeJson } from "../../tree/treeData";
import { nodeInfo } from "../../tree/levelPlan";
import GemIcon from "../gems/GemIcon.vue";
import { gemInfo } from "../../gems";
import Hint from "../ui/Hint.vue";

const props = defineProps<{ charLevel: number | null | undefined; buildKey: number }>();

const ch = ref<Milestone | null>(null);
const levels = ref<LevelsFile | null>(null);
const tree = ref<TreeJson | null>(null);
const code = ref("");
const busy = ref(false);
const err = ref<string | null>(null);

async function load() {
  ch.value = await api.characterCurrent().catch(() => null);
  levels.value = await api.buildLevels().catch(() => null);
  if (ch.value && !tree.value) tree.value = await loadTreeJson().catch(() => null);
}
onMounted(load);
watch(() => props.buildKey, load);

async function importCode() {
  busy.value = true;
  err.value = null;
  try {
    await api.pobImportCode(code.value.trim());
    code.value = "";
    await load();
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = false;
  }
}

/** Level dùng để so: level trong mã PoB2 (lúc xuất), không có thì level đọc từ Client.txt. */
const lv = computed(() => (ch.value?.level || null) ?? props.charLevel ?? null);
const infos = computed(() => (ch.value && tree.value ? ch.value.nodes.map((id) => nodeInfo(tree.value!, ch.value!.classId, id)) : []));
const isAsc = (id: number) => !!tree.value?.nodes[String(id)]?.a;
/** Điểm passive đã cộng: cây chính (bỏ nút gốc lớp) và ascendancy (bỏ nút gốc ascendancy) đếm riêng. */
const allocated = computed(() => infos.value.filter((n) => n && n.kind !== "classStart" && !isAsc(n.id)).length);
const ascPts = computed(() => infos.value.filter((n) => n && n.kind !== "ascStart" && isAsc(n.id)).length);
const keys = computed(() => infos.value.filter((n) => n && (n.kind === "notable" || n.kind === "keystone")).map((n) => n!.name));
/** Kế hoạch (levels.json): số node build định cộng tới level này. */
const planned = computed(() => {
  const f = levels.value, l = lv.value;
  if (!f || l == null) return null;
  return f.levels.filter((e) => e.level <= l).reduce((s, e) => s + e.add.length, 0);
});
const missing = computed(() => {
  const f = levels.value, l = lv.value, c = ch.value;
  if (!f || l == null || !c) return [];
  const have = new Set(c.nodes);
  return f.levels.filter((e) => e.level <= l).flatMap((e) => e.add).filter((a) => !have.has(a.id)).map((a) => a.name);
});
</script>

<template>
  <div class="card chc">
    <div class="head">
      <span class="lab dim">NHÂN VẬT</span>
      <Hint text="Lấy từ mã PoB2 của nhân vật (PoB2 › Import/Export › nhân vật của bạn › Export). Game không cho app đọc gem và cây trực tiếp." />
      <span v-if="ch" class="dim small">lv {{ ch.level || "?" }}</span>
    </div>

    <template v-if="ch">
      <div v-if="ch.gems.length" class="groups">
        <div v-for="(g, i) in ch.gems" :key="i" class="grp">
          <span class="main gem-name"><GemIcon v-if="gemInfo(g.skill)" :name="g.skill" :size="20" />{{ g.skill }}</span>
          <span v-if="g.supports.length" class="sup dim">
            <span v-for="s in g.supports" :key="s" class="s gem-name"><GemIcon v-if="gemInfo(s)" :name="s" :size="14" />{{ s }}</span>
          </span>
        </div>
      </div>
      <div class="pas">
        <b>{{ allocated }}</b> <span class="dim">điểm passive</span>
        <template v-if="ascPts"> · <b>{{ ascPts }}</b> <span class="dim">ascendancy</span></template>
        <template v-if="planned != null">
          <span class="dim"> · kế hoạch tới lv {{ lv }}: {{ planned }}</span>
        </template>
      </div>
      <div v-if="keys.length" class="chips">
        <span v-for="k in keys.slice(0, 10)" :key="k" class="chip key">{{ k }}</span>
        <span v-if="keys.length > 10" class="dim small">+{{ keys.length - 10 }}</span>
      </div>
      <div v-if="missing.length" class="miss small" :title="missing.join(', ')">
        Chưa cộng theo kế hoạch: {{ missing.slice(0, 4).join(", ") }}<template v-if="missing.length > 4"> +{{ missing.length - 4 }}</template>
      </div>
    </template>

    <div class="imp">
      <input v-model="code" type="text" :placeholder="ch ? 'Dán mã PoB2 mới để cập nhật' : 'Dán mã PoB2 của nhân vật'" @keydown.enter="code.trim() && importCode()" />
      <button :disabled="busy || !code.trim()" @click="importCode">{{ busy ? "Đang nạp…" : "Nạp" }}</button>
    </div>
    <div v-if="err" class="error small">{{ err }}</div>
  </div>
</template>

<style scoped>
.chc { display: flex; flex-direction: column; gap: 8px; }
.head { display: flex; align-items: center; gap: 6px; }
.head .small { margin-left: auto; }
.lab { font-size: var(--fs-s); letter-spacing: 0.04em; }
.groups { display: flex; flex-direction: column; gap: 6px; }
.grp { display: flex; flex-direction: column; gap: 2px; }
.main { display: inline-flex; align-items: center; gap: 6px; font-weight: 600; color: var(--text); }
.sup { display: flex; flex-wrap: wrap; gap: 2px 10px; margin-left: 26px; font-size: var(--fs-s); }
.s { display: inline-flex; align-items: center; gap: 3px; }
.pas { font-size: var(--fs-m); }
.chips { display: flex; flex-wrap: wrap; gap: 4px; }
.chip { padding: 1px 7px; border: 1px solid var(--border-soft); border-radius: 999px; font-size: var(--fs-s); color: var(--text); }
.chip.key { color: var(--k-ascendancy); border-color: var(--k-ascendancy); }
.miss { color: var(--warn); }
.imp { display: flex; gap: 6px; }
.imp input { flex: 1; min-width: 0; }
.small { font-size: var(--fs-s); }
</style>
