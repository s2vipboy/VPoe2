<script setup lang="ts">
// Logo VPoe2 cỡ nhỏ: viên ngọc vàng khoét chữ V. Bản gốc ở src-tauri/icons/source.
withDefaults(defineProps<{ size?: number }>(), { size: 20 });
</script>

<template>
  <svg :width="size" :height="size" viewBox="0 0 512 512" aria-hidden="true">
    <path d="M256 4 508 256 256 508 4 256z" fill="#e0a63d" />
    <path d="M256 4 4 256h126z" fill="#f6cd74" />
    <path d="M4 256 256 508 130 256z" fill="#c98a24" />
    <path d="M508 256 256 508 382 256z" fill="#b4781b" />
    <path d="M118 146h92l46 146 46-146h92L300 404h-88z" fill="#1b1a18" />
  </svg>
</template>
