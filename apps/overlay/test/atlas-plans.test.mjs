import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";

const tree = new URL("../public/atlas-tree/atlas.json", import.meta.url);
const read = (u) => JSON.parse(readFileSync(u, "utf8"));

test("mọi node trong atlas-plans.json có trong cây", { skip: !existsSync(tree) && "chưa chạy gen:atlas" }, () => {
  const names = new Set(Object.values(read(tree).nodes).map((n) => n.n));
  const plans = read(new URL("../src/data/endgame/atlas-plans.json", import.meta.url));
  const missing = plans.flatMap((p) => p.steps.flatMap((s) => s.nodes)).filter((n) => !names.has(n));
  assert.deepEqual(missing, []);
});
