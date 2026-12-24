// Xác suất craft để hiện lên giao diện. Số gốc của pob2, ở đây chỉ cộng/nhân và viết ra chữ. Test: test/chance.test.mjs.
import type { FreeFamily, FreeStep } from "./api";
import { dec, locale } from "./i18n.ts";

/** 0.0455 → "4,55%"; quá nhỏ thì "<0,01%". */
export function pct(p: number): string {
  if (p >= 1) return "100%";
  const v = p * 100;
  const s = v > 0 && v < 0.01 ? "<0.01" : v.toFixed(v < 10 ? 2 : 1).replace(/\.?0+$/, "");
  return `${dec(s)}%`;
}

/** Trung bình phải thử mấy lần mới trúng. */
export const tries = (p: number) => Math.max(1, Math.round(1 / p));

/** "4,55%, trung bình 22 lần"; chắc chắn thì "chắc chắn". */
export function hitText(p: number): string {
  if (p >= 0.9995) return "chắc chắn";
  if (p <= 0) return "không rõ xác suất";
  return `trúng ${pct(p)}, trung bình ${tries(p).toLocaleString(locale())} lần`;
}

/** Cơ hội một Exalted Orb ra họ mod này từ `tier` trở lên; null = pob2 không có số. */
export function familyChance(f: Pick<FreeFamily, "tiers">, tier = Infinity): number | null {
  const hit = f.tiers.filter((t) => t.tier <= tier && t.chance != null);
  return hit.length ? hit.reduce((s, t) => s + t.chance!, 0) : null;
}

/** Cơ hội trúng mọi bước ngay lần đầu; null khi có bước không rõ. */
export function cleanRun(steps: Pick<FreeStep, "hitProbability">[]): number | null {
  if (!steps.length || steps.some((s) => !(s.hitProbability > 0))) return null;
  return steps.reduce((p, s) => p * Math.min(1, s.hitProbability), 1);
}

/** Câu nói rõ số đáng tin tới đâu. Game chưa công bố tỉ lệ nên luôn là ước tính. */
export const weightsNote = (w: string | null | undefined) =>
  w === "verified_community" || w === "exact_deterministic"
    ? "Xác suất là ước tính theo tỉ lệ cộng đồng đo; GGG chưa công bố số chính thức."
    : "Base này chưa ai đo tỉ lệ ra mod nên xác suất kém tin cậy; GGG chưa công bố số chính thức.";
