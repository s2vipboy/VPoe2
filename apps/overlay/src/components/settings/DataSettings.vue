<script setup lang="ts">
import Icon from "../icons/Icon.vue";
import { computed, onMounted, ref } from "vue";
import { api, type GamedataChanges, type GdChanged } from "../../api";
import { nameColor } from "../../rarity";
import { changeCount, gdStatus, loadGamedata } from "../../gamedata";
import { resetGemIcons } from "../../gemIcons";
import Ago from "../ui/Ago.vue";
import Hint from "../ui/Hint.vue";
import IconBtn from "../ui/IconBtn.vue";
import Empty from "../ui/Empty.vue";
import UpdateAll from "./UpdateAll.vue";

const busy = ref(false);
const err = ref<string | null>(null);
const changes = ref<GamedataChanges | null>(null);
const verifying = ref(false);
async function verifyNow() {
  verifying.value = true;
  err.value = null;
  try {
    gdStatus.value = await api.gamedataVerify();
  } catch (e) {
    err.value = String(e);
  } finally {
    verifying.value = false;
  }
}
const open = ref<Record<string, boolean>>({});

const SECTION_LABEL: Record<string, string> = {
  gems: "Gem", uniques: "Unique", bases: "Base", runes: "Rune", anoints: "Anoint",
};
const sections = computed(() =>
  Object.entries(changes.value?.sections ?? {})
    .map(([id, s]) => ({ id, label: SECTION_LABEL[id] ?? id, s, n: changeCount(s) }))
    .filter((x) => x.n > 0),
);
const total = computed(() => sections.value.reduce((a, x) => a + x.n, 0));

function line(c: { fields: { field: string; before: string; after: string }[] }): string {
  return c.fields.map((f) => `${f.field}: ${f.before || "—"} → ${f.after || "—"}`).join(" · ");
}
function changedTip(c: GdChanged): string {
  return c.fields.map((f) => `${f.field}\n  ${f.before || "—"}\n→ ${f.after || "—"}`).join("\n");
}

async function loadChanges() {
  try {
    changes.value = await api.gamedataChanges();
    if (changes.value && gdStatus.value?.hasChanges && !gdStatus.value.changesSeen) {
      await api.gamedataMarkSeen();
      await loadGamedata();
    }
  } catch (e) {
    err.value = String(e);
  }
}

async function checkNow() {
  busy.value = true;
  err.value = null;
  try {
    gdStatus.value = await api.gamedataCheck(true);
    await loadChanges();
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = false;
  }
}

function openPage(url: string) {
  api.openExiledb(url).catch((e) => (err.value = String(e)));
}

const iconMsg = ref<string | null>(null);
async function clearIcons() {
  err.value = null;
  try {
    const n = await api.clearIconCache();
    resetGemIcons();
    iconMsg.value = `Đã xoá ${n} ảnh`;
  } catch (e) {
    err.value = String(e);
  }
}

async function setAuto(on: boolean) {
  err.value = null;
  try {
    await api.gamedataSetAuto(on);
    await loadGamedata();
  } catch (e) {
    err.value = String(e);
  }
}

async function reload() {
  await loadGamedata();
  await loadChanges();
}
onMounted(reload);
</script>

<template>
  <div>
    <UpdateAll @done="reload" />
    <h3>
      Dữ liệu game
      <Hint>
        <div>Gem, unique, base, rune, anoint. Chỉ lưu trên máy, không đưa vào app.</div>
        <div>Tự kiểm tối đa 1 lần/ngày khi mở app, chạy nền, không bật cửa sổ.</div>
      </Hint>
    </h3>
    <div class="row status">
      <template v-if="gdStatus?.build">
        <b>Patch {{ gdStatus.patch }}</b>
        <span class="dim">theo ExileDB</span>
        <span class="dim">build {{ gdStatus.build }}</span>
        <span v-if="gdStatus.fetchedAt" class="dim small">· tải <Ago :at="gdStatus.fetchedAt" /></span>
      </template>
      <span v-else class="dim">Chưa tải</span>
      <IconBtn icon="refresh" :tip="busy ? 'Đang kiểm…' : 'Kiểm ngay'" :disabled="busy" @click="checkNow" />
      <span v-if="gdStatus?.lastCheckAt" class="dim small">kiểm <Ago :at="gdStatus.lastCheckAt" /></span>
    </div>
    <label class="row">
      <input type="checkbox" :checked="gdStatus?.autoCheck ?? true" @change="setAuto(($event.target as HTMLInputElement).checked)" />
      Tự kiểm khi mở app
    </label>
    <div v-if="gdStatus?.engineNote" class="warnbox">{{ gdStatus.engineNote }}</div>
    <div v-if="gdStatus?.build" class="row status">
      <span class="dim">Đối chiếu PoB2{{ gdStatus.pobVersion ? " " + gdStatus.pobVersion : "" }}:</span>
      <template v-if="gdStatus.verifiedAt">
        <span v-if="!gdStatus.verify.length" class="ok-txt">khớp</span>
        <span v-else class="warn-txt">có lệch</span>
        <span class="dim small"><Ago :at="gdStatus.verifiedAt" /></span>
      </template>
      <span v-else class="dim">chưa chạy</span>
      <IconBtn icon="check" :tip="verifying ? 'Đang đối chiếu…' : 'Đối chiếu gem build, anoint, unique với PoB2'" :disabled="verifying" @click="verifyNow" />
      <Hint text="So level yêu cầu và cost của gem trong build, công thức anoint, unique trong build giữa ExileDB và engine PoB2 trên máy. Lệch thì không tự sửa bên nào." />
    </div>
    <ul v-if="gdStatus?.verify.length" class="vlist small">
      <li v-for="(v, i) in gdStatus.verify" :key="i">{{ v }}</li>
    </ul>
    <div v-if="err" class="errbox">{{ err }}</div>
    <div v-else-if="gdStatus?.lastError" class="errbox">Lần kiểm trước lỗi: {{ gdStatus.lastError }}</div>

    <div class="row status">
      <span class="dim">Icon skill và gem</span>
      <Hint text="Ảnh tải lần đầu khi cần rồi lưu trên máy. Không có mạng thì hiện hình lục giác theo màu." />
      <IconBtn icon="trash" tip="Xoá ảnh đã lưu" @click="clearIcons" />
      <span v-if="iconMsg" class="dim small">{{ iconMsg }}</span>
    </div>

    <h3>Thay đổi patch</h3>
    <Empty v-if="!changes || !total" icon="check" text="Chưa có thay đổi" />
    <template v-else>
      <div class="dim small">{{ changes.from.patch }} ({{ changes.from.build }}) → {{ changes.to.patch }} ({{ changes.to.build }}) · {{ total }} mục</div>

      <div v-if="changes.touched.length" class="card touched">
        <div class="ttl">Chạm tới build của bạn</div>
        <div v-for="t in changes.touched" :key="t.section + t.name" class="tline">
          <b :style="{ color: nameColor(t.name) }">{{ t.name }}</b>
          <span class="dim"> {{ t.status === "removed" ? "bị bỏ khỏi game" : line(t) }}</span>
          <a v-if="t.page" class="src link" role="button" tabindex="0" @click="openPage(t.page)">ExileDB</a>
        </div>
      </div>

      <div v-for="sec in sections" :key="sec.id" class="sec">
        <button class="sechead" @click="open[sec.id] = !open[sec.id]">
          <Icon :name="open[sec.id] ? 'chevron-down' : 'chevron-right'" :size="14" /> {{ sec.label }}
          <span class="dim">
            <template v-if="sec.s.added.length">+{{ sec.s.added.length }} </template>
            <template v-if="sec.s.removed.length">−{{ sec.s.removed.length }} </template>
            <template v-if="sec.s.changed.length">~{{ sec.s.changed.length }}</template>
          </span>
        </button>
        <div v-if="open[sec.id]" class="secbody">
          <div v-if="sec.s.added.length" class="small"><span class="add">Mới:</span> {{ sec.s.added.join(", ") }}</div>
          <div v-if="sec.s.removed.length" class="small"><span class="rem">Bỏ:</span> {{ sec.s.removed.join(", ") }}</div>
          <div v-for="c in sec.s.changed" :key="c.name" class="cline small" :title="changedTip(c)">
            <b :style="{ color: nameColor(c.name) }">{{ c.name }}</b> <span class="dim">{{ line(c) }}</span>
            <a v-if="c.page" class="src link" role="button" tabindex="0" @click="openPage(c.page)">ExileDB</a>
          </div>
        </div>
      </div>
      <div v-if="changes.verify.length" class="dim small">Lệch với pob2: {{ changes.verify.join("; ") }}</div>
    </template>
  </div>
</template>

<style scoped>
.status { align-items: center; gap: 6px; }
.touched { border-color: var(--gold); margin: 6px 0; }
.ttl { color: var(--gold); font-weight: 600; margin-bottom: 4px; }
.tline, .cline { overflow-wrap: anywhere; margin: 2px 0; }
.cline { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.sechead { background: none; border: none; padding: 2px 0; color: inherit; cursor: pointer; }
.secbody { margin-left: 14px; }
.add { color: var(--ok); }
.ok-txt { color: var(--ok); }
.warn-txt { color: var(--amber); }
.vlist { margin: 2px 0 6px 18px; padding: 0; }
.rem { color: var(--warn); }
.src { margin-left: 6px; font-size: var(--fs-s); cursor: pointer; }
</style>
