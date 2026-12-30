// Dữ liệu giả cho spec 36, xem mock.ts.
import type { EffectCatalog, EffectItem, PriceList } from "../api";

const rune = (name: string, kind: string, level: number, ex: number | null, ...effects: [string, ...string[]][]): EffectItem => ({
  kind, name, base: null, level, ex, listings: null, source: null, effects: effects.map(([slot, ...lines]) => ({ slot, lines })),
});
const unique = (name: string, base: string, level: number, ex: number | null, ...effects: [string, ...string[]][]): EffectItem => ({
  ...rune(name, "Unique", level, ex, ...effects), base, listings: ex == null ? null : 12,
});

const ITEMS: EffectItem[] = [
  rune("Lesser Desert Rune", "Rune", 0, 0.2, ["Martial Weapon", "Adds 4 to 6 Fire Damage"], ["Wand or Staff", "Gain 12% of Damage as Extra Fire Damage"], ["Armour", "+10% to Fire Resistance"]),
  rune("Desert Rune", "Rune", 25, 1.5, ["Martial Weapon", "Adds 9 to 15 Fire Damage"], ["Armour", "+12% to Fire Resistance"]),
  rune("Glacial Rune", "Rune", 25, 0.8, ["Martial Weapon", "Adds 7 to 11 Cold Damage"], ["Armour", "+12% to Cold Resistance"]),
  rune("Iron Rune", "Rune", 0, 0.1, ["Martial Weapon", "20% increased Physical Damage"], ["Armour", "20% increased Armour, Evasion and Energy Shield"]),
  rune("Soul Core of Tacati", "Soul Core", 50, 24, ["Martial Weapon", "15% chance to Poison on Hit"], ["Armour", "+11% to Chaos Resistance"]),
  rune("Fox Idol", "Idol", 40, null, ["Helmet", "10% increased Rarity of Items found"], ["Gloves", "+15 to Dexterity"]),
  rune("Stone Rune", "Rune", 0, 0.3, ["All Equipment", "+30 to maximum Life"]),
  unique("The Coming Calamity", "Raider Plate", 37, 18, ["Body Armour", "+(20–30)% to Fire Resistance", "+(20–30)% to Cold Resistance"]),
  unique("Blackheart", "Iron Ring", 0, 1, ["Ring", "Adds 1 to (3–4) Physical Damage to Attacks", "+(20–30) to maximum Life"]),
  unique("Ventor's Gamble", "Gold Ring", 40, 640, ["Ring", "+(0–100)% to Fire Resistance", "(-10–40)% increased Rarity of Items found"]),
  unique("Ghostwrithe", "Silk Robe", 16, null, ["Body Armour", "+(17–23)% to Chaos Resistance", "(60–100)% increased Energy Shield"]),
  unique("Wanderlust", "Wrapped Sandals", 6, 3, ["Boots", "20% increased Movement Speed"]),
  unique("Against the Darkness", "Time-Lost Diamond", 20, 210, ["Jewel"], ["choice",
    "Small Passive Skills in Radius also grant +(2–4)% to Fire Resistance",
    "Small Passive Skills in Radius also grant +(2–4)% to Cold Resistance",
    "Small Passive Skills in Radius also grant +8 to maximum Life",
    "Small Passive Skills in Radius also grant +8 to maximum Mana",
    "Small Passive Skills in Radius also grant 1% increased maximum Life"]),
  unique("The Sentry", "Feathered Tiara", 10, 0.5, ["Helmet", "+(30–40) to maximum Life", "+(15–20)% to Lightning Resistance"]),
];

const PRICES: [string, string, number, number | null][] = [
  ["Currency", "Divine Orb", 120, -4], ["Currency", "Chaos Orb", 5.4, 12], ["Currency", "Exalted Orb", 1, null], ["Currency", "Orb of Augmentation", 0.032, 0.4], ["Currency", "Greater Orb of Transmutation", 0.51, 3],
  ["Currency", "Mirror of Kalandra", 412_000, 31], ["Currency", "Perfect Orb of Augmentation", 88.4, -18], ["Fragments", "Simulacrum Splinter", 11.6, 6], ["Fragments", "The Arbiter's Reliquary Key", 3982.7, 9], ["Abyss", "Amanamu's Gaze", 2344.3, 54],
  ["UncutGems", "Uncut Skill Gem (Level 20)", 1210, 22], ["UncutGems", "Uncut Skill Gem (Level 19)", 9.8, -40], ["LineageSupportGems", "Uul-Netol's Embrace", 2110, 231.6], ["Essences", "Perfect Essence of the Infinite", 41, 2],
  ["SoulCores", "Soul Core of Tacati", 24, -7], ["Idols", "Fox Idol", 42.8, null], ["Runes", "Iron Rune", 17.9, 80], ["Runes", "Lesser Iron Rune", 6.7, 12], ["Ritual", "Omen of Sinistral Annulment", 640, 5], ["Expedition", "Black Scythe Artifact", 0.4, 1],
  ["Delirium", "Concentrated Liquid Isolation", 290, -3], ["Breach", "Adaptive Catalyst", 15.7, 231.6], ["Verisium", "Adaptive Alloy", 7.6, 53.8], ["Forgemarks", "Undying Hide", 1764.5, 14],
];

export function effectMocks(bad: boolean, empty: boolean): Record<string, (a: any) => unknown> {
  const catalog = (): EffectCatalog => {
    if (bad) throw "Chưa tải dữ liệu ExileDB. Vào Cài đặt → Dữ liệu để tải.";
    return { items: empty ? [] : ITEMS, pricesAt: empty ? null : Math.floor(Date.now() / 1000) - 5400 };
  };
  const list = (): PriceList => ({ items: empty ? [] : PRICES.map(([group, name, ex, change7]) => ({ group, name, ex, change7 })), at: empty ? null : Math.floor(Date.now() / 1000) - 5400 });
  return { effect_catalog: catalog, price_list: list };
}
