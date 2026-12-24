<script setup lang="ts">
import { computed } from "vue";
import { gemColors, gemInfo } from "../../gems";
import { gemVi, tagTerms, term } from "../../terms";
import { gemIconUrl } from "../../gemIcons";

const props = withDefaults(defineProps<{ name: string; size?: number; support?: boolean }>(), { size: 28 });
const uid = Math.random().toString(36).slice(2, 8);

const info = computed(() => gemInfo(props.name));
const colors = computed(() => (info.value ? gemColors(info.value) : []));
const isSupport = computed(() => props.support ?? info.value?.support ?? false);
const persistent = computed(() => !!info.value?.persistent && !info.value.support);

const title = computed(() => {
  const i = info.value;
  const fmt = (t: { en: string; vi: string | null }) => (t.vi ? `${t.en} (${t.vi})` : t.en);
  const nm = gemVi(props.name);
  if (!i) return nm ? `${props.name} (${nm})` : props.name;
  const tags = tagTerms(i.tags).map(fmt).join(", ");
  return [nm ? `${props.name} (${nm})` : props.name, i.type ? fmt(term(i.type)) : "", tags, `Str ${i.str} / Dex ${i.dex} / Int ${i.int}`]
    .filter(Boolean)
    .join(" · ");
});

/** Ảnh icon thật (null khi chưa tải xong / lỗi → vẽ lục giác như cũ). */
const img = computed(() => gemIconUrl(info.value?.icon));

// Hệ toạ độ 0..32. Lục giác dựng đứng: đỉnh trên/dưới.
const HEX = "16,2 28,9 28,23 16,30 4,23 4,9";
const fillId = `gf-${uid}`;
const clipId = `gc-${uid}`;

// Dừng cứng theo số màu; chia chéo.
const stops = computed(() => {
  const n = colors.value.length;
  const out: { o: number; c: string }[] = [];
  colors.value.forEach((c, i) => {
    out.push({ o: i / n, c }, { o: (i + 1) / n, c });
  });
  return out;
});
</script>

<template>
  <svg :width="size" :height="size" viewBox="0 0 32 32" class="gem-icon" role="img">
    <title>{{ title }}</title>
    <defs>
      <linearGradient :id="fillId" x1="0" y1="0" x2="1" y2="1">
        <stop v-for="(s, i) in stops" :key="i" :offset="s.o" :stop-color="s.c" />
      </linearGradient>
      <linearGradient :id="fillId + 'g'" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stop-color="#fff" stop-opacity="0.45" />
        <stop offset="0.55" stop-color="#fff" stop-opacity="0" />
        <stop offset="1" stop-color="#000" stop-opacity="0.35" />
      </linearGradient>
      <clipPath :id="clipId"><polygon :points="HEX" /></clipPath>
    </defs>

    <!-- tên lạ -->
    <polygon v-if="!info" :points="HEX" fill="none" stroke="#777" stroke-width="1.5" stroke-dasharray="3 2" />

    <!-- ảnh thật: icon trong khung tròn (support) / lục giác (active), viền theo màu thuộc tính -->
    <template v-else-if="img && isSupport">
      <circle v-if="persistent" cx="16" cy="16" r="15.2" fill="none" stroke="var(--k-spirit, #c9a5ff)" stroke-width="1.2" />
      <clipPath :id="clipId + 'c'"><circle cx="16" cy="16" r="12.5" /></clipPath>
      <circle cx="16" cy="16" r="12.5" fill="#111" />
      <image :href="img" x="3.5" y="3.5" width="25" height="25" :clip-path="`url(#${clipId}c)`" preserveAspectRatio="xMidYMid slice" />
      <circle cx="16" cy="16" r="13.2" fill="none" :stroke="`url(#${fillId})`" stroke-width="1.6" />
    </template>
    <template v-else-if="img">
      <polygon
        v-if="persistent"
        points="16,0.5 30,8 30,24 16,31.5 2,24 2,8"
        fill="none"
        stroke="var(--k-spirit, #c9a5ff)"
        stroke-width="1.2"
      />
      <polygon :points="HEX" fill="#111" />
      <image :href="img" x="3" y="3" width="26" height="26" :clip-path="`url(#${clipId})`" preserveAspectRatio="xMidYMid slice" />
      <polygon :points="HEX" fill="none" :stroke="`url(#${fillId})`" stroke-width="1.6" stroke-linejoin="round" />
    </template>

    <template v-else-if="isSupport">
      <circle v-if="persistent" cx="16" cy="16" r="15" fill="none" stroke="var(--k-spirit, #c9a5ff)" stroke-width="1.5" />
      <circle cx="16" cy="16" r="11" :fill="`url(#${fillId})`" />
      <circle cx="16" cy="16" r="11" :fill="`url(#${fillId}g)`" />
      <circle cx="16" cy="16" r="11" fill="none" stroke="#1a1a1a" stroke-width="2.5" />
      <circle cx="16" cy="16" r="12.3" fill="none" stroke="#8a7a5a" stroke-width="0.8" />
    </template>

    <template v-else>
      <polygon
        v-if="persistent"
        points="16,0.5 30,8 30,24 16,31.5 2,24 2,8"
        fill="none"
        stroke="var(--k-spirit, #c9a5ff)"
        stroke-width="1.2"
      />
      <polygon :points="HEX" :fill="`url(#${fillId})`" />
      <g :clip-path="`url(#${clipId})`">
        <polygon points="16,2 28,9 16,16 4,9" fill="#fff" fill-opacity="0.28" />
        <polygon points="16,16 28,9 28,23 16,30" fill="#000" fill-opacity="0.22" />
      </g>
      <polygon :points="HEX" :fill="`url(#${fillId}g)`" />
      <polygon :points="HEX" fill="none" stroke="#1a1a1a" stroke-width="1.5" stroke-linejoin="round" />
      <path d="M4 9 16 16 28 9M16 16V30" fill="none" stroke="#000" stroke-opacity="0.45" stroke-width="0.8" />
    </template>
  </svg>
</template>

<style scoped>
.gem-icon { flex: none; vertical-align: middle; }
</style>
