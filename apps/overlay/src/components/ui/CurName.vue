<script setup lang="ts">
// Tên currency kèm icon, cho các bước craft. "A + B" thì mỗi tên một icon; tên không có hình thì chỉ hiện chữ.
import { computed } from "vue";
import { currencyIcon } from "../../currencyIcons";
import ItemIcon from "./ItemIcon.vue";

const props = withDefaults(defineProps<{ name: string; size?: number }>(), { size: 24 });
const parts = computed(() => props.name.split(" + ").map((n) => ({ name: n, icon: currencyIcon(n) })));
</script>

<template>
  <span class="cur-name"><template v-for="(p, i) in parts" :key="i"><template v-if="i"> + </template><ItemIcon v-if="p.icon" class="ci" :src="p.icon" :size="size" />{{ p.name }}</template></span>
</template>

<style scoped>
.ci { vertical-align: middle; margin-right: var(--s1); }
</style>
