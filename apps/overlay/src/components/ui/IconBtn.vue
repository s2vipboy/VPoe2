<script setup lang="ts">
import Icon, { type IconName } from "../icons/Icon.vue";
import Tip from "./Tip.vue";
defineProps<{ icon: IconName; tip: string; disabled?: boolean }>();
defineEmits<{ (e: "click", ev: MouseEvent): void }>();
</script>

<template>
  <Tip :text="tip">
    <button class="ibtn" type="button" :disabled="disabled" :aria-label="tip" @click="$emit('click', $event)">
      <Icon :name="icon" :size="16" />
    </button>
  </Tip>
</template>

<style scoped>
.ibtn {
  display: inline-flex; align-items: center; justify-content: center; width: var(--ctl); height: var(--ctl); padding: 0;
  min-width: 0;
}
</style>
