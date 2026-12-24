// Gộp thưởng quest 1.0 của PoB2 (Data/QuestRewards.lua, MIT) vào src/data/campaign.json
// và điền id vùng còn thiếu từ Data/WorldAreas.lua.
// Chạy: npm run gen:quest-rewards   (đổi nguồn: POB2_DIR=<thư mục pob2>)
import { readFileSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const POB = process.env.POB2_DIR ?? join(here, "../../../../ref/pob2");
const CAMPAIGN = join(here, "..", "src", "data", "campaign.json");
const SOURCE = "PathOfBuilding-PoE2 Data/QuestRewards.lua (MIT) — thưởng quest 1.0";

// --- parse Lua ---
const unesc = (s) => s.replace(/\\n\\t/g, "\n").replace(/\\n/g, "\n").replace(/\\t/g, "\t").replace(/\\"/g, '"');
function parseRewards(lua) {
  const out = [];
  for (const m of lua.matchAll(/\n\t\{\n([\s\S]*?)\n\t\}/g)) {
    const b = m[1];
    const str = (k) => { const r = b.match(new RegExp(`\\["${k}"\\] = "((?:[^"\\\\]|\\\\.)*)"`)); return r ? unesc(r[1]) : null; };
    const num = (k) => { const r = b.match(new RegExp(`\\["${k}"\\] = (\\d+)`)); return r ? +r[1] : null; };
    const ob = b.match(/\["Options"\] = \{([\s\S]*?)\n\t\t\}/);
    const options = ob ? [...ob[1].matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((x) => unesc(x[1])) : null;
    out.push({ act: num("Act"), area: str("Area"), info: str("Info"), stat: str("Stat"), options, level: num("AreaLevel") });
  }
  return out;
}
function parseWorldAreas(lua) {
  const out = [];
  for (const m of lua.matchAll(/worldAreas\["([^"]+)"\] = \{([\s\S]*?)\n\}/g)) {
    const base = m[2].match(/baseName = "([^"]*)"/)?.[1];
    const act = m[2].match(/\n\tact = (\d+)/)?.[1];
    if (base && act) out.push({ id: m[1], base, act: +act });
  }
  return out;
}

// --- dịch nhãn ---
const ELE = { Cold: "lạnh", Fire: "lửa", Lightning: "sét", Chaos: "hỗn nguyên" };
const OPT = {
  "30% increased Charm Charges Gained": "+30% Charm Charges nhận được",
  "30% increased Charm Effect Duration": "+30% thời gian hiệu lực Charm",
  "+1 Charm Slot": "+1 ô Charm",
  "25% increased Stun Threshold": "+25% Stun Threshold",
  "30% increased Elemental Ailment Threshold": "+30% Elemental Ailment Threshold",
  "25% increased Mana Regeneration Rate": "+25% hồi Mana",
  "30% increased Global Armour, Evasion and Energy Shield": "+30% Armour/Evasion/ES",
  "+15% of Armour also applies to Elemental Damage": "+15% Armour áp dụng cho sát thương nguyên tố",
  "Gain Deflection Rating equal to 12% of Evasion Rating": "Deflection = 12% Evasion",
  "12% faster start of Energy Shield Recharge": "ES bắt đầu hồi nhanh hơn 12%",
  "+5 to Dexterity": "+5 Dex", "+5 to Intelligence": "+5 Int", "+5 to Strength": "+5 Str",
  "+5% to Lightning Resistance": "+5% kháng sét", "+5% to Cold Resistance": "+5% kháng lạnh", "+5% to Fire Resistance": "+5% kháng lửa",
  "30% increased Life Recovery from Flasks": "+30% hồi Life từ bình",
  "30% increased Mana Recovery from Flasks": "+30% hồi Mana từ bình",
  "+5% to all Elemental Resistances": "+5% mọi kháng nguyên tố",
  "3% increased Movement Speed": "+3% tốc chạy",
  "15% increased Global Armour, Evasion and Energy Shield": "+15% Armour/Evasion/ES",
  "20% increased Presence Area Of Effect": "+20% vùng Presence",
  "12% increased Cooldown Recovery Rate": "+12% hồi cooldown",
  "+5 to all Attributes": "+5 mọi thuộc tính",
};
const tr1 = (l) => OPT[l] ?? l;
const trOption = (o) => {
  const lines = o.split("\n").map((s) => s.trim()).filter(Boolean);
  if (lines.length > 3) return "đánh đổi: +5% EXP, giảm kháng/tốc chạy/Armour…"; // Seven Pillars tuỳ chọn cuối
  return lines.map(tr1).join(" + ");
};
function statLabel(s) {
  let m;
  if ((m = s.match(/^\+(\d+)% to (Cold|Fire|Lightning|Chaos) Resistance$/))) return { kind: "resist", label: `+${m[1]}% kháng ${ELE[m[2]]}` };
  if ((m = s.match(/^\+(\d+) to Spirit$/))) return { kind: "spirit", label: `+${m[1]} Spirit` };
  if ((m = s.match(/^\+(\d+) Weapon Set Passive Skill Points?$/i)) || (m = s.match(/^\+(\d+) Passive Skill Points?$/i)))
    return { kind: "passive", label: `+${m[1]} điểm passive` };
  if ((m = s.match(/^\+(\d+) to maximum Life$/))) return { kind: "other", label: `+${m[1]} Life tối đa` };
  if ((m = s.match(/^(\d+)% increased [Mm]aximum Life$/))) return { kind: "other", label: `+${m[1]}% Life tối đa` };
  if ((m = s.match(/^(\d+)% increased [Mm]aximum Mana$/))) return { kind: "other", label: `+${m[1]}% Mana tối đa` };
  return { kind: "other", label: s.replace(/\n\t?/g, ", ") };
}
/** Hiển thị tiếng Anh nguyên gốc (`label`), bản Việt để ở `vi` cho tooltip. */
const fix = (r) => {
  const vi = r.kind === "passive" && /Weapon Set/i.test(r.en) ? r.label + " (weapon set)" : r.label;
  return { ...r, label: r.opts ? "Choose 1: " + r.en : r.en, vi };
};

// --- khớp ---
const norm = (s) =>
  s.toLowerCase().replace(/\./g, "").replace(/harbour/g, "harbor").replace(/saviour/g, "savior").replace(/\b(the|of)\b/g, " ").replace(/[^a-z0-9 ]/g, "").replace(/\s+/g, " ").trim();
const nums = (s) => (s.match(/\d+/g) ?? []).join(",");
const ele = (s) => s.match(/lạnh|lửa|sét|hỗn nguyên|cold|fire|lightning|chaos/i)?.[0].toLowerCase() ?? "";
const life = (s) => (/máu|life/i.test(s) ? "life" : /mana/i.test(s) ? "mana" : /charm/i.test(s) ? "charm" : "");
function sameReward(ex, nw) {
  if (ex.src === "pob2" && ex.en === nw.en) return true;
  if (ex.kind !== nw.kind) return false;
  if (nw.kind === "resist") return ele(ex.label) === ele(nw.label) && nums(ex.label) === nums(nw.label);
  if (nw.kind === "spirit" || nw.kind === "passive") return nums(ex.label) === nums(nw.label);
  if (nw.opts) return ex.label.toLowerCase().includes(nw.info.toLowerCase()) || (life(ex.label) === "charm" && /charm/i.test(nw.en));
  return life(ex.label) !== "" && life(ex.label) === life(nw.label);
}

const campText = readFileSync(CAMPAIGN, "utf8");
const camp = JSON.parse(campText);
const indent = campText.match(/\n( +)"/)?.[1].length ?? 2;
const endsNl = campText.endsWith("\n");

const rewards = parseRewards(readFileSync(join(POB, "src/Data/QuestRewards.lua"), "utf8").replace(/\r/g, ""));
const wa = parseWorldAreas(readFileSync(join(POB, "src/Data/WorldAreas.lua"), "utf8").replace(/\r/g, ""));

// điền id còn thiếu
const addedIds = [];
camp.acts.forEach((act) => {
  for (const area of act.areas) {
    if (area.id) continue;
    const c = wa.filter((w) => w.act === act.act && norm(w.base) === norm(area.name));
    if (c.length === 1) { area.id = c[0].id; addedIds.push(`${area.name} → ${c[0].id}`); }
  }
});

let nMatched = 0, nAdded = 0;
const unmatched = [], crossAct = [];
const findArea = (r) => {
  const n = norm(r.area);
  const same = camp.acts.find((a) => a.act === r.act)?.areas.filter((z) => norm(z.name) === n) ?? [];
  if (same.length === 1) return same[0];
  const all = camp.acts.flatMap((a) => a.areas.filter((z) => norm(z.name) === n));
  if (all.length === 1) { crossAct.push(`${r.area} (PoB act ${r.act})`); return all[0]; }
  return null;
};
for (const r of rewards) {
  const area = findArea(r);
  if (!area) { unmatched.push(`Act ${r.act}: ${r.area} — ${r.info} — ${(r.stat ?? r.options.join(" / ")).replace(/\n\t?/g, ", ")}`); continue; }
  let nw;
  if (r.options) {
    nw = fix({ kind: "other", label: "Chọn 1: " + r.options.map(trOption).join(" / "), en: r.options.map((o) => o.replace(/\n\t?/g, ", ")).join(" / "), opts: true, info: r.info });
  } else {
    nw = fix({ ...statLabel(r.stat), en: r.stat.replace(/\n\t?/g, ", ") });
  }
  const ex = area.rewards.find((e) => sameReward(e, nw));
  if (ex) { ex.en = nw.en; ex.src = "pob2"; nMatched++; }
  else { area.rewards.push({ kind: nw.kind, label: nw.label, vi: nw.vi, en: nw.en, src: "pob2" }); nAdded++; }
}

if (!camp.sources.includes(SOURCE)) camp.sources.push(SOURCE);
writeFileSync(CAMPAIGN, JSON.stringify(camp, null, indent) + (endsNl ? "\n" : ""), "utf8");

console.log(`Thưởng PoB2: ${rewards.length}; khớp sẵn: ${nMatched}; thêm mới: ${nAdded}; không khớp vùng: ${unmatched.length}`);
for (const u of unmatched) console.log("  - " + u);
if (crossAct.length) console.log("Khớp vùng khác act:", crossAct.join("; "));
console.log("Id vùng thêm từ WorldAreas:", addedIds.join("; ") || "(không)");
