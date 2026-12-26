<script setup lang="ts">
import Icon from "../icons/Icon.vue";
import { computed, onMounted, ref, watch } from "vue";
import { api, type GamedataChanges, type GdChanged } from "../../api";
import { nameColor } from "../../rarity";
import { changeCount, gdStatus, loadGamedata } from "../../gamedata";
import { resetGemIcons } from "../../gemIcons";
import { useUpdates } from "../../updates";
import Ago from "../ui/Ago.vue";
import Row from "../ui/Row.vue";
import Switch from "../ui/Switch.vue";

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
// "Cập nhật tất cả" vừa chạy xong: đọc lại.
const { busy: updating } = useUpdates();
watch(updating, (b) => { if (!b) void reload(); });
</script>

<template>
  <section class="pane">
    <h2>Dữ liệu game</h2>
    <Row
      :label="gdStatus?.build ? `Patch ${gdStatus.patch} (theo ExileDB), build ${gdStatus.build}` : 'Chưa tải'"
      hint="Gem, unique, base, rune, anoint. Chỉ lưu trên máy."
    >
      <span v-if="gdStatus?.lastCheckAt" class="dim">kiểm <Ago :at="gdStatus.lastCheckAt" /></span>
      <button type="button" :disabled="busy" @click="checkNow">{{ busy ? "Đang kiểm…" : "Kiểm ngay" }}</button>
    </Row>
    <Row label="Tự kiểm khi mở app" hint="Tối đa 1 lần mỗi ngày"><Switch :model-value="gdStatus?.autoCheck ?? true" label="Tự kiểm khi mở app" @update:model-value="setAuto" /></Row>
    <Row
      v-if="gdStatus?.build" :label="`Đối chiếu với PoB2 ${gdStatus.pobVersion ?? ''}`.trim()"
      hint="So gem và unique trong build, công thức anoint. Lệch thì chỉ báo, không tự sửa."
    >
      <span v-if="gdStatus.verifiedAt" :class="gdStatus.verify.length ? 'draft' : 'ok'">{{ gdStatus.verify.length ? "có lệch" : "khớp" }}</span>
      <button type="button" :disabled="verifying" @click="verifyNow">{{ verifying ? "Đang đối chiếu…" : "Đối chiếu" }}</button>
    </Row>
    <ul v-if="gdStatus?.verify.length"><li v-for="(v, i) in gdStatus.verify" :key="i">{{ v }}</li></ul>
    <Row label="Icon skill và gem" hint="Tải lần đầu khi cần rồi lưu trên máy">
      <span v-if="iconMsg" class="ok" role="status">{{ iconMsg }}</span>
      <button v-else type="button" @click="clearIcons">Xoá ảnh đã lưu</button>
    </Row>
    <div v-if="gdStatus?.engineNote" class="warnbox">{{ gdStatus.engineNote }}</div>
    <div v-if="err" class="error" role="alert">{{ err }}</div>
    <div v-else-if="gdStatus?.lastError" class="error">Lần kiểm trước lỗi: {{ gdStatus.lastError }}</div>
  </section>
  <section v-if="changes && total" class="pane">
      <h2>Thay đổi patch</h2>
      <div class="dim">{{ changes.from.patch }} ({{ changes.from.build }}) → {{ changes.to.patch }} ({{ changes.to.build }}), {{ total }} mục</div>

      <div v-if="changes.touched.length" class="touched">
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
          <div v-if="sec.s.added.length"><span class="add">Mới:</span> {{ sec.s.added.join(", ") }}</div>
          <div v-if="sec.s.removed.length"><span class="rem">Bỏ:</span> {{ sec.s.removed.join(", ") }}</div>
          <div v-for="c in sec.s.changed" :key="c.name" class="cline" :title="changedTip(c)">
            <b :style="{ color: nameColor(c.name) }">{{ c.name }}</b> <span class="dim">{{ line(c) }}</span>
            <a v-if="c.page" class="src link" role="button" tabindex="0" @click="openPage(c.page)">ExileDB</a>
          </div>
        </div>
      </div>
      <div v-if="changes.verify.length" class="dim">Lệch với pob2: {{ changes.verify.join("; ") }}</div>
  </section>
</template>

<style scoped>
.touched { margin: var(--s2) 0; }
.ttl { color: var(--gold); font-weight: 600; }
.tline { overflow-wrap: anywhere; margin: var(--s1) 0; }
.cline { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; line-height: 28px; }
.sechead { display: flex; align-items: center; gap: var(--s1); padding: 0; background: transparent; border-color: transparent; }
.secbody { margin-left: var(--s4); }
.add { color: var(--ok); }
.rem { color: var(--warn); }
.src { margin-left: var(--s2); }
</style>
