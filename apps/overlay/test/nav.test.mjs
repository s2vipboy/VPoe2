import { test } from "node:test";
import assert from "node:assert/strict";
import { currencyViewOf, gearViewOf, resolvePage } from "../src/nav.ts";

test("tên tab cũ → trang mới", () => {
  const cases = {
    home: "now:here", now: "now:here", "now:journal": "now:journal", "now:tree": "now:tree", "build:gear": "build:overview", "build:stats": "build:overview", "build:skills": "build:overview", "now:skills": "now:here", build: "build:overview", campaign: "guide:campaign", stash: "gear:stash", craft: "gear:craft",
    regex: "gear:filter", "gear:regex": "gear:filter", "gear:effects": "gear:currency", "gear:currency": "gear:currency", market: "gear:trades", "gear:market": "gear:trades",
    "gear:watch": "gear:trades", settings: "settings:general", "settings:keys": "settings:keys", "settings:game": "settings:game",
    "settings:build": "build:library", "settings:data": "settings:data", "settings:trouble": "settings:data",
    "settings:about": "settings:data",
  };
  for (const [old, page] of Object.entries(cases)) assert.equal(resolvePage(old), page, old);
});

test("trang mới giữ nguyên, mục trơn dùng trang đã nhớ", () => {
  assert.equal(resolvePage("build:tree"), "build:tree");
  assert.equal(resolvePage("build", { build: "library" }), "build:library");
  assert.equal(resolvePage("gear", { gear: "không có" }), "gear:stash");
  assert.equal(resolvePage("guide:endgame"), "guide:endgame");
});

test("đoạn Filter | Regex theo tên được yêu cầu", () => {
  assert.equal(gearViewOf("regex"), "regex");
  assert.equal(gearViewOf("gear:regex"), "regex");
  assert.equal(gearViewOf("gear:filter"), "look");
  assert.equal(gearViewOf("gear"), null);
  assert.deepEqual(["gear:effects", "gear:currency", "gear"].map(currencyViewOf), ["effects", "prices", null]);
});

test("tên lạ → null", () => {
  for (const s of ["", "xyz", "constructor", null, undefined]) assert.equal(resolvePage(s), null);
});
