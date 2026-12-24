// Tra và ghép câu dịch của dòng chỉ số. Không phụ thuộc Vue để test chạy được bằng node (spec 34 §3).

/** Một đoạn của câu dịch; có `key` thì là từ khoá của GGG, bấm ra thẻ trong keywords-vi.json. */
export interface StatPart {
  text: string;
  key?: string;
}

// Số kèm dấu ("+12", "-5", "0.5") hoặc chỗ trống "#" mà trang chợ dùng thay số.
const NUM = /(?<![\w.)])[+-]?(?:\d+(?:\.\d+)?|#)|(?:\d+(?:\.\d+)?|#)/g;
const MARK = /\[([^\]|]*)(?:\|([^\]]*))?\]/g;

/** Bỏ thẻ định dạng của GGG ("Grants Skill: <underline>{Scapegoat}" → "Grants Skill: Scapegoat"). */
export function cleanStat(line: string): string {
  return line.replace(/<[a-z]+>\{([^}]*)\}/g, "$1").replace(/[{}]/g, "");
}

/** Loại kỹ năng trong "Level of all X Skills" có thẻ. Chỉ nhận đúng các dạng này: "Fire Trap", "Sacrifice", "Flammability"… là tên gem. */
const SKILL_KEY: Record<string, string> = { Elemental: "ElementalDamage" };
const SKILL_KIND = /^(?:(?:Fire|Cold|Lightning|Chaos|Physical) Spell|Melee|Projectile|Minion|Spell|Attack|Trap|Curse|Mark|Fire|Cold|Lightning|Chaos|Physical|Elemental)$/;
const markKind = (s: string) => (SKILL_KIND.test(s) ? s.replace(/\w+/g, (w) => `[${SKILL_KEY[w] ?? w}|${w}]`) : s);

/** Câu theo mẫu cố định: ghép bằng luật, giữ tên tiếng Anh. `tra` dịch phần còn lại của câu. */
const RULES: [RegExp, (m: RegExpMatchArray, tra: (s: string) => string | null) => string | null][] = [
  [/^Grants Skill: Level (\d+) (.+)$/, (m) => `Cho kỹ năng ${m[2]} cấp ${m[1]}`],
  [/^Grants Skill: (.+)$/, (m) => `Cho kỹ năng ${m[1]}`],
  [/^Allocates (.+)$/, (m) => `Lấy điểm ${m[1]}`],
  [/^([+-]?(?:\d+|#)) to Level of all (.+) Skills$/, (m) => `${m[1]} cấp cho mọi kỹ năng ${markKind(m[2])}`],
  [/^Passives in Radius of (.+) can be Allocated$/, (m) => `Có thể lấy điểm thiên phú trong bán kính của ${m[1]}`],
  [/^(Small|Notable) Passive Skills in Radius also grant (.+)$/, (m, tra) => {
    const v = tra(m[2]);
    return v && `${m[1] === "Small" ? "[SmallPassive|Điểm nhỏ]" : "Điểm Notable"} trong bán kính cũng cho: ${v}`;
  }],
  [/^Bonded: (.+)$/, (m, tra) => {
    const v = tra(m[1]);
    return v && `Bonded: ${v}`;
  }],
];

/** Câu dịch còn đánh dấu từ khoá "[Key|Chữ]", đã điền số của chính dòng đó; null nếu chưa có bản dịch. */
export function lookupStat(entries: Record<string, string>, line: string): string | null {
  // Copy nâng cao ghi thêm đuôi này ở dòng không scale được.
  const clean = cleanStat(line).replace(/ \u2014 Unscalable Value$/, "").trim().replace(MARK, (_, k, s) => s ?? k);
  const nums = clean.match(NUM) ?? [];
  // Bảng bỏ dấu "+"; câu có dấu "-" riêng ("-#% …") được ưu tiên, không có thì dùng câu chung.
  const tr = entries[clean.replace(NUM, (n) => (n[0] === "-" ? "-#" : "#"))] ?? entries[clean.replace(NUM, "#")];
  if (tr) return tr.replace(/[+-]?\{(\d+)\}/g, (_, i) => nums[Number(i)] ?? "#");
  for (const [re, f] of RULES) {
    const m = clean.match(re);
    if (m) return f(m, (s) => lookupStat(entries, s));
  }
  return null;
}

/** Tách câu còn đánh dấu thành các đoạn. */
export function statParts(marked: string): StatPart[] {
  const out: StatPart[] = [];
  let at = 0;
  for (const m of marked.matchAll(MARK)) {
    if (m.index > at) out.push({ text: marked.slice(at, m.index) });
    out.push({ text: m[2] ?? m[1], key: m[1] });
    at = m.index + m[0].length;
  }
  if (at < marked.length) out.push({ text: marked.slice(at) });
  return out;
}

export const plainStat = (marked: string) => marked.replace(MARK, (_, k, s) => s ?? k);
