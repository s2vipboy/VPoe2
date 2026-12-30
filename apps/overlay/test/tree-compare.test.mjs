import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { changesSince, compareTrees, currentTree } from "../src/tree/compare.ts";
import { dropQuestNodes } from "../src/tree/questNodes.ts";
import { passiveProgress } from "../src/tree/progress.ts";

const spec = (nodes, weaponSets) => ({ title: null, treeVersion: null, classId: 1, ascendClassId: null, ascendancyId: null, nodes, weaponSets });

test("bốn loại node: đúng, cần cộng, cần bỏ, khác Weapon Set", () => {
  const c = compareTrees(spec([1, 2, 3, 4], [[3], [4]]), spec([1, 3, 4, 9], [[3, 4], []]));
  assert.deepEqual(["1", "2", "3", "4", "9", "50"].map((id) => c.node(id)), ["keep", "add", "keep", "set", "del", null]);
  assert.equal(c.mySet("4"), 1);
});

test("nguồn không ghi Weapon Set thì không báo khác set", () => {
  assert.equal(compareTrees(spec([1], [[1]]), spec([1])).node("1"), "keep");
});

test("đường nối: chung, cần cộng, cần bỏ; nối vào node cần cộng là cần cộng", () => {
  const c = compareTrees(spec([1, 2, 3]), spec([1, 2, 9]));
  assert.deepEqual([c.edge("1", "2"), c.edge("2", "3"), c.edge("2", "9"), c.edge("3", "9"), c.edge("2", "50")], ["keep", "add", "del", null, null]);
});

test("cộng và hoàn điểm sau khi nạp nhân vật được tính theo Client.txt", () => {
  const tree = { nodes: { 1: { id: "a" }, 2: { id: "b" }, 3: { id: "c" }, 4: {} } };
  const mine = spec([1, 2, 4]);
  assert.deepEqual(currentTree(tree, mine, [["c", true], ["b", false]]).nodes, [1, 4, 3]);
  assert.equal(currentTree(tree, mine, []), mine);
  // Vừa cộng cho Set 1, log không ghi set: coi là đúng, không báo khác set.
  const goal = spec([1, 3], [[3], []]), now = currentTree(tree, spec([1, 2], [[2], []]), [["c", true], ["b", false]]);
  assert.equal(compareTrees(goal, now).node("3"), "keep");
});

test("log cũ hơn lúc nạp thì bỏ: hoàn cả loạt rồi huỷ, game không ghi dòng cộng lại", () => {
  const last = { two_handed4: "-2026/12/21 17:08:45", strength53: "-2026/12/24 03:28:38", melee64: "+2026/12/28 17:06:00", str1: "-2026/12/29 10:00:00" };
  const loaded = new Date(2026, 11, 28, 17, 5, 59).getTime() / 1000;
  assert.deepEqual(changesSince(last, loaded), [["melee64", true], ["str1", false]]);
  assert.deepEqual(changesSince(undefined, loaded), []);
});

test("quà nhiệm vụ không phải node của cây", () => {
  const tree = dropQuestNodes(JSON.parse(readFileSync(new URL("../public/tree/tree.json", import.meta.url), "utf8")));
  assert.equal(tree.nodes["52660"], undefined, "Venom Draught");
  assert.ok(!Object.values(tree.nodes).some((n) => /^Quest/.test(n.id ?? "")));
  assert.ok(tree.nodes["4739"], "node thường còn nguyên");
});

test("quà nhiệm vụ trong kế hoạch hay trong log không thành node kế, node lệch", () => {
  const n = (id, k = "normal") => ({ id, k, n: id, x: 0, y: 0, out: [] });
  const tree = dropQuestNodes({ nodes: { 1: n("a"), 2: n("b"), 9: n("QuestFlagRewardPassiveX") } });
  const plan = { byLevel: new Map([[2, [1, 9]], [3, [2]]]), nodesAt: () => [1, 9] };
  const p = passiveProgress(tree, plan, 2, ["a", "QuestFlagRewardPassiveX"]);
  assert.deepEqual([p.fromLog, p.next.map((x) => x.id), p.extra], [true, [2], []]);
});
