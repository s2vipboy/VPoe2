<script setup lang="ts">
// Có gì mới: hiện một lần sau khi lên bản mới, ở đầu cửa sổ chính. Người mới cài thì không cần (App đánh dấu khi xong cài đặt).
import { ref } from "vue";
import { goTo, type Page } from "../../nav";
import { markNews, NEWS_VERSION, newsSeen } from "../../whatsNew";

const open = ref(!newsSeen());
const lines: { b: string; t: string; to?: Page; go?: string }[] = [
  { b: "Alt+E", t: "gọn hơn. Bấm một dòng chỉ số để tìm theo dòng đó, mỗi tin ghi hơn và kém món của bạn mấy dòng. Alt+D đã gộp vào đây." },
  { b: "Kiểm giá", t: "mở cạnh Inventory và không làm game mất tiêu điểm. Bấm vào game hoặc Esc thì tự đóng. Muốn như cũ thì tắt trong Cài đặt.", to: "settings:general", go: "Mở Cài đặt" },
  { b: "Craft", t: "đi từng bước trên bản sao của món, có tỉ lệ ước tính và giá từng orb.", to: "gear:craft", go: "Mở Craft" },
  { b: "Endgame", t: "tự hiện đúng phần cho Trial, boss hay map bạn đang đứng." },
  { b: "Nâng cấp", t: "đo từng ô bằng pob2 để biết nên nâng ô nào trước.", to: "build:upgrade", go: "Mở Nâng cấp" },
  { b: "Tìm giá", t: "sửa lỗi ra quá ít tin với đồ có DPS, Armour, Evasion hoặc Energy Shield." },
];
function close() {
  markNews();
  open.value = false;
}
</script>

<template>
  <section v-if="open" class="pane wn" aria-label="Có gì mới">
    <div class="hd"><h2>Có gì mới ở {{ NEWS_VERSION }}</h2><button type="button" @click="close">Đóng</button></div>
    <ul>
      <li v-for="l in lines" :key="l.b"><b>{{ l.b }}</b> {{ l.t }} <button v-if="l.to" type="button" class="lk" @click="goTo(l.to)">{{ l.go }}</button></li>
    </ul>
  </section>
</template>

<style scoped>
.wn { margin-bottom: var(--s3); }
.hd { display: flex; align-items: center; justify-content: space-between; gap: var(--s3); }
ul { margin: var(--s2) 0 0; padding-left: var(--s4); }
li + li { margin-top: var(--s1); }
</style>
