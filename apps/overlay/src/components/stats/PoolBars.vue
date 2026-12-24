<script setup lang="ts">
import { computed } from "vue";
import { fmtNum } from "../../api";
import Term from "../ui/Term.vue";
import SpiritBar from "./SpiritBar.vue";

type N = number | null;
const props = defineProps<{
  life: N; lifeUnreserved: N; energyShield: N; mana: N; manaUnreserved: N; spirit: N; spiritUnreserved: N;
}>();

const rows = computed(() => {
  const defs = [
    { label: "Life", color: "#c8433b", total: props.life, free: props.lifeUnreserved },
    { label: "Energy Shield", color: "#7fb2ff", total: props.energyShield, free: null as N },
    { label: "Mana", color: "#4f7fd8", total: props.mana, free: props.manaUnreserved },
  ];
  const max = Math.max(1, ...defs.map((d) => d.total ?? 0));
  return defs.map((d) => {
    const w = d.total == null ? 0 : (Math.max(0, d.total) / max) * 100;
    const reserved = d.total != null && d.free != null ? Math.max(0, d.total - d.free) : 0;
    const rw = d.total ? Math.min(100, (reserved / d.total) * 100) : 0;
    return { ...d, w, rw, reserved };
  });
});
</script>

<template>
  <div class="pb">
    <div v-for="r in rows" :key="r.label" class="r">
      <span class="n"><Term :en="r.label" stack /></span>
      <div class="bar">
        <div class="fill" :style="{ width: r.w + '%', background: r.color }">
          <div v-if="r.rw > 0" class="res" :style="{ width: r.rw + '%' }" />
        </div>
      </div>
      <span class="val">
        {{ fmtNum(r.total) }}
        <span v-if="r.reserved > 0" class="dim" title="Đã dành riêng">(−{{ fmtNum(r.reserved) }})</span>
      </span>
    </div>
    <SpiritBar :total="spirit" :free="spiritUnreserved" />
  </div>
</template>

<style scoped>
.pb { display: flex; flex-direction: column; gap: 5px; }
.r { display: grid; grid-template-columns: 118px 1fr 112px; align-items: center; gap: 6px; font-size: var(--fs-m); }
.bar { height: 9px; background: rgba(0, 0, 0, 0.4); border: 1px solid var(--border-faint); border-radius: 2px; overflow: hidden; }
.fill { height: 100%; display: flex; justify-content: flex-end; }
.res {
  height: 100%; opacity: 0.85;
  background: repeating-linear-gradient(45deg, rgba(0, 0, 0, 0.65) 0 3px, rgba(0, 0, 0, 0.2) 3px 6px);
}
.val { text-align: right; }
</style>
