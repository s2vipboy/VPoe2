<script setup lang="ts">
// Hình món. Chỉ tải khi đã hiện ra một lúc, để gõ tìm nhanh không kéo theo hàng loạt lượt tải.
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { gemIconUrl } from "../../gemIcons";

/** `src`: địa chỉ hình có sẵn; `path`: đường dẫn từ `itemArt`; `fill`: cỡ do nơi gọi đặt bằng CSS. */
const props = withDefaults(defineProps<{ src?: string | null; path?: string | null; size?: number; fill?: boolean }>(), { size: 32 });
const box = ref<HTMLElement | null>(null);
const ready = ref(false);
const broken = ref(false);
watch(() => [props.src, props.path], () => (broken.value = false));
let timer = 0;
let io: IntersectionObserver | null = null;
onMounted(() => {
  io = new IntersectionObserver(([e]) => {
    window.clearTimeout(timer);
    if (!e.isIntersecting) return;
    timer = window.setTimeout(() => { ready.value = true; io?.disconnect(); }, 200);
  });
  if (box.value) io.observe(box.value);
});
onBeforeUnmount(() => {
  window.clearTimeout(timer);
  io?.disconnect();
});
const url = () => (ready.value ? props.src || gemIconUrl(props.path) : null);
</script>

<template>
  <span ref="box" class="ii" :style="fill ? undefined : { width: size + 'px', height: size + 'px' }">
    <img v-if="url() && !broken" :src="url()!" alt="" @error="broken = true" />
  </span>
</template>

<style scoped>
.ii { flex: none; display: inline-flex; align-items: center; justify-content: center; }
.ii img { max-width: 100%; max-height: 100%; object-fit: contain; }
</style>
