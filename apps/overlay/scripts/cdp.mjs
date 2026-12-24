// Công cụ kiểm overlay qua Chrome DevTools Protocol (không cần game).
// Chạy exe với env WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333, rồi:
//   node scripts/cdp.mjs list
//   node scripts/cdp.mjs <label> eval "<js biểu thức, có thể await>"
//   node scripts/cdp.mjs <label> shot <file.png>
//   node scripts/cdp.mjs <label> console [ms]   (tải lại trang, in lỗi + console)
// <label> = main | item | guide (nhãn cửa sổ Tauri).
import { writeFileSync } from "node:fs";

const PORT = process.env.CDP_PORT ?? "9333";
const [, , label, cmd, arg] = process.argv;

async function targets() {
  const r = await fetch(`http://127.0.0.1:${PORT}/json`);
  return (await r.json()).filter((t) => t.type === "page");
}

function connect(url) {
  return new Promise((resolve, reject) => {
    const ws = new WebSocket(url);
    let id = 0;
    const pending = new Map();
    const events = [];
    ws.onmessage = (ev) => {
      const m = JSON.parse(ev.data);
      if (m.method) events.push(m);
      if (m.id && pending.has(m.id)) {
        pending.get(m.id)(m);
        pending.delete(m.id);
      }
    };
    ws.onerror = reject;
    ws.onopen = () =>
      resolve({
        send: (method, params = {}) =>
          new Promise((res) => {
            const i = ++id;
            pending.set(i, res);
            ws.send(JSON.stringify({ id: i, method, params }));
          }),
        close: () => ws.close(),
        events,
      });
  });
}

async function evalIn(c, expr) {
  const m = await c.send("Runtime.evaluate", {
    expression: `(async () => { return (${expr}); })()`,
    awaitPromise: true,
    returnByValue: true,
  });
  if (m.result?.exceptionDetails) {
    return { error: m.result.exceptionDetails.exception?.description ?? m.result.exceptionDetails.text };
  }
  return m.result?.result?.value;
}

async function byLabel(want) {
  for (const t of await targets()) {
    const c = await connect(t.webSocketDebuggerUrl);
    const l = await evalIn(c, "window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label ?? null");
    if (l === want) return c;
    c.close();
  }
  throw new Error(`không thấy cửa sổ '${want}'`);
}

if (label === "list") {
  for (const t of await targets()) {
    const c = await connect(t.webSocketDebuggerUrl);
    console.log(await evalIn(c, "window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label ?? null"), t.url);
    c.close();
  }
} else {
  const c = await byLabel(label);
  if (cmd === "eval") {
    console.log(JSON.stringify(await evalIn(c, arg), null, 1));
  } else if (cmd === "console") {
    // Tải lại trang và in lỗi/console trong vài giây đầu.
    await c.send("Runtime.enable");
    await c.send("Page.enable");
    await c.send("Page.reload", { ignoreCache: true });
    await new Promise((r) => setTimeout(r, Number(arg ?? 4000)));
    for (const e of c.events) {
      if (e.method === "Runtime.exceptionThrown") console.log("EXC", e.params.exceptionDetails.exception?.description ?? e.params.exceptionDetails.text);
      if (e.method === "Runtime.consoleAPICalled") console.log(e.params.type.toUpperCase(), e.params.args.map((a) => a.value ?? a.description).join(" "));
    }
  } else if (cmd === "shot") {
    const m = await c.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(arg, Buffer.from(m.result.data, "base64"));
    console.log("ok", arg);
  }
  c.close();
}
process.exit(0);
