import { test } from "node:test";
import assert from "node:assert/strict";
import { atlasPlans, farms, filterBosses, parseView, planFor, searchTrial, trialEntries, zoneTarget } from "../src/endgame.ts";

test("panel-nav view", () => {
  assert.deepEqual(parseView("boss:arbiter_of_ash"), { tab: "boss", id: "arbiter-of-ash" });
  assert.deepEqual(parseView("farm"), { tab: "farm" });
  assert.equal(parseView("atlas"), null);
  assert.equal(parseView(null), null);
});

test("nhận vùng chỉ khi trùng nguyên tên", () => {
  assert.deepEqual(zoneTarget("The Trial of the Sekhemas"), { tab: "trial", id: "sekhemas" });
  assert.deepEqual(zoneTarget("Trial of Chaos"), { tab: "trial", id: "chaos" });
  assert.deepEqual(zoneTarget("The Burning Monolith"), { tab: "boss", id: "arbiter-of-ash" });
  assert.deepEqual(zoneTarget("Iron Citadel"), { tab: "boss", id: "count-geonor" });
  for (const z of ["Clearfell", "Citadel", "Trial", "", null]) assert.equal(zoneTarget(z), null, String(z));
});

test("lọc boss theo tên và arena", () => {
  assert.equal(filterBosses("arbiter of ash")[0].id, "arbiter-of-ash");
  assert.equal(filterBosses("copper")[0].id, "jamanra");
  assert.equal(filterBosses("khôngcó").length, 0);
  assert.ok(filterBosses("").length > 10);
});

test("tìm trial: có chấm, chưa chấm, thiếu file hiệu ứng", () => {
  const bare = trialEntries(null);
  const [hare] = searchTrial(bare, "hare foot", "sekhemas");
  assert.equal(hare.rating.r, "take");
  assert.deepEqual(hare.stats, []);
  const full = trialEntries({
    sekhemas: { boons: [{ name: "Unrated Boon", stats: ["a"] }], afflictions: [] },
    chaos: { modifiers: [{ name: "Reduced Recovery", stats: ["x"] }, { name: "Reduced Recovery", stats: ["y"] }] },
  });
  assert.equal(searchTrial(full, "unrated", "chaos")[0].rating, null);
  const rec = searchTrial(full, "reduced recovery", "sekhemas");
  assert.equal(rec.length, 1);
  assert.equal(rec[0].rating.r, "avoid");
  assert.deepEqual(rec[0].stats, ["x", "y"]);
});

test("cách farm → kế hoạch atlas", () => {
  assert.equal(planFor("breach-rares"), "farm-breach");
  assert.equal(planFor("temple"), "farm-temple");
  assert.equal(planFor("citadel-keys"), null);
  const used = new Set(farms.map((f) => planFor(f.id)));
  for (const p of atlasPlans) if (p.id.startsWith("farm-")) assert.ok(used.has(p.id), p.id);
});
