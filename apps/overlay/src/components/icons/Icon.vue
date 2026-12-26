<script setup lang="ts">
import { computed } from "vue";

export type IconName =
  | "home" | "sword" | "map" | "chest" | "hammer" | "search" | "gear"
  | "market" | "pin" | "close" | "minus" | "refresh"
  | "copy" | "plus" | "save" | "external" | "paste" | "check" | "chevron-down" | "chevron-right" | "chevron-left" | "trash" | "info" | "folder"
  | "eye" | "lock" | "unlock" | "tree" | "atlas" | "skull" | "trade" | "coins" | "quest" | "grip" | "collapse" | "expand"
  | "chevron-up" | "rotate" | "keyboard" | "warning" | "clock" | "bolt" | "tag" | "gem" | "bar" | "text"
  | "invite" | "kick" | "handshake" | "hourglass" | "sold-out" | "reply" | "home-go" | "repeat" | "door-exit" | "logout" | "eye-off" | "ask" | "language" | "exchange" | "dots";

const props = withDefaults(defineProps<{ name: IconName; size?: number; stroke?: number }>(), { size: 18, stroke: 1.8 });

// Mỗi icon: các path nét (mặc định 1.8) trên lưới 24x24, không tô.
const PATHS: Record<IconName, string[]> = {
  home: ["M3 11 12 3l9 8", "M5 10v10h5v-6h4v6h5V10"],
  sword: ["M14.5 4.5 20 4l-.5 5.5L9 20l-5-5z", "M3 21l3-3", "M7 13l4 4"],
  map: ["M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z", "M9 4v14", "M15 6v14"],
  chest: ["M4 10h16v9H4z", "M4 10a8 5 0 0 1 16 0", "M12 12v3", "M10 12h4"],
  hammer: ["M14 4l6 6-3 3-6-6z", "M12 9 4 17l3 3 8-8"],
  search: ["M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13z", "M15.5 15.5 21 21"],
  gear: ["M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z", "M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"],
  pin: ["M9 3h6l-1 6 3 3H7l3-3z", "M12 12v9"],
  close: ["M6 6l12 12", "M18 6 6 18"],
  minus: ["M6 12h12"],
  market: ["M12 4v15", "M8 19h8", "M5 7h14", "M5 7l-2.5 6a2.5 2 0 0 0 5 0z", "M19 7l-2.5 6a2.5 2 0 0 0 5 0z"],
  refresh: ["M20 11a8 8 0 1 0-2.3 6", "M20 4v7h-7"],
  copy: ["M9 9h11v11H9z", "M5 15H4V4h11v1"],
  plus: ["M12 5v14", "M5 12h14"],
  save: ["M5 4h11l3 3v13H5z", "M8 4v5h7V4", "M8 20v-6h8v6"],
  external: ["M14 4h6v6", "M20 4l-9 9", "M18 14v6H4V6h6"],
  paste: ["M8 4h8v3H8z", "M8 5H5v16h14V5h-3", "M9 13h6M9 17h4"],
  check: ["M5 12l5 5L20 7"],
  "chevron-down": ["M6 9l6 6 6-6"],
  "chevron-right": ["M9 6l6 6-6 6"],
  "chevron-left": ["M15 6l-6 6 6 6"],
  trash: ["M4 7h16", "M9 7V4h6v3", "M6 7l1 13h10l1-13"],
  folder: ["M3 6h6l2 2h10v11H3z"],
  info: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M12 11v6", "M12 7.5v.5"],
  eye: ["M2.5 12C5 7.5 8.3 5.5 12 5.5s7 2 9.5 6.5c-2.5 4.5-5.8 6.5-9.5 6.5s-7-2-9.5-6.5z", "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z"],
  lock: ["M6 11h12v9H6z", "M8.5 11V8a3.5 3.5 0 0 1 7 0v3"],
  unlock: ["M6 11h12v9H6z", "M8.5 11V8a3.5 3.5 0 0 1 6.8-1.2"],
  tree: ["M12 3.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4z", "M6 16.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4z", "M18 16.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4z", "M12 7.5V12M12 12l-5 4.8M12 12l5 4.8"],
  atlas: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M3 12h18", "M12 3c3 2.5 3 15.5 0 18M12 3c-3 2.5-3 15.5 0 18"],
  skull: ["M12 3a8 8 0 0 0-5 14.2V20h10v-2.8A8 8 0 0 0 12 3z", "M9 11.5v.5M15 11.5v.5", "M10.5 20v-2.5M13.5 20v-2.5"],
  trade: ["M4 8h15", "M15 4l4 4-4 4", "M20 16H5", "M9 12l-4 4 4 4"],
  coins: ["M9 4a5 5 0 1 0 0 10A5 5 0 0 0 9 4z", "M15.5 10.2a5 5 0 1 1-5.3 7.8"],
  quest: ["M6 3h12v18l-6-4-6 4z", "M12 7v4", "M12 13.5v.2"],
  grip: ["M9 6h.01M9 12h.01M9 18h.01M15 6h.01M15 12h.01M15 18h.01"],
  collapse: ["M5 5h14", "M7 16l5-5 5 5"],
  expand: ["M5 5h14", "M7 11l5 5 5-5"],
  "chevron-up": ["M6 15l6-6 6 6"],
  rotate: ["M4 12a8 8 0 0 1 14-5.3", "M18 3v4h-4", "M20 12a8 8 0 0 1-14 5.3", "M6 21v-4h4"],
  keyboard: ["M3 6h18v12H3z", "M7 10h.01M11 10h.01M15 10h.01M17 10h.01M7 14h10"],
  warning: ["M12 4 2.5 20h19z", "M12 10v4.5", "M12 17.3v.2"],
  clock: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M12 7v5l3 2"],
  bolt: ["M13 3 5 13.5h6L10.5 21 19 10.5h-6z"],
  tag: ["M4 4h8l8 8-8 8-8-8z", "M8.5 8.5h.01"],
  gem: ["M7 4h10l4 5-9 11L3 9z", "M3 9h18", "M9 9l3 11 3-11"],
  bar: ["M8 3h8v18H8z", "M8 9h8M8 15h8"],
  text: ["M5 6h14", "M12 6v13", "M9 19h6"],
  // Tabler Icons (MIT, © Paweł Kuna), lấy qua Iconify.
  invite: ["M8 7a4 4 0 1 0 8 0a4 4 0 0 0-8 0m8 12h6m-3-3v6M6 21v-2a4 4 0 0 1 4-4h4"],
  kick: ["M8 7a4 4 0 1 0 8 0a4 4 0 0 0-8 0M6 21v-2a4 4 0 0 1 4-4h3.5m8.5 7l-5-5m0 5l5-5"],
  handshake: ["M19.5 12.572L12 20l-7.5-7.428A5 5 0 1 1 12 6.006a5 5 0 1 1 7.5 6.572", "M12 6L8.707 9.293a1 1 0 0 0 0 1.414l.543.543c.69.69 1.81.69 2.5 0l1-1a3.18 3.18 0 0 1 4.5 0l2.25 2.25m-7 3l2 2M15 13l2 2"],
  hourglass: ["M6.5 7h11m-11 10h11M6 20v-2a6 6 0 1 1 12 0v2a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1", "M6 4v2a6 6 0 1 0 12 0V4a1 1 0 0 0-1-1H7a1 1 0 0 0-1 1"],
  "sold-out": ["M8.812 4.793L12 3l8 4.5V16m-2.282 1.784L12 21l-8-4.5v-9l2.223-1.25m8.32 4.32L20 7.5M12 12v9m0-9L4 7.5m12-2.25l-4.35 2.447M9.086 9.139L8 9.75M3 3l18 18"],
  reply: ["M18 4a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3h-5l-5 3v-3H6a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3z", "m11 8l-3 3l3 3m5-3H8"],
  "home-go": ["M9 21v-6a2 2 0 0 1 2-2h2c.247 0 .484.045.702.127", "M19 12h2l-9-9l-9 9h2v7a2 2 0 0 0 2 2h5m4 1l5-5m0 4.5V17h-4.5"],
  repeat: ["M4 12V9a3 3 0 0 1 3-3h13m-3-3l3 3l-3 3m3 3v3a3 3 0 0 1-3 3H4m3 3l-3-3l3-3"],
  "door-exit": ["M13 12v.01M3 21h18M5 21V5a2 2 0 0 1 2-2h7.5M17 13.5V21M14 7h7m-3-3l3 3l-3 3"],
  logout: ["M14 8V6a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h7a2 2 0 0 0 2-2v-2", "M9 12h12l-3-3m0 6l3-3"],
  "eye-off": ["M10.585 10.587a2 2 0 0 0 2.829 2.828", "M16.681 16.673A8.7 8.7 0 0 1 12 18q-5.4 0-9-6q1.908-3.18 4.32-4.674m2.86-1.146A9 9 0 0 1 12 6q5.4 0 9 6q-1 1.665-2.138 2.87M3 3l18 18"],
  ask: ["M8 9h8m-8 4h6m0 5h-1l-5 3v-3H6a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3h12a3 3 0 0 1 3 3v4.5M19 22v.01M19 19a2.003 2.003 0 0 0 .914-3.782a1.98 1.98 0 0 0-2.414.483"],
  language: ["M9 6.371C9 10.789 6.761 13 4 13m0-6.629h7", "M5 9c0 2.144 2.252 3.908 6 4m1 7l4-9l4 9m-.9-2h-6.2M6.694 3l.793.582"],
  exchange: ["M7 10h14l-4-4m0 8H3l4 4"],
  dots: ["M4 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0m7 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0m7 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0"],
};
const paths = computed(() => PATHS[props.name]);
</script>

<template>
  <svg
    :width="size" :height="size" viewBox="0 0 24 24" fill="none" stroke="currentColor"
      :stroke-width="stroke" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"
  >
    <path v-for="(d, i) in paths" :key="i" :d="d" />
  </svg>
</template>
