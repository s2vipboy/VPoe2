// Gõ chữ, mở danh sách chọn trong cửa sổ không giành focus của game: chỉ mượn focus khi người dùng bấm vào ô đó, xong thì trả lại.
import { api } from "./api";

const isText = (t: EventTarget | null): t is HTMLElement =>
  t instanceof HTMLTextAreaElement || (t instanceof HTMLInputElement && !["checkbox", "radio", "range", "button"].includes(t.type));
const takes = (t: EventTarget | null): t is HTMLElement => isText(t) || t instanceof HTMLSelectElement;

/** Gắn vào thẻ gốc bằng `v-on`; `textKey` để riêng cho cửa sổ chưa tự lo phím Esc. */
export function useKeyboardLoan() {
  let lent = false;
  const loan = {
    async mousedown(e: MouseEvent) {
      const el = e.target;
      if (!takes(el)) {
        // Bấm vào chỗ kéo cửa sổ thì trình duyệt không tự bỏ focus của ô đang gõ.
        if (lent && el instanceof Element && el.closest("[data-tauri-drag-region]")) (document.activeElement as HTMLElement | null)?.blur();
        return;
      }
      if (lent || e.button !== 0) return;
      lent = true;
      // Windows không mở danh sách chọn cho cửa sổ chưa có focus: lấy focus trước rồi mới mở.
      const list = el instanceof HTMLSelectElement && !el.disabled;
      if (list) e.preventDefault();
      await api.panelKeyboard(true).catch(() => {});
      el.focus();
      if (list) try { el.showPicker(); } catch { /* đã mở rồi */ }
    },
    focusout(e: FocusEvent) {
      if (!lent || takes(e.relatedTarget)) return;
      lent = false;
      api.panelKeyboard(false).catch(() => {});
    },
    change(e: Event) {
      if (lent && e.target instanceof HTMLSelectElement) e.target.blur();
    },
  };
  function textKey(e: KeyboardEvent) {
    if (lent && e.key === "Escape" && takes(e.target)) e.target.blur();
  }
  return { loan, textKey };
}
