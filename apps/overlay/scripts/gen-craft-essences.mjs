// Essence nào cho mod gì trên loại đồ nào: hỏi `pob2 craft odds` từng cặp. Tên essence từ Essence.lua của PoB2 (MIT).
// node scripts/gen-craft-essences.mjs  →  src/data/craft-essences.json   (chạy lại khi pob2 có patch mới)
import { execFile } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const ROOT = join(process.env.LOCALAPPDATA, "pob4agents2"), P = join(ROOT, "bin/pob2.exe");
const names = [...new Set([...readFileSync(join(ROOT, "engine/PoE2/Data/Essence.lua"), "utf8").matchAll(/name = "([^"]+)"/g)].map((m) => m[1]))];
/** Một base cho mỗi loại đồ (khoá như SLOTS trong freecraft.rs). */
const BASES = {
  Rings: "Sapphire Ring", Amulets: "Gold Amulet", Belts: "Heavy Belt", Helmets: "Rusted Greathelm", Body_Armours: "Rusted Cuirass", Gloves: "Stocky Mitts", Boots: "Rough Greaves",
  Shields: "Splintered Tower Shield", Foci: "Twig Focus", Quivers: "Broadhead Quiver", Bows: "Crude Bow", Crossbows: "Makeshift Crossbow", Wands: "Withered Wand", Staves: "Ashen Staff",
  Quarterstaves: "Wrapped Quarterstaff", Sceptres: "Rattling Sceptre", One_Hand_Maces: "Wooden Club", Two_Hand_Maces: "Felled Greatclub", Spears: "Hardwood Spear", Flails: "Splintered Flail",
  One_Hand_Swords: "Shortsword", Two_Hand_Swords: "Corroded Longsword", One_Hand_Axes: "Dull Hatchet", Two_Hand_Axes: "Splitting Greataxe", Daggers: "Glass Shank", Claws: "Crude Claw", Talismans: "Changeling Talisman",
};
const run = (...a) => new Promise((r) => execFile(P, a, { env: { ...process.env, POB2_LANG: "en" }, maxBuffer: 5e7 }, (_, out) => { try { r(JSON.parse(out)); } catch { r({ ok: false, error: "?" }); } }));
const jobs = names.flatMap((n) => Object.entries(BASES).map(([k, b]) => [n, k, b])), out = Object.fromEntries(names.map((n) => [n, {}])), bad = new Set();
let patch = "";
await Promise.all(Array.from({ length: 6 }, async () => {
  for (let j; (j = jobs.shift()); ) {
    const [n, k, b] = j, v = await run("craft", "odds", "--base", b, "--ilvl", n.startsWith("Lesser") ? "60" : "82", "--lever", n, "--outcomes", "--json");
    patch = v.patch ?? patch;
    const o = v.outcomes?.[0];
    if (o) out[n][k] = [o.slot === "prefix" ? "P" : "S", o.tiers[0].statText, o.sourcePool === "perfect_essence" ? 1 : 0];
    else if (!/no forced modifier/.test(v.error ?? "")) bad.add(`${/Unknown/.test(v.error) ? n : b}: ${v.error}`);
  }
}));
for (const n of names) if (!Object.keys(out[n]).length) delete out[n];
writeFileSync(new URL("../src/data/craft-essences.json", import.meta.url), JSON.stringify({ source: "pob2 craft odds; tên từ PathOfBuilding-PoE2 (MIT) Essence.lua", patch, checkedAt: new Date().toISOString().slice(0, 10), essences: out }, null, 1).replace(/\[\n\s+("[PS]"),\n\s+(".*"),\n\s+(\d)\n\s+\]/g, "[$1, $2, $3]") + "\n");
console.log(names.length, "essence,", Object.keys(out).length, "có dữ liệu"); console.log([...bad].slice(0, 40).join("\n"));
