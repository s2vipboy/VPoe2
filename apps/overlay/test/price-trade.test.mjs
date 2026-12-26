import { test } from "node:test";
import assert from "node:assert/strict";
import { briefFilter, changedSinceSearch, countListings, deltaClass, draftKey, estimate, gearText, lineMatches, nice, since, waitSeconds } from "../src/price.ts";
import { byDay, cardButtons, mainAction, sparkPoints, waitingBuyers } from "../src/trade.ts";

const draft = { rows: [{ enabled: true, min: 10 }], status: "available" };

test("nút Tìm lại: chỉ sau lần tìm và khi bộ lọc hoặc chế độ khác", () => {
  const key = draftKey(draft, "wide");
  assert.equal(changedSinceSearch("", draft, "wide"), false);
  assert.equal(changedSinceSearch(key, structuredClone(draft), "wide"), false);
  assert.equal(changedSinceSearch(key, { ...draft, status: "securable" }, "wide"), true);
  assert.equal(changedSinceSearch(key, draft, "exact"), true);
});

test("thời gian ngắn từ ISO và giây Unix", () => {
  const now = Date.parse("2026-12-22T12:00:00Z");
  assert.equal(since("2026-12-22T11:59:20Z", now), "40 s");
  assert.equal(since(now / 1000 - 600, now), "10 phút");
  assert.equal(since(now / 1000 - 7200, now), "2 giờ");
  assert.equal(since("2026-12-19T12:00:00Z", now), "3 ngày");
  assert.equal(since(null, now), "");
});

test("tóm tắt dòng lọc", () => {
  assert.equal(briefFilter("30% increased Movement Speed", 27), "Movement Speed ≥ 27");
  assert.equal(briefFilter("+62 total maximum Life", 55, 80), "Life 55–80");
  assert.equal(briefFilter("+36% total Elemental Resistance"), "Elemental Resistance");
});

test("số tin chạm trần của chợ", () => {
  assert.equal(countListings(37), "37 tin");
  assert.equal(countListings(10000), "hơn 10,000 tin");
});

test("lỗi giới hạn tần suất có số giây", () => {
  assert.equal(waitSeconds("Chợ yêu cầu chờ 37 giây"), 37);
  assert.equal(waitSeconds("Không kết nối được chợ"), null);
});

test("tô sáng dòng khớp bộ lọc, kể cả dòng tổng", () => {
  assert.ok(lineMatches("25% increased Movement Speed", ["20% increased Movement Speed"]));
  assert.ok(lineMatches("+28% to Fire Resistance", ["+31% total Elemental Resistance"]));
  assert.ok(lineMatches("+70 to maximum Life", ["+62 total maximum Life"]));
  assert.ok(!lineMatches("+9 to Intelligence", ["+18 to Strength"]));
});

test("số 0 trung tính, không xanh không đỏ", () => {
  assert.equal(deltaClass(0), "");
  assert.equal(deltaClass(-0.01), "");
  assert.equal(deltaClass(1), "up");
});

test("nút làm nổi theo trạng thái thẻ", () => {
  const c = (dir, status, inArea = false) => mainAction({ dir, status, inArea });
  assert.equal(c("in", "new"), "invite");
  assert.equal(c("in", "invited"), null);
  assert.equal(c("in", "invited", true), "trade");
  assert.equal(c("in", "trading", true), "thanks");
  assert.equal(c("out", "new"), "hideout");
});

test("bộ nút theo chiều; Rời party ẩn khi chưa biết tên", () => {
  const ids = (dir, own) => cardButtons({ dir }, own).map((b) => b.action ?? b.status);
  assert.deepEqual(ids("in", "Hero"), ["invite", "trade", "thanks", "wait", "ignored", "sold", "kick", "done"]);
  assert.deepEqual(ids("out", "Hero"), ["invite", "hideout", "trade", "thanks", "cancelled", "ask", "resend", "leave", "done"]);
  for (const dir of ["in", "out"]) {
    const all = cardButtons({ dir }, "Hero");
    assert.equal(all.filter((b) => b.tier === "main").length, dir === "in" ? 3 : 4);
    assert.equal(all.find((b) => b.action === "thanks").short, "Xong");
    // Đã cảm ơn: đúng chỗ đó thành Rời party, hoặc chỉ còn Đóng khi chưa biết tên mình.
    const after = (own) => cardButtons({ dir, thanked: true }, own);
    assert.equal(after("Hero").findIndex((b) => b.action === "leave"), all.findIndex((b) => b.action === "thanks"));
    assert.equal(after("Hero").filter((b) => b.action === "leave").length, 1);
    assert.ok(after(null).every((b) => b.action !== "leave" && b.action !== "thanks") && after(null).some((b) => b.status === "done" && b.tier === "side"));
    assert.equal(mainAction({ dir, status: "done", thanked: true }), "leave");
    for (const b of all) if (["sold", "kick", "leave", "resend"].includes(b.action)) assert.equal(b.tier, "more", b.action);
  }
  assert.ok(!ids("out", null).includes("leave"));
  assert.ok(ids("out", "Hero").includes("leave"));
  assert.ok(ids("out", null).includes("ask") && !ids("in", null).includes("ask"));
  assert.ok([...cardButtons({ dir: "in" }, "Hero"), ...cardButtons({ dir: "out" }, "Hero")].every((b) => b.icon && b.label && b.short));
  assert.equal(waitingBuyers([{ dir: "in", status: "new" }, { dir: "in", status: "done" }, { dir: "out", status: "new" }]), 1);
});

test("tổng theo ngày và điểm biểu đồ", () => {
  const e = (dir, exalted, at) => ({ dir, exalted, at });
  const at = Math.floor(new Date(2026, 11, 22, 12).getTime() / 1000);
  const [today, before] = byDay([e("in", 5, at), e("out", 2, at - 60), e("in", null, at - 120), e("in", 1, at - 86400)]);
  assert.deepEqual([today.sold, today.bought, today.unpriced, today.rows.length, before.sold], [5, 2, 1, 3, 1]);
  assert.equal(sparkPoints([1], 10, 10), "");
  assert.equal(sparkPoints([1, 3], 10, 10), "0,10 10,0");
});

test("nói đúng đang so với đồ nào", () => {
  const now = 1_000_000_000;
  assert.match(gearText(null), /build mẫu, chưa phải/);
  assert.equal(gearText({ at: now / 1000 - 300, worn: null }, now), "So với đồ thật, cập nhật 5 phút trước");
  assert.match(gearText({ at: 0, worn: ["Ring 1", "Boots"] }, now), /build mẫu, đã thay 2 ô .*Ring 1, Boots/);
});

const offers = (list) => list.map(([amount, seller, currency = "exalted"], i) => ({ id: `t${i}`, amount, currency, seller }));

test("giá thường gặp: một giá mỗi người bán, bỏ tin mồi, quy đổi tiền", () => {
  // A đăng ba tin rẻ: chỉ tính một.
  const e = estimate(offers([[4, "A"], [4, "A"], [5, "A"], [10, "B"], [11, "C"], [12, "D"], [0.05, "E", "divine"], [30, "F"]]), 40, { divine: 300 });
  assert.equal(e.bait, 4);
  assert.deepEqual([e.all, e.mid, e.low, e.high, e.sellers, e.unit], [[10, 11, 12, 15, 30], 12, 10, 30, 6, "exalted"]);
  assert.equal(e.trust, "mid");
  // Ba giá thì chưa đủ để gọi giá rẻ là mồi.
  assert.equal(estimate(offers([[1, "A"], [10, "B"], [11, "C"]]), 3, {}).bait, null);
});

test("giá thường gặp: độ tin cậy và loại tiền chưa có tỉ giá", () => {
  const eight = Array.from({ length: 9 }, (_, i) => [10 + i, `s${i}`]);
  assert.equal(estimate(offers(eight), 25, {}).trust, "high");
  assert.equal(estimate(offers(eight), 6, {}).trust, "mid");
  assert.equal(estimate(offers([[10, "A"], [11, "B"]]), 2, {}).trust, "low");
  const m = estimate(offers([[2, "A", "mirror"], [3, "B", "mirror"], [500, "C"]]), 3, {});
  assert.deepEqual([m.unit, m.mid], ["mirror", 2.5]);
  assert.equal(estimate([], 0, {}), null);
  assert.deepEqual(nice(600, "exalted", 300), { amount: 2, currency: "divine" });
  assert.deepEqual(nice(299, "exalted", 300), { amount: 299, currency: "exalted" });
  assert.deepEqual(nice(2.5, "mirror", 300), { amount: 2.5, currency: "mirror" });
});
