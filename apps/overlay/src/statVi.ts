// Bản dịch tiếng Việt của dòng chỉ số (node cây, mod món đồ, gem) và thẻ giải thích từ khoá (spec 34).
// Dữ liệu: src/data/stat-vi.json (sinh bằng scripts/build-stat-vi.mjs), src/data/keywords-vi.json (viết tay).
// Không có bản dịch → null, giao diện chỉ hiện tiếng Anh.
import { ref } from "vue";
import { isEn } from "./i18n";
import { lookupStat, plainStat, statParts, type StatPart } from "./statViCore";

export { cleanStat } from "./statViCore";
export type { StatPart } from "./statViCore";

export interface KeywordCard {
  term: string;
  short: string;
  notes: string[];
  related: string[];
  patch?: string;
  checkedAt?: string;
}
interface KeywordFile {
  patch: string;
  checkedAt: string;
  entries: Record<string, KeywordCard>;
}

let entries: Record<string, string> | null = null;
let keywords: KeywordFile | null = null;
let loading: Promise<void> | null = null;
/** Đổi khi bảng dịch tải xong — computed/template đọc nó để vẽ lại. */
export const statViVersion = ref(0);

export function loadStatVi(): Promise<void> {
  if (!loading) {
    loading = Promise.all([import("./data/stat-vi.json"), import("./data/keywords-vi.json")])
      .then(([s, k]) => {
        entries = ((s.default ?? s) as { entries?: Record<string, string> }).entries ?? {};
        keywords = (k.default ?? k) as unknown as KeywordFile;
        statViVersion.value++;
      })
      .catch(() => {
        entries = {};
      });
  }
  return loading;
}

function marked(line: string): string | null {
  if (isEn()) return null;
  void statViVersion.value;
  if (!entries) {
    void loadStatVi();
    return null;
  }
  return lookupStat(entries, line);
}

/** Bản dịch dạng chữ thường (giữ số thật của dòng), null nếu chưa có/chưa tải. */
export function statVi(line: string): string | null {
  const m = marked(line);
  return m ? plainStat(m) : null;
}

/** Bản dịch tách đoạn, từ khoá có `key`. */
export function statViParts(line: string): StatPart[] | null {
  const m = marked(line);
  return m ? statParts(m) : null;
}

/** Thẻ giải thích của một từ khoá, null nếu chưa viết. */
export function keywordCard(key: string): (KeywordCard & { patch: string; checkedAt: string }) | null {
  void statViVersion.value;
  const c = keywords?.entries[key];
  return c ? { patch: keywords!.patch, checkedAt: keywords!.checkedAt, ...c } : null;
}
