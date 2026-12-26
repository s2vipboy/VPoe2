// Quy chuẩn giao diện (spec 38 §2): cỡ chữ, độ đậm, màu, bo góc chỉ lấy từ biến trong styles.css.
import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../", import.meta.url);
const read = (f) => readFileSync(new URL(f, root), "utf8");
const css = read("src/styles.css");
const files = globSync("src/**/*.vue", { cwd: root }).map((f) => f.replaceAll("\\", "/"));
/** Vẽ canvas, logo, hình gem tạm: màu là một phần của hình. */
const DRAWN = /PassiveTree\.vue|icons\/Logo\.vue|gems\/GemIcon\.vue/;
/** Nhãn đồ rơi trong xem trước filter: vẽ giống game, dùng cỡ chữ của file filter. */
const LABELS = /components\/filter\//;
const styleOf = (s) => [...s.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join("\n");
/** [file, giá trị] sai chuẩn. */
const bad = (skip, re, ok) => files.filter((f) => !skip?.test(f)).flatMap((f) => [...styleOf(read(f)).matchAll(re)].map((m) => m[1].trim()).filter((v) => !ok.test(v)).map((v) => `${f}: ${v}`));

test("ba cỡ chữ, hai độ đậm", () => {
  assert.deepEqual(bad(LABELS, /font-size:\s*([^;}]+)/g, /^(var\(--fs(-h|-xl)?\)|inherit)$/), []);
  assert.deepEqual(bad(LABELS, /font-weight:\s*([^;}]+)/g, /^(400|600|inherit)$/), []);
});

test("bo góc 6 và 8, còn lại chỉ có tròn và vuông", () => {
  assert.deepEqual(bad(null, /border-radius:\s*([^;}]+)/g, /^(var\(--(rs|radius)\)|50%|0|inherit)$/), []);
});

test("màu chỉ lấy từ biến", () => {
  const raw = /(#[0-9a-fA-F]{3,8}\b|rgba?\([^)]*\))/g;
  assert.deepEqual(bad(DRAWN, raw, /^(#000|rgba\((0, 0, 0|255, 255, 255), [\d.]+\))$/), []);
  const script = files.filter((f) => !DRAWN.test(f) && !LABELS.test(f)).flatMap((f) => [...read(f).replace(/<style[\s\S]*/, "").matchAll(/["'`:](#[0-9a-fA-F]{6})\b/g)].map((m) => `${f}: ${m[1]}`));
  assert.deepEqual(script, []);
});

test("biến nào cũng có thật", () => {
  const known = new Set([...css.matchAll(/(--[a-z0-9-]+)\s*:/g)].map((m) => m[1]));
  const lost = ["src/styles.css", ...files].flatMap((f) => {
    const s = read(f);
    const own = new Set([...s.matchAll(/(--[a-z0-9-]+)['"]?\s*:/g)].map((m) => m[1]));
    return [...s.matchAll(/var\((--[a-z0-9-]+)/g)].map((m) => m[1]).filter((v) => !known.has(v) && !own.has(v) && v !== "--zoom").map((v) => `${f}: ${v}`);
  });
  assert.deepEqual(lost, []);
});

test("chữ đọc được trên mọi nền (tương phản từ 4.5)", () => {
  const vars = Object.fromEntries([...css.matchAll(/(--[a-z0-9-]+):\s*(#[0-9a-f]{6});/g)].map((m) => [m[1], m[2]]));
  const lum = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)).reduce((a, c, i) => a + c * [0.2126, 0.7152, 0.0722][i], 0);
  const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  // #2d2f30: chỗ sáng nhất của phiến đá sau lớp phủ tối.
  const surfaces = { "phiến đá": "#2d2f30", "--pop": vars["--pop"], "--up": vars["--up"] };
  const inks = Object.keys(vars).filter((k) => /^--(text|dim|gold|warn|amber|ok|mod|prefix|suffix|r-|m-|k-)/.test(k));
  assert.ok(inks.length > 20);
  const low = inks.flatMap((k) => Object.entries(surfaces).filter(([, bg]) => ratio(vars[k], bg) < 4.5).map(([n, bg]) => `${k} trên ${n}: ${ratio(vars[k], bg).toFixed(2)}`));
  assert.deepEqual(low, []);
  assert.ok(ratio(vars["--accent-ink"], "#cdbb8a") >= 4.5);
});
