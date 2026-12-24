<script setup lang="ts">
// Tạo build mới từ link poe.ninja hoặc mã PoB2: đọc → xem trước, chọn skill chính → tạo. Số do pob2 đo.
import { computed, ref } from "vue";
import { api, fmtNum, type BuildView, type NewBuild } from "../../api";
import Hint from "../ui/Hint.vue";
import AskAi from "./AskAi.vue";

const emit = defineEmits<{ (e: "created", b: BuildView): void }>();

const source = ref("");
const busy = ref<"" | "read" | "main" | "create">("");
const err = ref<string | null>(null);
const pv = ref<NewBuild | null>(null);
const name = ref("");
/** Tên gợi ý lần trước: người chơi chưa sửa thì đổi theo skill chính. */
let suggested = "";
const mine = ref(false);

const mainName = computed(() => pv.value?.skills.find((s) => s.group === pv.value!.mainGroup)?.name ?? null);

async function run(what: typeof busy.value, f: () => Promise<void>) {
  busy.value = what;
  err.value = null;
  try {
    await f();
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = "";
  }
}

function show(p: NewBuild) {
  pv.value = p;
  const next = [mainName.value, p.ascendancy ?? p.class].filter(Boolean).join(" · ");
  if (!name.value.trim() || name.value === suggested) name.value = next;
  suggested = next;
}

const read = () => run("read", async () => {
  pv.value = null;
  show(await api.newBuildRead(source.value.trim()));
});
const setMain = (e: Event) => {
  const group = Number((e.target as HTMLSelectElement).value);
  void run("main", async () => show(await api.newBuildMain(group)));
};
function reset() {
  pv.value = null;
  source.value = name.value = suggested = "";
  mine.value = false;
  err.value = null;
}
const create = () => run("create", async () => {
  const b = await api.newBuildCreate(name.value.trim(), mine.value);
  reset();
  emit("created", b);
});
</script>

<template>
  <div class="nb">
    <div class="row">
      <input
        v-model="source" type="text" aria-label="Link poe.ninja hoặc mã PoB2" placeholder="Link poe.ninja hoặc mã PoB2" :disabled="!!busy"
        @keyup.enter="source.trim() && !busy && read()"
      />
      <button :class="{ primary: !pv }" :disabled="!!busy || !source.trim()" @click="read">{{ busy === "read" ? "Đang đọc…" : "Đọc" }}</button>
    </div>
    <div v-if="!pv && !err" class="dim small">Lấy mã: mở trang nhân vật trên poe.ninja, bấm "Copy PoB Code".</div>

    <div v-if="pv" class="pv">
      <div><b>{{ pv.ascendancy ?? pv.class ?? "?" }}</b> <span class="dim">level {{ pv.level ?? "?" }}</span></div>
      <label class="f">
        <span>Skill chính</span>
        <select :value="pv.mainGroup" :disabled="!!busy" @change="setMain">
          <option v-for="s in pv.skills" :key="s.group" :value="s.group">{{ s.name }} ({{ s.supports }} support)</option>
        </select>
      </label>
      <div class="nums" aria-live="polite">
        <template v-if="busy === 'main'"><span class="dim">Đang đo lại…</span></template>
        <template v-else>
          <span>DPS <b>{{ fmtNum(pv.dps) }}</b></span>
          <span>EHP <b>{{ fmtNum(pv.ehp) }}</b></span>
          <Hint v-if="pv.redText" text="Build có hiệu ứng pob2 chưa mô phỏng, nên DPS và EHP thật có thể khác." />
        </template>
      </div>
      <div v-if="pv.missing.length" class="warnbox">PoB2 không đọc được: {{ pv.missing.join("; ") }}. DPS có thể thiếu. Muốn đủ thì thêm gem đó trong PoB2 rồi dán mã mới.</div>
      <div v-if="!pv.dps && busy !== 'main'" class="warnbox">DPS bằng 0: pob2 chưa tính được skill này. Chọn skill chính khác.</div>
      <label class="f"><span>Tên build</span><input v-model="name" type="text" maxlength="80" /></label>
      <label class="chk"><input v-model="mine" type="checkbox" /> Đây là nhân vật tôi đang chơi <Hint text="Dùng luôn đồ, gem và cây của nhân vật này làm đồ thật khi Kiểm giá." /></label>
      <div class="row">
        <button class="primary" :disabled="!!busy || !name.trim()" @click="create">{{ busy === "create" ? "Đang tạo…" : "Tạo build" }}</button>
        <button :disabled="!!busy" @click="reset">Huỷ</button>
      </div>
      <div class="dim small">Build này không có lộ trình leveling và hướng dẫn craft.</div>
    </div>
    <div v-if="err" class="error" role="alert">{{ err }}</div>
    <AskAi v-if="!pv" />
  </div>
</template>

<style scoped>
.nb { max-width: 540px; }
.nb .row input { flex: 1; min-width: 0; }
.pv { display: flex; flex-direction: column; gap: var(--s2); padding: var(--s3); border: 1px solid var(--border-soft); border-radius: 3px; background: var(--bg-raise); }
.f { display: grid; grid-template-columns: 90px 1fr; align-items: center; gap: var(--s2); }
.nums { display: flex; align-items: center; gap: var(--s4); min-height: 1.5em; }
.chk { display: flex; align-items: center; gap: var(--s2); min-height: 28px; }
.small { font-size: var(--fs-s); }
</style>
