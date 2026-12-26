// SPDX-License-Identifier: GPL-3.0-or-later
// Tạo public/third-party.txt: giấy phép của dữ liệu, mã tham khảo, gói npm và crate đi kèm bản phát hành.
// App hiện file này ở Cài đặt → Bản quyền. Chạy lại khi thêm thư viện hoặc trước khi phát hành: npm run gen:notices
import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const app = join(dirname(fileURLToPath(import.meta.url)), "..");
const REPOS = [
  ["Exile-UI", "Lailloken/Exile-UI", "LICENSE.md"],
  ["Exiled Exchange 2", "Kvan7/Exiled-Exchange-2", "LICENSE"],
  ["Path of Building PoE2", "PathOfBuildingCommunity/PathOfBuilding-PoE2", "LICENSE.md"],
  ["PoE2 AI Overlay", "elendil98/PoE2-AI-Overlay", "LICENSE"],
  ["NeverSink Filter for PoE2", "NeverSinkDev/NeverSink-Filter-for-PoE2", "LICENSE"],
  ["RePoE (repoe-fork)", "repoe-fork/poe2", "LICENSE.txt"],
  ["Tabler Icons", "tabler/tabler-icons", "LICENSE"],
];
/** nội dung giấy phép → những thứ dùng nó */
const texts = new Map();
const plain = (t) => t.replace(/\r/g, "").replace(/[ \t]+$/gm, "").trim();
const add = (name, text) => {
  const t = plain(text);
  const key = t.replace(/\s+/g, " ").toLowerCase();
  if (!texts.has(key)) texts.set(key, { t, names: [] });
  texts.get(key).names.push(name);
};
const licenseIn = (dir) => {
  const f = readdirSync(dir).filter((n) => /^(licen[cs]e|copying|unlicense)/i.test(n)).sort((a, b) => /mit/i.test(b) - /mit/i.test(a))[0];
  try { return f ? readFileSync(join(dir, f), "utf8") : null; } catch { return null; }
};

for (const [name, repo, file] of REPOS) {
  const r = await fetch(`https://raw.githubusercontent.com/${repo}/HEAD/${file}`);
  if (!r.ok) throw new Error(`${repo}/${file}: HTTP ${r.status}`);
  add(name, await r.text());
}
add("Gontserrat (font, src/assets/fonts)", readFileSync(join(app, "src/assets/fonts/OFL.txt"), "utf8"));
add("PoE2 Wiki (game mechanics, new items and Atlas node choices; files public/wiki/poe2wiki.json, public/atlas-tree/choices.json, src/data/mechanics-vi.json)", `Text from PoE2 Wiki, https://www.poe2wiki.net, by its contributors.
Licensed under Creative Commons Attribution-NonCommercial-ShareAlike 3.0 Unported (CC BY-NC-SA 3.0):
https://creativecommons.org/licenses/by-nc-sa/3.0/
Changes: shortened, wiki markup removed, translated to Vietnamese.
These data files keep this licence and are not covered by VPoe2's GPL-3.0-or-later.`);
for (const p of ["vue", "@tauri-apps/api"]) {
  const dir = join(app, "node_modules", p);
  add(`${p} ${JSON.parse(readFileSync(join(dir, "package.json"), "utf8")).version} (npm)`, licenseIn(dir) ?? "MIT OR Apache-2.0");
}

const meta = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-pc-windows-gnu"], { cwd: app, maxBuffer: 1 << 28 }).toString());
// Chỉ thứ nằm trong app: đi theo phụ thuộc thường, bỏ dev và build.
const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
const seen = new Set();
const walk = (id) => {
  if (seen.has(id)) return;
  seen.add(id);
  for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) walk(d.pkg);
};
walk(meta.packages.find((p) => p.name === "poe2-overlay").id);
const missing = [];
for (const p of meta.packages.filter((p) => seen.has(p.id) && p.source).sort((a, b) => a.name.localeCompare(b.name))) {
  const label = `${p.name} ${p.version} (${p.license ?? "?"})`;
  const t = licenseIn(dirname(p.manifest_path));
  if (t) add(label, t);
  else missing.push(`${label} ${p.repository ?? ""}`);
}

const line = "=".repeat(78);
const out = [
  "THIRD-PARTY NOTICES",
  "",
  "VPoe2 is licensed under GPL-3.0-or-later. It includes or builds on the works below.",
  "Path of Exile 2 names, images and game data are the property of Grinding Gear Games.",
  "VPoe2 is not affiliated with or endorsed by Grinding Gear Games.",
  ...[...texts.values()].flatMap(({ t, names }) => ["", line, ...names, line, "", t]),
  ...(missing.length ? ["", line, "Packages without a licence file in their published source (SPDX licence and repository):", ...missing, line] : []),
  "",
].join("\n");
writeFileSync(join(app, "public", "third-party.txt"), out);
console.log(`${texts.size} giấy phép, ${seen.size} crate, ${missing.length} thiếu file, ${(out.length / 1024).toFixed(0)} KB`);
