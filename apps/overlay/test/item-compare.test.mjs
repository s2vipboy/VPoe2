import assert from "node:assert/strict";
import test from "node:test";
import { compareSides, familyOf, itemTexts } from "../src/itemCompare.ts";

const side = (lines, equip = []) => ({ lines, equip });

test("đếm dòng hơn, kém của một tin so với món đang xem", () => {
  const rows = compareSides(
    side(["35% increased Movement Speed", "+62 to maximum Life", "+31% to Cold Resistance", "+22 to Strength", "25% reduced Attribute Requirements"]),
    side(["35% increased Movement Speed", "+88 to maximum Life", "+42% to Lightning Resistance", "+22 to Strength", "30% reduced Attribute Requirements"]),
  );
  const tone = Object.fromEntries(rows.map((r) => [r.label, r.tone]));
  assert.deepEqual(tone, {
    "increased Movement Speed": "", "maximum Life": "up", "Cold Resistance": "down", Strength: "", "reduced Attribute Requirements": "", "Lightning Resistance": "up",
  });
  const life = rows.find((r) => r.label === "maximum Life");
  assert.deepEqual([life.mine, life.theirs, life.diff], ["62", "88", 26]);
  const cold = rows.find((r) => r.label === "Cold Resistance");
  assert.deepEqual([cold.mine, cold.theirs, cold.diff], ["31%", null, -31]);
});

test("có DPS thì mod sát thương và tốc đánh không đếm lại", () => {
  const rows = compareSides(
    side(["168% increased Physical Damage", "Adds 38 to 61 Physical Damage", "18% increased Attack Speed", "+4 to Level of all Melee Skills"], [["Physical DPS", 412]]),
    side(["120% increased Physical Damage", "+3 to Level of all Melee Skills"], [["Physical DPS", 380], ["Total DPS", 380]]),
  );
  assert.equal(rows.find((r) => r.label === "Total DPS").diff, -32);
  assert.deepEqual(rows.map((r) => [r.label, r.tone]), [["Physical DPS", ""], ["Total DPS", "down"], ["Level of all Melee Skills", "down"]]);
  // Giáp: mod phòng thủ, kể cả mod lai, nằm trong Armour, Energy Shield. Thorns, "to Attacks" thì không.
  const arm = compareSides(side(["41% increased Armour and Energy Shield", "Adds 5 to 9 Fire damage to Attacks"], [["Armour", 151]]), side(["+80 to Armour"], [["Armour", 180]]));
  assert.deepEqual(arm.map((r) => [r.label, r.tone]), [["Armour", "up"], ["Adds Fire damage to Attacks", "down"]]);
});

test("lệch 1 do chợ làm tròn thì không tính là hơn hay kém", () => {
  const tone = (a, b) => compareSides(side([], [["Physical DPS", a]]), side([], [["Physical DPS", b], ["Total DPS", b]])).find((r) => r.label === "Total DPS").tone;
  assert.deepEqual([tone(104, 103), tone(104, 104), tone(104, 102), tone(104, 106)], ["", "", "down", "up"]);
});

test("tìm đúng họ mod để hiện mọi tier", () => {
  const m = { prefixes: [
    { id: "Life", name: "maximum Life", tiers: [{ tier: 1, text: "+(140-159) to maximum Life" }] },
    { id: "Hybrid", name: "x", tiers: [{ tier: 1, text: "(39-42)% increased Armour\n+(50-60) to maximum Life" }] },
    { id: "Phys", name: "y", tiers: [{ tier: 2, text: "Adds (12-19) to (22-32) Physical Damage" }] },
  ], suffixes: [{ id: "Fire", name: "Fire Resistance", tiers: [{ tier: 1, text: "+(41-45)% to Fire Resistance" }] }] };
  assert.equal(familyOf(m, ["+62 to maximum Life"])?.id, "Life");
  assert.equal(familyOf(m, ["+55 to maximum Life", "41% increased Armour"])?.id, "Hybrid");
  assert.equal(familyOf(m, ["Adds 15 to 28 Physical Damage"])?.id, "Phys");
  assert.equal(familyOf(m, ["+38% to Fire Resistance"])?.id, "Fire");
  assert.equal(familyOf(m, ["+3 to Strength"]), null);
});

test("món không copy nâng cao vẫn đọc đủ dòng", () => {
  assert.deepEqual(itemTexts({ mods: [], enchants: ["a"], runes: ["b"], implicits: [], explicits: ["c"], crafted: [] }), ["a", "b", "c"]);
});
