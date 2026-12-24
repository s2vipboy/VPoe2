<script setup lang="ts">
import { locale } from "../../i18n";
import { computed, ref } from "vue";
import { type SessionEvent } from "../../api";

const props = defineProps<{ events: SessionEvent[]; syncKey?: string }>();
const LIMIT = 40;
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
    <div v-if="!events.length" class="dim small">
      Chưa có dữ liệu — bấm phím Đồng bộ ({{ key }}) hoặc bật Theo dõi Client.txt trong Cài đặt.
    </div>
    <template v-else>
      <div v-for="(r, i) in shown" :key="i" class="row" :class="'k-' + r.e.kind">
        <span class="t">{{ hm(r.e.at) }}</span>
        <span class="mk">{{ MARK[r.e.kind] }}</span>
        <span class="lb" :title="r.e.label">{{ r.e.kind === "death" ? `${r.e.label} chết` : r.e.label }}</span>
        <span class="sp">{{ r.span }}</span>
      </div>
      <button v-if="!showAll && rows.length > LIMIT" class="more" @click="showAll = true">
        Xem thêm ({{ rows.length - LIMIT }})
      </button>
    </template>
  </div>
</template>

<style scoped>
.tl { font-size: var(--fs-s); }
.row { display: grid; grid-template-columns: 44px 14px 1fr auto; gap: 6px; align-items: baseline; padding: 1px 0; border-left: 1px solid var(--border-faint); padding-left: 4px; }
.t { color: var(--dim); font-variant-numeric: tabular-nums; }
.mk { text-align: center; font-size: var(--fs-s); }
.lb { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.sp { color: var(--dim); font-variant-numeric: tabular-nums; text-align: right; }
.k-town .mk, .k-town .lb { color: var(--dim); }
.k-zone .mk, .k-zone .lb { color: var(--text); }
.k-map .mk, .k-map .lb { color: var(--gold); }
.k-death .mk, .k-death .lb { color: var(--warn); }
.k-level .mk, .k-level .lb { color: var(--ok); }
.more { margin-top: 4px; font-size: var(--fs-s); cursor: pointer; background: none; border: 1px solid var(--border-soft); color: var(--text); border-radius: 3px; padding: 1px 8px; }
</style>
