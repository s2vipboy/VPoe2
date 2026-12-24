// So khớp dòng mod waystone với bảng mẫu của Exile-UI (MIT © 2022 Lailloken). Hàm thuần, không phụ thuộc UI.
import data from "./data/map-mods.json";

export type MapModType = "player" | "monsters" | "bosses" | "area";
export interface MapModMatch { id: string; type: MapModType; short: string; line: string }
export interface MapModResult { matched: MapModMatch[]; unmatched: string[] }

interface Entry { pattern: string; type: string; text: string; id: string }

const NUM = /[+-]?\d+(?:\.\d+)?%?(?:\s*to\s*[+-]?\d+(?:\.\d+)?%?)?/g;

/** Thay số (có dấu, %, khoảng "a to b") bằng '#', gom khoảng trắng, hạ chữ thường. */
export function normalizeModLine(s: string): string {
  return s.replace(NUM, "#").replace(/\s+/g, " ").trim().toLowerCase();
}

let index: Map<string, Entry> | null = null;
function getIndex(): Map<string, Entry> {
  if (index) return index;
  index = new Map();
  for (const e of (data as { mods: Entry[] }).mods) {
    for (const alt of e.pattern.split("|")) {
      const k = alt.replace(/\s+/g, " ").trim().toLowerCase();
      if (k && !index.has(k)) index.set(k, e);
    }
  }
  return index;
}

/** Dựng chữ ngắn: "…: +%" + số → "…: +21%"; "…:" → "… 21"; "%" → "21%". */
export function buildShort(text: string, line: string): string {
  const m = line.match(/[+-]?\d+(?:\.\d+)?(%?)/);
  const num = m ? m[0].replace(/^\+/, "") : "";
  const pct = m ? m[1] : "";
  let out: string;
  if (!m) out = text;
  else if (text.endsWith(":")) out = `${text} ${num}`;
  else if (text.includes(": +") || text.includes(": -")) {
    const digits = num.replace(/^-/, "").replace(/%$/, "");
    out = text.includes(": +") ? text.replace(": +", `: +${digits}`) : text.replace(": -", `: -${digits}`);
    if (!text.includes("%") && pct) out += "%";
  } else if (text.includes("%")) out = text.replace("%", num.endsWith("%") ? num : num + "%");
  else out = text;
  return out.replace(/\(n\)/g, " / ");
}

export function matchMapMods(lines: string[]): MapModResult {
  const idx = getIndex();
  const matched: MapModMatch[] = [];
  const unmatched: string[] = [];
  for (const raw of lines) {
    const line = raw.trim();
    if (!line) continue;
    const e = idx.get(normalizeModLine(line));
    if (e && ["player", "monsters", "bosses", "area"].includes(e.type)) {
      matched.push({ id: e.id, type: e.type as MapModType, short: buildShort(e.text, line), line });
    } else unmatched.push(line);
  }
  return { matched, unmatched };
}
