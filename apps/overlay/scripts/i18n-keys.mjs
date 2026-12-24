// Liệt kê chữ chưa dịch và khoá thừa. `node scripts/i18n-keys.mjs [--write <file>]` ghi danh sách chưa dịch ra JSON.
import { writeFileSync } from "node:fs";
import { contentKeys, readDict, rustKeys, uiKeys } from "./i18n-core.mjs";

const out = {};
for (const [name, keys] of [["ui", uiKeys()], ["content", contentKeys()], ["rust", rustKeys()]]) {
  const dict = readDict(name);
  out[name] = Object.fromEntries([...keys].filter(([k]) => !(k in dict)).map(([k, f]) => [k, [...f].join(" ")]));
  console.log(`${name}: ${keys.size} khoá, thiếu ${Object.keys(out[name]).length}`);
}
const i = process.argv.indexOf("--write");
if (i > 0) writeFileSync(process.argv[i + 1], JSON.stringify(out, null, 1));
