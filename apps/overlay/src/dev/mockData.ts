// Dữ liệu giả cho chạy thử trong trình duyệt. Tên đều bịa, không lấy từ người chơi nào.
import type {
  AppState, BuildView, CharacterView, GearItem, Diagnostics, GearStatus, HotkeyAction, Inventory, Journal, LogSnapshot, PanelId, PanelView, ParsedItem, StatSheet,
} from "../api";

const ago = (min: number) => new Date(Date.now() - min * 60000).toISOString();

const ACTION_ROWS: [string, string, string, string, boolean][] = [
  ["price", "Kiểm giá", "Trong game", "Alt+E", false],
  ["translate", "Kiểm giá (phím thứ hai)", "Trong game", "", false],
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
      zoom: 1,
      advancedCopy: false,
      closeItemOnBlur: true,
      itemKeepsFocus: true,
      lang: "vi",
      closeToTray: true,
      autoFollow: !empty && scene !== "nofollow",
      guideAutoShow: true,
      chatEnabled: true,
      tradeAutoOpen: true,
      tradeMessages: { wait: "Hi, one moment please, I'm in a map.", thanks: "Thanks for the trade, have a nice day!", sold: "Sorry, {item} is already sold.", ask: "Hi, I'm interested in your {item}. Is it still available?" }, tradeAutoLang: true, tradeSound: true, tradeVolume: 60,
      filterExtra: { on: true, minEx: 5, baseMinEx: 10, skillGemMin: 19, unique: true, currency: true, base: true, highTier: true, buildBases: false, keep: [{ base: "Sapphire Ring", ilvl: 75 }] },
      setupDone: scene !== "setup",
      marketLeague: null,
      windows: { main: null },
    },
  };

  // Đồ bịa để xem giao diện; chỉ số không phải số thật.
  const gi = (slot: string, rarity: GearItem["rarity"], name: string, base: string | null, mods: [GearItem["mods"][number]["kind"], string][], x: Partial<GearItem> = {}): GearItem => ({
    slot, node: null, rarity, name, base, itemLevel: 78, quality: 20, reqLevel: 60, sockets: 0, runes: [], props: [], corrupted: false,
    mods: mods.map(([kind, text]) => ({ kind, text })), ...x,
  });
  const goalGear: GearItem[] = [
    gi("Weapon 1", "Unique", "Tidebreaker", "Runeforged Pointed Maul", [["rune", "40% increased Physical Damage"], ["explicit", "Strikes deal Splash Damage"], ["explicit", "144% increased Physical Damage"], ["explicit", "+5 to Level of all Melee Skills"], ["explicit", "Trigger Anchor Drop Skill when you Heavy Stun Rare and Unique Enemies"]], { sockets: 2, runes: ["Greater Iron Rune", "Greater Iron Rune"], props: [["Physical Damage", "312–468"], ["Critical Hit Chance", "5.00%"], ["Attacks per Second", "1.21"]] }),
    gi("Weapon 1 Set 3", "Rare", "Beast Cudgel", "Fortified Hammer", [["explicit", "92% increased Physical Damage"]]), gi("Weapon 2", "Unique", "Chernobog's Pillar", "Ancestral Tower Shield", [["explicit", "+134 to maximum Life"], ["explicit", "+31% to Fire Resistance"]], { sockets: 1, runes: ["Greater Body Rune"] }),
    gi("Weapon 1 Swap", "Rare", "Foe Bane", "Blacksteel Tower Shield", [["explicit", "+110 to maximum Life"]]),
    gi("Helmet", "Rare", "Storm Veil", "Fierce Greathelm", [["explicit", "+132 to maximum Life"], ["explicit", "+38% to Fire Resistance"]], { sockets: 1, runes: ["Greater Body Rune"], props: [["Armour", "812"]] }),
    gi("Body Armour", "Rare", "Vortex Hide", "Abyssal Cuirass", [["rune", "+36% to Cold Resistance"], ["explicit", "+273 to Armour"], ["explicit", "+188 to maximum Life"], ["fractured", "+29% to Fire Resistance"], ["explicit", "+27% to Lightning Resistance"]], { sockets: 2, runes: ["Greater Glacial Rune", "Greater Glacial Rune"], props: [["Armour", "1376"]] }),
    gi("Gloves", "Rare", "Onyx Grasp", "Signet Cuffs", [["explicit", "Adds 9 to 16 Physical Damage to Attacks"]]), gi("Boots", "Rare", "Doom Slippers", "Ornate Greaves", [["explicit", "35% increased Movement Speed"], ["explicit", "+41% to Chaos Resistance"]]),
    gi("Belt", "Unique", "Headhunter", "Heavy Belt", [["implicit", "25% increased Stun Threshold"], ["explicit", "+48 to maximum Life"]]), gi("Amulet", "Unique", "Defiance of Destiny", "Jade Amulet", [["enchant", "Allocates Sample Notable"], ["explicit", "8% increased maximum Life"]]),
    gi("Ring 1", "Rare", "Brood Knot", "Gold Ring", [["implicit", "12% increased Rarity of Items found"], ["explicit", "+61 to maximum Life"]]), gi("Ring 2", "Unique", "Polcirkeln", "Sapphire Ring", [["implicit", "+28% to Cold Resistance"], ["explicit", "+92 to maximum Mana"]]),
    gi("Flask 1", "Magic", "Abundant Ultimate Life Flask of the Verdant", null, [["explicit", "Gains 0.20 Charges per Second"]]), gi("Flask 2", "Magic", "Abundant Ultimate Mana Flask of the Verdant", null, [["explicit", "Gains 0.20 Charges per Second"]]),
    gi("Charm 1", "Normal", "Stone Charm", null, []), gi("Charm 2", "Normal", "Silver Charm", null, []), gi("Charm 3", "Normal", "Thawing Charm", null, []),
    gi("Jewel 2491", "Rare", "Glyph Bliss", "Emerald", [["explicit", "9% increased Attack Speed with Maces"]], { node: 2491, quality: null }), gi("Jewel 61419", "Unique", "Megalomaniac", "Diamond", [["explicit", "Allocates Sample Notable"]], { node: 61419, quality: null }),
    gi("Jewel 19598", "Rare", "Viper Scar", "Ruby", [["explicit", "11% increased Melee Damage"], ["explicit", "8% increased Life Regeneration rate"]], { node: 19598, quality: null }),
  ];
  const mine: GearItem[] = [
    goalGear[0], goalGear[1], goalGear[2], gi("Weapon 1 Swap", "Rare", "Hate Blow", "Pointed Maul", [["explicit", "121% increased Physical Damage"], ["explicit", "+2 to Level of all Melee Skills"], ["crafted", "9% increased Attack Speed"]], { sockets: 2, runes: ["Desert Rune"], itemLevel: 71, quality: 12 }), gi("Helmet", "Magic", "Virile Fierce Greathelm", null, [["explicit", "+71 to maximum Life"]], { quality: null }),
    gi("Body Armour", "Rare", "Cataclysm Shell", "Ornate Plate", [["explicit", "+121 to maximum Life"], ["explicit", "+18% to Fire Resistance"], ["desecrated", "+12% of Armour also applies to Elemental Damage"]], { sockets: 2, runes: ["Greater Glacial Rune"], props: [["Armour", "940"]], corrupted: true }),
    ...goalGear.filter((g) => /^(Boots|Amulet|Ring 1|Flask|Charm|Jewel (2491|61419))/.test(g.slot)), gi("Gloves", "Rare", "Corpse Hold of the Long Forgotten", "Moulded Mitts", [["explicit", "+44 to maximum Life"]]), gi("Belt", "Rare", "Sol Strap", "Mail Belt", [["explicit", "+55 to maximum Life"]]),
    { ...goalGear.find((g) => g.slot === "Jewel 19598")!, slot: "Jewel 26725", node: 26725 },
  ];
  // `?char=old`: nạp bằng mã từ hai ngày trước, đã lên level.
  const old = new URLSearchParams(location.search).get("char") === "old";
  const character: CharacterView = {
    at: Math.floor(Date.now() / 1000) - (old ? 190_000 : 7200), loadedAt: Math.floor(Date.now() / 1000) - (old ? 190_000 : 7200), worn: null, level: old ? 2 : 91, class: "Warrior", ascendancy: "Titan", hasLink: !old, gear: mine,
    skills: [
      { label: null, enabled: true, main: true, gems: ["Earthquake", "Brutality"].map((name) => ({ name, gemId: null, level: 9, quality: 0, enabled: true })) },
      { label: null, enabled: true, gems: [{ name: "Infernal Cry", gemId: null, level: 7, quality: 0, enabled: true }] },
      // Tên dài như build thật, để thấy lỗi bẻ chữ
      ...[["Charged Slash", "Elemental Armament II", "Rapid Attacks II", "Lightning Attunement", "Ancestral Call II"], ["Earthshatter", "Aftershock II", "Concentrated Area"], ["Forge Hammer", "Prolonged Duration II", "Armour Demolisher II"], ["Flamewalker"], ["Herald of Ash", "Magnified Area I"]].map((l) => ({ label: null, enabled: true, gems: l.map((name) => ({ name, gemId: null, level: 16, quality: 20, enabled: true })) })),
    ],
    tree: { title: "Level 33", treeVersion: "0_4", classId: 1, ascendClassId: 1, ascendancyId: "Warrior1", nodes: [3762,24807,42275,59540,49547,33979,59636,2254,51184,36302,3281,61027,49220,3823,9642,64046,17973,48198,51335,46972,28950,36479,34168,25429,116,34233,3215,5501,50908,57110,57967,42077,53935,62984,6898,13233,2138,14934,7344,63064,44871,4739,34570,56216,30346,46213,57906,22419,18845,34006,29695,17386,55807,7753,9485,15408,43736,1755,6686,41965,18407,44745,13769,3242,55342,47307,29502,10364,35720,7258,20024,42857,60685,17248,52980,13855,22314,7576,42736,44223,47555,11861,18970,64370,30555,33866,50084,53697,50626,53396,32597,11938,22821,1826,53960,4203,14666,39964,54708,45522,59795,12777,22820,39886,17366,4748,36778,29361,3918,44343,59695,17706,51968,1143,3041,42076,10156], weaponSets: [[36302,9642,46972,116,57110,6898,63064,30346,34006,9485,41965,55342,7258,52980,44223,30555,53396,53960,45522,17366,44343,3041],[3281,64046,28950,34233,57967,13233,44871,46213,29695,15408,18407,47307,20024,13855,47555,33866,32597,4203,59795,4748,59695,42076],[61027,17973,36479,3215,42077,2138,4739,57906,17386,43736,44745,29502,42857,22314,11861,50084,11938,14666,12777,36778,17706,10156]] },
  };

  const build: BuildView = {
    gear: goalGear,
    name: "Hero Quake (sample)", class: "Warrior", ascendancy: "Titan", mainSkill: "Earthquake", league: "Standard",
    patch: "1.0",
    measured: {
      engine: "pob2", level: 92, dps: 257300, ehp: 18560, spiritFree: 0, life: 2893, energyShield: 39,
      redText: bad ? ["Cơ chế mẫu chưa mô phỏng"] : [],
      resists: { fire: 75, cold: bad ? 41 : 75, lightning: 75, chaos: 40 },
    },
    stages: [
      { id: "s1", levelFrom: 1, levelTo: 40, zoneHint: "Act 1–2", mainSkill: "Rolling Slam",
        gems: [["Rolling Slam", "Brutality"], ["Infernal Cry"]], gear: ["Mace 2 tay"], tips: ["Lấy Life trước"], simulated: false },
      { id: "s2", levelFrom: 41, levelTo: 65, zoneHint: "Act 3–Interlude", mainSkill: "Earthquake",
        gems: [["Earthquake", "Brutality", "Heft", "Aftershock I"], ["Infernal Cry", "Premeditation"], ["Shield Charge"]], gear: ["Two Hand Mace có % Physical Damage", "Đủ 75% ba kháng nguyên tố trước Interlude"], tips: ["Đổi sang Earthquake khi có gem level 9", "Cộng Spirit ở Act 3 và 4"], simulated: true },
    ],
    regexLines: [{ label: "Boots", pattern: "rune of|move" }],
    vendorRegex: "move|life",
    pobCode: null,
    // ?scene=swap: vừa đổi build, cây đích lệch cây nhân vật nhiều nhánh.
    trees: scene === "swap" ? [{ title: "Level 95", treeVersion: "0_4", classId: 1, ascendClassId: 1, ascendancyId: "Warrior1", nodes: [3762,24807,42275,59540,59636,2254,51184,36302,3281,61027,49220,9642,64046,17973,48198,46972,28950,36479,116,34233,3215,57110,57967,42077,6898,13233,2138,63064,44871,4739,56216,30346,46213,57906,22419,18845,34006,29695,17386,55807,9485,15408,43736,1755,6686,41965,18407,44745,13769,3242,55342,47307,29502,10364,35720,7258,20024,42857,60685,17248,52980,13855,22314,7576,42736,44223,47555,11861,18970,64370,30555,33866,50084,53697,50626,53396,32597,11938,53960,4203,14666,39964,54708,45522,59795,12777,17366,4748,36778,29361,3918,44343,59695,17706,3041,42076,10156,30704,22045,13505,63209,36602,18465,48305,8406,5692,35708,2863,35426,6015,38323,5710,51248,39594,53294,6529,32416,27726,7721], weaponSets: [[116,57110,6898,63064,30346,34006,9485,41965,55342,7258,52980,44223,30555,53396,53960,45522,17366,44343,3041,5710,51248,39594,53294,6529,32416,27726,7721],[3281,64046,28950,34233,57967,13233,44871,46213,29695,15408,18407,47307,20024,13855,47555,33866,32597,4203,59795,4748,59695,42076,36302,9642,46972,5692,35708,2863,35426,6015,38323],[61027,17973,36479,3215,42077,2138,4739,57906,17386,43736,44745,29502,42857,22314,11861,50084,11938,14666,12777,36778,17706,10156]] }] : [{ title: "Level 34", treeVersion: "0_4", classId: 1, ascendClassId: 1, ascendancyId: "Warrior1", nodes: scene === "nomiles" ? [44871, 4739, 30346, 56216, 18845, 22419, 29695, 34006, 9485, 1755, 55807, 18407, 43736, 15408, 60685, 41965, 6686, 47555, 2254, 42736, 1826, 51184, 39886, 53697, 14666, 4748, 13769, 47307, 4203, 39037] : [3762, 24807, 59540, 49547, 33979, 59636, 51184, 36302, 3281, 336, 338, 372, 479] }],
    skills: [
      { label: "Chính", enabled: true, gems: ["Earthquake", "Brutality", "Heft"].map((name) => ({ name, gemId: null, level: 9, quality: 0, enabled: true })) },
      ...[["Charged Slash", "Fist of War III", "Elemental Focus", "Cannibalism I"], ["Flamewalker", "Second Wind III"], ["Vaal Standard"], ["Armour Breaker", "Prolonged Duration II"], ["Shield Charge", "Uruk's Smelting"]].map((l) => ({ label: null, enabled: true, gems: l.map((name) => ({ name, gemId: null, level: 16, quality: 20, enabled: true })) })),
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
        { kind: "level", at: ago(8), label: "Hero lên lv 4", code: null, level: 4 },
        { kind: "death", at: ago(12), label: "Hero", code: null, level: null },
        { kind: "zone", at: ago(30), label: "Trial of the Sekhemas", code: "Sanctum_1_Foyer_1", level: 71 },
        ...["Hive", "Sandspit", "Rathmire Castle", "Augury", "Mineshaft", "Creek"].flatMap((z, i) => [
          { kind: "town" as const, at: ago(33 + i * 12), label: "Canal Hideout", code: "HideoutCanal", level: 60 },
          { kind: "map" as const, at: ago(43 + i * 12), label: z, code: `Map${z}`, level: 71 },
        ]),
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
      return { name, code: map ? `Map${name}` : "Sanctum_1_Foyer_1", level, map, at: logTime(20 + i * 190), seconds: i === 5 ? 12 : map ? 240 + ((i * 97) % 420) : 2100 + i * 9, deaths: i % 9 === 2 ? 2 : i % 7 === 3 ? 1 : 0 };
    }),
    deaths: [["Hive", 60], ["Sandspit", 700], ["Hive", 900], ["Rathmire Castle", 2000], ["Rathmire Castle", 2010], ["Rathmire Castle", 2020], ["Utzaal", 7000]]
      .map(([zone, min]) => ({ zone: String(zone), at: logTime(Number(min)), level: 70, campaign: zone === "Utzaal" })),
  };

  const sheet: StatSheet = {
    level: 91, className: "Warrior", ascendClassName: "Titan", pointsUsed: 112, pointsTotal: 114, ascUsed: 8, ascTotal: 8,
    dps: 234110, dpsKey: "TotalDPS", totalDps: 234110, dotDps: 0, averageDamage: 193400, speed: 1.21, critChance: 34, critMultiplier: 2.6,
    hitChance: 100, manaCost: 24, ehp: 18498, life: 2542, lifeUnreserved: 2542, mana: 764, manaUnreserved: 644, energyShield: 38,
    armour: 12480, evasion: 340, evadeChance: 12, deflectChance: 0, blockChance: 46, spirit: 130, spiritUnreserved: -30,
    maxHit: { phys: 9100, fire: 11400, cold: 14600, lightning: 11700, chaos: 6100 },
    resists: { fire: 67, cold: 75, lightning: 68, chaos: 58 }, overcap: { fire: 0, cold: 12, lightning: 0, chaos: 0 },
    lifeRegen: 48.2, manaRegen: 18, warnings: ["Tidebreaker: Trigger Anchor Drop Skill when you Heavy Stun Rare and Unique Enemies", "Weapon Mastery: Consideration", "Abundance: Leech is not modelled"], pob2Version: "mock", gamePatch: "1.0", measuredAt: ago(5), xmlPath: null, xmlMtime: null,
  };

  type Kind = "implicit" | "rune" | "enchant" | "prefix" | "suffix" | "unique" | "desecrated" | "fractured";
  const line = (kind: Kind, tier: number | null, text: string | string[], rollPct: number | null = null, side: "prefix" | "suffix" | null = kind === "prefix" || kind === "suffix" ? kind : null) =>
    ({ kind, side, name: null, tier, tags: [], text: [text].flat(), ranges: [], rollPct });
  const blank = { reqLevel: null, implicits: [], runes: [], enchants: [], explicits: [], crafted: [], corrupted: false, unidentified: false, advanced: true };
  // Dữ liệu dài như món thật: mod hai dòng, mod lai, tên dài.
  const rare: ParsedItem = {
    ...blank, itemClass: "Boots", rarity: "Rare", name: "Doom Slippers", baseType: "Vaal Greaves", itemLevel: 82, reqLevel: 80, quality: 5, properties: [["Quality", "+5%"], ["Armour", "132"], ["Energy Shield", "37"]],
    mods: [
      line("rune", null, "+14% to Lightning Resistance"), line("prefix", 1, "35% increased Movement Speed", 100), line("prefix", 3, ["41% increased Armour and Energy Shield", "+62 to maximum Life"], 85),
      line("suffix", 2, "+38% to Fire Resistance", 40), line("suffix", 4, "+31% to Cold Resistance", 12), line("desecrated", 3, "+22 to Strength", 60, "suffix"),
    ],
  };
  const gearItem: ParsedItem = {
    ...blank, itemClass: "Two Hand Maces", rarity: "Rare", name: "Foe Crusher", baseType: "Runeforged Pointed Maul", itemLevel: 80, reqLevel: 78, quality: 12, properties: [["Quality", "+12%"], ["Physical Damage", "259-376"], ["Fire Damage", "18-52"], ["Critical Hit Chance", "5.00%"], ["Attacks per Second", "1.21"]],
    mods: [
      line("rune", null, "40% increased Physical Damage"), line("implicit", null, "Strikes deal Splash Damage"), line("prefix", 1, "168% increased Physical Damage", 71), line("prefix", 2, "Adds 38 to 61 Physical Damage", 55), line("prefix", 5, "Adds 18 to 52 Fire Damage", 20),
      line("suffix", 2, "+4 to Level of all Melee Skills", 100), line("suffix", 3, "18% increased Attack Speed", 60), line("suffix", 4, "25% reduced Attribute Requirements", 0),
    ],
  };
  const unique: ParsedItem = {
    ...blank, itemClass: "Two Hand Maces", rarity: "Unique", name: "Tidebreaker", baseType: "Runeforged Pointed Maul", itemLevel: 79, reqLevel: 74, corrupted: true, properties: [["Physical Damage", "312-468"], ["Attacks per Second", "1.21"]],
    mods: [
      line("implicit", null, "Strikes deal Splash Damage"), line("unique", null, "280% increased Physical Damage", 40), line("unique", null, "+5 to Level of all Slam Skills", null), line("unique", null, "20% increased Area of Effect for Attacks", null),
      line("unique", null, "Slam Skills you use yourself have 30% chance to cause an additional Aftershock that is not listed by the market", 33),
    ],
  };
  const magicRing: ParsedItem = {
    ...blank, itemClass: "Rings", rarity: "Magic", name: null, baseType: "Virile Sapphire Ring", itemLevel: 81, properties: [],
    mods: [line("implicit", null, "+29% to Cold Resistance"), line("prefix", 2, "+118 to maximum Life", 74)],
  };
  const currency: ParsedItem = {
    ...rare, quality: null, itemClass: "Stackable Currency", rarity: "Currency", name: "Exalted Orb", baseType: null, itemLevel: null, reqLevel: null,
    stackSize: [12, 20], mods: [], explicits: [], properties: [],
  };

  const inventory: Inventory = empty
    ? { currency: [], items: [] }
    : {
        league: "Standard", updatedAt: ago(50),
        currency: [["Exalted Orb", 1234], ["Divine Orb", 26], ["Regal Orb", 11], ["Greater Orb of Transmutation", 20], ["Greater Exalted Orb", 7], ["Perfect Orb of Augmentation", 3], ["Orb of Annulment", 4], ["Omen of Sinistral Exaltation", 2], ["Preserved Collarbone", 5], ["Greater Regal Orb", 8], ["Chaos Orb", 61], ["Vaal Orb", 12]].map(([name, count]) => ({ name: name as string, count: count as number, source: "mock", readAt: ago(50) })),
        items: [
          { text: "Item Class: Rings\nRarity: Rare\nCorruption Whorl\nPrismatic Ring\n--------\nItem Level: 81", note: "", source: "clipboard", readAt: ago(300) },
          { text: "Item Class: Two Hand Maces\nRarity: Normal\nRuneforged Pointed Maul\n--------\nItem Level: 82", note: "để craft vũ khí mới", source: "clipboard", readAt: ago(1500) },
        ],
      };

  const diagnostics: Diagnostics = {
    appVersion: "0.1.0", gameRunning: !bad, gameForeground: false,
    clientLog: { path: state.config.clientLogPath ?? null, exists: !!state.config.clientLogPath, sizeBytes: 204800, modified: ago(2), lastLineAt: ago(2) },
    pob2: { found: !bad, path: bad ? null : "pob2.exe", detail: null },
    hotkeys: { registered: actions.filter((a) => a.key).map((a) => a.key), errors: state.hotkeyErrors },
    autoFollow: state.config.autoFollow, watcherRunning: state.config.autoFollow, configFile: "config.json", logFile: "overlay.log",
  };

  const waystone: ParsedItem = {
    ...rare, itemClass: "Waystones", name: "Dim Passage", baseType: "Waystone (Tier 10)", quality: null, properties: [],
    explicits: ["Monsters deal 24% of Damage as Extra Cold", "Players have 40% less Recovery Rate of Life and Energy Shield", "-12% maximum Player Resistances"],
    mods: ["Monsters deal 24% of Damage as Extra Cold", "Players have 40% less Recovery Rate of Life and Energy Shield", "-12% maximum Player Resistances", "34% increased Rarity of Items found in this Area", "Monsters have 22% increased Critical Hit Chance"]
      .map((t) => ({ kind: "explicit" as const, name: null, tier: null, tags: [], text: [t], ranges: [], rollPct: null })),
  };

  return { gear: null as GearStatus | null, character, state, build, snapshot, journal, sheet, rare, gearItem, unique, magicRing, currency, waystone, inventory, diagnostics, actions, panels, empty, bad };
}
