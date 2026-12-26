<script setup lang="ts">
import { computed, ref } from "vue";
import Icon from "../icons/Icon.vue";
import { api, type Diagnostics } from "../../api";
import { redact } from "../../redact";

const diag = ref<Diagnostics | null>(null);
const err = ref<string | null>(null);
const info = ref<string | null>(null);
const logLines = ref<string[] | null>(null);
const busy = ref(false);

interface Item {
  ok: boolean;
  label: string;
  detail?: string;
  hint?: string;
}

const items = computed<Item[]>(() => {
  const d = diag.value;
  if (!d) return [];
  const cl = d.clientLog;
  return [
    { ok: d.gameRunning, label: "Game đang chạy", hint: "Mở game rồi chạy lại kiểm tra." },
    {
      ok: d.gameForeground,
      label: "Game đang là cửa sổ active",
      hint: "Phím Kiểm giá chỉ hoạt động khi game đang ở phía trước (nên dùng Windowed Fullscreen).",
    },
    {
      ok: !!cl.path && cl.exists,
      label: "Client.txt",
      detail: cl.path
        ? `${cl.path} · ${cl.exists ? "có" : "không thấy"}${cl.sizeBytes != null ? " · " + Math.round(cl.sizeBytes / 1024) + " KiB" : ""}${cl.modified ? " · sửa " + cl.modified : ""}${cl.lastLineAt ? " · dòng cuối " + cl.lastLineAt : ""}`
        : "chưa đặt đường dẫn",
      hint: "Cài đặt → Game → Tự tìm, rồi Lưu.",
    },
    {
      ok: d.pob2.found,
      label: "pob2",
      detail: [d.pob2.path, d.pob2.detail].filter(Boolean).join(" · ") || undefined,
      hint: "Bấm Cập nhật tất cả ở mục Cập nhật.",
    },
    {
      ok: d.hotkeys.errors.length === 0,
      label: "Phím tắt đã đăng ký",
      detail:
        (d.hotkeys.registered.length ? d.hotkeys.registered.join(", ") : "chưa có phím nào") +
        (d.hotkeys.errors.length ? " · Lỗi: " + d.hotkeys.errors.join("; ") : ""),
      hint: "Đổi phím ở Cài đặt → Bảng & phím tắt.",
    },
    {
      ok: !d.autoFollow || d.watcherRunning,
      label: "Tự theo dõi Client.txt",
      detail: `${d.autoFollow ? "bật" : "tắt"} · ${d.watcherRunning ? "đang đọc file log" : "không đọc file log"}`,
      hint: "Đã bật Tự theo dõi nhưng app chưa đọc được file log: kiểm tra đường dẫn Client.txt ở Cài đặt → Game.",
    },
  ];
});

async function run() {
  busy.value = true;
  err.value = null;
  info.value = null;
  try {
    diag.value = await api.diagnostics();
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = false;
  }
}

async function copyDiag() {
  err.value = null;
  info.value = null;
  try {
    if (!diag.value) diag.value = await api.diagnostics();
    const crash = (await api.readLogTail(400)).filter((l) => l.includes(" panic ")).slice(-5);
    await api.copyText(redact([JSON.stringify(diag.value, null, 2), ...crash].join("\n")));
    info.value = "Đã copy thông tin chẩn đoán.";
  } catch (e) {
    err.value = String(e);
  }
}

async function viewLog() {
  err.value = null;
  try {
    logLines.value = await api.readLogTail(80);
  } catch (e) {
    err.value = String(e);
  }
}

async function openLogs() {
  err.value = null;
  try {
    await api.openLogFolder();
  } catch (e) {
    err.value = String(e);
  }
}
</script>

<template>
  <section class="pane">
    <h2>Sự cố</h2>
    <div class="ln">
      <button type="button" :disabled="busy" @click="run">{{ busy ? "Đang kiểm…" : "Kiểm tra máy" }}</button>
      <button type="button" @click="copyDiag">Copy chẩn đoán</button>
      <button type="button" @click="viewLog">Xem log</button>
      <button type="button" @click="openLogs">Mở thư mục log</button>
      <span v-if="info" class="ok" role="status">{{ info }}</span>
    </div>
    <div v-if="err" class="error" role="alert">{{ err }}</div>
    <table v-if="diag" class="dt">
      <tbody>
        <tr v-for="it in items" :key="it.label">
          <td :class="it.ok ? 'ok' : 'error'"><Icon :name="it.ok ? 'check' : 'close'" :size="14" :aria-label="it.ok ? 'Đạt' : 'Chưa đạt'" /></td>
          <td class="nm">{{ it.label }}</td>
          <td class="d"><div v-if="!it.ok && it.hint">{{ it.hint }}</div><div v-if="it.detail" class="dim">{{ it.detail }}</div></td>
        </tr>
        <tr><td></td><td class="nm">File của app</td><td class="d dim"><div>{{ diag.configFile }}</div><div>{{ diag.logFile }}</div></td></tr>
      </tbody>
    </table>
    <pre v-if="logLines">{{ logLines.join("\n") }}</pre>
  </section>
</template>

<style scoped>
.ln { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); }
.dt { margin-top: var(--s2); }
.dt td { padding-top: var(--s1); padding-bottom: var(--s1); vertical-align: top; }
.nm { white-space: nowrap; }
.d { width: 100%; overflow-wrap: anywhere; }
pre { max-height: 220px; overflow: auto; margin: var(--s2) 0 0; padding: var(--s2); font-size: var(--fs); white-space: pre-wrap; overflow-wrap: anywhere; background: var(--well); border-radius: var(--rs); }
</style>
