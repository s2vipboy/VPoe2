// Kiểm tự động câu dịch của dòng chỉ số (spec 34 §5). Trượt một mục là loại câu: app chỉ hiện tiếng Anh.
// Câu Anh có đánh dấu của GGG "[Key|Chữ]"; câu gửi đi dịch đổi từ khoá thành <K1>, số thành {0}.

import { readFileSync } from "node:fs";

/** Từ khoá mà chữ hiện là cả một cụm câu, không phải thuật ngữ: dịch cụm, vẫn giữ liên kết. Danh sách tường minh, ngoại lệ duy nhất của luật "y hệt câu gốc". */
export const PHRASES = JSON.parse(readFileSync(new URL("./stat-phrases.json", import.meta.url), "utf8"));

const word = (s, flags = "giu") => new RegExp(`(?<!\\p{L})(?:${s})(?!\\p{L})`, flags);
const count = (s, re) => (s.match(re) ?? []).length;

/** Thuật ngữ GGG không đánh dấu nhưng vẫn giữ tiếng Anh. Cụm dài đứng trước. */
export const KEEP = [
  "Cooldown Recovery Rate", "Life Regeneration", "Mana Regeneration",
  "Movement Speed", "Attack Speed", "Cast Speed", "Skill Speed", "Area of Effect", "Low Mana", "Damage", "Life", "Mana",
  "Hit(?:ting)?", "Strike", "Minion", "Resistance", "Skill Gem", "Cost", "Magnitude", "Penetrat\\p{L}*", "Pierc\\p{L}*", "Fork", "Chain",
  "Lucky", "Unlucky", "Unreserved", "Critical", "Armour", "Evasion", "Energy Shield", "Runic Ward", "Spirit", "Rage", "Curse", "Totem", "Block",
  "Poison", "Stun", "Freeze", "Chill", "Shock", "Ignite", "Bleeding", "Ailment", "Projectile", "Warcry", "Presence", "Recently", "Trigger",
  "Charge", "Crossbow", "Bow", "Quarterstaff", "Staff", "Spear", "Mace", "Sword", "Axe", "Dagger", "Claw", "Flail",
  "Wand", "Sceptre", "Talisman", "Shield", "Buckler", "Quiver", "Flask",
];

const DIRECTION = /\b(faster|slower|more|less|increased|reduced)\b|[\d{]/;

/** Câu có đánh dấu → câu gửi đi dịch, danh sách từ khoá và số gốc (null nếu chỗ đó là số của món đồ). */
export function tokenize(markup) {
  const keys = [];
  const nums = [];
  const text = markup
    .replace(/\[([^\]|]+)(?:\|([^\]]*))?\]/g, (_, key, shown) =>
      // GGG gói cả cụm có chiều ("slower start of Energy Shield Recharge"): để nguyên chữ, không thì mất chiều.
      // Cụm có số cũng để nguyên: app đánh số thứ tự theo mọi số trong dòng.
      DIRECTION.test(shown ?? "") ? shown : `<K${keys.push({ key, shown: shown ?? key })}>`)
    .replace(/<K\d+>|\{\d*(?::[^}]*)?\}|\d+(?:\.\d+)?/g, (m) =>
      m.startsWith("<") ? m : `{${nums.push(m.startsWith("{") ? null : m) - 1}}`);
  return { text, keys, nums };
}

/** Trả từ khoá và số gốc về câu dịch: chữ hiện của từ khoá y hệt câu Anh (không đổi số ít), để đối chiếu được với game. */
export const render = (vi, keys) =>
  vi.replace(/<K(\d+)>/g, (_, i) => { const k = keys[i - 1]; const w = PHRASES[k.shown] ?? k.shown; return k.key === w ? `[${k.key}]` : `[${k.key}|${w}]`; });

/** Ngược của render: đổi từ khoá trong câu Việt về mã <K…> theo thứ tự của câu Anh. */
export function unrender(vi, keys) {
  const pool = keys.map((k, i) => ({ s: render(`<K${i + 1}>`, keys), id: i + 1, used: false }));
  return vi.replace(/\[[^\]]*\]/g, (m) => {
    const hit = pool.find((p) => !p.used && p.s === m);
    if (!hit) return m;
    hit.used = true;
    return `<K${hit.id}>`;
  });
}

/** Từ khoá trong câu dịch đã render phải trùng từng chữ với câu Anh có đánh dấu (trừ các cụm trong PHRASES). */
export function sameKeywords(markupEn, markupVi) {
  const list = (keys) => keys.map((k) => `${k.key}|${k.shown}`).sort().join("\n");
  const en = tokenize(markupEn).keys.map((k) => ({ key: k.key, shown: PHRASES[k.shown] ?? k.shown }));
  return list(en) === list(tokenize(markupVi).keys);
}

const OPPOSITE = { reduced: ["increased", "tăng", "giảm"], less: ["more", "nhân thêm", "nhân bớt"], slower: ["faster", "nhanh hơn", "chậm hơn"] };

/** Câu "xuôi" của một câu reduced/less/slower, null nếu câu không có đúng một từ chỉ chiều. */
export function mirrorOf(en) {
  const dirs = en.match(/\b(increased|reduced|more|less|faster|slower)\b/g) ?? [];
  if (dirs.length !== 1 || !OPPOSITE[dirs[0]]) return null;
  return en.replace(new RegExp(`\\b${dirs[0]}\\b`), OPPOSITE[dirs[0]][0]);
}

/** Suy bản dịch của câu reduced/less/slower từ bản dịch câu xuôi; null nếu không chắc. */
export function flip(en, viForward) {
  const dir = (en.match(/\b(reduced|less|slower)\b/) ?? [])[1];
  if (!dir || !mirrorOf(en)) return null;
  const [, from, to] = OPPOSITE[dir];
  if (count(viForward, word(from)) !== 1) return null;
  const vi = viForward.replace(word(`(được )?(${from})`), (_, duoc, w) =>
    (duoc ? "bị " : "") + (/^\p{Lu}/u.test(w) ? to[0].toUpperCase() + to.slice(1) : to));
  return check(en, vi).length ? null : vi;
}

const NEG_EN = word("cannot|no|not|never|without|unless|non|unaffected|unwithered|unscalable|unusable|\\p{L}+n't");
const NEG_VI = word("không|chưa|chẳng|trừ khi|non");
const NOT_NEG_EN = /\bno more than\b/gi;
const NOT_NEG_VI = word("không quá|không trung");

/** Lý do trượt, mảng rỗng là đạt. `en`: câu đã tokenize; `vi`: bản dịch của nó. */
export function check(en, vi) {
  const bad = [];
  if (!vi || /[\n|]/.test(vi)) return ["rỗng hoặc nhiều dòng"];
  for (const t of new Set([...(en.match(/<K\d+>|\{\d+\}/g) ?? []), ...(vi.match(/<K\d+>|\{\d+\}/g) ?? [])])) {
    const a = en.split(t).length - 1;
    const b = vi.split(t).length - 1;
    if (a !== b) bad.push(`${t}: câu gốc ${a}, bản dịch ${b}`);
  }
  const bare = (s) => s.replace(/<K\d+>|\{\d+\}/g, " ");
  if (/\d/.test(bare(/\bzero\b/.test(en) ? vi.replace("bằng 0", "") : vi))) bad.push("có số lạ");
  for (const n of new Set(en.match(/\{\d+\}/g) ?? [])) {
    const around = (s) => { const m = s.match(new RegExp(`([+-]?)\\${n}(%?)`)); return m ? m[1] + m[2] : ""; };
    if (vi.includes(n) && around(en) !== around(vi)) bad.push(`${n}: lệch dấu + - %`);
  }

  let rest = bare(en);
  for (const k of KEEP) {
    const re = () => word(`${k}s?`);
    if (re().test(rest)) {
      if (!re().test(vi) && !(k === "Cost" && word("tốn").test(vi))) bad.push(`mất "${k}"`);
      rest = rest.replace(re(), " ");
    }
  }

  const more = count(en, /\{\d+\}% more\b(?! (?:quickly|rapidly))/gi);
  const less = count(en, /\{\d+\}% less\b(?! quickly)/gi);
  if (count(vi, word("nhân thêm")) !== more) bad.push("more ≠ nhân thêm");
  if (count(vi, word("nhân bớt")) !== less) bad.push("less ≠ nhân bớt");
  if (/\bincreas/i.test(en) !== word("tăng").test(vi)) bad.push("increased ≠ tăng");
  if (/\b(reduc|lower|halved|scaling down)/i.test(en.replace(/Damage Reduction/g, "")) !== word("giảm").test(vi)) bad.push("reduced ≠ giảm");
  if (/\bfaster\b|\bmore (?:quickly|rapidly)\b/i.test(en) !== word("nhanh hơn").test(vi)) bad.push("faster ≠ nhanh hơn");
  if (/\bslower\b|\bless quickly\b/i.test(en) !== word("chậm hơn").test(vi)) bad.push("slower ≠ chậm hơn");

  const negEn = count(en.replace(NOT_NEG_EN, " "), NEG_EN);
  const negVi = count(vi.replace(NOT_NEG_VI, " "), NEG_VI);
  if (negEn !== negVi) bad.push(`phủ định: câu gốc ${negEn}, bản dịch ${negVi}`);

  // Quy ước dùng chữ (spec 34 §1).
  const has = (s) => word(s).test(vi);
  if (/\bregenerat/i.test(en) !== /regenerat/i.test(vi)) bad.push("Regenerate phải giữ tiếng Anh");
  if (has("(?<!triệu )hồi(?! sinh)") && !/\b(recover|cooldown)/i.test(en)) bad.push('"hồi" chỉ dùng cho Recover');
  if (/\bas extra\b|\btaken as\b/i.test(en) && !has("dưới dạng")) bad.push('thiếu "dưới dạng"');
  if (/\bas extra\b/i.test(en) && has("thành")) bad.push('"as extra" không dùng "thành"');
  if (/\bdamage taken\b|\btaken as\b/i.test(en) && !has("phải chịu")) bad.push('taken ≠ "phải chịu"');
  if (/\bper (?!second\b|use\b)/i.test(en) && !has("cho mỗi")) bad.push('per ≠ "cho mỗi"');
  if (/\bdeals? (?:up to )?\{\d+\}% (?:increased|reduced|more|less)\b/i.test(en) && !has("gây")) bad.push('deal ≠ "gây"');
  if (/\btakes? \{\d+\}% (?:increased|reduced|more|less)\b/i.test(en) && !has("phải chịu")) bad.push('take ≠ "phải chịu"');
  for (const w of ["tiêu thụ", "nhận vào", "cung", "modifiers?"]) if (has(w)) bad.push(`không dùng "${w.replace("s?", "")}"`);
  if (/(?<=[^\s•:.]\s)(?=\p{Lu})\p{L}*[^\x00-\x7F]\p{L}*/u.test(vi)) bad.push("viết hoa chữ Việt giữa câu");
  return bad;
}

/** Khung câu: thay từ khoá, số và chiều tăng/giảm bằng ký hiệu, để so các câu chỉ khác nhau ở những chỗ đó. */
function frameEn(text) {
  return text
    .replace(/<K\d+>(?: (?=<K\d+>)<K\d+>)*/g, "K").replace(/[+-]?\{\d+\}/g, "#")
    .replace(/\b(increased|reduced)\b/g, "±").replace(/\b(more|less)\b/g, "×").replace(/\b(faster|slower)\b/g, "»")
    .replace(/\ba(n)? (?=K)/g, "a ").replace(/\b(second|metre|time|target)s\b/g, "$1").toLowerCase();
}
function frameVi(text) {
  return text
    .replace(/<K\d+>(?: (?=<K\d+>)<K\d+>)*/g, "K").replace(/[+-]?\{\d+\}/g, "#")
    .replace(/(được |bị )?(?<!\p{L})(tăng|giảm)(?!\p{L})/giu, "±").replace(/(được |bị )?nhân (thêm|bớt)/gi, "×").replace(/(nhanh|chậm) hơn/gi, "»")
    // "kẻ địch Rare" và "kẻ địch đang bị Shocked": khác nhau vì loại từ khoá, không phải lệch cách dịch.
    .replace(/(?:đang )?bị K/g, "K").toLowerCase();
}

/**
 * Nhóm câu cùng khung tiếng Anh mà khung tiếng Việt khác nhau, trên toàn bảng.
 * entries: { khoá: { en, vi } } (đã render). Trả [{ frame, variants: [{ vi, keys }] }], kiểu nhiều câu nhất đứng trước.
 */
export function inconsistentFrames(entries) {
  const groups = new Map();
  for (const [key, e] of Object.entries(entries)) {
    const f = frameEn(tokenize(e.en).text);
    const v = frameVi(tokenizeVi(e.vi));
    if (!groups.has(f)) groups.set(f, new Map());
    const g = groups.get(f);
    if (!g.has(v)) g.set(v, []);
    g.get(v).push(key);
  }
  return [...groups].filter(([, g]) => g.size > 1).map(([frame, g]) => ({
    frame,
    variants: [...g].map(([vi, keys]) => ({ vi, keys })).sort((a, b) => b.keys.length - a.keys.length),
  }));
}
const tokenizeVi = (s) => s.replace(/\[[^\]]*\]/g, "<K0>");
