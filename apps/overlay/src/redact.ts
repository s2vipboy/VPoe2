// Thông tin chẩn đoán để dán cho người khác: bỏ tên người dùng Windows trong đường dẫn.
/** `C:\Users\ten\…` → `C:\Users\…\…`, cả dạng `\\` trong JSON và `/`. */
export const redact = (s: string): string => s.replace(/([A-Za-z]:(?:\\+|\/)Users(?:\\+|\/))[^\\/"\r\n]+/gi, "$1…");
