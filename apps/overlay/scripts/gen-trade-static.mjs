// Sinh src-tauri/data/trade-static.json từ https://www.pathofexile.com/api/trade2/data/static (danh mục currency/vật phẩm
// sàn của chợ: id dùng khi tìm, tên tiếng Anh, đường dẫn icon trên CDN GGG). Dùng cho T3 (giá trị kho) và V4 (icon).
// Chạy: npm run gen:trade-static   (tuỳ chọn --file <static.json đã tải> để không gọi mạng)
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, "..", "src-tauri", "data", "trade-static.json");
const URL_STATIC = "https://www.pathofexile.com/api/trade2/data/static";
const i = process.argv.indexOf("--file");

const raw = i > 0
  ? JSON.parse(readFileSync(process.argv[i + 1], "utf8"))
  : await (await fetch(URL_STATIC, { headers: { "User-Agent": "poe2-build-advisor/dev (data script)" } })).json();

const entries = [];
for (const g of raw.result ?? []) {
  for (const e of g.entries ?? []) {
    if (!e.id || e.id === "sep" || !e.text) continue;
    entries.push({ id: e.id, text: e.text, group: g.id, image: e.image ?? null });
  }
}
if (entries.length < 200) throw new Error(`chỉ có ${entries.length} mục — định dạng đổi?`);
mkdirSync(dirname(OUT), { recursive: true });
writeFileSync(OUT, JSON.stringify({ source: URL_STATIC, generatedAt: new Date().toISOString(), imageBase: "https://web.poecdn.com", entries }));
console.log(`${entries.length} mục →`, OUT);
