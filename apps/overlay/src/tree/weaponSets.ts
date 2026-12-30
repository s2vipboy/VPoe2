// Weapon Set của node passive (thẻ <WeaponSet1..3> trong PoB; set 3 đến từ Manifold Master). Hàm thuần.
import type { TreeSpec } from "../api";

/** Màu theo set, cùng quy ước PoB2: 1 đỏ, 2 xanh lá, 3 xanh dương. Vị trí 0 không dùng (node chung). */
export const SET_COLORS = ["", "#ff5148", "#33ff77", "#40a0ff"];

/** Màu của node đã lấy: theo set, node dùng chung là vàng. */
export const setColor = (ws: number) => SET_COLORS[ws] || "#e6c35c";

/** id node → số set (1–3). Node không có trong map dùng chung cho mọi set. */
export function setByNode(spec: Pick<TreeSpec, "weaponSets"> | null): Map<string, number> {
  const m = new Map<string, number>();
  (spec?.weaponSets ?? []).forEach((ids, i) => { for (const id of ids) m.set(String(id), i + 1); });
  return m;
}

/** Hai đầu đã lấy có nối thật không, và cạnh thuộc set nào (0 = chung). Khác set thì không nối. */
export function edgeSet(a: number, b: number): { joined: boolean; ws: number } {
  return { joined: !a || !b || a === b, ws: a || b };
}

/** Một điểm Weapon Set cộng được một node ở mỗi set, nên chỉ set nhiều node nhất tính vào điểm (như PoB2). */
export function sharedPoints(perSet: number[]): number {
  return perSet.reduce((s, n) => s + n, 0) - Math.max(0, ...perSet);
}
