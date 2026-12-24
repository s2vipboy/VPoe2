// Sinh src-tauri/data/trade-stats.json và trade-items.json từ dữ liệu công khai của chợ GGG (không đăng nhập).
// Dùng cho Kiểm giá (câu mod → id chỉ số) và gợi ý trong bảng Chợ. Chạy: npm run gen:trade-stats
import { writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const DATA = join(dirname(fileURLToPath(import.meta.url)), "..", "src-tauri", "data");
const API = "https://www.pathofexile.com/api/trade2/data/";
async function get(name) {
  const r = await fetch(API + name, { headers: { "User-Agent": "VPoe2-gen", Accept: "application/json" } });
  if (!r.ok) throw new Error(`${name}: HTTP ${r.status}`);
  return (await r.json()).result;
}
/** Mỗi dòng dữ liệu một dòng file để diff đọc được. */
function save(file, source, key, rows, least) {
  if (rows.length < least) throw new Error(`${file}: chỉ có ${rows.length} dòng, định dạng đổi?`);
  const head = JSON.stringify({ source, generatedAt: new Date().toISOString() }).slice(0, -1);
  writeFileSync(join(DATA, file), `${head},"${key}":[\n${rows.map((r) => JSON.stringify(r)).join(",\n")}\n]}\n`);
  console.log(`${rows.length} dòng → ${file}`);
}

const seen = new Set();
const stats = (await get("stats")).flatMap((g) => g.entries)
  .filter((e) => e.type !== "sanctum" && !seen.has(e.id) && seen.add(e.id))
  .map((e) => [e.id, e.text, e.type]);
save("trade-stats.json", API + "stats", "stats", stats, 5000);

const items = (await get("items")).flatMap((g) => g.entries.map((e) => (e.name ? [g.id, e.type, e.name] : [g.id, e.type])));
save("trade-items.json", API + "items", "items", items, 2000);
