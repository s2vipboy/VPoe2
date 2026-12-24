import { test } from "node:test";
import assert from "node:assert/strict";
import { plainError } from "../src/plainError.ts";
import { parseGate } from "../src/gate.ts";

test("lỗi pob2 và build → câu dễ hiểu", () => {
  assert.match(plainError("[NOT-FOUND] pob2 not found (set POB2_EXE)"), /^Chưa cài pob2/);
  assert.match(plainError("pob2 not found (set POB2_EXE)"), /^Chưa cài pob2/);
  assert.equal(plainError("[TIMEOUT] pob2 timed out"), "pob2 tính quá lâu. Thử lại.");
  assert.match(plainError("[ENGINE] pob2 engine failure (exit 5): x"), /^pob2 gặp lỗi/);
  for (const s of ["không đọc được plan.json: x", "plan.json hỏng: x", "plan.json thiếu pobXml", "không thấy plan.json trong C:\\a", "không thấy file pobXml: a.xml"]) {
    assert.match(plainError(s), /^Thư mục build này/, s);
  }
});

test("mã POE2 khác: bỏ mã trong ngoặc vuông và hint, thêm mã ở cuối", () => {
  assert.equal(plainError("[POE2-NO-BUILD] pob2 POE2-NO-BUILD: no build loaded (hint: run `pob2 load` (x))"), "no build loaded (POE2-NO-BUILD)");
  assert.equal(plainError("[POE2-X] boom"), "boom (POE2-X)");
});

test("không nhận ra thì giữ nguyên (giao diện còn đọc các chuỗi này)", () => {
  for (const s of ["Chợ yêu cầu chờ 40 giây", "state not managed", "Không lấy được mục tiêu từ build: x"]) assert.equal(plainError(s), s);
});

test("cổng xác nhận của pob2: tách được khoá và danh sách, câu hiện không lộ mã", () => {
  const e = '[RED_TEXT_GATE_REQUIRED] {"key":"ab12","effects":["Knight: Lead the Crusade"]}';
  assert.deepEqual(parseGate(e), { key: "ab12", effects: ["Knight: Lead the Crusade"] });
  assert.match(plainError(e), /cần bạn xác nhận/);
  for (const x of ["[TIMEOUT] x", "[RED_TEXT_GATE_REQUIRED] hỏng", "", null]) assert.equal(parseGate(x), null);
});
