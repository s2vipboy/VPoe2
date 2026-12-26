import { test } from "node:test";
import assert from "node:assert/strict";
import { filterEffects } from "../src/effects.ts";

const rune = (name, ex, groups, level = 0) => ({ kind: "Rune", name, base: null, level, ex, listings: null, source: null, effects: groups.map(([slot, ...lines]) => ({ slot, lines })) });
const uniq = (name, ex, groups, level = 10) => ({ ...rune(name, ex, groups, level), kind: "Unique", base: "Base" });
const items = [
  rune("A", 5, [["Armour", "+10% to Fire Resistance"], ["Martial Weapon", "Adds 4 to 6 Fire Damage"]]),
  rune("B", 1, [["All Equipment", "+8% to Fire Resistance"]], 40),
  rune("C", null, [["Helmet", "+6% to Fire Resistance"]]),
  rune("D", 9, [["Wand or Staff", "Gain 12% of Damage as Extra Fire Damage"]]),
  uniq("U", 20, [["Ring"], ["choice", "+(2–4)% to Fire Resistance"]]),
  uniq("V", 2, [["Mace", "Adds 1 to 2 Cold Damage"]]),
];
const base = { q: "", kind: "augment", slot: "", maxEx: null, maxLevel: null };
const names = (q, tr) => filterEffects(items, { ...base, ...q }, tr).hits.map((h) => h.item.name);

test("không gõ gì: tất cả, giá cao trước, chưa giá sau cùng", () => {
  assert.deepEqual(names({}), ["D", "A", "B", "C"]);
  assert.deepEqual(names({ kind: "unique" }), ["U", "V"]);
});

test("mọi từ phải nằm trong cùng một dòng; có gõ thì rẻ trước", () => {
  assert.deepEqual(names({ q: "FIRE resist" }), ["B", "A", "C"]);
  assert.deepEqual(names({ q: "adds resistance" }), []);
  const [hit] = filterEffects(items, { ...base, q: "adds fire" }).hits;
  assert.deepEqual(hit.groups.map((g) => g.lines.map((l) => l.hit)), [[false], [true]]);
});

test("tiếng Việt không dấu qua hàm dịch, khoảng roll thành #", () => {
  const tr = (l) => (l === "+#% to Fire Resistance" ? "+#% kháng Lửa" : /Fire Resistance/.test(l) ? "kháng Lửa" : null);
  assert.deepEqual(names({ q: "khang lua" }, tr), ["B", "A", "C"]);
  assert.deepEqual(names({ q: "kháng lửa", kind: "unique" }, tr), ["U"]);
});

test("lọc ô đồ, level, giá", () => {
  assert.deepEqual(names({ slot: "weapon" }), ["A", "B"]);
  assert.deepEqual(names({ slot: "caster" }), ["D", "B"]);
  assert.deepEqual(names({ slot: "helmet" }), ["A", "B", "C"]);
  assert.deepEqual(names({ q: "fire", slot: "weapon" }), ["B", "A"]);
  assert.deepEqual(names({ kind: "unique", slot: "weapon" }), ["V"]);
  assert.deepEqual(names({ maxLevel: 10 }), ["D", "A", "C"]);
  const r = filterEffects(items, { ...base, maxEx: 5 });
  assert.deepEqual([r.hits.map((h) => h.item.name), r.unpriced], [["A", "B"], 1]);
});
