// SPDX-License-Identifier: GPL-3.0-or-later
// Sinh src/data/item-art.json: tên base/unique → đường dẫn hình (bỏ "Art/2DItems/" và đuôi .dds) cho mọi món trong danh mục chợ.
// Nguồn: repoe-fork (https://repoe-fork.github.io/poe2/) base_items.json + uniques.json. Chỉ ghi ĐƯỜNG DẪN; hình © GGG,
// app tải .webp lúc cần và cache trên máy (lệnh gem_icon). Dùng: `npm run gen:item-art`.
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const BASE = "https://repoe-fork.github.io/poe2";
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
async function get(name) {
  const r = await fetch(`${BASE}/${name}`, { headers: { "User-Agent": "poe2-build-advisor/gen-item-art" } });
  if (!r.ok) throw new Error(`${name}: HTTP ${r.status}`);
  return Object.values(await r.json());
}
/** Khớp `icons::valid_path` của backend. */
const strip = (p) => /^Art\/2DItems\/([\w\-/]+)\.dds$/i.exec(p ?? "")?.[1] ?? null;

const [baseItems, uniqueItems] = await Promise.all([get("base_items.json"), get("uniques.json")]);
const baseArt = new Map(), uniqueArt = new Map();
// Trùng tên: ưu tiên bản đã phát hành, rồi bản đứng trước.
for (const v of [...baseItems].sort((a, b) => (b.release_state === "released") - (a.release_state === "released"))) {
  const p = strip(v.visual_identity?.dds_file);
  if (v.name && p && !baseArt.has(v.name)) baseArt.set(v.name, p);
}
for (const v of [...uniqueItems].sort((a, b) => !!a.is_alternate_art - !!b.is_alternate_art)) {
  const p = strip(v.visual_identity?.dds_file);
  if (v.name && p && !uniqueArt.has(v.name)) uniqueArt.set(v.name, p);
}

const bases = {}, uniques = {}, miss = [];
for (const [, type, name] of JSON.parse(readFileSync(at("../src-tauri/data/trade-items.json"), "utf8")).items) {
  const p = name ? uniqueArt.get(name) : baseArt.get(type);
  if (p) (name ? uniques : bases)[name ?? type] = p;
  else miss.push(name ?? type);
}
writeFileSync(at("../src/data/item-art.json"), JSON.stringify({ source: `${BASE} (đường dẫn; hình © Grinding Gear Games, tải lúc chạy)`, bases, uniques }));
console.log(`base ${Object.keys(bases).length}, unique ${Object.keys(uniques).length}, thiếu ${miss.length}: ${[...new Set(miss)].join(", ")}`);
