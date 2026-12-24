<script setup lang="ts">
import Icon from "../icons/Icon.vue";
import { computed, onMounted, ref, watch } from "vue";
import { fmtNum, type BuildView } from "../../api";
import { loadSheet, measureSheet, sheet } from "../../statsStore";
import { statTerm } from "../../terms";
import Term from "../ui/Term.vue";
import IconBtn from "../ui/IconBtn.vue";
import Hint from "../ui/Hint.vue";
import Ago from "../ui/Ago.vue";
import StatTile from "./StatTile.vue";
import ResistBars from "./ResistBars.vue";
import PoolBars from "./PoolBars.vue";
import MaxHitBars from "./MaxHitBars.vue";
import RingStat from "./RingStat.vue";

const props = defineProps<{ build: BuildView }>();

const unsimOpen = ref(false);
const measuring = ref(false);
const err = ref<string | null>(null);

async function loadCached() {
  err.value = null;
  await loadSheet();
}
async function measure() {
  measuring.value = true;
  err.value = null;
  try {
    await measureSheet();
  } catch (e) {
    err.value = String(e);
  } finally {
    measuring.value = false;
  }
}
onMounted(loadCached);
watch(() => props.build, loadCached);

const s = computed(() => sheet.value);
const m = computed(() => props.build.measured);
const ehpSub = computed(() => {
  const { life, energyShield: es } = m.value;
  const parts = [life != null ? `Life ${fmtNum(life)}` : "", es ? `ES ${fmtNum(es)}` : ""].filter(Boolean);
  return parts.length ? parts.join(" · ") : null;
});

/** " · a · b", bỏ phần không có. */
const tail = (...p: (string | null | undefined)[]) => p.filter(Boolean).map((x) => ` · ${x}`).join("");
const stampHint = computed(() => {
  const x = s.value;
  const b = props.build;
  if (!x) return `Số trong plan (chưa đo lại)${tail(b.league, b.patch && `patch ${b.patch}`)}`;
  return `Số đo bằng pob2 ${x.pob2Version ?? "?"} · patch ${x.gamePatch ?? "?"}${tail(b.league, b.patch && `patch build ${b.patch}`)}`;
});

const rings = computed(() => {
  const x = s.value;
  if (!x) return [];
  return [
    { label: "Critical Hit Chance", v: x.critChance, sub: x.critMultiplier != null ? `x${fmtNum(x.critMultiplier, 2)}` : null },
    { label: "Hit Chance", v: x.hitChance, sub: null },
    { label: "Evade Chance", v: x.evadeChance, sub: null },
    { label: "Block Chance", v: x.blockChance, sub: null },
    { label: "Deflect Chance", v: x.deflectChance, sub: null },
  ].filter((r) => r.v != null) as { label: string; v: number; sub: string | null }[];
});

const levelSub = computed(() => {
  const x = s.value;
  if (!x) return null;
  const parts: string[] = [];
  if (x.pointsUsed != null && x.pointsTotal != null) parts.push(`${fmtNum(x.pointsUsed)}/${fmtNum(x.pointsTotal)}`);
  if (x.ascUsed != null && x.ascTotal != null) parts.push(`${fmtNum(x.ascUsed)}/${fmtNum(x.ascTotal)}`);
  return parts.join(" · ") || null;
});
</script>

<template>
  <div class="sp">
    <div class="row">
      <IconBtn icon="refresh" tip="Đo lại bằng pob2" :disabled="measuring" @click="measure" />
      <span v-if="s" class="dim small"><Ago :at="s.measuredAt" /></span>
      <Hint :text="stampHint" />
    </div>
    <div v-if="measuring" class="dim">Đang đo… (lần đầu 10–20 s)</div>
    <div v-if="err" class="error">{{ err }}</div>

    <template v-if="!s">
      <div class="tiles">
        <StatTile :value="fmtNum(m.dps)" label="DPS" />
        <StatTile :value="fmtNum(m.ehp)" label="EHP" :sub="ehpSub" />
        <StatTile :value="m.level != null ? String(m.level) : '?'" label="Level" />
        <StatTile :value="m.spiritFree != null ? String(m.spiritFree) : '?'" label="Spirit" sub="dư" />
      </div>
      <h4><Term en="Resistances" /></h4>
      <ResistBars
        :fire="m.resists.fire" :cold="m.resists.cold" :lightning="m.resists.lightning" :chaos="m.resists.chaos"
      />
    </template>

    <template v-else>
      <div class="tiles">
        <StatTile :value="fmtNum(s.dps)" label="DPS" :sub="s.dpsKey ? statTerm(s.dpsKey).en : null" :sub-vi="s.dpsKey ? statTerm(s.dpsKey).vi : null" />
        <StatTile :value="fmtNum(s.ehp)" label="EHP" />
        <StatTile :value="s.level != null ? String(s.level) : '?'" label="Level" :sub="levelSub" :sub-vi="levelSub ? 'Passive Points / Ascendancy Points (điểm thiên phú / thăng hoa)' : null" />
        <StatTile
          v-if="s.spirit != null" :value="fmtNum(s.spiritUnreserved ?? s.spirit) + ' / ' + fmtNum(s.spirit)"
          label="Spirit" sub="dư / tổng"
        />
      </div>
      <h4><Term en="Resistances" /></h4>
      <ResistBars
        :fire="s.resists.fire" :cold="s.resists.cold" :lightning="s.resists.lightning" :chaos="s.resists.chaos"
        :overcap="s.overcap"
      />
    </template>

    <div v-if="m.redText.length" class="unsim">
      <button class="plain" @click="unsimOpen = !unsimOpen">{{ m.redText.length }} cơ chế chưa mô phỏng <Icon :name="unsimOpen ? 'chevron-down' : 'chevron-right'" :size="14" /></button>
      <ul v-if="unsimOpen">
        <li v-for="(r, i) in m.redText" :key="i">{{ r }}</li>
      </ul>
    </div>

    <slot />

    <template v-if="s">
      <h4>Life / Energy Shield / Mana / Spirit</h4>
      <PoolBars
        :life="s.life" :life-unreserved="s.lifeUnreserved" :energy-shield="s.energyShield"
        :mana="s.mana" :mana-unreserved="s.manaUnreserved" :spirit="s.spirit" :spirit-unreserved="s.spiritUnreserved"
      />
      <h4><Term en="Maximum Hit Taken" /></h4>
      <MaxHitBars
        :phys="s.maxHit.phys" :fire="s.maxHit.fire" :cold="s.maxHit.cold"
        :lightning="s.maxHit.lightning" :chaos="s.maxHit.chaos"
      />
      <div v-if="rings.length" class="rings">
        <RingStat v-for="r in rings" :key="r.label" :value="r.v" :label="r.label" :sub="r.sub" />
      </div>
      <div class="tiles">
        <StatTile v-if="s.armour != null" small :value="fmtNum(s.armour)" label="Armour" />
        <StatTile v-if="s.evasion != null" small :value="fmtNum(s.evasion)" label="Evasion" />
        <StatTile v-if="s.speed != null" small :value="fmtNum(s.speed, 2) + '/s'" label="Attack Speed" />
        <StatTile v-if="s.lifeRegen != null" small :value="fmtNum(Math.abs(s.lifeRegen), 1) + '/s'" :label="s.lifeRegen < 0 ? 'Life Degeneration' : 'Life Regeneration'" />
      </div>
      <ul v-if="s.warnings.length" class="warns dim">
        <li v-for="(w, i) in s.warnings" :key="i">{{ w }}</li>
      </ul>
    </template>

    <div class="dim small">{{ m.engine ?? "?" }}</div>
  </div>
</template>

<style scoped>
.sp { display: flex; flex-direction: column; gap: 8px; }
.small { font-size: var(--fs-s); }
h4 { margin: 4px 0 0; font-size: var(--fs-m); color: var(--dim); font-weight: 600; }
.tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(130px, 1fr)); gap: 8px; }
.rings { display: flex; flex-wrap: wrap; gap: 8px 12px; justify-content: space-around; }
.warns { margin: 0; padding-left: 16px; font-size: var(--fs-s); }
.unsim { border: 1px solid rgba(232, 180, 90, 0.35); border-radius: 8px; padding: 4px 10px; font-size: var(--fs-s); }
.unsim button.plain { border: 0; background: none; color: var(--amber); padding: 2px 0; font-size: var(--fs-s); }
.unsim ul { margin: 4px 0 2px; padding-left: 16px; }
</style>
