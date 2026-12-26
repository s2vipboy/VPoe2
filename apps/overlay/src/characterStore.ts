import { computed, ref } from "vue";
import { api, type CharacterView } from "./api";

/** Nhân vật đang chơi, một bản cho mỗi cửa sổ. App nạp lại khi có `build-changed`. */
export const character = ref<CharacterView | null>(null);
/** Đã nạp cả nhân vật (có cây, gem), không phải mới thay vài ô đồ. */
export const whole = computed(() => (character.value && !character.value.worn ? character.value : null));

let seq = 0;
export async function loadCharacter() {
  const my = ++seq;
  const c = await api.characterView().catch(() => null);
  if (my === seq) character.value = c;
}
