import { test } from "node:test";
import assert from "node:assert/strict";
import { effectiveRes, rateWaystone } from "../src/waystone.ts";
import { passiveProgress, pathTo } from "../src/tree/progress.ts";
import { fold, nearWord, search, untelex } from "../src/search/match.ts";

// ---------- waystone ----------
const stats = (res = 75, over = 0, more = {}) => ({
  resists: { fire: res, cold: res, lightning: res, chaos: 0 },
  overcap: { fire: over, cold: over, lightning: over, chaos: 0 },
  life: 2000, energyShield: 0, lifeRegen: 0, ...more,
});
const mod = (id, line) => ({ id, type: "monsters", short: line, line });
const PEN = mod("053", "Monster Damage Penetrates 25% Elemental Resistances");

test("kháng thật: trần giảm trước, xuyên trừ sau", () => {
  assert.equal(effectiveRes(75, 0, 0, 0), 75);
  assert.equal(effectiveRes(75, 30, 5, 10), 60); // phần dư không cứu được trần lẫn xuyên
  assert.equal(effectiveRes(60, 0, 10, 0), 60); // còn dưới trần mới 65
  assert.equal(effectiveRes(80, 10, 5, 0), 75); // trần đã nâng lên 80
});

test("xuyên kháng: 25% trên kháng 75 = đau gấp đôi → bỏ", () => {
  const v = rateWaystone([PEN], stats());
  assert.equal(v.verdict, "skip");
  assert.match(v.reasons[0].text, /còn 50%.*100%/);
});

test("extra damage tính theo kháng của build", () => {
  const extra = [mod("026", "Monsters deal 30% of Damage as Extra Fire")];
  assert.equal(rateWaystone(extra, stats(75)).verdict, "run"); // +7,5%
  assert.equal(rateWaystone(extra, stats(-10)).verdict, "careful"); // +33%
});

test("chưa đo build thì không kết luận; mod không cần số thì vẫn chấm", () => {
  assert.equal(rateWaystone([PEN], null).verdict, "unknown");
  assert.equal(rateWaystone([mod("032", "30% more Monster Life")], null).verdict, "run");
});

test("người dùng tự chấm thắng luật", () => {
  assert.equal(rateWaystone([PEN], stats(), { user: () => 1 }).verdict, "run");
  assert.equal(rateWaystone([mod("032", "30% more Monster Life")], stats(), { user: () => 4 }).verdict, "skip");
});

test("hồi phục: có regen thì chỉ cẩn thận", () => {
  const m = [mod("056", "Players have 60% less Recovery Rate of Life and Energy Shield")];
  assert.equal(rateWaystone(m, stats()).verdict, "skip");
  assert.equal(rateWaystone(m, stats(75, 0, { lifeRegen: 100 })).verdict, "careful");
});

test("mod phụ: một thì bỏ qua, hai thì cẩn thận; mod lạ và mod thưởng tách riêng", () => {
  const a = mod("030", "Monsters have 20% increased Attack, Cast and Movement Speed"), b = mod("045", "Monsters fire 2 additional Projectiles");
  assert.equal(rateWaystone([a], stats()).verdict, "run");
  assert.equal(rateWaystone([a, b], stats()).verdict, "careful");
  const v = rateWaystone([mod("002", "20% increased Rarity of Items found in this Area")], stats(), { unmatched: ["Mod lạ"] });
  assert.deepEqual([v.good.length, v.unrated], [1, ["Mod lạ"]]);
});

// ---------- tiến độ cây ----------
const tree = {
  bounds: [0, 0, 0, 0], classes: [], groups: {},
  nodes: Object.fromEntries([
    ["1", "classStart", ["2"]], ["2", "normal", ["3"]], ["3", "notable", ["4"]], ["4", "normal", []], ["5", "normal", ["3"]], ["9", "normal", []],
  ].map(([id, k, out]) => [id, { id: `s${id}`, n: id, x: 0, y: 0, k, out }])),
};
const byLevel = new Map([[1, [1]], [2, [2]], [3, [3]], [4, [4]]]);
const plan = { byLevel, nodesAt: (l) => [...byLevel].filter(([k]) => k <= l).flatMap(([, v]) => v) };

test("log đủ: dùng node thật, báo lệch", () => {
  const p = passiveProgress(tree, plan, 3, ["s2", "s5"]);
  assert.equal(p.fromLog, true);
  assert.deepEqual(p.next, [{ level: 3, id: 3 }, { level: 4, id: 4 }]);
  assert.deepEqual(p.extra, [5]);
});

test("log thiếu: tính theo level, không báo lệch", () => {
  const p = passiveProgress(tree, plan, 3, ["s5"]);
  assert.equal(p.fromLog, false);
  assert.deepEqual([p.next.map((n) => n.id), p.extra], [[4], []]);
  assert.deepEqual(passiveProgress(tree, plan, 3, undefined).next.map((n) => n.id), [4]);
});

test("đường tới node", () => {
  assert.deepEqual(pathTo(tree, [], "4"), ["2", "3", "4"]);
  assert.deepEqual(pathTo(tree, ["2"], "5"), ["3", "5"]);
  assert.deepEqual(pathTo(tree, ["4"], "4"), []);
  assert.equal(pathTo(tree, [], "9"), null);
});

// ---------- tìm nhanh ----------
const E = (name, body = "", prio = 5) => ({ name: fold(name), body: fold(body), prio, item: name });
const list = [
  E("Orb of Annulment", "bỏ một mod ngẫu nhiên"), E("Omen of Dextral Annulment"), E("The Arbiter of Ash", "", 1),
  E("Arbiter of Divinity", "", 1), E("Kháng tối đa bao nhiêu?", "kháng lửa lạnh sét res cap", 0),
];

test("bỏ dấu", () => {
  assert.equal(fold("  Kháng Lửa, Đá quý!"), "khang lua da quy");
  assert.equal(fold("Jeweller's Orb"), "jewellers orb");
});

test("tìm: không dấu, đầu từ, nội dung, sai một chữ", () => {
  assert.equal(search(list, "khang lua")[0], "Kháng tối đa bao nhiêu?");
  assert.equal(search(list, "annulment")[0], "Orb of Annulment");
  assert.deepEqual(search(list, "arbiter"), ["Arbiter of Divinity", "The Arbiter of Ash"]);
  assert.equal(search(list, "anulment")[0], "Orb of Annulment");
  assert.deepEqual(search(list, "zzzz"), []);
  assert.deepEqual(search(list, "  "), []);
});

test("gần đúng một phép sửa", () => {
  for (const [a, b] of [["orb", "orb"], ["abiter", "arbiter"], ["arbitre", "arbiter"], ["arbitar", "arbiter"], ["arbiters", "arbiter"]]) assert.ok(nearWord(a, b), a);
  for (const [a, b] of [["abter", "arbiter"], ["orb", "ash"]]) assert.ok(!nearWord(a, b), a);
});

test("bộ gõ Telex đang bật vẫn tìm được tên tiếng Anh", () => {
  for (const [typed, want] of [["hảe foot", "hare foot"], ["bêtle", "beetle"], ["đa", "dda"], ["cháo", "chaso"]]) assert.equal(untelex(typed), want);
  assert.equal(untelex("bốt", true), "boots");
  const hare = [E("Hare Foot"), E("Rapid Shot")];
  assert.deepEqual(search(hare, "hảe"), ["Hare Foot"]);
  assert.deepEqual(search([...hare, E("Haemorrhage")], "hảe"), ["Haemorrhage", "Hare Foot"]);
  assert.deepEqual(search([E("Skitterbots"), E("Boots")], "bốt"), ["Boots", "Skitterbots"]);
});
