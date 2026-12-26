<script setup lang="ts">
// Món đang craft: vẽ như trong game, mod chia Prefix và Suffix. Bấm mod khi cách craft đang chọn hỏi "mod nào mất".
import { computed } from "vue";
import { itemArt } from "../../itemArt";
import { rarityColor } from "../../rarity";
import { pct } from "../../chance";
import { open, type BItem, type BMod } from "../../craft/bench";
import ItemIcon from "../ui/ItemIcon.vue";
import StatText from "../ui/StatText.vue";

const props = defineProps<{ item: BItem; /** Mod bấm được và tỉ lệ. */ can: Map<number, number> | null; gone: number[]; /** "Sẽ mất" | "Sẽ khoá" */ word: string }>();
defineEmits<{ (e: "pick", i: number): void }>();

const sides = computed(() => (props.item.rarity === "Normal" ? [] : [true, false]).map((prefix) => {
  const mods = props.item.mods.map((m, i) => ({ m, i })).filter((x) => x.m.prefix === prefix);
  return { prefix, mods, cap: mods.length + open(props.item, prefix) };
}));
const sub = computed(() => [props.item.name ? props.item.base : props.item.rarity, `ilvl ${props.item.ilvl}`, props.item.quality && `Quality ${props.item.quality}%`, props.item.sockets && `${props.item.sockets} socket`].filter(Boolean).join(", "));
const note = (m: BMod) => (m.fractured ? "Fractured" : m.desecrated ? "Desecrated" : m.crafted ? "Crafted" : "");
</script>

<template>
  <div>
    <div class="hd">
      <ItemIcon :path="itemArt(null, item.base)" :size="48" />
      <div>
        <h2 :style="{ color: rarityColor(item.rarity) ?? undefined }">{{ item.name ?? item.base }}</h2>
        <div class="dim">{{ sub }}</div>
      </div>
      <span v-if="item.corrupted" class="low r">Corrupted</span>
    </div>
    <div v-for="(l, i) in [...item.implicits, ...item.enchants, ...item.runes]" :key="'x' + i" class="fix"><StatText :text="l" tip /></div>
    <template v-for="s in sides" :key="String(s.prefix)">
      <div class="side" :class="s.prefix ? 'p' : 's'"><span>{{ s.prefix ? "Prefix" : "Suffix" }} {{ s.mods.length }}/{{ s.cap }}</span></div>
      <component
        :is="can?.has(i) ? 'button' : 'div'" v-for="{ m, i } in s.mods" :key="i" :type="can?.has(i) ? 'button' : undefined"
        class="md" :class="{ can: can?.has(i), gone: gone.includes(i), fresh: m.fresh }" :aria-pressed="can?.has(i) ? gone.includes(i) : undefined"
        @click="can?.has(i) && $emit('pick', i)"
      >
        <span class="tier" :class="{ top: m.tier != null && m.tier < 3 }">{{ m.tier ? `T${m.tier}` : "?" }}</span>
        <span class="tx"><StatText v-for="(l, li) in m.text.split('\n')" :key="li" class="l" :text="l" tip /></span>
        <span class="mk">{{ gone.includes(i) ? word : m.fresh ? "Vừa thêm" : can?.has(i) ? pct(can.get(i)!) : note(m) }}</span>
      </component>
    </template>
  </div>
</template>

<style scoped>
.hd { display: flex; align-items: center; gap: var(--s3); margin-bottom: var(--s2); }
.r { margin-left: auto; }
.fix { color: var(--mod); padding: 2px var(--s2); }
.side { display: flex; align-items: center; gap: var(--s2); margin: var(--s2) 0 var(--s1); }
.side::after { content: ""; flex: 1; height: 1px; background: var(--rule); }
.side.p { color: var(--prefix); }
.side.s { color: var(--suffix); }
.md { display: grid; grid-template-columns: 32px minmax(0, 1fr) auto; align-items: center; gap: var(--s2); width: 100%; min-height: 32px; box-sizing: border-box; padding: var(--s1) var(--s2); margin-bottom: 2px; text-align: left; font-weight: 400; background: var(--raise); border: 1px solid transparent; border-radius: var(--rs); }
.md.can { border: 1px dashed var(--dim); }
.md.can:hover { border-color: var(--gold); }
.md.fresh { border-color: var(--rule); background: var(--amber-bg); }
.md.gone { border: 1px solid var(--warn); background: var(--warn-bg); }
.gone .tx { text-decoration: line-through; opacity: 0.7; }
.tx { color: var(--mod); min-width: 0; }
.l { display: block; }
.tier { text-align: center; color: var(--dim); font-weight: 600; }
.tier.top { color: var(--text); }
.mk { color: var(--dim); white-space: nowrap; }
.gone .mk { color: var(--warn); font-weight: 600; }
.fresh .mk { color: var(--gold); }
</style>
