import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";

const raw = readFileSync(new URL("../src/data/keywords-vi.json", import.meta.url), "utf8");
const db = JSON.parse(raw);

test("từ khoá: có nguồn, patch, ngày kiểm, không BOM", () => {
  assert.notEqual(raw.charCodeAt(0), 0xfeff);
  assert.match(db.source, /^https:/);
  assert.match(db.patch, /^\d+\.\d+/);
  assert.match(db.checkedAt, /^\d{4}-\d{2}-\d{2}$/);
});

test("từ khoá: thẻ ngắn, từ liên quan không trùng và không trỏ về chính nó", () => {
  for (const [key, e] of Object.entries(db.entries)) {
    assert.ok(e.term && e.short, key);
    assert.ok(e.short.length <= 140, `${key}: câu đầu dài ${e.short.length}`);
    assert.ok(e.notes.length <= 3, `${key}: quá 3 ghi chú`);
    assert.equal(new Set(e.related).size, e.related.length, `${key}: từ liên quan bị trùng`);
    assert.ok(!e.related.includes(key), `${key}: trỏ về chính nó`);
    for (const r of e.related) assert.ok(db.entries[r], `${key}: từ liên quan ${r} chưa có thẻ`);
  }
});
