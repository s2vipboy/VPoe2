import { ref } from "vue";
import { api, type StatSheet } from "./api";

/** Số đo pob2, một bản cho mỗi cửa sổ. Chỉ ghi qua hai hàm dưới để không sót số của build cũ. */
function store(goal: boolean) {
  const sheet = ref<StatSheet | null>(null);
  let seq = 0;
  /** Lấy số đã lưu (backend trả null nếu số lưu thuộc file khác). */
  async function load() {
    const my = ++seq;
    const s = await api.getCachedStats(goal).catch(() => null);
    if (my === seq) sheet.value = s;
  }
  /** Đo lại bằng pob2. Trong lúc đo mà đổi build thì bỏ kết quả, đọc lại số mới. */
  async function measure() {
    const my = ++seq;
    const s = await api.measureBuild(goal);
    if (my === seq) sheet.value = s;
    else await load();
  }
  /** Nút Đo ở nhiều chỗ dùng chung một trạng thái. */
  const busy = ref(false);
  const err = ref<string | null>(null);
  async function run() {
    if (busy.value) return;
    busy.value = true;
    err.value = null;
    try {
      await measure();
    } catch (e) {
      err.value = String(e);
    } finally {
      busy.value = false;
    }
  }
  return { sheet, busy, err, load, measure, run };
}

/** Nhân vật đang chơi (chưa có thì là build mẫu). */
export const nowStats = store(false);
/** Build mục tiêu, không bao giờ lẫn đồ thật. */
export const goalStats = store(true);
export const { sheet, load: loadSheet, measure: measureSheet } = nowStats;

/** Tăng mỗi lần đổi build hoặc nạp/xoá đồ thật (thư mục build có thể vẫn như cũ). Cửa sổ chính dùng để bỏ kết quả cũ. */
export const buildRev = ref(0);
