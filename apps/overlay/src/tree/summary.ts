// Tóm tắt cây passive: keystone, notable, notable ascendancy đã lấy. Hàm thuần để test chạy được bằng node.
import type { TreeSpec } from "../api";
import type { TNode, TreeJson } from "./treeData";

export interface Picked { id: string; name: string; icon: string | null; kind: "keystone" | "notable"; stats: string[] }
export interface TreeSummary { keystones: Picked[]; notables: Picked[]; ascendancy: Picked[] }

/** Vùng bắt đầu dùng chung hai class: GGG đổi vài node theo class. */
export function nodeFor(tree: TreeJson, id: string, classId: number | null): TNode | null {
  const n = tree.nodes[id];
  if (!n) return null;
  const op = classId == null ? undefined : tree.classes.find((c) => c.index === classId)?.op?.[id];
  const o = op == null ? undefined : tree.overrides?.[String(op)];
  return o ? { ...n, n: o.n, i: o.i ?? n.i, k: /^(normal|notable|keystone)$/.test(o.k) ? o.k : n.k, s: o.s } : n;
}

export function treeSummary(tree: TreeJson, spec: Pick<TreeSpec, "nodes" | "classId">): TreeSummary {
  const out: TreeSummary = { keystones: [], notables: [], ascendancy: [] };
  for (const id of new Set(spec.nodes.map(String))) {
    const n = nodeFor(tree, id, spec.classId);
    if (!n || (n.k !== "keystone" && n.k !== "notable")) continue;
    const p: Picked = { id, name: n.n, icon: n.i ?? null, kind: n.k, stats: (n.s ?? []).flatMap((s) => s.split("\n")) };
    (n.a ? out.ascendancy : n.k === "keystone" ? out.keystones : out.notables).push(p);
  }
  const byName = (a: Picked, b: Picked) => a.name.localeCompare(b.name, "en");
  out.keystones.sort(byName);
  out.notables.sort(byName);
  return out;
}
