// SPDX-License-Identifier: GPL-3.0-or-later
// Tạo src-tauri/data/ninja-types.json: id món (trùng id chợ đổi GGG) → type của poe.ninja.
// Chỉ ghi ánh xạ, không ghi giá. Chạy tay khi có patch/league mới: `npm run gen:ninja-types -- "<league>"`.
// Lịch sự: 13 lượt, cách nhau 2 giây.
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const TYPES = ["Currency", "Essences", "Runes", "Ritual", "SoulCores", "Fragments", "Abyss", "Delirium",
  "Expedition", "Verisium", "Idols", "UncutGems", "Breach"];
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
const ids = {};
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
  for (const it of items) if (it.id && !(it.id in ids)) ids[it.id] = t;
  if (items.length) found.push(t);
  console.log(`${t}: ${items.length}`);
}
const sorted = Object.fromEntries(Object.entries(ids).sort(([a], [b]) => a.localeCompare(b)));
const out = {
  source: "poe.ninja /poe2/api/economy/exchange/current/overview (id -> type, chỉ ánh xạ, không giá)",
  generatedAt: new Date().toISOString().slice(0, 10),
  league: lg,
  types: found,
  ids: sorted,
};
const dest = fileURLToPath(new URL("../src-tauri/data/ninja-types.json", import.meta.url));
writeFileSync(dest, JSON.stringify(out, null, 0) + "\n");
console.log(`${Object.keys(sorted).length} id → ${dest}`);
