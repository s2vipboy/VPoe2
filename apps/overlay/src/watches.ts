// Danh sách theo dõi giá, dùng chung cho bảng Chợ → Theo dõi giá và nút Theo dõi ở Kiểm giá. Chỉ gọi chợ khi bấm, mỗi lần một món.
import { reactive } from "vue";
import { api, type Watch } from "./api";

export function useWatches() {
  const s = reactive({
    list: null as Watch[] | null,
    /** id đang xem lại giá */
    busy: null as string | null,
    /** id đang hỏi "xoá thật không" */
    confirming: null as string | null,
    err: null as string | null,
    async run(f: () => Promise<void>) {
      s.err = null;
      try {
        await f();
      } catch (e) {
        s.err = String(e);
      }
    },
    load: () => s.run(async () => { s.list = await api.watchList(); }),
    async refresh(w: Watch) {
      if (s.busy) return;
      s.busy = w.id;
      await s.run(async () => {
        const next = await api.watchRefresh(w.id);
        s.list = (s.list ?? []).map((x) => (x.id === next.id ? next : x));
      });
      s.busy = null;
    },
    /** Tên trống thì trả lại tên cũ. */
    rename(w: Watch, e: Event) {
      const el = e.target as HTMLInputElement;
      const label = el.value.trim();
      if (!label || label === w.label) {
        el.value = w.label;
        return;
      }
      void s.run(async () => { s.list = await api.watchRename(w.id, label); });
    },
    remove(w: Watch) {
      s.confirming = null;
      void s.run(async () => { s.list = await api.watchRemove(w.id); });
    },
  });
  return s;
}
export const lastPoint = (w: Watch) => w.history[w.history.length - 1];
