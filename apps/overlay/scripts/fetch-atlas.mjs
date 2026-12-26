// Tạo public/atlas-tree/ cho bảng Atlas: atlas.json (cây, từ RePoE, giấy phép MIT) và choices.json (lựa chọn của các
// node "chọn một", từ PoE2 Wiki, CC BY-NC-SA 3.0). Hai file riêng vì hai giấy phép.
// Hình node: app tự vẽ ký hiệu (src/tree/atlasGlyphs.ts). Wiki chặn nhúng hình và giới hạn lượt tải: đừng lấy hình ở đó.
// Chạy: npm run gen:atlas   (sau mỗi patch)
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { cargo, LICENSE, plain, SOURCE } from "./poe2wiki.mjs";

const REPOE = "https://repoe-fork.github.io/poe2/";
const OUT = join(dirname(fileURLToPath(import.meta.url)), "..", "public", "atlas-tree");
const LINE = 2147483647; // giá trị "nối thẳng" của client

async function get(path) {
  const r = await fetch(REPOE + path, { headers: { "User-Agent": "VPoe2 data script" } });
  if (!r.ok) throw new Error(`${path}: HTTP ${r.status}`);
  return r.text();
}

/** "[A|B] <span>30</span>%" → "B 30%". */
const clean = (s) => s.replace(/<[^>]+>/g, "").replace(/\[([^|\]]+)\|([^\]]+)\]/g, "$2").replace(/\[([^\]]+)\]/g, "$1");
const r1 = (v) => Math.round(v * 10) / 10;

/** Nhánh của cây theo tiền tố id. Core = White/Yellow/Red/AtlasUnique/AtlasGeneric. */
function sectionOf(id) {
  const m = id.match(/^Atlas(Ritual|Breach|Delirium|Expedition|Abyss|Incursion)/);
  return m ? m[1].toLowerCase() : "core";
}

function convert(data) {
  const { skills_per_orbit: per, orbit_radii: radii } = data;
  const place = {};
  data.groups.forEach((g, gi) => g.passives.forEach((p) => {
    const a = (2 * Math.PI * p.position_clockwise) / per[p.radius];
    place[p.hash] = { g: gi, o: p.radius, x: g.x + Math.sin(a) * radii[p.radius], y: g.y - Math.cos(a) * radii[p.radius], links: p.connections, splines: p.splines };
  }));
  const nodes = {};
  for (const [id, p] of Object.entries(place)) {
    const n = data.passives[id];
    if (!n) throw new Error(`node ${id}: thiếu dữ liệu`);
    // Client gắn isKeystone cho node chọn 1 trong nhiều; ngoài ra cây Atlas không có keystone → vẽ như notable.
    const k = n.is_atlas_root ? "ascStart" : n.is_notable || n.is_keystone ? "notable" : "normal";
    const o = { id: n.id, n: k === "ascStart" ? "Start" : clean(n.name), i: n.icon, x: r1(p.x), y: r1(p.y), g: p.g, o: p.o, k, sec: sectionOf(n.id), out: [] };
    if (n.stat_text?.length) o.s = n.stat_text.map(clean);
    p.links.forEach((c, i) => {
      const to = String(c), q = place[to], orbit = p.splines[i];
      if (!q) return;
      o.out.push(to);
      const r = orbit === LINE || !orbit ? 0 : radii[Math.abs(orbit)];
      if (!r) return;
      const dx = q.x - p.x, dy = q.y - p.y, d = Math.hypot(dx, dy);
      if (!d || d >= r * 2) return;
      const h = Math.sqrt(r * r - (d * d) / 4) * (orbit > 0 ? 1 : -1);
      (o.c ??= []).push([to, orbit, r1(p.x + dx / 2 + (h * dy) / d), r1(p.y + dy / 2 - (h * dx) / d)]);
    });
    nodes[id] = o;
  }
  const all = Object.values(nodes);
  const lim = (f, k) => r1(f(...all.map((n) => n[k])));
  return {
    bounds: [lim(Math.min, "x"), lim(Math.min, "y"), lim(Math.max, "x"), lim(Math.max, "y")], classes: [],
    groups: Object.fromEntries(data.groups.map((g, i) => [i, [r1(g.x), r1(g.y)]])), nodes,
  };
}

const version = (await get("version.txt")).trim();
const tree = convert(JSON.parse(await get("passive_skill_trees/Atlas.min.json")));
const nodes = Object.values(tree.nodes);

// ---- PoE2 Wiki: lựa chọn ----
const wiki = (await cargo("passive_skills", { id: "id", name: "name", text: "stat_text" }, "is_atlas_passive=1", "id"))
  .map((x) => ({ ...x, name: plain(x.name), text: plain(x.text) }));
const choices = {};
for (const n of nodes) {
  const base = n.id.replace(/_+$/, "");
  const opts = wiki.filter((x) => x.id !== n.id && x.id.startsWith(base) && x.name.startsWith(`${n.n}: `));
  if (!opts.length) continue;
  // Lựa chọn đánh chữ A, B, C…: thiếu chữ đầu hoặc chỉ có một thì wiki chưa ghi đủ.
  const letters = opts.map((x) => x.id.slice(base.length).replace(/_/g, "").toUpperCase());
  const short = opts.length === 1 || (letters.every((l) => l.length === 1) && letters.some((l) => l.charCodeAt(0) - 64 > opts.length));
  choices[n.id] = { ...(short && { short: 1 }), v: opts.map((x) => ({ id: x.id, n: x.name.slice(n.n.length + 2).replace(/\.$/, ""), s: x.text.split("\n") })) };
}

mkdirSync(OUT, { recursive: true });
const at = new Date().toISOString().slice(0, 10);
writeFileSync(join(OUT, "atlas.json"), JSON.stringify({ source: `${REPOE}passive_skill_trees/Atlas.json`, license: "MIT", version, fetchedAt: at, ...tree }));
writeFileSync(join(OUT, "choices.json"), JSON.stringify({ source: SOURCE, license: LICENSE, fetchedAt: at, choices }));
console.log(`Atlas ${version}: ${nodes.length} node, ${nodes.reduce((s, x) => s + x.out.length, 0)} cạnh, ${Object.keys(choices).length} node chọn một`);
console.log("wiki ghi thiếu lựa chọn:", Object.entries(choices).filter(([, c]) => c.short).map(([k]) => k).join(", ") || "không");
