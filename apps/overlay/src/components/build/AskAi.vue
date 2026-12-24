<script setup lang="ts">
// Soạn câu lệnh để nhờ AI ngoài app dựng build. Chỉ chép chữ, không gọi AI.
import { computed, ref, watch } from "vue";
import { api } from "../../api";
import { aiPrompt, CLASSES, isShareLink, type AiKind } from "../../aiPrompt";
import Hint from "../ui/Hint.vue";
import Segmented from "../ui/Segmented.vue";

const KINDS = [
  { id: "run", label: "AI chạy lệnh" },
  { id: "chat", label: "AI chỉ chat" },
];
const BUDGETS = ["thấp, chủ yếu đồ tự nhặt", "vừa, vài Divine", "cao, hàng chục Divine trở lên"];

const kind = ref<string>("run");
const cls = ref("");
const style = ref("");
const budget = ref(BUDGETS[0]);
const base = ref("");
const copied = ref(false);
const err = ref<string | null>(null);

const badBase = computed(() => kind.value === "run" && !!base.value.trim() && !isShareLink(base.value));
watch([kind, cls, style, budget, base], () => { copied.value = false; });

async function copy() {
  err.value = null;
  try {
    await api.copyText(aiPrompt({ kind: kind.value as AiKind, cls: cls.value, style: style.value, budget: budget.value, base: base.value }));
    copied.value = true;
  } catch (e) {
    err.value = String(e);
  }
}
</script>

<template>
  <details class="ai">
    <summary>
      <div>
        <b>Nhờ AI dựng build</b>
        <div class="dim small">Codex, Antigravity và AI khác chỉnh build, đo DPS thật trên máy bạn. Dùng được tài khoản miễn phí.</div>
      </div>
    </summary>
    <div class="body">
      <Segmented v-model="kind" :items="KINDS" label="Loại AI" />
      <div class="dim small">
        {{ kind === "run" ? "Codex, Antigravity, Claude Code, Grok Build (Cursor cũ): tự chạy pob2 trên máy bạn, sửa build và đo số thật." : "ChatGPT, Gemini, Claude trên web hay điện thoại: chỉ gợi ý build, bạn tự lấy mã trên poe.ninja." }}
      </div>
      <label class="f">
        <span>Class</span>
        <select v-model="cls"><option value="">Để AI gợi ý</option><option v-for="c in CLASSES" :key="c" :value="c">{{ c }}</option></select>
      </label>
      <label class="f"><span>Lối chơi</span><input v-model="style" type="text" maxlength="200" placeholder="Ví dụ: cận chiến, dọn map nhanh, ít nút" /></label>
      <label class="f">
        <span>Ngân sách</span>
        <select v-model="budget"><option v-for="b in BUDGETS" :key="b" :value="b">{{ b }}</option></select>
      </label>
      <label v-if="kind === 'run'" class="f">
        <span>Build gốc <Hint text="Build có sẵn để AI sửa tiếp. Chỉ có mã PoB thì để trống ô này và lưu mã thành file build-in.txt trong thư mục của AI." /></span>
        <input v-model="base" type="text" placeholder="Link pobb.in hoặc poe.ninja/poe2/pob/…" :aria-invalid="badBase" />
      </label>
      <div v-if="badBase" class="warnbox" role="alert">Chỉ nhận link pobb.in hoặc poe.ninja/poe2/pob. Link trang nhân vật có tên tài khoản: bấm "Copy PoB Code" ở đó rồi lưu mã thành file build-in.txt.</div>
      <div class="row">
        <button class="primary" :disabled="badBase" @click="copy">{{ copied ? "Đã chép" : "Chép câu lệnh" }}</button>
      </div>
      <div v-if="err" class="error" role="alert">{{ err }}</div>
      <ol v-if="kind === 'run'">
        <li>Tạo một thư mục trống và mở nó trong AI.</li>
        <li>Dán câu lệnh. AI xin quyền thì chỉ cho chạy <b>pob2</b> và ghi file trong thư mục đó.</li>
        <li>AI đọc build rồi hỏi lại. Trả lời nó, ví dụ "đồng ý, giữ hết unique, làm tiếp".</li>
        <li>Xong, mở <b>build-out.txt</b>, chép hết, dán vào ô ở trên rồi bấm Đọc.</li>
      </ol>
      <ol v-else>
        <li>Dán câu lệnh vào khung chat và chọn một build được gợi ý.</li>
        <li>Lên poe.ninja tìm nhân vật tương tự, bấm "Copy PoB Code".</li>
        <li>Dán mã vào ô ở trên rồi bấm Đọc. DPS và EHP do pob2 đo.</li>
      </ol>
    </div>
  </details>
</template>

<style scoped>
.ai { max-width: 540px; margin: var(--s3) 0; }
summary { padding: var(--s2) var(--s3); border: 1px solid var(--gold); border-radius: var(--radius); background: var(--bg-raise); cursor: pointer; }
summary b { color: var(--gold); }
.ai[open] summary { margin-bottom: var(--s2); }
.body { display: flex; flex-direction: column; align-items: stretch; gap: var(--s2); padding: var(--s3); border: 1px solid var(--border-soft); border-radius: 3px; background: var(--bg-raise); }
.body > :deep(.seg) { align-self: flex-start; }
.f { display: grid; grid-template-columns: 90px 1fr; align-items: center; gap: var(--s2); }
.row { margin: 0; }
.small { font-size: var(--fs-s); }
ol { margin: 0; padding-left: 20px; display: flex; flex-direction: column; gap: 3px; }
</style>
