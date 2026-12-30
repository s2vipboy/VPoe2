// Tiến độ cộng node: so kế hoạch của build với node thấy trong log (spec 28 §3, §5). Hàm thuần.
import type { LevelPlan } from "./levelPlan";
import type { TreeJson } from "./treeData";

export interface PassiveProgress {
  /** true: log thấy đủ node để tin; false: tính theo level */
  fromLog: boolean;
  /** id node đã cộng (theo log, hoặc theo kế hoạch ở level hiện tại) */
  done: Set<number>;
  /** node kế theo thứ tự kế hoạch */
  next: { level: number; id: number }[];
  /** đã cộng thật nhưng kế hoạch không có (chỉ khi fromLog) */
  extra: number[];
}

/** Log phải thấy ít nhất chừng này phần số node kế hoạch ở level hiện tại thì mới tin. */
export const LOG_TRUST = 0.8;

/** id chuỗi trong log → id số trong cây. */
export function nodesByLogId(tree: TreeJson): Map<string, number> {
  const m = new Map<string, number>();
  for (const [id, n] of Object.entries(tree.nodes)) if (n.id) m.set(n.id, Number(id));
  return m;
}

export function passiveProgress(
  tree: TreeJson, plan: LevelPlan, level: number, allocated: string[] | undefined, count = 5,
): PassiveProgress {
  /** không phải node để cộng: ô bắt đầu, quà nhiệm vụ (không có trong cây) */
  const start = (id: number) => { const k = tree.nodes[String(id)]?.k; return !k || k === "classStart" || k === "ascStart"; };
  const ids = nodesByLogId(tree);
  const real = new Set((allocated ?? []).map((a) => ids.get(a)).filter((x): x is number => x !== undefined));
  const byLevel = plan.nodesAt(level).filter((id) => !start(id));
  const fromLog = real.size > 0 && real.size >= byLevel.length * LOG_TRUST;
  const done = fromLog ? real : new Set(byLevel);
  const all: { level: number; id: number }[] = [];
  for (const [lv, list] of [...plan.byLevel].sort((a, b) => a[0] - b[0])) {
    for (const id of list) if (!start(id)) all.push({ level: lv, id });
  }
  const planned = new Set(all.map((n) => n.id));
  return {
    fromLog,
    done,
    next: all.filter((n) => !done.has(n.id)).slice(0, count),
    extra: fromLog ? [...real].filter((id) => !planned.has(id) && !start(id)) : [],
  };
}

/** Đường ngắn nhất từ tập đã cộng (hoặc các ô bắt đầu) tới `target`: các node còn phải cộng, gồm cả đích. null = không nối được. */
export function pathTo(tree: TreeJson, allocated: Iterable<string>, target: string): string[] | null {
  const adj = new Map<string, string[]>();
  const link = (a: string, b: string) => { const l = adj.get(a); if (l) l.push(b); else adj.set(a, [b]); };
  for (const [id, n] of Object.entries(tree.nodes)) for (const o of n.out) { link(id, o); link(o, id); }
  const from = new Set(allocated);
  if (from.has(target)) return [];
  for (const [id, n] of Object.entries(tree.nodes)) if (n.k === "ascStart" || n.k === "classStart") from.add(id);
  const prev = new Map<string, string | null>([...from].map((id) => [id, null]));
  let queue = [...from];
  while (queue.length) {
    const next: string[] = [];
    for (const u of queue) {
      for (const v of adj.get(u) ?? []) {
        if (prev.has(v)) continue;
        prev.set(v, u);
        if (v === target) {
          const path: string[] = [];
          for (let x: string | null = v; x !== null && !from.has(x); x = prev.get(x) ?? null) path.unshift(x);
          return path;
        }
        next.push(v);
      }
    }
    queue = next;
  }
  return null;
}
