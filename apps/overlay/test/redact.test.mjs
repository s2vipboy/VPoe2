import test from "node:test";
import assert from "node:assert/strict";
import { redact } from "../src/redact.ts";

test("chẩn đoán không lộ tên người dùng Windows", () => {
  assert.equal(redact(String.raw`C:\Users\Nguyen Van A\AppData\Local\x.exe`), String.raw`C:\Users\…\AppData\Local\x.exe`);
  assert.equal(redact(JSON.stringify({ p: "C:\\Users\\ten rieng\\a.json", q: "D:\\Game\\logs" })), JSON.stringify({ p: "C:\\Users\\…\\a.json", q: "D:\\Game\\logs" }));
  assert.equal(redact("panic: c:/users/ten/b.rs:3"), "panic: c:/users/…/b.rs:3");
});
