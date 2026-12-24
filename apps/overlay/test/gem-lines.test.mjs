import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";
import { gemRows, pickLevel } from "../src/gemLines.ts";
import { lookupStat } from "../src/statViCore.ts";

const { entries } = JSON.parse(readFileSync(new URL("../src/data/stat-vi.json", import.meta.url), "utf8"));
const known = (s) => !!lookupStat(entries, s);
const lv = (level, requiredLevel) => ({ level, requiredLevel, cost: null, lines: [] });
const levels = [lv(1, 1), lv(2, 3), lv(3, 6)];

test("chọn level gem", () => {
  assert.equal(pickLevel(levels, { level: 2 }).level, 2);
  assert.equal(pickLevel(levels, { charLevel: 5 }).level, 2);
  assert.equal(pickLevel(levels, { level: 9 }).level, 3); // dữ liệu không có: giao diện báo rõ level đang hiện
  assert.equal(pickLevel(levels, {}).level, 3);
  assert.equal(pickLevel([], { level: 1 }), null);
});

test("tách nhãn phần của skill và hai câu dính nhau", () => {
  assert.deepEqual(gemRows("Support: Adds 5 to 10 Physical Damage", known), [{ part: "", text: "Adds 5 to 10 Physical Damage" }]);
  assert.deepEqual(gemRows("Cold-Infused: Adds 5 to 10 Physical Damage", known), [{ part: "Cold-Infused", text: "Adds 5 to 10 Physical Damage" }]);
  assert.deepEqual(gemRows("Adds 5 to 10 Physical Damage +50 to maximum Life", known).map((r) => r.text), ["Adds 5 to 10 Physical Damage", "+50 to maximum Life"]);
  assert.deepEqual(gemRows("Unknown line Here", known), [{ part: "", text: "Unknown line Here" }]);
});
