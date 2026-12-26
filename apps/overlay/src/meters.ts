// Dữ liệu cho một hàng đo (components/stats/Meter.vue).
import { fmtNum, fmtStat } from "./api";

export interface Bar { label: string; vi?: string; value: string; pct?: number; mark?: number; color?: string; note?: string | null; bad?: boolean }

/** Spirit đang giữ trên tổng; `free` âm là thiếu. */
export function spiritBar(total: number, free: number | null): Bar {
  const used = free == null ? 0 : total - free;
  const lack = free != null && free < 0;
  return {
    label: "Spirit", value: free == null ? fmtStat(total) : `${fmtNum(used)}/${fmtNum(total)}`, pct: lack ? 100 : (used / Math.max(1, total)) * 100,
    color: lack ? "var(--warn)" : "var(--spirit)", bad: lack, note: free == null ? null : lack ? `thiếu ${fmtNum(-free)}` : `dư ${fmtNum(free)}`,
  };
}
