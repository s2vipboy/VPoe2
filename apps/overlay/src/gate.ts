// pob2 không tính khi build có hiệu ứng nó chưa mô phỏng, trừ khi người chơi xác nhận (red-text gate).
// Backend gửi lỗi `[RED_TEXT_GATE_REQUIRED] {"key","effects"}`; `ui/GateAsk.vue` hỏi rồi tính lại.
import { shallowRef } from "vue";

export interface Gate {
  key: string;
  effects: string[];
  /** Câu lỗi đang hiện cho người chơi: thẻ xác nhận chỉ hiện cạnh đúng câu này. */
  message: string;
}
export const gate = shallowRef<Gate | null>(null);

export function parseGate(e: unknown): Omit<Gate, "message"> | null {
  const m = /^\[RED_TEXT_GATE_REQUIRED\] (\{.*\})$/s.exec(String(e));
  if (!m) return null;
  try {
    const { key, effects } = JSON.parse(m[1]);
    return typeof key === "string" && Array.isArray(effects) ? { key, effects: effects.map(String) } : null;
  } catch {
    return null;
  }
}
