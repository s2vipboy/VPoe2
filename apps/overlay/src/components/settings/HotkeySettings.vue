<script setup lang="ts">
// Mọi bảng và phím tắt ở một chỗ: bảng thì có thêm bật và ghim.
import { computed, onMounted, ref } from "vue";
import { api, type HotkeyAction, type PanelId } from "../../api";
import { panels } from "../../panels";
import KeyButton from "../ui/KeyButton.vue";
import Switch from "../ui/Switch.vue";

const emit = defineEmits<{ (e: "refresh"): void }>();
const DESC: Record<PanelId, string> = {
  bar: "Nút mở mọi bảng, nằm cạnh game",
  quest: "Vùng đang đứng, phần thưởng, đường đi",
  skills: "Gem và passive theo level của bạn",
  endgame: "Trial, map, boss theo nơi đang đứng",
  atlas: "Cây Atlas và thứ tự cộng",
  shop: "Tìm món trên chợ, đổi currency",
  trade: "Khách nhắn mua, lệnh chat một nút",
  search: "Gõ tên để tra nhanh",
};
const actions = ref<HotkeyAction[]>([]);
/** Lỗi của lần đổi gần nhất, hiện ngay ở dòng đó ("*" = cả trang). */
const rowErr = ref<{ id: string; msg: string } | null>(null);
interface Line { id: string; label: string; desc: string; a: HotkeyAction | null; panel: (typeof panels.value)[number] | null }
const groups = computed(() => {
  const own = new Set<string>(panels.value.map((p) => p.id));
  const rest = actions.value.filter((a) => !own.has(a.id));
  const table: { title: string; lines: Line[] }[] = [
    { title: "Bảng trong game", lines: panels.value.map((p) => ({ id: p.id, label: p.title, desc: DESC[p.id], a: actions.value.find((a) => a.id === p.id) ?? null, panel: p })) },
  ];
  for (const g of [...new Set(rest.map((a) => a.group))])
    table.push({ title: g, lines: rest.filter((a) => a.group === g).map((a) => ({ id: a.id, label: a.label, desc: a.alwaysOn ? "Chạy cả khi đang ở ngoài game" : "", a, panel: null })) });
  return table;
});
const errOf = (l: Line) => (rowErr.value?.id === l.id ? rowErr.value.msg : l.a?.error);
const changed = computed(() => actions.value.some((a) => a.key !== a.default));

async function apply(id: string, call: () => Promise<HotkeyAction[]>) {
  rowErr.value = null;
  try {
    actions.value = await call();
    emit("refresh");
  } catch (e) {
    rowErr.value = { id, msg: String(e) };
  }
}
onMounted(() => apply("*", api.hotkeyActions));
</script>

<template>
  <section class="pane">
    <div class="hd">
      <span class="dim">Bấm vào phím để ghi phím mới, lưu ngay. Backspace bỏ gán, Esc huỷ.</span>
      <button v-if="changed" type="button" @click="apply('*', api.resetHotkeys)">Về phím mặc định</button>
    </div>
    <div v-if="rowErr?.id === '*'" class="error" role="alert">{{ rowErr.msg }}</div>
    <table class="dt">
      <tbody v-for="(g, i) in groups" :key="g.title">
        <tr class="g"><th colspan="2">{{ g.title }}</th><th class="n">{{ i ? "" : "Phím" }}</th><th class="n">{{ i ? "" : "Đang bật" }}</th><th class="n" title="Luôn hiện khi chơi, tự mở lại lần sau">{{ i ? "" : "Ghim" }}</th></tr>
        <template v-for="l in g.lines" :key="l.id">
          <tr :title="l.desc">
            <td class="nm" :colspan="l.desc ? 1 : 2">{{ l.label }}</td>
            <td v-if="l.desc" class="d dim"><span>{{ l.desc }}</span></td>
            <td class="n">
              <span v-if="l.a" class="k">
                <button v-if="l.a.key !== l.a.default" type="button" class="lk" :title="`Về ${l.a.default || 'chưa gán'}`" @click="apply(l.id, () => api.setHotkey(l.id, l.a!.default))">Mặc định</button>
                <KeyButton :value="l.a.key" :label="l.label" @record="apply(l.id, () => api.setHotkey(l.id, $event))" @invalid="rowErr = { id: l.id, msg: $event }" />
              </span>
            </td>
            <td class="n"><Switch v-if="l.panel" :model-value="l.panel.open" :label="`Bật bảng ${l.label}`" @update:model-value="api.panelToggle(l.panel.id)" /></td>
            <td class="n"><Switch v-if="l.panel" :model-value="l.panel.pinned" :label="`Ghim ${l.label}`" @update:model-value="api.panelSet(l.panel.id, { pinned: $event })" /></td>
          </tr>
          <tr v-if="errOf(l)" class="e"><td colspan="5" class="error" role="alert">{{ errOf(l) }}</td></tr>
        </template>
      </tbody>
    </table>
  </section>
</template>

<style scoped>
.hd { display: flex; align-items: center; justify-content: space-between; gap: var(--s3); min-height: var(--ctl); }
.g th { height: 32px; vertical-align: bottom; }
.nm { white-space: nowrap; }
.d { width: 100%; }
@container (max-width: 660px) { .d > span { display: none; } }
.k { display: inline-flex; align-items: center; gap: var(--s2); }
.e td { height: auto; border-top: 0; padding-bottom: var(--s1); }
</style>
