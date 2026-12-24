import { test } from "node:test";
import assert from "node:assert/strict";
import { edgeSet, setByNode, sharedPoints } from "../src/tree/weaponSets.ts";

test("node nào thuộc set nấy, node chung không có trong map", () => {
  const m = setByNode({ weaponSets: [[1, 2], [], [30]] });
  assert.equal(m.get("1"), 1);
  assert.equal(m.get("30"), 3);
  assert.equal(m.get("99"), undefined);
  assert.equal(setByNode({}).size, 0);
  assert.equal(setByNode(null).size, 0);
});

test("cạnh nối node chung với set lấy màu của set; hai set khác nhau thì không nối", () => {
  assert.deepEqual(edgeSet(0, 0), { joined: true, ws: 0 });
  assert.deepEqual(edgeSet(0, 2), { joined: true, ws: 2 });
  assert.deepEqual(edgeSet(3, 3), { joined: true, ws: 3 });
  assert.equal(edgeSet(1, 2).joined, false);
});

test("ba set 31 node chỉ tốn 31 điểm", () => {
  assert.equal(sharedPoints([31, 31, 31]), 62);
  assert.equal(sharedPoints([10, 24]), 10);
  assert.equal(sharedPoints([]), 0);
});
