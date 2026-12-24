import { ref } from "vue";
import { api, type StatSheet } from "./api";

/** Số đo pob2 của build đang mở, một bản cho mỗi cửa sổ. Chỉ ghi qua hai hàm dưới để không sót số của build cũ. */
export const sheet = ref<StatSheet | null>(null);
/** Tăng mỗi lần đổi build hoặc nạp/xoá đồ thật (thư mục build có thể vẫn như cũ). Cửa sổ chính dùng để bỏ kết quả cũ. */
export const buildRev = ref(0);
let seq = 0;

/** Lấy số đã lưu của build hiện tại (backend trả null nếu số lưu thuộc build khác). */
export async function loadSheet() {
  const my = ++seq;
  const s = await api.getCachedStats().catch(() => null);
  if (my === seq) sheet.value = s;
}

/** Đo lại bằng pob2. Trong lúc đo mà đổi build thì bỏ kết quả, đọc lại số của build mới. */
export async function measureSheet() {
  const my = ++seq;
  const s = await api.measureBuild();
  if (my === seq) sheet.value = s;
  else await loadSheet();
}
