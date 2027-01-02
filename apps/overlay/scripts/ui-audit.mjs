// Rà giao diện (spec 38 §2): chụp mọi màn và đo cỡ chữ, tràn, cắt chữ, nút nhỏ. Cần dev server cổng 1420.
// node scripts/ui-audit.mjs <tên thư mục> <vi|en> <chữ Việt đi kèm 0|1> <rộng> <cao> [màn…]   →  target/audit/<tên thư mục>/{*.png,report.json}
// Biến môi trường ZOOM=1.3: thử Cỡ chữ 130% (bảng rời giữ bề rộng, trừ Trade tự rộng theo; cao thêm vì chúng tự giãn).
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { writeFileSync, mkdirSync } from "node:fs";
const [dir, lang, inline, W, H, ...only] = process.argv.slice(2);
const OUT = fileURLToPath(new URL(`../../../target/audit/${dir}/`, import.meta.url)); mkdirSync(OUT, { recursive: true });
const ZOOM = Number(process.env.ZOOM) || 1;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const M = (t) => `w=main&tab=${t}`;
const P = [
  ["now-here", M("now:here")], ["now-none", M("now:here") + "&char=none"], ["now-part", M("now:here") + "&char=part"],
  ["now-hover", M("now:here"), 830, 665, `document.querySelector(".doll .slot").dispatchEvent(new MouseEvent("mouseenter"))`],
  ["now-pin", M("now:here"), 830, 665, `document.querySelectorAll(".doll .slot")[4].click()`],
  ["now-down", M("now:here"), 830, 665, `document.querySelector("main").scrollTop = 460`],
  ["now-skills", M("now:here"), 830, 665, `document.querySelector(".sg .sup button").click(); setTimeout(() => document.querySelector(".sg").scrollIntoView(), 300)`], ["now-tree", M("now:tree")], ["now-tree-dps", M("now:tree"), 830, 665, `document.querySelectorAll(".pwb")[1].click()`], ["now-journal", M("now:journal")], ["now-journal-week", M("now:journal"), 830, 665, `document.querySelectorAll(".per button")[2].click()`],
  ["gear-stash", M("gear:stash")], ...[1, 2].map((i) => [`gear-stash-${i}`, M("gear:stash"), 830, 665, `document.querySelectorAll(".st .seg button")[${i}].click()`]), ["gear-craft", M("gear:craft")], ["craft-start", M("gear:craft")],
  ["craft-list", M("gear:craft") + "&bench", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => {  }, 500)", 3600],
  ["craft-omen", M("gear:craft") + "&bench", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => { [...document.querySelectorAll(\".ml .tabs button\")][1].click(); setTimeout(() => {  }, 500) }, 500)", 3600],
  ["craft-ess", M("gear:craft") + "&bench", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => { [...document.querySelectorAll(\".ml .tabs button\")][2].click(); setTimeout(() => {  }, 500) }, 500)", 3600],
  ["craft-chaos", M("gear:craft") + "&bench", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => { [...document.querySelectorAll(\".mt\")].find((b) => b.textContent.includes(\"Perfect Chaos Orb\")).click(); setTimeout(() => {  }, 500) }, 500)", 3600],
  ["craft-drop", M("gear:craft") + "&bench", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => { [...document.querySelectorAll(\".mt\")].find((b) => b.textContent.includes(\"Perfect Chaos Orb\")).click(); setTimeout(() => { document.querySelectorAll(\".md.can\")[1].click(); setTimeout(() => {  }, 500) }, 500) }, 500)", 3600],
  ["craft-done", M("gear:craft") + "&bench", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => { [...document.querySelectorAll(\".mt\")].find((b) => b.textContent.includes(\"Greater Exalted Orb\")).click(); setTimeout(() => { document.querySelectorAll(\".out .t\")[0].click(); setTimeout(() => {  }, 500) }, 500) }, 500)", 3600],
  ["craft-instill", M("gear:craft") + "&bench=amulet", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => { [...document.querySelectorAll(\".ml .tabs button\")].at(-1).click(); setTimeout(() => { [...document.querySelectorAll(\".mt\")].find((b) => b.textContent.includes(\"Instill\")).click(); setTimeout(() => { { const i = document.querySelector(\".ip input\"); i.value = \"be\"; i.dispatchEvent(new Event(\"input\")); }; setTimeout(() => { document.querySelectorAll(\".an .hd\")[0].click(); setTimeout(() => {  }, 500) }, 500) }, 500) }, 500) }, 500)", 3600],
  ["craft-rune", M("gear:craft") + "&bench", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => { [...document.querySelectorAll(\".ml .tabs button\")][4].click(); setTimeout(() => { [...document.querySelectorAll(\".mt\")].find((b) => b.textContent.includes(\"soul core\")).click(); setTimeout(() => {  }, 500) }, 500) }, 500)", 3600],
  ["craft-saved", M("gear:craft") + "&bench", 830, 665, "document.querySelector(\".none .primary\").click(); setTimeout(() => { [...document.querySelectorAll(\".mt\")].find((b) => b.textContent.includes(\"Greater Exalted Orb\")).click(); setTimeout(() => { document.querySelectorAll(\".out .t\")[0].click(); setTimeout(() => { document.querySelector(\".ft .r\").click(); setTimeout(() => { document.querySelector(\".ft form button\").click(); setTimeout(() => { document.querySelectorAll(\"#page-actions button\")[1].click(); setTimeout(() => {  }, 500) }, 500) }, 500) }, 500) }, 500) }, 500)", 3600],
  ["craft-guide", M("gear:craft") + "&bench", 830, 665, "document.querySelectorAll(\"#page-actions button\")[1].click(); setTimeout(() => { [...document.querySelectorAll(\".sv section\")].at(-1).querySelector(\"button\").click(); setTimeout(() => {  }, 500) }, 500)", 3600],
  ["craft-free", M("gear:craft") + "&bench", 830, 665, "document.querySelectorAll(\"#page-actions button\")[0].click(); setTimeout(() => {  }, 500)", 3600],
  ["gear-currency", M("gear:currency")], ["gear-currency-find", M("gear:currency"), 830, 665, `const i = document.querySelector(".pt input"); i.value = "uncut skill"; i.dispatchEvent(new Event("input"))`], ["gear-effects", M("gear:currency"), 830, 665, `document.querySelectorAll(".cp .tabs button")[1].click()`], ["gear-effects-unique", M("gear:currency"), 830, 665, `document.querySelectorAll(".cp .tabs button")[1].click(); setTimeout(() => {document.querySelectorAll(".effects .seg button")[1].click(); setTimeout(() => document.querySelector(".side button")?.click(), 200); }, 200)`], ["gear-filter", M("gear:filter")], ...[1, 2, 3].map((i) => [`gear-filter-${i}`, M("gear:filter"), 830, 665, `document.querySelectorAll(".views button")[${i}].click()`]), ["gear-filter-auto", M("gear:filter"), 830, 665, `{ const s = document.querySelector(".lv select"); s.value = "auto"; s.dispatchEvent(new Event("change")); }`], ["gear-regex", M("gear:regex")], ["gear-trades", M("gear:trades")],
  ["build-overview", M("build:overview")], ["build-overview-none", M("build:overview") + "&char=none"],
  ["build-pin", M("build:overview"), 830, 665, `document.querySelector(".doll .slot").click()`],
  ["build-skills", M("build:overview"), 830, 665, `document.querySelector(".pl .lk").click(); setTimeout(() => document.querySelector(".sg").scrollIntoView(), 300)`], ["build-tree", M("build:tree")], ["build-tree-swap", M("build:tree") + "&s=swap"], ["build-tree-swap-del", M("build:tree") + "&s=swap", 830, 665, `document.querySelectorAll(".lg button")[2].click()`], ["build-tree-swap-off", M("build:tree") + "&s=swap", 830, 665, `document.querySelectorAll(".pw button")[1].click()`], ["w-tree-swap", "w=tree&s=swap", 1100, 800], ...[["add", 0], ["del", 7]].map(([n, i]) => [`w-tree-swap-${n}`, "w=tree&s=swap", 1100, 800, `document.querySelectorAll(".nc button")[${i}].dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 0 }))`, 2000]), ["build-upgrade", M("build:upgrade")], ["build-rank", M("build:upgrade") + "&gains"],
  ["build-find", M("build:upgrade"), 830, 665, `document.querySelector(".sr tbody button").click(); setTimeout(() => document.querySelector(".us .primary").click(), 300)`],
  ["build-gate", M("build:upgrade") + "&gate", 830, 665, `document.querySelector(".sr .primary").click(); setTimeout(() => (document.querySelector("main").scrollTop = 0), 800)`],
  ["now-gate", M("now:here") + "&gate", 830, 665, `document.querySelector(".ft button").click()`],
  ["build-item", M("build:upgrade"), 830, 665, `document.querySelectorAll(".ug > .tabs button")[1].click(); document.querySelector(".ic button").click()`],
  ["build-instill", M("build:upgrade"), 830, 665, `document.querySelectorAll(".ug > .tabs button")[2].click(); setTimeout(() => document.querySelector(".af button").click(), 200)`],
  ["build-library", M("build:library")],
  ["guide-campaign", M("guide:campaign")], ["guide-campaign-open", M("guide:campaign"), 830, 665, `document.querySelectorAll(".zt .zn")[2].click()`], ["guide-campaign-4", M("guide:campaign"), 830, 665, `document.querySelectorAll(".acts button")[3].click()`], ["guide-campaign-2", M("guide:campaign"), 830, 665, `document.querySelectorAll(".acts button")[1].click()`], ["guide-leveling", M("guide:leveling")], ["guide-leveling-2", M("guide:leveling"), 830, 665, `document.querySelectorAll(".nav button")[1].click(); document.querySelector("#page-actions button").click()`], ["guide-endgame", M("guide:endgame")], ...[1, 3, 5, 6, 7].map((i) => [`guide-eg-${i}`, M("guide:endgame"), 830, 665, `document.querySelectorAll(".eg .tabs button")[${i}].click(); setTimeout(() => document.querySelectorAll(".fold .fh")[0]?.click(), 200)`]), ["guide-atlas", M("guide:atlas")], ["guide-atlas-why", M("guide:atlas"), 830, 665, `document.querySelectorAll(".node")[2].click()`],
  ["set-general", M("settings:general")], ["set-game", M("settings:game")], ["set-keys", M("settings:keys")], ["set-data", M("settings:data")], ["set-data-run", M("settings:data"), 830, 665, `document.querySelector(".ln button").click(); setTimeout(() => (document.querySelector("main").scrollTop = 220), 500)`], ["set-legal", M("settings:legal")],
  ["w-item", "w=item", 520, 920], ["w-item-gear", "w=item&item=gear", 520, 920], ["w-item-unique", "w=item&item=unique", 520, 700], ["w-item-currency", "w=item&item=currency", 520, 500], ["w-item-waystone", "w=item&item=waystone", 520, 700], ["w-item-magic", "w=item&item=magic", 520, 760],
  ["w-item-stash", "w=item&item=currency", 520, 500, `document.querySelector(".ft button").click()`], ["w-item-stash-set", "w=item&item=currency", 520, 500, `document.querySelector(".ft button").click(); setTimeout(() => document.querySelector(".added button").click(), 300)`],
  ["w-item-found", "w=item", 520, 760, `document.querySelector(".big").click()`],
  ["w-itemtip", "w=itemtip", 700, 420], ["w-itemtip-tight", "w=itemtip&room=330", 460, 560],
  ["w-item-edit", "w=item&item=gear", 520, 900, `document.querySelector(".big").click(); setTimeout(() => document.querySelector(".sb .lk").click(), 500)`],
  ["w-item-menu", "w=item&item=magic", 520, 760, `document.querySelector(".mn button").click(); document.querySelector("summary").click()`],
  ["w-shop", "w=shop", 1000, 700],
  ["w-shop-found", "w=shop", 1000, 700, `document.querySelector(".find.primary").click()`],
  ["w-shop-narrow", "w=shop", 640, 700, `document.querySelector(".find.primary").click()`],
  ["w-shop-exchange", "w=shop", 1000, 700, `document.querySelectorAll(".root > .tabs button")[1].click(); setTimeout(() => document.querySelector(".ex .primary").click(), 200)`],
  ["w-shop-saved", "w=shop", 1000, 700, `document.querySelectorAll(".root > .tabs button")[2].click()`],
  ["w-quest", "w=quest", 460, 620], ["w-skills", "w=skills", 460, 620], ["w-endgame", "w=endgame", 460, 560], ["w-endgame-off", "w=endgame&s=nofollow", 460, 560],
  ...["sekhemas", "chaos", "map", "onetry", "boss", "sevira", "halls", "home"].map((x) => [`w-eg-${x}`, `w=endgame&at=${x}`, 460, 600]),
  ["w-eg-menu", "w=endgame&at=map", 460, 600, `document.querySelectorAll(".hb")[1].click()`],
  ["w-eg-find", "w=endgame&at=sekhemas", 460, 600, `{ const i = document.querySelector("input"); i.value = "bra"; i.dispatchEvent(new Event("input")); }`],
  ["w-eg-way", "w=endgame&at=map", 460, 600, `document.querySelectorAll(".hb")[1].click(); setTimeout(() => document.querySelectorAll(".menu button")[2].click(), 200)`],
  ["w-atlas", "w=atlas", 520, 640], ["w-trade", "w=trade", 500, 420], ["w-search", "w=search", 560, 360], ["w-bar", "w=bar", 120, 640],
  ...[["mid", 1], ["small", 2]].flatMap(([n, clicks]) => [[`w-bar-${n}`, false], [`w-bar-${n}-icons`, true]].map(([name, icons]) => [name, "w=bar", 120, 640,
    `document.querySelector(".more").click(); setTimeout(() => { for (let i = 0; i < ${clicks}; i++) document.querySelector(".size").click(); ${icons ? 'document.querySelector(".txt-on").click();' : ""} }, 200)`])),
  ["w-bar-row", "w=bar", 760, 120, `document.querySelector(".more").click(); setTimeout(() => { document.querySelector(".turn").click(); document.querySelector(".size").click(); document.querySelector(".size").click(); document.querySelector(".more").click(); }, 200)`],
];
const MEASURE = `(() => {
  const vis = (e) => { const r = e.getBoundingClientRect(); const s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.opacity !== "0"; };
  const own = (e) => [...e.childNodes].filter((n) => n.nodeType === 3 && n.textContent.trim()).map((n) => n.textContent.trim()).join(" ");
  const st = {}, split = [], over = [], clip = [], small = [], fam = {}; const lines = {};
  const name = (e) => e.tagName.toLowerCase() + (e.className && typeof e.className === "string" ? "." + e.className.trim().split(/\\s+/).join(".") : "");
  for (const e of document.querySelectorAll("#app *")) {
    if (!vis(e)) continue;
    const s = getComputedStyle(e), r = e.getBoundingClientRect(), t = own(e);
    if (t && e.tagName !== "OPTION" && e.tagName !== "STYLE") {
      const k = parseFloat(s.fontSize) + "/" + s.fontWeight; (st[k] ??= { n: 0, ex: [] }).n++; if (st[k].ex.length < 3) st[k].ex.push(t.slice(0, 24));
      const f = s.fontFamily.split(",")[0]; fam[f] = (fam[f] ?? 0) + 1;
      const lh = Math.round(parseFloat(s.lineHeight) / parseFloat(s.fontSize) * 100) / 100; lines[lh] = (lines[lh] ?? 0) + 1;
      // chữ vượt khung gần nhất có viền hoặc overflow
      const rg = document.createRange(); rg.selectNodeContents(e); const tr = rg.getBoundingClientRect();
      let p = e.parentElement; while (p && p !== document.body) { const ps = getComputedStyle(p), pr = p.getBoundingClientRect();
        const box = parseFloat(ps.borderLeftWidth) + parseFloat(ps.borderRightWidth) > 1 || /pane|panel|content/.test(p.className);
        if (box) { if (tr.right > pr.right + 1 || tr.left < pr.left - 1) over.push([name(e), t.slice(0, 30), Math.round(tr.right - pr.right), name(p)]); break; } p = p.parentElement; }
      // từ bị bẻ sang dòng dưới ("Flamewal/ker")
      if (r.height > parseFloat(s.fontSize) * 2 && (s.overflowWrap !== "normal" || s.wordBreak !== "normal")) for (const n of e.childNodes) if (n.nodeType === 3) for (const m of n.textContent.matchAll(/\\p{L}{4,}/gu)) {
        rg.setStart(n, m.index); rg.setEnd(n, m.index + m[0].length); if (new Set([...rg.getClientRects()].map((q) => Math.round(q.top))).size > 1) split.push([name(e), m[0]]);
      }
      if (e.scrollWidth > e.clientWidth + 1 && s.overflowX !== "visible") clip.push([name(e), t.slice(0, 40), e.scrollWidth - e.clientWidth]);
    }
    if ((e.tagName === "BUTTON" || e.getAttribute("role") === "button") && (r.height < 27 || r.width < 24)) small.push([name(e), Math.round(r.width) + "x" + Math.round(r.height), (e.textContent || e.title || "").trim().slice(0, 20)]);
  }
  const scrolls = [...document.querySelectorAll("#app *")].filter((e) => vis(e) && e.scrollHeight > e.clientHeight + 2 && /auto|scroll/.test(getComputedStyle(e).overflowY)).map((e) => [name(e), e.clientHeight, e.scrollHeight]);
  const cut = [...document.querySelectorAll("#app *")].filter((e) => vis(e) && e.scrollHeight > e.clientHeight + 2 && e.clientHeight < 120 && /auto|scroll|hidden/.test(getComputedStyle(e).overflowY)).map((e) => [name(e), e.clientHeight, e.scrollHeight]);
  const radii = {}, gaps = {}; for (const e of document.querySelectorAll("#app *")) if (vis(e)) { const s = getComputedStyle(e); if (parseFloat(s.borderTopWidth) > 0 && s.borderTopStyle !== "none" ) radii[s.borderTopLeftRadius] = (radii[s.borderTopLeftRadius] ?? 0) + 1; }
  return { st, fam, lines, split, over, clip: clip.slice(0, 12), small: small.slice(0, 12), scrolls, cut, radii };
})()`;
const port = 9361; const edge = spawn("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--remote-debugging-port=${port}`, `--user-data-dir=${fileURLToPath(new URL("../../../target/audit/prof", import.meta.url))}`, "about:blank"], { stdio: "ignore" });
let browserUrl = null; for (let i = 0; i < 60 && !browserUrl; i++) { await sleep(250); browserUrl = await fetch(`http://127.0.0.1:${port}/json/version`).then((r) => r.json()).then((v) => v.webSocketDebuggerUrl, () => null); }
async function connect(url) {
  const ws = new WebSocket(url); await new Promise((r) => (ws.onopen = r));
  let id = 0; const wait = new Map(); ws.onmessage = (e) => { const m = JSON.parse(e.data); wait.get(m.id)?.(m.result ?? m); };
  return (method, params = {}) => new Promise((r) => { wait.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
}
const browser = await connect(browserUrl);
/** Mỗi luồng một ngữ cảnh riêng: app nhớ trang trong localStorage, dùng chung là chụp nhầm trang. */
async function tab() {
  const { browserContextId } = await browser("Target.createBrowserContext");
  const { targetId } = await browser("Target.createTarget", { url: "about:blank", browserContextId });
  const send = await connect(`ws://127.0.0.1:${port}/devtools/page/${targetId}`);
  await send("Page.enable"); await send("Page.addScriptToEvaluateOnNewDocument", { source: `localStorage.setItem("ui.showViInline","${inline}")` });
  return send;
}
/** Trang đã vẽ và đứng yên: số phần tử không đổi trong 600 ms (máy bận thì chờ lâu hơn, tối đa 12 giây). */
async function ready(send) {
  let last = -1, still = 0;
  for (let i = 0; i < 60 && still < 3; i++) { await sleep(200); const n = (await send("Runtime.evaluate", { expression: "document.readyState === 'complete' ? document.querySelectorAll('#app *').length : 0", returnByValue: true })).result?.value ?? 0; still = n > 5 && n === last ? still + 1 : 0; last = n; }
}
const all = {}; const todo = P.filter(([n]) => !only.length || only.includes(n));
await Promise.all(Array.from({ length: Math.min(8, todo.length) }, async () => {
  const send = await tab();
  for (let x; (x = todo.shift()); ) {
    const [n, q, w, h, js, wait] = x; // js: bấm gì đó trước khi chụp
    await send("Emulation.setDeviceMetricsOverride", { width: q.startsWith("w=main") ? +W : q === "w=trade" ? Math.round(w * ZOOM) : w, height: q.startsWith("w=main") ? +H : Math.round(h * ZOOM), deviceScaleFactor: 1, mobile: false });
    await send("Page.navigate", { url: `http://localhost:1420/?${q}&lang=${lang}&zoom=${ZOOM}${process.env.QS ?? ""}` }); await ready(send);
    if (js) { await send("Runtime.evaluate", { expression: js }); await sleep(wait ?? 900); }
    await send("Runtime.evaluate", { expression: "document.fonts.ready.then(() => new Promise((r) => setTimeout(r, 150)))", awaitPromise: true }); // chữ chưa nạp thì ảnh trống
    const r = await send("Runtime.evaluate", { expression: MEASURE, returnByValue: true }); all[n] = r.result?.value ?? r;
    const s = await send("Page.captureScreenshot", { format: "png" }); writeFileSync(`${OUT}${n}.png`, Buffer.from(s.data, "base64"));
  }
}));
for (const [n] of P) if (all[n]) { const r = all[n]; console.log(n.padEnd(16), Object.keys(r.st ?? {}).length ? "" : "!! TRỐNG", Object.keys(r.st ?? {}).join(" "), "| tràn", r.over?.length, "| cắt", r.clip?.length, "| bẻ từ", (r.split ?? []).map((x) => x[1]).join(",") || 0, "| nút nhỏ", r.small?.length, "| cuộn", (r.scrolls ?? []).map((x) => `${x[1]}/${x[2]}`).join(" ")); }
writeFileSync(`${OUT}report.json`, JSON.stringify(all, null, 1)); edge.kill(); process.exit(0);
