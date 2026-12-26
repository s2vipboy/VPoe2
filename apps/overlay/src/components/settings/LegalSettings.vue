<script setup lang="ts">
// Mọi thông tin bản quyền, giấy phép và nguồn nằm ở đây, để các bảng dùng lúc chơi không phải ghi lại.
import { ref } from "vue";
import { api } from "../../api";
import credits from "../../data/credits.json";
import { sources } from "../../endgame";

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
  <section class="pane">
    <h2>Path of Exile 2</h2>
    <p>VPoe2 do người chơi làm, không phải sản phẩm của Grinding Gear Games và không được GGG tài trợ hay xác nhận.</p>
    <p>Path of Exile 2, tên, hình ảnh và dữ liệu trong game thuộc về Grinding Gear Games.</p>

    <h2>VPoe2</h2>
    <p>Phần mềm tự do theo giấy phép GPL-3.0-or-later: bạn được dùng, sửa và chia sẻ lại theo giấy phép đó. App không kèm bảo hành nào.</p>

    <template v-for="g in credits" :key="g.group">
      <h2>{{ g.group }}</h2>
      <div v-for="c in g.items" :key="c.name" class="c">
        <div class="t"><button type="button" class="lk" title="Mở trong trình duyệt" @click="go(c.url)">{{ c.name }}</button> <span class="dim">{{ c.by }}</span><div class="dim">{{ c.use }}</div></div>
        <span class="lic dim">{{ c.license }}</span>
      </div>
    </template>

    <details>
      <summary>Nguồn của phần hướng dẫn endgame ({{ guides.length }})</summary>
      <div v-for="s in guides" :key="s.title" class="c">
        <div class="t"><button v-if="s.url" type="button" class="lk" title="Mở trong trình duyệt" @click="go(s.url)">{{ s.title }}</button><template v-else>{{ s.title }}</template></div>
        <span class="lic dim">{{ [s.patch && `bản ${s.patch}`, s.date && `xem ngày ${s.date}`].filter(Boolean).join(", ") }}</span>
      </div>
    </details>
    <details @toggle="loadNotices">
      <summary>Giấy phép của thư viện đi kèm</summary>
      <pre>{{ notices ?? "Đang tải…" }}</pre>
    </details>
    <div v-if="err" class="error">{{ err }}</div>
  </section>
</template>

<style scoped>
p { margin: 0 0 var(--s2); max-width: 65ch; }
h2:not(:first-child) { margin-top: var(--s4); }
.c { display: flex; align-items: center; gap: var(--s3); padding: var(--s1) 0; border-top: 1px solid var(--border-faint); }
.t { flex: 1; min-width: 0; }
.t .lk { text-align: left; }
.lic { flex: none; }
details { margin-top: var(--s4); }
pre { max-height: 320px; overflow: auto; white-space: pre-wrap; font-size: var(--fs); }
</style>
