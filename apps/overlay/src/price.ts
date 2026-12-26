// Hàm thuần cho cửa sổ Kiểm giá (spec 27 §6). Có test ở test/price-trade.test.mjs.
import type { PriceMode, QueryDraft } from "./api";

const CURRENCY_NAMES: Record<string, string> = {
  exalted: "Exalted Orb", divine: "Divine Orb", chaos: "Chaos Orb", regal: "Regal Orb",
  alch: "Orb of Alchemy", aug: "Orb of Augmentation", transmute: "Orb of Transmutation",
  vaal: "Vaal Orb", annul: "Orb of Annulment", mirror: "Mirror of Kalandra",
};
export const curName = (c: string) => CURRENCY_NAMES[c] ?? c;
export const shortCur = (c: string) => curName(c).replace(/ Orb$/, "");

/** Khoá của một lần tìm: chế độ + toàn bộ bộ lọc. */
export const draftKey = (draft: QueryDraft | null, mode: PriceMode) => (draft ? JSON.stringify([mode, draft]) : "");

/** Đã tìm rồi và bộ lọc khác lần đó → nút đổi thành "Tìm lại". */
export const changedSinceSearch = (sentKey: string, draft: QueryDraft | null, mode: PriceMode) =>
  sentKey !== "" && sentKey !== draftKey(draft, mode);

export const normLine = (s: string) => s.toLowerCase().replace(/[+-]?\d+(\.\d+)?/g, "#").replace(/\s+/g, " ").trim();

/** Dòng tổng (pseudo) không có nguyên văn trên món: khớp theo các dòng góp vào nó. */
const PSEUDO: [RegExp, RegExp][] = [
  [/total elemental resistance/, /to (fire|cold|lightning|all elemental|fire and \w+|cold and \w+) resistances?/],
  [/total chaos resistance/, /chaos resistance/],
  [/total maximum life/, /to maximum life/],
];

/** Dòng của tin đăng có khớp bộ lọc đã dùng không. */
export function lineMatches(line: string, used: string[]): boolean {
  const l = normLine(line);
  return used.some((u) => {
    const n = normLine(u);
    return n === l || PSEUDO.some(([p, part]) => p.test(n) && part.test(l));
  });
}

/** "20% increased Movement Speed", 18 → "Movement Speed ≥ 18": tóm tắt một dòng lọc. */
export function briefFilter(text: string, min?: number | null, max?: number | null): string {
  const name = text.replace(/[+-]?\d+(\.\d+)?%?/g, "").replace(/\b(increased|to|total|maximum)\b/gi, "").replace(/\s+/g, " ").trim();
  const range = min != null && max != null ? ` ${min}–${max}` : min != null ? ` ≥ ${min}` : max != null ? ` ≤ ${max}` : "";
  return name + range;
}

/** Chợ chỉ đếm tới 10,000 tin. */
export const countListings = (n: number) => (n >= 10000 ? "hơn 10,000 tin" : `${n} tin`);

/** Số giây phải chờ trong lỗi giới hạn tần suất ("Chợ yêu cầu chờ N giây"). */
export function waitSeconds(err: string): number | null {
  const m = /(?:chờ|wait) (\d+) (?:giây|seconds)/.exec(err);
  return m ? Number(m[1]) : null;
}

/** Khoảng thời gian ngắn: "40 s", "3 phút", "2 giờ", "5 ngày". Nhận ISO hoặc giây Unix. */
/** Câu cho biết đang so với đồ nào. */
export function gearText(g: { at: number; worn: string[] | null } | null, now = Date.now()): string {
  if (!g) return "So với build mẫu, chưa phải đồ bạn đang mặc";
  if (g.worn) return `So với build mẫu, đã thay ${g.worn.length} ô bằng đồ của bạn: ${g.worn.join(", ")}`;
  return `So với đồ thật, cập nhật ${since(g.at, now)} trước`;
}

export function since(at: string | number | null | undefined, now = Date.now()): string {
  if (at == null || at === "") return "";
  const t = typeof at === "number" ? at * 1000 : Date.parse(at);
  if (Number.isNaN(t)) return "";
  const s = Math.max(0, Math.floor((now - t) / 1000));
  if (s < 60) return `${s} s`;
  if (s < 3600) return `${Math.floor(s / 60)} phút`;
  if (s < 86400) return `${Math.floor(s / 3600)} giờ`;
  return `${Math.floor(s / 86400)} ngày`;
}

/** Phần trăm hiển thị 1 số lẻ: làm tròn ra 0 thì không xanh không đỏ. */
export const deltaClass = (v: number) => (Math.abs(v) < 0.05 ? "" : v > 0 ? "up" : "down");

// ---- Hằng dùng chung cho Kiểm giá và Chợ ----
/** Hai loại tin, gọi đúng tên trong game; nút bấm mới dịch (Mua ngay, Gặp mua). */
export const SALE = { instant: "Instant Buyout", person: "In Person" };
/** Bộ lọc "Loại tin" của chợ. */
export const STATUS = [["available", "Mọi loại tin"], ["securable", SALE.instant], ["onlineleague", SALE.person]];
/** Chữ nút hỏi người bán, theo trạng thái dòng chat vừa gửi. */
export const askLabel = (s?: string) => (s === "sent" ? "Đã gửi" : s === "copied" ? "Đã chép" : "Gặp mua");
/** Bộ lọc "Đăng trong" của chợ. */
export const LISTED = [
  ["1hour", "1 giờ"], ["3hours", "3 giờ"], ["12hours", "12 giờ"], ["1day", "1 ngày"], ["3days", "3 ngày"],
  ["1week", "1 tuần"], ["2weeks", "2 tuần"], ["1month", "1 tháng"], ["2months", "2 tháng"],
];
export const ONLINE = { online: "Online", afk: "AFK", offline: "Offline" };
/** Ô số: trống hoặc gõ dở → null. */
export function num(v: string): number | null {
  if (v.trim() === "") return null;
  const n = Number(v);
  return Number.isFinite(n) ? n : null;
}

// ---- Giá thường gặp (spec 36 §2) ----
export type Trust = "high" | "mid" | "low";
export interface Estimate {
  /** Giá thường gặp, rẻ nhất và đắt nhất trong nhóm đã tính. Cùng đơn vị `unit`. */
  mid: number; low: number; high: number;
  /** "exalted" khi quy đổi được, không thì loại tiền phổ biến nhất. */
  unit: string;
  trust: Trust;
  sellers: number;
  /** Mọi giá đã tính (một giá mỗi người bán), rẻ trước. */
  all: number[];
  /** Giá mồi đã bỏ. */
  bait: number | null;
}
type Offer = { amount: number; currency: string; seller: string; id: string };

/** Một giá mỗi người bán, bỏ tin mồi, lấy giữa 5 giá rẻ nhất. `rates`: loại tiền → Exalted. null = không có giá nào dùng được. */
export function estimate(listings: Offer[], total: number, rates: Record<string, number>): Estimate | null {
  const ex = (c: string) => (c === "exalted" ? 1 : rates[c] > 0 ? rates[c] : null);
  const count = new Map<string, number>();
  for (const l of listings) count.set(l.currency, (count.get(l.currency) ?? 0) + 1);
  const top = [...count].sort((a, b) => b[1] - a[1])[0]?.[0];
  if (!top) return null;
  // Loại tiền phổ biến nhất chưa có tỉ giá: tính riêng trong loại đó còn hơn chỉ dựa vào vài tin quy đổi được.
  const unit = ex(top) == null ? top : "exalted";
  const best = new Map<string, number>();
  for (const l of listings) {
    const v = unit === "exalted" ? (ex(l.currency) ?? 0) * l.amount : l.currency === unit ? l.amount : 0;
    const who = l.seller || l.id;
    if (v > 0 && v < (best.get(who) ?? Infinity)) best.set(who, v);
  }
  let all = [...best.values()].sort((a, b) => a - b);
  if (!all.length) return null;
  const bait = all.length >= 4 && all[0] < all[1] / 2 ? all[0] : null;
  if (bait != null) all = all.slice(1);
  const near = all.slice(0, 5), n = near.length;
  const low = near[0], high = near[n - 1], spread = high / low;
  const mid = n % 2 ? near[(n - 1) / 2] : (near[n / 2 - 1] + near[n / 2]) / 2;
  const trust = total >= 20 && all.length >= 8 && spread <= 3 ? "high" : total >= 5 && all.length >= 4 && spread <= 6 ? "mid" : "low";
  return { mid, low, high, unit, trust, sellers: best.size, all, bait };
}

/** Exalted → số và loại tiền dễ đọc: từ 1 Divine trở lên thì ghi Divine. */
export function nice(v: number, unit: string, divine: number | null | undefined): { amount: number; currency: string } {
  return unit === "exalted" && divine && v >= divine ? { amount: v / divine, currency: "divine" } : { amount: v, currency: unit };
}
