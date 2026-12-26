// Chuyển một dòng leveling-guide (Exile-UI) thành câu dễ đọc. Hàm thuần: chỉ đổi khi chắc nghĩa, còn lại giữ nguyên.
import { isEn } from "./i18n.ts";

export type StepPart =
  | { t: "text"; v: string }
  | { t: "icon"; v: string }
  | { t: "area"; id: string; name: string }
  | { t: "quest"; v: string };
export interface StepSeg { t: "text" | "area" | "quest"; v: string }

const ICON_WORDS: Record<string, string> = {
  waypoint: "waypoint", portal: "portal", checkpoint: "checkpoint", town: "town", town2: "town",
  quest: "quest", quest_2: "quest", skill: "Skill gem", skill2: "Skill gem (lv cao)",
  support: "Support gem", support2: "Support gem", spirit: "Spirit gem", spirit2: "Spirit gem",
  arena: "arena", artificer: "Artificer's Orb", trans: "Orb of Transmutation",
  aug: "Orb of Augmentation", exa: "Exalted Orb", alch: "Orb of Alchemy", regal: "Regal Orb",
  gcp: "Gemcutter's Prism", jeweller: "Jeweller's Orb", rune: "Rune", "b-rune": "Rune",
  flasks: "Flask", lab: "Trial", hideout: "Hideout", craft: "Craft", skip: "bỏ qua được",
  "in-out": "vào/ra", "in-out2": "vào/ra", ring: "Ring",
};

const textOf = (p: StepPart | undefined) => (!p ? "" : p.t === "area" ? p.name : p.v);

/** Icon chỉ để đánh dấu (không phải danh từ trong câu) thì bỏ. */
function decorative(parts: StepPart[], i: number): boolean {
  const v = (parts[i] as { v: string }).v;
  const prev = textOf(parts[i - 1]).toLowerCase();
  const next = textOf(parts[i + 1]).toLowerCase();
  const word = ICON_WORDS[v];
  if (word && (prev.trimEnd().endsWith(word) || next.trimStart().startsWith(word))) return true;
  const named = next.trim() !== "" || (parts[i + 2] !== undefined && parts[i + 2].t !== "icon");
  if (v === "quest" || v === "quest_2") return named;
  if (v === "checkpoint") return named && !/^\s*(to |and |-|,|\+|·|\/)/.test(next);
  return false;
}

const VERBS: Record<string, string> = {
  "find & defeat": "tìm và giết", "talk to": "nói chuyện với", "go to": "tới", "return to": "quay lại",
  kill: "giết", defeat: "giết", enter: "vào", find: "tìm", activate: "bật", reach: "đi tới",
};
const VERB_RE = new RegExp(`(^|· )(${Object.keys(VERBS).join("|")}) (?:the )?`, "gi");
const upperFirst = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

export function plainStep(parts: StepPart[], areaName: (id: string, fallback: string) => string): StepSeg[] {
  const out: StepSeg[] = [];
  const push = (t: StepSeg["t"], v: string) => {
    const last = out[out.length - 1];
    if (t === "text" && last?.t === "text") last.v += v;
    else out.push({ t, v });
  };
  parts.forEach((p, i) => {
    if (p.t === "area") push("area", areaName(p.id, p.name));
    else if (p.t === "icon") {
      if (!decorative(parts, i)) push("text", /^\d$/.test(p.v) ? p.v : (ICON_WORDS[p.v] ?? p.v));
    } else push(p.t, p.v);
  });
  out.forEach((s, i) => {
    if (s.t !== "text") return;
    let v = s.v.replace(/;;.*$/, "").replace(/\barena:\s?/g, "").replace(/\?\? \/ /, "").replace(/\s{2,}/g, " ").replace(/ -travel/g, "-travel");
    if (i === 0) v = v.trimStart();
    // Bản gốc của Exile-UI là tiếng Anh: giữ nguyên câu.
    if (!isEn()) v = v.replace(VERB_RE, (m: string, sep: string, verb: string) => {
      if (!sep && i > 0) return m;
      const w = VERBS[verb.toLowerCase()];
      return `${sep}${sep ? w : upperFirst(w)} `;
    });
    if (!isEn()) v = v.replace(/(^|· )check vendors\b/gi, (m: string, sep: string) => (!sep && i > 0 ? m : `${sep}${sep ? "x" : "X"}em vendor`));
    if (!isEn() && out[i + 1]?.t === "area") v = v.replace(/\b(waypoint|portal) to $/i, "$1 tới ");
    if (i === 0) v = upperFirst(v);
    s.v = v;
  });
  const last = out[out.length - 1];
  if (last?.t === "text") last.v = last.v.trimEnd();
  return out.filter((s) => s.v !== "");
}

const escRe = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** Viết hoa lại tên boss đang viết thường (vd. "beira"). Chỉ theo `names`: từ đầu (bỏ "The", ≥ 4 ký tự) và các từ liền sau khớp tên. */
export function properNames(text: string, names: string[]): string {
  for (const name of names) {
    const words = (name.match(/[\p{L}\p{N}'’-]+/gu) ?? []).filter((w, i) => i > 0 || !/^the$/i.test(w));
    if (!words.length || words[0].length < 4) continue;
    const tail = words.slice(1).reduceRight((rest, w) => `(?: ${escRe(w)}${rest})?`, "");
    const re = new RegExp(`(?<![\\p{L}\\p{N}])${escRe(words[0])}${tail}(?![\\p{L}\\p{N}])`, "giu");
    text = text.replace(re, (m) => (m[0] === m[0].toLowerCase() ? words.slice(0, m.split(" ").length).join(" ") : m));
  }
  return text;
}
