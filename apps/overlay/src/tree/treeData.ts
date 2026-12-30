// Dữ liệu + hình học cây passive PoE2 (public/tree/*). Phần hình học là hàm thuần, không đụng DOM.
import type { TreeSpec } from "../api";
import { vi, type TermPair } from "../terms";
import { drawGlyphs } from "./atlasGlyphs";
import type { Comparison, Diff } from "./compare";
import { dropQuestNodes } from "./questNodes";
import { edgeSet, setByNode } from "./weaponSets";

export interface TNode {
  /** id chuỗi của GGG, trùng với id trong Client.txt */
  id?: string;
  n: string;
  i?: string;
  x: number;
  y: number;
  g?: number;
  o?: number;
  k: string;
  out: string[];
  s?: string[];
  a?: string;
  h?: 1;
  attr?: 1;
  /** 1 = không tốn điểm (Weapon Mastery miễn phí, lựa chọn con của một node) */
  f?: 1;
  c?: [string | number, number, number, number][];
  cs?: number[];
  /** cây atlas: phần (core, breach…) và lựa chọn của node */
  sec?: string;
  v?: { id: string; n?: string; s: string[] }[];
  /** nguồn chưa ghi đủ lựa chọn */
  vShort?: 1;
}
export interface TreeJson {
  source?: string;
  fetchedAt?: string;
  bounds: [number, number, number, number];
  classes: { index: number; name: string; ascendancies: { id: string; name: string }[]; op?: Record<string, number> }[];
  /** node thay thế theo class (skillOverrides của GGG): tên, icon, loại, chỉ số. */
  overrides?: Record<string, { n: string; i?: string; k: string; s?: string[] }>;
  groups: Record<string, [number, number]>;
  nodes: Record<string, TNode>;
}
export interface Rect { x: number; y: number; w: number; h: number }
export interface Atlas { img: HTMLImageElement | HTMLCanvasElement; frames: Record<string, Rect> }
export interface TreeAssets {
  tree: TreeJson;
  skills: Atlas;
  skillsDisabled: Atlas;
  frame: Atlas;
  groupBg: Atlas;
}

// ---------- tải dữ liệu ----------
function loadImage(url: string): Promise<HTMLImageElement> {
  // Không dùng decode(): cửa sổ đang ẩn thì WebView2 có thể không bao giờ giải mã xong.
  return new Promise((ok, fail) => {
    const img = new Image();
    img.onload = () => ok(img);
    img.onerror = () => fail(new Error(`${url}: không tải được ảnh`));
    img.src = url;
  });
}

async function loadAtlas(name: string): Promise<Atlas> {
  const [meta, img] = await Promise.all([
    fetch(`/tree/${name}.json`).then((r) => {
      if (!r.ok) throw new Error(`${name}.json: HTTP ${r.status}`);
      return r.json() as Promise<{ frames: Record<string, { frame: Rect }> }>;
    }),
    loadImage(`/tree/${name}.webp`),
  ]);
  const frames: Record<string, Rect> = {};
  for (const [k, v] of Object.entries(meta.frames)) frames[k] = v.frame;
  return { img, frames };
}

let skillsPromise: Promise<Atlas> | null = null;
/** Riêng tờ icon của node đã lấy, cho các danh sách ngoài cây. */
export function loadSkillIcons(): Promise<Atlas> {
  if (!skillsPromise) {
    skillsPromise = loadAtlas("skills");
    skillsPromise.catch(() => { skillsPromise = null; });
  }
  return skillsPromise;
}

let assetsPromise: Promise<TreeAssets> | null = null;

let treePromise: Promise<TreeJson> | null = null;

/** Chỉ dữ liệu node, không tải ảnh: đủ cho bảng chữ. */
export function loadTreeJson(): Promise<TreeJson> {
  if (!treePromise) {
    treePromise = (async () => {
      const r = await fetch("/tree/tree.json");
      if (!r.ok) throw new Error(`tree.json: HTTP ${r.status}`);
      const tree = dropQuestNodes((await r.json()) as TreeJson);
      // Tên còn markup kiểu "[SinisterJewelSockets|Sinister] [Jewel] Socket" → "Sinister Jewel Socket".
      for (const n of Object.values(tree.nodes)) {
        if (n.n.includes("[")) n.n = n.n.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, "$2");
      }
      return tree;
    })();
    treePromise.catch(() => { treePromise = null; });
  }
  return treePromise;
}

export function loadTreeAssets(): Promise<TreeAssets> {
  if (!assetsPromise) {
    assetsPromise = (async () => {
      const [tree, skills, skillsDisabled, frame, groupBg] = await Promise.all([
        loadTreeJson(),
        loadSkillIcons(),
        loadAtlas("skills-disabled"),
        loadAtlas("frame"),
        loadAtlas("group-background"),
      ]);
      return { tree, skills, skillsDisabled, frame, groupBg };
    })();
    assetsPromise.catch(() => { assetsPromise = null; });
  }
  return assetsPromise;
}

interface AtlasChoices { choices: Record<string, { short?: 1; v: NonNullable<TNode["v"]> }> }
let atlasJson: Promise<TreeJson> | null = null;

/** Cây Atlas kèm lựa chọn của node "chọn một" (scripts/fetch-atlas.mjs). Thiếu choices.json thì vẫn có cây. */
export function loadAtlasTreeJson(): Promise<TreeJson> {
  if (!atlasJson) {
    atlasJson = (async () => {
      const get = async <T>(name: string) => {
        const r = await fetch(`/atlas-tree/${name}.json`);
        if (!r.ok) throw new Error(`${name}.json: HTTP ${r.status}`);
        return r.json() as Promise<T>;
      };
      const [tree, more] = await Promise.all([get<TreeJson>("atlas"), get<AtlasChoices>("choices").catch(() => null)]);
      for (const n of Object.values(tree.nodes)) {
        const c = n.id ? more?.choices[n.id] : undefined;
        if (c) { n.v = c.v; n.vShort = c.short; }
      }
      return tree;
    })();
    atlasJson.catch(() => { atlasJson = null; });
  }
  return atlasJson;
}

let atlasPromise: Promise<TreeAssets> | null = null;
/** Cây Atlas: khung dùng chung /tree/frame.*, không vòng class. */
export function loadAtlasTreeAssets(): Promise<TreeAssets> {
  if (!atlasPromise) {
    atlasPromise = (async () => {
      const [tree, frame] = await Promise.all([loadAtlasTreeJson(), loadAtlas("frame")]);
      const { img, at } = drawGlyphs([...new Set(Object.values(tree.nodes).flatMap((n) => (n.i ? [n.i] : [])))], 96);
      const skills: Atlas = { img, frames: {} };
      // Không có bản icon tắt riêng: dùng cho cả đã lấy và chưa lấy.
      for (const [i, r] of at) for (const s of ["Active", "Inactive"]) skills.frames[`normal${s}:${i}`] = r;
      return { tree, skills, skillsDisabled: skills, frame, groupBg: { img, frames: {} } };
    })();
    atlasPromise.catch(() => { atlasPromise = null; });
  }
  return atlasPromise;
}

const bgCache = new Map<string, Promise<Atlas | null>>();

/** Ảnh nền class (null nếu không có). Khoá khung: `class<Name>:Class<n>`, n = 0 class gốc, 1–3 ascendancy. */
export function loadClassBackground(className: string): Promise<Atlas | null> {
  let p = bgCache.get(className);
  if (!p) {
    p = loadAtlas(`background-${className.toLowerCase()}`).catch(() => null);
    bgCache.set(className, p);
  }
  return p;
}

export function classBgFrame(className: string, atlas: Atlas, ascId?: string | null): Rect | null {
  // ascendancyId dạng "Duelist2" → ô Class2 (ảnh Knight); không có → ảnh class gốc.
  const n = ascId?.match(/(\d+)$/)?.[1];
  return (n ? atlas.frames[`class${className}:Class${n}`] : undefined) ?? atlas.frames[`class${className}:Class0`] ?? null;
}

/** Chân dung class hoặc ascendancy, thu về `size` px. Không giữ tờ ảnh gốc 3000 px trong bộ nhớ. */
export async function classPortrait(className: string, ascId: string | null, size: number): Promise<ImageBitmap | null> {
  const base = `/tree/background-${className.toLowerCase()}`;
  const n = ascId?.match(/(\d+)$/)?.[1] ?? "0";
  try {
    const meta = (await (await fetch(`${base}.json`)).json()) as { frames: Record<string, { frame: Rect }> };
    const r = meta.frames[`class${className}:Class${n}`]?.frame ?? meta.frames[`class${className}:Class0`]?.frame;
    if (!r) return null;
    return await createImageBitmap(await (await fetch(`${base}.webp`)).blob(), r.x, r.y, r.w, r.h, { resizeWidth: size, resizeHeight: size, resizeQuality: "high" });
  } catch {
    return null;
  }
}

// ---------- hình học ----------
export interface VNode {
  id: string;
  n: TNode;
  x: number;
  y: number;
  /** đường kính thế giới */
  d: number;
  alloc: boolean;
  /** vẽ sáng: node đang có. Khi so với nhân vật thì theo nhân vật, không thì theo cây đang xem. */
  lit: boolean;
  /** khác biệt với cây nhân vật, null = không so hoặc không cây nào lấy */
  diff: Diff | null;
  /** Weapon Set của node đã lấy: 1–3, 0 = dùng chung */
  ws: number;
  /** cache tra icon: undefined = chưa tra, null = không có */
  icon?: { atlas: "skills" | "skillsDisabled"; rect: Rect } | null;
}
export interface VEdge {
  type: "line" | "arc";
  x1: number; y1: number; x2: number; y2: number;
  cx: number; cy: number; r: number; a1: number; delta: number;
  /** 0 = không đầu nào đã lấy, 1 = một đầu, 2 = cả hai */
  lvl: 0 | 1 | 2;
  /** Weapon Set của cạnh đã lấy (lvl 2): 1–3, 0 = dùng chung */
  ws: number;
  diff: Diff | null;
  x0: number; y0: number; xm: number; ym: number; // bbox
}
export interface Scene {
  nodes: VNode[];
  edges: VEdge[];
  R: number;
  sc: number;
  className: string | null;
  ascId: string | null;
  lines: number;
  arcs: number;
}

const BASE_D: Record<string, number> = {
  // = cỡ khung trong atlas (px) / meta.scale 0.5 → đơn vị thế giới (PSSkillFrame 51 px → 102).
  normal: 102, notable: 152, keystone: 218, jewel: 152, classStart: 150, ascStart: 90,
};

/** Loại node: tiếng Anh như trong game + tiếng Việt (dùng <Term :en :vi>). */
export function kindTerm(n: TNode): TermPair {
  const en =
    n.k === "notable" ? "Notable"
    : n.k === "keystone" ? "Keystone"
    : n.k === "jewel" ? "Jewel Socket"
    : n.k === "classStart" ? "Class Start"
    : n.k === "ascStart" ? "Ascendancy Start"
    : "Small Passive";
  const v = vi(en);
  if (n.a && n.k !== "ascStart") return { en: `${en} · Ascendancy`, vi: v ? `${v} · ${vi("Ascendancy")}` : null };
  return { en, vi: v };
}

function normAngle(d: number): number {
  while (d > Math.PI) d -= 2 * Math.PI;
  while (d <= -Math.PI) d += 2 * Math.PI;
  return d;
}

/** `cmp`: so cây đang xem với cây nhân vật; thiếu thì vẽ riêng cây đang xem. */
export function buildScene(tree: TreeJson, spec: TreeSpec | null, cmp: Comparison | null = null): Scene {
  const alloc = new Set((spec?.nodes ?? []).map(String));
  const sets = setByNode(spec);
  const asc = spec?.ascendancyId ?? null;
  const classId = spec?.classId ?? null;
  // Node lẻ không nối cạnh nào (ô ngọc Sinister, notable của unique jewel…) chỉ hiện khi đã lấy.
  const linked = new Set<string>();
  for (const [id, n] of Object.entries(tree.nodes)) {
    if (n.out.length) { linked.add(id); for (const o of n.out) linked.add(o); }
  }
  const vis = (n: TNode, id: string) =>
    !n.h && n.k !== "mastery" && (!n.a || (asc !== null && n.a === asc)) && (linked.has(id) || alloc.has(id) || !!cmp?.node(id));

  // cụm ascendancy
  const cluster: [string, TNode][] = [];
  const visible = new Map<string, TNode>();
  // Vùng bắt đầu dùng chung 2 class: GGG đổi một số node theo class (overridePairs → skillOverrides).
  const op = classId !== null ? tree.classes.find((c) => c.index === classId)?.op ?? {} : {};
  for (const [id, n0] of Object.entries(tree.nodes)) {
    if (!vis(n0, id)) continue;
    const o = op[id] != null ? tree.overrides?.[String(op[id])] : undefined;
    const n: TNode = o ? { ...n0, n: o.n, i: o.i ?? n0.i, k: o.k === "normal" || o.k === "notable" || o.k === "keystone" ? o.k : n0.k, s: o.s } : n0;
    visible.set(id, n);
    if (asc !== null && n.a === asc) cluster.push([id, n]);
  }
  let R = 1470;
  if (classId !== null) {
    for (const n of visible.values()) {
      if (n.k === "classStart" && n.cs?.includes(classId)) { R = Math.hypot(n.x, n.y) || R; break; }
    }
  }
  let cx0 = 0, cy0 = 0, sc = 1;
  if (cluster.length) {
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    for (const [, n] of cluster) {
      x0 = Math.min(x0, n.x); y0 = Math.min(y0, n.y); x1 = Math.max(x1, n.x); y1 = Math.max(y1, n.y);
    }
    cx0 = (x0 + x1) / 2; cy0 = (y0 + y1) / 2;
    let maxr = 0;
    for (const [, n] of cluster) maxr = Math.max(maxr, Math.hypot(n.x - cx0, n.y - cy0));
    sc = Math.min(0.75, maxr > 0 ? (0.62 * R) / maxr : 0.45);
  }
  const tfx = (n: TNode, x: number) => (n.a ? (x - cx0) * sc : x);
  const tfy = (n: TNode, y: number) => (n.a ? (y - cy0) * sc : y);

  const nodes: VNode[] = [];
  const pos = new Map<string, [number, number]>();
  for (const [id, n] of visible) {
    const x = tfx(n, n.x), y = tfy(n, n.y);
    pos.set(id, [x, y]);
    const d = (BASE_D[n.k] ?? 102) * (n.a ? 0.9 : 1);
    const isAlloc = alloc.has(id) || (n.k === "classStart" && classId !== null && !!n.cs?.includes(classId));
    const diff = n.k === "classStart" || n.k === "ascStart" ? null : cmp?.node(id) ?? null;
    nodes.push({ id, n, x, y, d, alloc: isAlloc, lit: diff ? diff !== "add" : isAlloc, diff, ws: isAlloc ? sets.get(id) ?? 0 : 0 });
  }
  nodes.sort((a, b) => (a.n.k === "classStart" ? 0 : 1) - (b.n.k === "classStart" ? 0 : 1));
  const allocOf = (id: string) => alloc.has(id);

  const edges: VEdge[] = [];
  const seen = new Set<string>();
  let lines = 0, arcs = 0;
  for (const [uid, u] of visible) {
    for (const vid of u.out) {
      const v = visible.get(vid);
      if (!v) continue;
      if ((u.a || v.a) && u.a !== v.a) continue;
      const key = uid < vid ? `${uid}|${vid}` : `${vid}|${uid}`;
      if (seen.has(key)) continue;
      seen.add(key);
      const [ux, uy] = pos.get(uid)!;
      const [vx, vy] = pos.get(vid)!;
      let center: [number, number] | null = null;
      let owner: [number, number] = [ux, uy];
      const cu = u.c?.find((c) => String(c[0]) === vid);
      const cv = v.c?.find((c) => String(c[0]) === uid);
      if (cu) center = [tfx(u, cu[2]), tfy(u, cu[3])];
      else if (cv) { center = [tfx(v, cv[2]), tfy(v, cv[3])]; owner = [vx, vy]; }
      else if (u.g !== undefined && u.g === v.g && u.o === v.o && (u.o ?? 0) > 0) {
        const gp = tree.groups[String(u.g)];
        if (gp) center = [tfx(u, gp[0]), tfy(u, gp[1])];
      }
      const es = edgeSet(sets.get(uid) ?? 0, sets.get(vid) ?? 0);
      const both = allocOf(uid) && allocOf(vid);
      const lvl = both ? (es.joined ? 2 : 1) : allocOf(uid) || allocOf(vid) ? 1 : 0;
      const e: VEdge = {
        type: "line", x1: ux, y1: uy, x2: vx, y2: vy, cx: 0, cy: 0, r: 0, a1: 0, delta: 0, lvl, ws: lvl === 2 ? es.ws : 0, diff: cmp?.edge(uid, vid) ?? null,
        x0: Math.min(ux, vx), y0: Math.min(uy, vy), xm: Math.max(ux, vx), ym: Math.max(uy, vy),
      };
      if (center) {
        const [cx, cy] = center;
        const r = Math.hypot(owner[0] - cx, owner[1] - cy);
        if (r > 0.5) {
          const a1 = Math.atan2(uy - cy, ux - cx);
          const a2 = Math.atan2(vy - cy, vx - cx);
          const delta = normAngle(a2 - a1);
          const bulge = r * (1 - Math.cos(Math.abs(delta) / 2));
          e.type = "arc"; e.cx = cx; e.cy = cy; e.r = r; e.a1 = a1; e.delta = delta;
          e.x0 -= bulge; e.y0 -= bulge; e.xm += bulge; e.ym += bulge;
          arcs++;
        } else lines++;
      } else lines++;
      edges.push(e);
    }
  }

  const className = classId !== null ? tree.classes.find((c) => c.index === classId)?.name ?? null : null;
  return { nodes, edges, R, sc, className, ascId: asc, lines, arcs };
}

// ---------- tra icon / khung ----------
const ICON_PREFIX: Record<string, string[]> = {
  normal: ["normal", "notable", "keystone"],
  notable: ["notable", "normal", "keystone"],
  keystone: ["keystone", "notable", "normal"],
};

export function iconFor(vn: VNode, a: TreeAssets): NonNullable<VNode["icon"]> | null {
  if (vn.icon !== undefined) return vn.icon;
  let res: VNode["icon"] = null;
  const i = vn.n.i;
  if (i) {
    const atlasName = vn.lit ? "skills" : "skillsDisabled";
    const atlas = vn.lit ? a.skills : a.skillsDisabled;
    const suffix = vn.lit ? "Active" : "Inactive";
    for (const p of ICON_PREFIX[vn.n.k] ?? ICON_PREFIX.normal) {
      const r = atlas.frames[`${p}${suffix}:${i}`];
      if (r) { res = { atlas: atlasName, rect: r }; break; }
    }
  }
  vn.icon = res;
  return res;
}

export function frameKey(vn: VNode): string | null {
  const st = vn.lit ? "Allocated" : "Unallocated";
  const n = vn.n;
  switch (n.k) {
    case "normal": return n.a ? `frame:AscendancyFrameNormal${st}` : vn.lit ? "frame:PSSkillFrameActive" : "frame:PSSkillFrame";
    case "notable": return n.a ? `frame:AscendancyFrameNotable${st}` : `frame:NotableFrame${st}`;
    case "keystone": return `frame:KeystoneFrame${st}`;
    case "jewel": return `frame:JewelFrame${st}`;
    case "ascStart": return "frame:AscendancyStartNode";
    default: return null;
  }
}
