import { test } from "node:test";
import assert from "node:assert/strict";
import { aiPrompt, isShareLink } from "../src/aiPrompt.ts";

const ask = { kind: "run", cls: "Duelist", style: "cận chiến", budget: "thấp", base: "https://poe.ninja/poe2/pob/1" };

test("link build gốc: chỉ nhận link chia sẻ, không nhận link có tên người chơi", () => {
  for (const ok of ["https://pobb.in/aB_c-1", " https://poe.ninja/poe2/pob/30105 "]) assert.ok(isShareLink(ok), ok);
  for (const bad of ["https://poe.ninja/poe2/builds/x/character/<a>/<b>", "https://poe.ninja/poe2/profile/a", "https://pobb.in.evil.com/x", 'https://pobb.in/x" & del', "eJztf", ""]) {
    assert.ok(!isShareLink(bad), bad);
  }
});

test("AI chạy lệnh: nạp, dừng hỏi, kiểm, xuất rồi tắt pob2 đúng thứ tự", () => {
  const p = aiPrompt(ask);
  const at = ['pob2 load "https://poe.ninja/poe2/pob/1"', "RED-TEXT-GATE", "DỪNG", "pob2 tree plan", "pob2 undo", "pob2 export --target main --out build-out.txt", "pob2 stop"].map((s) => p.indexOf(s));
  assert.ok(at.every((x) => x > 0), String(at));
  assert.deepEqual([...at].sort((a, b) => a - b), at);
  // pob2 0.2.24 chặn nếu chưa xác nhận: chỉ được gửi khoá sau khi người chơi trả lời.
  assert.ok(p.indexOf("--red-text-ack") > p.indexOf("DỪNG"));
  assert.match(p, /Đừng dùng --autonomous/);
  assert.ok(p.length < 4500, `câu lệnh dài ${p.length}: tốn hạn mức bản miễn phí`);
});

test("không có link thì đọc build-in.txt, và không dựng từ đầu", () => {
  const p = aiPrompt({ ...ask, base: "", cls: "", style: " " });
  assert.match(p, /pob2 load "@build-in\.txt"/);
  assert.match(p, /đừng dựng từ đầu/);
  assert.match(p, /Class: bạn gợi ý/);
});

test("AI chỉ chat: không bảo chạy pob2, không xin mã PoB", () => {
  const p = aiPrompt({ ...ask, kind: "chat" });
  assert.doesNotMatch(p, /pob2 |build-out/);
  assert.match(p, /Đừng tạo mã PoB/);
});
