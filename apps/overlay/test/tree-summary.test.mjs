import { test } from "node:test";
import assert from "node:assert/strict";
import { treeSummary } from "../src/tree/summary.ts";

const n = (name, k, more = {}) => ({ n: name, k, x: 0, y: 0, out: [], i: `${name}.png`, ...more });
const tree = {
  classes: [{ index: 3, name: "A", ascendancies: [], op: { 5: 90 } }, { index: 4, name: "B", ascendancies: [] }],
  overrides: { 90: { n: "Đổi theo class", k: "notable", i: "o.png", s: ["x"] } },
  nodes: { 1: n("Zeta", "notable", { s: ["a\nb"] }), 2: n("Alpha", "notable"), 3: n("Iron Reflexes", "keystone"), 4: n("Của Titan", "notable", { a: "Warrior1" }), 5: n("Gốc", "normal"), 6: n("Nhỏ", "normal") },
};

test("tách keystone, notable, ascendancy; bỏ node nhỏ và id lạ", () => {
  const s = treeSummary(tree, { nodes: [1, 2, 2, 3, 4, 6, 999], classId: 4 });
  assert.deepEqual(s.keystones.map((x) => x.name), ["Iron Reflexes"]);
  assert.deepEqual(s.notables.map((x) => x.name), ["Alpha", "Zeta"]);
  assert.deepEqual(s.notables[1].stats, ["a", "b"]);
  assert.deepEqual(s.ascendancy.map((x) => x.name), ["Của Titan"]);
});

test("node đổi theo class lấy tên và loại của class đó", () => {
  assert.deepEqual(treeSummary(tree, { nodes: [5], classId: 3 }).notables.map((x) => [x.name, x.icon]), [["Đổi theo class", "o.png"]]);
  assert.equal(treeSummary(tree, { nodes: [5], classId: 4 }).notables.length, 0);
});
