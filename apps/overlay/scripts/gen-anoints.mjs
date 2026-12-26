// Sinh src/data/anoints.json (công thức Instilling) từ cây passive chính thức của GGG; chạy lại khi có patch.
// Dùng: npm run gen:anoints   (tải khoảng 5 MB; thêm đường dẫn data.json nếu đã có sẵn)
import { readFileSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const SRC = "https://raw.githubusercontent.com/grindinggear/poe2-skilltree-export/main/data.json";
const out = join(dirname(fileURLToPath(import.meta.url)), "..", "src", "data", "anoints.json");
const get = async (u) => { const r = await fetch(u); if (!r.ok) throw new Error(`${u}: HTTP ${r.status}`); return r; };

const tree = process.argv[2] ? JSON.parse(readFileSync(process.argv[2], "utf8")) : await (await get(SRC)).json();
const version = (await (await get("https://repoe-fork.github.io/poe2/version.txt")).text()).trim().split(".").slice(0, 3).join(".");
const { emotions, list: old } = JSON.parse(readFileSync(out, "utf8"));
const known = new Set(emotions.map((e) => e.short));
/** "ConcentratedLiquidIsolation" → "Isolation" */
const short = (id) => { const s = id.split("Liquid").pop(); if (!known.has(s)) throw new Error(`emotion lạ: ${id}`); return s; };
/** "[Trap|Traps]" → "Traps"; mỗi dòng một câu, bỏ dấu chấm đầu dòng. */
const lines = (stats) => stats.flatMap((s) => s.replace(/\[[^\]|]*\|([^\]]*)\]/g, "$1").replace(/[[\]]/g, "").split("\n")).map((s) => s.replace(/^\s*•\s*/, "").trim()).filter(Boolean);

const list = Object.values(tree.nodes)
  .filter((n) => n.recipe?.length === 3)
  .map((n) => ({ name: n.name, nodeId: n.skill, recipe: n.recipe.map(short), stats: lines(n.stats) }))
  .sort((a, b) => a.name.localeCompare(b.name) || a.nodeId - b.nodeId);
if (list.length < old.length * 0.9) throw new Error(`cây bất thường: ${list.length} công thức, trước đó ${old.length}`);

writeFileSync(out, JSON.stringify({ source: "https://github.com/grindinggear/poe2-skilltree-export", version, emotions, list }, null, 1) + "\n", "utf8");
const was = new Map(old.map((x) => [x.nodeId, JSON.stringify(x)]));
const diff = list.filter((x) => was.get(x.nodeId) !== JSON.stringify(x)).map((x) => x.name);
console.log(`anoints.json ${version}: ${list.length} công thức, ${diff.length} mục đổi: ${diff.join(", ")}`);
