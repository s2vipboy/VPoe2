import assert from "node:assert/strict";
import { after, test } from "node:test";
import { contentKeys, readDict, rustKey, rustKeys, rustStrings, transform, uiKeys, VI } from "../scripts/i18n-core.mjs";

const holes = (s) => [...s.matchAll(/\{(\d)\}/g)].map((m) => m[1]).sort().join();
/** Từ điển được có chữ tiếng Việt trong bản Anh ở đúng các khoá này. */
const PARTS = [
  ["ui", uiKeys()], ["content", contentKeys()], ["rust", rustKeys()],
];

for (const [name, keys] of PARTS) {
  test(`bản Anh của ${name}: đủ, đúng chỗ điền, không còn tiếng Việt`, () => {
    const dict = readDict(name);
    // "Tiếng Việt" là tên ngôn ngữ, viết bằng chính nó.
    const missing = [...keys].filter(([k]) => !(k in dict) && k !== "Tiếng Việt").map(([k, f]) => `${k}  ← ${[...f].join(", ")}`);
    assert.deepEqual(missing, [], "chạy `node scripts/i18n-keys.mjs --write <file>` để lấy danh sách");
    for (const [k, v] of Object.entries(dict)) {
      assert.equal(holes(v), holes(k), k);
      assert.ok(!VI.test(v), `${k} → ${v}`);
      assert.equal(v === "", false, k);
    }
  });
}

test("không có khoá thừa trong từ điển giao diện", () => {
  const dict = readDict("ui"), used = uiKeys((k) => k in dict);
  assert.deepEqual(Object.keys(dict).filter((k) => !used.has(k)), []);
});

test("bọc chữ trong .vue và .ts, không đụng khoá, kiểu và import", () => {
  const all = (k) => VI.test(k);
  const out = transform('<script setup lang="ts">\nimport x from "./đồ";\nconst a = { "khoá": "giá trị" };\n</script>\n<template><p title="Đóng">Còn {{ n }} món <b>đồ</b></p><i :a="x ? \'có\' : 1" /></template>', "x.vue", all);
  assert.match(out, /import x from "\.\/đồ"/);
  assert.match(out, /\{ "khoá": __t\('giá trị'\) \}/);
  assert.match(out, /:title="__t\('Đóng'\)"/);
  assert.match(out, /\{\{ __f\('Còn \\x7b0\\x7d món', n\) \}\} <b>\{\{ __t\('đồ'\) \}\}<\/b>/);
  assert.match(out, /:a="x \? __t\('có'\) : 1"/);
  assert.match(transform('type T = "có"; const s = `${f("đồ")} giá`;', "x.ts", all), /type T = "có"; const s = __f\('\\x7b0\\x7d giá', f\(__t\('đồ'\)\)\);/);
});

test("đọc chuỗi Rust: bỏ test, chú thích, ký tự; đổi chỗ điền", () => {
  const src = `// "bỏ"\nconst Q: char = '"'; fn a() { x("giá {n:.0} {}"); }\n#[cfg(test)]\nmod tests { fn b() { y("trong test"); } }\nfn c() { z(r#"thô "có""#) }`;
  assert.deepEqual(rustStrings(src), ["giá {n:.0} {}", 'thô "có"']);
  assert.equal(rustKey("giá {n:.0} {} {{x}}\0"), "giá {0} {1} {x}");
});

test("câu của Rust dịch theo mẫu, kể cả phần điền vào", async () => {
  const { trf, trMsg, useDict } = await import("../src/i18n.ts");
  useDict(readDict("ui"), readDict("rust"));
  assert.equal(trMsg("Thoát"), "Quit");
  assert.equal(trMsg("Chợ yêu cầu chờ 12 giây"), "The trade site asks to wait 12 seconds");
  assert.equal(trMsg("Alt+E đang dùng cho Kiểm giá"), "Alt+E is already used for Price check");
  assert.equal(trMsg("+99 to maximum Life là T1, nhưng không giúp build này"), "+99 to maximum Life is T1, but does not help this build");
  assert.equal(trf("{0} phút trước", 1), "1 minute ago");
  assert.equal(trf("{0} phút trước", 21), "21 minutes ago");
  assert.equal(trMsg("Tên build của tôi là gì đó"), "Tên build của tôi là gì đó");
});
