// Chép ảnh bố cục vùng campaign từ Exile-UI (MIT) vào public/zones với tên chuẩn hoá.
// Dùng: npm run copy:zones   (EXILE_UI_DIR = gốc repo exile-ui, mặc định ../ref/exile-ui cạnh repo)
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = process.env.EXILE_UI_DIR || join(dirname(fileURLToPath(import.meta.url)), "../../../../ref/exile-ui");
const src = join(root, "img", "GUI", "act-decoder", "zones 2");
const out = join(dirname(fileURLToPath(import.meta.url)), "..", "public", "zones");

if (!existsSync(src)) {
  console.error("Không thấy thư mục nguồn:", src);
  process.exit(1);
}
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });

const zones = {};
let n = 0;
for (const f of readdirSync(src)) {
  if (!/\.jpg$/i.test(f)) continue;
  copyFileSync(join(src, f), join(out, f.replace(/ /g, "__").toLowerCase()));
  n++;
  const base = f.replace(/\.jpg$/i, "");
  const sp = base.indexOf(" ");
  if (sp < 0) continue; // explanation.jpg
  const code = base.slice(0, sp).toUpperCase();
  (zones[code] ??= []).push(base.slice(sp + 1));
}
const cmp = (a, b) => a.localeCompare(b, "en", { numeric: true });
for (const k of Object.keys(zones)) zones[k].sort(cmp);

writeFileSync(
  join(out, "index.json"),
  JSON.stringify({
    source: "https://github.com/Lailloken/Exile-UI",
    license: "MIT (c) 2022 Lailloken; zone screenshots (c) Grinding Gear Games",
    generatedAt: new Date().toISOString(),
    zones,
  }),
);
const lic = readFileSync(join(root, "LICENSE.md"), "utf8");
writeFileSync(
  join(out, "NOTICE.txt"),
  `Zone layout images from Exile-UI (https://github.com/Lailloken/Exile-UI)\n\n${lic}\n\nZone screenshots © Grinding Gear Games; used with attribution, not for sale.\n`,
);

let bytes = 0;
for (const f of readdirSync(out)) bytes += statSync(join(out, f)).size;
console.log(`${n} ảnh, ${Object.keys(zones).length} vùng, ${(bytes / 1048576).toFixed(1)} MB -> ${out}`);
