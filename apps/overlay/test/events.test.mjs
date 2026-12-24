import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const files = (dir, ext) => readdirSync(new URL(dir, import.meta.url), { recursive: true })
  .filter((f) => ext.test(f)).map((f) => [f, readFileSync(new URL(`${dir}/${f}`, import.meta.url), "utf8")]);

// `listen` toàn cục nhận cả sự kiện gửi riêng cho cửa sổ khác: từng làm món đang soi hiện nhầm cửa sổ.
test("sự kiện gửi riêng một cửa sổ phải nghe bằng getCurrentWebviewWindow().listen", () => {
  const own = new Set(files("../src-tauri/src", /\.rs$/).flatMap(([, s]) => [...s.matchAll(/emit_to\([^;]*?,\s*"([a-z-]+)"/g)].map((m) => m[1])));
  assert.ok(own.has("item-copied") && own.has("panel-nav"), [...own].join());
  const wrong = files("../src", /\.(vue|ts)$/).flatMap(([f, s]) =>
    [...s.matchAll(/(?<![.\w])listen(?:<[^(]*>)?\(\s*"([a-z-]+)"/g)].filter((m) => own.has(m[1])).map((m) => `${f}: ${m[1]}`));
  assert.deepEqual(wrong, []);
});
