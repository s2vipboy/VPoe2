import { test } from "node:test";
import assert from "node:assert/strict";
import { search } from "../src/search/match.ts";
import {
  addStat, applyPick, buildItemIndex, buildStatIndex, buildWhisper, chipOn, chipsFor, clampLots, fillDraft, getExtra,
  langName, maxLots, newDraft, rate, setExtra, toggleChip,
} from "../src/shop.ts";

const offer = {
  payAmount: 120, getAmount: 1, stock: 5,
  whisper: "@TenGia Hi, {0} for {1}", getWhisper: "{0} Divine Orb", payWhisper: "{0} Exalted Orb",
};

test("tỉ giá, số lô và câu hỏi mua", () => {
  assert.equal(rate(offer), 120);
  assert.equal(maxLots(offer), 5);
  assert.equal(maxLots({ stock: 1, getAmount: 3 }), 1);
  assert.equal(clampLots(offer, 99), 5);
  assert.equal(clampLots(offer, NaN), 1);
  assert.equal(buildWhisper(offer, 3), "@TenGia Hi, 3 Divine Orb for 360 Exalted Orb");
  assert.equal(buildWhisper({ ...offer, getWhisper: null }, 1), null);
});

test("gợi ý món: unique, base, loại đồ tiếng Việt và tiếng Anh", () => {
  const index = buildItemIndex([["accessory", "Heavy Belt"], ["accessory", "Heavy Belt"], ["accessory", "Heavy Belt", "Fake Girdle"]]);
  assert.equal(search(index, "giay")[0].category, "armour.boots");
  assert.equal(search(index, "boots")[0].category, "armour.boots");
  assert.equal(search(index, "heavy belt").filter((x) => x.sub === "base").length, 1);
  const d = newDraft();
  applyPick(d, search(index, "fake girdle")[0]);
  assert.deepEqual([d.name, d.typeLine, d.category, d.rarity], ["Fake Girdle", "Heavy Belt", null, null]);
  applyPick(d, search(index, "heavy belt").find((x) => x.sub === "base"));
  assert.deepEqual([d.name, d.typeLine, d.rarity], [null, "Heavy Belt", "normal"]);
  applyPick(d, search(index, "giay")[0]);
  assert.deepEqual([d.name, d.typeLine, d.category, d.rarity], [null, null, "armour.boots", null]);
});

test("tìm chỉ số bằng tiếng Việt, pseudo đứng trước explicit", () => {
  const index = buildStatIndex([{ id: "explicit.a", text: "# to maximum Life", type: "explicit" }], (t) =>
    t.includes("maximum Life") ? "+# máu tối đa" : null);
  assert.equal(search(index, "mau toi da")[0].type, "pseudo");
  assert.equal(search(index, "maximum life").length, 2);
});

test("nút Hay dùng: theo loại đồ, bấm lần nữa thì bỏ", () => {
  const labels = (c) => chipsFor(c).map((x) => x.label);
  assert.ok(labels("armour.boots").includes("Movement Speed"));
  assert.ok(!labels("armour.helmet").includes("Movement Speed"));
  assert.ok(labels("weapon.bow").includes("pDPS"));
  assert.ok(labels("weapon.wand").includes("+Level of Spell Skills"));
  const d = newDraft();
  for (const c of chipsFor("armour.boots")) toggleChip(d, c);
  assert.ok(chipsFor("armour.boots").every((c) => chipOn(d, c)));
  for (const c of chipsFor("armour.boots")) toggleChip(d, c);
  assert.deepEqual([d.rows, d.extra], [[], []]);
});

test("bộ lọc phụ trống thì bỏ; thêm chỉ số không trùng; draft cũ được bù trường", () => {
  const d = newDraft();
  setExtra(d, "req_filters", "lvl", "max", 60);
  assert.equal(getExtra(d, "lvl").max, 60);
  setExtra(d, "req_filters", "lvl", "max", null);
  assert.equal(getExtra(d, "lvl"), null);
  const s = { id: "explicit.a", text: "# to Spirit", type: "explicit" };
  addStat(d, s);
  addStat(d, s);
  assert.equal(d.rows.length, 1);
  assert.deepEqual(fillDraft({ rows: [] }).extra, []);
  assert.equal(langName("ru_RU"), "Tiếng Nga");
  assert.equal(langName(null), "");
});
