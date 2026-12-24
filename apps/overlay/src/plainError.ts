// Đổi lỗi kỹ thuật của backend thành câu người chơi hiểu; không nhận ra thì giữ nguyên chuỗi.
const DATA = "Cài đặt → Dữ liệu & sự cố";
const RULES: [RegExp, string][] = [
  [/\[NOT-FOUND\]|pob2 not found/, `Chưa cài pob2 nên chưa tính được DPS và EHP. Vào ${DATA}, bấm Cập nhật tất cả.`],
  [/\[RED_TEXT_GATE_REQUIRED\]/, "Build có hiệu ứng pob2 chưa mô phỏng, cần bạn xác nhận trước khi tính."],
  [/\[TIMEOUT\]|pob2 timed out/, "pob2 tính quá lâu. Thử lại."],
  [/\[ENGINE\]|pob2 engine failure/, `pob2 gặp lỗi. Thử lại; vẫn lỗi thì xem ${DATA}.`],
  [/không (đọc được|thấy) plan\.json|plan\.json (hỏng|thiếu|không phải)|không thấy file pobXml/i, "Thư mục build này thiếu file hoặc file hỏng. Chọn build khác."],
];

export function plainError(e: unknown): string {
  const s = String(e);
  const rule = RULES.find(([re]) => re.test(s));
  if (rule) return rule[1];
  // Các mã POE2-… còn lại: giữ câu lỗi, bỏ phần "(hint: …)", đưa mã xuống cuối.
  const code = /\[(POE2-[A-Z0-9-]+)\]|pob2 (POE2-[A-Z0-9-]+):/.exec(s);
  const id = code?.[1] ?? code?.[2];
  if (!id) return s;
  const text = s
    .replace(/\s*\(hint: [\s\S]*\)\s*$/, "")
    .replace(new RegExp(`\\[${id}\\]\\s*|pob2 ${id}:\\s*`, "g"), "")
    .trim();
  return text ? `${text} (${id})` : id;
}
