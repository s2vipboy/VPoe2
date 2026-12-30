// Dữ liệu giả cho Kiểm giá, bảng Trade, Mua bán, Theo dõi giá (spec 27). Tên đều bịa.
import { emit } from "@tauri-apps/api/event";
import type { Config, FilterRow, HistoryEntry, PriceListing, PriceResult, ParsedItem, QueryDraft, TradeCard, Watch } from "../api";

export function tradeMocks(config: Config, bad: boolean, empty: boolean, item: ParsedItem) {
  const nowS = Math.floor(Date.now() / 1000);
  const iso = (min: number) => new Date(Date.now() - min * 60000).toISOString();
  const off = { on: false, min: null, max: null };
  const row = (i: number, text: string, tag: string, value: number | null, enabled = true, note: string | null = null): FilterRow =>
    ({ key: `s${i}`, text, id: `x.${i}`, option: null, value, min: value == null ? null : Math.floor(value * 0.9), max: null, enabled, tag, note });
  /** Giống trade.rs: DPS hoặc phòng thủ, tổng kháng, rồi từng dòng của món. */
  function rowsOf(it: ParsedItem): FilterRow[] {
    const lines = it.mods.flatMap((m) => m.text.map((t) => ({ t, k: m.kind })));
    const res = lines.filter((l) => /to (Fire|Cold|Lightning) Resistance/.test(l.t)).reduce((s, l) => s + parseFloat(l.t), 0);
    const maces = it.itemClass === "Two Hand Maces", boots = it.itemClass === "Boots", uni = it.rarity === "Unique";
    let i = 0;
    const head = [
      ...(maces ? [row(i++, uni ? "Physical DPS 472" : "Physical DPS 412", "equip", uni ? 472 : 412, !uni, uni ? null : "ở Quality 20%, hiện tại 384"), ...(uni ? [] : [row(i++, "Elemental DPS 42", "equip", 42, false), row(i++, "Total DPS 455", "equip", 455, false, "ở Quality 20%, hiện tại 427")]), { ...row(i++, "Sockets 3", "socket", 3, true, "nhiều hơn mức thường"), min: 3 }] : []),
      ...(boots ? [row(i++, "Armour 151", "equip", 151, true, "ở Quality 20%, hiện tại 132"), row(i++, "Energy Shield 42", "equip", 42, true, "ở Quality 20%, hiện tại 37")] : []),
      ...(res && !uni ? [row(i++, `+${res}% total Elemental Resistance`, "pseudo", res)] : []),
    ];
    const body = lines.filter((l) => !/not listed by the market/.test(l.t)).map(({ t, k }) => {
      const note = /Resistance/.test(t) ? "đã gộp vào tổng kháng" : maces && !uni && /Physical Damage|Attack Speed|Adds .* Damage/.test(t) ? "đã tính trong DPS" : /Armour and Energy/.test(t) ? "đã tính trong phòng thủ" : null;
      const off = !!note || ["implicit", "rune", "enchant"].includes(k) || (uni && !/280%/.test(t));
      return row(i++, t, k === "prefix" || k === "suffix" || k === "unique" ? "explicit" : k, parseFloat(t.replace(/^\D+/, "")) || null, !off, note);
    });
    return [...head, ...body, ...(uni ? [] : it.rarity === "Magic" ? [row(i++, "1 Empty Suffix", "empty", 1, false)] : boots || maces ? [row(i++, "1 Empty Prefix", "empty", 1, false)] : [])];
  }
  const draft: QueryDraft = {
    name: item.rarity === "Unique" ? item.name ?? null : null, typeLine: item.rarity === "Magic" ? "Sapphire Ring" : item.baseType ?? null, useType: item.rarity !== "Rare" || item.itemClass === "Waystones", category: "armour.boots", rarity: "nonunique",
    rows: item.itemClass === "Waystones" ? item.mods.flatMap((m) => m.text).map((t, i) => row(i, t, "explicit", null, false)) : rowsOf(item),
    ilvl: { on: false, min: item.itemLevel ?? null, max: null }, quality: off, gemLevel: off, corrupted: item.corrupted || null, unmatched: item.mods.flatMap((m) => m.text).filter((t) => /not listed by the market/.test(t)),
    status: "available", listed: null, priceCurrency: null, price: off, collapse: true,
  };
  const listing = (i: number): PriceListing => {
    const instant = i % 3 === 0;
    return {
      id: `id${i}`, amount: i === 0 ? 40 : 1.2 + (i % 5) * 0.3, currency: i ? "divine" : "exalted", ilvl: 45 + i, indexed: iso(3 + i * 47),
      name: `${["Gale Trail", "Dread Stride", "Oblivion Spur"][i % 3]} ${item.baseType}`, seller: `SampleTrader_${i}`, online: (["online", "afk", "offline"] as const)[i % 3 === 1 ? 0 : i % 4 === 2 ? 1 : i % 5 === 4 ? 2 : 0],
      instant, fee: instant ? 1200 : null, corrupted: i === 4, rarity: "Rare",
      whisper: instant ? null : `@SampleTrader_${i} Hi, I would like to buy your Gio Lua Iron Greaves listed for ${2 + i} exalted in Standard (stash tab "~price"; position: left ${i + 1}, top 2)`,
      lines: item.mods.flatMap((m) => m.text).filter((_, j) => (i + j) % 5 !== 4).map((t) => ({ kind: "explicit", text: t.replace(/\d+/, (n) => String(Math.max(1, Number(n) + ((i % 4) - 1) * 4))), tier: "P2" }))
        .concat(i % 2 ? [{ kind: "explicit", text: "+42% to Chaos Resistance", tier: "S1" }] : []),
      equip: item.itemClass === "Two Hand Maces" ? [["Physical DPS", 380 + i * 14], ["Total DPS", 402 + i * 14]] : item.itemClass === "Boots" ? [["Armour", 120 + i * 9], ["Energy Shield", 42]] : [],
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
