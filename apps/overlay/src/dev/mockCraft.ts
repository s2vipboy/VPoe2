// Dữ liệu giả cho spec 36, xem mock.ts. benchLook.json: pob2 trả lời cho Greater Exalted Orb trên Utility Wraps.
import benchLook from "./benchLook.json";
const BENCH = {
  base: "Utility Wraps", ilvl: 81, maxPrefixes: 3, maxSuffixes: 3,
  mods: ([[true, "DefencesAndLife", 2, 60, "36% increased Evasion and Energy Shield\n+38 to maximum Life"], [true, "DefencesPercent", 2, 60, "88% increased Evasion and Energy Shield"], [true, "BaseDefences", 1, 65, "+72 to Evasion Rating\n+23 to maximum Energy Shield"],
    [false, "FireResistance", 5, 36, "+24% to Fire Resistance"], [false, "Rarity", 2, 40, "12% increased Rarity of Items found"]] as [boolean, string, number, number, string][])
    .map(([prefix, family, tier, level, text]) => ({ prefix, family, modId: family, tier, level, text, fractured: false, desecrated: false, crafted: false })),
};
const PRICES: Record<string, number> = { "Exalted Orb": 1, "Greater Exalted Orb": 4, "Perfect Exalted Orb": 42, "Chaos Orb": 13.2, "Greater Chaos Orb": 31.5, "Perfect Chaos Orb": 88, "Orb of Annulment": 118, "Divine Orb": 315, "Vaal Orb": 5, "Fracturing Orb": 850,
  "Omen of Sinistral Erasure": 35, "Omen of Whittling": 140, "Preserved Rib": 3.5, "Artificer's Orb": 1.2, "Armourer's Scrap": 0.1, "Concentrated Liquid Fear": 19.2, "Concentrated Liquid Isolation": 24.3, "Diluted Liquid Greed": 0.3 };
const tier = (tier: number, text: string, chance: number) => ({ tier, text, ilvlReq: 50 - tier * 10, chance });
const family = (id: string, name: string, text: (r: string) => string, hi: string, lo: string) =>
  ({ id, name, tiers: [tier(1, text(hi), 0.012), tier(4, text(lo), 0.035)] });

const METHODS = [
  ["normal", "Orb thường", ""],
  ["greater", "Greater Orb", "Greater "],
  ["perfect", "Perfect Orb", "Perfect "],
  ["alchemy", "Alchemy rồi Exalted", ""],
  ["essence:Greater Essence of Insulation", "Greater Essence of Insulation", ""],
].map(([id, label, p]) => ({
  id,
  label,
  steps: id === "alchemy"
    ? [{ lever: "Orb of Alchemy", note: "Biến base trắng thành Rare luôn" }, { lever: "Exalted Orb", note: "Exalt tới khi đầy. Đủ mod thì xong, đầy mà vẫn thiếu thì lấy base mới" }]
    : [
      { lever: `${p}Orb of Transmutation`, note: "Lên Magic với một mod" },
      { lever: `${p}Orb of Augmentation`, note: "Thêm mod thứ hai. Không có mod nào cần thì bỏ, lấy base mới" },
      id.startsWith("essence:") ? { lever: label, note: "Lên Rare, chắc chắn ra mod của Essence" } : { lever: `${p}Regal Orb`, note: "Lên Rare, thêm một mod" },
      { lever: `${p}Exalted Orb`, note: "Exalt tới khi đầy. Đủ mod thì xong, đầy mà vẫn thiếu thì lấy base mới" },
    ],
}));

/** [1 trên, Ex, phần bỏ ở Magic] theo số đo thật trên Sapphire Ring. */
const NUMBERS: Record<string, [number, number, number]> = {
  normal: [79, 194, 0.72],
  greater: [27, 264, 0.6],
  alchemy: [47, 528, 0],
  "essence:Greater Essence of Insulation": [16, 37, 0.7],
};

export function craftMocks(bad: boolean, empty: boolean): Record<string, (a: any) => unknown> {
  void empty;
  return {
    craft_read: async () => { await new Promise((r) => setTimeout(r, 200)); return structuredClone(BENCH); },
    craft_look: async (a) => {
      await new Promise((r) => setTimeout(r, 300));
      if (bad) throw "pob2 không trả lời (lỗi giả)";
      const text: string = a.text, side = a.omens.some((o: string) => /Sinistral/.test(o)) ? true : null;
      if (/Essence/.test(a.lever)) return { weights: "exact_deterministic", outcomes: [{ family: "IncreasedLife", prefix: true, pool: /Perfect/.test(a.lever) ? "perfect_essence" : "essence", chance: 1, tiers: [{ tier: 1, text: "+(100-119) to maximum Life", level: 60, modId: "L", chance: 1 }] }] };
      return { ...benchLook, outcomes: benchLook.outcomes.filter((o) => (side === null || o.prefix === side) && !(o.prefix && /Exalted/.test(a.lever) && text.includes("88%") && text.includes("+72 to Evasion")) && !text.includes(o.tiers[0].text.split("\n")[0].replace(/^.*?\) ?/, ""))) };
    },
    craft_prices: () => PRICES,
    craft_slots: () => [{ key: "Rings", label: "Ring", group: "Trang sức", buildSlot: "Ring 1" }],
    craft_bases: () => ({ bases: ["Sapphire Ring", "Amethyst Ring"], truncated: false }),
    craft_mods: () => ({
      base: "Sapphire Ring", ilvl: 82, maxPrefixes: 3, maxSuffixes: 3, weights: "verified_community",
      prefixes: [
        family("IncreasedLife", "maximum Life", (r) => `+${r} to maximum Life`, "(120-139)", "(70-84)"),
        family("IncreasedMana", "maximum Mana", (r) => `+${r} to maximum Mana`, "(165-179)", "(110-124)"),
      ],
      suffixes: [
        family("FireResistance", "Fire Resistance", (r) => `+${r}% to Fire Resistance`, "(41-45)", "(26-30)"),
        family("ColdResistance", "Cold Resistance", (r) => `+${r}% to Cold Resistance`, "(41-45)", "(26-30)"),
        family("LightningResistance", "Lightning Resistance", (r) => `+${r}% to Lightning Resistance`, "(41-45)", "(26-30)"),
      ],
    }),
    craft_methods: () => METHODS,
    craft_try: async ({ id, baseEx }) => {
      await new Promise((res) => setTimeout(res, 300));
      const n = NUMBERS[id];
      if (bad || !n) throw "Quá khó: thử 15000 base trắng mà chưa ra món nào.";
      const [oneIn, costEx, dropMagic] = n;
      return {
        id, hits: 300, tried: 300 * oneIn, oneIn, costEx, p50Ex: costEx * 0.7, p80Ex: costEx * 1.6,
        dropMagic, dropFull: 1 - dropMagic - 1 / oneIn,
        spend: METHODS.find((m) => m.id === id)!.steps.map((s, i) => ({ lever: s.lever, clicks: oneIn / (i + 1), costEx: (costEx - oneIn * baseEx) / 4 })),
      };
    },
  };
}
