// Cây nhân vật đang cộng: bản đã nạp, cập nhật theo điểm vừa cộng và hoàn trong Client.txt.
import { computed, shallowRef, watch, type Ref } from "vue";
import type { LogSnapshot } from "./api";
import { whole } from "./characterStore";
import { changesSince, currentTree, type MyTree } from "./tree/compare";
import { loadTreeJson, type TreeJson } from "./tree/treeData";

export function useMyTree(snapshot: Ref<LogSnapshot | null>) {
  const tree = shallowRef<TreeJson | null>(null);
  watch(whole, async (c) => { if (c?.tree && !tree.value) tree.value = await loadTreeJson().catch(() => null); }, { immediate: true });
  // Log đổi mỗi lần qua vùng: chỉ tính lại khi node cộng hay hoàn thật sự đổi.
  const log = computed(() => {
    const c = whole.value, s = snapshot.value?.state;
    // Log của nhân vật khác (khác class) thì bỏ qua.
    const same = !s?.charClass || (!c?.class && !c?.ascendancy) || s.charClass === c?.class || s.charClass === c?.ascendancy;
    return same && s && c ? JSON.stringify(changesSince(s.passiveLast, c.loadedAt)) : "[]";
  });
  return computed<MyTree | null>(() => {
    const mine = whole.value?.tree;
    if (!mine) return null;
    return tree.value ? currentTree(tree.value, mine, JSON.parse(log.value)) : mine;
  });
}
