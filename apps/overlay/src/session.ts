import type { LogSnapshot } from "./api";
import { locale } from "./i18n";

export function minSec(sec: number | null | undefined): string {
  if (sec == null) return "?";
  const s = Math.round(sec);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}
const hm = (ms: number) => (Number.isNaN(ms) ? "?" : new Date(ms).toLocaleTimeString(locale(), { hour: "2-digit", minute: "2-digit", hour12: false }));

/** Thời gian phiên = từ lúc bắt đầu tới sự kiện cuối trong Client.txt (không tới "bây giờ": log cũ hoặc đã thoát game thì đếm tới hiện tại sẽ sai). */
export function sessionSpan(snap: LogSnapshot): { text: string; tip: string } {
  const { session: s, state: st } = snap;
  let end = NaN;
  for (const a of [...(s.events ?? []).map((e) => e.at), ...s.maps.map((m) => m.enteredAt), st.zoneAt, st.levelAt]) {
    const t = a ? new Date(a).getTime() : NaN;
    if (!Number.isNaN(t) && !(t <= end)) end = t;
  }
  const start = s.startedAt ? new Date(s.startedAt).getTime() : NaN;
  const min = Math.max(0, Math.floor((end - start) / 60000));
  const text = Number.isNaN(start) || Number.isNaN(end) ? "?" : min >= 60 ? `${Math.floor(min / 60)}h${String(min % 60).padStart(2, "0")}` : `${min}m`;
  return { text, tip: `Phiên: ${hm(start)} → ${hm(end)} (sự kiện cuối)` };
}
