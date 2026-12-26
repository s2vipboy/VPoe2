import { test } from "node:test";
import assert from "node:assert/strict";
import { compareItems, gearProgress, mainSkillOf, missingGems, sameItem, slotLabel, statRows, treeDiff, weaponSets } from "../src/character.ts";

const item = (slot, name, mods, x = {}) => ({ slot, node: null, rarity: "Rare", name, base: "Gold Ring", props: [], mods: mods.map((text) => ({ kind: "explicit", text })), ...x });

test("Weapon Set chỉ hiện set có đồ, tên ô dễ đọc", () => {
  assert.deepEqual(weaponSets([]), [1]);
  assert.deepEqual(weaponSets([item("Weapon 2 Set 3", "a", [])]), [1, 3]);
  assert.equal(slotLabel("Weapon 1 Swap"), "Weapon 1 · Set II");
  assert.equal(slotLabel("Jewel 19598"), "Jewel");
});

test("cùng món: Rare phải cùng mọi dòng, Unique chỉ cần cùng tên và base", () => {
  const a = item("Ring 1", "A", ["+10 to maximum Life", "x"]);
  assert.ok(sameItem(a, item("Ring 2", "A", ["x", "+10 to maximum Life"])));
  assert.ok(!sameItem(a, item("Ring 1", "A", ["+11 to maximum Life", "x"])));
  assert.ok(sameItem({ ...a, rarity: "Unique" }, item("Ring 1", "A", [], { rarity: "Unique" })));
  assert.ok(!sameItem(a, null));
});

test("so hai món: gộp dòng cùng loại, thiếu thì trống", () => {
  const now = item("Ring 1", "A", ["+20 to maximum Life", "+30 to maximum Life", "Adds 1 to 3 Fire Damage"]);
  const goal = item("Ring 1", "B", ["+80 to maximum Life", "+36% to Cold Resistance", "Adds 3 to 5 Fire Damage"], { props: [["Armour", "120"], ["Radius", "Small"]] });
  assert.deepEqual(compareItems(now, goal), [
    { label: "+# to maximum Life", now: "+50 to maximum Life", goal: "+80 to maximum Life", diff: 30 },
    { label: "Adds # to # Fire Damage", now: "Adds 1 to 3 Fire Damage", goal: "Adds 3 to 5 Fire Damage", diff: 2 },
    { label: "Armour: #", now: null, goal: "Armour: 120", diff: null },
    { label: "+#% to Cold Resistance", now: null, goal: "+36% to Cold Resistance", diff: null },
  ]);
});

test("tiến độ đồ: jewel ở ổ khác vẫn tính", () => {
  const ring = item("Ring 1", "A", ["x"]), jewel = item("Jewel 1", "J", ["y"], { node: 1 });
  const p = gearProgress([ring, jewel, item("Belt", "B", [])], [ring, { ...jewel, slot: "Jewel 9", node: 9 }]);
  assert.deepEqual([[...p.done], p.total], [["Ring 1", "Jewel 1"], 3]);
});

const sup = (n) => n.startsWith("S");
const group = (names, x = {}) => ({ label: null, enabled: true, gems: names.map((name) => ({ name, enabled: true })), ...x });

test("gem còn thiếu so trong nhóm cùng skill", () => {
  const goal = [group(["Cyclone", "S1", "S2"]), group(["Herald"]), group(["Off"], { enabled: false })];
  assert.deepEqual([...missingGems(goal, [group(["Cyclone"]), group(["cyclone", "S1"]), group(["Leap", "S2"])], sup)], ["0:2", "1:0"]);
  assert.equal(missingGems(goal.slice(0, 2), goal, sup).size, 0);
  assert.equal(mainSkillOf([group(["Leap"]), group(["S1", "Cyclone"], { main: true })], sup), "Cyclone");
  assert.equal(mainSkillOf([group(["Leap"])], sup), null);
});

test("cây: thiếu và thừa", () => {
  assert.deepEqual(treeDiff([1, 2, 3], [2, 9]), { missing: [1, 3], extra: [9] });
});

test("bảng chỉ số: mục tiêu chưa đo thì lấy số trong plan, kháng thấp được đánh dấu", () => {
  const now = { dps: 100, ehp: 10, life: 5, energyShield: 0, resists: { fire: 75, cold: 40, lightning: 75, chaos: 0 }, spiritUnreserved: -5 };
  const plan = { dps: 200, ehp: 20, life: 8, energyShield: 0, resists: { fire: 75, cold: 75, lightning: 75, chaos: 10 }, spiritFree: 3 };
  const rows = Object.fromEntries(statRows(now, null, plan).map((r) => [r.key, r]));
  assert.deepEqual([rows.DPS.now, rows.DPS.goal, rows.Cold.bad, rows.Fire.bad, rows.Chaos.bad, rows.Spirit.bad, rows.Spirit.goal], [100, 200, true, false, false, true, 3]);
  assert.ok(!("Energy Shield" in rows), "cả hai bằng 0 thì bỏ dòng");
  assert.equal(statRows(null, { ...now, dps: 7 }, plan)[0].goal, 7);
});

