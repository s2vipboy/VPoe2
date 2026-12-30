// Chỉ mục ô tìm nhanh (spec 28 §7). Phần dựng mục là hàm thuần; `loadSearch` nạp dữ liệu một lần khi mở.
import { isEn } from "../i18n.ts";
import type { CampaignData } from "../campaign";
import type { AtlasPlan, Boss, Farm, Maps, ProgressGroup, TrialRatings, Trials } from "../data/endgame/types";
import type { TreeJson } from "../tree/treeData";
import type { IconName } from "../components/icons/Icon.vue";
import { fold, search as run, type Entry } from "./match.ts";

/** Nơi nút "Mở" dẫn tới. */
export type Target = { panel: "endgame" | "atlas" | "quest" | "skills" | "trade" | "shop"; view?: string } | { page: string };
export interface Hit {
  id: string;
  /** nhãn loại, vd "Boss", "Currency" */
  kind: string;
  icon: IconName;
  title: string;
  /** một dòng trả lời ngay trong danh sách */
  line: string;
  /** đoạn chi tiết: nhãn (có thể rỗng) + các dòng */
  more: { h: string; lines: string[] }[];
  target?: Target;
  targetLabel?: string;
  /** tên currency để lấy giá từ cache */
  price?: string;
  /** tên bài trên PoE2 Wiki */
  wiki?: string;
}

export interface WikiItem { k: string; n: string; t: string; d?: string; x?: string[]; off?: 1 }
export interface Fact { id: string; q: string; a: string; tags: string[]; conf: string; src: string }
export interface TrialData {
  sekhemas: { boons: TrialMod[]; afflictions: TrialMod[] };
  chaos: { modifiers: TrialMod[] };
}
interface TrialMod { name: string; group?: string; tier?: string | number; stats: string[] }

export interface SearchData {
  facts: Fact[];
  wiki: WikiItem[];
  wikiVi: Record<string, { v: string; w?: string }>;
  /** Bản dịch các mục cơ chế của PoE2 Wiki. */
  mechanicsVi: Record<string, string>;
  bosses: Boss[];
  farms: Farm[];
  progress: ProgressGroup[];
  maps: Maps;
  trials: Trials;
  ratings: TrialRatings;
  plans: AtlasPlan[];
  trialMods: TrialData | null;
  campaign: CampaignData;
  gems: Record<string, { tags?: string; support?: boolean }>;
  tree: TreeJson | null;
  atlas: TreeJson | null;
}

const RATE: Record<string, string> = { take: "Nên lấy", good: "Tốt", ok: "Được", build: "Tuỳ build", bad: "Xấu", avoid: "Tránh" };
const WIKI: Record<string, { kind: string; icon: IconName; prio: number }> = {
  currency: { kind: "Currency", icon: "coins", prio: 2 },
  omen: { kind: "Omen", icon: "coins", prio: 3 },
  essence: { kind: "Essence", icon: "coins", prio: 3 },
  rune: { kind: "Rune", icon: "gem", prio: 5 },
  unique: { kind: "Unique", icon: "sword", prio: 5 },
  keyword: { kind: "Thuật ngữ", icon: "info", prio: 4 },
  mechanic: { kind: "Cơ chế", icon: "info", prio: 3 },
};
/** Lệnh của app: gõ "mở kho", "phím tắt"… */
const APP: [string, string, Target][] = [
  ["Xem nhân vật của tôi", "đồ đang mặc chỉ số gem skill character", { page: "now:here" }],
  ["Mở Kho", "stash kho đồ currency", { page: "gear:stash" }],
  ["Mở Craft", "craft chế đồ", { page: "gear:craft" }],
  ["Tra giá currency", "giá currency rune essence omen gem poe.ninja exalted divine", { page: "gear:currency" }],
  ["Tìm rune, unique theo hiệu ứng", "hiệu ứng effect rune soul core idol unique kháng", { page: "gear:effects" }],
  ["Lọc nhanh trong kho, vendor", "regex tìm kho vendor waystone", { page: "gear:regex" }],
  ["Mở Item Filter", "filter neversink lọc đồ base", { page: "gear:filter" }],
  ["Mở Theo dõi giá", "watch giá", { panel: "shop", view: "saved" }],
  ["Mở Lịch sử mua bán", "trade lịch sử", { page: "gear:trades" }],
  ["Mở Cây passive", "passive tree node", { page: "build:tree" }],
  ["Mở Nâng cấp", "upgrade đồ yếu", { page: "build:upgrade" }],
  ["Chọn build", "build đổi build", { page: "build:library" }],
  ["Đổi phím tắt", "hotkey keybind phím", { page: "settings:keys" }],
  ["Cài đặt game", "client.txt log league", { page: "settings:game" }],
  ["Sửa sự cố", "lỗi chẩn đoán pob2 log", { page: "settings:data" }],
];

/** Nhãn nằm trong dữ liệu, luôn là tiếng Việt: thay bằng chữ của ngôn ngữ đang dùng. */
const FOUND = /^N\u01a1i r\u01a1i: /;
const stripRank = (n: string) => n.replace(/^(Lesser|Greater|Perfect) (?=Essence )/, "");
const lines = (s: string | undefined) => (s ?? "").split("\n").map((x) => x.trim()).filter(Boolean);
const one = (s: string) => s.replace(/\s*\n+\s*/g, " · ");

export function buildEntries(d: SearchData): Entry<Hit>[] {
  const out: Entry<Hit>[] = [];
  const add = (prio: number, hit: Hit, extra = "") => {
    const body = [hit.kind, hit.line, extra, ...hit.more.flatMap((m) => m.lines)].join(" ");
    out.push({ name: fold(hit.title), body: fold(body), prio, item: hit });
  };
  const sec = (h: string, ls: (string | null | undefined)[]) => {
    const l = ls.filter((x): x is string => !!x);
    return l.length ? [{ h, lines: l }] : [];
  };

  for (const f of d.facts) {
    add(0, { id: `fact:${f.id}`, kind: "Cơ chế", icon: "info", title: f.q, line: f.a, more: [{ h: "", lines: [f.a] }] }, f.tags.join(" "));
  }

  for (const b of d.bosses) {
    add(1, {
      id: `boss:${b.id}`, kind: "Boss", icon: "skull", title: b.name, line: b.access[0] ?? b.area,
      more: [
        ...sec("Ở đâu", [b.area, b.level != null ? `Level ${b.level}` : null, b.attempts ? `Số lần thử: ${b.attempts}` : null]),
        ...sec("Vào thế nào", b.access), ...sec("Chuẩn bị", b.ready),
        ...sec("Đòn nguy hiểm", b.moves.map((m) => `${m.name}: ${m.do}${m.patch && m.patch !== "1.0" ? ` (theo bản ${m.patch})` : ""}`)),
        ...sec("Rơi", b.drops),
      ],
      target: { panel: "endgame", view: `boss:${b.id}` }, targetLabel: "Mở bảng Boss",
    });
  }
  for (const f of d.farms) {
    add(3, {
      id: `farm:${f.id}`, kind: "Cách farm", icon: "map", title: f.name, line: f.forWho,
      more: [...sec("Cách chạy", f.how), ...sec("Tablet", f.tablets), ...sec("Waystone", f.waystone), ...sec("Node atlas", f.nodes), ...sec("Rủi ro", f.risks)],
      target: { panel: "endgame", view: `farm:${f.id}` }, targetLabel: "Mở bảng Farm",
    });
  }
  for (const g of d.progress) {
    add(4, {
      id: `progress:${g.id}`, kind: "Tiến trình", icon: "quest", title: g.title, line: g.when, more: sec("Các bước", g.steps.map((s) => s.text)),
      target: { panel: "endgame", view: `progress:${g.id}` }, targetLabel: "Mở Tiến trình",
    });
  }
  for (const [list, note] of [
    [d.maps.oneTry, "Chỉ một lần"], [d.maps.noLeagueDrops, "Không rơi đồ league"], [d.maps.good, "Nên chạy"], [d.maps.weak, "Nên né"],
  ] as const) {
    for (const m of list) {
      add(4, { id: `map:${note}:${m.name}`, kind: "Map", icon: "map", title: m.name, line: `${note}: ${m.why}`, more: [{ h: note, lines: [m.why] }], target: { panel: "endgame", view: "farm:map" }, targetLabel: "Mở danh sách map" });
    }
  }
  for (const [trial, list] of [["Sekhemas", d.trials.sekhemas.bosses], ["Chaos", [...d.trials.chaos.bosses, d.trials.chaos.trialmaster]]] as const) {
    for (const b of list) {
      add(2, { id: `trialboss:${b.name}`, kind: `Boss ${trial}`, icon: "skull", title: b.name, line: b.moves[0] ? `${b.moves[0].name}: ${b.moves[0].do}` : `Trial ${trial}`, more: sec("Đòn nguy hiểm", b.moves.map((m) => `${m.name}: ${m.do}`)), target: { panel: "endgame", view: `trial:${trial.toLowerCase()}` }, targetLabel: "Mở bảng Trial" });
    }
  }
  const t = d.trialMods;
  for (const [kind, list, rates] of [
    ["Boon", t?.sekhemas.boons ?? [], d.ratings.boons], ["Affliction", t?.sekhemas.afflictions ?? [], d.ratings.afflictions], ["Modifier Chaos", t?.chaos.modifiers ?? [], d.ratings.chaos],
  ] as const) {
    const done = new Set<string>();
    for (const m of list) {
      if (done.has(m.name)) continue; // modifier Chaos có nhiều bậc cùng tên
      done.add(m.name);
      const r = rates[m.name];
      add(3, {
        id: `${kind}:${m.name}`, kind, icon: "bolt", title: m.name, line: r ? `${RATE[r.r]}: ${r.why}` : `Chưa chấm: ${one(m.stats.join("\n"))}`,
        more: [...sec("Hiệu ứng", m.stats), ...(r ? sec("Đánh giá", [`${RATE[r.r]}: ${r.why}`, r.build]) : [])],
        target: { panel: "endgame", view: kind === "Modifier Chaos" ? "trial:chaos" : "trial:sekhemas" }, targetLabel: "Mở bảng Trial",
      });
    }
  }
  for (const p of d.plans) {
    add(4, { id: `plan:${p.id}`, kind: "Atlas", icon: "atlas", title: `Atlas: ${p.name}`, line: p.goal, more: sec("Thứ tự", p.steps.map((s) => `${s.nodes.join(", ")}: ${s.why}`)), target: { panel: "atlas", view: p.id }, targetLabel: "Mở bảng Atlas" });
  }

  for (const a of d.campaign.acts) {
    for (const z of a.areas) {
      const what = [z.boss ? `Boss: ${z.boss}` : null, ...z.rewards.map((r) => r.label)].filter(Boolean).join(" · ");
      add(5, {
        id: `zone:${z.id ?? z.name}`, kind: `Act ${a.act}`, icon: "quest", title: z.name, line: what || `Vùng lv ${z.level ?? "?"}`,
        more: [...sec("Làm gì", z.steps), ...sec("Thưởng", z.rewards.map((r) => r.label)), ...sec("", [z.level != null ? `Level vùng ${z.level}` : null, z.waypoint ? "Có Waypoint" : null])],
        target: { page: "guide:campaign" }, targetLabel: "Mở Campaign",
      });
    }
  }

  for (const w of d.wiki) {
    const k = WIKI[w.k];
    if (!k) continue;
    const known = d.mechanicsVi[w.n];
    const v = w.k === "mechanic" ? (known ? { v: known, w: undefined } : undefined) : (d.wikiVi[w.n] ?? d.wikiVi[stripRank(w.n)]);
    const desc = lines(w.d);
    add(k.prio + (w.off ? 3 : 0), {
      id: `${w.k}:${w.n}`, kind: k.kind, icon: k.icon, title: w.n,
      line: (w.off ? "Không còn rơi. " : "") + (v?.v ?? one(desc.join("\n") || w.x?.[0] || w.t)),
      more: [...sec("", [v?.v, v?.w ? `Dùng khi: ${v.w.replace(/^Khi /, "")}` : null]), ...sec("Mô tả gốc", desc), ...sec(w.k === "unique" ? w.t : "", (w.x ?? []).map((x) => x.replace(FOUND, "Nơi rơi: ")))],
      price: ["keyword", "unique", "mechanic"].includes(w.k) ? undefined : w.n,
      wiki: w.k === "keyword" ? undefined : w.n,
    }, w.k === "unique" ? w.t : "");
  }
  for (const [name, g] of Object.entries(d.gems)) {
    add(5, { id: `gem:${name}`, kind: g.support ? "Support gem" : "Skill gem", icon: "gem", title: name, line: g.tags ?? "", more: sec("Tag", [g.tags]) });
  }

  const seen = new Set<string>();
  for (const [tree, kind, target, label] of [
    [d.tree, "Passive", { page: "build:tree" }, "Mở Cây passive"], [d.atlas, "Node atlas", { panel: "atlas" }, "Mở bảng Atlas"],
  ] as const) {
    for (const n of Object.values(tree?.nodes ?? {})) {
      if (n.k !== "notable" && n.k !== "keystone") continue;
      const stats = (n.s ?? []).flatMap(lines);
      const key = `${kind}:${n.n}:${stats.join("|")}`;
      if (seen.has(key)) continue;
      seen.add(key);
      add(n.k === "keystone" ? 4 : 6, { id: key, kind: n.k === "keystone" ? "Keystone" : kind, icon: kind === "Passive" ? "tree" : "atlas", title: n.n, line: stats.join(" · "), more: sec("", stats), target, targetLabel: label });
    }
  }
  for (const [title, words, target] of APP) {
    add(1, { id: `app:${title}`, kind: "Trong app", icon: "bar", title, line: "page" in target ? "Mở trong cửa sổ chính" : "Mở trong bảng", more: [], target, targetLabel: "Mở" }, words);
  }
  return out;
}

export function find(entries: Entry<Hit>[], q: string, limit = 12): Hit[] {
  return run(entries, q, limit);
}

const opt = <T>(url: string) => fetch(url).then((r) => (r.ok ? (r.json() as Promise<T>) : null)).catch(() => null);
/** Mô tả món (poe2brain) và phần bổ sung từ PoE2 Wiki; thiếu file nào thì bỏ file đó. */
export async function loadWiki(): Promise<WikiItem[]> {
  const parts = await Promise.all(["/wiki/wiki.json", "/wiki/poe2wiki.json"].map((u) => opt<{ items: WikiItem[] }>(u)));
  return parts.flatMap((p) => p?.items ?? []);
}

let ready: Promise<Entry<Hit>[]> | null = null;
/** Nạp dữ liệu và dựng chỉ mục một lần; file dữ liệu tạo riêng mà thiếu thì bỏ qua phần đó. */
export function loadSearch(): Promise<Entry<Hit>[]> {
  ready ??= (async () => {
    const [facts, wikiVi, bosses, farms, progress, maps, trials, ratings, plans, campaign, gems, wiki, trialMods, tree, atlas, mechanicsVi] = await Promise.all([
      import("../data/facts-vi.json"), import("../data/wiki-vi.json"), import("../data/endgame/bosses.json"), import("../data/endgame/farms.json"),
      import("../data/endgame/progress.json"), import("../data/endgame/maps.json"), import("../data/endgame/trials.json"), import("../data/endgame/trial-ratings.json"),
      import("../data/endgame/atlas-plans.json"), import("../data/campaign.json"), import("../data/gems.json"),
      loadWiki(), opt<TrialData>("/atlas/trials.json"), opt<TreeJson>("/tree/tree.json"), import("../tree/treeData").then((m) => m.loadAtlasTreeJson()).catch(() => null),
      import("../data/mechanics-vi.json"),
    ]);
    const js = <T>(m: { default: unknown }) => m.default as T;
    return buildEntries({
      facts: js(facts), wikiVi: isEn() ? {} : js<{ items: SearchData["wikiVi"] }>(wikiVi).items, bosses: js(bosses), farms: js(farms), progress: js(progress), maps: js(maps),
      trials: js(trials), ratings: js(ratings), plans: js(plans), campaign: js(campaign), gems: js<{ gems: SearchData["gems"] }>(gems).gems,
      wiki, mechanicsVi: isEn() ? {} : js<{ items: SearchData["mechanicsVi"] }>(mechanicsVi).items, trialMods, tree, atlas,
    });
  })();
  ready.catch(() => { ready = null; });
  return ready;
}
