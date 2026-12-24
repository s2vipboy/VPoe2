import { test } from "node:test";
import assert from "node:assert/strict";
import { dayLabel, duration, journalView, median, sortPlaces } from "../src/journal.ts";

const NOW = new Date(2026, 11, 23, 14, 0, 0).getTime();
const run = (at, name, seconds, deaths = 0, map = true) => ({ at, name, code: name, level: 71, seconds, deaths, map });
const j = {
  since: "2026/12/13 15:59:35",
  runs: [
    run("2026/12/23 00:10:00", "Hive", 300, 1), run("2026/12/22 23:50:00", "Hive", 500), run("2026/12/22 20:00:00", "Trial of the Sekhemas", 2400, 0, false),
    run("2026/12/22 19:59:00", "Hilda's Campsite", 10), run("2026/12/17 00:00:00", "Creek", 400), run("2026/12/16 23:59:59", "Pit", 900, 2),
  ],
  deaths: [{ at: "2026/12/23 00:12:00", zone: "Hive", level: 71, campaign: false }, { at: "2026/12/16 23:59:59", zone: "Pit", level: 65, campaign: false }, { at: "2026/12/16 23:50:00", zone: "Pit", level: 65, campaign: false },
    { at: "2026/12/15 10:00:00", zone: "Utzaal", level: 50, campaign: true }],
};

test("khoảng ngày theo giờ máy", () => {
  const names = (p) => journalView(j, p, NOW).days.flatMap((d) => d.runs.map((r) => r.name));
  assert.deepEqual(names("today"), ["Hive"]);
  assert.deepEqual(names("week"), ["Hive", "Hive", "Trial of the Sekhemas", "Creek"]);
  assert.equal(names("all").length, 5);
});

test("tóm tắt: chỉ map vào thời gian thường, lượt ghé qua bị loại và được đếm riêng", () => {
  const v = journalView(j, "week", NOW);
  assert.deepEqual([v.maps, v.typical, v.totalSeconds, v.deaths, v.glances], [3, 400, 3600, 1, 1]);
  assert.deepEqual(journalView(j, "all", NOW).worst, [{ zone: "Pit", n: 2 }, { zone: "Hive", n: 1 }]);
  assert.deepEqual([journalView(j, "all", NOW).deaths, journalView(j, "all", NOW).campaign], [3, { deaths: 1, worst: { zone: "Utzaal", n: 1 } }]);
  const empty = journalView({ since: null, runs: [], deaths: [] }, "all", NOW);
  assert.deepEqual([empty.typical, empty.days.length], [null, 0]);
});

test("vào dưới một phút mà chết thì vẫn là một lượt", () => {
  assert.equal(journalView({ since: null, runs: [run("2026/12/23 01:00:00", "Hive", 20, 1)], deaths: [] }, "today", NOW).maps, 1);
});

test("gom theo map và đổi thứ tự", () => {
  const p = journalView(j, "all", NOW).places;
  assert.deepEqual(sortPlaces(p, "runs")[0], { name: "Hive", map: true, runs: 2, typical: 400, deaths: 1 });
  assert.equal(sortPlaces(p, "deaths")[0].name, "Pit");
  assert.equal(sortPlaces(p, "time")[0].name, "Trial of the Sekhemas");
});

test("cách ghi thời gian và ngày", () => {
  assert.equal(median([3, 1, 2]), 2);
  assert.deepEqual([duration(387), duration(59.6), duration(3900)], ["6:27", "1:00", "1g 05p"]);
  assert.deepEqual(["2026/12/23", "2026/12/22", "2026/12/16"].map((d) => dayLabel(d, NOW)), ["Hôm nay", "Hôm qua", "16/12"]);
});
