import { test } from "node:test";
import assert from "node:assert/strict";
import { deathReport } from "../src/death.ts";

const T = Date.parse("2026-12-22T12:00:00Z");
const ev = (kind, min, label = "") => ({ kind, at: new Date(T + min * 60000).toISOString(), label, code: null, level: kind === "map" ? 78 : null });
const events = [ev("death", 9), ev("death", 6), ev("map", 0, "Bastille"), ev("death", -20), ev("zone", -30, "The Riverbank")];
const stats = { resists: { fire: 75, cold: 50, lightning: 80, chaos: -20 }, maxHit: { phys: 5200, fire: 9000, cold: 2140, lightning: 9100, chaos: null } };

test("gom chỗ yếu của build, không đoán đòn giết", () => {
  const r = deathReport(events, stats, null);
  assert.equal(r.zone, "Bastille");
  assert.equal(r.timesHere, 2);
  assert.deepEqual(r.build, ["Cold Resistance 50%, thiếu 25", "Chaos Resistance -20%", "Chịu đòn Cold kém nhất: tối đa 2,1k một đòn"]);
  assert.equal(deathReport([ev("map", 0)], stats, null), null);
  assert.deepEqual(deathReport(events, null, null).build, []);
});

test("chết rồi hồi sinh, game nạp lại vùng: vẫn tính là cùng một chỗ", () => {
  const again = [ev("death", 9), ev("map", 7, "Bastille"), ev("town", 6.5, "Hideout"), ev("death", 6), ...events.slice(2)];
  assert.equal(deathReport(again, null, null).timesHere, 2);
});

test("mod waystone chỉ khi vừa soi trước khi vào map", () => {
  const seen = (min) => ({ at: T + min * 60000, verdict: "careful", reasons: ["đòn Cold đau thêm khoảng 40%"] });
  assert.equal(deathReport(events, stats, seen(-2)).waystone.length, 1);
  assert.equal(deathReport(events, stats, seen(-60)).waystone.length, 0);
  assert.equal(deathReport(events, stats, seen(10)).waystone.length, 0);
  assert.equal(deathReport(events.slice(3), stats, seen(-25)).waystone.length, 0);
});
