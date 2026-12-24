<script setup lang="ts" generic="T">
// Ô gõ có danh sách gợi ý: ↑↓ chọn, Enter lấy, Esc đóng. Không gọi mạng.
import { computed, nextTick, ref } from "vue";
import Icon from "../icons/Icon.vue";
import ItemIcon from "../ui/ItemIcon.vue";

export interface Option<V> { key: string; label: string; sub?: string | null; icon?: string | null; /** Hình món (`itemArt`). */ art?: string | null; head?: string; tip?: string | null; color?: string | null; value: V }
const props = defineProps<{ options: (q: string) => Option<T>[]; label: string; selected?: string; clearable?: boolean }>();
const emit = defineEmits<{ (e: "pick", v: T): void; (e: "clear"): void; (e: "enter"): void }>();

const q = ref<string | null>(null); // null = không đang gõ, hiện mục đã chọn
const open = ref(false);
/** -1 = chưa chọn dòng nào: Enter không tự lấy dòng đầu. */
const at = ref(-1);
const list = ref<HTMLElement | null>(null);
const shown = computed(() => (open.value ? props.options(q.value ?? "") : []));

function input(e: Event) {
  q.value = (e.target as HTMLInputElement).value;
  open.value = true;
  at.value = 0;
}
function close() {
  open.value = false;
  q.value = null;
  at.value = -1;
}
function choose(o: Option<T>) {
  emit("pick", o.value);
  close();
}
function move(d: number) {
  open.value = true;
  const n = shown.value.length;
  if (!n) return;
  at.value = at.value < 0 && d < 0 ? n - 1 : (at.value + d + n) % n;
  void nextTick(() => list.value?.querySelector(".on")?.scrollIntoView({ block: "nearest" }));
}
function onKey(e: KeyboardEvent) {
  if (e.isComposing) return;
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    move(e.key === "ArrowDown" ? 1 : -1);
  } else if (e.key === "Enter") {
    const o = shown.value[at.value];
    if (o) choose(o);
    else emit("enter");
  } else if (e.key === "Escape" && open.value) {
    e.preventDefault();
    close();
  }
}
</script>

<template>
  <div class="sg">
    <div class="box">
      <input
        type="text" :value="q ?? selected ?? ''" :placeholder="label" :aria-label="label" role="combobox" :aria-expanded="shown.length > 0"
        autocomplete="off" spellcheck="false" @input="input" @keydown="onKey" @focus="open = true" @click="open = true" @blur="close"
      />
      <button v-if="clearable && selected" type="button" class="ibtn" title="Xoá" aria-label="Xoá" @click="emit('clear'); close()">
        <Icon name="close" :size="14" />
      </button>
    </div>
    <div v-if="shown.length" ref="list" class="list" role="listbox">
      <template v-for="(o, i) in shown" :key="o.key">
        <div v-if="o.head && o.head !== shown[i - 1]?.head" class="head">{{ o.head }}</div>
        <!-- mousedown.prevent: giữ focus ở ô gõ để blur không đóng danh sách trước khi bấm. -->
        <button type="button" role="option" tabindex="-1" :aria-selected="i === at" :class="{ on: i === at }" :title="o.tip ?? undefined" @mousedown.prevent @click="choose(o)">
          <img v-if="o.icon" :src="o.icon" alt="" />
          <ItemIcon v-else-if="o.art !== undefined" :path="o.art" :size="32" />
          <span class="l"><span :style="{ color: o.color ?? undefined }">{{ o.label }}</span><span v-if="o.sub" class="s">{{ o.sub }}</span></span>
        </button>
      </template>
    </div>
    <div v-else-if="open && q" class="list none dim">Không thấy</div>
  </div>
</template>

<style scoped>
.sg { position: relative; }
.box { display: flex; gap: var(--s1); }
.box input { flex: 1; min-width: 0; min-height: var(--ctl); }
.list {
  position: absolute; left: 0; right: 0; top: 100%; z-index: 5; max-height: 260px; overflow-y: auto;
  background: var(--bg-solid); border: 1px solid var(--border); border-radius: var(--radius);
}
.list button { display: flex; align-items: center; gap: var(--s2); width: 100%; min-height: var(--ctl); border: 0; border-radius: 0; background: transparent; text-align: left; }
.list button.on, .list button:hover { background: var(--active); }
.list img { width: 20px; height: 20px; object-fit: contain; flex: none; }
.l { min-width: 0; overflow-wrap: anywhere; }
.s { display: block; font-size: var(--fs-s); color: var(--dim); }
.head { padding: var(--s1) var(--s2); font-size: var(--fs-s); color: var(--dim); border-bottom: 1px solid var(--border-faint); }
.none { padding: var(--s2); }
</style>
