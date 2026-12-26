// Ký hiệu node Atlas: app tự vẽ theo chủ đề của node, vì hình gốc © GGG chưa có nguồn cho phép kèm theo.
// Nét trên lưới 24x24 như Icon.vue.
interface Glyph { color: string; d: string }

const GLYPHS: [RegExp, Glyph][] = [
  [/Abyss/i, { color: "#7fd89a", d: "M12 3l-2 5 3 3-3 4 2 6 M4 9l3 2-2 4 M20 9l-3 2 2 4" }],
  [/Breach/, { color: "#c98bf0", d: "M7 21v-6l-3-4 M7 15V6 M11 14V3 M15 14V5 M19 15V9 M7 21h9l3-6" }],
  [/Alva/, { color: "#e58a5a", d: "M3 20h18 M5 20v-4h14v4 M8 16v-4h8v4 M10.500 12V8h3v4" }],
  [/Delirium/, { color: "#c9d3dc", d: "M12 3a6 7 0 1 0 0 14 6 7 0 0 0 0-14z M12 17v4 M8 21h8 M10 7l4 5" }],
  [/Expedition|Archaeology/, { color: "#6fb8e8", d: "M10 9a6 6 0 1 0 0 12 6 6 0 0 0 0-12z M14 11l3-4 M17 7l2 1 M17 3v2 M21 6h-1 M20.500 2.500l-1.500 1.500" }],
  [/Ritual/, { color: "#e0605a", d: "M12 3c1 4 5 5.500 5 10a5 5 0 0 1-10 0c0-2 1-3 2-4 .5 1.500 1 2 1.500 2C11 8 10.500 6 12 3z M5 21h14" }],
  [/Anarchy/, { color: "#e0b35a", d: "M12 3a4 4 0 1 0 0 8 4 4 0 0 0 0-8z M5 21c0-5 3-7.500 7-7.500s7 2.500 7 7.500" }],
  [/AzmeriSpirits/, { color: "#8fe0c8", d: "M12 21c-5 0-7-3-7-6 0-5 5-5 5-9 0-1-.5-2-1-3 4 1 6 4 6 7 1-.5 1.500-1 1.500-2 1.500 2 2.500 4 2.500 7 0 4-3 6-7 6z M10 15h.01 M14 15h.01" }],
  [/Blood/, { color: "#e04848", d: "M12 3c4 5 6 8 6 11a6 6 0 0 1-12 0c0-3 2-6 6-11z M9 15a3 3 0 0 0 3 3" }],
  [/^Boss/, { color: "#f0c050", d: "M4 18h16 M4 18 3 7l5 4 4-6 4 6 5-4-1 11" }],
  [/CityBiome/, { color: "#cdb58a", d: "M4 21V9l4-3v15 M8 21V3h8v18 M16 21v-9l4 2v7 M3 21h18 M11 7h2 M11 11h2 M11 15h2" }],
  [/Essence/, { color: "#a9b4ff", d: "M12 2 7 9l5 13 5-13z M7 9h10 M4 13l3 6 M20 13l-3 6" }],
  [/DesertBiome/, { color: "#eec268", d: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8z M12 2v3 M12 19v3 M2 12h3 M19 12h3 M5 5l2 2 M17 17l2 2 M19 5l-2 2 M7 17l-2 2" }],
  [/ForestBiome/, { color: "#77c274", d: "M12 3 7 10h3l-4 6h12l-4-6h3z M12 16v5" }],
  [/GrassBiome/, { color: "#b1d66a", d: "M12 21V10 M12 10c0-4-3-6-7-6 0 4 3 6 7 6z M12 14c0-3 3-5 7-5 0 4-3 5-7 5z" }],
  [/MountainBiome/, { color: "#b9bcc4", d: "M2 20 9 6l4 8 2-4 7 10z M7 10l2 2 2-2" }],
  [/SwampBiome/, { color: "#8fa86a", d: "M3 18c2-1.500 4-1.500 6 0s4 1.500 6 0 4-1.500 6 0 M8 14V5 M8 5c-1.500 1-1.500 4 0 5 M14 14V8 M14 8c1.500 1 1.500 3 0 4" }],
  [/WaterBiome/, { color: "#5fb4e6", d: "M3 8c2-2 4-2 6 0s4 2 6 0 4-2 6 0 M3 13c2-2 4-2 6 0s4 2 6 0 4-2 6 0 M3 18c2-2 4-2 6 0s4 2 6 0 4-2 6 0" }],
  [/Item(Quantity|and)/, { color: "#f0c050", d: "M9 4a5 5 0 1 0 0 10A5 5 0 0 0 9 4z M15.500 10.200a5 5 0 1 1-5.300 7.800" }],
  [/MapDuplication|Kirac/, { color: "#d8c49a", d: "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z M9 4v14 M15 6v14" }],
  [/ModifierTier|GemlingSkills/, { color: "#b9a4f0", d: "M12 20V5 M6 11l6-6 6 6 M7 20h10" }],
  [/RareMonsters/, { color: "#f0e06a", d: "M12 3a8 8 0 0 0-5 14.200V20h10v-2.800A8 8 0 0 0 12 3z M9 11.500v.5 M15 11.500v.5 M12 20v-2.500" }],
  [/Shrines/, { color: "#8fd0f0", d: "M4 21h16 M6 21V10 M18 21V10 M3 10l9-6 9 6z M12 21v-7" }],
  [/StoneCircles/, { color: "#a8b8a8", d: "M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16z M12 9v6 M9 10l6 4 M15 10l-6 4" }],
  [/Strongbox/, { color: "#d8a45a", d: "M4 10h16v9H4z M4 10a8 5 0 0 1 16 0 M12 12v3 M10 12h4" }],
  [/^MasteryBlank$/, { color: "#8a7340", d: "" }],
];
const OTHER: Glyph = { color: "#e6c35c", d: "M12 3l2.700 6 6.300.6-4.800 4.300 1.500 6.400L12 17l-5.700 3.300 1.500-6.400L3 9.600 9.300 9z" };

export const glyphOf = (icon: string): Glyph => {
  const name = icon.split("/").pop()!.replace(/\.\w+$/, "");
  return GLYPHS.find(([re]) => re.test(name))?.[1] ?? OTHER;
};

/** Vẽ mọi ký hiệu vào một ảnh chung, `cell` px mỗi ô. Trả vị trí từng icon. */
export function drawGlyphs(icons: string[], cell: number): { img: HTMLCanvasElement; at: Map<string, { x: number; y: number; w: number; h: number }> } {
  const cols = Math.ceil(Math.sqrt(icons.length)) || 1;
  const img = document.createElement("canvas");
  img.width = cols * cell;
  img.height = Math.max(1, Math.ceil(icons.length / cols)) * cell;
  const at = new Map<string, { x: number; y: number; w: number; h: number }>();
  const ctx = img.getContext("2d");
  icons.forEach((icon, i) => {
    const x = (i % cols) * cell, y = Math.floor(i / cols) * cell;
    at.set(icon, { x, y, w: cell, h: cell });
    if (!ctx) return;
    const g = glyphOf(icon);
    ctx.save();
    ctx.translate(x, y);
    ctx.fillStyle = "#17140f";
    ctx.fillRect(0, 0, cell, cell);
    ctx.scale(cell / 34, cell / 34); // chừa mép: khung node là hình tròn
    ctx.translate(5, 5);
    ctx.strokeStyle = g.color;
    ctx.lineWidth = 1.8;
    ctx.lineCap = ctx.lineJoin = "round";
    ctx.stroke(new Path2D(g.d));
    ctx.restore();
  });
  return { img, at };
}
