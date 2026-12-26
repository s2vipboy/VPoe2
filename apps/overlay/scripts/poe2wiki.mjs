// Đọc PoE2 Wiki (www.poe2wiki.net) qua API công khai của MediaWiki. Chữ trên wiki: CC BY-NC-SA 3.0, phải ghi nguồn.
// Dùng ở gen-poe2wiki.mjs và fetch-atlas.mjs. Tối đa 1 lượt mỗi giây.
const API = "https://www.poe2wiki.net/api.php";
export const WIKI = "https://www.poe2wiki.net/wiki/";
export const LICENSE = "CC BY-NC-SA 3.0";
export const SOURCE = "PoE2 Wiki (www.poe2wiki.net)";

let last = 0;
export async function api(params) {
  await new Promise((r) => setTimeout(r, Math.max(0, last + 1000 - Date.now())));
  last = Date.now();
  const url = `${API}?${new URLSearchParams({ format: "json", formatversion: "2", maxlag: "5", ...params })}`;
  const r = await fetch(url, { headers: { "User-Agent": "VPoe2 data script" } });
  if (!r.ok) throw new Error(`PoE2 Wiki: HTTP ${r.status}`);
  const j = await r.json();
  if (j.error) throw new Error(`PoE2 Wiki: ${j.error.info}`);
  return j;
}

/** Cả bảng Cargo, 500 dòng mỗi lượt. `fields`: { tên mới: cột }. */
export async function cargo(table, fields, where, order) {
  const out = [];
  for (let offset = 0; ; offset += 500) {
    const j = await api({
      action: "cargoquery", tables: table, fields: Object.entries(fields).map(([k, v]) => `${v}=${k}`).join(","), where, order_by: order, limit: "500", offset: String(offset),
    });
    const rows = j.cargoquery.map((x) => x.title);
    out.push(...rows);
    if (rows.length < 500) return out;
  }
}

const ENT = { lt: "<", gt: ">", quot: '"', amp: "&", nbsp: " ", ndash: "–", minus: "−", "#039": "'", "#39": "'", "#32": " ", "#58": ":", "#160": " " };
/** Chữ wiki → chữ thường: bỏ thẻ HTML, mở [[link|chữ]], xuống dòng ở <br>. */
export const plain = (s) =>
  String(s ?? "")
    .replace(/&(#?\w+);/g, (m, k) => ENT[k] ?? m)
    .replace(/&(#?\w+);/g, (m, k) => ENT[k] ?? m)
    .replace(/<br\s*\/?>/gi, "\n")
    .replace(/<[^>]+>/g, "")
    .replace(/\[\[(?:[^\]|]*\|)?([^\]]*)\]\]/g, "$1")
    .replace(/'''?/g, "")
    .replace(/[ \t]+/g, " ")
    .replace(/ *\n */g, "\n")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
