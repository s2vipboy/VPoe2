// Tải danh sách Boon/Affliction (Trial of the Sekhemas) và Modifier (Trial of Chaos) từ poe2db.tw vào public/atlas/trials.json.
// Chỉ là chữ của game; đánh giá nên lấy/nên tránh nằm riêng ở src/data/trial-ratings.json do dự án tự viết.
// Chạy: node scripts/fetch-trials.mjs   (thư mục public/atlas bị gitignore)
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const OUT = join(dirname(fileURLToPath(import.meta.url)), "..", "public", "atlas");
const PAGES = { sekhemas: "https://poe2db.tw/us/Trial_of_the_Sekhemas", chaos: "https://poe2db.tw/us/The_Trial_of_Chaos" };

async function page(key) {
  const local = process.env[`TRIAL_${key.toUpperCase()}_HTML`];
  if (local && existsSync(local)) return readFileSync(local, "utf8");
  const r = await fetch(PAGES[key], { headers: { "User-Agent": "poe2-build-advisor-overlay" } });
  if (!r.ok) throw new Error(`${PAGES[key]}: HTTP ${r.status}`);
  return r.text();
}

const ENT = { amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'", apos: "'", nbsp: " ", mdash: "–", ndash: "–" };
const text = (h) => h.replace(/<br\s*\/?>/g, "\n").replace(/<[^>]+>/g, "").replace(/&([a-z#0-9]+);/g, (m, k) => ENT[k] ?? m)
  .split("\n").map((l) => l.trim()).filter(Boolean).join("\n");

/** Các ô <div class="col">…</div> trong bảng có tiêu đề `title`. */
function cards(html, title) {
  const re = new RegExp(`<h5 class="card-header">\\s*${title} /(\\d+)`);
  const m = re.exec(html);
  if (!m) throw new Error(`không thấy bảng ${title}`);
  const end = html.indexOf('<h5 class="card-header">', m.index + 10);
  const part = html.slice(m.index, end < 0 ? undefined : end);
  return { expect: Number(m[1]), list: part.split('<div class="col">').slice(1) };
}
const body = (c) => c.slice(c.indexOf('flex-grow-1 ms-2">') + 'flex-grow-1 ms-2">'.length);
const mods = (c) => [...c.matchAll(/<div class="(?:explicitMod|implicitMod)">([\s\S]*?)<\/div>/g)].map((m) => text(m[1])).filter(Boolean);

function sekhema(html, title) {
  const { expect, list } = cards(html, title);
  const out = list.map((c) => {
    const b = body(c);
    const name = text(b.slice(0, b.indexOf("<div")));
    const group = text(/<div>([\s\S]*?)<\/div>/.exec(b)?.[1] ?? "");
    return { name, group, stats: mods(b) };
  }).filter((x) => x.name);
  if (out.length !== expect) throw new Error(`${title}: đọc được ${out.length}/${expect}`);
  return out;
}

function chaosMods(html) {
  const { expect, list } = cards(html, "Modifiers");
  const out = list.map((c) => {
    const b = body(c);
    return { name: text(/<a [^>]*>([\s\S]*?)<\/a>/.exec(b)?.[1] ?? ""), tier: Number(/Tier: <span[^>]*>(\d+)/.exec(b)?.[1] ?? 0), stats: mods(b) };
  }).filter((x) => x.name);
  if (out.length !== expect) throw new Error(`Chaos: đọc được ${out.length}/${expect}`);
  return out;
}

mkdirSync(OUT, { recursive: true });
const [s, c] = await Promise.all([page("sekhemas"), page("chaos")]);
const data = {
  source: PAGES, fetchedAt: new Date().toISOString(),
  sekhemas: { boons: sekhema(s, "Boon"), afflictions: sekhema(s, "Affliction") },
  chaos: { modifiers: chaosMods(c) },
};
writeFileSync(join(OUT, "trials.json"), JSON.stringify(data));
console.log(`trials.json: ${data.sekhemas.boons.length} boon, ${data.sekhemas.afflictions.length} affliction, ${data.chaos.modifiers.length} modifier`);
