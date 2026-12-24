import assert from "node:assert/strict";
import { test } from "node:test";
import { wantHeight } from "../src/fitHeight.ts";

const base = { shell: 200, body: 160, content: 100, pad: 20, zoom: 1, availHeight: 1040, screenY: 100, share: 0.45, min: 40 };

test("cao vừa nội dung, không phụ thuộc cỡ cửa sổ hiện tại", () => {
  assert.equal(wantHeight(base), 160);
  assert.equal(wantHeight({ ...base, shell: 500, body: 460 }), 160);
});

test("cỡ chữ khác 100% thì nhân theo", () => {
  assert.equal(wantHeight({ ...base, zoom: 1.2 }), 192);
  assert.equal(wantHeight({ ...base, zoom: 0.5 }), 80);
});

test("chặn trên theo phần màn hình và chỗ còn lại bên dưới, chặn dưới theo min", () => {
  assert.equal(wantHeight({ ...base, content: 2000 }), 468);
  assert.equal(wantHeight({ ...base, content: 2000, share: 0.6 }), 624);
  assert.equal(wantHeight({ ...base, content: 2000, screenY: 700 }), 332);
  assert.equal(wantHeight({ ...base, content: 2000, screenY: 1000 }), 200);
  assert.equal(wantHeight({ ...base, content: 0, pad: 0, min: 96 }), 96);
});
