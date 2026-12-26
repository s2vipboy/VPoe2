// Dữ liệu giả cho bảng Chợ (spec 29). Tên người chơi đều bịa.
import type { ExchangeResult, PriceResult, QueryDraft, ShopCatalog } from "../api";

export function shopMocks(bad: boolean, empty: boolean) {
  const cur = (id: string, text: string, group = "Currency") => ({ id, text, image: null, group });
  const catalog: ShopCatalog = {
    items: [
      ["armour", "Iron Greaves"], ["accessory", "Sapphire Ring"], ["weapon", "Crude Bow"], ["accessory", "Heavy Belt"],
      ["accessory", "Heavy Belt", "Sample Belt"], ["armour", "Iron Greaves", "Bước Chân Giả"],
    ],
    stats: [
      ["explicit.stat_3299347043", "# to maximum Life"], ["explicit.stat_2250533757", "#% increased Movement Speed"],
      ["explicit.stat_2923486259", "#% to Chaos Resistance"], ["explicit.stat_3917489142", "#% increased Rarity of Items found"],
      ["implicit.stat_3299347043", "# to maximum Life"],
    ].map(([id, text]) => ({ id, text, type: id.split(".")[0] })),
    currencies: [
      cur("exalted", "Exalted Orb"), cur("divine", "Divine Orb"), cur("chaos", "Chaos Orb"), cur("regal", "Regal Orb"),
      cur("vaal", "Vaal Orb"), cur("annul", "Orb of Annulment"), cur("mirror", "Mirror of Kalandra"),
    ],
  };
  const limited = () => { if (bad) throw "Chợ yêu cầu chờ 37 giây"; };
  const ago = (min: number) => new Date(Date.now() - min * 60000).toISOString();
  return {
    shop_catalog: () => catalog,
    shop_search: (a: { draft: QueryDraft }): PriceResult => {
      limited();
      const listings = empty ? [] : Array.from({ length: 10 }, (_, i) => ({
        id: `id${i}`, amount: 2 + i, currency: "exalted", ilvl: 70 + i, indexed: ago(3 + i * 47), name: `Draught Track ${i} Iron Greaves`,
        seller: `SampleTrader_${i}`, online: (["online", "afk", "offline"] as const)[i % 3], instant: i % 3 === 0, fee: i % 3 === 0 ? 1200 : null,
        whisper: i % 3 === 0 ? null : `@SampleTrader_${i} Hi, I would like to buy your Iron Greaves`, language: i % 2 ? "ru_RU" : "en_US",
        corrupted: i === 4, rarity: "Rare", icon: "https://repoe-fork.github.io/poe2/Art/2DItems/Armours/Boots/Basetypes/BootsStr02.webp",
        lines: [
          { kind: "property", text: "Armour: 142", tier: null },
          { kind: "explicit", text: "25% increased Movement Speed", tier: "P2" },
          { kind: "explicit", text: `+${55 + i} to maximum Life`, tier: "P3" },
          { kind: "explicit", text: "+28% to Fire Resistance", tier: "S4" },
        ], equip: [["Armour", 142 + i]] as [string, number][],
      }));
      return {
        cached: false, draft: a.draft, league: "Standard", searchId: "gia", url: "https://www.pathofexile.com/trade2/search/poe2/Standard/gia",
        total: empty ? 0 : 37, listings, ids: empty ? [] : Array.from({ length: 37 }, (_, i) => `id${i}`),
        cheapest: empty ? null : { amount: 2, currency: "exalted" }, median: empty ? null : { amount: 6, currency: "exalted" },
        used: a.draft.rows.filter((r) => r.enabled).map((r) => ({ text: r.text, id: r.id, min: r.min })), unmatched: [], mode: "wide",
      };
    },
    exchange_search: (a: { have: string[]; want: string[] }): ExchangeResult => {
      limited();
      return {
        league: "Standard", total: empty ? 0 : 8, cached: false, url: "https://www.pathofexile.com/trade2/exchange/poe2/Standard/gia",
        offers: empty ? [] : Array.from({ length: 8 }, (_, i) => ({
          id: `o${i}`, seller: `NguoiDoiGia_${i}`, online: (["online", "afk", "offline"] as const)[i % 3], language: i % 2 ? "de_DE" : null,
          indexed: ago(5 + i * 30), payCurrency: a.have[0], payAmount: 118 + i, getCurrency: a.want[0], getAmount: 1, stock: 12 - i,
          whisper: `@NguoiDoiGia_${i} Hi, I'd like to buy your {0} for my {1} in Standard.`, payWhisper: `{0} ${a.have[0]}`, getWhisper: `{0} ${a.want[0]}`,
        })),
      };
    },
  };
}
