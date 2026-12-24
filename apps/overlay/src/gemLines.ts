// Dòng chỉ số của gem theo level, từ dữ liệu ExileDB trên máy (spec 34 §9). Không phụ thuộc Vue để test chạy được bằng node.
export interface GemLevel {
  level: number;
  requiredLevel: number;
  cost: string | null;
  lines: string[];
}
export interface GemRec {
  name: string;
  levels: GemLevel[];
  page?: string;
}

/** Level cần xem: đúng `level` của gem, hoặc level cao nhất nhân vật dùng được. Dữ liệu không có level đó thì lấy level gần nhất bên dưới. */
export function pickLevel(levels: GemLevel[], want: { level?: number | null; charLevel?: number | null }): GemLevel | null {
  const fit = (l: GemLevel) => (want.level != null ? l.level <= want.level : want.charLevel == null || l.requiredLevel <= want.charLevel);
  return levels.filter(fit).pop() ?? levels[0] ?? null;
}

export interface GemRow {
  /** Phần của skill mà dòng thuộc về ("Aftershock"), rỗng nếu là dòng chung. */
  part: string;
  text: string;
}

/** Tách nhãn phần của skill; nguồn dính hai câu vào một dòng thì tách ra khi cả hai câu đều có bản dịch. */
export function gemRows(line: string, known: (s: string) => boolean): GemRow[] {
  const m = known(line) ? null : line.match(/^([A-Z][^:]*): (.+)$/);
  const part = m && m[1] !== "Support" ? m[1] : "";
  const split = (s: string): string[] | null => {
    if (known(s)) return [s];
    for (const c of s.matchAll(/ (?=[A-Z+\-\d])/g)) {
      const rest = known(s.slice(0, c.index)) && split(s.slice(c.index + 1));
      if (rest) return [s.slice(0, c.index), ...rest];
    }
    return null;
  };
  const text = m ? m[2] : line;
  return (split(text) ?? [text]).map((t) => ({ part, text: t }));
}
