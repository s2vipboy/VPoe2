// Tải dữ liệu cây passive chính thức của GGG (github.com/grindinggear/poe2-skilltree-export) vào public/tree/,
// gọn hoá data.json thành tree.json cho overlay. Chạy: node scripts/fetch-tree.mjs  (thư mục public/tree bị gitignore).
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const REF = process.env.TREE_REF ?? "main";
const BASE = `https://raw.githubusercontent.com/grindinggear/poe2-skilltree-export/${REF}`;
const OUT = join(dirname(fileURLToPath(import.meta.url)), "..", "public", "tree");
const ASSETS = ["skills", "skills-disabled", "frame", "jewel", "group-background"];
const CLASS_BG = ["druid", "duelist", "huntress", "mercenary", "monk", "ranger", "shadow", "sorceress", "warrior", "witch"];

async function get(path, kind) {
  const r = await fetch(`${BASE}/${path}`, { headers: { "User-Agent": "poe2-build-advisor-overlay" } });
  if (!r.ok) throw new Error(`${path}: HTTP ${r.status}`);
  return kind === "json" ? r.json() : Buffer.from(await r.arrayBuffer());
}

/** "[Hit|Hits] against you" → "Hits against you"; "[Armour]" → "Armour". */
const clean = (s) => s.replace(/\[([^|\]]+)\|([^\]]+)\]/g, "$2").replace(/\[([^\]]+)\]/g, "$1");

function kindOf(n) {
  if (n.isAscendancyStart) return "ascStart";
  if (n.classStartIndex) return "classStart";
  if (n.isKeystone) return "keystone";
  if (n.isJewelSocket) return "jewel";
  if (n.isMastery) return "mastery";
  if (n.isNotable) return "notable";
  return "normal";
}

mkdirSync(OUT, { recursive: true });
const data = await get("data.json", "json");
const nodes = {};
for (const [id, n] of Object.entries(data.nodes)) {
  if (id === "root" || n.x === undefined) continue;
  const o = { n: n.name, i: n.icon, x: Math.round(n.x * 10) / 10, y: Math.round(n.y * 10) / 10, g: n.group, o: n.orbit, k: kindOf(n), out: n.out ?? [] };
  // id chữ (vd "warcries20") = id trong dòng log "Successfully allocated passive skill id: …".
  if (n.id) o.id = n.id;
  if (n.stats?.length) o.s = n.stats.map(clean);
  if (n.ascendancyId) o.a = n.ascendancyId;
  if (n.hideConnection) o.h = 1;
  if (n.isGenericAttribute) o.attr = 1;
  // không tốn điểm: Weapon Mastery miễn phí của Manifold Master, lựa chọn con của một node
  if (n.isFree || n.isMultipleChoiceOption) o.f = 1;
  if (n.connections?.length) o.c = n.connections.filter((c) => c.orbit).map((c) => [c.to, c.orbit, c.orbitX, c.orbitY]);
  if (n.classStartIndex) o.cs = n.classStartIndex;
  nodes[id] = o;
}
const groups = {};
for (const [id, g] of Object.entries(data.groups)) groups[id] = [Math.round(g.x * 10) / 10, Math.round(g.y * 10) / 10];
const classes = data.classes.map((c, i) => ({
  index: i,
  name: c.name,
  ascendancies: (c.ascendancies ?? []).map((a) => ({ id: a.id, name: a.name })),
  // node gốc → node thay thế riêng của class (vùng bắt đầu dùng chung, vd Duelist/Mercenary).
  op: c.overridePairs ?? {},
}));
const overrides = {};
for (const [id, o] of Object.entries(data.skillOverrides ?? {})) {
  const v = { n: o.name, i: o.icon, k: kindOf(o) };
  if (o.stats?.length) v.s = o.stats.map(clean);
  overrides[id] = v;
}
const tree = {
  source: `${BASE}/data.json`,
  fetchedAt: new Date().toISOString(),
  bounds: [data.min_x, data.min_y, data.max_x, data.max_y],
  classes,
  overrides,
  groups,
  nodes,
};
writeFileSync(join(OUT, "tree.json"), JSON.stringify(tree));
console.log("tree.json:", Object.keys(nodes).length, "node");

for (const a of ASSETS) {
  writeFileSync(join(OUT, `${a}.json`), JSON.stringify(await get(`assets/${a}.json`, "json")));
  writeFileSync(join(OUT, `${a}.webp`), await get(`assets/${a}.webp`, "bin"));
}
for (const c of CLASS_BG) {
  writeFileSync(join(OUT, `background-${c}.json`), JSON.stringify(await get(`assets/background-${c}.json`, "json")));
  writeFileSync(join(OUT, `background-${c}.webp`), await get(`assets/background-${c}.webp`, "bin"));
}
console.log("assets ok →", OUT);
