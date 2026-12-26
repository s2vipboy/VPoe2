<script setup lang="ts">
// Một cách craft đang chọn: omen, mod nào mất (bấm bên trái), mod nào ra (bấm tier).
import { computed } from "vue";
import { fmtEx, type BenchOut } from "../../api";
import { currencyIcon } from "../../currencyIcons";
import { pct, weightsNote } from "../../chance";
import { omensFor, toggleOmen, type BItem, type Method } from "../../craft/bench";
import CraftPrice from "./CraftPrice.vue";
import ItemIcon from "../ui/ItemIcon.vue";
import StatText from "../ui/StatText.vue";

const props = defineProps<{
  item: BItem; method: Method; omens: string[]; prices: Record<string, number>;
  outcomes: BenchOut[] | null; weights: string | null; err: string | null;
  /** Omen đang bật không dùng được trên món này. */
  stop: string | null;
  /** Còn phải bấm mấy mod bên trái, mấy mod bên phải. */
  dropLeft: number; addLeft: number; chance: number | null; ready: boolean;
}>();
const emit = defineEmits<{ (e: "back"): void; (e: "omens", v: string[]): void; (e: "add", o: BenchOut, tier: number): void; (e: "commit"): void }>();

const omens = computed(() => omensFor(props.method, props.item.itemClass));
const cost = computed(() => {
  const xs = [props.method.id, ...props.omens].map((n) => props.prices[n]);
  return xs.every((x) => x != null) ? xs.reduce((a, b) => a + b, 0) : null;
});
const sides = computed(() => [true, false].map((prefix) => ({ prefix, list: (props.outcomes ?? []).filter((o) => o.prefix === prefix).sort((a, b) => b.chance - a.chance) })).filter((s) => s.list.length));
const say = computed(() => {
  if (props.stop) return "";
  const c = props.chance != null ? ` Mỗi mod ${pct(props.chance)}.` : "";
  if (props.dropLeft && props.method.kind === "fracture") return `Bấm mod bị khoá ở bên trái.${c}`;
  if (props.dropLeft) return `Bấm mod bị bỏ ở bên trái.${c}`;
  if (props.addLeft > 1) return `Chọn mod ra, còn ${props.addLeft} mod.`;
  if (props.addLeft) return "Bấm tier của mod ra được.";
  return "";
});
const DO: Partial<Record<Method["kind"], string>> = {
  divine: "Số mới là ngẫu nhiên nên app giữ nguyên số đang có.",
  vaal: "Kết quả ngẫu nhiên nên không đoán: bước này chỉ đánh dấu Corrupted.",
  quality: "Quality lên 20%. Số viên tuỳ món nên không cộng vào tổng.",
  socket: "Thêm 1 socket trống.",
};
</script>

<template>
  <div class="sp">
    <div class="hd">
      <button type="button" title="Chọn cách khác" @click="emit('back')">Quay lại</button>
      <ItemIcon :src="currencyIcon(method.id)" :size="28" />
      <h2>{{ method.id }}</h2>
      <span v-if="omens.length && props.omens.length" class="pr">{{ cost != null ? `${fmtEx(cost)} Ex` : "chưa có giá" }}</span>
      <CraftPrice v-else :name="method.id" :prices="prices" />
    </div>
    <div v-if="omens.length" class="oms" role="group" aria-label="Omen dùng kèm">
      <button v-for="o in omens" :key="o.id" type="button" class="om" :title="o.id" :class="{ on: props.omens.includes(o.id) }" :aria-pressed="props.omens.includes(o.id)" @click="emit('omens', toggleOmen(props.omens, o.id, omens))">
        <ItemIcon :src="currencyIcon(o.id)" :size="24" /><span>{{ o.id.replace(/^Omen of (the )?/, "").split(" ")[0] }}<span class="dim d">{{ o.does }}</span></span>
      </button>
    </div>
    <div v-if="say" class="say">{{ say }}</div>
    <p v-if="DO[method.kind]" class="dim">{{ DO[method.kind] }}</p>
    <div v-if="stop" class="warnbox" role="status">{{ stop }}</div>
    <div v-else-if="err" class="error" role="alert">{{ err }}</div>
    <div v-else-if="addLeft && !outcomes" class="dim"><span class="spin" /> Đang hỏi pob2…</div>
    <div v-else-if="addLeft && !sides.length" class="dim">Không có mod nào ra được.</div>
    <template v-for="s in sides" :key="String(s.prefix)">
      <div class="side" :class="s.prefix ? 'p' : 's'">{{ s.prefix ? "Prefix" : "Suffix" }}</div>
      <div v-for="o in s.list" :key="o.family + o.pool" class="out">
        <span class="tx"><StatText v-for="(l, i) in o.tiers[0].text.split('\n')" :key="i" class="l" :text="l" tip /></span>
        <span class="n" :title="`Tỉ lệ ra mod này ở tier bất kỳ`">{{ o.chance >= 0.9995 ? "chắc chắn" : pct(Math.round(o.chance * 1000) / 1000) }}</span>
        <span class="ts">
          <button
            v-for="t in o.tiers.slice(0, 2)" :key="t.modId" type="button" class="t" :disabled="dropLeft > 0"
            :title="`${t.text}\n${pct(t.chance)}, level ${t.level}`" @click="emit('add', o, t.tier)"
          >T{{ t.tier }}</button>
          <select v-if="o.tiers.length > 2" class="t more" :disabled="dropLeft > 0" aria-label="Tier thấp hơn" @change="emit('add', o, Number(($event.target as HTMLSelectElement).value))">
            <option value="" selected disabled>+{{ o.tiers.length - 2 }}</option>
            <option v-for="t in o.tiers.slice(2)" :key="t.modId" :value="t.tier">T{{ t.tier }}: {{ t.text.replace(/\n/g, ", ") }} ({{ pct(t.chance) }})</option>
          </select>
        </span>
      </div>
    </template>
    <div v-if="sides.length" class="dim">
      <template v-if="method.kind === 'bone'">Well of Souls cho chọn 1 trong 3 mod; tỉ lệ ở đây là của một lựa chọn. </template>{{ weightsNote(weights) }}
    </div>
    <button v-if="ready" type="button" class="primary go" @click="emit('commit')">Thêm bước này</button>
  </div>
</template>

<style scoped>
.sp { display: flex; flex-direction: column; gap: var(--s2); }
.hd { display: flex; align-items: center; gap: var(--s2); }
.hd > :last-child { margin-left: auto; }
.pr { color: var(--gold); white-space: nowrap; }
.oms { display: grid; grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); gap: var(--s1); }
.om { display: flex; align-items: center; gap: var(--s1); min-height: 44px; padding: 2px var(--s1); text-align: left; font-weight: 400; background: var(--raise); }
.om.on { border-color: var(--rule); color: var(--gold); background: var(--amber-bg); }
.d { display: block; }
.say { padding: var(--s1) var(--s3); border: 1px solid var(--rule); border-radius: var(--rs); background: var(--amber-bg); }
p { margin: 0; }
.side { display: flex; align-items: center; gap: var(--s2); }
.side::after { content: ""; flex: 1; height: 1px; background: var(--rule); }
.side.p { color: var(--prefix); }
.side.s { color: var(--suffix); }
.out { display: grid; grid-template-columns: minmax(0, 1fr) auto auto; align-items: center; gap: var(--s2); padding: 2px 0 2px var(--s2); background: var(--raise); border-radius: var(--rs); }
.tx { color: var(--mod); }
.l { display: block; }
.n { white-space: nowrap; }
.ts { display: inline-flex; justify-content: flex-end; gap: 2px; width: 114px; }
.t { flex: none; width: 34px; padding: 0; }
.t.more { width: 40px; padding: 0 2px; font-weight: 600; }
.go { align-self: flex-start; }
</style>
