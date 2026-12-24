import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";
import { check, flip, inconsistentFrames, mirrorOf, render, sameKeywords, tokenize } from "../scripts/stat-check.mjs";
import { canon, offTerms } from "../scripts/stat-canon.mjs";

const ok = (en, vi) => assert.deepEqual(check(en, vi), [], vi);
const fails = (en, vi, why) => assert.ok(check(en, vi).some((r) => r.includes(why)), `${vi} → ${check(en, vi)}`);

test("đổi từ khoá và số thành mã, giữ số gốc", () => {
  const t = tokenize("Regenerate {0} Life per 10 [CorruptedBlood|Corrupted Blood] on [Hit]");
  assert.equal(t.text, "Regenerate {0} Life per {1} <K1> on <K2>");
  assert.deepEqual(t.keys, [{ key: "CorruptedBlood", shown: "Corrupted Blood" }, { key: "Hit", shown: "Hit" }]);
  assert.deepEqual(t.nums, [null, "10"]);
  assert.equal(tokenize("{0}% [FasterESRechargeStart|slower start of Recharge]").text, "{0}% slower start of Recharge");
});

test("đủ số, từ khoá, dấu, thuật ngữ giữ nguyên", () => {
  ok("{0}% more Damage against <K1> Enemies", "Nhân thêm {0}% Damage lên kẻ địch đang bị <K1>");
  fails("Gain {0} <K1> on <K2>", "Nhận {0} <K1>", "<K2>");
  fails("+{0}% to <K1>", "{0}% <K1>", "lệch dấu");
  fails("Gain {0} Life", "Nhận {0} máu", "Life");
  fails("Gain {0} Life", "Nhận {0} Life trong 5 giây", "số lạ");
  ok("<K1> is zero", "<K1> bằng 0");
});

test("chiều tăng giảm, more khác increased", () => {
  fails("{0}% more Damage", "Tăng {0}% Damage", "nhân thêm");
  fails("{0}% increased Damage", "Nhân thêm {0}% Damage", "nhân thêm");
  fails("{0}% reduced Damage", "Tăng {0}% Damage", "giảm");
  ok("{0}% more Damage, scaling down with distance", "Nhân thêm {0}% Damage, giảm dần theo quãng đường");
  ok("<K1> {0}% less quickly", "<K1> chậm hơn {0}%");
  fails("Leech Life {0}% less quickly", "Leech Life nhanh hơn {0}%", "chậm hơn");
  fails("Leech Life {0}% slower", "Leech Life nhanh hơn {0}%", "chậm hơn");
});

test("phủ định và 'no more than'", () => {
  fails("Cannot <K1>", "Có thể <K1>", "phủ định");
  ok("Cannot <K1>", "Không thể <K1>");
  ok("Gain a <K1>, no more than once every {0} seconds", "Nhận một <K1>, không quá một lần mỗi {0} giây");
  fails("Pits are {0}% less likely to have no Rewards", "Nhân bớt {0}% khả năng hố có thưởng", "phủ định");
});

test("quy ước dùng chữ", () => {
  ok("Gain {0}% of <K1> Damage as extra <K2> Damage", "Nhận thêm {0}% <K1> Damage dưới dạng <K2> Damage");
  fails("Gain {0}% of <K1> Damage as extra <K2> Damage", "Nhận {0}% <K1> Damage thành <K2> Damage", "thành");
  fails("Regenerate {0} Life per second", "Hồi {0} Life mỗi giây", "Regenerate");
  ok("Regenerate {0} Life per second", "Regenerate {0} Life mỗi giây");
  ok("Recover {0} Life per <K1>", "Hồi {0} Life cho mỗi <K1>");
  fails("{0}% increased Damage per <K1>", "Tăng {0}% Damage mỗi <K1>", "cho mỗi");
  fails("{0}% increased Damage taken", "Tăng {0}% Damage nhận vào", "phải chịu");
  fails("{0}% increased Damage with Bows", "Tăng {0}% Damage với Cung", "Bow");
  ok("Skills Cost <K1> instead of Mana", "Kỹ năng tốn <K1> thay vì Mana");
  ok("Non-Channelling <K1> cost Life", "<K1> Non-Channelling tốn Life");
  fails("{0}% increased Mana Cost <K1>", "Tăng {0}% <K1> chi phí Mana", "Cost");
  ok("+{0} to maximum number of Summoned <K1>", "+{0} vào số <K1> được triệu hồi tối đa");
  fails("{0}% increased <K1> Chance", "Tăng {0}% Cơ hội <K1>", "viết hoa");
});

test("từ khoá hiện y hệt câu gốc", () => {
  const en = "{0}% increased [Chaos] Damage with [Quarterstaff|Quarterstaves]";
  const vi = render("Tăng {0}% <K1> Damage với <K2>", tokenize(en).keys);
  assert.equal(vi, "Tăng {0}% [Chaos] Damage với [Quarterstaff|Quarterstaves]");
  assert.ok(sameKeywords(en, vi));
  assert.ok(!sameKeywords(en, vi.replace("Quarterstaves", "Quarterstave")));
  assert.ok(!sameKeywords(en, vi.replace("[Chaos]", "[Chao]")));
  // Cụm câu trong danh sách tường minh thì dịch; ngoài danh sách thì không.
  const p = "{0}% of [Spell] Damage [LifeLeech|Leeched as Life]";
  assert.equal(render("{0}% <K1> Damage được <K2>", tokenize(p).keys), "{0}% [Spell] Damage được [LifeLeech|Leeched dưới dạng Life]");
  assert.ok(sameKeywords(p, "{0}% [Spell] Damage được [LifeLeech|Leeched dưới dạng Life]"));
  assert.ok(!sameKeywords(p, "{0}% [Spell|Phép] Damage được [LifeLeech|Leeched dưới dạng Life]"));
  assert.equal(tokenize("up to [Max|a maximum of 75]%").text, "up to a maximum of {0}%");
});

test("suy câu reduced/less/slower từ câu xuôi", () => {
  assert.equal(mirrorOf("{0}% reduced <K1>"), "{0}% increased <K1>");
  assert.equal(flip("{0}% reduced <K1>", "Tăng {0}% <K1>"), "Giảm {0}% <K1>");
  assert.equal(flip("<K1> have {0}% reduced maximum Life", "<K1> được tăng {0}% Life tối đa"), "<K1> bị giảm {0}% Life tối đa");
  assert.equal(flip("{0}% less Damage", "Nhân thêm {0}% Damage"), "Nhân bớt {0}% Damage");
  assert.equal(flip("{0}% slower <K1> Activation", "Kích hoạt <K1> nhanh hơn {0}%"), "Kích hoạt <K1> chậm hơn {0}%");
  // Hai từ chỉ chiều, hoặc câu xuôi không có đúng một chữ để đảo: không suy.
  assert.equal(mirrorOf("{0}% reduced Damage, {1}% increased <K1>"), null);
  assert.equal(flip("{0}% reduced <K1>", "Tăng {0}% <K1>, tăng thêm"), null);
  // "one less" không phải nhân bớt: máy kiểm loại.
  assert.equal(flip("Can have one less <K1>", "Có thể có nhân thêm một <K1>"), null);
});

test("câu cùng khung phải dịch cùng kiểu", () => {
  const same = {
    a: { en: "{0}% increased [Fire] Damage while [Shocked]", vi: "Tăng {0}% [Fire] Damage khi đang [Shocked]" },
    b: { en: "{0}% reduced [Cold] Damage while [Ignite|Ignited]", vi: "Giảm {0}% [Cold] Damage khi đang [Ignite|Ignited]" },
  };
  assert.deepEqual(inconsistentFrames(same), []);
  const diff = inconsistentFrames({ ...same, c: { en: "{0}% increased [Chaos] Damage while [Sprint|Sprinting]", vi: "Tăng {0}% [Chaos] Damage trong khi [Sprint|Sprinting]" } });
  assert.equal(diff.length, 1);
  assert.deepEqual(diff[0].variants[1].keys, ["c"]);
});

// Khác khung mà đúng: câu bị ngắt dòng giữa chừng; "là Corrupting" (từ khoá là tính chất) và "được Ancestrally Boosted" (từ khoá là việc được làm cho).
const FRAME_OK = new Set(["k are k", "k enemies on k", "k on k", "enemies that stay within # metre for # second", "k monsters within # metre radius"]);

test("toàn bảng dịch: từ khoá y hệt, không câu nào lệch khung", () => {
  const { entries } = JSON.parse(readFileSync(new URL("../scripts/stat-vi-src.json", import.meta.url), "utf8"));
  const wrong = Object.entries(entries).filter(([, e]) => !sameKeywords(e.en, e.vi)).map(([k]) => k);
  assert.deepEqual(wrong, []);
  const odd = inconsistentFrames(entries).filter((g) => !FRAME_OK.has(g.frame));
  assert.deepEqual(odd.map((g) => `${g.frame}: ${g.variants.map((v) => v.keys[0]).join(" ≠ ")}`), []);
});

test("chuẩn hoá cách viết dùng chung", () => {
  assert.equal(canon("{0}% increased Duration of [Curse|Curses] on you", "Tăng {0}% thời gian của [Curse|Curses] trên người bạn"), "Tăng {0}% thời gian [Curse|Curses] trên bạn");
  assert.equal(canon("{0}% increased [Stun] Buildup", "Tăng {0}% tích tụ [Stun]"), "Tăng {0}% [Stun] Buildup");
  assert.equal(canon("[Poison|Poisons] you inflict", "[Poison|Poisons] bạn gây ra"), "[Poison|Poisons] do bạn gây ra");
});

test("toàn bảng dịch: cụm lặp lại chỉ có một cách viết, chuẩn hoá hai lần không đổi", () => {
  const { entries } = JSON.parse(readFileSync(new URL("../scripts/stat-vi-src.json", import.meta.url), "utf8"));
  assert.deepEqual(offTerms(entries).map((o) => `${o.term}: ${o.key} → ${o.vi}`), []);
  assert.deepEqual(Object.entries(entries).filter(([, e]) => canon(e.en, e.vi) !== e.vi).map(([k]) => k), []);
});

test("deal phải có gây, take phải có phải chịu", () => {
  fails("Enemies <K1> by you deal {0}% reduced Damage", "Kẻ địch bị bạn <K1> bị giảm {0}% Damage", "gây");
  ok("Enemies <K1> by you deal {0}% reduced Damage", "Kẻ địch bị bạn <K1> gây Damage giảm {0}%");
  fails("Enemies take {0}% increased Damage", "Kẻ địch tăng {0}% Damage", "phải chịu");
});
