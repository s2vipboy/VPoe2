// Tạo public/wiki/poe2wiki.json cho ô tìm nhanh từ PoE2 Wiki: cơ chế game (đoạn mở đầu của bài) và món mà wiki.json chưa có.
// Chạy sau gen:wiki: npm run gen:poe2wiki   (~1 phút, tối đa 1 lượt mỗi giây)
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { api, cargo, LICENSE, plain, SOURCE } from "./poe2wiki.mjs";

const dir = join(dirname(fileURLToPath(import.meta.url)), "..", "public", "wiki");
const have = new Set(JSON.parse(readFileSync(join(dir, "wiki.json"), "utf8")).items.filter((i) => i.k !== "keyword").map((i) => i.n));

// ---- cơ chế: mọi bài trong nhóm "Game mechanics" và nhóm con ----
const SKIP = new Set(["Category:Removed mechanics", "Category:Loot containers", "Category:Crafting", "Category:Encounters", "Category:Pickups"]);
const pages = new Set();
let level = ["Category:Game mechanics"];
const seen = new Set(level);
for (let depth = 0; depth < 3 && level.length; depth++) {
  const next = [];
  for (const cat of level) {
    const j = await api({ action: "query", list: "categorymembers", cmtitle: cat, cmlimit: "500", cmnamespace: "0|14" });
    for (const m of j.query.categorymembers) {
      if (m.ns === 0) pages.add(m.title);
      else if (!SKIP.has(m.title) && !seen.has(m.title)) { seen.add(m.title); next.push(m.title); }
    }
  }
  level = next;
}
const items = [];
const list = [...pages].sort();
for (let i = 0; i < list.length; i += 20) {
  const j = await api({ action: "query", prop: "extracts|categories", exintro: "1", explaintext: "1", exlimit: "20", cllimit: "500", clcategories: "Category:Disambiguation pages|Category:Removed mechanics", titles: list.slice(i, i + 20).join("|") });
  for (const p of j.query.pages) {
    // Bài chỉ có một câu cụt hoặc chỉ là danh sách thì không giúp gì.
    let d = plain(p.extract).replace(/\n+/g, "\n");
    // Đoạn trích lẫn cả khung kỹ năng của wiki ("…Attack, MeleeTier: 1Level: (1-20)…"): cắt từ câu có nó.
    const box = d.search(/(Tier|Level|Cost): ?\(?\d/);
    if (box >= 0) d = d.slice(0, box).replace(/[^.\n]*$/, "").trim();
    if (!p.categories?.length && d.length >= 60 && !/:$/.test(d)) items.push({ k: "mechanic", n: p.title, t: "", d: d.length > 900 ? `${d.slice(0, 900).replace(/[^.]*$/, "").trim()}` : d });
  }
}

// ---- món wiki.json chưa có ----
const F = {
  name: "name", cls: "class", base: "base_item", rarity: "rarity", description: "description", help: "help_text",
  implicit: "implicit_stat_text", explicit: "explicit_stat_text", source: "drop_text", off: "removal_version",
};
const CLASS = { "Currency Item": "currency", Omen: "omen", "Map Fragment": "currency", "Vault Key": "currency", "Pinnacle Key": "currency", Augment: "rune" };
const rows = (await cargo("items", F, "is_in_game=1", "name")).map((r) => Object.fromEntries(Object.entries(r).map(([k, v]) => [k, plain(v)])));
const lines = (s) => s.split("\n").map((x) => x.trim()).filter(Boolean);
for (const r of rows) {
  const k = r.rarity === "Unique" ? "unique" : CLASS[r.cls];
  if (!k || !r.name || have.has(r.name)) continue;
  have.add(r.name);
  const x = k === "unique" ? [...lines(r.implicit), ...lines(r.explicit)] : [];
  if (r.source) x.push(`Nơi rơi: ${r.source.replace(/\n/g, " ")}`);
  const d = k === "unique" ? "" : r.description || r.help;
  if (!d && !x.length) continue;
  items.push({ k, n: r.name, t: k === "unique" ? r.base : r.cls, ...(d && { d }), ...(x.length && { x }), ...(r.off && { off: 1 }) });
}

const text = JSON.stringify({ source: `${SOURCE}, chữ rút gọn từ bài gốc`, license: LICENSE, fetchedAt: new Date().toISOString().slice(0, 10), items });
writeFileSync(join(dir, "poe2wiki.json"), text);
const count = {};
for (const i of items) count[i.k] = (count[i.k] ?? 0) + 1;
console.log(count, `${items.length} mục, ${(Buffer.byteLength(text) / 1024).toFixed(0)} KB`);
