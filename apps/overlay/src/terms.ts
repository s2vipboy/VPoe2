// Thuật ngữ game: hiển thị tiếng Anh như trong game, kèm tiếng Việt nhỏ bên cạnh (người dùng yêu cầu 13/12).
// Chữ của app (nút, tiêu đề mục, thông báo) vẫn tiếng Việt; chỉ tên chỉ số, kỹ năng, gem, tag, loại node theo quy tắc này.
// Tên riêng (gem, kỹ năng) dịch theo nghĩa để dễ hiểu, không phải bản dịch chính thức.

import { isEn } from "./i18n.ts";

export interface TermPair {
  en: string;
  vi: string | null;
}

/** Thuật ngữ chung: khoá = chữ tiếng Anh hiển thị. */
const TERM: Record<string, string> = {
  // chỉ số chính
  DPS: "sát thương/giây",
  EHP: "máu hiệu dụng",
  Level: "cấp",
  Resistances: "kháng",
  Fire: "lửa",
  Cold: "lạnh",
  Lightning: "sét",
  Chaos: "hỗn mang",
  Physical: "vật lý",
  Elemental: "nguyên tố",
  "Fire Resistance": "kháng lửa",
  "Cold Resistance": "kháng lạnh",
  "Lightning Resistance": "kháng sét",
  "Chaos Resistance": "kháng hỗn mang",
  Life: "máu",
  "Energy Shield": "khiên năng lượng",
  Mana: "năng lượng phép",
  Spirit: "tinh thần",
  "Maximum Hit Taken": "đòn mạnh nhất chịu được",
  "Critical Hit Chance": "tỉ lệ chí mạng",
  "Critical Damage Bonus": "thưởng sát thương chí mạng",
  "Hit Chance": "tỉ lệ trúng",
  "Evade Chance": "tỉ lệ né",
  "Block Chance": "tỉ lệ đỡ",
  "Spell Suppression Chance": "tỉ lệ né phép",
  "Deflect Chance": "tỉ lệ đỡ lệch",
  Armour: "giáp",
  Evasion: "né tránh",
  "Evasion Rating": "chỉ số né",
  "Attack Speed": "tốc độ đánh",
  "Cast Speed": "tốc độ niệm phép",
  "Movement Speed": "tốc độ chạy",
  "Life Regeneration": "hồi máu",
  "Life Degeneration": "mất máu",
  "Mana Regeneration": "hồi năng lượng phép",
  "Average Damage": "sát thương trung bình",
  "Average Hit": "sát thương mỗi đòn",
  Accuracy: "độ chính xác",
  Strength: "sức mạnh",
  Dexterity: "nhanh nhẹn",
  Intelligence: "trí tuệ",
  Str: "sức mạnh",
  Dex: "nhanh nhẹn",
  Int: "trí tuệ",
  "Passive Points": "điểm thiên phú",
  "Ascendancy Points": "điểm thăng hoa",
  Reserved: "đã giữ chỗ",
  Unreserved: "còn trống",
  Weakest: "yếu nhất",
  Allocated: "đã lấy",
  "Main Skill": "kỹ năng chính",
  Skills: "kỹ năng",
  Support: "hỗ trợ",
  Quality: "chất lượng",
  // loại node cây
  "Small Passive": "điểm nhỏ",
  Notable: "điểm lớn",
  Keystone: "điểm then chốt",
  "Jewel Socket": "ô ngọc",
  "Class Start": "khởi đầu lớp",
  "Ascendancy Start": "khởi đầu thăng hoa",
  Ascendancy: "thăng hoa",
  // loại gem (gemType)
  Attack: "đòn đánh",
  Banner: "cờ hiệu",
  Blocking: "đỡ đòn",
  Buff: "hiệu ứng có lợi",
  Channelling: "vận sức",
  Command: "ra lệnh",
  Link: "liên kết",
  Mark: "đánh dấu",
  Meta: "gem điều khiển",
  Minion: "tay sai",
  Shapeshift: "biến hình",
  Spell: "phép",
  Totem: "cột totem",
  Trap: "bẫy",
  Trigger: "kích hoạt",
  Warcry: "tiếng thét",
  // tag gem
  Ammunition: "đạn",
  AoE: "vùng",
  Aura: "hào quang",
  Bear: "gấu",
  Bone: "xương",
  Chaining: "nảy chuỗi",
  Companion: "đồng hành",
  Conditional: "có điều kiện",
  Curse: "nguyền",
  Detonator: "kích nổ",
  Duration: "thời hạn",
  Fragment: "mảnh vỡ",
  Grenade: "lựu đạn",
  Hazard: "bẫy địa hình",
  Herald: "sứ giả",
  Invocation: "triệu gọi",
  Lineage: "dòng dõi",
  Melee: "cận chiến",
  Merging: "hợp nhất",
  Nova: "vụ nổ vòng",
  Orb: "quả cầu",
  Pack: "bầy",
  Payoff: "kết liễu",
  Persistent: "duy trì",
  Plant: "thực vật",
  Projectile: "đạn bay",
  Remnant: "tàn tích",
  Repeatable: "lặp lại",
  Slam: "nện",
  Staged: "theo bậc",
  Storm: "bão",
  Strike: "chém đơn",
  Sustained: "kéo dài",
  Sword: "kiếm",
  Travel: "di chuyển",
  Undead: "xác sống",
  Werewolf: "người sói",
  Wind: "gió",
  Wyvern: "rồng bay",
};

/** Khoá chỉ số của pob2 (coreStats / what-if) → tên tiếng Anh như trong game. */
const STAT_EN: Record<string, string> = {
  CombinedDPS: "Combined DPS",
  TotalDPS: "Hit DPS",
  TotalDotDPS: "Damage over Time DPS",
  FullDPS: "Full DPS",
  AverageDamage: "Average Damage",
  AverageHit: "Average Hit",
  Speed: "Attack Speed",
  HitChance: "Hit Chance",
  CritChance: "Critical Hit Chance",
  CritMultiplier: "Critical Damage Bonus",
  Accuracy: "Accuracy",
  TotalEHP: "EHP",
  Life: "Life",
  LifeUnreserved: "Life",
  EnergyShield: "Energy Shield",
  Mana: "Mana",
  ManaUnreserved: "Mana",
  Spirit: "Spirit",
  SpiritUnreserved: "Spirit",
  Armour: "Armour",
  Evasion: "Evasion",
  EvadeChance: "Evade Chance",
  BlockChance: "Block Chance",
  EffectiveBlockChance: "Block Chance",
  DeflectChance: "Deflect Chance",
  FireResist: "Fire Resistance",
  ColdResist: "Cold Resistance",
  LightningResist: "Lightning Resistance",
  ChaosResist: "Chaos Resistance",
  Str: "Strength",
  Dex: "Dexterity",
  Int: "Intelligence",
  MovementSpeed: "Movement Speed",
  LifeRegen: "Life Regeneration",
  LifeRegenRecovery: "Life Regeneration",
  ManaRegen: "Mana Regeneration",
  ManaRegenRecovery: "Mana Regeneration",
  PhysicalMaximumHitTaken: "Maximum Hit Taken",
  SpellSuppressionChance: "Spell Suppression Chance",
};

const STAT_VI_EXTRA: Record<string, string> = {
  "Combined DPS": "tổng sát thương/giây",
  "Hit DPS": "sát thương/giây của đòn đánh",
  "Damage over Time DPS": "sát thương theo thời gian/giây",
  "Full DPS": "tổng sát thương/giây mọi kỹ năng",
};

/** Gem trong các build hiện có (tên gốc, bỏ bậc I/II/III). Gem khác chỉ hiện tiếng Anh. */
const GEM_VI: Record<string, string> = {
  "Charged Slash": "chém tích điện",
  Cyclone: "lốc xoáy",
  "Herald of Ash": "sứ giả tro tàn",
  "War Banner": "cờ chiến",
  "Blood Rage": "cuồng huyết",
  Berserk: "cuồng nộ",
  "Vaal Standard": "cờ hiệu Vaal",
  "Bloodied Blade": "lưỡi kiếm đẫm máu",
  Flamewalker: "kẻ bước trên lửa",
  "Ancestral Call": "tiếng gọi tổ tiên",
  Burgeon: "nảy nở",
  Cannibalism: "ăn thịt đồng loại",
  "Charge Profusion": "dư thừa charge",
  "Close Combat": "giáp lá cà",
  Efficiency: "tiết kiệm",
  "Elemental Armament": "vũ trang nguyên tố",
  "Elemental Focus": "tập trung nguyên tố",
  Herbalism: "thảo dược",
  "Lightning Attunement": "hoà hợp sét",
  "Magnified Area": "mở rộng vùng",
  Momentum: "đà lao",
  "Prolonged Duration": "kéo dài thời hạn",
  "Rapid Attacks": "đánh nhanh",
  Vitality: "sinh lực",
};

/** Tiếng Việt của một thuật ngữ tiếng Anh, null nếu chưa có. */
export function vi(en: string): string | null {
  if (isEn()) return null;
  return TERM[en] ?? STAT_VI_EXTRA[en] ?? null;
}

/** Nghĩa ngắn cho bảng và thanh đo hẹp; không có thì dùng nghĩa thường. */
const SHORT: Record<string, string> = {
  DPS: "sát thương", EHP: "độ trâu", ES: "khiên", Mana: "năng lượng", "Critical Hit": "chí mạng", Hit: "trúng", Evade: "né", Block: "đỡ", Deflect: "đỡ lệch", "Maximum Hit": "đòn mạnh nhất chịu được",
};
export const shortVi = (en: string): string | null => (isEn() ? null : SHORT[en] ?? vi(en));

/** Thuật ngữ → cặp {en, vi}. */
export function term(en: string): TermPair {
  return { en, vi: vi(en) };
}

/** Khoá pob2 (vd "CombinedDPS", "FireResist") → cặp {en, vi}; khoá lạ giữ nguyên, không có tiếng Việt. */
export function statTerm(key: string): TermPair {
  const en = STAT_EN[key] ?? key;
  return { en, vi: vi(en) };
}

const TIER = /\s+(I|II|III|IV|V)$/;

/** Tên gem tiếng Việt (giữ bậc: "Ancestral Call II" → "tiếng gọi tổ tiên II"), null nếu chưa có. */
export function gemVi(name: string): string | null {
  if (isEn()) return null;
  const m = name.trim().match(TIER);
  const base = m ? name.trim().slice(0, -m[0].length) : name.trim();
  const v = GEM_VI[base];
  return v ? (m ? `${v} ${m[1]}` : v) : null;
}

/** "Sword, Melee, AoE" → [{en, vi}, …]. */
export function tagTerms(tagString: string | null | undefined): TermPair[] {
  return (tagString ?? "")
    .split(",")
    .map((t) => t.trim())
    .filter(Boolean)
    .map(term);
}
