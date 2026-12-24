// Tìm và bọc chữ tiếng Việt trong mã nguồn. Dùng bởi plugin Vite (vite.config.ts), scripts/i18n-keys.mjs và test/i18n.test.mjs.
// Khoá = chuỗi trong mã nguồn; biểu thức chèn vào thành {0}, {1}…
import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { parse as parseSfc } from "@vue/compiler-sfc";
import ts from "typescript";

export const ROOT = fileURLToPath(new URL("..", import.meta.url)).replace(/\\/g, "/").replace(/\/$/, "");
export const VI = /[àáảãạăắằẳẵặâấầẩẫậđèéẻẽẹêếềểễệìíỉĩịòóỏõọôốồổỗộơớờởỡợùúủũụưứừửữựỳýỷỹỵ]/i;
/** Từ điển Việt cho người đọc tiếng Việt, hoặc dữ liệu giả: không bọc. */
const SKIP = [/\/dev\//, /\/i18n\.ts$/, /\/terms\.ts$/, /\/statVi\.ts$/, /\/itemArt\.ts$/, /\.d\.ts$/, /\.test\.ts$/];
/** JSON nội dung được dịch từng chuỗi khi nạp. */
export const JSON_FILES = [
  "facts-vi", "campaign", "map-mods", "credits", "endgame/atlas-plans", "endgame/bosses", "endgame/farms", "endgame/maps",
  "endgame/progress", "endgame/sources", "endgame/tablets", "endgame/trial-ratings", "endgame/trials", "endgame/waystones",
].map((n) => `${ROOT}/src/data/${n}.json`);

export const isSource = (file) => /\.(vue|ts)$/.test(file) && !SKIP.some((r) => r.test(file));

/** Chuỗi JS không có ký tự nào phải thoát trong thuộc tính HTML hay {{ }}. */
const lit = (s) => `'${s.replace(/\\/g, "\\\\").replace(/\n/g, "\\n").replace(/[<>&"'{}]/g, (c) => `\\x${c.charCodeAt(0).toString(16)}`)}'`;

function apply(code, edits) {
  let out = "", at = 0;
  for (const e of [...edits].sort((a, b) => a.start - b.start)) {
    out += code.slice(at, e.start) + e.text;
    at = e.end;
  }
  return out + code.slice(at);
}

/** `want(khoá)` quyết định bọc hay không. Trả về các chỗ sửa, toạ độ tính từ `base`. */
function jsEdits(code, base, want) {
  const src = ts.createSourceFile("x.ts", code, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const edits = [];
  const inner = (node) => {
    const start = node.getStart(src);
    return apply(node.getText(src), jsEditsOf(node).map((e) => ({ ...e, start: e.start - base - start, end: e.end - base - start })));
  };
  const jsEditsOf = (node) => {
    const list = [];
    visit(node, list);
    return list;
  };
  const put = (node, list, text) => list.push({ start: base + node.getStart(src), end: base + node.getEnd(), text });
  function visit(n, list) {
    if (ts.isTypeNode(n) || ts.isImportDeclaration(n) || ts.isExportDeclaration(n) || ts.isInterfaceDeclaration(n) || ts.isTypeAliasDeclaration(n) || ts.isTaggedTemplateExpression(n)) return;
    if (ts.isStringLiteral(n) || ts.isNoSubstitutionTemplateLiteral(n)) {
      if (n.parent && (ts.isPropertyAssignment(n.parent) || ts.isMethodDeclaration(n.parent)) && n.parent.name === n) return;
      if (want(n.text)) put(n, list, `__t(${lit(n.text)})`);
      return;
    }
    if (ts.isTemplateExpression(n)) {
      const key = n.head.text + n.templateSpans.map((s, i) => `{${i}}${s.literal.text}`).join("");
      if (want(key)) {
        put(n, list, `__f(${[lit(key), ...n.templateSpans.map((s) => inner(s.expression))].join(", ")})`);
        return;
      }
    }
    ts.forEachChild(n, (c) => visit(c, list));
  }
  visit(src, edits);
  return edits;
}

const broken = (code) => ts.createSourceFile("x.ts", code, ts.ScriptTarget.Latest, false, ts.ScriptKind.TS).parseDiagnostics.length > 0;

/** Biểu thức trong template: có thể là biểu thức, object, hoặc câu lệnh của @sự-kiện. */
function exprEdits(code, base, want) {
  if (!/["'`]/.test(code)) return [];
  return broken(`(${code})`) ? jsEdits(code, base, want) : jsEdits(`(${code})`, base - 1, want);
}

const ATTR_SKIP = /^(class|id|type|key|ref|is|name|style|src|href|role|icon|slot|autocomplete|mode|kind)$/;

function vueEdits(code, want) {
  const { descriptor } = parseSfc(code, { sourceMap: false, ignoreEmpty: false });
  const edits = [];
  const walk = (node) => {
    for (const p of node.props ?? []) {
      if (p.type === 6) {
        const key = p.value?.content;
        if (key && !ATTR_SKIP.test(p.name) && want(key)) edits.push({ start: p.loc.start.offset, end: p.loc.end.offset, text: `:${p.name}="__t(${lit(key)})"` });
      } else if (p.name === "for" && p.forParseResult) {
        const e = p.forParseResult.source;
        edits.push(...exprEdits(code.slice(e.loc.start.offset, e.loc.end.offset), e.loc.start.offset, want));
      } else if (p.exp && p.name !== "slot") {
        edits.push(...exprEdits(code.slice(p.exp.loc.start.offset, p.exp.loc.end.offset), p.exp.loc.start.offset, want));
      }
    }
    const kids = node.children ?? [];
    for (let i = 0; i < kids.length; i++) {
      if (kids[i].type !== 2 && kids[i].type !== 5) { walk(kids[i]); continue; }
      let j = i;
      while (j + 1 < kids.length && (kids[j + 1].type === 2 || kids[j + 1].type === 5)) j++;
      textRun(kids.slice(i, j + 1));
      i = j;
    }
  };
  const textRun = (run) => {
    const start = run[0].loc.start.offset, end = run[run.length - 1].loc.end.offset;
    let n = 0;
    const all = run.map((k) => (k.type === 2 ? k.content : `{${n++}}`)).join("").replace(/\s+/g, " ");
    const key = all.trim();
    const exprs = run.filter((k) => k.type === 5).map((k) => ({ at: k.content.loc.start.offset, code: code.slice(k.content.loc.start.offset, k.content.loc.end.offset) }));
    if (run.some((k) => k.type === 2 && k.content.trim()) && want(key)) {
      const args = exprs.map((e) => apply(e.code, exprEdits(e.code, 0, want)));
      const call = args.length ? `__f(${[lit(key), ...args].join(", ")})` : `__t(${lit(key)})`;
      edits.push({ start, end, text: `${all.startsWith(" ") ? " " : ""}{{ ${call} }}${all.endsWith(" ") ? " " : ""}` });
    } else for (const e of exprs) edits.push(...exprEdits(e.code, e.at, want));
  };
  if (descriptor.template?.ast) walk(descriptor.template.ast);
  for (const s of [descriptor.script, descriptor.scriptSetup]) if (s) edits.push(...jsEdits(s.content, s.loc.start.offset, want));
  const script = descriptor.scriptSetup ?? descriptor.script;
  return { edits, head: script ? script.loc.start.offset : null };
}

const IMPORT = 'import { tr as __t, trf as __f } from "/src/i18n.ts";';

export function transform(code, file, want) {
  if (file.endsWith(".vue")) {
    const { edits, head } = vueEdits(code, want);
    if (!edits.length) return null;
    if (head == null) throw new Error(`${file}: có chữ cần dịch nhưng không có <script>`);
    return apply(code, [...edits, { start: head, end: head, text: `\n${IMPORT}` }]);
  }
  const edits = jsEdits(code, 0, want);
  return edits.length ? `${IMPORT}\n${apply(code, edits)}` : null;
}

function files(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(join(dir, e.name)) : [join(dir, e.name).replace(/\\/g, "/")]));
}

/** Mọi khoá trong giao diện → các file dùng nó. `want` mặc định: có dấu tiếng Việt. */
export function uiKeys(want = (k) => VI.test(k)) {
  const keys = new Map();
  for (const f of files(`${ROOT}/src`).filter(isSource)) {
    transform(readFileSync(f, "utf8"), f, (k) => {
      if (!want(k)) return false;
      keys.set(k, (keys.get(k) ?? new Set()).add(relative(ROOT, f).replace(/\\/g, "/")));
      return true;
    });
  }
  return keys;
}

export function contentKeys(want = (k) => VI.test(k)) {
  const keys = new Map();
  for (const f of JSON_FILES) {
    const walk = (v) => {
      if (Array.isArray(v)) v.forEach(walk);
      else if (typeof v === "string") { if (want(v)) keys.set(v, (keys.get(v) ?? new Set()).add(f.split("/data/")[1])); }
      // `vi` = bản Việt đi kèm chữ gốc: giao diện tiếng Anh dùng `en`.
      else if (v && typeof v === "object") for (const [k, x] of Object.entries(v)) if (k !== "vi") walk(x);
    };
    walk(JSON.parse(readFileSync(f, "utf8")));
  }
  return keys;
}

/** Chuỗi trong mã Rust, bỏ chú thích và khối `#[cfg(test)] mod`. */
export function rustStrings(code) {
  const out = [];
  let i = 0, skipDepth = 0, depth = 0, pendingTest = false;
  while (i < code.length) {
    const c = code[i];
    if (code.startsWith("//", i)) { i = code.indexOf("\n", i); if (i < 0) break; continue; }
    if (code.startsWith("/*", i)) { i = code.indexOf("*/", i) + 2; continue; }
    if (code.startsWith("#[cfg(test)]", i)) { pendingTest = true; i += 12; continue; }
    const raw = /^b?r(#*)"/.exec(code.slice(i, i + 8));
    if (raw && !/\w/.test(code[i - 1] ?? "")) {
      const close = `"${raw[1]}`, from = i + raw[0].length, to = code.indexOf(close, from);
      if (!skipDepth) out.push(code.slice(from, to));
      i = to + close.length;
      continue;
    }
    if (c === '"') {
      let j = i + 1, s = "";
      while (code[j] !== '"') {
        if (code[j] !== "\\") { s += code[j++]; continue; }
        const e = code[j + 1];
        if (e === "\n" || e === "\r") { j += 2; while (/\s/.test(code[j])) j++; continue; }
        s += { n: "\n", t: "\t", r: "\r", 0: "\0" }[e] ?? e;
        j += 2;
      }
      if (!skipDepth) out.push(s);
      i = j + 1;
      continue;
    }
    if (c === "'") {
      const m = /^'(\\u\{[0-9a-fA-F]+\}|\\.|[^\\'])'/su.exec(code.slice(i, i + 14));
      i += m ? m[0].length : 1;
      continue;
    }
    if (c === ";" && pendingTest && !skipDepth) pendingTest = false;
    if (c === "{") { depth++; if (pendingTest && !skipDepth) { skipDepth = depth; pendingTest = false; } }
    if (c === "}") { if (skipDepth === depth) skipDepth = 0; depth--; }
    i++;
  }
  return out;
}

/** `format!("… {x:.0} …")` → khoá với {0}, {1}…; bỏ ký tự \0 cuối của chuỗi Win32. */
export function rustKey(s) {
  let n = 0;
  return s.replace(/\0$/, "").replace(/\{\{|\}\}|\{[^{}]*\}/g, (m) => (m === "{{" ? "{" : m === "}}" ? "}" : `{${n++}}`));
}

/** Chỉ ghi ra log: không dịch. */
const RUST_SKIP = /^(bảng (\{0\}|quest|bar|trade): |(wear_item|price_check|upgrade_room|upgrade_draft|currency_quote) \w+=\{0\} lỗi|\w+ (check )?lỗi: \{0\}$|đăng ký hotkey: |mở (Chợ lỗi|lần 2)|copy ok|level sync lỗi|đã cài item filter |(tự cập nhật|kiểm) (item filter|tỉ giá) lỗi|\{0\} bỏ qua: game|không tạo được icon khay|khởi động$|lỗi khi chạy|tạo cửa sổ Chợ với|ghi lịch sử trade|watcher: |WebView2 (sập|của)|trang \{0\} sập|không theo dõi được WebView2)/;

export function rustKeys() {
  const keys = new Map();
  for (const f of files(`${ROOT}/src-tauri/src`).filter((x) => x.endsWith(".rs") && !x.endsWith("/tradelang.rs")) /* câu nhắn sẵn bằng tiếng khác */) {
    for (const s of rustStrings(readFileSync(f, "utf8"))) {
      if (VI.test(s) && !RUST_SKIP.test(rustKey(s))) keys.set(rustKey(s), (keys.get(rustKey(s)) ?? new Set()).add(f.split("/").pop()));
    }
  }
  return keys;
}

export const readDict = (name) => JSON.parse(readFileSync(`${ROOT}/src/i18n/${name}.en.json`, "utf8"));
