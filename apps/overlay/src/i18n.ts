// Hai ngôn ngữ. Tiếng Việt viết thẳng trong mã nguồn và là khoá; bản Anh ở src/i18n/*.en.json.
// Chữ trong .vue, .ts và JSON nội dung được scripts/i18n-core.mjs bọc bằng `tr`/`trf`/`trDeep` lúc build, không phải viết tay.
// Câu do Rust trả về dịch ở api.ts (`trRust`). `initLang` phải xong trước khi nạp giao diện (main.ts).
export type Lang = "vi" | "en";
type Dict = Record<string, string>;

let lang: Lang = "vi";
let dict: Dict = {};
let rust: Dict = {};
let patterns: { re: RegExp; to: string }[] = [];

export const isEn = () => lang === "en";
/** Mã cho Intl: giờ và số viết theo ngôn ngữ đang chọn. */
export const locale = () => (lang === "en" ? "en-GB" : "vi-VN");

export async function initLang(l: Lang): Promise<void> {
  if (l !== "en") return;
  const [ui, content, rs] = await Promise.all([import("./i18n/ui.en.json"), import("./i18n/content.en.json"), import("./i18n/rust.en.json")]);
  useDict({ ...(content.default as Dict), ...(ui.default as Dict) }, rs.default as Dict);
}

export function useDict(d: Dict, r: Dict): void {
  lang = "en";
  dict = d;
  rust = r;
  // Mẫu có nhiều chữ cố định hơn thử trước, để mẫu chung không nuốt mẫu riêng.
  patterns = Object.entries(r)
    .filter(([k]) => /\{\d\}/.test(k))
    .sort(([a], [b]) => b.replace(/\{\d\}/g, "").length - a.replace(/\{\d\}/g, "").length)
    .map(([k, to]) => ({ re: new RegExp(`^${k.split(/\{\d\}/).map((s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("([\\s\\S]*?)")}$`), to }));
}

const fill = (s: string, a: unknown[]) => {
  const out = s.replace(/\{(\d)\}/g, (_, i: string) => String(a[Number(i)] ?? ""));
  // "1 minutes ago" → "1 minute ago"; chỉ khi số 1 là phần được điền vào.
  return isEn() && a.some((x) => String(x) === "1") ? out.replace(/(?<![\d.,])1 ([a-z]{2,}[^s\W])s\b/, "1 $1") : out;
};

export const tr = (s: string): string => dict[s] ?? s;
export const trf = (s: string, ...a: unknown[]): string => fill(dict[s] ?? s, a);

function deep<T>(v: T, f: (s: string) => string): T {
  if (typeof v === "string") return f(v) as T;
  if (v && typeof v === "object") for (const k of Object.keys(v) as (keyof T)[]) v[k] = deep(v[k], f);
  return v;
}

/** JSON nội dung (sửa tại chỗ). */
export const trDeep = <T>(v: T): T => (isEn() ? deep(v, tr) : v);

const VI = /[\u00c0-\u00c3\u00c8-\u00ca\u00cc\u00cd\u00d2-\u00d5\u00d9\u00da\u00dd\u00e0-\u00e3\u00e8-\u00ea\u00ec\u00ed\u00f2-\u00f5\u00f9\u00fa\u00fd\u0102\u0103\u0110\u0111\u0128\u0129\u0168\u0169\u01a0\u01a1\u01af\u01b0\u1ea0-\u1ef9]/;

/** Một câu của Rust: khớp nguyên câu, rồi theo mẫu `format!`; phần điền vào mẫu cũng có thể là câu cần dịch. */
export function trMsg(s: string): string {
  if (!isEn()) return s;
  const hit = rust[s];
  if (hit !== undefined) return hit;
  if (!VI.test(s)) return s;
  for (const p of patterns) {
    const m = p.re.exec(s);
    if (m) return fill(p.to, m.slice(1).map(trMsg));
  }
  return s.includes("\n") ? s.split("\n").map(trMsg).join("\n") : s;
}

/** Kết quả hoặc sự kiện từ Rust (sửa tại chỗ). */
export const trRust = <T>(v: T): T => (isEn() ? deep(v, trMsg) : v);

/** "1.5" → dấu thập phân của ngôn ngữ đang chọn. */
export const dec = (s: string) => (isEn() ? s : s.replace(".", ","));
