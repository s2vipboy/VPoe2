// Sinh src/data/stash-layouts.json: bố cục ô các tab kho đặc biệt, từ Exile-UI [stash-ninja] tabs 2.json (MIT © 2022 Lailloken).
// Quy tắc toạ độ theo modules/stash-ninja.ahk. Chạy: npm run gen:stash-layouts   (đổi nguồn: EXILE_UI_DIR=<thư mục exile-ui>)
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const SRC_DIR = process.env.EXILE_UI_DIR ?? join(here, "../../../../ref/exile-ui");
const SRC = join(SRC_DIR, "data", "global", "[stash-ninja] tabs 2.json");
const STATIC = join(here, "..", "src-tauri", "data", "trade-static.json");
const OUT = join(here, "..", "src", "data", "stash-layouts.json");
const H = 1440;
const PANEL_W = (H * 37) / 60;

// [div, gap] theo PoE2 (height = 1440)
const CFG = {
  abyss: [20, H / 90], breach: [20, H / 80], currency1: [20, H / 160], delirium: [20, (H * 7) / 480],
  essences: [24, H / 120], fragments: [20, H / 80], idols: [20, H / 80], ritual: [20, H / 160],
  runes1: [20, H / 180], runes2: [20, H / 80], expedition: [20, H / 80], soulcores: [20, H / 80],
};

const LOWER = new Set(["of", "the", "and", "a", "an", "in", "to", "for"]);
const titleCase = (s) =>
  s.toLowerCase().split(/(\s+)/).map((w, i, arr) => {
    if (!w.trim()) return w;
    const first = arr.slice(0, i).every((x) => !x.trim());
    return !first && LOWER.has(w) ? w : w.replace(/(^|[-'(])([a-z])/g, (_, a, b) => a + b.toUpperCase());
  }).join("");

const src = JSON.parse(readFileSync(SRC, "utf8"));
const known = new Map();
// So tên bỏ dấu nháy/khoảng trắng thừa: Exile-UI viết "jiquanis soul core", game "Jiquani's Soul Core".
const norm = (s) => String(s).toLowerCase().replace(/[^a-z0-9]+/g, "");
// Tên Exile-UI khác tên game 1.0.
const ALIAS = { "an audience the king": "an audience with the king" };
for (const e of JSON.parse(readFileSync(STATIC, "utf8")).entries) known.set(norm(e.text), e.text);

const tabs = {};
for (const [tab, list] of Object.entries(src)) {
  const cfg = CFG[tab];
  if (!cfg) { console.warn("bỏ qua tab lạ:", tab); continue; }
  const box = Math.round(H / cfg[0]);
  const gap = Math.round(cfg[1]);
  const cells = [];
  let px = 0, py = 0, miss = 0, maxX = 0, maxY = 0;
  for (const [x0, y0, raw, id] of list) {
    const step = /prime/i.test(raw) ? H / 12 : box;
    const x = x0 !== 0 ? x0 : px + step + gap;
    const y = y0 !== 0 ? y0 : py;
    px = x; py = y;
    // "tab_*" = nút chuyển tab con (Runes/Soul Cores/Idols dùng chung trang), không phải món: chỉ để nối toạ độ.
    if (/^tab_/i.test(raw)) continue;
    const hit = known.get(norm(ALIAS[raw.toLowerCase()] ?? raw));
    if (!hit) miss++;
    const name = hit ?? titleCase(raw);
    cells.push({ x: Math.round(x), y: Math.round(y), name, id });
    maxX = Math.max(maxX, x + box); maxY = Math.max(maxY, y + box);
  }
  if (maxX > PANEL_W) console.warn(`  [${tab}] vượt bề ngang: ${Math.round(maxX)} > ${Math.round(PANEL_W)}`);
  if (maxY > H + 5) console.warn(`  [${tab}] vượt chiều cao: ${Math.round(maxY)} > ${H}`);
  console.log(`${tab}: ${cells.length} ô, ${miss} không khớp trade-static, max ${Math.round(maxX)}x${Math.round(maxY)}`);
  tabs[tab] = { box, cells };
}
mkdirSync(dirname(OUT), { recursive: true });
writeFileSync(OUT, JSON.stringify({
  source: "Exile-UI [stash-ninja] tabs 2.json (MIT © Lailloken)",
  refHeight: H,
  panelWidth: PANEL_W,
  tabs,
}).replace(/\},\{/g, "},\n{"));
console.log("→", OUT);
