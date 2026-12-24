// Dữ liệu giả cho Kiểm giá, bảng Trade, Mua bán, Theo dõi giá (spec 27). Tên đều bịa.
import { emit } from "@tauri-apps/api/event";
import type { Config, HistoryEntry, PriceListing, PriceResult, QueryDraft, TradeCard, Watch } from "../api";

export function tradeMocks(config: Config, bad: boolean, empty: boolean) {
  const nowS = Math.floor(Date.now() / 1000);
  const iso = (min: number) => new Date(Date.now() - min * 60000).toISOString();
  const off = { on: false, min: null, max: null };
  const row = (i: number, text: string, tag: string, value: number, enabled = true) =>
    ({ key: `s${i}`, text, id: `x.${i}`, option: null, value, min: Math.floor(value * 0.9), max: null, enabled, tag, note: enabled ? null : "đã gộp vào tổng máu" });
  const draft: QueryDraft = {
    name: null, typeLine: "Iron Greaves", useType: true, category: "armour.boots", rarity: "nonunique",
    rows: [
      row(0, "+31% total Elemental Resistance", "pseudo", 31),
      row(1, "20% increased Movement Speed", "explicit", 20),
      row(2, "+62 to maximum Life", "explicit", 62),
      row(3, "+31% to Fire Resistance", "explicit", 31, false),
      row(4, "+18 to Strength", "explicit", 18, false),
      row(5, "10% increased Rarity of Items found", "rune", 10, false),
    ],
    ilvl: { on: false, min: 45, max: null }, quality: off, gemLevel: off, corrupted: null, unmatched: [],
    status: "available", listed: null, priceCurrency: null, price: off, collapse: true,
  };
  const listing = (i: number): PriceListing => {
    const instant = i % 3 === 0;
    return {
      id: `id${i}`, amount: i < 9 ? 2 + i : 1, currency: i < 9 ? "exalted" : "divine", ilvl: 45 + i, indexed: iso(3 + i * 47),
      name: `Draught Track ${i} Iron Greaves`, seller: `SampleTrader_${i}`, online: (["online", "afk", "offline"] as const)[i % 3 === 1 ? 0 : i % 4 === 2 ? 1 : i % 5 === 4 ? 2 : 0],
      instant, fee: instant ? 1200 : null, corrupted: i === 4, rarity: "Rare",
      whisper: instant ? null : `@SampleTrader_${i} Hi, I would like to buy your Gio Lua Iron Greaves listed for ${2 + i} exalted in Standard (stash tab "~price"; position: left ${i + 1}, top 2)`,
      lines: [
        { kind: "property", text: "Armour: 142", tier: null },
        { kind: "explicit", text: `${20 + (i % 3) * 5}% increased Movement Speed`, tier: "P2" },
        { kind: "explicit", text: `+${55 + i} to maximum Life`, tier: "P3" },
        { kind: "explicit", text: "+28% to Fire Resistance", tier: "S4" },
        { kind: "explicit", text: "+9 to Intelligence", tier: null },
      ],
    };
  };
  const card = (id: number, over: Partial<TradeCard>): TradeCard => ({
    id, dir: "in", player: `SampleBuyer_${id}`, item: "Storm Grasp Iron Greaves", amount: 5, currency: "exalted", exalted: 5, tab: "~price", x: 3, y: 7,
    raw: "Hi, I would like to buy your Storm Grasp Iron Greaves listed for 5 exalted in Standard", at: nowS - 40 * id, status: "new", messages: [], inArea: false, thanked: false, lang: "en", langKnown: false, ...over,
  });
  let cards: TradeCard[] = empty ? [] : [
    card(1, {}),
    card(2, { status: "invited", inArea: true, amount: 1, currency: "divine", exalted: 120, item: "Dread Band Sapphire Ring", at: nowS - 260 }),
    card(3, { dir: "out", lang: "ko", langKnown: true, player: "SampleSeller", status: "new", item: "Vaal Orb", amount: 12, exalted: 12, tab: null, x: null, y: null, at: nowS - 700 }),
  ];
  const state = () => ({ cards, lastWhisperFrom: empty ? null : "BanBeGia" });
  const push = () => void emit("trades-changed", state());

  let history: HistoryEntry[] = empty ? [] : [0, 1, 2, 3, 4, 5].map((i) => ({
    key: `k${i}`, dir: i % 3 === 2 ? "out" : "in", player: `SampleBuyer_${i}`, item: i === 3 ? null : "Storm Grasp Iron Greaves",
    amount: i + 1, currency: i === 1 ? "divine" : "exalted", exalted: i === 3 ? null : i === 1 ? 240 : i + 1, at: nowS - i * 32000,
  }));
  let watches: Watch[] = empty ? [] : [
    { id: "w1", label: "Giày tốc chạy 20% + Life", draft, league: "", history: [9, 8, 8, 6, 7, 5].map((v, i) => ({ at: iso((6 - i) * 600), amount: v, currency: "exalted", exalted: v, total: 40 + i })) },
    { id: "w2", label: "Sapphire Ring kháng", draft, league: "", history: [] },
  ];

  const result = (d: QueryDraft): PriceResult => ({
    cached: false, draft: d, league: "Standard", searchId: "gia", url: "https://www.pathofexile.com/trade2/search/poe2/Standard/gia", total: 37,
    listings: Array.from({ length: 10 }, (_, i) => listing(i)), ids: Array.from({ length: 37 }, (_, i) => `id${i}`),
    cheapest: { amount: 2, currency: "exalted" }, median: { amount: 6, currency: "exalted" },
    used: d.rows.filter((r) => r.enabled).map((r) => ({ text: r.text, id: r.id, min: r.min })), unmatched: ["12 to Accuracy Rating"], mode: "wide",
  });
  const limited = () => { if (bad) throw "Chợ yêu cầu chờ 37 giây"; };
  const chat = (text: string) => {
    if (bad) throw "Game không ở phía trước, chưa gửi.";
    return { sent: config.chatEnabled, text };
  };
  const line = (action: string, id: number) => {
    const c = cards.find((x) => x.id === id);
    if (!c) throw "Thẻ trade không còn.";
    const cmd: Record<string, string> = { invite: "/invite", trade: "/tradewith", kick: "/kick", hideout: "/hideout" };
    if (cmd[action]) return `${cmd[action]} ${c.player}`;
    if (action === "leave") return "/kick Hero";
    if (action === "resend") return `@${c.player} ${c.raw}`;
    return `@${c.player} ${config.tradeMessages[action as "wait"].replace("{item}", c.item ?? "that item")}`;
  };

  return {
    price_draft: (a: any) => ({ ...draft, rows: draft.rows.map((r) => ({ ...r, min: a.mode === "base" ? null : a.mode === "exact" ? r.value : r.min, enabled: a.mode !== "base" && r.enabled })) }),
    price_check: (a: any) => { limited(); return result(a.draft); },
    price_more: (a: any) => { limited(); return a.ids.map((id: string) => listing(Number(id.slice(2)))); },
    trade_link: () => "https://www.pathofexile.com/trade2",
    open_market: () => null,
    open_listing: () => null,
    set_trade_prefs: (a: any) => { Object.assign(config, a.prefs); void emit("prefs-changed", config); },
    chat_trade: (a: any) => {
      const r = chat(line(a.action, a.cardId));
      const next = a.action === "invite" ? "invited" : a.action === "trade" ? "trading" : null;
      if (r.sent && a.action === "thanks") { cards = cards.map((c) => (c.id === a.cardId ? { ...c, status: "done", thanked: true } : c)); push(); }
      if (r.sent && a.action === "leave") { cards = cards.filter((c) => c.id !== a.cardId || !c.thanked); push(); }
      if (next && r.sent) { cards = cards.map((c) => (c.id === a.cardId ? { ...c, status: next } : c)); push(); }
      return r;
    },
    chat_preview: (a: any) => line(a.action, a.cardId),
    chat_whisper_listing: (a: any) => chat(a.text),
    chat_quick: (a: any) => chat(a.id),
    paste_stash_search: (a: any) => chat(a.text),
    set_stash_regex: () => null,
    trades_state: state,
    trade_set: (a: any) => { cards = cards.filter((c) => c.id !== a.id); push(); },
    trade_lang: (a: any) => { cards = cards.map((c) => (c.id === a.id ? { ...c, lang: a.lang, langKnown: true } : c)); push(); },
    trade_history: () => history,
    trade_history_clear: () => { history = []; },
    watch_list: () => { if (bad) throw "Danh sách theo dõi bị hỏng (lỗi giả)."; return watches; },
    watch_add: (a: any) => (watches = [...watches, { id: `w${Date.now()}`, label: a.label, draft: a.draft, league: a.league, history: [] }]),
    watch_remove: (a: any) => (watches = watches.filter((w) => w.id !== a.id)),
    watch_rename: (a: any) => (watches = watches.map((w) => (w.id === a.id ? { ...w, label: a.label } : w))),
    watch_refresh: (a: any) => {
      limited();
      const w = watches.find((x) => x.id === a.id)!;
      w.history = [...w.history, { at: iso(0), amount: 6, currency: "exalted", exalted: 6, total: 44 }];
      return w;
    },
  };
}
