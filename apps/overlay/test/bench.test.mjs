// Bàn craft: luật chọn mod và chữ gửi pob2 (spec 39 §2b).
import assert from "node:assert/strict";
import test from "node:test";
import { ask, blank, blocked, bonesFor, byRecipe, essencesFor, fromParsed, maxSockets, midRoll, omensFor, open, ORBS, plan, qualityFor, removable, runeSlots, stuck, toggleOmen, toText, total, upgraded } from "../src/craft/bench.ts";

const orb = (id) => ORBS.find((m) => m.id === id);
const mod = (prefix, level, more = {}) => ({ text: `${prefix ? "P" : "S"}${level}`, prefix, family: `f${prefix}${level}`, tier: 3, level, ...more });
const rare = (...mods) => ({ ...blank("Gloves", "Utility Wraps", 81), rarity: "Rare", name: "Vortex Grip", mods });
const full = rare(mod(true, 60), mod(true, 50), mod(true, 40), mod(false, 36), mod(false, 22), mod(false, 70));

test("orb nào dùng được cho độ hiếm nào", () => {
  const white = blank("Gloves", "Utility Wraps", 81), magic = { ...white, rarity: "Magic", mods: [mod(true, 10)] };
  assert.equal(blocked(white, orb("Greater Orb of Transmutation")), null);
  assert.ok(blocked(magic, orb("Orb of Transmutation")));
  assert.equal(blocked(magic, orb("Orb of Augmentation")), null);
  assert.ok(blocked({ ...magic, mods: [mod(true, 1), mod(false, 1)] }, orb("Orb of Augmentation")), "Magic đủ 1 Prefix 1 Suffix");
  assert.equal(blocked(magic, orb("Regal Orb")), null);
  assert.ok(blocked(full, orb("Exalted Orb")) && blocked(full, orb("Regal Orb")));
  assert.equal(blocked(full, orb("Chaos Orb")), null);
  assert.ok(blocked({ ...full, corrupted: true }, orb("Chaos Orb")));
});

test("món đã khoá, đã Desecrated, đã Crafted thì chặn đúng việc", () => {
  const f = rare(mod(true, 1, { fractured: true }), mod(true, 2), mod(false, 3), mod(false, 4));
  assert.ok(blocked(f, orb("Fracturing Orb")));
  assert.ok(blocked(rare(mod(true, 1), mod(true, 2), mod(false, 3), mod(false, 4, { desecrated: true })), orb("Fracturing Orb")), "Desecrated không tính vào 4 mod");
  assert.ok(blocked(rare(mod(false, 4, { desecrated: true })), bonesFor("Gloves")[1]));
  assert.ok(blocked(rare(mod(false, 4)), bonesFor("Gloves")[0]), "Gnawed chỉ cho ilvl 64");
  assert.ok(blocked(rare(mod(false, 4, { crafted: true })), { id: "Perfect Essence of the Body", group: "essence", kind: "perfect", does: "" }));
});

test("omen không hợp món thì báo, không cho đi tiếp nửa chừng", () => {
  const S = "Omen of Sinistral Exaltation", G = "Omen of Greater Exaltation", ex = orb("Greater Exalted Orb");
  const five = rare(...full.mods.slice(0, 2), ...full.mods.slice(3, 5)); // 2 Prefix, 2 Suffix
  assert.equal(stuck(five, ex, [S]), null);
  assert.equal(stuck(five, ex, [G]), null);
  assert.match(stuck(five, ex, [S, G]), /Chỉ còn 1 chỗ Prefix/);
  assert.match(stuck(rare(...full.mods.slice(0, 3)), ex, [S]), /đã đủ Prefix/);
  assert.equal(stuck(rare(mod(true, 1)), ex, [S, G]), null);
  const an = orb("Orb of Annulment");
  assert.ok(stuck(full, an, ["Omen of Light", "Omen of Greater Annulment"]) && stuck(rare(mod(false, 1)), an, ["Omen of Sinistral Annulment"]));
  assert.equal(stuck(full, an, []), null);
  const perfect = { id: "x", group: "essence", kind: "perfect", does: "", prefix: true };
  assert.ok(stuck(full, perfect, ["Omen of Dextral Crystallisation"]), "Prefix đầy mà omen chỉ bỏ Suffix");
  assert.equal(stuck(full, perfect, []), null);
});

test("rune nhiều dòng trên món một socket là một viên", () => {
  const p = (sockets) => ({ itemClass: "Gloves", rarity: "Rare", name: "A", baseType: "B", itemLevel: 80, quality: 0, sockets, runes: ["a", "b"], implicits: [], enchants: [], corrupted: false });
  const r = { base: "B", ilvl: 80, maxPrefixes: 3, maxSuffixes: 3, mods: [] };
  assert.deepEqual(fromParsed(p("S"), r).runes, ["a\nb"]);
  assert.deepEqual(fromParsed(p("S S"), r).runes, ["a", "b"]);
});

test("mod bị bỏ: chia đều, theo bên của omen, Whittling lấy level thấp nhất", () => {
  assert.deepEqual([...removable(full, orb("Chaos Orb"), [])].map(([i, p]) => [i, +p.toFixed(3)]), [0, 1, 2, 3, 4, 5].map((i) => [i, 0.167]));
  assert.deepEqual([...removable(full, orb("Chaos Orb"), ["Omen of Dextral Erasure"]).keys()], [3, 4, 5]);
  assert.deepEqual([...removable(full, orb("Chaos Orb"), ["Omen of Whittling"])], [[4, 1]]);
  assert.deepEqual([...removable(full, orb("Chaos Orb"), ["Omen of Sinistral Erasure", "Omen of Whittling"])], [[2, 1]]);
  assert.equal(removable(rare(mod(true, 1, { fractured: true }), mod(false, 2)), orb("Orb of Annulment"), []).has(0), false);
  // Perfect Essence ra Suffix mà Suffix đã đầy: chỉ bỏ được Suffix.
  assert.deepEqual([...removable(full, { id: "x", group: "essence", kind: "perfect", does: "" }, [], false).keys()], [3, 4, 5]);
});

test("Alchemy thêm 4 mod, Greater Exaltation thêm 2 nếu còn chỗ", () => {
  assert.equal(plan(blank("Gloves", "Utility Wraps", 81), orb("Orb of Alchemy"), []).add, 4);
  const it = rare(mod(true, 1), mod(false, 2));
  assert.equal(plan(it, orb("Exalted Orb"), ["Omen of Greater Exaltation"]).add, 2);
  assert.equal(plan(rare(...full.mods.slice(0, 5)), orb("Exalted Orb"), ["Omen of Greater Exaltation"]).add, 1);
  assert.equal(plan(it, orb("Orb of Annulment"), ["Omen of Greater Annulment"]).drop, 2);
});

test("câu hỏi pob2: Chaos sau khi biết mod mất thành Exalted cùng bậc", () => {
  assert.equal(ask(full, orb("Perfect Chaos Orb"), ["Omen of Dextral Erasure"], false).lever, "Perfect Chaos Orb");
  assert.deepEqual(ask(full, orb("Perfect Chaos Orb"), ["Omen of Dextral Erasure"], true), { item: full, lever: "Perfect Exalted Orb", omens: [] });
  assert.equal(upgraded({ ...full, rarity: "Magic", mods: [] }, orb("Regal Orb")).rarity, "Rare");
});

test("viết món cho pob2: đủ cờ, số giữa khoảng", () => {
  assert.equal(midRoll("+(41-45)% to Cold Resistance"), "+43% to Cold Resistance");
  assert.equal(midRoll("Adds (10–15) to (18–26) Physical Damage"), "Adds 12 to 22 Physical Damage");
  const t = toText({ ...rare(mod(true, 1, { text: "a\nb", fractured: true }), mod(false, 2, { desecrated: true })), quality: 20, sockets: 2, runes: ["+10% to Fire Resistance"], enchants: ["Allocates Behemoth"], corrupted: true });
  for (const l of ["Rarity: Rare", "Vortex Grip", "Utility Wraps", "Quality: +20% (augmented)", "Sockets: S S", "Item Level: 81", "+10% to Fire Resistance (rune)", "Allocates Behemoth (enchant)", "a (fractured)", "b (fractured)", "S2 (desecrated)", "Corrupted"]) assert.ok(t.split("\n").includes(l), l);
  assert.ok(!toText(blank("Gloves", "Utility Wraps", 81)).includes("Bench Craft"));
});

test("essence, bone, quality, socket theo loại đồ", () => {
  assert.ok(essencesFor("Gloves").some((e) => e.id === "Greater Essence of the Body" && e.prefix && e.kind === "essence"));
  assert.ok(essencesFor("Gloves").every((e) => !/Abrasion/.test(e.id)));
  assert.ok(essencesFor("Bucklers").length);
  assert.deepEqual(["Rings", "Gloves", "Bows", "Quivers", "Jewels"].map((c) => bonesFor(c)[0].id.split(" ")[1]), ["Collarbone", "Rib", "Jawbone", "Jawbone", "Cranium"]);
  assert.deepEqual(["Rings", "Gloves", "Bows", "Body Armours"].map(maxSockets), [0, 1, 2, 2]);
  assert.deepEqual(["Gloves", "Wands", "Bows", "Rings"].map((c) => qualityFor(c)[0]?.id), ["Armourer's Scrap", "Arcanist's Etcher", "Blacksmith's Whetstone", undefined]);
  assert.ok(runeSlots("Gloves").includes("Armour") && runeSlots("Bows").includes("Martial Weapon"));
});

test("omen trái ngược thì tắt nhau", () => {
  const list = omensFor(orb("Chaos Orb"), "Gloves");
  assert.deepEqual(toggleOmen(["Omen of Sinistral Erasure"], "Omen of Dextral Erasure", list), ["Omen of Dextral Erasure"]);
  assert.deepEqual(toggleOmen(["Omen of Sinistral Erasure"], "Omen of Whittling", list), ["Omen of Sinistral Erasure", "Omen of Whittling"]);
});

test("món Magic lên Rare có 3 Prefix 3 Suffix, jewel 2 và 2", () => {
  const p = (itemClass) => ({ itemClass, rarity: "Magic", baseType: "X", itemLevel: 80, runes: [], implicits: [], enchants: [], corrupted: false });
  const r = { base: "X", ilvl: 80, maxPrefixes: 1, maxSuffixes: 1, mods: [] };
  assert.equal(fromParsed(p("Gloves"), r).maxPrefixes, 3);
  assert.equal(fromParsed(p("Jewels"), r).maxSuffixes, 2);
  assert.equal(open(fromParsed(p("Gloves"), r), true), 1);
});

test("ba emotion đúng thứ tự ra passive; tổng tiền đếm bước chưa có giá", () => {
  const list = [{ name: "A", recipe: ["Greed", "Guilt", "Ire"] }, { name: "B", recipe: ["Guilt", "Greed", "Ire"] }];
  assert.deepEqual(byRecipe(list, ["Greed", null, null]).map((x) => x.name), ["A"]);
  assert.deepEqual(byRecipe(list, [null, null, null]), []);
  assert.deepEqual(total([{ ex: 2 }, { ex: null }, { ex: 1.5 }]), { ex: 3.5, missing: 1 });
});
