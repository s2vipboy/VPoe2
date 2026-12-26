<script setup lang="ts">
// Một dòng: thay món đang mặc bằng món này thì DPS, EHP, Life đổi bao nhiêu (pob2). Chưa tính được thì không hiện gì.
import { computed, ref, watch } from "vue";
import { api, fmtNum, type CheckResult, type GearStatus, type SlotResult, type WearSlot } from "../../api";
import { slotLabel } from "../../character";
import { deltaClass, gearText } from "../../price";

const props = defineProps<{ text: string; /** Tăng khi có món mới hoặc đổi build. */ seq: number }>();
const busy = ref(false);
const result = ref<CheckResult | null>(null);
/** Đồ đang so; null = build mẫu. */
const gear = ref<GearStatus | null>(null);
let run = 0;
watch(() => props.seq, async () => {
  const my = ++run;
  result.value = null;
  busy.value = true;
  api.pobCurrentStatus().then((g) => { if (my === run) gear.value = g; }).catch(() => {});
  try {
    const r = await api.checkItem(props.text);
    if (my === run) result.value = r;
  } catch { /* lỗi pob2 và câu xác nhận hiệu ứng: xem ở Build → Nâng cấp */ } finally {
    if (my === run) busy.value = false;
  }
}, { immediate: true });

const pct = (before: number, after: number) => (before ? ((after - before) / Math.abs(before)) * 100 : 0);
/** Ô lợi nhất khi món mặc được nhiều ô. */
const best = computed<SlotResult | null>(() => {
  const sc = (s: SlotResult) => pct(s.dpsBefore, s.dpsAfter) + pct(s.ehpBefore, s.ehpAfter);
  return [...(result.value?.results ?? [])].sort((a, b) => sc(b) - sc(a))[0] ?? null;
});
const parts = computed(() => {
  const b = best.value;
  return b ? ([["DPS", b.dpsBefore, b.dpsAfter], ["EHP", b.ehpBefore, b.ehpAfter], ["Life", b.lifeBefore, b.lifeAfter]] as const).map(([k, x, y]) => ({ k, v: pct(x, y) })) : [];
});
const sgn = (v: number) => (Math.abs(v) < 0.05 ? "0" : (v > 0 ? "+" : "−") + fmtNum(Math.abs(v), 1));

// ---- "Tôi đang mặc món này" (menu ⋯): thay đúng một ô trong đồ đang so ----
const choices = ref<WearSlot[] | null>(null);
const wornAt = ref<string | null>(null);
const wearing = ref(false);
const err = ref<string | null>(null);
async function wear(slot?: string) {
  if (wearing.value) return;
  wearing.value = true;
  err.value = null;
  try {
    if (!slot) {
      const list = await api.wearSlots(props.text);
      if (list.length > 1) { choices.value = list; return; }
      slot = list[0]?.slot;
      if (!slot) { err.value = "Chưa hỗ trợ ô của món này."; return; }
    }
    await api.wearItem(props.text, slot);
    choices.value = null;
    wornAt.value = slot;
  } catch (e) {
    err.value = String(e);
  } finally {
    wearing.value = false;
  }
}
async function undo() {
  err.value = null;
  try { await api.wearUndo(); wornAt.value = null; } catch (e) { err.value = String(e); }
}
defineExpose({ wear });
</script>

<template>
  <section v-if="busy || best || choices || wornAt || wearing || err" class="im">
    <div v-if="busy" class="ln dim"><span class="spin" /> Đang so với đồ đang mặc…</div>
    <div v-else-if="best" class="ln" :title="gearText(gear)">
      <span class="dim">Thay {{ slotLabel(best.slot) }} đang mặc</span>
      <span v-for="x in parts" :key="x.k">{{ x.k }} <b :class="deltaClass(x.v)">{{ sgn(x.v) }}%</b></span>
    </div>
    <div v-if="wornAt" class="ln" role="status"><span class="up">Đã đổi {{ slotLabel(wornAt) }} thành món này.</span><button type="button" class="lk" @click="undo">Hoàn tác</button></div>
    <div v-else-if="choices" class="ln">
      <span>Đang mặc ở ô nào?</span>
      <button v-for="s in choices" :key="s.slot" type="button" :disabled="wearing" :title="s.item ? `thay ${s.item}` : 'đang trống'" @click="wear(s.slot)">{{ slotLabel(s.slot) }}</button>
      <button type="button" class="lk" @click="choices = null">Huỷ</button>
    </div>
    <div v-else-if="wearing" class="dim">Đang thay món trong build…</div>
    <div v-if="err" class="error">{{ err }}</div>
  </section>
</template>

<style scoped>
.ln { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s1) var(--s4); min-height: 20px; }
</style>
