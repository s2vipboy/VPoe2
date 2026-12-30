// Quà nhiệm vụ (Venom Draught, Gembloom Skull…) nằm trong dữ liệu cây và trong nodes của PoB như node thường:
// không tốn điểm, không nối với gì, trong game không có trên cây.
import type { TreeJson } from "./treeData";

export function dropQuestNodes(tree: TreeJson): TreeJson {
  for (const [id, n] of Object.entries(tree.nodes)) if (n.id?.startsWith("QuestFlagReward")) delete tree.nodes[id];
  return tree;
}
