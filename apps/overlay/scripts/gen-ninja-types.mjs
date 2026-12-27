// SPDX-License-Identifier: GPL-3.0-or-later
// Tạo src-tauri/data/ninja-types.json: id món (trùng id chợ đổi GGG) → type của poe.ninja.
// Chỉ ghi ánh xạ, không ghi giá. Chạy tay khi có patch/league mới: `npm run gen:ninja-types -- "<league>"`.
// Lịch sự: 15 lượt, cách nhau 2 giây.
// Món có trên chợ đổi mà poe.ninja chưa có giao dịch: lấy nhóm chung của group đó, để khi trang có giá thì app hỏi đúng chỗ.
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const TYPES = ["Currency", "Essences", "Runes", "Ritual", "SoulCores", "Fragments", "Abyss", "Delirium",
  "Expedition", "Verisium", "Idols", "UncutGems", "Breach", "Forgemarks", "LineageSupportGems"];
const UA = "poe2-build-advisor/gen-ninja-types";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function league() {
  const arg = process.argv[2];
  if (arg) return arg;
  const r = await fetch("https://poe.ninja/poe2/api/data/index-state", { headers: { "User-Agent": UA } });
  const j = await r.json();
  const l = (j.economyLeagues ?? []).find((x) => !x.hardcore && x.indexed);
  if (!l) throw new Error("Không tìm thấy league trên poe.ninja; truyền tên league làm tham số.");
  return l.name;
}

const lg = await league();
const ids = {}, names = {};
const found = [];
for (const t of TYPES) {
  await sleep(2000);
  const url = `https://poe.ninja/poe2/api/economy/exchange/current/overview?league=${encodeURIComponent(lg)}&type=${t}`;
  const r = await fetch(url, { headers: { "User-Agent": UA } });
  if (!r.ok) {
    console.warn(`${t}: HTTP ${r.status}, bỏ qua`);
    continue;
  }
  const j = await r.json();
  const items = j.items ?? [];
  for (const it of items) if (it.id && !(it.id in ids)) { ids[it.id] = t; names[it.id] = it.name; }
  if (items.length) found.push(t);
  console.log(`${t}: ${items.length}`);
}
const groups = {};
const { entries } = JSON.parse(readFileSync(new URL("../src-tauri/data/trade-static.json", import.meta.url), "utf8"));
for (const e of entries) if (ids[e.id]) (groups[e.group] ??= {})[ids[e.id]] = (groups[e.group][ids[e.id]] ?? 0) + 1;
for (const e of entries) {
  const top = Object.entries(groups[e.group] ?? {}).sort((a, b) => b[1] - a[1])[0];
  if (top) ids[e.id] ??= top[0];
}
// Món đổi được trong game mà danh mục trang chợ không có (Lineage Support Gem…): cần tên để tra ra id.
const listed = new Set(entries.map((e) => e.id));
const extra = Object.fromEntries(Object.entries(names).filter(([id, n]) => n && !listed.has(id)).map(([id, n]) => [n.toLowerCase(), id]).sort(([a], [b]) => a.localeCompare(b)));
const sorted = Object.fromEntries(Object.entries(ids).sort(([a], [b]) => a.localeCompare(b)));
const out = {
  source: "poe.ninja /poe2/api/economy/exchange/current/overview (id -> type, chỉ ánh xạ, không giá)",
  generatedAt: new Date().toISOString().slice(0, 10),
  league: lg,
  types: found,
  ids: sorted,
  names: extra,
};
const dest = fileURLToPath(new URL("../src-tauri/data/ninja-types.json", import.meta.url));
writeFileSync(dest, JSON.stringify(out, null, 0) + "\n");
console.log(`${Object.keys(sorted).length} id → ${dest}`);
