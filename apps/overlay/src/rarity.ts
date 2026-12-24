// Màu tên món như trong game (biến --r-* ở styles.css). Một chỗ duy nhất đổi rarity/loại món ra màu.
import { reactive } from "vue";
import { api } from "./api";

/** "Rare", "Skill Gem", "Support gem", "Currency"… → biến màu; không biết thì `null` (giữ màu chữ thường). */
export function rarityColor(rarity: string | null | undefined): string | null {
  const x = (rarity ?? "").toLowerCase();
  for (const k of ["unique", "rare", "magic", "currency", "gem", "quest", "normal"]) if (x.includes(k)) return `var(--r-${k})`;
  return /omen|essence|rune/.test(x) ? "var(--r-currency)" : null;
}

const kinds = reactive<Record<string, string | null>>({});
let queue: string[] = [];
/** Món chỉ biết tên (câu whisper, đồ boss rơi): hỏi backend theo danh mục chợ, gộp các tên hỏi cùng lúc. */
export function nameColor(name: string | null | undefined): string | undefined {
  if (!name) return undefined;
  if (!(name in kinds)) {
    if (!queue.length) {
      queueMicrotask(() => {
        const names = queue;
        queue = [];
        api.itemKinds(names).then((r) => names.forEach((n, i) => (kinds[n] = r[i] ?? null))).catch(() => {});
      });
    }
    if (!queue.includes(name)) queue.push(name);
    return undefined;
  }
  return rarityColor(kinds[name]) ?? undefined;
}
