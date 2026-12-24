// Sinh src/data/map-mods.json từ bảng mẫu mod map của Exile-UI (MIT \u00a9 2022 Lailloken).
// Chạy: npm run gen:map-mods   (đổi nguồn: EXILE_UI_DIR=<thư mục exile-ui>)
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const SRC_DIR = process.env.EXILE_UI_DIR ?? join(here, "../../../../ref/exile-ui");
const SRC = join(SRC_DIR, "data", "english", "map-info 2.txt");
const OUT = join(here, "..", "src", "data", "map-mods.json");
const TYPES = new Set(["player", "monsters", "bosses", "area"]);

const mods = [];
let cur = null;
let skipSection = false;
const flush = () => { if (cur && cur.type && cur.text != null && cur.id) mods.push(cur); cur = null; };
for (const raw of readFileSync(SRC, "utf8").split(/\r?\n/)) {
  const line = raw.replace(/\t/g, " ").trim();
  if (!line || line.startsWith(";")) continue;
  const sec = line.match(/^\[(.*)\]/);
  if (sec) {
    flush();
    const name = sec[1].trim();
    skipSection = name === "mod types" || name === "unknown mod";
    cur = skipSection ? null : { pattern: name, type: "", text: null, id: "" };
    continue;
  }
  if (!cur) continue;
  const kv = line.match(/^(type|text|ID)\s*=\s*(.*)$/i);
  if (!kv) continue;
  const k = kv[1].toLowerCase(), v = kv[2].replace(/\s*;##.*$/, "").trim();
  if (k === "type") cur.type = TYPES.has(v) ? v : "";
  else if (k === "text") cur.text = v;
  else cur.id = v;
}
flush();
if (mods.length < 50) throw new Error(`chỉ đọc được ${mods.length} mẫu — định dạng đổi?`);
mkdirSync(dirname(OUT), { recursive: true });
writeFileSync(OUT, JSON.stringify({
  source: "Exile-UI data/english/map-info 2.txt",
  license: "MIT \u00a9 2022 Lailloken (Exile-UI)",
  generatedAt: new Date().toISOString(),
  mods,
}, null, 0).replace(/\},\{/g, "},\n{"));
console.log(`${mods.length} mẫu mod →`, OUT);

