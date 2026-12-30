import { test } from "node:test";
import assert from "node:assert/strict";
import { filterPrices, GROUPS } from "../src/priceList.ts";

const p = (group, name, ex) => ({ group, name, ex, change7: null });
const items = [p("Currency", "Chaos Orb", 5), p("Currency", "Divine Orb", 300), p("Runes", "Iron Rune", 18), p("Runes", "Lesser Iron Rune", 40), p("LineageSupportGems", "Uul-Netol's Embrace", 2000)];
const names = (...a) => filterPrices(items, ...a).map((i) => i.name);

test("không gõ gì: đắt trước, lọc theo nhóm", () => {
  assert.deepEqual(names(""), ["Uul-Netol's Embrace", "Divine Orb", "Lesser Iron Rune", "Iron Rune", "Chaos Orb"]);
  assert.deepEqual(names("", "Runes"), ["Lesser Iron Rune", "Iron Rune"]);
});

test("mọi từ phải có trong tên; tên bắt đầu bằng chữ đang gõ đứng trước", () => {
  assert.deepEqual(names("iron ru"), ["Iron Rune", "Lesser Iron Rune"]);
  assert.deepEqual(names("orb div"), ["Divine Orb"]);
  assert.deepEqual(names("uul netols"), ["Uul-Netol's Embrace"]);
  assert.deepEqual(names("iron", "Currency"), []);
});

test("mỗi nhóm một lần", () => assert.equal(new Set(GROUPS.map((g) => g.id)).size, 15));
