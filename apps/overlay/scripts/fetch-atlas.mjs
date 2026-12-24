// Tải cây Atlas passive (poe2db.tw, dữ liệu trích từ client) vào public/atlas/ cho bảng Atlas của overlay.
// Chạy: node scripts/fetch-atlas.mjs   (thư mục public/atlas bị gitignore: giấy phép dữ liệu PoE2DB chưa rõ, không commit)
// Đọc từ file có sẵn thay vì tải: ATLAS_JSON=<đường dẫn> node scripts/fetch-atlas.mjs
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const SITE = "https://poe2db.tw";
const VERSION = process.env.ATLAS_VERSION ?? "1.0";
const SRC = `${SITE}/data/atlas-skill-tree/${VERSION}/data_us.json`;
const OUT = join(dirname(fileURLToPath(import.meta.url)), "..", "public", "atlas");
const LINE = 2147483647; // giá trị "nối thẳng" của client

async function get(url, kind) {
  const r = await fetch(url, { headers: { "User-Agent": "poe2-build-advisor-overlay" } });
  if (!r.ok) throw new Error(`${url}: HTTP ${r.status}`);
  return kind === "json" ? r.json() : Buffer.from(await r.arrayBuffer());
}

/** "[A|B] <span>30</span>%" → "B 30%". */
const clean = (s) => s.replace(/<[^>]+>/g, "").replace(/\[([^|\]]+)\|([^\]]+)\]/g, "$2").replace(/\[([^\]]+)\]/g, "$1");
const r1 = (v) => Math.round(v * 10) / 10;

/** Nhánh của cây theo tiền tố id. Core = White/Yellow/Red/AtlasUnique/AtlasGeneric. */
function sectionOf(id) {
  const m = id.match(/^Atlas(Ritual|Breach|Delirium|Expedition|Abyss|Incursion)/);
  return m ? m[1].toLowerCase() : "core";
}

export function convert(data) {
  const { skillsPerOrbit, orbitRadii } = data.constants;
  const raw = Object.entries(data.nodes).filter(([id, n]) => id !== "root" && n.id);
  const pos = {};
  for (const [id, n] of raw) {
    const g = data.groups[String(n.group)];
    if (!g) throw new Error(`node ${id}: thiếu group ${n.group}`);
    const a = (2 * Math.PI * n.orbitIndex) / skillsPerOrbit[n.orbit];
    pos[id] = [g.x + Math.sin(a) * orbitRadii[n.orbit], g.y - Math.cos(a) * orbitRadii[n.orbit]];
  }
  const nodes = {};
  for (const [id, n] of raw) {
    // Client gắn cả isNotable lẫn isKeystone cho node chọn 1 trong nhiều → coi là notable, có danh sách v.
    const k = /Start_*$/.test(n.id) ? "ascStart" : n.isMultipleChoiceVariant || n.isNotable ? "notable" : n.isKeystone ? "keystone" : "normal";
    const o = {
      id: n.id, n: k === "ascStart" ? "Start" : clean(n.name), i: n.icon, x: r1(pos[id][0]), y: r1(pos[id][1]),
      g: n.group, o: n.orbit, k, sec: sectionOf(n.id), out: [],
    };
    if (n.stats?.length) o.s = n.stats.map(clean);
    if (n.variantEffects?.length) o.v = n.variantEffects.map((v) => ({ id: String(v.effect), n: v.name ? clean(v.name) : undefined, s: (v.stats ?? []).map(clean) }));
    for (const c of n.connections ?? []) {
      const to = String(c.id);
      if (!pos[to]) continue;
      o.out.push(to);
      const r = c.orbit === LINE || c.orbit === 0 ? 0 : orbitRadii[Math.abs(c.orbit)];
      if (!r) continue;
      const [x1, y1] = pos[id], [x2, y2] = pos[to];
      const dx = x2 - x1, dy = y2 - y1, d = Math.hypot(dx, dy);
      if (!d || d >= r * 2) continue;
      const p = Math.sqrt(r * r - (d * d) / 4) * (c.orbit > 0 ? 1 : -1);
      (o.c ??= []).push([to, c.orbit, r1(x1 + dx / 2 + (p * dy) / d), r1(y1 + dy / 2 - (p * dx) / d)]);
    }
    nodes[id] = o;
  }
  const groups = Object.fromEntries(Object.entries(data.groups).map(([id, g]) => [id, [r1(g.x), r1(g.y)]]));
  return {
    source: SRC, version: VERSION, fetchedAt: new Date().toISOString(),
    bounds: [data.min_x, data.min_y, data.max_x, data.max_y], classes: [], groups, nodes,
  };
}

mkdirSync(OUT, { recursive: true });
const data = process.env.ATLAS_JSON ? JSON.parse(readFileSync(process.env.ATLAS_JSON, "utf8")) : await get(SRC, "json");
const tree = convert(data);
writeFileSync(join(OUT, "atlas.json"), JSON.stringify(tree));

// Icon: một ảnh sprite chung cho mọi loại node.
const frames = {};
for (const kind of ["normalActive", "notableActive", "keystoneActive"]) {
  for (const [icon, c] of Object.entries(data.sprites[kind]?.["0.5"]?.coords ?? {})) frames[`${kind.replace("Active", "")}:${icon}`] = c;
}
writeFileSync(join(OUT, "icons.json"), JSON.stringify({ frames }));
writeFileSync(join(OUT, "icons.webp"), await get(SITE + data.sprites.normalActive["0.5"].filename, "bin"));

const n = Object.values(tree.nodes);
const missing = n.filter((x) => x.i && !frames[`${x.k === "notable" ? "notable" : "normal"}:${x.i}`] && !frames[`keystone:${x.i}`]).length;
console.log(`atlas.json: ${n.length} node, ${n.reduce((s, x) => s + x.out.length, 0)} cạnh, thiếu icon ${missing}`);
