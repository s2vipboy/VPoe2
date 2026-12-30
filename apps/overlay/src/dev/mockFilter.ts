// Dữ liệu giả cho spec 36, xem mock.ts.
import type { PreviewItem } from "../api";

const item = (label: string, fontSize: number, text: string, background = "rgba(0, 0, 0, 0.9)", border = "rgba(0, 0, 0, 0)", beam: string | null = null, show = true): PreviewItem =>
  ({ label, show, fontSize, text, background, border, beam });

const SAMPLES = (area: number): PreviewItem[] => [
  item("Divine Orb", 45, "rgba(255, 0, 0, 1)", "rgba(255, 255, 255, 1)", "rgba(255, 0, 0, 1)", "#ff4040"),
  item("Exalted Orb", 45, "rgba(0, 0, 0, 1)", "rgba(245, 139, 87, 1)", "rgba(0, 0, 0, 1)", "#ffffff"),
  item("Orb of Augmentation", 32, "rgba(170, 158, 130, 1)", undefined, undefined, null, area < 65),
  item("Uncut Skill Gem (Level 17)", 40, "rgba(20, 240, 240, 1)", undefined, undefined, null, area < 65),
  item("Uncut Skill Gem (Level 19)", 42, "rgba(20, 240, 240, 1)", "rgba(6, 0, 60, 1)", "rgba(20, 240, 240, 1)", "#30e0e0"),
  item("Heavy Belt", 45, "rgba(175, 96, 37, 1)", undefined, "rgba(175, 96, 37, 1)", "#b07840"),
  item("Crude Bow", 40, "rgba(255, 255, 119, 1)"),
  item("Rusted Cuirass", 18, "rgba(200, 200, 200, 1)", undefined, undefined, null, area < 65),
  ...(area >= 65 ? [item(`Waystone (Tier ${Math.min(16, area - 64)})`, 40, "rgba(200, 200, 200, 1)", undefined, "rgba(200, 200, 200, 1)")] : []),
];

export function filterMocks(bad: boolean, empty: boolean): Record<string, (a: any) => unknown> {
  return {
    filter_preview: (a: { area: number; installed: boolean }) => {
      if (bad) throw "không tải được filter: mất mạng";
      return { installed: a.installed && !empty, items: SAMPLES(a.area) };
    },
  };
}
