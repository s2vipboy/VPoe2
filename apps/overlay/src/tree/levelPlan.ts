// Kế hoạch lấy node theo từng level (spec 24 F). Dữ liệu thật chỉ có các mốc (L16/L40/…) + cây build;
// thứ tự giữa hai mốc là ƯỚC TÍNH: BFS từ tập đã có (mỗi node thêm đều nối với node đã lấy), chia đều cho các level.
import type { LevelsFile } from "../api";
import type { TreeJson } from "./treeData";

export interface PlanStop { level: number; nodes: number[] }

export interface LevelPlan {
  /** level cuối (mốc cuối hoặc level build) */
  last: number;
  /** các level có mốc thật (để vẽ vạch) */
  stops: number[];
  /** Map level → id node thêm ở level đó (level 1 = ô bắt đầu class) */
  byLevel: Map<number, number[]>;
  /** toàn bộ node đã lấy tới `level` (gồm ô bắt đầu) */
  nodesAt(level: number): number[];
  /** node thêm trong khoảng (from, to] */
  addedBetween(from: number, to: number): number[];
  /** true = thứ tự thật từ levels.json (pob2), không phải ước tính */
  real: boolean;
  /** dps/ehp % khi thêm node (chỉ có khi `real`) */
  gain: Map<number, { dpsPct: number | null; ehpPct: number | null }>;
}

function adjacency(tree: TreeJson): Map<string, string[]> {
  const adj = new Map<string, string[]>();
  const link = (a: string, b: string) => {
    if (!adj.has(a)) adj.set(a, []);
    adj.get(a)!.push(b);
  };
  for (const [id, n] of Object.entries(tree.nodes)) for (const o of n.out) { link(id, o); link(o, id); }
  return adj;
}

/** Sắp `fresh` theo BFS bắt đầu từ `have`: node nào cũng nối với node đã có (hoặc node trước đó trong thứ tự). Node rời xếp cuối. */
function bfsOrder(adj: Map<string, string[]>, have: Set<number>, fresh: number[]): number[] {
  const pending = new Set(fresh);
  const seen = new Set<number>(have);
  const out: number[] = [];
  let queue: number[] = [...have];
  while (queue.length && pending.size) {
    const next: number[] = [];
    for (const u of queue) {
      for (const v of adj.get(String(u)) ?? []) {
        const vi = Number(v);
        if (seen.has(vi)) continue;
        seen.add(vi);
        if (pending.has(vi)) { pending.delete(vi); out.push(vi); next.push(vi); }
      }
    }
    queue = next;
  }
  for (const id of fresh) if (pending.has(id)) out.push(id); // không nối được (ngọc rời…)
  return out;
}

/** `stops` đã sắp theo level tăng dần, nodes tích lũy. `finalNodes`/`finalLevel`: cây build (thêm mốc cuối nếu level > mốc cuối). */
export function buildLevelPlan(
  tree: TreeJson, classId: number | null, stops: PlanStop[], finalNodes?: number[] | null, finalLevel = 100,
  lf?: LevelsFile | null,
): LevelPlan | null {
  const list = [...stops].sort((a, b) => a.level - b.level);
  const lastStop = list[list.length - 1];
  if (!lastStop) return null;
  if (finalNodes && finalLevel > lastStop.level && finalNodes.some((id) => !lastStop.nodes.includes(id))) {
    list.push({ level: finalLevel, nodes: finalNodes });
  }
  const byLevel = new Map<number, number[]>();
  const push = (lv: number, ids: number[]) => {
    if (!ids.length) return;
    byLevel.set(lv, [...(byLevel.get(lv) ?? []), ...ids]);
  };
  const starts = Object.entries(tree.nodes)
    .filter(([, n]) => n.k === "classStart" && classId !== null && n.cs?.includes(classId))
    .map(([id]) => Number(id));
  const have = new Set<number>(starts);
  push(1, starts);
  let prev = 1;
  const real = !!lf?.complete && lf.levels.length > 0;
  const gain = new Map<number, { dpsPct: number | null; ehpPct: number | null }>();
  if (real) {
    // Thứ tự thật do pob2 tính (spec 24 G)
    for (const e of lf!.levels) {
      push(e.level, e.add.map((a) => a.id));
      for (const a of e.add) gain.set(a.id, { dpsPct: a.dpsPct, ehpPct: a.ehpPct });
      prev = Math.max(prev, e.level);
    }
  } else {
    const adj = adjacency(tree);
    for (const st of list) {
      if (st.level <= prev) continue;
      const fresh = st.nodes.filter((id) => !have.has(id) && tree.nodes[String(id)]); // quà nhiệm vụ không có trong cây
      const normal: number[] = [];
      const asc: number[] = [];
      for (const id of fresh) (tree.nodes[String(id)]?.a ? asc : normal).push(id);
      const ordered = bfsOrder(adj, have, normal);
      const span = st.level - prev;
      const n = ordered.length;
      ordered.forEach((id, i) => push(prev + 1 + Math.floor((i * span) / n), [id]));
      push(st.level, asc); // ascendancy gán theo mốc
      for (const id of fresh) have.add(id);
      prev = st.level;
    }
  }
  const levels = [...byLevel.keys()].sort((a, b) => a - b);
  return {
    last: prev,
    stops: list.map((s) => s.level),
    byLevel,
    real,
    gain,
    nodesAt(level) {
      const out: number[] = [];
      for (const lv of levels) { if (lv > level) break; out.push(...byLevel.get(lv)!); }
      return out;
    },
    addedBetween(from, to) {
      const out: number[] = [];
      for (const lv of levels) { if (lv > to) break; if (lv > from) out.push(...byLevel.get(lv)!); }
      return out;
    },
  };
}

const clean = (s: string) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, "$2");

export interface NodeInfo { id: number; name: string; kind: string; stats: string[] }

/** Tên + chỉ số một node (qua override theo class, spec 24 A). */
export function nodeInfo(tree: TreeJson, classId: number | null, id: number): NodeInfo | null {
  const base = tree.nodes[String(id)];
  if (!base) return null;
  const op = classId !== null ? tree.classes.find((c) => c.index === classId)?.op ?? {} : {};
  const o = op[String(id)] != null ? tree.overrides?.[String(op[String(id)])] : undefined;
  return {
    id,
    name: clean(o ? o.n : base.n),
    kind: o ? o.k : base.k,
    stats: (o ? o.s : base.s) ?? [],
  };
}
