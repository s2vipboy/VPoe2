// SPDX-License-Identifier: GPL-3.0-or-later
// Thêm đường dẫn ảnh vào src/data/gems.json (chạy sau gen-gems): `icon` = icon skill, `art` = ảnh viên gem.
// Nguồn: repoe-fork (https://repoe-fork.github.io/poe2/) skill_gems.json + base_items.json. Chỉ ghi ĐƯỜNG DẪN (bỏ đuôi .dds);
// ảnh © GGG, app tải .webp lúc cần và cache trên máy (lệnh gem_icon). Dùng: `npm run gen:gem-icons`.
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const BASE = "https://repoe-fork.github.io/poe2";
const UA = "poe2-build-advisor/gen-gem-icons";
const file = fileURLToPath(new URL("../src/data/gems.json", import.meta.url));

async function get(name) {
  const r = await fetch(`${BASE}/${name}`, { headers: { "User-Agent": UA } });
  if (!r.ok) throw new Error(`${name}: HTTP ${r.status}`);
  return r.json();
}

const strip = (p) => (typeof p === "string" && p ? p.replace(/\.dds$/i, "") : null);

const skillGems = await get("skill_gems.json");
await new Promise((r) => setTimeout(r, 1000));
const baseItems = await get("base_items.json");

const byName = new Map();
for (const [id, v] of Object.entries(skillGems)) {
  const n = v?.base_item?.display_name;
  if (n && !byName.has(n.toLowerCase())) byName.set(n.toLowerCase(), id);
}

const data = JSON.parse(readFileSync(file, "utf8"));
let icon = 0, art = 0, miss = [];
for (const [name, g] of Object.entries(data.gems)) {
  const id = skillGems[g.id] ? g.id : byName.get(name.toLowerCase());
  delete g.icon;
  delete g.art;
  if (!id) { miss.push(name); continue; }
  const i = strip(skillGems[id]?.icon_dds_file);
  const a = strip(baseItems[id]?.visual_identity?.dds_file);
  if (i) { g.icon = i; icon++; }
  if (a) { g.art = a; art++; }
}
data.iconSource = `${BASE} (đường dẫn; ảnh © Grinding Gear Games, tải lúc chạy)`;
writeFileSync(file, JSON.stringify(data));
console.log(`${Object.keys(data.gems).length} gem: icon ${icon}, art ${art}, thiếu ${miss.length}${miss.length ? " — " + miss.slice(0, 10).join(", ") : ""}`);
