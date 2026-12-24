// Các dòng hiện ở chế độ "Dịch món" (spec 34 §8). Không phụ thuộc Vue để test chạy được bằng node.
import type { ParsedItem } from "./api";

export interface ItemLine {
  text: string;
  /** Loại dòng: "Implicit", "Prefix T3"… */
  tag: string;
}

const KIND: Record<string, string> = {
  implicit: "Implicit", rune: "Rune", enchant: "Enchant", prefix: "Prefix", suffix: "Suffix",
  crafted: "Crafted", desecrated: "Desecrated", fractured: "Fractured",
};

/** Mod theo thứ tự trong game. Món có Stack Size: bộ đọc bỏ phần mô tả nên lấy từ chính text đã copy. */
export function itemLines(text: string, item: ParsedItem): ItemLine[] {
  if (!item.stackSize) {
    return (item.mods ?? []).flatMap((m) => {
      const tag = [KIND[m.kind], m.tier && `T${m.tier}`].filter(Boolean).join(" ");
      return m.text.map((t) => ({ text: t, tag }));
    });
  }
  return text.split(/\r?\n-{4,}\r?\n/).slice(1).flatMap((s) => s.split(/\r?\n/)).map((l) => l.trim())
    .filter((l) => l && !/^(Stack Size|Item Level|Requires|Level):/.test(l)).map((l) => ({ text: l, tag: "" }));
}

/** "Martial Weapons: Adds 5 to 9 Fire Damage" → loại đồ và chỉ số; dòng khác → null. */
export function splitSlot(line: string): [string, string] | null {
  const m = line.match(/^([A-Z][A-Za-z ,']*): (.+)$/);
  return m && [m[1], m[2]];
}
