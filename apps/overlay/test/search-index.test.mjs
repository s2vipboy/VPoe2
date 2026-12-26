// Chỉ mục tìm nhanh trên dữ liệu thật; phần dữ liệu tạo riêng (public/) thiếu thì bỏ các câu cần nó.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { buildEntries, find } from "../src/search/index.ts";

const json = (p) => { const u = new URL(`../${p}`, import.meta.url); return existsSync(u) ? JSON.parse(readFileSync(u, "utf8")) : null; };
const eg = (n) => json(`src/data/endgame/${n}.json`);
const wiki = json("public/wiki/wiki.json"), more = json("public/wiki/poe2wiki.json"), tree = json("public/tree/tree.json"), atlas = json("public/atlas-tree/atlas.json");
const entries = buildEntries({
  facts: json("src/data/facts-vi.json"), wiki: [...(wiki?.items ?? []), ...(more?.items ?? [])], wikiVi: json("src/data/wiki-vi.json").items, mechanicsVi: json("src/data/mechanics-vi.json").items,
  bosses: eg("bosses"), farms: eg("farms"), progress: eg("progress"), maps: eg("maps"), trials: eg("trials"), ratings: eg("trial-ratings"),
  plans: eg("atlas-plans"), trialMods: json("public/atlas/trials.json"), campaign: json("src/data/campaign.json"), gems: json("src/data/gems.json").gems, tree, atlas,
});
const titles = (q) => find(entries, q).map((h) => h.title);

test("mỗi mục có tên, loại và id riêng", () => {
  const ids = entries.map((e) => e.item.id);
  const dup = ids.filter((x, i) => ids.indexOf(x) !== i);
  assert.deepEqual(dup.slice(0, 5), []);
  assert.ok(entries.every((e) => e.name && e.item.kind));
});

test("câu hỏi hay gặp ra đúng mục", () => {
  assert.ok(titles("arbiter").slice(0, 2).every((t) => /Arbiter/.test(t)));
  assert.equal(titles("khang toi da").some((t) => /kháng/i.test(t)), true);
  assert.equal(titles("phim tat")[0], "Đổi phím tắt");
  assert.equal(titles("clearfell")[0], "Clearfell");
  assert.match(titles("lấy spirit ở đâu")[0], /Spirit/); // bỏ từ đệm
  assert.deepEqual(titles("qwxzv"), []);
});

test("currency và boss trước, có tiếng Việt", { skip: !wiki }, () => {
  const h = find(entries, "chaos orb")[0];
  assert.deepEqual([h.title, h.price], ["Chaos Orb", "Chaos Orb"]);
  assert.match(h.line, /mod/);
  assert.match(titles("anulment")[0], /Annulment/);
});

test("PoE2 Wiki: cơ chế có bản dịch và mở được bài gốc, unique 1.0 có mặt", { skip: !more }, () => {
  const h = find(entries, "heavy stun").concat(find(entries, "stun")).find((x) => x.id === "mechanic:Stun");
  assert.ok(h && h.wiki === "Stun" && h.kind === "Cơ chế");
  assert.notEqual(h.line, more.items.find((i) => i.n === "Stun").d);
  assert.equal(titles("greentusk")[0], "Greentusk");
});

test("tìm dưới 30 ms", () => {
  find(entries, "warm up");
  const t = performance.now();
  for (let i = 0; i < 10; i++) find(entries, "tang damage lua");
  const ms = (performance.now() - t) / 10;
  assert.ok(ms < 30, `${ms.toFixed(1)} ms`);
});
