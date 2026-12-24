// Dữ liệu tab Build gửi sang cửa sổ Cây khi bấm một mốc level (spec 24 D).
import type { TreeSpec } from "../api";

export interface MilestoneView {
  level: number;
  /** cây ở mốc đó (nodes của mốc) */
  spec: TreeSpec;
  /** id node mới so với mốc trước, để tô sáng */
  added: number[];
}

/** Sự kiện gửi tới webview "tree" (payload MilestoneView, hoặc null = về cây build). */
export const MILESTONE_EVENT = "tree-milestone";
/** Bản lưu localStorage (chung origin giữa các webview): cửa sổ Cây đọc khi mở, phòng sự kiện tới trước khi nghe. */
export const MILESTONE_KEY = "tree.milestone";
