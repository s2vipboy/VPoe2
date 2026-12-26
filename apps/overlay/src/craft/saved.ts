// Craft đã lưu (spec 39 K4): nằm trong localStorage của app, chỉ trên máy này.
import type { ParsedItem } from "../api";
import type { BItem, BStep } from "./bench";

export interface SavedCraft { id: string; name: string; item: BItem; steps: BStep[]; past: BItem[]; at: number }
const KEY = "craft.saved";
export function readSaved(): SavedCraft[] {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(v) ? v : [];
  } catch {
    return [];
  }
}
export const writeSaved = (list: SavedCraft[]) => localStorage.setItem(KEY, JSON.stringify(list));

// Cửa sổ Kiểm giá gửi món sang trang Craft: hai cửa sổ chung localStorage, cửa sổ kia nhận sự kiện `storage`.
export const HANDOFF = "craft.open";
export const handOver = (text: string, item: ParsedItem) => localStorage.setItem(HANDOFF, JSON.stringify({ text, item, at: Date.now() }));
export function takeOver(): { text: string; item: ParsedItem } | null {
  const v = localStorage.getItem(HANDOFF);
  localStorage.removeItem(HANDOFF);
  try {
    return v ? JSON.parse(v) : null;
  } catch {
    return null;
  }
}
