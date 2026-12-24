// Tạo src/data/stat-vi.json (bảng app tra) từ scripts/stat-vi-src.json (câu Anh có đánh dấu + câu Việt).
//   npm run gen:stat-vi
import { readFileSync, writeFileSync } from "node:fs";

const src = JSON.parse(readFileSync(new URL("./stat-vi-src.json", import.meta.url), "utf8"));
const entries = Object.fromEntries(Object.entries(src.entries).map(([k, e]) => [k, e.vi]));
writeFileSync(new URL("../src/data/stat-vi.json", import.meta.url), JSON.stringify({ source: src.source, entries }));
console.log(`${Object.keys(entries).length} câu`);
