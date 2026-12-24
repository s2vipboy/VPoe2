<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { api, type HotkeyAction } from "../../api";
import KeyButton from "../ui/KeyButton.vue";
import Row from "../ui/Row.vue";
import IconBtn from "../ui/IconBtn.vue";

const emit = defineEmits<{ (e: "refresh"): void }>();
const actions = ref<HotkeyAction[]>([]);
/** Lỗi của lần đổi gần nhất, hiện ngay ở dòng đó ("*" = cả trang). */
const rowErr = ref<{ id: string; msg: string } | null>(null);
const groups = computed(() => [...new Set(actions.value.map((a) => a.group))]);

async function apply(id: string, call: () => Promise<HotkeyAction[]>) {
  rowErr.value = null;
  try {
    actions.value = await call();
    emit("refresh");
  } catch (e) {
    rowErr.value = { id, msg: String(e) };
  }
}
onMounted(() => apply("*", api.hotkeyActions));
</script>

<template>
  <div>
    <p class="dim">Bấm vào phím để ghi phím mới, lưu ngay. Backspace bỏ gán, Esc huỷ. Đừng trùng phím của game.</p>
    <section v-for="g in groups" :key="g">
      <h3>{{ g }}</h3>
      <template v-for="a in actions.filter((x) => x.group === g)" :key="a.id">
        <Row :label="a.label" :hint="a.alwaysOn ? 'Chạy cả khi đang ở ngoài game' : undefined">
          <KeyButton
            :value="a.key" :label="a.label" @record="apply(a.id, () => api.setHotkey(a.id, $event))"
            @invalid="rowErr = { id: a.id, msg: $event }"
          />
          <IconBtn icon="refresh" :tip="`Về mặc định: ${a.default || 'chưa gán'}`" :disabled="a.key === a.default" @click="apply(a.id, () => api.setHotkey(a.id, a.default))" />
        </Row>
        <div v-if="rowErr?.id === a.id" class="error" role="alert">{{ rowErr.msg }}</div>
        <div v-else-if="a.error" class="error">{{ a.error }}</div>
      </template>
    </section>
    <div v-if="rowErr?.id === '*'" class="error" role="alert">{{ rowErr.msg }}</div>
    <div class="row"><button @click="apply('*', api.resetHotkeys)">Đưa tất cả về mặc định</button></div>
  </div>
</template>
