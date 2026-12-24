import data from "./data/gems.json";

export interface GemInfo {
  id: string;
  type: string;
  tags: string;
  str: number;
  dex: number;
  int: number;
  tier: number;
  support: boolean;
  persistent: boolean;
  family?: string;
  weapon?: string;
  /** Đường dẫn icon skill (repoe-fork, không đuôi), vd "Art/2DArt/SkillIcons/4k/SorceressIceNova". */
  icon?: string;
  /** Đường dẫn ảnh viên gem. */
  art?: string;
}

const gems = (data as { gems: Record<string, GemInfo> }).gems;
let lower: Map<string, GemInfo> | null = null;

export function gemInfo(name: string): GemInfo | null {
  const hit = gems[name];
  if (hit) return hit;
  if (!lower) {
    lower = new Map();
    for (const [k, v] of Object.entries(gems)) lower.set(k.toLowerCase(), v);
  }
  const key = name.trim().toLowerCase();
  // Plan hay viết tên support thiếu bậc ("Rapid Attacks") trong khi dữ liệu 1.0 là "Rapid Attacks I/II/III" → lấy bậc I.
  return lower.get(key) ?? lower.get(`${key} i`) ?? null;
}

export const GEM_STR = "#c8433b";
export const GEM_DEX = "#4caf50";
export const GEM_INT = "#4f7fd8";
export const GEM_NONE = "#c8c8c8";

/** Màu theo yêu cầu thuộc tính > 0, yêu cầu lớn xếp trước; không có yêu cầu thì trắng. */
export function gemColors(info: GemInfo): string[] {
  const c = [
    { v: info.str, c: GEM_STR },
    { v: info.dex, c: GEM_DEX },
    { v: info.int, c: GEM_INT },
  ]
    .filter((x) => x.v > 0)
    .sort((a, b) => b.v - a.v)
    .map((x) => x.c);
  return c.length ? c : [GEM_NONE];
}
