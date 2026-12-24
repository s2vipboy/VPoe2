import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";
import { lookupStat, plainStat, statParts } from "../src/statViCore.ts";

const read = (p) => JSON.parse(readFileSync(new URL(p, import.meta.url), "utf8"));
const { entries } = read("../src/data/stat-vi.json");
const vi = (s) => { const m = lookupStat(entries, s); return m && plainStat(m); };

test("stat-vi.json khớp nguồn (chạy lại npm run gen:stat-vi nếu đỏ)", () => {
  const src = read("../scripts/stat-vi-src.json").entries;
  assert.deepEqual(entries, Object.fromEntries(Object.entries(src).map(([k, e]) => [k, e.vi])));
});

test("điền đúng số và dấu của dòng thật", () => {
  assert.equal(vi("20% more Damage against Heavy Stunned Enemies"), "Nhân thêm 20% Damage lên kẻ địch đang bị Heavy Stunned");
  assert.equal(vi("+45% to Fire Resistance"), "+45% Fire Resistance");
  assert.equal(vi("-10% to Fire Resistance"), "-10% Fire Resistance");
  assert.equal(vi("#% to Fire Resistance"), "#% Fire Resistance");
  assert.equal(vi("Adds 5 to 10 Physical Damage"), "Thêm 5 đến 10 Physical Damage");
  assert.equal(vi("Leech Life 15% slower"), "Leech Life chậm hơn 15%");
});

test("câu theo mẫu cố định", () => {
  assert.equal(vi("Allocates Fast Acting Toxins"), "Lấy điểm Fast Acting Toxins");
  assert.equal(vi("+3 to Level of all Melee Skills"), "+3 cấp cho mọi kỹ năng Melee");
  assert.equal(vi("Bonded: 12% increased maximum Life"), "Bonded: Tăng 12% Life tối đa");
  assert.equal(vi("Small Passive Skills in Radius also grant 3% increased Cold Damage"), "Điểm nhỏ trong bán kính cũng cho: Tăng 3% Cold Damage");
  assert.equal(vi("Bonded: câu chưa có"), null);
  assert.equal(vi("câu chưa có"), null);
});

test("câu theo luật: loại kỹ năng có thẻ, tên gem thì không", () => {
  const cards = read("../src/data/keywords-vi.json").entries;
  const keys = (s) => statParts(lookupStat(entries, s)).flatMap((p) => (p.key ? [p.key] : []));
  for (const k of ["Melee", "Projectile", "Minion", "Spell", "Attack", "Trap", "Curse", "Mark", "Fire", "Cold", "Lightning", "Chaos", "Physical", "Elemental", "Fire Spell"]) {
    const got = keys(`+1 to Level of all ${k} Skills`);
    assert.equal(got.length, k.split(" ").length, k);
    assert.ok(got.every((x) => cards[x]), k);
  }
  for (const name of ["Fire Trap", "Spell Totem", "Sacrifice", "Flammability", "Soul Offering"]) assert.deepEqual(keys(`+1 to Level of all ${name} Skills`), [], name);
  assert.ok(keys("Small Passive Skills in Radius also grant 3% increased Cold Damage").includes("SmallPassive"));
  assert.ok(cards.SmallPassive);
  assert.ok(keys("Bonded: +50 to maximum Energy Shield").includes("EnergyShield"));
});

test("tách từ khoá để bấm được", () => {
  assert.deepEqual(statParts("Tăng 5% [Chaos] Damage với [Quarterstaff|Quarterstaves]"), [
    { text: "Tăng 5% " }, { text: "Chaos", key: "Chaos" }, { text: " Damage với " }, { text: "Quarterstaves", key: "Quarterstaff" },
  ]);
});
