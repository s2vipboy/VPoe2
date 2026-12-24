// Sinh src/data/anoints.json từ rune_instill_catalog.json.gz của pob2 (PathOfBuilding-PoE2, MIT).
// Dùng: node scripts/gen-anoints.mjs [đường-dẫn-catalog.json.gz]
import { readFileSync, writeFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const src =
  process.argv[2] ??
  join(process.env.LOCALAPPDATA ?? "", "pob4agents2", "bin", "assets", "ssot", "data", "rune_instill_catalog.json.gz");
const out = join(here, "..", "src", "data", "anoints.json");

const cat = JSON.parse(gunzipSync(readFileSync(src)).toString("utf8").replace(/^﻿/, ""));
const emotions = (cat.emotions ?? []).map((e) => ({
  short: e.short,
  name: e.live_name,
  legacy: e.legacy_name,
  tier: e.tier_level,
}));
const list = (cat.instills ?? [])
  .map((i) => ({ name: i.name, nodeId: i.node_id, recipe: i.recipe, stats: i.stats }))
  .sort((a, b) => a.name.localeCompare(b.name) || a.nodeId - b.nodeId);

if (list.length < 100 || emotions.length < 3) throw new Error(`catalog bất thường: ${list.length} anoint, ${emotions.length} emotion`);
const doc = { source: cat.source ?? "PathOfBuilding-PoE2 (MIT)", version: cat.version ?? "", emotions, list };
writeFileSync(out, JSON.stringify(doc, null, 1) + "\n", "utf8");
console.log(`anoints.json: ${list.length} anoint, ${emotions.length} emotion`);
