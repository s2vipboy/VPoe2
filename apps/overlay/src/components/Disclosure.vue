<script setup lang="ts">
import { ref } from "vue";
import { api } from "../api";
import LangSwitch from "./settings/LangSwitch.vue";

defineProps<{ panicKey?: string }>();
const emit = defineEmits<{ (e: "accepted"): void }>();
const err = ref<string | null>(null);

async function accept() {
  try {
    await api.acceptDisclosure();
    emit("accepted");
  } catch (e) {
    err.value = String(e);
  }
}
</script>

<template>
  <div class="dis">
    <div class="top"><h2>Trước khi dùng</h2><LangSwitch /></div>
    <h3>App làm gì</h3>
    <ul>
      <li><b>Đọc món đồ:</b> mỗi lần bạn bấm phím, app gửi đúng 1 lần copy (<code>Ctrl+C</code>, hoặc <code>Ctrl+Alt+C</code> nếu bật Copy nâng cao) và đọc clipboard 1 lần, chỉ khi game đang ở trước.</li>
      <li><b>Client.txt:</b> chỉ đọc. Đọc khi bạn bấm; chỉ đọc liên tục phần mới thêm nếu bạn bật Tự theo dõi (tắt sẵn).</li>
      <li><b>ItemFilter:</b> khi bạn bấm cài hoặc bật tự cập nhật, ghi file filter vào thư mục Documents của game.</li>
      <li><b>Lệnh chat:</b> mỗi lần bạn bấm nút trade hoặc phím lệnh, app có thể gửi đúng 1 dòng chat vào game. Không bao giờ tự gửi. Tắt được trong Cài đặt → Game.</li>
    </ul>
    <h3>App không làm</h3>
    <ul>
      <li>Không đọc bộ nhớ game, không chèn code, không bắt gói mạng, không ghi vào thư mục cài game.</li>
      <li>Không tự gửi phím hay lệnh, không tự động hoá gameplay, không tự mua.</li>
      <li>Không đọc cookie hay phiên đăng nhập: cửa sổ Chợ là trang chính thức của GGG, bạn tự đăng nhập.</li>
      <li>Không gửi dữ liệu của bạn đi đâu: chỉ nằm trên máy.</li>
    </ul>
    <details>
      <summary>Khi nào app dùng mạng</summary>
      <ul>
        <li>Kiểm giá và Theo dõi giá: 1 lượt tìm + 1 lượt lấy tin tới API chợ GGG mỗi lần bấm (giữ kết quả 3 phút), không đăng nhập, theo giới hạn tần suất của GGG.</li>
        <li>Tạo build từ link: pob2 tải đúng build trong link bạn dán, một lượt mỗi lần bấm. Tên tài khoản và nhân vật không được lưu lại.</li>
        <li>Tỉ giá currency: khi cần quy đổi giá mà tỉ giá đã cũ hơn 1 giờ, 1 lượt tới poe.ninja.</li>
        <li>Kiểm giá món Unique: 1 lượt tới poe.ninja cho loại đồ đó (giữ 12 giờ), không gửi món đồ của bạn đi.</li>
        <li>Phôi craft, nút Giá mua sẵn: 1 lượt tìm + 1 lượt lấy tin trên chợ GGG mỗi lần bấm.</li>
        <li>Tìm đồ nâng cấp: mỗi lần bấm Tìm = 1 search + 1 fetch; chấm điểm chạy trong pob2 trên máy.</li>
        <li>Cập nhật giá Kho: poe.ninja (tối đa 4 lượt, cách nhau ≥ 2 giây); món không có thì tối đa 4 lượt tới chợ đổi currency của GGG.</li>
        <li>Cài item filter: tải filter NeverSink từ GitHub và giá từ poe.ninja (khoảng 21 lượt, cách nhau ≥ 2 giây, giữ 12 giờ). Đo giá một base: 1 lượt tìm + 1 lượt lấy tin trên chợ GGG.</li>
        <li>Dữ liệu game công khai từ ExileDB (tối đa 1 lần/ngày khi mở app, tắt được ở Cài đặt → Dữ liệu &amp; sự cố); icon gem từ repoe-fork lần đầu rồi lưu lại.</li>
        <li>Chỉ khi bạn bấm Cài pob2 hoặc Cập nhật tất cả: tải pob2 từ GitHub của pob4agents, hỏi GitHub xem VPoe2 có bản mới, hỏi repoe-fork số bản của game.</li>
      </ul>
    </details>
    <p>Phím {{ panicKey || "Ẩn tất cả" }} ẩn mọi cửa sổ và tắt các phím đọc dữ liệu; bấm lại để hiện. Nên để game ở Windowed Fullscreen.</p>
    <div class="row"><button class="primary" @click="accept">Tôi đã hiểu</button></div>
    <div v-if="err" class="error">{{ err }}</div>
  </div>
</template>

<style scoped>
.dis { max-width: 65ch; }
.top { display: flex; align-items: center; justify-content: space-between; gap: var(--s4); }
li { margin: var(--s1) 0; }
h3 { margin-top: var(--s4); }
</style>
