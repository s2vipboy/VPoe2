// Sinh src/data/gems.json từ Data/Gems.lua của PoB2 đã cài.
// Dùng: node scripts/gen-gems.mjs [đường-dẫn-Gems.lua]
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const src =
  process.argv[2] ?? join(process.env.LOCALAPPDATA ?? "", "pob4agents2", "engine", "PoE2", "Data", "Gems.lua");
const out = join(here, "..", "src", "data", "gems.json");

const lines = readFileSync(src, "utf8").split(/\r?\n/);
const entries = [];
let cur = null;
let inTags = false;
for (const line of lines) {
  if (!cur) {
    if (/^\t\["[^"]+"\] = \{\s*$/.test(line)) cur = { tags: {} };
    continue;
  }
  if (/^\t\},?\s*$/.test(line)) {
    entries.push(cur);
    cur = null;
    inTags = false;
    continue;
  }
  if (/^\t\ttags = \{/.test(line)) {
    inTags = true;
    continue;
  }
  if (inTags) {
    if (/^\t\t\},?\s*$/.test(line)) inTags = false;
    else {
      const m = line.match(/^\s*(\w+) = (true|false)/);
      if (m) cur.tags[m[1]] = m[2] === "true";
    }
    continue;
  }
  const m = line.match(/^\t\t(\w+) = (?:"((?:[^"\\]|\\.)*)"|(-?\d+(?:\.\d+)?)),?\s*$/);
  if (m) cur[m[1]] = m[2] !== undefined ? m[2].replace(/\\(.)/g, "$1") : Number(m[3]);
}

const gems = {};
let dupes = 0;
for (const e of entries) {
  if (!e.name) continue;
  if (gems[e.name]) {
    dupes++;
    continue;
  }
  const g = {
    id: e.gameId ?? "",
    type: e.gemType ?? "",
    tags: e.tagString ?? "",
    str: e.reqStr ?? 0,
    dex: e.reqDex ?? 0,
    int: e.reqInt ?? 0,
    tier: e.Tier ?? 0,
    support: !!e.tags.support,
    persistent: !!e.tags.persistent,
  };
  if (e.gemFamily) g.family = e.gemFamily;
  if (e.weaponRequirements) g.weapon = e.weaponRequirements;
  gems[e.name] = g;
}

mkdirSync(dirname(out), { recursive: true });
const json = JSON.stringify(
  { source: "PoB2 Data/Gems.lua (dữ liệu gem © Grinding Gear Games)", generatedAt: new Date().toISOString(), gems },
  null,
  0,
);
writeFileSync(out, json);
console.log(`${entries.length} mục, ${Object.keys(gems).length} gem, ${dupes} tên trùng, ${(json.length / 1024).toFixed(0)} KB -> ${out}`);
