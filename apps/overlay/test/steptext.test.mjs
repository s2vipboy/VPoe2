import { test } from "node:test";
import assert from "node:assert/strict";
import { plainStep, properNames } from "../src/stepText.ts";

const t = (v) => ({ t: "text", v });
const ic = (v) => ({ t: "icon", v });
const area = (name) => ({ t: "area", id: "x", name });
const line = (...p) => plainStep(p, (_, n) => n).map((s) => s.v).join("");

test("đổi động từ, bỏ icon trang trí", () => {
  assert.equal(line(t("kill "), ic("checkpoint"), t(" beira · enter "), area("Grelwood")), "Giết beira · vào Grelwood");
  assert.equal(line(t("kill the bloated miller")), "Giết bloated miller");
  assert.equal(line(ic("quest_2"), t(" renly: "), ic("skill"), t(" · enter "), area("Clearfell")), "Renly: Skill gem · vào Clearfell");
  assert.equal(line(ic("portal"), t(" to "), area("Clearfell Encampment")), "Portal tới Clearfell Encampment");
  assert.equal(line(t("check vendors")), "Xem vendor");
});

test("icon mang nghĩa thì giữ thành chữ", () => {
  assert.equal(line(t("activate the "), ic("waypoint"), t(" and "), ic("checkpoint")), "Bật waypoint and checkpoint");
  assert.equal(line(ic("checkpoint"), t(" -travel to "), area("Grim Tangle")), "Checkpoint-travel to Grim Tangle");
  assert.equal(line(t("touch "), ic("checkpoint"), t(" to skip roots")), "Touch checkpoint to skip roots");
});

test("câu không chắc thì giữ nguyên chữ", () => {
  assert.equal(line(t("mushrooms can kill you")), "Mushrooms can kill you");
});

test("viết hoa tên boss theo dữ liệu", () => {
  const beira = ["Beira of the Rotten Pack"];
  assert.equal(properNames("Giết beira · vào Grelwood", beira), "Giết Beira · vào Grelwood");
  assert.equal(properNames("Giết bloated miller", ["The Bloated Miller"]), "Giết Bloated Miller");
  assert.equal(properNames("Giết beiras, abeira", beira), "Giết beiras, abeira");
  assert.equal(properNames("Giết the king", ["King in the Mists"]), "Giết the King");
  assert.equal(properNames("Giết beira", []), "Giết beira");
});

test("bỏ nhãn máy của Exile-UI: arena:, League: ??", () => {
  assert.equal(line(t("Skill gem arena:devourer in "), { t: "area", id: "x", name: "Mud Burrow" }), "Skill gem devourer in Mud Burrow");
  assert.equal(line(t("League: ?? / jewel")), "League: jewel");
});
