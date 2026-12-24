// Dịch offline dòng chỉ số (node cây + mod món đồ) sang tiếng Việt bằng HY-MT chạy trong LM Studio → src/data/stat-vi.json.
// App chỉ tra file này, không gọi model khi chạy. Chạy lại được: câu đã dịch được giữ, chỉ dịch câu còn thiếu.
//   node scripts/translate-stats.mjs [--limit N] [--conc 3] [--retry-failed] [--redo-term "<cụm>"] [--model hy-mt2-7b]
// Cách giữ chất lượng (HY-MT là model dịch, ít làm theo chỉ dẫn):
//  - Gom câu thành mẫu: số → '#'. Khi dịch, mỗi '#' thay bằng một số mẫu riêng (11, 23, 37…) để model thấy câu tự nhiên,
//    rồi dò lại vị trí các số đó trong bản dịch → {0}, {1}… (giữ đúng thứ tự dù tiếng Việt đảo vị trí).
//  - Thuật ngữ: đưa các cụm trong scripts/stat-glossary.json có mặt trong câu vào prompt "Refer to the following translations"
//    (kiểu can thiệp thuật ngữ của Hunyuan-MT).
//  - Kiểm tự động: 1 dòng, đủ và đúng số mẫu, cùng số dấu %, không chép lại tiếng Anh, độ dài hợp lý; trượt → thử lại
//    (nhiệt độ cao hơn), vẫn trượt → ghi vào `failed`, app hiện tiếng Anh.
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const OUT = join(root, "src", "data", "stat-vi.json");
const arg = (k, d) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1] : d; };
const has = (k) => process.argv.includes(k);
const MODEL = arg("--model", "hy-mt3-1.8b");
const API = arg("--api", "http://127.0.0.1:1234/v1/chat/completions");
const CONC = Number(arg("--conc", "3"));
const LIMIT = Number(arg("--limit", "0"));
const LUA = arg("--lua", join(process.env.LOCALAPPDATA ?? "", "pob4agents2", "engine", "PoE2", "Data", "TradeSiteStats.lua"));

export const normalize = (line) =>
  line.trim().replace(/\[([^\]|]*\|)?([^\]]*)\]/g, "$2").replace(/\d+(?:\.\d+)?/g, "#");

// ---- nguồn mẫu câu ----
const tree = JSON.parse(readFileSync(join(root, "public", "tree", "tree.json"), "utf8"));
const freq = new Map();
for (const n of Object.values(tree.nodes))
  for (const s of n.s ?? []) for (const l of s.split("\n")) { const t = normalize(l); if (t) freq.set(t, (freq.get(t) ?? 0) + 1); }
const order = [...freq.entries()].sort((a, b) => b[1] - a[1]).map(([t]) => t);
if (existsSync(LUA)) {
  const lua = readFileSync(LUA, "utf8");
  const re = /\["text"\] = "((?:[^"\\]|\\.)*)",\s*\["type"\] = "([^"]+)"/g;
  const seen = new Set(order);
  for (const m of lua.matchAll(re)) {
    if (m[2] === "pseudo") continue;
    for (const l of m[1].replace(/\\n/g, "\n").replace(/\\"/g, '"').split("\n")) {
      const t = normalize(l);
      if (t && !seen.has(t)) { seen.add(t); order.push(t); }
    }
  }
} else console.warn(`không thấy ${LUA} — chỉ dịch câu của cây passive`);

// ---- thuật ngữ ----
const gloss = Object.entries(JSON.parse(readFileSync(join(here, "stat-glossary.json"), "utf8")).terms)
  .sort((a, b) => b[0].length - a[0].length);
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
function termsFor(text) {
  let rest = text; const out = [];
  for (const [en, vi] of gloss) {
    const re = new RegExp(`\\b${esc(en)}\\b`, "i");
    if (re.test(rest)) { out.push(`${en} translated as ${vi}`); rest = rest.replace(new RegExp(`\\b${esc(en)}\\b`, "gi"), " "); }
  }
  return out;
}
const glossWords = new Set(gloss.flatMap(([, vi]) => vi.match(/[A-Za-z]+/g) ?? []).map((w) => w.toLowerCase()));

// ---- dịch 1 mẫu ----
const SAMPLES = [11, 23, 37, 47, 59, 71, 83, 97, 13, 29];
async function callModel(prompt, temperature) {
  const r = await fetch(API, {
    method: "POST", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ model: MODEL, messages: [{ role: "user", content: prompt }], temperature, max_tokens: 300 }),
  });
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  return (await r.json()).choices[0].message.content.trim();
}
export function check(src, sample, out, k) {
  if (!out || /[\n|]/.test(out)) return "nhiều dòng/rỗng";
  for (let i = 0; i < k; i++) {
    const c = out.match(new RegExp(`(?<![\\d.])${SAMPLES[i]}(?![\\d.])`, "g"))?.length ?? 0;
    if (c !== 1) return `số ${SAMPLES[i]} xuất hiện ${c} lần`;
  }
  const other = out.replace(new RegExp(`(?<![\\d.])(${SAMPLES.slice(0, k).join("|")})(?![\\d.])`, "g"), "").match(/\d/);
  if (other) return "có số lạ";
  if ((src.match(/%/g) ?? []).length !== (out.match(/%/g) ?? []).length) return "lệch dấu %";
  // Chỉ tính từ thường bị chép lại; tên riêng viết hoa (Arcane Surge, Puppet Master) giữ tiếng Anh là chấp nhận được.
  const srcWords = new Set((sample.match(/\b[a-z][A-Za-z]{3,}/g) ?? []).map((w) => w.toLowerCase()));
  const copied = (out.match(/[A-Za-z]{4,}/g) ?? []).filter((w) => srcWords.has(w.toLowerCase()) && !glossWords.has(w.toLowerCase()));
  if (copied.length >= 2) return `còn tiếng Anh: ${copied.join(" ")}`;
  if (out.length > sample.length * 3 + 40) return "dài bất thường";
  return null;
}
async function translate(tpl) {
  const k = (tpl.match(/#/g) ?? []).length;
  if (k > SAMPLES.length) return { err: "quá nhiều số" };
  let i = 0;
  const sample = tpl.replace(/#/g, () => String(SAMPLES[i++]));
  const terms = termsFor(sample);
  const prompt = (terms.length ? `Refer to the following translations:\n${terms.join("\n")}\n\n` : "") +
    `Translate the following segment into Vietnamese, without additional explanation.\n\n${sample}`;
  let err = null;
  for (const t of [0.1, 0.5, 0.8]) {
    const out = (await callModel(prompt, t)).replace(/^["“]|["”]$/g, "").replace(/\.$/, "");
    err = check(tpl, sample, out, k);
    if (!err) {
      let vi = out;
      for (let j = 0; j < k; j++) vi = vi.replace(new RegExp(`(?<![\\d.])${SAMPLES[j]}(?![\\d.])`), `{${j}}`);
      return { vi: vi.charAt(0).toUpperCase() + vi.slice(1) };
    }
  }
  return { err };
}

// ---- vòng chính ----
const db = existsSync(OUT) ? JSON.parse(readFileSync(OUT, "utf8")) : { entries: {}, failed: {} };
db.entries ??= {}; db.failed ??= {};
const redo = arg("--redo-term", null);
if (redo) for (const k of Object.keys(db.entries)) if (new RegExp(`\\b${esc(redo)}\\b`, "i").test(k)) delete db.entries[k];
// Câu chủ yếu là tên riêng → app tự ghép (src/statVi.ts RULES), không đưa model dịch theo nghĩa đen.
const SKIP = [/^Allocates /, /Level of all .+ Skills$/, /^Grants Skill:/, /<[a-z]+>|\{/];
const skipped = order.filter((t) => SKIP.some((r) => r.test(t)));
for (const t of skipped) { delete db.entries[t]; delete db.failed[t]; }
let todo = order.filter((t) => !SKIP.some((r) => r.test(t)) && !(t in db.entries) && (has("--retry-failed") || !(t in db.failed)));
if (LIMIT) todo = todo.slice(0, LIMIT);
console.log(`mẫu: ${order.length}, đã có: ${Object.keys(db.entries).length}, trượt trước: ${Object.keys(db.failed).length}, cần dịch: ${todo.length}`);
const OVR = join(here, "stat-vi-overrides.json");
const overrides = existsSync(OVR) ? JSON.parse(readFileSync(OVR, "utf8")).entries ?? {} : {};
const save = () => {
  for (const [k, v] of Object.entries(overrides)) { db.entries[k] = v; delete db.failed[k]; }
  db.manual = Object.keys(overrides).length;
  db.source = "Node cây (bộ export GGG) + TradeSiteStats.lua của PoB2; dịch máy bằng HY-MT, kiểm tự động";
  db.model = MODEL; db.generatedAt = new Date().toISOString();
  writeFileSync(OUT, JSON.stringify(db, null, 0));
};
let done = 0, ok = 0, bad = 0; const t0 = Date.now();
async function worker() {
  while (todo.length) {
    const tpl = todo.shift();
    try {
      const r = await translate(tpl);
      if (r.vi) { db.entries[tpl] = r.vi; delete db.failed[tpl]; ok++; } else { db.failed[tpl] = r.err; bad++; }
    } catch (e) { db.failed[tpl] = String(e.message ?? e); bad++; }
    if (++done % 25 === 0) {
      save();
      const rate = done / ((Date.now() - t0) / 1000);
      console.log(`${done} xong (đạt ${ok}, trượt ${bad}) · ${rate.toFixed(2)} câu/s · còn ~${Math.round(todo.length / rate / 60)} phút`);
    }
  }
}
await Promise.all(Array.from({ length: CONC }, worker));
save();
console.log(`xong: đạt ${ok}, trượt ${bad}. File: ${OUT}`);
