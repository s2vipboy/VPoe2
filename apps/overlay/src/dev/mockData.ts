// Dữ liệu giả cho chạy thử trong trình duyệt. Tên đều bịa, không lấy từ người chơi nào.
import type {
  AppState, BuildView, Diagnostics, GearStatus, HotkeyAction, Inventory, Journal, LogSnapshot, PanelId, PanelView, ParsedItem, StatSheet,
} from "../api";

const ago = (min: number) => new Date(Date.now() - min * 60000).toISOString();

const ACTION_ROWS: [string, string, string, string, boolean][] = [
  ["price", "Kiểm giá", "Trong game", "Alt+E", false],
  ["translate", "Dịch món", "Trong game", "Alt+D", false],
  ["search", "Tìm nhanh", "Trong game", "Alt+F", false],
  ["shop", "Chợ: tìm món, đổi currency", "Trong game", "Alt+M", false],
  ["quest", "Nhiệm vụ", "Bảng", "Alt+1", false],
  ["skills", "Skill & Passive", "Bảng", "Alt+2", false],
  ["endgame", "Endgame", "Bảng", "Alt+3", false],
  ["atlas", "Atlas", "Bảng", "Alt+4", false],
  ["trade", "Trade", "Bảng", "Alt+T", false],
  ["bar", "Thanh nút", "Bảng", "", false],
  ["main", "Cửa sổ chính", "App", "Ctrl+Shift+O", true],
  ["market", "Chợ", "App", "Ctrl+Shift+M", false],
  ["levelSync", "Đọc lại Client.txt", "App", "Ctrl+Shift+L", false],
  ["panic", "Ẩn / hiện lại tất cả", "App", "Ctrl+Shift+H", true],
];

export function makeData(scene: string) {
  const empty = scene === "empty";
  const bad = scene === "error";
  const actions: HotkeyAction[] = ACTION_ROWS.map(([id, label, group, def, alwaysOn]) => ({
    id, label, group, default: def, alwaysOn, key: def,
    error: bad && id === "price" ? "Alt+E đang bị app khác giữ" : null,
  }));
  const panelRows: [PanelId, string][] = [
    ["bar", "Thanh nút"], ["quest", "Nhiệm vụ"], ["skills", "Skill & Passive"], ["endgame", "Endgame"],
    ["atlas", "Atlas"], ["trade", "Trade"], ["search", "Tìm nhanh"], ["shop", "Chợ"],
  ];
  const panels: PanelView[] = panelRows.map(([id, title]) => ({
    id, title, hotkey: actions.find((a) => a.id === id)?.key || null,
    open: id === "bar" || id === "quest" || id === "trade", visible: id === "bar" || id === "quest",
    pinned: id === "bar", clickThrough: false, textMode: id === "quest",
  }));

  const state: AppState = {
    paused: bad,
    disclosureNeeded: scene === "disclosure",
    hotkeyErrors: bad ? ["Alt+E đang bị app khác giữ"] : [],
    config: {
      version: 3,
      disclosureAcceptedAt: ago(9000),
      buildDir: empty || scene === "setup" ? null : "D:\\builds\\hero_quake",
      hotkeys: Object.fromEntries(actions.map((a) => [a.id, a.key])),
      panels: {},
      autoHidePanels: true,
      hotkeysOnlyInGame: true,
      opacity: 0.96,
      showOnStart: true,
      buildsRoot: empty || scene === "setup" ? null : "D:\\builds",
      alwaysOnTop: true,
      clientLogPath: empty || scene === "setup" ? null : "D:\\Games\\Path of Exile 2\\logs\\Client.txt",
      advisor: { sellThresholdEx: 1, keepGainPct: 1 },
      zoom: 1,
      advancedCopy: false,
      closeItemOnBlur: true,
      lang: "vi",
      closeToTray: true,
      autoFollow: !empty,
      guideAutoShow: true,
      chatEnabled: true,
      tradeAutoOpen: true,
      tradeMessages: { wait: "Hi, one moment please, I'm in a map.", thanks: "Thanks for the trade, have a nice day!", sold: "Sorry, {item} is already sold.", ask: "Hi, I'm interested in your {item}. Is it still available?" }, tradeAutoLang: true, tradeSound: true, tradeVolume: 60,
      filterExtra: { on: true, minEx: 5, unique: true, currency: true, base: true, highTier: true, build: true, keep: [{ base: "Sapphire Ring", ilvl: 75 }] },
      setupDone: scene !== "setup",
      marketLeague: null,
      windows: { main: null },
    },
  };

  const build: BuildView = {
    name: "Hero Quake (sample)", class: "Warrior", ascendancy: "Titan", mainSkill: "Earthquake", league: "Standard",
    patch: "1.0",
    measured: {
      engine: "pob2", level: 34, dps: 18250, ehp: 6420, spiritFree: 10, life: 1450, energyShield: 0,
      redText: bad ? ["Cơ chế mẫu chưa mô phỏng"] : [],
      resists: { fire: 75, cold: bad ? 41 : 75, lightning: 75, chaos: 0 },
    },
    stages: [
      { id: "s1", levelFrom: 1, levelTo: 40, zoneHint: "Act 1–2", mainSkill: "Rolling Slam",
        gems: [["Rolling Slam", "Brutality"], ["Infernal Cry"]], gear: ["Mace 2 tay"], tips: ["Lấy Life trước"], simulated: false },
    ],
    regexLines: [{ label: "Boots", pattern: "rune of|move" }],
    vendorRegex: "move|life",
    pobCode: null,
    trees: [{ title: "Level 34", treeVersion: "0_4", classId: 1, ascendClassId: 1, ascendancyId: "Warrior1", nodes: scene === "nomiles" ? [44871, 4739, 30346, 56216, 18845, 22419, 29695, 34006, 9485, 1755, 55807, 18407, 43736, 15408, 60685, 41965, 6686, 47555, 2254, 42736, 1826, 51184, 39886, 53697, 14666, 4748, 13769, 47307, 4203, 39037] : [] }],
    skills: [
      { label: "Chính", enabled: true, gems: ["Earthquake", "Brutality"].map((name) => ({ name, gemId: null, level: 9, quality: 0, enabled: true })) },
    ],
  };

  const snapshot: LogSnapshot = {
    state: { zone: "Clearfell", areaCode: "G1_2", areaLevel: 2, act: 1, charName: "Hero", charClass: "Warrior", charLevel: 4, zoneAt: ago(3), levelAt: ago(8),
      allocated: ["energy_shield15", "spells18", "energy_shield14", "spell_criticals1"],
      atlasAllocated: ["AtlasExpeditionNotable8"] },
    session: {
      startedAt: ago(74), zonesEntered: 9, deaths: 1, levelUps: 3, recentZones: [], mapsCount: 2, avgMapSeconds: 265,
      maps: [
        { name: "Bản đồ A", code: "MapA", level: 65, enteredAt: ago(40), seconds: 240 },
        { name: "Bản đồ B", code: "MapB", level: 66, enteredAt: ago(20), seconds: 290 },
      ],
      events: [
        { kind: "zone", at: ago(30), label: "The Riverbank", code: "G1_1", level: 1 },
        { kind: "death", at: ago(12), label: "Hero", code: null, level: null },
        { kind: "level", at: ago(8), label: "Hero lên lv 4", code: null, level: 4 },
      ],
    },
    stageIndex: 0,
    path: "Client.txt",
    readAt: ago(1),
    live: true,
  };

  // Client.txt ghi giờ máy dạng "YYYY/MM/DD HH:MM:SS".
  const logTime = (min: number) => {
    const t = new Date(Date.now() - min * 60_000), p = (n: number) => String(n).padStart(2, "0");
    return `${t.getFullYear()}/${p(t.getMonth() + 1)}/${p(t.getDate())} ${p(t.getHours())}:${p(t.getMinutes())}:${p(t.getSeconds())}`;
  };
  const places: [string, number, boolean][] = [["Hive", 71, true], ["Creek", 72, true], ["Trial of the Sekhemas", 71, false], ["Confluence", 72, true], ["Augury", 70, true],
    ["Mineshaft", 70, true], ["Sandspit", 70, true], ["Rathmire Castle", 70, false], ["Headland", 71, true], ["Spring", 71, true]];
  const journal: Journal = {
    since: logTime(14 * 1440),
    runs: Array.from({ length: 46 }, (_, i) => {
      const [name, level, map] = places[(i * 7) % places.length];
      return { name, code: name, level, map, at: logTime(20 + i * 190), seconds: i === 5 ? 12 : map ? 240 + ((i * 97) % 420) : 2100 + i * 9, deaths: i % 9 === 2 ? 2 : i % 7 === 3 ? 1 : 0 };
    }),
    deaths: [["Hive", 60], ["Sandspit", 700], ["Hive", 900], ["Rathmire Castle", 2000], ["Rathmire Castle", 2010], ["Rathmire Castle", 2020], ["Utzaal", 7000]]
      .map(([zone, min]) => ({ zone: String(zone), at: logTime(Number(min)), level: 70, campaign: zone === "Utzaal" })),
  };

  const sheet: StatSheet = {
    level: 34, className: "Warrior", ascendClassName: "Titan", pointsUsed: 38, pointsTotal: 40, ascUsed: 4, ascTotal: 4,
    dps: 18250, dpsKey: "TotalDPS", totalDps: 18250, dotDps: 0, averageDamage: 9100, speed: 1.1, critChance: 8, critMultiplier: 2,
    hitChance: 92, manaCost: 24, ehp: 6420, life: 1450, lifeUnreserved: 1450, mana: 320, manaUnreserved: 280, energyShield: 0,
    armour: 2100, evasion: 120, evadeChance: 4, deflectChance: 0, blockChance: 0, spirit: 40, spiritUnreserved: 10,
    maxHit: { phys: 2900, fire: 4100, cold: 3800, lightning: 4100, chaos: 1500 },
    resists: { fire: 75, cold: 75, lightning: 75, chaos: 0 }, overcap: { fire: 8, cold: 0, lightning: 12, chaos: 0 },
    lifeRegen: 30, manaRegen: 18, warnings: [], pob2Version: "mock", gamePatch: "1.0", measuredAt: ago(5), xmlPath: null, xmlMtime: null,
  };

  const rare: ParsedItem = {
    itemClass: "Boots", rarity: "Rare", name: "Draught Track", baseType: "Iron Greaves", itemLevel: 45, reqLevel: 33,
    implicits: [], runes: [], enchants: [], explicits: ["20% increased Movement Speed", "+62 to maximum Life"], crafted: [],
    corrupted: false, unidentified: false, properties: [["Armour", "142"]], advanced: false,
    mods: ["20% increased Movement Speed", "+62 to maximum Life"].map((t) => ({ kind: "explicit" as const, name: null, tier: null, tags: [], text: [t], ranges: [], rollPct: null })),
  };
  const line = (kind: "implicit" | "rune" | "prefix" | "suffix", tier: number | null, text: string) => ({ kind, name: null, tier, tags: [], text: [text], ranges: [], rollPct: null });
  const gearItem: ParsedItem = {
    ...rare, itemClass: "Quarterstaves", name: "Foe Scratch", baseType: "Gothic Quarterstaff", itemLevel: 60, properties: [], advanced: true,
    mods: [
      line("rune", null, "Adds 13 to 16 Fire Damage"), line("implicit", null, "Ambushing Hits with this weapon inflict Bleeding"),
      line("prefix", 4, "70% increased Elemental Damage with Attacks"), line("prefix", 3, "Adds 5 to 86 Lightning Damage"),
      line("suffix", 2, "+2 to Level of all Melee Skills"), line("suffix", 5, "Grants 2 Life per Enemy Hit"), line("suffix", 1, "Sample line without a translation"),
    ],
  };
  const currency: ParsedItem = {
    ...rare, itemClass: "Stackable Currency", rarity: "Currency", name: "Exalted Orb", baseType: null, itemLevel: null, reqLevel: null,
    stackSize: [12, 20], mods: [], explicits: [], properties: [],
  };

  const inventory: Inventory = empty
    ? { currency: [], items: [] }
    : {
        league: "Standard", updatedAt: ago(50),
        currency: [["Exalted Orb", 34], ["Divine Orb", 2], ["Regal Orb", 11]].map(([name, count]) => ({ name: name as string, count: count as number, source: "mock", readAt: ago(50) })),
        items: [],
      };

  const diagnostics: Diagnostics = {
    appVersion: "0.1.0", gameRunning: !bad, gameForeground: false,
    clientLog: { path: state.config.clientLogPath ?? null, exists: !!state.config.clientLogPath, sizeBytes: 204800, modified: ago(2), lastLineAt: ago(2) },
    pob2: { found: !bad, path: bad ? null : "pob2.exe", detail: null },
    hotkeys: { registered: actions.filter((a) => a.key).map((a) => a.key), errors: state.hotkeyErrors },
    autoFollow: state.config.autoFollow, watcherRunning: state.config.autoFollow, configFile: "config.json", logFile: "overlay.log",
  };

  const waystone: ParsedItem = {
    ...rare, itemClass: "Waystones", name: "Dim Passage", baseType: "Waystone (Tier 10)", properties: [],
    explicits: ["Monsters deal 24% of Damage as Extra Cold", "Players have 40% less Recovery Rate of Life and Energy Shield", "-12% maximum Player Resistances"],
    mods: ["Monsters deal 24% of Damage as Extra Cold", "Players have 40% less Recovery Rate of Life and Energy Shield", "-12% maximum Player Resistances"]
      .map((t) => ({ kind: "explicit" as const, name: null, tier: null, tags: [], text: [t], ranges: [], rollPct: null })),
  };

  return { gear: null as GearStatus | null, state, build, snapshot, journal, sheet, rare, gearItem, currency, waystone, inventory, diagnostics, actions, panels, empty, bad };
}
