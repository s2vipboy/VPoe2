// Chạy giao diện không cần app (spec 26 §6): `?w=<cửa sổ>&s=empty|setup|disclosure|error|nomiles&item=currency`.
// Chỉ nạp khi DEV và không có Tauri; không vào bản build.
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import type { PanelId, PanelPatch } from "../api";
import { markNews } from "../whatsNew";
import { makeData } from "./mockData";
import { shopMocks } from "./mockShop";
import { tradeMocks } from "./mockTrade";
import { craftMocks } from "./mockCraft";
import { effectMocks } from "./mockEffects";
import { filterMocks } from "./mockFilter";

const CURRENCY_TEXT = "Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 12/20\n--------\nAugments a Rare item with a new random modifier";

/** Kết quả cài filter giả (spec 30). */
const val = (kind: string, base: string, label: string, ex: number, ilvl = 0) => ({ kind, base, label, ex, ilvl, mixed: false });
const FILTER_REPORT = {
  at: 1797900000, tag: "v1", minEx: 5, skipped: [], highTier: false, whiteOnly: true, priceError: null,
  hidden: [val("unique", "Leather Vest", "Tên unique bịa", 957), val("currency", "Iron Rune", "Iron Rune", 18), val("base", "Drakeskin Boots", "Drakeskin Boots", 11.3, 82)],
  raised: [val("base", "Ancestral Tiara", "Ancestral Tiara", 67.6, 82), val("unique", "Fur Plate", "Tên unique bịa 2", 22)],
};
const FILTER_BASES = ([
  ["Ancestral Tiara", 82, 67.6, 0], ["Obliterator Bow", 82, 50.4, 1], ["Vile Robe", 82, 37.8, 0], ["Storm Dagger", 82, 32.3, 3], ["Gold Ring", 81, 31, 1], ["Gold Amulet", 81, 30, 1], ["Vaal Greaves", 82, 25.2, 1],
  ["Massive Mitts", 81, 22.5, 1], ["Ornate Knife", 82, 21.5, 0], ["Ritual Dagger", 82, 20, 12], ["Warlord Cuirass", 81, 18, 1], ["Drakeskin Boots", 82, 11.3, 3], ["Cinquedea", 81, 2, 3], ["Runemastered Grand Regalia", 0, null, null], ["Sacrificial Regalia", 82, null, 1],
] as [string, number, number | null, number | null][]).map(([base, ilvl, ex, days]) => ({ base, ilvl, ex, total: 300, at: days == null ? null : new Date(Date.now() - days * 86_400_000).toLocaleDateString("sv-SE") }));

const want = (family: string, prefix: boolean, text: string, dps: number, ehp: number, bestTier = 1) => ({ family, prefix, text, bestTier, chance: 0.0195, targetTier: bestTier + 2, targetText: text, gain: { dps, ehp } });
const CRAFT_BASE = {
  base: "Sapphire Ring", ilvl: 81, openPrefixes: 0, openSuffixes: 1, slot: "Ring 1", measureError: null, weights: "verified_community", locked: 3, buildBase: false, whiteEx: null, chance: [],
  have: [{ text: "+95 to maximum Life", prefix: true, family: "IncreasedLife", tier: 2, gain: { dps: 0, ehp: 6.3 }, keep: true }],
  want: [want("ColdResistance", false, "+(36-40)% to Cold Resistance", 0, 9.5, 2), want("PhysicalDamage", true, "Adds (12-19) to (22-32) Physical Damage to Attacks", 8.9, 0), want("FireDamage", true, "Adds (25-29) to (37-45) Fire damage to Attacks", 7.8, 0)],
  verdict: "keep", label: "Giữ để craft",
  reasons: ["+95 to maximum Life là T2, hợp build (DPS +0.0%, EHP +6.3%)", "Còn trống 1 Suffix", "ilvl 81: 3 loại mod chưa mở được T1"],
};
const step = (action: string, goal: string, hitProbability: number, costEx: number, omens: string[] = []) => ({ action, omens, goal, hitProbability, costEx });
const CRAFT_ROUTES = [
  { profileId: "safe_steady", label: "Ổn định", expectedEx: 18, p50Ex: 17.8, p80Ex: 42.8, p95Ex: null, expectedClicks: 16, expectedRestarts: 9.6, weights: "verified_community", steps: [step("Greater Orb of Augmentation", "+(36-40)% to Cold Resistance (<=T4)", 0.045, 0.7), step("Essence of the Body", "+(100-119) to maximum Life (<=T3)", 1, 1)] },
  { profileId: "min_clicks", label: "Ít bước nhất", expectedEx: 120, p50Ex: 115, p80Ex: 295, p95Ex: null, expectedClicks: 5.5, expectedRestarts: null, weights: "verified_community", steps: [step("Restart (Fresh Base)", "", 1, 1), step("Perfect Orb of Augmentation", "+(36-40)% to Cold Resistance (<=T4)", 0.041, 20), step("Greater Exalted Orb", "+(100-119) to maximum Life (<=T3)", 0.12, 9, ["Omen of Sinistral Exaltation", "Omen of Homogenising Exaltation"])] },
];

const CRAFT_GUIDE = {
  id: "ring-mau", title: "Sample ring", markdown: "## Hướng dẫn mẫu", fitError: null, pricing: null,
  target: { slot: "Ring 1", base: "Sapphire Ring", ilvl: 81, want: ["T3 increased Life"], flex: [] },
  fit: {
    expectedCostEx: 18, p80CostEx: 42, p95CostEx: 90, warnings: [],
    steps: [{ uses: ["Greater Orb of Transmutation"], goal: "T3 maximum Life", probability: 0.08 }, { uses: ["Greater Exalted Orb", "Omen of Sinistral Exaltation"], goal: "T4 Cold Resistance", probability: 0.12 }, { uses: ["Preserved Collarbone"], goal: "mod Abyss", probability: 1 }],
    needs: [{ name: "Greater Orb of Transmutation", needExpected: 12.5, have: 20, missing: 0, status: "enough" }, { name: "Omen of Sinistral Exaltation", needExpected: 3, have: 1, missing: 2, status: "missing" }],
  },
};

const GAINS: Record<string, { dps: number; ehp: number; warnings: string[] }> = {
  "Weapon 1": { dps: 47.2, ehp: 0, warnings: [] }, "Body Armour": { dps: -1, ehp: 12.4, warnings: ["Thiếu 8 Strength"] }, "Ring 1": { dps: 0, ehp: 7.1, warnings: [] }, Boots: { dps: 0, ehp: -16.8, warnings: [] },
};
const NEW_BUILD = {
  class: "Duelist", ascendancy: "Master at Arms", level: 93, mainGroup: 3, dps: 52016, ehp: 18568, redText: true, missing: ["Toxic Residue"],
  skills: [{ group: 3, name: "Anchor Drop", supports: 4 }, { group: 7, name: "Berserk", supports: 2 }, { group: 10, name: "Stampede", supports: 5 }],
};

const ROOMS: Record<string, any> = {
  "Weapon 1": { slot: "Weapon 1", item: "Tidebreaker", unique: true, dps: 35.4, ehp: 0, mods: ["144% increased Physical Damage", "+3 to Level of all Melee Skills"] },
  "Weapon 2": { slot: "Weapon 2", item: "Chernobog's Pillar", unique: true, dps: -21.7, ehp: 13.7, mods: ["+134 to maximum Life"] },
  Helmet: { slot: "Helmet", item: "Blood Price", unique: true, dps: 4, ehp: 9.2, mods: ["+109 to maximum Life"] },
};

const GATE = '[RED_TEXT_GATE_REQUIRED] {"key":"ab12","effects":["Knight: Lead the Crusade: Skills which require Glory generate 3 Glory every 2 seconds","Runemark"]}';
const UPDATE_NOTES: Record<string, [string, string]> = {
  app: ["ok", "1.4.3"], pob2: ["done", "0.2.23 → 0.2.24 · PoB2 0.27.0"], data: ["ok", "Patch 1.0.1"], prices: ["done", "Conquerors of Wraeclast"], filter: ["ok", "NeverSink 1.0.3"],
};
async function mockUpdate(ids: string[]) {
  for (const id of ids) {
    void emit("update-step", { id, state: "run", note: "Đang kiểm…" });
    await new Promise((r) => setTimeout(r, 300));
    void emit("update-step", { id, state: UPDATE_NOTES[id][0], note: UPDATE_NOTES[id][1] });
  }
}

export function install(): void {
  const q = new URLSearchParams(location.search);
  const label = q.get("w") ?? "main";
  if (q.get("tab")) localStorage.setItem("overlayTab", q.get("tab")!); // chụp ảnh hướng dẫn
  const d = makeData(q.get("s") ?? "");
  const mockStash = (name: string, n: number, mode: string) => {
    const c = d.inventory.currency.find((x) => x.name === name);
    if (c) c.count = mode === "add" ? c.count + n : n;
    else d.inventory.currency.push({ name, count: n, source: "mock", readAt: new Date().toISOString() });
    return d.inventory;
  };
  if (q.has("new")) localStorage.removeItem("whatsNew.seen"); else markNews(); // ?new: bảng Có gì mới
  d.state.config.zoom = Number(q.get("zoom")) || 1; // ?zoom=1.3: thử Cỡ chữ
  const item = { currency: d.currency, waystone: d.waystone, gear: d.gearItem, magic: d.magicRing, unique: { ...d.unique, unidentified: !!q.get("unid") } }[q.get("item") ?? ""] ?? d.rare;
  const clip = { text: q.get("item") === "currency" ? CURRENCY_TEXT : `Item Class: ${item.itemClass}\nRarity: ${item.rarity}\n${item.name}`, item, error: null };

  // ?at=: đang đứng ở đâu (bảng Endgame).
  const AT: Record<string, [string, string, number]> = {
    sekhemas: ["Sanctum_2_Foyer_3", "Trial of the Sekhemas", 77], chaos: ["G3_10", "The Trial of Chaos", 79], map: ["MapCreek", "Creek", 80], onetry: ["MapVaalVault", "Sealed Vault", 80],
    boss: ["MapUberBoss_Ritual", "Caer Tarth", 79], sevira: ["Conquerors_Castle_Vampire_Arena", "The Sanguar Sanctuary", 80], halls: ["MapMothersoul_Female", "The Matriarch Halls", 80], home: ["HideoutCanal", "Canal Hideout", 65],
  };
  const at = AT[q.get("at") ?? ""];
  if (at) {
    Object.assign(d.snapshot!.state, { areaCode: at[0], zone: at[1], areaLevel: at[2], act: null, charLevel: 91 });
    localStorage.setItem("waystone.last", JSON.stringify({ at: Date.now() - 3 * 60_000, verdict: "careful", skips: 0, tier: 16, calm: 4, reasons: ["Fire Resistance còn 63%: đòn Fire đau thêm khoảng 48%", "Hồi Life và ES chậm đi 40%"] }));
  }

  // Cửa sổ trong suốt trên nền game: giả bằng nền rêu tối.
  document.documentElement.style.background = "#2f3a30";
  mockWindows(label);

  const panelsChanged = () => { void emit("panels-changed", d.panels.map((p) => ({ ...p }))); };
  const panel = (id: PanelId) => d.panels.find((p) => p.id === id)!;
  const setOpen = (id: PanelId, open: boolean) => {
    Object.assign(panel(id), { open, visible: open });
    panelsChanged();
    return null;
  };
  const reply = (v: unknown) => JSON.parse(JSON.stringify(v ?? null));

  const handlers: Record<string, (a: any) => unknown> = {
    get_state: () => d.state,
    get_lang: () => q.get("lang") ?? localStorage.getItem("dev.lang") ?? "vi",
    set_lang: (a) => { localStorage.setItem("dev.lang", a.lang); void emit("lang-changed", a.lang); },
    accept_disclosure: () => { d.state.disclosureNeeded = false; },
    set_setup_done: (a) => { d.state.config.setupDone = a.done; },
    set_ui_prefs: (a) => { Object.assign(d.state.config, a.prefs); void emit("prefs-changed", d.state.config); },
    load_build: () => { if (d.bad) throw "Không đọc được plan.json (lỗi giả)"; return d.build; },
    set_build_dir: (a) => { d.state.config.buildDir = a.path; return d.build; },
    list_builds: () => [{ dir: "D:\\builds\\hero_quake", name: d.build.name, class: "Warrior", ascendancy: "Titan", mainSkill: "Earthquake" }, { dir: "D:\\builds\\ice", name: "Comet Stormweaver ngân sách rẻ", class: "Sorceress", ascendancy: "Stormweaver", mainSkill: "Comet" }],
    pick_folder: () => "D:\\builds",
    pick_client_log: () => "D:\\Games\\Path of Exile 2\\logs\\Client.txt",
    find_client_logs: () => (d.empty ? [] : ["D:\\Games\\Path of Exile 2\\logs\\Client.txt"]),
    set_client_log_path: (a) => { d.state.config.clientLogPath = a.path; },
    map_journal: () => { if (d.bad) throw "không mở được Client.txt (lỗi giả)"; return d.empty ? { since: null, runs: [], deaths: [] } : d.journal; },
    get_log_snapshot: () => (d.empty ? null : d.snapshot),
    level_sync: () => d.snapshot,
    diagnostics: () => (q.has("nopob") ? { ...d.diagnostics, pob2: { found: false, path: null, detail: null } } : d.diagnostics),
    read_log_tail: () => ["dòng log giả"],
    get_paths: () => ({ configFile: "config.json", logFile: "overlay.log" }),
    slot_gains: () => (q.has("gains") ? { ...GAINS } : {}),
    slot_gain: async (a) => { await new Promise((r) => setTimeout(r, 900)); if (q.has("gate")) throw GATE; if (d.bad) throw "pob2 không tính được (lỗi giả)"; return GAINS[a.slot] ?? { dps: 0, ehp: 1.2, warnings: [] }; },
    panels_state: () => d.panels,
    panel_toggle: (a) => {
      setOpen(a.id, !panel(a.id).open);
      if (a.id === "trade") { d.state.config.tradeAutoOpen = panel(a.id).open; void emit("prefs-changed", d.state.config); }
    },
    panel_open: (a) => setOpen(a.id, true),
    panel_close: (a) => setOpen(a.id, false),
    panel_keyboard: () => null,
    panel_set: (a: { id: PanelId; patch: PanelPatch }) => { Object.assign(panel(a.id), a.patch); panelsChanged(); },
    hotkey_actions: () => d.actions,
    set_hotkey: (a) => {
      const clash = a.key && d.actions.find((x) => x.key === a.key && x.id !== a.id);
      if (clash) throw `${a.key} đang dùng cho ${clash.label}`;
      Object.assign(d.actions.find((x) => x.id === a.id)!, { key: a.key, error: null });
      return d.actions;
    },
    reset_hotkeys: () => { d.actions.forEach((x) => (x.key = x.default)); return d.actions; },
    get_inventory: () => d.inventory,
    save_inventory: (a) => { d.inventory = a.inv; },
    add_item_text: () => mockStash("Exalted Orb", 12, "add"),
    apply_currency: (a) => mockStash(a.name, a.count, a.mode),
    get_stash_prices: () => ({
      league: "Standard", updatedAt: d.snapshot.readAt, rates: { divine: { exalted: 120, samples: 1, at: d.snapshot.readAt, source: "ninja" } }, totalExalted: 320, divineExalted: 120, unpriced: [], unknown: [],
      note: null, queried: 0, ninjaAt: d.snapshot.readAt, ninjaTypes: [], ninjaLines: 3, ninjaCalls: 1,
      items: d.inventory.currency.map((c) => ({ name: c.name, id: null, image: null, count: c.count, unitExalted: 1, totalExalted: c.count, source: "ninja", change7: 14 })),
    }),
    currency_quote: () => ({ name: "Greater Regal Orb", unitExalted: 2.46, divineExalted: 298.2, thin: false, image: null, at: d.snapshot.readAt, source: "ninja", samples: 0, fromCache: false }),
    get_last_item: () => (d.empty ? null : clip),
    read_clipboard_once: () => (location.search.includes("bench") ? { text: "x", error: null, item: { ...d.rare, itemClass: q.get("bench") === "amulet" ? "Amulets" : "Gloves", name: q.get("bench") === "amulet" ? "Dusk Charm" : "Vortex Grip", baseType: q.get("bench") === "amulet" ? "Gold Amulet" : "Utility Wraps", itemLevel: 81, quality: 20, sockets: q.get("bench") === "amulet" ? null : "S", runes: [], implicits: q.get("bench") === "amulet" ? ["14% increased Rarity of Items found"] : [], enchants: [] } } : clip),
    measure_build: (a) => { if (q.has("gate")) throw GATE; return (a.goal ? { ...d.sheet, dps: 257300, ehp: 18560, life: 2893, spiritUnreserved: 0, resists: { fire: 75, cold: 75, lightning: 75, chaos: 40 } } : d.sheet); },
    get_cached_stats: (a) => (a.goal ? null : d.sheet),
    // ?prices=old|bad: vừa lấy xong, hoặc lỗi mạng
    prices_refresh: async () => {
      if (q.get("prices") === "old") return { fetched: 0, warning: null };
      for (let i = 0; i <= 23; i++) {
        void emit("prices-progress", { done: i, total: 23 });
        await new Promise((r) => setTimeout(r, 150));
        if (i === 5 && q.get("prices") === "bad") { void emit("prices-progress", { done: 0, total: 0 }); throw "poe.ninja bận, thử lại sau 300 giây"; }
      }
      void emit("prices-progress", { done: 0, total: 0 });
      void emit("rates-changed", null);
      return { fetched: 23, warning: null };
    },
    update_all: () => mockUpdate(["app", "pob2", "data", "prices", "filter"]),
    pob2_install: async () => { await mockUpdate(["pob2"]); q.delete("nopob"); },
    pob2_gate_accept: () => { q.delete("gate"); },
    check_item: () => {
      if (q.has("gate")) throw GATE;
      return {
        item,
        results: [{ slot: "Boots", dpsKey: "TotalDPS", dpsBefore: 18250, dpsAfter: 18250, ehpBefore: 6420, ehpAfter: 6890, lifeBefore: 1450, lifeAfter: 1512, deltas: [], warnings: [] }],
      };
    },
    builds_that_use: () => ({ builds: [], skipped: 0 }),
    upgrade_slots: () => ["Weapon 1", "Weapon 2", "Helmet", "Gloves", "Boots", "Ring 1", "Charm 1", "Jewel 19598"],
    list_crafts: () => (d.empty ? [] : [CRAFT_GUIDE]),
    craft_slots: () => [{ key: "boots", label: "Boots", group: "Armour", buildSlot: "Boots" }],
    craft_bases: () => ({ bases: ["Iron Greaves"], truncated: false }),
    craft_mods: () => ({ base: "Iron Greaves", ilvl: 45, maxPrefixes: 3, maxSuffixes: 3, weights: "verified_community",
      prefixes: [{ id: "IncreasedLife", name: "maximum Life", tiers: [{ tier: 1, text: "+(100-119) to maximum Life", ilvlReq: 40, chance: 0.0011 }, { tier: 2, text: "+(85-99) to maximum Life", ilvlReq: 30, chance: 0.0129 }] }],
      suffixes: [{ id: "FireResistance", name: "Fire Resistance", tiers: [{ tier: 1, text: "+(41-45)% to Fire Resistance", ilvlReq: 40, chance: 0.0455 }] }] }),
    regex_make: () => ({ regex: "move|life", charCount: 9, maxChars: 250, truncated: false, omitted: [] }),
    gem_icon: (a: any) => `https://repoe-fork.github.io/poe2/${a.path}.webp`,
    craft_base: () => CRAFT_BASE,
    craft_base_route: () => ({ feasible: true, infeasibleReason: null, verdict: "craft", mustHave: [], flex: [], warnings: [], raw: null, routes: CRAFT_ROUTES }),
    filter_status: () => ({ latestTag: "v1", publishedAt: null, installedTag: "v1", dir: "Documents", dirExists: true, installedFile: q.get("filter") === "none" ? null : "VPoe2.filter", applied: q.get("filter") !== "dirty", inGame: q.get("filter") === "other" ? "NeverSink's filter 2 - 5-UBER-STRICT (darkmode) .filter" : "VPoe2.filter", extra: FILTER_REPORT }),
    filter_install: () => ({ latestTag: "v1", publishedAt: null, installedTag: "v1", dir: "Documents", dirExists: true, installedFile: q.get("filter") === "none" ? null : "VPoe2.filter", applied: q.get("filter") !== "dirty", inGame: q.get("filter") === "other" ? "NeverSink's filter 2 - 5-UBER-STRICT (darkmode) .filter" : "VPoe2.filter", extra: FILTER_REPORT }),
    set_filter_prefs: () => null,
    node_power: (a) => ({ stat: a.stat, base: 100, nodes: [23764, 13505, 63739, 27176, 1546, 5777, 14799, 32683, 46124, 44293].map((id, i) => ({ id: String(id), power: 9 - i * 0.7, pct: 9 - i * 0.7, allocated: false, pathDist: 2 + (i % 5) })) }),
    filter_bases: () => FILTER_BASES,
    filter_base_measure: (a: any) => ({ ...a, ex: 12, total: 40, at: "2026-12-22" }),
    filter_keep: () => null,
    item_kinds: (a: any) => a.names.map((n: string) => (/Orb$/.test(n) ? "currency" : /Greaves|Ring|Belt/.test(n) ? "rare" : "unique")),
    gamedata_status: () => ({
      patch: "1.0", build: null, fetchedAt: null, lastCheckAt: null, autoCheck: true, datasets: [], hasChanges: false,
      changesSeen: true, lastError: null, verify: [], verifiedAt: null, engineNote: null,
    }),
    gamedata_anoint_flags: () => [],
    gamedata_gems_at: () => [],
    // ?char=none | part: chưa nạp nhân vật, hoặc mới thay hai món.
    character_view: () => (d.empty || q.get("char") === "none" ? null : q.get("char") === "part" ? { ...d.character, worn: ["Weapon 1", "Belt"], gear: d.character.gear.filter((g) => /Weapon 1$|Belt/.test(g.slot)), skills: [], tree: null, level: null, class: null, ascendancy: null, hasLink: false } : d.character),
    character_import: async () => { await new Promise((r) => setTimeout(r, 600)); if (d.bad) throw "Không lấy được build từ link này."; q.set("char", "whole"); void emit("build-changed"); return d.character; },
    pob_current_clear: () => { q.set("char", "none"); void emit("build-changed"); return null; },
    build_milestones: () => (q.get("s") === "nomiles" ? [] : [20, 40]).map((level) => ({ level, classId: 1, ascendancyId: "Warrior1", nodes: [44871, 4739, 30346, 56216, 18845, 22419, 29695, 34006, 9485, 1755, 55807, 18407, 43736, 15408, 60685, 41965, 6686, 47555, 2254, 42736, 1826, 51184, 39886, 53697, 14666, 4748, 13769, 47307, 4203, 39037, 22314, 29502, 3242, 56935, 3041, 9642, 17973, 59636, 36302, 30555].slice(0, level - 2), gems: [{ skill: "Rolling Slam", supports: ["Brutality"] }] })),
    build_levels: () => null,
    panel_take_nav: () => null,
    item_tip_take: () => ({
      seq: 1, room: Number(q.get("room")) || 700,
      data: {
        name: "Storm Grasp Iron Greaves", rarity: "Rare", ilvl: 81, corrupted: true, online: "online", fee: 1250,
        cmp: [
          { label: "Armour", mine: "412", theirs: "655", diff: 243, unit: "", tone: "up" },
          { label: "% increased Movement Speed", mine: "30%", theirs: "25%", diff: -5, unit: "%", tone: "down" },
          { label: "to maximum Life", mine: "88", theirs: "121", diff: 33, unit: "", tone: "up" },
          { label: "% to Lightning Resistance", mine: "41%", theirs: null, diff: null, unit: "%", tone: "down" },
          { label: "% to Chaos Resistance", mine: null, theirs: "17%", diff: null, unit: "%", tone: "up" },
          { label: "% increased Rarity of Items found", mine: "12%", theirs: "12%", diff: 0, unit: "%", tone: "" },
          { label: "% reduced Slowing Potency of Debuffs on You", mine: null, theirs: "24%", diff: null, unit: "%", tone: "" },
        ],
      },
    }),
    levels_running: () => false,
    pob_current_status: () => d.gear ?? (q.get("gear") ? { at: Math.floor(Date.now() / 1000) - Number(q.get("gear")) * 86400, worn: null } : null),
    new_build_read: async (a) => { await new Promise((r) => setTimeout(r, 600)); if (d.bad || !a.source.includes("/")) throw 'Không lấy được build từ link này. Trên trang nhân vật poe.ninja, bấm "Copy PoB Code" rồi dán mã vào đây.'; return NEW_BUILD; },
    new_build_main: async (a) => { await new Promise((r) => setTimeout(r, 600)); return { ...NEW_BUILD, mainGroup: a.group, dps: a.group === 7 ? 0 : 12622 }; },
    new_build_create: (a) => { d.build = { ...d.build!, name: a.name, stages: [], regexLines: [], vendorRegex: null, pobCode: null }; void emit("build-changed"); return d.build; },
    wear_slots: () => (/Ring/.test(item.baseType ?? "") ? [{ slot: "Ring 1", item: "Brood Knot" }, { slot: "Ring 2", item: "Polcirkeln" }] : [{ slot: "Boots", item: "Rage Track" }]),
    wear_item: async (a) => { await new Promise((r) => setTimeout(r, 800)); d.gear = { at: Math.floor(Date.now() / 1000), worn: [a.slot] }; void emit("build-changed"); return d.gear; },
    wear_undo: () => { d.gear = null; void emit("build-changed"); return null; },
    trade_sound_test: () => {},
    upgrade_draft: (a) => ({ slot: a.slot, stat: "FullDPS", ehpWeight: 0.5, equippedItem: "Hate Coil", category: null, rarity: null, minWeight: 24, extra: {}, countMin: 3,
      weights: ["# to maximum Life", "#% to Fire Resistance", "#% to Lightning Resistance", "Adds # to # Physical Damage to Attacks"].map((text, i) => ({ id: `m${i}`, text, weight: 5 - i, enabled: true })) }),
    upgrade_search: async (a) => {
      await new Promise((r) => setTimeout(r, 400));
      const l = shopMocks(false, d.empty).shop_search({ draft: { rows: [] } as never }).listings;
      return { cached: false, slot: a.draft.slot, stat: "FullDPS", league: "Standard", searchId: "gia", url: "", total: 214, evaluated: l.length, warning: null,
        listings: l.map((x, i) => ({ ...x, valid: i !== 7, reason: i === 7 ? "Không mặc được" : null, scoreDelta: 9 - i, dpsPct: i === 7 ? null : 12.4 - i * 2.1, ehpPct: i === 7 ? null : 3.2 * i - 4, priceEx: x.amount, ratio: (9 - i) / x.amount })) };
    },
    upgrade_room: async (a) => { await new Promise((r) => setTimeout(r, 400)); if (d.bad) throw "PoB2 không đo được (lỗi giả)"; return ROOMS[a.slot] ?? { slot: a.slot, item: "Dusk Claw", unique: false, dps: -1.8, ehp: 5.8, mods: ["+33% to Lightning Resistance"] }; },
    unique_price: (a: any) => ({ at: Math.floor(Date.now() / 1000) - 7200, divine: 303, matches: a.name ? [{ name: a.name, base: a.base, ex: 957, listings: 23 }] : [{ name: "Unique bịa A", base: a.base, ex: 957, listings: 23 }, { name: "Unique bịa B", base: a.base, ex: 2.4, listings: 310 }] }),
    anoint_rank: () => ({ equipped: "Sample Amulet", currentAnoint: null, stat: "TotalDPS", tried: 2, zero: 0, invalid: 0, rows: [
      { name: "A Debt to Darkness", nodeId: 47569, recipe: ["Greed", "Guilt", "Suffering"], dpsPct: 2.1, ehpPct: 0, scoreDelta: 2, valid: true, reason: null },
      { name: "Abasement", nodeId: 7338, recipe: ["Paranoia", "Despair", "Fear"], dpsPct: 0, ehpPct: 1.4, scoreDelta: 1, valid: true, reason: null },
    ] }),
    // Dòng mẫu tự viết theo dạng của ExileDB, không phải số thật.
    gamedata_lookup: (a) => (a.kind !== "gems" || a.name === "Rage" ? null : { name: a.name, page: "https://exiledb.com/gems/sample", levels: [1, 10, 20].map((level) => ({
      level, requiredLevel: level * 3, cost: `${level + 5} Mana`,
      lines: ["Adds 13 to 16 Fire Damage", `${level}% increased Elemental Damage with Attacks`, "Aftershock: Adds 5 to 86 Lightning Damage", "Aftershock: Sample line without a translation"],
    })) }),
    autostart_get: () => false,
    "plugin:app|version": () => "0.1.0",
    ...tradeMocks(d.state.config, d.bad, d.empty, item),
    ...shopMocks(d.bad, d.empty),
    ...filterMocks(d.bad, d.empty),
    ...craftMocks(d.bad, d.empty),
    ...effectMocks(d.bad, d.empty),
  };

  mockIPC(async (cmd, args) => reply(await handlers[cmd]?.(args ?? {})), { shouldMockEvents: true });
}
