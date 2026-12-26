// Kiểm bàn craft với pob2 thật: mọi orb, essence, bone trên vài món (tên giả), món viết ra phải đọc lại đúng.
// node scripts/bench-check.mjs   (không cần daemon, khoảng nửa phút; chạy lại khi pob2 có patch mới)
import { execFile } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ask, blank, blocked, bonesFor, essencesFor, ORBS, plan, removable, toText, upgraded } from "../src/craft/bench.ts";
const P = process.env.POB2_EXE ?? join(process.env.LOCALAPPDATA, "pob4agents2/bin/pob2.exe"), dir = mkdtempSync(join(tmpdir(), "bench-"));
let n = 0;
const file = (t) => { const f = join(dir, `${n++}.txt`); writeFileSync(f, t); return f; };
const run = (...a) => new Promise((r) => execFile(P, [...a, "--json"], { env: { ...process.env, POB2_LANG: "en" }, maxBuffer: 5e7 }, (_, out) => { try { r(JSON.parse(out)); } catch { r({ ok: false, error: String(out).slice(0, 200) }); } }));
const read = async (it) => { const v = await run("craft", "inspect", "--file", file(toText(it))); return [["prefixes", true], ["suffixes", false]].flatMap(([k, prefix]) => (v[k] ?? []).map((m) => ({ text: m.rawText, prefix, family: m.familyId, tier: m.displayTier, level: m.requiredLevel, fractured: m.fractured, desecrated: m.isDesecrated, crafted: m.isCrafted, resolved: m.resolved }))); };
const look = async (q) => { const v = await run("craft", "odds", "--base", q.item.base, "--ilvl", String(q.item.ilvl), "--file", file(toText(q.item)), "--lever", q.lever, ...q.omens.flatMap((o) => ["--omen", o]), "--outcomes"); if (!v.ok) throw new Error(v.error); return v.outcomes; };
/** Thêm dần mod bằng Exalted tới khi đủ. */
async function grow(cls, base, k) {
  let it = { ...blank(cls, base, 81), rarity: "Rare", name: "Bench Test" };
  for (let i = 0; i < k; i++) { const o = (await look({ item: it, lever: "Exalted Orb", omens: [] })).filter((x) => x.slot === (i % 2 ? "suffix" : "prefix")); const x = o[(i * 5) % o.length], t = x.tiers[0]; it = { ...it, mods: [...it.mods, { text: t.statText, prefix: x.slot === "prefix", family: x.familyId, tier: t.displayTier, level: t.ilvlReq }] }; }
  return it;
}
const bad = []; let ok = 0;
const BASES = [["Gloves", "Utility Wraps"], ["Rings", "Sapphire Ring"], ["Two Hand Maces", "Felled Greatclub"], ["Amulets", "Gold Amulet"], ["Jewels", "Ruby"]];
const items = (await Promise.all(BASES.map(async ([c, b]) => { const max = c === "Jewels" ? 2 : 3; const some = { ...(await grow(c, b, max)), maxPrefixes: max, maxSuffixes: max }; return [{ ...blank(c, b, 81), maxPrefixes: max, maxSuffixes: max }, { ...some, rarity: "Magic", mods: some.mods.slice(0, 1) }, some]; }))).flat();
const jobs = items.flatMap((it) => [...ORBS, ...essencesFor(it.itemClass), ...bonesFor(it.itemClass)].filter((m) => !blocked(it, m)).map((m) => [it, m]));
await Promise.all(Array.from({ length: 6 }, async () => {
  for (let j; (j = jobs.shift()); ) {
    const [it, m] = j, name = `${it.base} ${it.rarity} ${it.mods.length} mod, ${m.id}`;
    try {
      const p = plan(it, m, []);
      if (!p.add) { ok++; continue; }
      let side;
      if (m.kind === "perfect") side = (await look(ask(it, m, [], false)))[0]?.slot === "prefix";
      if (m.kind === "perfect" && side !== m.prefix) throw new Error(`bảng essence ghi ${m.prefix ? "Prefix" : "Suffix"}, pob2 ra bên kia`);
      const drop = p.drop ? [...removable(it, m, [], side).keys()][0] : -1;
      const rest = { ...it, mods: it.mods.filter((_, i) => i !== drop) };
      const q = ask(m.kind === "perfect" ? it : rest, m, [], true), outs = await look(q);
      if (!outs.length) throw new Error("không có mod nào ra được");
      const o = outs[Math.floor(outs.length / 2)], t = o.tiers[0], up = m.kind === "alchemy" ? q.item : upgraded(rest, m);
      const next = { ...up, name: "Bench Test", mods: [...(m.kind === "alchemy" ? [] : up.mods), { text: t.statText, prefix: o.slot === "prefix", family: o.familyId, tier: t.displayTier, level: t.ilvlReq, desecrated: m.kind === "bone", crafted: o.sourcePool === "perfect_essence" }] };
      const back = await read(next);
      if (back.length !== next.mods.length) throw new Error(`viết ${next.mods.length} mod, pob2 đọc ${back.length}: ${t.statText}`);
      ok++;
    } catch (e) { bad.push(`${name}: ${e.message}`); }
  }
}));
rmSync(dir, { recursive: true, force: true });
console.log(`${ok} đạt, ${bad.length} lỗi`); if (bad.length) { console.log([...new Set(bad)].slice(0, 60).join("\n")); process.exitCode = 1; }
