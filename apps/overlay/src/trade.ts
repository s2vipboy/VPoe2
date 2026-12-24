// Hàm thuần cho bảng Trade và trang Mua bán (spec 27 §7). Có test ở test/price-trade.test.mjs.
import type { HistoryEntry, TradeAction, TradeCard, TradeStatus } from "./api";
import type { IconName } from "./components/icons/Icon.vue";

/** Nút gửi chat (`action`) hoặc chỉ đổi trạng thái (`status`, không gửi gì). */
/** `main`: nút có chữ; `side`: chỉ icon; `more`: nút nguy hiểm/ít dùng, nằm sau "⋯". `short` là chữ hiện trên nút. */
export type CardButton = { label: string; short: string; tier: "main" | "side" | "more"; icon: IconName; action?: TradeAction; status?: TradeStatus };

/** Ngôn ngữ có câu nhắn sẵn (khớp `tradelang.rs`). */
export const LANGS: Record<string, string> = {
  en: "tiếng Anh", pt: "tiếng Bồ Đào Nha", ru: "tiếng Nga", th: "tiếng Thái", de: "tiếng Đức", fr: "tiếng Pháp",
  es: "tiếng Tây Ban Nha", ja: "tiếng Nhật", ko: "tiếng Hàn", zh: "tiếng Hoa",
};
/** Nút gửi câu nhắn theo ngôn ngữ, còn lại là lệnh của game. */
const SAYS = new Set<TradeAction>(["wait", "thanks", "sold", "ask"]);
export const saysMessage = (b: Pick<CardButton, "action">) => !!b.action && SAYS.has(b.action);

/** Nút Xong đi hai bước, mỗi bước một lần bấm và một dòng chat: gửi cảm ơn, rồi rời party. */
export function cardButtons(c: Pick<TradeCard, "dir" | "thanked">, ownName: string | null | undefined): CardButton[] {
  type Tier = CardButton["tier"];
  const send = (tier: Tier, action: TradeAction, icon: IconName, short: string, label: string): CardButton => ({ tier, action, icon, short, label });
  const mark = (tier: Tier, status: TradeStatus, icon: IconName, short: string, label: string): CardButton => ({ tier, status, icon, short, label });
  const leave = (tier: Tier) => (ownName ? [send(tier, "leave", "door-exit", "Rời party", "Rời party")] : []);
  const finish = c.thanked ? leave("main") : [send("main", "thanks", "check", "Xong", "Xong: gửi lời cảm ơn, bấm lần nữa để rời party")];
  const quiet = mark("more", "done", "check", "Xong, không nhắn", "Đánh dấu xong, không nhắn gì");
  const close = mark("side", "done", "close", "Đóng", "Đóng thẻ, vẫn ở trong party");
  if (c.dir === "in") {
    return [
      send("main", "invite", "invite", "Invite", "Mời khách vào party"), send("main", "trade", "exchange", "Trade", "Mở cửa sổ trade"),
      ...finish,
      ...(c.thanked ? [close] : [send("side", "wait", "hourglass", "Đợi", "Nhắn đợi chút"), mark("side", "ignored", "eye-off", "Bỏ qua", "Bỏ qua khách này")]),
      send("more", "sold", "sold-out", "Đã bán", "Báo đã bán"), send("more", "kick", "kick", "Kick", "Mời ra khỏi party"), quiet,
    ];
  }
  return [
    send("main", "invite", "invite", "Invite", "Mời người bán vào party"), send("main", "hideout", "home-go", "Hideout", "Tới hideout người bán"),
    send("main", "trade", "exchange", "Trade", "Mở cửa sổ trade"),
    ...finish,
    c.thanked ? close : mark("side", "cancelled", "close", "Bỏ", "Bỏ thẻ này"),
    send("more", "ask", "ask", "Hỏi", "Hỏi còn hàng không"), send("more", "resend", "repeat", "Gửi lại", "Gửi lại câu hỏi mua"),
    ...(c.thanked ? [] : leave("more")), quiet,
  ];
}

/** Nút được làm nổi theo trạng thái thẻ. */
export function mainAction(c: Pick<TradeCard, "dir" | "status" | "inArea" | "thanked">): TradeAction | null {
  if (c.thanked) return "leave";
  if (c.status === "trading" || c.status === "done") return "thanks";
  if (c.status === "invited") return c.inArea || c.dir === "out" ? "trade" : null;
  if (c.status === "new") return c.dir === "in" ? "invite" : c.inArea ? "trade" : "hideout";
  return null;
}

/** Số khách đang chờ (hỏi mua của mình, thẻ còn mở). */
export const waitingBuyers = (cards: Pick<TradeCard, "dir" | "status">[]) =>
  cards.filter((c) => c.dir === "in" && (c.status === "new" || c.status === "invited" || c.status === "trading")).length;

export interface DayTotal {
  day: string;
  sold: number;
  bought: number;
  /** Số giao dịch không quy được ra Exalted. */
  unpriced: number;
  rows: HistoryEntry[];
}

/** Gộp lịch sử (mới nhất trước) theo ngày trên máy. */
export function byDay(entries: HistoryEntry[]): DayTotal[] {
  const out: DayTotal[] = [];
  for (const e of entries) {
    const d = new Date(e.at * 1000);
    const day = `${String(d.getDate()).padStart(2, "0")}/${String(d.getMonth() + 1).padStart(2, "0")}/${d.getFullYear()}`;
    let g = out.find((x) => x.day === day);
    if (!g) out.push((g = { day, sold: 0, bought: 0, unpriced: 0, rows: [] }));
    g.rows.push(e);
    if (e.exalted == null) g.unpriced++;
    else if (e.dir === "in") g.sold += e.exalted;
    else g.bought += e.exalted;
  }
  return out;
}

/** Điểm cho <polyline> của biểu đồ nhỏ; dưới 2 giá trị thì "". */
export function sparkPoints(values: number[], w: number, h: number): string {
  if (values.length < 2) return "";
  const min = Math.min(...values), max = Math.max(...values);
  return values
    .map((v, i) => {
      const x = (i / (values.length - 1)) * w;
      const y = max === min ? h / 2 : h - ((v - min) / (max - min)) * h;
      return `${+x.toFixed(1)},${+y.toFixed(1)}`;
    })
    .join(" ");
}
