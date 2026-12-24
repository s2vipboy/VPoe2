import assert from "node:assert/strict";
import { test } from "node:test";
import { cleanRun, familyChance, hitText, pct, tries, weightsNote } from "../src/chance.ts";

test("viết xác suất gọn, không làm tròn về 0", () => {
  assert.deepEqual([1, 0.5, 0.0455, 0.001078, 0.00001, 0.1].map(pct), ["100%", "50%", "4,55%", "0,11%", "<0,01%", "10%"]);
  assert.equal(tries(0.0455), 22);
  assert.equal(hitText(1), "chắc chắn");
  assert.equal(hitText(0.0455), "trúng 4,55%, trung bình 22 lần");
  assert.equal(hitText(0), "không rõ xác suất");
});

test("cộng xác suất từ tier đã chọn trở lên", () => {
  const f = { tiers: [{ tier: 1, chance: 0.01 }, { tier: 2, chance: 0.02 }, { tier: 3, chance: null }, { tier: 4, chance: 0.5 }] };
  assert.equal(familyChance(f, 2), 0.03);
  assert.equal(familyChance(f), 0.53);
  assert.equal(familyChance({ tiers: [{ tier: 1, chance: null }] }), null);
});

test("trúng liền mọi bước; bước không rõ thì không đoán", () => {
  assert.equal(cleanRun([{ hitProbability: 0.5 }, { hitProbability: 1 }, { hitProbability: 0.5 }]), 0.25);
  assert.equal(cleanRun([{ hitProbability: 0.5 }, { hitProbability: 0 }]), null);
  assert.equal(cleanRun([]), null);
});

test("luôn nói đây không phải số chính thức", () => {
  for (const w of ["verified_community", "unmeasured", null]) assert.match(weightsNote(w), /GGG chưa công bố/);
  assert.match(weightsNote("unmeasured"), /kém tin cậy/);
});
