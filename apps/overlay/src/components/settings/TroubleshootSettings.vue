<script setup lang="ts">
import { computed, ref } from "vue";
import Hint from "../ui/Hint.vue";
import IconBtn from "../ui/IconBtn.vue";
import { api, type Diagnostics } from "../../api";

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
      hint: "Cài pob2 và chạy pob2 status.",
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
    await api.copyText(JSON.stringify(diag.value, null, 2));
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

async function patchPob2() {
  busy.value = true;
  err.value = null;
  info.value = null;
  try {
    info.value = "Đã chạy sửa lỗi Tìm đồ nâng cấp: " + (await api.patchPob2());
  } catch (e) {
    err.value = String(e);
  } finally {
    busy.value = false;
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
  <div>
    <h3>Sự cố</h3>
    <div class="row">
      <button class="primary" :disabled="busy" @click="run">Kiểm tra</button>
      <IconBtn icon="copy" tip="Copy chẩn đoán" @click="copyDiag" />
      <IconBtn icon="search" tip="Xem log" @click="viewLog" />
      <IconBtn icon="external" tip="Mở thư mục log" @click="openLogs" />
    </div>
    <div v-for="it in items" :key="it.label" class="ts-item">
      <span :class="it.ok ? 'ok' : 'error'" class="ts-mark">{{ it.ok ? "✓" : "✗" }}</span>
      <div>
        {{ it.label }}
        <Hint v-if="it.detail || (!it.ok && it.hint)">
          <div v-if="it.detail" class="ts-detail">{{ it.detail }}</div>
          <div v-if="!it.ok && it.hint">{{ it.hint }}</div>
        </Hint>
      </div>
    </div>
    <div v-if="diag" class="ts-item">
      <span class="ts-mark"></span>
      <div>
        File config/log
        <Hint>
          <div class="ts-detail">{{ diag.configFile }}</div>
          <div class="ts-detail">{{ diag.logFile }}</div>
        </Hint>
      </div>
    </div>
    <pre v-if="logLines" class="ts-log">{{ logLines.join("\n") }}</pre>
    <div class="row">
      <button :disabled="busy" @click="patchPob2">Sửa lỗi Tìm đồ nâng cấp</button>
      <Hint text="Sửa một lỗi trong pob2 0.2.0 làm Nâng cấp không tính được trọng số. Có lưu bản cũ; pob2 tự khởi động lại." />
    </div>
    <div v-if="info" class="ok">{{ info }}</div>
    <div v-if="err" class="error">{{ err }}</div>
  </div>
</template>

<style scoped>
.ts-item {
  display: flex;
  gap: 8px;
  margin: 6px 0;
}
.ts-mark {
  font-weight: bold;
  width: 14px;
}
.ts-detail {
  word-break: break-all;
  font-size: var(--fs-s);
}
.ts-log {
  max-height: 220px;
  overflow: auto;
  font-size: var(--fs-s);
  white-space: pre-wrap;
  word-break: break-all;
  background: rgba(0, 0, 0, 0.35);
  padding: 6px;
  border: 1px solid #3a3226;
}
</style>
