// Chiều cao cửa sổ vừa đúng nội dung (bảng trong game và Kiểm giá). Test: test/fit-height.test.mjs.

/** Các số đo phần tử là px của trang (đã chia zoom); `availHeight`, `screenY` và kết quả là px cửa sổ. */
export interface FitInput {
  /** Chiều cao cả khung và của vùng cuộn: hiệu của chúng là tiêu đề, chân, viền. */
  shell: number;
  body: number;
  content: number;
  /** Đệm trên + dưới của vùng cuộn. */
  pad: number;
  zoom: number;
  availHeight: number;
  screenY: number;
  /** Cao tối đa, tính theo phần của màn hình. */
  share: number;
  min: number;
}

export function wantHeight(x: FitInput): number {
  const want = Math.ceil((x.shell - x.body + x.content + x.pad) * x.zoom);
  const room = Math.min(x.availHeight * x.share, x.availHeight - Math.max(0, x.screenY) - 8);
  return Math.max(x.min, Math.min(want, Math.max(200, Math.floor(room))));
}

/** Zoom do `applyPrefs` đặt (Cài đặt → Cỡ chữ). */
export const pageZoom = () => Number(document.documentElement.style.getPropertyValue("zoom")) || 1;
