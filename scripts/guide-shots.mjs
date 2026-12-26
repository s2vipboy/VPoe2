// Chụp ảnh cho README và hướng dẫn bằng giao diện giả lập (dữ liệu mẫu) → docs/images/<tên>-<vi|en>.webp
// Cần dev server cổng 1420 (npm run dev trong apps/overlay).   node scripts/guide-shots.mjs [tên…]
import { spawn } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const OUT = fileURLToPath(new URL("../docs/images/", import.meta.url)), only = process.argv.slice(2), PORT = 9347;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const wait = (ms) => `await new Promise((r) => setTimeout(r, ${ms}));`;
/** Bấm nút theo chữ (đúng cả câu, hoặc có chứa nếu `part`). */
const click = (t, sel = "button", part = false) => `[...document.querySelectorAll(${JSON.stringify(sel)})].find((b) => ${part ? `b.textContent.includes(${JSON.stringify(t)})` : `b.textContent.trim() === ${JSON.stringify(t)}`}).click();`;
const type = (sel, v) => `{ const i = document.querySelector(${JSON.stringify(sel)}); i.value = ${JSON.stringify(v)}; i.dispatchEvent(new Event("input")); }`;
const shots = (T) => [
  ["ai", 900, 760, "w=main&tab=build:library", `document.querySelector("details.ai").open = true; const s = document.querySelector("details.ai select"); s.value = "Duelist"; s.dispatchEvent(new Event("change")); ${type("details.ai input[maxlength]", T("cận chiến, dọn map nhanh", "melee, fast map clear"))} document.querySelector(".nb").scrollIntoView({ block: "start" });`],
  ["price", 520, 780, "w=item", `document.querySelector(".big").click(); ${wait(700)}`],
  ["compare", 480, T(340, 328), "w=itemtip", ""],
  ["craft", 900, 700, "w=main&tab=gear:craft&bench", `document.querySelector(".none .primary").click(); ${wait(700)} ${click("Greater Exalted Orb", ".mt", true)} ${wait(700)} document.querySelector(".out .t").click(); ${wait(900)} ${click("Perfect Chaos Orb", ".mt", true)} ${wait(600)} document.querySelectorAll(".md.can")[1].click(); ${wait(3200)}`],
  ["shop", 1000, 700, "w=shop", `document.querySelector(".find.primary").click(); ${wait(2500)}`],
  ["endgame", 460, 620, "w=endgame&at=sekhemas", ""],
  ["search", 560, 360, "w=search", type("input", T("khang", "spirit"))],
  ["trade", 500, 420, "w=trade", ""],
  ["now", 900, 680, "w=main&tab=now:here", ""],
  ["upgrade", 900, 640, "w=main&tab=build:upgrade&gains", `document.querySelector(".sr .hd button").click(); ${wait(9000)}`],
  ["update", 900, 480, "w=main&tab=settings:data", `${click(T("Cập nhật tất cả", "Update everything"))} ${wait(3500)}`],
];
const edge = spawn("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--remote-debugging-port=${PORT}`, `--user-data-dir=${mkdtempSync(join(tmpdir(), "guide-shots-"))}`, "about:blank"], { stdio: "ignore" });
let v = null;
for (let i = 0; i < 60 && !v; i++) { await sleep(250); v = await fetch(`http://127.0.0.1:${PORT}/json/version`).then((r) => r.json(), () => null); }
async function connect(url) {
  const ws = new WebSocket(url), p = new Map(); await new Promise((r) => (ws.onopen = r)); let id = 0;
  ws.onmessage = (e) => { const m = JSON.parse(e.data); p.get(m.id)?.(m.result ?? m); };
  return (method, params = {}) => new Promise((r) => { p.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
}
const browser = await connect(v.webSocketDebuggerUrl);
await Promise.all(["vi", "en"].flatMap((lang) => [0, 1].map(async (half) => {
  const { browserContextId } = await browser("Target.createBrowserContext");
  const { targetId } = await browser("Target.createTarget", { url: "about:blank", browserContextId });
  const send = await connect(`ws://127.0.0.1:${PORT}/devtools/page/${targetId}`);
  await send("Page.enable");
  await send("Page.addScriptToEvaluateOnNewDocument", { source: `localStorage.setItem("ui.showViInline", "1")` });
  for (const [name, w, h, q, js] of shots((vi, en) => (lang === "en" ? en : vi)).filter(([n], i) => i % 2 === half && (!only.length || only.includes(n)))) {
    await send("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1.5, mobile: false });
    await send("Page.navigate", { url: `http://localhost:1420/?${q}&lang=${lang}` }); await sleep(3000);
    if (js) { const r = await send("Runtime.evaluate", { expression: `(async () => { ${js} })()`, awaitPromise: true }); if (r.exceptionDetails) { console.log("LỖI", name, lang, r.exceptionDetails.exception?.description); process.exitCode = 1; } }
    await sleep(900);
    const r = await send("Page.captureScreenshot", { format: "webp", quality: 88 }); writeFileSync(`${OUT}${name}-${lang}.webp`, Buffer.from(r.data, "base64"));
  }
})));
await browser("Browser.close"); edge.kill(); process.exit();
