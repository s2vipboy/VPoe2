// Tra bước hướng dẫn leveling (data/leveling-guide.json) theo mã vùng; dùng chung cho Tổng quan.
import guide from "./data/leveling-guide.json";
import { campaign } from "./campaign";
import { plainStep, properNames, type StepPart } from "./stepText";

interface Line { kind: string; parts: StepPart[] }
interface Page { areaId: string | null; lines: Line[] }

const fullName = new Map<string, string>();
const boss = new Map<string, string>();
for (const act of campaign.acts) for (const a of act.areas) {
  if (!a.id) continue;
  fullName.set(a.id.toLowerCase(), a.name);
  if (a.boss) boss.set(a.id.toLowerCase(), a.boss);
}
const areaName = (id: string, fallback: string) => fullName.get(id.toLowerCase()) ?? fallback;

/** Tên boss của vùng (rỗng nếu không có), để viết hoa lại trong bước. */
export function bossNames(areaCode: string | null | undefined): string[] {
  const b = boss.get((areaCode ?? "").toLowerCase());
  return b ? [b] : [];
}

/** Dòng "step" đầu tiên của trang hướng dẫn cho vùng, render thành text ngắn (bỏ icon). */
export function firstStepText(areaCode: string | null | undefined): string | null {
  const code = (areaCode ?? "").toLowerCase();
  if (!code) return null;
  for (const p of guide.pages as Page[]) {
    if (p.areaId?.toLowerCase() !== code) continue;
    for (const l of p.lines) {
      if (l.kind !== "step") continue;
      const s = properNames(plainStep(l.parts, areaName).map((x) => x.v).join(""), bossNames(code)).replace(/\s+/g, " ").trim();
      if (s) return s;
    }
  }
  return null;
}
