import { test } from "node:test";
import assert from "node:assert/strict";
import { atlasPlans, farms, filterBosses, mapFacts, mapHistory, nextStep, parseView, placeOf, planFor, searchTrial, trialEntries } from "../src/endgame.ts";

test("panel-nav view", () => {
  assert.deepEqual(parseView("boss:arbiter_of_ash"), { section: "boss", id: "arbiter-of-ash" });
  assert.deepEqual(parseView("farm"), { section: "farm" });
  assert.deepEqual(parseView("farm:breach-rares"), { section: "farm", id: "breach-rares" });
  assert.deepEqual(parseView("farm:map"), { section: "map" });
  assert.deepEqual(parseView("trial:chaos"), { section: "chaos" });
  assert.deepEqual(parseView("trial"), { section: "sekhemas" });
  assert.equal(parseView("atlas"), null);
  assert.equal(parseView(null), null);
});

/** Mã, tên và level lấy từ Client.txt thật (12/2026). */
const at = (areaCode, zone, areaLevel) => placeOf({ areaCode, zone, areaLevel });
test("mã vùng thật → đúng mục", () => {
  assert.deepEqual(at("Sanctum_1_Foyer_1", "Trial of the Sekhemas", 76), { kind: "sekhemas", floor: 1 });
  assert.deepEqual(at("Sanctum_4_Foyer_3", "Trial of the Sekhemas", 79), { kind: "sekhemas", floor: 4 });
  assert.deepEqual(at("G2_13", "Trial of the Sekhemas", 22), { kind: "sekhemas", floor: null });
  assert.deepEqual(at("G3_10", "The Trial of Chaos", 79), { kind: "chaos" });
  assert.deepEqual(at("G3_10_Airlock", "The Temple of Chaos", 38), { kind: "chaos" });
  for (const [code, zone, id] of [
    ["MapUberBoss_Ritual", "Caer Tarth", "bodach"], ["MapUberBoss_Delirium", "The Withered Willow", "tangmazu"], ["MapUberBoss_Monolith", "The Burning Monolith", "arbiter-of-ash"],
    ["MapUberBoss_FallenStar", "Ruins of Kingsmarch", "aberration"], ["RitualLeagueBoss", "Crux of Nothingness", "king-in-the-mists"], ["BreachDomain_01", "Twisted Domain", "xesht"],
    ["Abyss_Pinnacle", "The Well of Souls", "kulemak"], ["IncursionTemple", "Atziri's Temple", "atziri"], ["Conquerors_Castle_Vampire_Arena", "The Sanguar Sanctuary", "sevira"],
  ]) {
    assert.deepEqual(at(code, zone, 79), { kind: "boss", id }, code);
    assert.deepEqual(at(code, null, 79), { kind: "boss", id }, `${code} chưa có tên`);
  }
  assert.deepEqual(at("MapUberBoss_IronCitadel_Quest", "Western Enigma Chamber", 72), { kind: "boss", id: "count-geonor" });
  assert.deepEqual(at("MapCreek", "Creek", 80), { kind: "map", map: true });
  assert.deepEqual(at("MapUberBoss_JadeCitadel", "The Jade Isles", 79), { kind: "map", map: true }); // boss này chưa có dữ liệu
  assert.deepEqual(at("Abyss_Depths2", "Abyssal Depths", 77), { kind: "map", map: false });
  assert.deepEqual(at("Conquerors_Castle_Ezomyte", "Rathmire Castle", 70), { kind: "map", map: false });
  for (const c of ["HideoutCanal", "G_Endgame_Town", "ChayulaLeague", "IncursionHubEndgame"]) assert.deepEqual(at(c, "x", 65), { kind: "home" }, c);
  for (const [c, z, l] of [["G1_2", "Clearfell", 2], ["Conquerors_Prison", "Ogham Prison", 15], ["P1_1", "x", 66], ["G4_8", "x", 66]]) assert.equal(at(c, z, l), null, c);
  assert.equal(placeOf(null), null);
  assert.equal(placeOf({}), null);
});

test("vùng không có mã thì khớp nguyên tên", () => {
  assert.deepEqual(placeOf({ zone: "Trial of Chaos" }), { kind: "chaos" });
  assert.deepEqual(placeOf({ zone: "Iron Citadel" }), { kind: "boss", id: "count-geonor" });
  for (const zone of ["Clearfell", "Citadel", "Trial", ""]) assert.equal(placeOf({ zone }), null, zone);
});

const run = (code, level, o = {}) => ({ name: code, code, level, map: code.startsWith("Map"), at: "", seconds: 300, deaths: 0, ...o });
test("map: lưu ý và các lượt trước, không tính lượt đang chạy", () => {
  assert.deepEqual(mapFacts("The Jade Isles").map((f) => f.warn), [true]);
  assert.equal(mapFacts("Creek").length, 1);
  assert.equal(mapFacts("Septic").length, 0);
  const runs = [run("MapCreek", 80, { seconds: 9999 }), run("MapPit", 80), run("MapCreek", 79, { seconds: 200, deaths: 1 }), run("MapCreek", 79, { seconds: 400 }), run("MapCreek", 79, { seconds: 5 })];
  assert.deepEqual(mapHistory(runs, "MapCreek"), { runs: 2, typical: 300, deaths: 1 });
  assert.equal(mapHistory(runs, "MapPit").runs, 0);
});

test("bước kế theo các vùng đã vào", () => {
  const runs = [];
  const step = (code, level) => { if (code) runs.push(run(code, level)); return nextStep(runs).id; };
  assert.equal(step(), "open-atlas");
  assert.equal(step("Sanctum_1_Foyer_1", 76), "open-atlas"); // Trial không phải map
  assert.equal(step("MapCreek", 70), "waystone-tiers");
  assert.equal(step("MapPit", 79), "fortress");
  assert.equal(step("MapUberBoss_Monolith", 74), "halls-origin");
  assert.equal(step("MapMothersoul_Male", 79), "halls-origin");
  assert.equal(step("MapMothersoul_Female_Quest", 79), "arbiter-divinity");
  assert.equal(step("MapUberBoss_Divinity", 79), "league-trees");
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
