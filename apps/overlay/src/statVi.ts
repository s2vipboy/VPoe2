// Tra bản dịch tiếng Việt của một dòng chỉ số (node cây, mod món đồ) từ src/data/stat-vi.json
// (dịch offline bằng scripts/translate-stats.mjs). Không có bản dịch → null, giao diện chỉ hiện tiếng Anh.
import { ref } from "vue";
import { isEn } from "./i18n";
import { vi } from "./terms";

let entries: Record<string, string> | null = null;
let loading: Promise<void> | null = null;
/** Đổi khi bảng dịch tải xong — computed/template đọc nó để vẽ lại. */
export const statViVersion = ref(0);

export function loadStatVi(): Promise<void> {
  if (!loading) {
    loading = import("./data/stat-vi.json")
      .then((m) => {
        const d = (m.default ?? m) as { entries?: Record<string, string> };
        entries = d.entries ?? {};
        statViVersion.value++;
      })
      .catch(() => {
        entries = {};
      });
  }
  return loading;
}

const NUM = /\d+(?:\.\d+)?/g;
const stripMarkup = (s: string) => s.trim().replace(/\[([^\]|]*\|)?([^\]]*)\]/g, "$2");

/** Dòng chỉ số để hiển thị: bỏ thẻ định dạng của GGG ("Grants Skill: <underline>{Scapegoat}" → "Grants Skill: Scapegoat"). */
export function cleanStat(line: string): string {
  return line.replace(/<[a-z]+>\{([^}]*)\}/g, "$1").replace(/[{}]/g, "");
}

/** Câu toàn tên riêng: bộ dịch máy bỏ qua (dịch tên kỹ năng/notable thành vô nghĩa), ghép bằng luật, giữ tên tiếng Anh. */
const withVi = (en: string) => {
  const v = vi(en);
  return v ? `${en} (${v})` : en;
};
const RULES: [RegExp, (m: RegExpMatchArray) => string][] = [
  [/^Grants Skill: Level (\d+) (.+)$/, (m) => `Cho kỹ năng ${m[2]} cấp ${m[1]}`],
  [/^Grants Skill: (.+)$/, (m) => `Cho kỹ năng ${m[1]}`],
  [/^Allocates (.+)$/, (m) => `Lấy điểm ${m[1]}`],
  [/^([+-]\d+) to Level of all (.+) Skills$/, (m) => `${m[1]} cấp cho mọi kỹ năng ${withVi(m[2])}`],
];

/** Bản dịch của dòng (giữ số thật của dòng), null nếu chưa có/ chưa tải. */
export function statVi(line: string): string | null {
  if (isEn()) return null;
  void statViVersion.value;
  if (!entries) {
    void loadStatVi();
    return null;
  }
  const clean = stripMarkup(cleanStat(line));
  for (const [re, f] of RULES) {
    const m = clean.match(re);
    if (m) return f(m);
  }
  // Chợ viết "#% to Fire Resistance", món đồ viết "+#% to Fire Resistance".
  const key = clean.replace(NUM, "#");
  const tr = entries[key] ?? entries["+" + key];
  if (!tr) return null;
  const nums = clean.match(NUM) ?? [];
  return tr.replace(/\{(\d+)\}/g, (_, i) => nums[Number(i)] ?? "#");
}
