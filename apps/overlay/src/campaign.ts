// Dữ liệu + tra cứu lộ trình campaign (spec 07 §8). Dữ liệu ở data/campaign.json, chỉ ghi mục có nguồn.
import raw from "./data/campaign.json";
import type { LogState } from "./api";

export type RewardKind = "passive" | "spirit" | "resist" | "gem" | "ascendancy" | "other";
export interface Reward {
  kind: RewardKind;
  /** Tiếng Anh như trong game. */
  label: string;
  /** Giải thích tiếng Việt khi rê chuột. */
  vi?: string;
  /** Mô tả gốc tiếng Anh (từ PoB2). */
  en?: string;
  /** Nguồn xác nhận, vd "pob2". */
  src?: string;
}
export interface Area {
  id: string | null;
  name: string;
  level: number | null;
  town?: boolean;
  waypoint?: boolean;
  boss?: string | null;
  steps: string[];
  rewards: Reward[];
}
export interface Act {
  act: number;
  title: string;
  /** false = dữ liệu 1.0 của act này chưa đủ (hiện băng cảnh báo). */
  complete: boolean;
  areas: Area[];
}
export interface CampaignData {
  version: number;
  patch: string;
  sources: string[];
  acts: Act[];
  xpFormula: { text: string; confirmed: boolean };
}

export const campaign = raw as CampaignData;

/** Nhãn thưởng gọn cho bảng: bỏ chữ thừa, thưởng "Choose 1" chỉ nói chọn mấy. Chữ đủ nằm ở tooltip và phần mở ra. */
export function shortReward(label: string): string {
  if (label.startsWith("Choose 1:")) return `Choose 1 of ${label.split(" / ").length}`;
  return label.replace(/ Skill Points?$/, "").replace(/^(\+\d+%?) to (maximum )?/, "$1 ");
}

export interface AreaRef {
  actIndex: number;
  areaIndex: number;
  act: Act;
  area: Area;
}

const norm = (s: string) => s.trim().toLowerCase().replace(/^the\s+/, "");

/** Tìm vùng hiện tại: theo mã vùng (areaCode) trước, rồi theo tên. */
export function findArea(state: Pick<LogState, "zone" | "areaCode"> | null | undefined): AreaRef | null {
  if (!state) return null;
  const code = state.areaCode?.trim();
  const name = state.zone ? norm(state.zone) : null;
  for (const [ai, act] of campaign.acts.entries()) {
    for (const [zi, area] of act.areas.entries()) {
      if (code && area.id && area.id.toLowerCase() === code.toLowerCase()) return { actIndex: ai, areaIndex: zi, act, area };
    }
  }
  if (!name) return null;
  for (const [ai, act] of campaign.acts.entries()) {
    for (const [zi, area] of act.areas.entries()) {
      if (norm(area.name) === name) return { actIndex: ai, areaIndex: zi, act, area };
    }
  }
  return null;
}

/** Vùng kế tiếp trong lộ trình (sang act sau nếu hết act). */
export function nextArea(ref: AreaRef | null): AreaRef | null {
  if (!ref) return null;
  const { actIndex, areaIndex } = ref;
  const act = campaign.acts[actIndex];
  if (areaIndex + 1 < act.areas.length) {
    return { actIndex, areaIndex: areaIndex + 1, act, area: act.areas[areaIndex + 1] };
  }
  const nextAct = campaign.acts[actIndex + 1];
  if (nextAct && nextAct.areas.length) return { actIndex: actIndex + 1, areaIndex: 0, act: nextAct, area: nextAct.areas[0] };
  return null;
}

const NOTE_KEY = "campaignNotes";
export function loadNotes(): Record<string, string> {
  try {
    return JSON.parse(localStorage.getItem(NOTE_KEY) ?? "{}");
  } catch {
    return {};
  }
}
export function saveNote(areaKey: string, text: string) {
  const all = loadNotes();
  if (text.trim()) all[areaKey] = text;
  else delete all[areaKey];
  localStorage.setItem(NOTE_KEY, JSON.stringify(all));
}
export const areaKey = (a: Area) => a.id ?? a.name;
