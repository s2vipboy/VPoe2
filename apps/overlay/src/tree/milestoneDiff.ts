// Diff node giữa hai mốc build (builds/<build>/milestones): điểm passive/ascendancy + notable/keystone mới.
// Dùng chung cho LevelMilestone.vue (cửa sổ Hướng dẫn) và mục "Passive theo level" ở tab Build.
import type { Milestone } from "../api";
import type { TreeJson } from "./treeData";

export interface MilestoneChip { name: string; key: boolean }
export interface PassiveDiff { count: number; asc: number; notables: MilestoneChip[]; added: number[] }

const clean = (s: string) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, "$2");

/** Node mới của `cur` so với `prev` (null = so với rỗng); tên/loại qua override theo class (spec 24 A). */
export function diffPassives(tree: TreeJson | null, prev: Milestone | null, cur: Milestone): PassiveDiff {
  const have = new Set(prev?.nodes ?? []);
  const op = tree?.classes.find((c) => c.index === cur.classId)?.op ?? {};
  const added = cur.nodes.filter((id) => !have.has(id));
  const notables: MilestoneChip[] = [];
  let count = 0, asc = 0;
  for (const id of added) {
    const base = tree?.nodes[String(id)];
    if (!base) continue;
    // điểm = node thường/notable/keystone; bỏ ô bắt đầu, tách điểm ascendancy
    if (!base.f && base.k !== "classStart" && base.k !== "ascStart") { if (base.a) asc++; else count++; }
    const o = op[String(id)] != null ? tree?.overrides?.[String(op[String(id)])] : undefined;
    const k = o ? o.k : base.k;
    if (k !== "notable" && k !== "keystone") continue;
    notables.push({ name: clean(o ? o.n : base.n), key: k === "keystone" });
  }
  return { count, asc, notables, added };
}

/** Mốc cuối có level ≤ charLevel (null nếu chưa biết level hoặc chưa tới mốc nào). */
export function milestoneAtOrBelow(miles: Milestone[], charLevel: number | null | undefined): Milestone | null {
  if (charLevel == null) return null;
  const ok = miles.filter((m) => m.level <= charLevel);
  return ok.length ? ok[ok.length - 1] : null;
}
