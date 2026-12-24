<script setup lang="ts">
// Các lộ trình craft pob2 trả về: chi phí, từng bước, xác suất. Dùng ở Craft tự do và thẻ Phôi craft.
import { computed } from "vue";
import { fmtNum, type FreePlan } from "../../api";
import { cleanRun, hitText, pct, tries, weightsNote } from "../../chance";
import CurName from "../ui/CurName.vue";

const props = defineProps<{ routes: FreePlan["routes"]; open?: boolean }>();
/** pob2 hay trả ba lộ trình giống hệt nhau: giữ một. */
const shown = computed(() => {
  const seen = new Set<string>();
  return props.routes.filter((r) => {
    const k = JSON.stringify([r.p50Ex, r.p80Ex, r.steps]);
    return !seen.has(k) && !!seen.add(k);
  });
});
</script>

<template>
  <div>
    <div v-for="(r, n) in shown" :key="r.profileId" class="route">
      <div class="rhead">
        <b>{{ r.label }}</b>
        <span title="P50: một nửa số lần craft tốn không quá mức này. P80: tám trên mười lần.">P50 {{ fmtNum(r.p50Ex, 1) }} Ex · P80 {{ fmtNum(r.p80Ex, 1) }} Ex</span>
      </div>
      <div v-if="cleanRun(r.steps) != null" class="odds">
        Trúng liền mọi bước <b>{{ pct(cleanRun(r.steps)!) }}</b><template v-if="tries(cleanRun(r.steps)!) > 1"> (khoảng 1 trên {{ fmtNum(tries(cleanRun(r.steps)!), 0) }})</template><template v-if="r.expectedRestarts"> · trung bình làm lại từ base mới {{ fmtNum(r.expectedRestarts, 0) }} lần</template>
      </div>
      <details :open="open && n === 0">
        <summary class="dim">{{ r.steps.length }} bước<template v-if="r.expectedClicks"> · khoảng {{ fmtNum(r.expectedClicks, 0) }} lần bấm</template></summary>
        <ol>
          <li v-for="(s, i) in r.steps" :key="i">
            <b v-if="s.action.startsWith('Restart')">Lấy base trắng mới</b><b v-else><CurName :name="s.action" /></b><template v-for="o in s.omens" :key="o"> + <CurName :name="o" /></template>
            <div class="dim"><template v-if="s.goal">→ {{ s.goal.replace(/\(<=T(\d+)\)/g, "(T$1 trở lên)") }} · </template><b class="hit">{{ hitText(s.hitProbability) }}</b> · {{ fmtNum(s.costEx, 2) }} Ex</div>
          </li>
        </ol>
      </details>
    </div>
    <div v-if="routes.length" class="dim">{{ weightsNote(routes[0].weights) }}</div>
  </div>
</template>

<style scoped>
.route { border: 1px solid var(--border-soft); border-radius: var(--radius); padding: 6px var(--s2); margin: 6px 0; background: var(--bg-raise); }
.rhead { display: flex; justify-content: space-between; gap: var(--s2); flex-wrap: wrap; }
.odds { font-size: var(--fs-s); }
.hit { color: var(--text); }
ol { margin: var(--s1) 0 0; padding-left: 20px; }
li { margin: 3px 0; }
.dim { font-size: var(--fs-s); }
</style>
