// Chuẩn hoá chữ và xếp hạng cho ô tìm nhanh (spec 28 §7). Hàm thuần.

/** Bỏ dấu tiếng Việt, chữ thường, bỏ dấu câu, gom khoảng trắng. */
export function fold(s: string): string {
  return s
    .normalize("NFD").replace(/[\u0300-\u036f]/g, "")
    .replace(/[đĐ]/g, "d").toLowerCase()
    .replace(/['’`]/g, "")
    .replace(/[^a-z0-9%+]+/g, " ").trim();
}

export interface Entry<T = unknown> {
  /** tên, đã fold */
  name: string;
  /** từ khoá thêm + nội dung, đã fold */
  body: string;
  /** thứ tự khi cùng bậc, nhỏ đứng trước */
  prio: number;
  item: T;
}

/** 0 nguyên tên · 1 đầu tên · 2 đầu từ trong tên · 3 chứa trong tên hoặc tên có đủ mọi từ · 4 đủ mọi từ (tên + nội dung) · null không khớp. */
export function rank(e: Entry, q: string, words: string[]): number | null {
  if (e.name === q) return 0;
  if (e.name.startsWith(q)) return 1;
  if ((" " + e.name).includes(" " + q)) return 2;
  if (e.name.includes(q)) return 3;
  const name = " " + e.name;
  if (words.length > 1 && words.every((w) => name.includes(" " + w))) return 3;
  const hay = name + " " + e.body;
  return words.every((w) => hay.includes(" " + w)) ? 4 : null;
}

/** Hai từ khác nhau tối đa một phép sửa (thêm, bớt, đổi hoặc đảo hai chữ cạnh nhau). */
export function nearWord(a: string, b: string): boolean {
  if (a === b) return true;
  const d = b.length - a.length;
  if (Math.abs(d) > 1) return false;
  let i = 0;
  while (i < a.length && i < b.length && a[i] === b[i]) i++;
  if (d === 0) {
    return a.slice(i + 1) === b.slice(i + 1) || (a[i] === b[i + 1] && a[i + 1] === b[i] && a.slice(i + 2) === b.slice(i + 2));
  }
  const [short, long] = d > 0 ? [a, b] : [b, a];
  return short.slice(i) === long.slice(i + 1);
}

/** Từ đệm trong câu hỏi ("lấy spirit ở đâu"); chỉ bỏ khi tìm nguyên câu không ra. */
const FILLER = new Set("lam sao the nao gi la o dau bao nhieu co khong cach lay kiem nen duoc cho thi bi khi nhu ra va hay cua mot cai de".split(" "));

const TONE: Record<string, string> = { "\u0301": "s", "\u0300": "f", "\u0309": "r", "\u0303": "x", "\u0323": "j" };

/** Bộ gõ Telex biến "hare" thành "hảe": trả lại chữ đã gõ. `tail`: phím dấu gõ ở cuối từ ("boots" thành "bốt"). */
export function untelex(s: string, tail = false): string {
  return s.replace(/[đĐ]/g, "dd").normalize("NFD").replace(/[a-zA-Z\u0300-\u036f]+/g, (word) => {
    let end = "";
    return word.replace(/([a-zA-Z])([\u0300-\u036f]+)/g, (_, c: string, marks: string) => {
      const tone = [...marks].map((m) => TONE[m] ?? "").join("");
      if (tail) end += tone;
      return c + (marks.includes("\u0302") ? c : "") + (/[\u0306\u031b]/.test(marks) ? "w" : "") + (tail ? "" : tone);
    }) + end;
  });
}

export function search<T>(entries: Entry<T>[], query: string, limit = 12): T[] {
  const all = fold(query);
  if (!all) return [];
  const typed = [...new Set([fold(untelex(query)), fold(untelex(query, true))])].filter((q) => q && q !== all);
  const direct = ranked(entries, all);
  if (direct.length) {
    // "hảe" khớp Haemorrhage nhưng người dùng gõ "hare"; "bốt" khớp Skitterbots nhưng họ gõ "boots":
    // gộp hai cách đọc, khớp tốt hơn đứng trước, ngang nhau thì câu đang hiện trên ô đứng trước.
    const both = typed.length ? [...direct, ...typed.flatMap((q) => ranked(entries, q, false))].sort((a, b) => a.r - b.r) : direct;
    return [...new Set(both.map((h) => h.e.item))].slice(0, limit);
  }
  const core = all.split(" ").filter((w) => !FILLER.has(w)).join(" ");
  for (const q of [...typed, core]) {
    const hits = q && q !== all ? ranked(entries, q) : [];
    if (hits.length) return hits.slice(0, limit).map((h) => h.e.item);
  }
  return [];
}

/** Mọi mục khớp, tốt nhất trước. */
function ranked<T>(entries: Entry<T>[], q: string, near = true): { r: number; e: Entry<T> }[] {
  const words = q.split(" ");
  let hits: { r: number; e: Entry<T> }[] = [];
  for (const e of entries) {
    const r = rank(e, q, words);
    if (r !== null) hits.push({ r, e });
  }
  if (near && !hits.length && q.length >= 4) {
    hits = entries
      .filter((e) => { const names = e.name.split(" "); return words.every((w) => names.some((n) => (w.length >= 4 ? nearWord(w, n) : n === w))); })
      .map((e) => ({ r: 5, e }));
  }
  return hits
    .sort((a, b) => a.r - b.r || a.e.prio - b.e.prio || a.e.name.length - b.e.name.length || (a.e.name < b.e.name ? -1 : 1));
}
