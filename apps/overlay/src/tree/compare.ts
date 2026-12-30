// Cây của build so với cây nhân vật đang cộng. Hàm thuần.
import type { TreeSpec } from "../api";
import type { TreeJson } from "./treeData";
import { edgeSet, setByNode } from "./weaponSets.ts";

/** keep: đã cộng đúng · add: build cần, chưa cộng · del: đang cộng, build không cần · set: đúng node, khác Weapon Set. */
export type Diff = "keep" | "add" | "del" | "set";
/** Đỏ, xanh lá, xanh dương, vàng là của Weapon Set (`setColor`), nên trạng thái dùng màu khác và luôn kèm hình dạng. */
export const DIFF_COLORS: Record<Diff, string> = { keep: "#c8a85c", add: "#ffffff", del: "#ff6ad5", set: "#f0bd6a" };

/** Những lần cộng (+) và hoàn (-) sau `since` (giây Unix). Log cũ hơn lúc nạp thì bỏ: người chơi huỷ một loạt hoàn điểm
 *  thì game không ghi gì, tin vào đó sẽ báo thiếu node đang có. */
export function changesSince(last: Record<string, string> | undefined, since: number): [string, boolean][] {
  return Object.entries(last ?? {}).filter(([, v]) => Date.parse(v.slice(1)) / 1000 > since).map(([id, v]) => [id, v[0] === "+"]);
}

/** `fresh`: node cộng sau lúc nạp; log không ghi Weapon Set nào nên không kết luận là khác set. */
export type MyTree = TreeSpec & { fresh?: Set<number> };

/** Cây nhân vật đã nạp, cập nhật theo điểm cộng và hoàn từ lúc nạp (id chữ như trong Client.txt). */
export function currentTree(tree: TreeJson, mine: TreeSpec, changes: [string, boolean][]): MyTree {
  if (!changes.length) return mine;
  const on = new Set(changes.filter((c) => c[1]).map((c) => c[0])), off = new Set(changes.filter((c) => !c[1]).map((c) => c[0]));
  const nodes = new Set(mine.nodes), fresh = new Set<number>();
  for (const [id, n] of Object.entries(tree.nodes)) {
    if (!n.id) continue;
    if (on.has(n.id)) { nodes.add(Number(id)); fresh.add(Number(id)); }
    else if (off.has(n.id)) nodes.delete(Number(id));
  }
  return { ...mine, nodes: [...nodes], fresh };
}

export interface Comparison {
  node(id: string): Diff | null;
  /** Đường nối: chỉ tính khi cả hai đầu cùng được cộng ở một cây. */
  edge(a: string, b: string): Exclude<Diff, "set"> | null;
  /** Weapon Set nhân vật đang cộng node này (0 = dùng chung). */
  mySet(id: string): number;
}

export function compareTrees(goal: TreeSpec, mine: MyTree): Comparison {
  const g = new Set(goal.nodes.map(String)), m = new Set(mine.nodes.map(String));
  const gs = setByNode(goal), ms = setByNode(mine);
  // Nguồn không ghi Weapon Set thì không kết luận là khác set.
  const sets = gs.size > 0 && ms.size > 0;
  const joined = (has: Set<string>, ws: Map<string, number>, a: string, b: string) =>
    has.has(a) && has.has(b) && edgeSet(ws.get(a) ?? 0, ws.get(b) ?? 0).joined;
  return {
    node(id) {
      if (g.has(id)) return !m.has(id) ? "add" : sets && !mine.fresh?.has(Number(id)) && (gs.get(id) ?? 0) !== (ms.get(id) ?? 0) ? "set" : "keep";
      return m.has(id) ? "del" : null;
    },
    edge(a, b) {
      const mineOn = joined(m, ms, a, b);
      return joined(g, gs, a, b) ? (mineOn ? "keep" : "add") : mineOn ? "del" : null;
    },
    mySet: (id) => ms.get(id) ?? 0,
  };
}
