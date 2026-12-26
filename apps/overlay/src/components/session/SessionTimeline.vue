<script setup lang="ts">
import { locale } from "../../i18n";
import { computed, ref } from "vue";
import { type SessionEvent } from "../../api";

const props = defineProps<{ events: SessionEvent[]; syncKey?: string }>();
const LIMIT = 12;
const showAll = ref(false);

function ms(at: string | null): number | null {
  if (!at) return null;
  const t = new Date(at).getTime();
  return Number.isNaN(t) ? null : t;
}
function hm(at: string | null) {
  const t = ms(at);
  return t == null ? "--:--" : new Date(t).toLocaleTimeString(locale(), { hour: "2-digit", minute: "2-digit", hour12: false });
}
function dur(sec: number) {
  if (sec < 60) return `${Math.max(0, Math.round(sec))} giây`;
  if (sec < 3600) return `${Math.round(sec / 60)} phút`;
  return `${Math.floor(sec / 3600)} giờ ${Math.round((sec % 3600) / 60)} phút`;
}
const isZone = (k: string) => k === "zone" || k === "map" || k === "town";
const MARK: Record<string, string> = { town: "●", zone: "●", map: "●", death: "✕", level: "↑" };

// events: mới nhất ở đầu. Thời gian ở một vùng = chênh lệch tới sự kiện vùng mới hơn kế tiếp.
const rows = computed(() => {
  const out: { e: SessionEvent; span: string }[] = [];
  let newerZoneAt: number | null = null;
  let seenZone = false;
  const ev = props.events;
  const tmp: string[] = [];
  for (const e of ev) {
    let span = "";
    if (isZone(e.kind)) {
      const t = ms(e.at);
      if (!seenZone) span = "đang ở";
      else if (t != null && newerZoneAt != null) span = dur((newerZoneAt - t) / 1000);
      seenZone = true;
      if (t != null) newerZoneAt = t;
    }
    tmp.push(span);
  }
  ev.forEach((e, i) => out.push({ e, span: tmp[i] }));
  return out;
});
const shown = computed(() => (showAll.value ? rows.value : rows.value.slice(0, LIMIT)));
const key = computed(() => props.syncKey ?? "Ctrl+Shift+L");
</script>

<template>
  <div class="tl">
    <div v-if="!events.length" class="dim">
      Chưa có dữ liệu. Bấm phím Đồng bộ ({{ key }}) hoặc bật Tự theo dõi Client.txt ở Cài đặt → Game.
    </div>
    <template v-else>
      <div v-for="(r, i) in shown" :key="i" class="ev" :class="'k-' + r.e.kind">
        <span class="t">{{ hm(r.e.at) }}</span>
        <span class="mk">{{ MARK[r.e.kind] }}</span>
        <span class="lb" :title="r.e.label">{{ r.e.kind === "death" ? `${r.e.label} chết` : r.e.label }}</span>
        <span class="sp">{{ r.span }}</span>
      </div>
      <button v-if="!showAll && rows.length > LIMIT" type="button" class="lk" @click="showAll = true">
        Xem thêm ({{ rows.length - LIMIT }})
      </button>
    </template>
  </div>
</template>

<style scoped>
.ev { display: grid; grid-template-columns: 44px 14px minmax(0, 1fr) auto; gap: var(--s2); align-items: center; min-height: 28px; border-top: 1px solid var(--border-faint); }
.ev:first-child { border-top: 0; }
.t, .sp { color: var(--dim); }
.mk { text-align: center; }
.lb { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.k-town .mk, .k-town .lb { color: var(--dim); }
.k-map .mk, .k-map .lb { color: var(--gold); }
.k-death .mk, .k-death .lb { color: var(--warn); }
.k-level .mk, .k-level .lb { color: var(--ok); }
</style>
