<script setup lang="ts">
import { cleanStat, keywordCard, loadStatVi, statViParts } from "../statVi";
import { computed, nextTick, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { api, type PowerNode, type TreeSpec } from "../api";
import { pageZoom } from "../fitHeight";
import { isEn } from "../i18n";
import KeywordText from "./ui/KeywordText.vue";
import Term from "./ui/Term.vue";
import ChipRows, { type Chip } from "./ui/ChipRows.vue";
import {
  buildScene, classBgFrame, frameKey, iconFor, kindTerm, loadAtlasTreeAssets, loadClassBackground, loadTreeAssets,
  type Atlas, type Scene, type TreeAssets, type VNode,
} from "../tree/treeData";
import { SET_COLORS, setByNode, sharedPoints } from "../tree/weaponSets";

/** highlight: id node cần tô sáng (node mới của mốc level); noPower: tắt tô màu power (chế độ mốc);
 *  allocated: id node đã cộng thật theo Client.txt (vòng trắng); kind="atlas": cây Atlas. */
const props = defineProps<{
  specs: TreeSpec[]; highlight?: (number | string)[]; noPower?: boolean;
  allocated?: string[]; kind?: "passive" | "atlas";
}>();
const atlasMode = props.kind === "atlas";

const MIN_SCALE = 0.02;
const MAX_SCALE = 1.5;

const specIdx = ref(0);
const spec = computed<TreeSpec | null>(() => props.specs[specIdx.value] ?? null);
const assets = shallowRef<TreeAssets | null>(null);
const scene = shallowRef<Scene | null>(null);
const loadErr = ref<string | null>(null);
const loading = ref(true);

const stage = ref<HTMLDivElement | null>(null);
const canvas = ref<HTMLCanvasElement | null>(null);
const wRef = ref(0);
const hRef = ref(0);
const query = ref("");
/** `pin`: đã bấm vào node, thẻ đứng yên để bấm được từ khoá. */
const hover = ref<{ vn: VNode; sx: number; sy: number; pin?: boolean } | null>(null);
const dragging = ref(false);

const view = { tx: 0, ty: 0, scale: 0.1 };
let dpr = 1;
let needFit = true;
let dirty = true;
let raf = 0;
let bgAtlas: Atlas | null = null;
let flash: { id: string; until: number } | null = null;
let ro: ResizeObserver | null = null;
let powerSeq = 0;
let buildSeq = 0;

// ---------- power (PoB2 Power Report) ----------
type PowerMode = "off" | "dps" | "ehp";
const savedMode = localStorage.getItem("tree.power");
const powerMode = ref<PowerMode>(savedMode === "dps" || savedMode === "ehp" ? savedMode : "off");
const powerMap = shallowRef<Map<string, PowerNode>>(new Map());
const powerBusy = ref(false);
const powerErr = ref<string | null>(null);

function markDirty() {
  dirty = true;
  if (!raf) raf = requestAnimationFrame(draw);
}

// ---------- dữ liệu dẫn xuất ----------
const counts = computed(() => {
  const t = assets.value?.tree;
  let pts = 0, asc = 0;
  const sets = [0, 0, 0];
  const setOf = setByNode(spec.value);
  if (t && spec.value) {
    for (const id of spec.value.nodes) {
      const n = t.nodes[String(id)];
      if (!n) continue;
      const ws = setOf.get(String(id));
      if (ws) sets[ws - 1]++;
      if (n.a) { if (n.k !== "ascStart" && !n.f) asc++; }
      else if (n.k !== "classStart" && n.k !== "ascStart") pts++;
    }
  }
  return { pts: pts - sharedPoints(sets), asc, sets };
});

const chips = computed(() => {
  const list = (scene.value?.nodes ?? []).filter((v) => v.alloc && (v.n.k === "notable" || v.n.k === "keystone"));
  list.sort((a, b) => (a.n.k === b.n.k ? a.n.n.localeCompare(b.n.n) : a.n.k === "keystone" ? -1 : 1));
  return list;
});

const chipItems = computed<Chip[]>(() => chips.value.map((c) => ({ id: String(c.id), name: c.n.n, keystone: c.n.k === "keystone", color: c.ws ? SET_COLORS[c.ws] : undefined, title: (c.n.s ?? []).join("\n") || undefined })));
const topItems = computed<Chip[]>(() => powerTop.value.map((x) => {
  const far = powerMap.value.get(x.v.id)?.pathDist;
  return { id: String(x.v.id), name: x.v.n.n, keystone: x.v.n.k === "keystone", note: `+${x.pct.toFixed(1)}%${far != null ? `, cách ${far} điểm` : ""}` };
}));
function pickChip(id: string, keyboard: boolean) {
  const v = scene.value?.nodes.find((x) => String(x.id) === id);
  if (v) focusNode(v, keyboard);
}

const matches = computed<VNode[]>(() => {
  const q = query.value.trim().toLowerCase();
  if (q.length < 2) return [];
  return (scene.value?.nodes ?? []).filter((v) => {
    if (v.n.k === "classStart") return false;
    const text = [v.n.n, ...(v.n.s ?? []), ...(v.n.v ?? []).flatMap((c) => c.s)].join("\n").toLowerCase();
    return text.includes(q);
  });
});
watch(matches, markDirty);

/** PoB2 tính power trên cây đang dùng của build; nếu cây đang xem khác (vd cây leveling) thì không tô màu.
 *  So trạng thái "đã lấy" của các node có power với cây đang xem: lệch > 3 node → coi là khác cây. */
const powerSpecMismatch = computed(() => {
  if (powerMode.value === "off" || !powerMap.value.size) return false;
  let diff = 0;
  for (const v of scene.value?.nodes ?? []) {
    const p = powerMap.value.get(v.id);
    if (p && p.allocated !== v.alloc && ++diff > 3) return true;
  }
  return false;
});

/** Node có power gắn VNode (chỉ ~500 phần tử, vẽ không phải lặp cả 4400 node). */
const powerList = computed(() => {
  const out: { v: VNode; pct: number }[] = [];
  if (atlasMode || props.noPower || powerMode.value === "off" || !powerMap.value.size || powerSpecMismatch.value) return out;
  for (const v of scene.value?.nodes ?? []) {
    const p = powerMap.value.get(v.id);
    if (p) out.push({ v, pct: p.pct });
  }
  return out;
});
const powerMax = computed(() => powerList.value.reduce((m, x) => (!x.v.alloc && x.pct > m ? x.pct : m), 0));
const powerTop = computed(() =>
  powerList.value
    .filter((x) => !x.v.alloc && x.pct > 0 && (x.v.n.k === "notable" || x.v.n.k === "keystone"))
    .sort((a, b) => b.pct - a.pct)
    .slice(0, 8),
);
const powerLabel = computed(() => (powerMode.value === "ehp" ? "EHP" : "DPS"));
watch(powerList, markDirty);
const hlSet = computed(() => new Set((props.highlight ?? []).map(String)));
watch(hlSet, markDirty);
const realSet = computed(() => new Set(props.allocated ?? []));
watch(realSet, markDirty);
/** `allocated` nhận cả id chữ của Client.txt lẫn số node của PoB. */
const isReal = (v: VNode) => realSet.value.has(v.n.id ?? v.id) || realSet.value.has(String(v.id));
watch(() => props.noPower, () => { clearPower(); if (!props.noPower && powerMode.value !== "off") void loadPower(); markDirty(); });

function clearPower() {
  powerSeq++;
  powerMap.value = new Map();
  powerErr.value = null;
  powerBusy.value = false;
}

async function loadPower() {
  const mode = powerMode.value;
  if (mode === "off" || props.noPower || atlasMode) { clearPower(); return; }
  const seq = ++powerSeq;
  powerBusy.value = true;
  powerErr.value = null;
  try {
    const r = await api.nodePower(mode);
    if (seq !== powerSeq) return;
    powerMap.value = new Map(r.nodes.map((n) => [n.id, n]));
  } catch (e) {
    if (seq !== powerSeq) return;
    powerMap.value = new Map();
    powerErr.value = String(e);
  } finally {
    if (seq === powerSeq) powerBusy.value = false;
  }
}

function setPower(m: PowerMode) {
  powerMode.value = m;
  localStorage.setItem("tree.power", m);
  void loadPower();
}

function powerTip(vn: VNode): string | null {
  if (props.noPower || powerMode.value === "off" || powerSpecMismatch.value) return null;
  const p = powerMap.value.get(vn.id);
  if (!p) return null;
  const x = Math.abs(p.pct).toFixed(1);
  const L = powerLabel.value;
  if (vn.alloc) return p.pct >= 0 ? `PoB2: mất ${x}% ${L} nếu bỏ node này` : `PoB2: tăng ${x}% ${L} nếu bỏ node này`;
  return p.pct >= 0 ? `PoB2: +${x}% ${L} nếu lấy riêng node này` : `PoB2: -${x}% ${L} nếu lấy riêng node này`;
}

// ---------- dựng scene ----------
async function rebuild() {
  const a = assets.value;
  if (!a) return;
  const seq = ++buildSeq;
  const sc = buildScene(a.tree, spec.value);
  // Cây Atlas chỉ đổi node đã cộng: giữ nguyên khung đang xem.
  if (!atlasMode || !scene.value) needFit = true;
  scene.value = sc;
  bgAtlas = null;
  hover.value = null;
  flash = null;
  markDirty();
  if (sc.className) {
    const bg = await loadClassBackground(sc.className);
    if (seq === buildSeq) { bgAtlas = bg; markDirty(); }
  }
}

watch(() => props.specs, () => {
  if (specIdx.value >= props.specs.length) specIdx.value = 0;
  clearPower();
  if (powerMode.value !== "off") void loadPower();
  void rebuild();
});
watch(specIdx, () => void rebuild());

// ---------- khung nhìn ----------
function clampScale(s: number) { return Math.min(MAX_SCALE, Math.max(MIN_SCALE, s)); }

function fit() {
  const sc = scene.value;
  if (!sc || wRef.value <= 0 || hRef.value <= 0) return;
  let list = atlasMode ? [] : sc.nodes.filter((v) => v.alloc && v.n.k !== "classStart");
  if (!list.length) list = sc.nodes;
  fitList(list);
}

function fitList(list: VNode[]) {
  if (!list.length || wRef.value <= 0 || hRef.value <= 0) return;
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  for (const v of list) {
    x0 = Math.min(x0, v.x - v.d / 2); y0 = Math.min(y0, v.y - v.d / 2);
    x1 = Math.max(x1, v.x + v.d / 2); y1 = Math.max(y1, v.y + v.d / 2);
  }
  const bw = Math.max(200, (x1 - x0) * 1.2);
  const bh = Math.max(200, (y1 - y0) * 1.2);
  view.scale = clampScale(Math.min(wRef.value / bw, hRef.value / bh));
  view.tx = wRef.value / 2 - ((x0 + x1) / 2) * view.scale;
  view.ty = hRef.value / 2 - ((y0 + y1) / 2) * view.scale;
  hover.value = null;
  needFit = false;
  markDirty();
}

function resize() {
  const st = stage.value, cv = canvas.value;
  if (!st || !cv) return;
  const w = Math.floor(st.clientWidth), h = Math.floor(st.clientHeight);
  // "Cỡ chữ" phóng cả trang bằng CSS zoom: clientWidth là px trước khi phóng.
  dpr = (window.devicePixelRatio || 1) * pageZoom();
  wRef.value = w;
  hRef.value = h;
  cv.width = Math.max(1, Math.round(w * dpr));
  cv.height = Math.max(1, Math.round(h * dpr));
  markDirty();
}

/** `pin`: mở luôn thẻ của node (bấm bằng bàn phím, không rê chuột được). */
function focusNode(v: VNode, pin = false) {
  view.scale = 0.35;
  view.tx = wRef.value / 2 - v.x * view.scale;
  view.ty = hRef.value / 2 - v.y * view.scale;
  flash = { id: v.id, until: performance.now() + 1500 };
  markDirty();
  if (pin) openPin(v, wRef.value / 2, hRef.value / 2, true);
  else hover.value = null;
}

defineExpose({
  fit,
  /** đưa cây tới một node và nháy nó */
  focus(id: string) {
    const v = scene.value?.nodes.find((n) => n.id === id);
    if (v) focusNode(v);
  },
  fitSection(sec: string) {
    fitList((scene.value?.nodes ?? []).filter((n) => n.n.sec === sec));
  },
});

// ---------- vẽ ----------
function draw() {
  raf = 0;
  if (!dirty) return;
  dirty = false;
  const cv = canvas.value, sc = scene.value, as = assets.value;
  const W = wRef.value, H = hRef.value;
  if (!cv || !sc || !as || W <= 0 || H <= 0) return;
  if (needFit) fit();
  const ctx = cv.getContext("2d");
  if (!ctx) return;
  const { tx, ty, scale } = view;

  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.globalAlpha = 1;
  ctx.fillStyle = "#0b0907";
  ctx.fillRect(0, 0, cv.width, cv.height);
  ctx.setTransform(dpr * scale, 0, 0, dpr * scale, dpr * tx, dpr * ty);

  const vx0 = -tx / scale, vy0 = -ty / scale, vx1 = (W - tx) / scale, vy1 = (H - ty) / scale;

  // nền
  ctx.fillStyle = "rgba(0,0,0,0.55)";
  ctx.beginPath();
  if (!atlasMode) ctx.arc(0, 0, sc.R, 0, Math.PI * 2);
  ctx.fill();
  if (bgAtlas && sc.className) {
    const fr = classBgFrame(sc.className, bgAtlas, sc.ascId);
    if (fr) {
      ctx.globalAlpha = 0.5;
      ctx.drawImage(bgAtlas.img, fr.x, fr.y, fr.w, fr.h, -sc.R, -sc.R, sc.R * 2, sc.R * 2);
      ctx.globalAlpha = 1;
    }
  }
  // vòng trung tâm (6 ô khởi đầu class): MainCircle cỡ 2000 px atlas = 4000 thế giới, tâm (0,0).
  // MainCircleActive có ô sáng ở đỉnh → xoay cho ô sáng trỏ vào ô khởi đầu của class đang chọn.
  const ringS = 4000;
  const rm = as.groupBg.frames["startNode:MainCircle"];
  if (rm) ctx.drawImage(as.groupBg.img, rm.x, rm.y, rm.w, rm.h, -ringS / 2, -ringS / 2, ringS, ringS);
  const start = sc.nodes.find((v) => v.n.k === "classStart" && v.alloc);
  const ra = as.groupBg.frames["startNode:MainCircleActive"];
  if (start && ra) {
    ctx.save();
    ctx.rotate(Math.atan2(start.y, start.x) + Math.PI / 2);
    ctx.drawImage(as.groupBg.img, ra.x, ra.y, ra.w, ra.h, -ringS / 2, -ringS / 2, ringS, ringS);
    ctx.restore();
  }

  // cạnh: 3 mức, cạnh đã lấy tách thêm theo Weapon Set
  const minW = 1 / scale;
  const levels = [
    { lvl: 0, ws: 0, color: "#3a342c", w: 6 },
    { lvl: 1, ws: 0, color: "#6b5a3a", w: 9 },
    { lvl: 2, ws: 0, color: "#c8a85c", w: 14 },
    ...[1, 2, 3].map((ws) => ({ lvl: 2, ws, color: SET_COLORS[ws], w: 14 })),
  ];
  for (const l of levels) {
    ctx.beginPath();
    for (const e of sc.edges) {
      if (e.lvl !== l.lvl || e.ws !== l.ws) continue;
      if (e.xm < vx0 || e.x0 > vx1 || e.ym < vy0 || e.y0 > vy1) continue;
      if (e.type === "line") {
        ctx.moveTo(e.x1, e.y1);
        ctx.lineTo(e.x2, e.y2);
      } else {
        ctx.moveTo(e.x1, e.y1);
        ctx.arc(e.cx, e.cy, e.r, e.a1, e.a1 + e.delta, e.delta < 0);
      }
    }
    ctx.strokeStyle = l.color;
    ctx.lineWidth = Math.max(l.w, minW);
    ctx.stroke();
  }

  // node
  for (const v of sc.nodes) {
    const half = v.d / 2;
    if (v.x + half < vx0 || v.x - half > vx1 || v.y + half < vy0 || v.y - half > vy1) continue;
    const px = v.d * scale;
    if (px < 6) {
      ctx.fillStyle = v.ws ? SET_COLORS[v.ws] : v.alloc ? "#e6c35c" : "#5a5040";
      ctx.beginPath();
      ctx.arc(v.x, v.y, Math.max(v.d * 0.3, 1.5 / scale), 0, Math.PI * 2);
      ctx.fill();
      continue;
    }
    ctx.globalAlpha = v.alloc ? 1 : 0.7;
    if (v.n.k === "classStart") {
      ctx.globalAlpha = 1;
      continue; // đã vẽ trong vòng trung tâm
    }
    const ic = iconFor(v, as);
    if (ic) {
      const atlas = ic.atlas === "skills" ? as.skills : as.skillsDisabled;
      const s = v.d * 0.66;
      if (px >= 16) {
        ctx.save();
        ctx.beginPath();
        ctx.arc(v.x, v.y, s / 2, 0, Math.PI * 2);
        ctx.clip();
        ctx.drawImage(atlas.img, ic.rect.x, ic.rect.y, ic.rect.w, ic.rect.h, v.x - s / 2, v.y - s / 2, s, s);
        ctx.restore();
      } else {
        ctx.drawImage(atlas.img, ic.rect.x, ic.rect.y, ic.rect.w, ic.rect.h, v.x - s / 2, v.y - s / 2, s, s);
      }
    } else {
      ctx.fillStyle = v.alloc ? "#8a7340" : "#3a342c";
      ctx.beginPath();
      ctx.arc(v.x, v.y, v.d * 0.36, 0, Math.PI * 2);
      ctx.fill();
    }
    const fk = frameKey(v);
    const fr = fk ? as.frame.frames[fk] : null;
    if (fr) {
      const k = v.d / Math.max(fr.w, fr.h);
      const fw = fr.w * k, fh = fr.h * k;
      ctx.drawImage(as.frame.img, fr.x, fr.y, fr.w, fr.h, v.x - fw / 2, v.y - fh / 2, fw, fh);
    }
    if (v.ws) {
      ctx.strokeStyle = SET_COLORS[v.ws];
      ctx.lineWidth = Math.max(10, 2 / scale);
      ctx.beginPath();
      ctx.arc(v.x, v.y, v.d * 0.47, 0, Math.PI * 2);
      ctx.stroke();
    }
    ctx.globalAlpha = 1;
  }

  // power: vòng xanh (lấy thêm có lợi) / đỏ nhạt (bất lợi); node đã lấy vô dụng → viền đỏ
  if (powerList.value.length) {
    const pmax = powerMax.value || 1;
    for (const { v, pct } of powerList.value) {
      if (v.x < vx0 - 100 || v.x > vx1 + 100 || v.y < vy0 - 100 || v.y > vy1 + 100) continue;
      if (v.alloc) {
        if (pct <= 0.05 && (v.n.k === "notable" || v.n.k === "keystone")) {
          ctx.strokeStyle = "rgba(230,70,60,0.9)";
          ctx.lineWidth = Math.max(5, 2.5 / scale);
          ctx.beginPath();
          ctx.arc(v.x, v.y, v.d * 0.62, 0, Math.PI * 2);
          ctx.stroke();
        }
        continue;
      }
      if (pct > 0) {
        const t = Math.sqrt(Math.min(1, pct / pmax));
        ctx.strokeStyle = `rgba(80,230,110,${(0.25 + 0.75 * t).toFixed(2)})`;
        ctx.lineWidth = Math.max(4 + 14 * t, 2.5 / scale);
        ctx.beginPath();
        ctx.arc(v.x, v.y, v.d * (0.6 + 0.35 * t), 0, Math.PI * 2);
        ctx.stroke();
      } else if (pct < 0) {
        ctx.strokeStyle = "rgba(230,90,80,0.35)";
        ctx.lineWidth = Math.max(4, 2 / scale);
        ctx.beginPath();
        ctx.arc(v.x, v.y, v.d * 0.6, 0, Math.PI * 2);
        ctx.stroke();
      }
    }
  }

  // đã cộng thật (theo Client.txt): vòng trắng
  if (realSet.value.size) {
    ctx.strokeStyle = "#fff";
    ctx.lineWidth = Math.max(5, 2 / scale);
    for (const v of sc.nodes) {
      if (!isReal(v)) continue;
      if (v.x < vx0 - 100 || v.x > vx1 + 100 || v.y < vy0 - 100 || v.y > vy1 + 100) continue;
      ctx.beginPath();
      ctx.arc(v.x, v.y, v.d * 0.55, 0, Math.PI * 2);
      ctx.stroke();
    }
  }

  // node mới của mốc level: quầng xanh lá
  if (hlSet.value.size) {
    ctx.strokeStyle = "#8fd07a";
    ctx.lineWidth = Math.max(6, 3 / scale);
    for (const v of sc.nodes) {
      if (!hlSet.value.has(v.id)) continue;
      if (v.x < vx0 - 100 || v.x > vx1 + 100 || v.y < vy0 - 100 || v.y > vy1 + 100) continue;
      ctx.beginPath();
      ctx.arc(v.x, v.y, v.d * 0.66, 0, Math.PI * 2);
      ctx.stroke();
    }
  }

  // vòng sáng tìm kiếm / nháy
  ctx.strokeStyle = "#5fd3ff";
  ctx.lineWidth = Math.max(5, 2.5 / scale);
  const ring = (v: VNode) => {
    ctx.beginPath();
    ctx.arc(v.x, v.y, v.d * 0.7, 0, Math.PI * 2);
    ctx.stroke();
  };
  for (const v of matches.value) {
    if (v.x < vx0 - 100 || v.x > vx1 + 100 || v.y < vy0 - 100 || v.y > vy1 + 100) continue;
    ring(v);
  }
  if (flash) {
    const now = performance.now();
    if (now >= flash.until) { flash = null; markDirty(); }
    else {
      const v = sc.nodes.find((n) => n.id === flash!.id);
      if (v && Math.floor(now / 250) % 2 === 0) ring(v);
      markDirty();
    }
  }
  ctx.setTransform(1, 0, 0, 1, 0, 0);
}

// ---------- tương tác ----------
let pid: number | null = null;
let startX = 0, startY = 0, lastX = 0, lastY = 0;
let moved = false;

function localPos(ev: MouseEvent) {
  const r = canvas.value!.getBoundingClientRect();
  const z = pageZoom(); // px màn hình → px của cây
  return { x: (ev.clientX - r.left) / z, y: (ev.clientY - r.top) / z };
}

function onWheel(ev: WheelEvent) {
  const { x, y } = localPos(ev);
  const k = Math.exp(-ev.deltaY * 0.0015);
  const ns = clampScale(view.scale * k);
  const f = ns / view.scale;
  view.tx = x - (x - view.tx) * f;
  view.ty = y - (y - view.ty) * f;
  view.scale = ns;
  hoverAt(x, y);
  markDirty();
}

function onDown(ev: PointerEvent) {
  if (ev.button !== 0) return;
  pid = ev.pointerId;
  (ev.currentTarget as HTMLElement).setPointerCapture(ev.pointerId);
  const p = localPos(ev);
  startX = lastX = p.x;
  startY = lastY = p.y;
  moved = false;
}

function findNode(sx: number, sy: number): VNode | null {
  const sc = scene.value;
  if (!sc) return null;
  const wx = (sx - view.tx) / view.scale, wy = (sy - view.ty) / view.scale;
  const slack = 4 / view.scale;
  let best: VNode | null = null;
  let bd = Infinity;
  for (const v of sc.nodes) {
    const dx = v.x - wx, dy = v.y - wy;
    const d2 = dx * dx + dy * dy;
    const rr = v.d / 2 + slack;
    if (d2 <= rr * rr && d2 < bd) { bd = d2; best = v; }
  }
  return best;
}

function onMove(ev: PointerEvent) {
  const p = localPos(ev);
  if (pid !== null && ev.pointerId === pid) {
    if (!moved && Math.hypot(p.x - startX, p.y - startY) > 4) { moved = true; dragging.value = true; hover.value = null; }
    if (moved) {
      view.tx += p.x - lastX;
      view.ty += p.y - lastY;
      markDirty();
    }
    lastX = p.x;
    lastY = p.y;
    return;
  }
  if (hover.value?.pin) return;
  hoverAt(p.x, p.y);
}

function hoverAt(sx: number, sy: number) {
  const vn = findNode(sx, sy);
  hover.value = vn ? { vn, sx, sy } : null;
}

function onUp(ev: PointerEvent) {
  if (pid === null || ev.pointerId !== pid) return;
  pid = null;
  dragging.value = false;
  if (moved || ev.type !== "pointerup") return;
  // Bấm (không kéo): ghim thẻ của node; bấm lại node đó hoặc chỗ trống thì đóng.
  const p = localPos(ev);
  const vn = findNode(p.x, p.y);
  if (vn && !(hover.value?.pin && hover.value.vn.id === vn.id)) openPin(vn, p.x, p.y);
  else hover.value = null;
}

function onLeave() {
  if (pid === null && !hover.value?.pin) hover.value = null;
}

// ---------- thẻ ghim ----------
const tipEl = ref<HTMLElement | null>(null);
const pinTop = ref(0);
let opener: HTMLElement | null = null;
function openPin(vn: VNode, sx: number, sy: number, always = false) {
  opener = document.activeElement as HTMLElement | null;
  hover.value = { vn, sx, sy };
  if (!always && !hasCard.value) return; // không có gì để bấm thì khỏi ghim
  hover.value = { vn, sx, sy, pin: true };
  pinTop.value = sy;
  void placePin();
}
/** Thẻ nằm cạnh node, đẩy lên cho vừa khung cây (mở thẻ từ khoá thì cao thêm). */
async function placePin() {
  await nextTick();
  const h = hover.value;
  if (h?.pin && tipEl.value) pinTop.value = Math.max(4, Math.min(h.sy, hRef.value - tipEl.value.offsetHeight - 4));
}
/** Esc đóng thẻ trước, không để cửa sổ ẩn theo. */
function onEsc(e: KeyboardEvent) {
  if (e.key !== "Escape" || !hover.value?.pin || !tipEl.value?.offsetParent) return; // đang ở trang khác thì để Esc ẩn cửa sổ
  e.stopImmediatePropagation();
  if (tipEl.value?.contains(document.activeElement)) opener?.focus();
  hover.value = null;
}
const hoverNode = computed(() => hover.value?.vn); // rê trong cùng một node thì không dịch lại
const tipLines = computed(() => (hoverNode.value?.n.s ?? []).flatMap((x) => x.split("\n")).map((l) => ({ en: cleanStat(l), vi: statViParts(l) })));
const hasCard = computed(() => tipLines.value.some((l) => l.vi?.some((p) => p.key && keywordCard(p.key))));

const tipStyle = computed(() => {
  const h = hover.value;
  if (!h) return {};
  const st: Record<string, string> = {};
  if (h.sx > wRef.value / 2) st.right = `${wRef.value - h.sx + 14}px`;
  else st.left = `${h.sx + 14}px`;
  if (h.pin) {
    st.top = `${pinTop.value}px`;
    st.maxHeight = `${hRef.value - 8}px`;
  } else if (h.sy > hRef.value / 2) st.bottom = `${hRef.value - h.sy + 14}px`;
  else st.top = `${h.sy + 14}px`;
  return st;
});

// ---------- vòng đời ----------
onMounted(() => {
  window.addEventListener("keydown", onEsc, true);
  if (!isEn()) void loadStatVi(); // có sẵn trước lần bấm node đầu tiên
  if (powerMode.value !== "off") void loadPower();
  ro = new ResizeObserver(resize);
  if (stage.value) ro.observe(stage.value);
  resize();
  (atlasMode ? loadAtlasTreeAssets() : loadTreeAssets())
    .then((a) => { assets.value = a; loading.value = false; void rebuild(); })
    .catch((e) => { loading.value = false; loadErr.value = String(e instanceof Error ? e.message : e); });
});
onUnmounted(() => {
  window.removeEventListener("keydown", onEsc, true);
  ro?.disconnect();
  if (raf) cancelAnimationFrame(raf);
  buildSeq++;
  powerSeq++;
});
</script>

<template>
  <div class="pt">
    <template v-if="loadErr">
      <div class="error">Không tải được dữ liệu cây: {{ loadErr }}</div>
    </template>
    <template v-else>
      <div class="bar">
        <slot />
        <select v-if="specs.length > 1" v-model.number="specIdx" class="specsel" aria-label="Chọn cây">
          <option v-for="(s, i) in specs" :key="i" :value="i">{{ s.title || `Spec ${i + 1}` }}</option>
        </select>
        <template v-if="!atlasMode">
          <span class="stat" title="Passive Points: điểm thiên phú">Passive <b>{{ counts.pts }}</b></span>
          <span class="stat" title="Ascendancy Points: điểm thăng hoa">Ascendancy <b>{{ counts.asc }}</b></span>
          <template v-for="(n, i) in counts.sets" :key="i">
            <span v-if="n" class="stat ws" title="Node chỉ có tác dụng khi dùng Weapon Set này. Node vàng dùng chung mọi set."><i :style="{ background: SET_COLORS[i + 1] }" />Set {{ i + 1 }} <b>{{ n }}</b></span>
          </template>
        </template>
        <span class="find">
          <input :value="query" type="text" class="srch" placeholder="Tìm node" aria-label="Tìm node theo tên hoặc chỉ số" @input="query = ($event.target as HTMLInputElement).value" />
          <span v-if="query.trim().length >= 2" class="dim">{{ matches.length }} kết quả</span>
          <span v-if="!noPower && !atlasMode" class="pw" role="group" aria-label="Tô màu node theo sức mạnh">
            <span class="dim">Tô màu</span>
            <button v-for="m in (['off', 'dps', 'ehp'] as const)" :key="m" type="button" class="pwb" :class="{ on: powerMode === m }" :aria-pressed="powerMode === m" :disabled="powerBusy" @click="setPower(m)">{{ m === 'off' ? 'Tắt' : m.toUpperCase() }}</button>
          </span>
        </span>
      </div>
      <div v-if="powerBusy" class="dim">PoB2 đang tính sức mạnh 4400 node… ~8 giây</div>
      <div v-else-if="powerErr" class="error">Không tính được sức mạnh node: {{ powerErr }}</div>
      <div v-else-if="powerSpecMismatch" class="dim">Tô màu chỉ áp dụng cho cây đang dùng trong PoB của build — cây đang xem khác, nên tạm ẩn.</div>
      <template v-if="powerTop.length">
        <div class="dim" title="Sức mạnh = PoB2 tính khi thêm/bỏ riêng 1 node, chưa tính đường đi.">Top 8 notable/keystone chưa lấy ({{ powerLabel }}), chưa tính đường đi:</div>
        <ChipRows :items="topItems" @pick="pickChip" />
      </template>
      <ChipRows v-else-if="chips.length && !atlasMode" :items="chipItems" @pick="pickChip" />
    </template>
    <div v-show="!loadErr" ref="stage" class="stage">
      <canvas
        ref="canvas"
        :class="{ ptr: hover, grab: dragging }"
        @wheel.prevent="onWheel"
        @pointerdown="onDown"
        @pointermove="onMove"
        @pointerup="onUp"
        @pointercancel="onUp"
        @pointerleave="onLeave"
        @dblclick="fit"
      />
      <button type="button" class="fitb" @click="fit">Vừa khít</button>
      <div v-if="loading" class="dim overlay">Đang tải cây passive…</div>
      <div v-if="hover" ref="tipEl" class="tip" :class="{ pin: hover.pin }" :style="tipStyle">
        <div
          class="tn"
          :style="{ color: hover.vn.n.k === 'keystone' ? '#e0a63d' : hover.vn.n.k === 'notable' ? 'var(--gold)' : 'var(--text)' }"
        >{{ hover.vn.n.n }}</div>
        <div class="dim tk"><Term :en="kindTerm(hover.vn.n).en" :vi="kindTerm(hover.vn.n).vi" /></div>
        <template v-for="(l, i) in tipLines" :key="hover.vn.id + i"><div class="ts">{{ l.en }}</div><KeywordText v-if="l.vi" class="tv" :parts="l.vi" @resized="placePin" /></template>
        <template v-if="hover.vn.n.v">
          <div class="dim">{{ hover.vn.n.vShort ? "Chọn một (nguồn chưa ghi đủ):" : "Chọn một:" }}</div>
          <ul class="tc"><li v-for="c in hover.vn.n.v" :key="c.id" class="ts"><b v-if="c.n && c.n !== c.s[0]">{{ c.n }}: </b>{{ c.s.map(cleanStat).join(", ") }}</li></ul>
        </template>
        <div v-if="isReal(hover.vn)" class="ta">Bạn đã cộng</div>
        <div v-if="hover.vn.alloc && hover.vn.n.k !== 'classStart'" class="ta"><Term en="Allocated" /><span v-if="hover.vn.ws" :style="{ color: SET_COLORS[hover.vn.ws] }"> · Weapon Set {{ hover.vn.ws }}</span></div>
        <div v-if="powerTip(hover.vn)" class="tp">{{ powerTip(hover.vn) }}</div>
        <div v-if="hasCard && !hover.pin" class="dim">Bấm vào node để xem giải thích từ khoá</div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.pt { display: flex; flex-direction: column; flex: 1; min-height: 0; min-width: 0; height: 100%; gap: var(--s2); }
.bar { display: flex; align-items: center; gap: var(--s1) var(--s3); flex-wrap: wrap; }
.stat { white-space: nowrap; }
.ws { display: inline-flex; align-items: center; gap: var(--s1); }
.ws i { width: 8px; height: 8px; border-radius: 50%; }
.find { flex: 1 1 260px; display: flex; align-items: center; justify-content: flex-end; gap: var(--s2); min-width: 0; }
.srch { flex: 1 1 90px; min-width: 70px; max-width: 190px; }
.specsel { max-width: 200px; }
.fitb { position: absolute; z-index: 4; top: var(--s2); right: var(--s2); }
.stage { position: relative; flex: 1; min-height: 0; overflow: hidden; border: 1px solid var(--shade); border-radius: var(--radius); background: #0b0907; }
canvas { position: absolute; inset: 0; width: 100%; height: 100%; display: block; touch-action: none; cursor: default; }
canvas.ptr { cursor: pointer; }
canvas.grab { cursor: grabbing; }
.overlay { position: absolute; left: 10px; top: 8px; }
.tip {
  position: absolute; z-index: 5; max-width: 320px; pointer-events: none; padding: 6px 8px;
  background: rgba(12, 10, 8, 0.96); border: 1px solid var(--border-soft); font-size: var(--fs);
}
.tip.pin { pointer-events: auto; overflow-y: auto; box-sizing: border-box; border-color: var(--border); }
.tn { font-weight: 600; }
.tk { font-size: var(--fs); margin-bottom: 3px; }
.tc { margin: 2px 0; padding-left: 16px; }
.ts { color: #8fb4ff; font-size: var(--fs); }
.tv { color: var(--text); font-size: var(--fs); margin: 0 0 3px; }
.pw { flex: none; display: inline-flex; align-items: center; gap: 2px; }
.pwb { padding: 0 var(--s2); font-weight: 400; background: transparent; border: 1px solid transparent; color: var(--dim); }
.pwb:hover { background: var(--raise); }
.pwb.on { background: var(--up); color: var(--text); border-color: var(--border-soft); }
.tp { margin-top: 3px; color: #7fe08f; font-size: var(--fs); }
.ta { margin-top: 3px; color: var(--gold); font-size: var(--fs); }
</style>
