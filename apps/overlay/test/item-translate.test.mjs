import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";
import { itemLines, splitSlot } from "../src/itemLines.ts";
import { lookupStat, plainStat } from "../src/statViCore.ts";

const src = (p) => readFileSync(new URL(p, import.meta.url), "utf8");
const { entries } = JSON.parse(src("../src/data/stat-vi.json"));
const vi = (s) => { const m = lookupStat(entries, s); return m && plainStat(m); };
const mod = (kind, tier, ...text) => ({ kind, tier, text });
const item = (rarity, mods, extra = {}) => ({ itemClass: "Rings", rarity, mods, ...extra });

test("Magic, Rare, Unique, waystone: đủ dòng, đúng thứ tự, có loại và tier", () => {
  assert.deepEqual(itemLines("", item("Rare", [mod("implicit", null, "+8% to Fire Resistance"), mod("prefix", 3, "Adds 5 to 10 Physical Damage", "+50 to maximum Life")])), [
    { text: "+8% to Fire Resistance", tag: "Implicit" },
    { text: "Adds 5 to 10 Physical Damage", tag: "Prefix T3" },
    { text: "+50 to maximum Life", tag: "Prefix T3" },
  ]);
  for (const [r, k] of [["Magic", "suffix"], ["Unique", "unique"], ["Rare", "explicit"]]) {
    const [l] = itemLines("", item(r, [mod(k, null, "+50 to maximum Life")]));
    assert.equal(l.tag, k === "suffix" ? "Suffix" : "");
    assert.ok(vi(l.text));
  }
  assert.ok(vi("Players have 40% less Recovery Rate of Life and Energy Shield"));
});

test("món có Stack Size: lấy dòng mô tả từ text, bỏ dòng đầu và số lượng", () => {
  const t = "Item Class: Socketable\r\nRarity: Currency\r\nIron Rune\r\n--------\r\nStack Size: 3/10\r\n--------\r\nMartial Weapons: Adds 5 to 9 Fire Damage\r\n";
  assert.deepEqual(itemLines(t, item("Currency", [], { stackSize: [3, 10] })), [{ text: "Martial Weapons: Adds 5 to 9 Fire Damage", tag: "" }]);
  assert.deepEqual(splitSlot("Martial Weapons: Adds 5 to 9 Fire Damage"), ["Martial Weapons", "Adds 5 to 9 Fire Damage"]);
  assert.equal(splitSlot("+50 to maximum Life"), null);
});

test("dòng thiếu bản dịch, đuôi Unscalable Value", () => {
  assert.equal(vi("Can be used in a Map Device"), null);
  assert.equal(vi("+50 to maximum Life \u2014 Unscalable Value"), vi("+50 to maximum Life"));
});

test("chế độ dịch không chạm chợ, poe.ninja, pob2", () => {
  const comp = src("../src/components/item/ItemTranslate.vue");
  assert.doesNotMatch(comp, /\bapi\.|invoke|fetch\(|usePrice|statsStore/);
  const win = src("../src/components/ItemWindow.vue");
  // Phần kiểm giá (BuildImpact, PriceFilters…) chỉ dựng khi không ở chế độ dịch.
  assert.match(win, /<ItemTranslate v-if="item && mode === 'translate'"[^\n]*\n\s*<template v-else-if="item">/);
});
