<script setup lang="ts">
// Mọi thông tin bản quyền, giấy phép và nguồn nằm ở đây, để các bảng dùng lúc chơi không phải ghi lại.
import { ref } from "vue";
import { api } from "../../api";
import credits from "../../data/credits.json";
import { sources } from "../../endgame";
import Icon from "../icons/Icon.vue";

const err = ref<string | null>(null);
const notices = ref<string | null>(null);
const guides = Object.values(sources);

async function go(url: string) {
  err.value = null;
  try {
    await api.openLink(url);
  } catch (e) {
    err.value = String(e);
  }
}
async function loadNotices(ev: Event) {
  if (!(ev.target as HTMLDetailsElement).open || notices.value) return;
  try {
    const r = await fetch("/third-party.txt");
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    notices.value = await r.text();
  } catch (e) {
    err.value = `Không đọc được giấy phép thư viện: ${e}`;
  }
}
</script>

<template>
  <div>
    <h3>Path of Exile 2</h3>
    <p>VPoe2 do người chơi làm, không phải sản phẩm của Grinding Gear Games và không được GGG tài trợ hay xác nhận.</p>
    <p>Path of Exile 2, tên, hình ảnh và dữ liệu trong game thuộc về Grinding Gear Games.</p>

    <h3>VPoe2</h3>
    <p>Phần mềm tự do theo giấy phép GPL-3.0-or-later: bạn được dùng, sửa và chia sẻ lại theo giấy phép đó. App không kèm bảo hành nào.</p>

    <template v-for="g in credits" :key="g.group">
      <h3>{{ g.group }}</h3>
      <div v-for="c in g.items" :key="c.name" class="c">
        <div class="t"><b>{{ c.name }}</b> <span class="dim">{{ c.by }}</span><div class="dim u">{{ c.use }}</div></div>
        <span class="lic">{{ c.license }}</span>
        <button type="button" class="ibtn" title="Mở trong trình duyệt" :aria-label="`Mở trang ${c.name}`" @click="go(c.url)"><Icon name="external" :size="14" /></button>
      </div>
    </template>

    <details>
      <summary>Nguồn của phần hướng dẫn endgame ({{ guides.length }})</summary>
      <div v-for="s in guides" :key="s.title" class="c">
        <div class="t">{{ s.title }}<div class="dim u">{{ [s.patch && `bản ${s.patch}`, s.date && `xem ngày ${s.date}`].filter(Boolean).join(", ") }}</div></div>
        <button v-if="s.url" type="button" class="ibtn" title="Mở trong trình duyệt" :aria-label="`Mở ${s.title}`" @click="go(s.url)"><Icon name="external" :size="14" /></button>
      </div>
    </details>
    <details @toggle="loadNotices">
      <summary>Giấy phép của thư viện đi kèm</summary>
      <pre>{{ notices ?? "Đang tải…" }}</pre>
    </details>
    <div v-if="err" class="error">{{ err }}</div>
  </div>
</template>

<style scoped>
p { margin: 0 0 var(--s2); max-width: 65ch; }
.c { display: flex; align-items: center; gap: var(--s3); padding: var(--s1) 0; border-bottom: 1px solid var(--border-faint); }
.t { flex: 1; min-width: 0; }
.u { font-size: var(--fs-s); }
.lic { flex: none; font-size: var(--fs-s); color: var(--dim); }
details { margin-top: var(--s4); }
pre { max-height: 320px; overflow: auto; white-space: pre-wrap; font-size: var(--fs-s); }
</style>
