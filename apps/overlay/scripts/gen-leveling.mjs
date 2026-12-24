// Sinh src/data/leveling-guide.json từ hướng dẫn leveling của Exile-UI (MIT © 2022 Lailloken)
// và gán mã vùng (id) cho src/data/campaign.json.
// Chạy: npm run gen:leveling   (đổi nguồn: EXILE_UI_DIR=<thư mục exile-ui>)
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const here = dirname(fileURLToPath(import.meta.url));
const SRC_DIR = process.env.EXILE_UI_DIR ?? join(here, "../../../../ref/exile-ui");
const DATA = join(SRC_DIR, "data", "english");
const OUT = join(here, "..", "src", "data", "leveling-guide.json");
const CAMPAIGN = join(here, "..", "src", "data", "campaign.json");

const LICENSE = `MIT License

Copyright (c) 2022 Lailloken

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`;

const guide = JSON.parse(readFileSync(join(DATA, "[leveltracker] default guide 2.json"), "utf8"));
const areasRaw = JSON.parse(readFileSync(join(DATA, "[leveltracker] areas 2.json"), "utf8"));

const SMALL = new Set(["of", "the", "in", "to", "and"]);
const titleCase = (s) =>
  s.split(" ").map((w, i) => (i > 0 && SMALL.has(w) ? w : w.charAt(0).toUpperCase() + w.slice(1))).join(" ");

// areas: id -> {name, level}
const areas = {};
for (const act of areasRaw) {
  for (const a of act) areas[a.id.toLowerCase()] = { name: titleCase(a.name), level: a.lvl ?? null };
}

const unknownTags = new Map();
const noteTag = (t) => unknownTags.set(t, (unknownTags.get(t) ?? 0) + 1);

const AREA_RE = /areaid([a-z0-9_]+)(?:\s*(?:\(img:[^)]*\)\s*)*;;\s*([^|]*))?/gi;
const lastAreaId = (lines) => {
  let last = null;
  for (const l of lines) for (const m of l.matchAll(AREA_RE)) last = m[1].toLowerCase();
  return last;
};

function parseLine(raw) {
  if (/^\s*<guide_is_ready/i.test(raw)) return null;
  let s = raw.replace(/^(\s*\(color:[^)]*\))+/i, "").trim();
  let kind = "step";
  if (/^optional:/i.test(s)) { kind = "optional"; s = s.replace(/^optional:\s*/i, ""); }
  else if (/^\(hint\)/i.test(s)) { kind = "hint"; s = s.replace(/^\(hint\)/i, ""); }
  else if (/^leaguestart:/i.test(s)) { kind = "league"; s = s.replace(/^leaguestart:\s*(optional:\s*)?/i, ""); }
  else if (/info:/i.test(s)) { kind = "info"; s = s.replace(/info:\s*/i, ""); }
  else if (/^twinkrun:/i.test(s)) { s = s.replace(/^twinkrun:\s*/i, ""); }
  if (kind === "hint") s = s.replace(/^[\s_]*-?\s*/, "");

  const parts = [];
  const pushText = (v) => {
    v = v.replace(/_/g, " ").replace(/<([^>]*)>/g, "($1)");
    for (const m of v.matchAll(/\(([a-z_]+)(?::[^)]*)?\)/gi)) noteTag(m[1].toLowerCase());
    if (v === "") return;
    const last = parts[parts.length - 1];
    if (last && last.t === "text") last.v += v;
    else parts.push({ t: "text", v });
  };
  const TOK = /\(img:([^)]+)\)|areaid([a-z0-9_]+)(?:\s*(?:\(img:[^)]*\)\s*)*;;\s*([^|]*))?|\(quest:((?:[^()]|\([^)]*\))+)\)|\(color:[^)]*\)|\|\|/gi;
  let pos = 0;
  for (const m of s.matchAll(TOK)) {
    pushText(s.slice(pos, m.index));
    pos = m.index + m[0].length;
    if (m[1] != null) parts.push({ t: "icon", v: m[1].trim().toLowerCase() });
    else if (m[2] != null) {
      const id = m[2].toLowerCase();
      const name = areas[id]?.name ?? (m[3] ? titleCase(m[3].replace(/_/g, " ").trim()) : id);
      parts.push({ t: "area", id, name });
    } else if (m[4] != null) parts.push({ t: "quest", v: m[4].replace(/_/g, " ").trim() });
    else if (m[0] === "||") parts.push({ t: "text", v: " · " });
    // (color:…) bỏ
  }
  pushText(s.slice(pos));
  // gộp text liền nhau (do " · " tách riêng) rồi chuẩn hoá khoảng trắng
  const merged = [];
  for (const p of parts) {
    const last = merged[merged.length - 1];
    if (p.t === "text" && last?.t === "text") last.v += p.v;
    else merged.push({ ...p });
  }
  for (const p of merged) if (p.t === "text") p.v = p.v.replace(/\s{2,}/g, " ");
  if (merged[0]?.t === "text") merged[0].v = merged[0].v.replace(/^\s+/, "");
  const lastP = merged[merged.length - 1];
  if (lastP?.t === "text") lastP.v = lastP.v.replace(/\s+$/, "");
  const first = merged.find((p) => p.t === "text");
  if (merged[0] === first && first) first.v = first.v.charAt(0).toUpperCase() + first.v.slice(1);
  for (const p of merged) if (p.t === "text") p.v = p.v.replace(/([.:]) ([a-z])/g, (_, a, b) => `${a} ${b.toUpperCase()}`);
  const cleaned = merged.filter((p) => p.t !== "text" || p.v !== "");
  if (!cleaned.length) return null;
  return { kind, parts: cleaned };
}

// --- trang + gán vùng ---
const pages = [];
let prevArea = null; // vùng dòng cuối trang trước dẫn tới (giữ lại nếu trang không đổi vùng)
guide.forEach((actPages, ai) => {
  actPages.forEach((pg, pi) => {
    const lines = Array.isArray(pg) ? pg : pg.lines;
    let areaId;
    if (ai === 0 && pi === 0) areaId = "g1_1";
    else areaId = prevArea;
    const outLines = lines.map(parseLine).filter(Boolean);
    pages.push({ act: ai + 1, index: pi, areaId: areaId ?? null, lines: outLines });
    const last = lastAreaId(lines);
    if (last) prevArea = last;
  });
});

const noArea = pages.filter((p) => !p.areaId).length;
const lineCount = pages.reduce((n, p) => n + p.lines.length, 0);
console.log(`Trang: ${pages.length} (${guide.map((a) => a.length).join("+")}), dòng: ${lineCount}`);
console.log(`Trang không gán được vùng: ${noArea}; có vùng: ${((100 * (pages.length - noArea)) / pages.length).toFixed(1)}%`);
const unknownAreas = [...new Set(pages.map((p) => p.areaId).filter((id) => id && !areas[id]))];
if (unknownAreas.length) console.log("areaId không có trong areas 2.json:", unknownAreas.join(", "));
console.log("Tag lạ (còn lại trong text):", [...unknownTags].map(([k, v]) => `${k}×${v}`).join(", ") || "(không)");

assert.ok(pages.length >= 50, `chỉ ${pages.length} trang`);
assert.ok((pages.length - noArea) / pages.length >= 0.8, "dưới 80% trang có areaId");
assert.equal(pages[0].areaId, "g1_1");
assert.equal(pages[0].act, 1);

mkdirSync(dirname(OUT), { recursive: true });
writeFileSync(
  OUT,
  JSON.stringify({
    source: "Exile-UI data/english/[leveltracker] default guide 2.json + areas 2.json",
    license: LICENSE,
    generatedAt: new Date().toISOString(),
    areas,
    pages,
  }) + "\n",
  "utf8",
);
console.log("Ghi", OUT);

// --- gán id cho campaign.json ---
const norm = (s) =>
  s.toLowerCase().replace(/\./g, "").replace(/harbour/g, "harbor").replace(/saviour/g, "savior").replace(/\b(the|of)\b/g, " ").replace(/[^a-z0-9 ]/g, "").replace(/\s+/g, " ").trim();
const wordPrefix = (a, c) => {
  const aw = a.split(" "), cw = c.split(" ");
  return aw.length <= cw.length && aw.every((w, i) => cw[i].startsWith(w));
};
const campText = readFileSync(CAMPAIGN, "utf8");
const camp = JSON.parse(campText);
const indent = campText.match(/\n( +)"/)?.[1].length ?? 2;
const endsNl = campText.endsWith("\n");
let assigned = 0;
const unmatched = [];
camp.acts.forEach((act, ai) => {
  const list = areasRaw[ai] ?? [];
  for (const area of act.areas) {
    const cn = norm(area.name);
    const ids = new Set();
    for (const a of list) {
      const an = norm(a.name);
      const abbr = a.name.includes(".");
      if (an === cn || (abbr && an.length >= 3 && wordPrefix(an, cn))) ids.add(a.id);
    }
    if (ids.size === 1) { area.id = [...ids][0].toUpperCase() === [...ids][0] ? [...ids][0] : [...ids][0].toUpperCase(); assigned++; }
    else unmatched.push(`Act ${act.act}: ${area.name}${ids.size > 1 ? ` (nhiều khớp: ${[...ids].join(",")})` : ""}`);
  }
});
const total = camp.acts.reduce((n, a) => n + a.areas.length, 0);
console.log(`Campaign: gán id ${assigned}/${total}; không khớp ${unmatched.length}:`);
for (const u of unmatched) console.log("  - " + u);
writeFileSync(CAMPAIGN, JSON.stringify(camp, null, indent) + (endsNl ? "\n" : ""), "utf8");
