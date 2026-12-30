<script setup lang="ts">
// Có gì mới: hiện một lần sau khi lên bản mới, ở đầu cửa sổ chính. Người mới cài thì không cần (App đánh dấu khi xong cài đặt).
import { ref } from "vue";
import { goTo, type Page } from "../../nav";
import { markNews, NEWS_VERSION, newsSeen } from "../../whatsNew";

const open = ref(!newsSeen());
const lines: { b: string; t: string; to?: Page; go?: string }[] = [
  { b: "Bây giờ", t: "gom cả nhân vật vào một trang: chỉ số, đồ, kháng, skill và passive. Trang Build cùng bố cục cho mục tiêu.", to: "now:here", go: "Mở Bây giờ" },
  { b: "Cây passive", t: "so build với nhân vật: điểm nào cần cộng, cần bỏ, hay đang ở sai Weapon Set.", to: "build:tree", go: "Mở cây" },
  { b: "Alt+E", t: "tìm theo số socket, và không còn lỗi 400 với món có nhiều dòng." },
  { b: "Currency", t: "là bảng giá mới. Tìm theo hiệu ứng nằm ở tab bên cạnh.", to: "gear:currency", go: "Mở bảng giá" },
  { b: "Item filter", t: "luôn lưu tên VPoe2. Cài lại một lần rồi chọn VPoe2 trong Options → Item Filter của game.", to: "gear:filter", go: "Mở Filter" },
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
