# VPoe2

[English](README.md) · **Tiếng Việt**

Overlay trong game cho **Path of Exile 2**: kiểm món đồ theo đúng build của bạn, xem giá, trả lời khách trade, và xem hướng dẫn nhiệm vụ, passive, endgame mà không phải rời game.

[**Tải bản mới nhất**](../../releases/latest) · Windows 10/11 · miễn phí, mã nguồn mở

<p>
  <img src="docs/images/price-vi.png" width="300" alt="Cửa sổ Kiểm giá: kết luận, mod nên săn và tác động lên build">
  <img src="docs/images/trade-vi.png" width="340" alt="Bảng Trade, mỗi khách một thẻ">
</p>
<p><img src="docs/images/main-vi.png" width="640" alt="Cửa sổ chính: DPS, EHP và kháng của build"></p>

## App làm được gì

| | |
|---|---|
| **Kiểm giá** (`Alt+E`) | Rê chuột vào món rồi bấm phím: nên mặc, bán, craft hay bán NPC; DPS và EHP của build đổi bao nhiêu; món tương tự trên chợ; cách craft kèm xác suất ước tính |
| **Chợ** (`Alt+M`) | Tìm món, đổi currency trên chợ chính thức, theo dõi giá |
| **Trade** (`Alt+T`) | Mỗi khách một thẻ, có nút mời party, trade, xong (cảm ơn, rồi rời party)… |
| **Nhiệm vụ, Skill & Passive, Endgame, Atlas** (`Alt+1` đến `Alt+4`) | Vùng đang đứng, phần thưởng, điểm nên cộng tiếp, boss, trial, cách farm |
| **Tìm nhanh** (`Alt+F`) | Tra boss, currency, gem, node, cơ chế; không cần mạng, gõ không dấu được |
| **Item filter** | Filter của NeverSink, thêm phần giữ lại món đáng giá |
| **Build** | Dán link poe.ninja hoặc mã PoB để nạp build bất kỳ; xem nên nâng ô nào trước; [soạn sẵn câu lệnh để nhờ Codex, Antigravity và AI khác chỉnh build](docs/ai-build.vi.md) |

Mọi phím đổi được ở Cài đặt → Bảng & phím tắt. Giao diện có tiếng Việt và tiếng Anh; tên món và chỉ số giữ tiếng Anh như trong game.

## Cài đặt

1. Tải `VPoe2_1.0.0_x64-setup.exe` ở [Releases](../../releases/latest) rồi chạy.
2. Bộ cài chưa có chữ ký số nên Windows SmartScreen có thể báo "Windows protected your PC". Bấm **More info → Run anyway**. Muốn chắc hơn thì so mã SHA-256 với mã ghi ở trang tải:
   ```powershell
   Get-FileHash .\VPoe2_1.0.0_x64-setup.exe
   ```
3. Để game ở **Windowed Fullscreen** rồi làm theo 3 bước thiết lập.
4. Nên có: [pob2](https://github.com/Path-of-Agents/pob4agents) để tính DPS và EHP. Bấm **Cài pob2** ở màn thiết lập, khoảng 60 MB. Không có pob2 thì app vẫn chạy, chỉ thiếu phần so với build.
5. Game có patch mới thì bấm **Cập nhật tất cả** ở Cài đặt → Dữ liệu & sự cố: pob2, dữ liệu game, giá và item filter được cập nhật một lượt.

Để nạp nhân vật của bạn: mở trang nhân vật trên poe.ninja, bấm **Copy PoB Code**, rồi dán ở Build → Chọn build → Tạo build mới.

## Nhờ AI dựng build

AI như Codex hay Antigravity (tài khoản miễn phí dùng được) có thể chạy pob2 trên máy bạn, thử từng thay đổi của build và đo DPS, EHP thật. VPoe2 soạn sẵn câu lệnh cho bạn, còn app không tự gọi AI nào.

1. Trên [poe.ninja](https://poe.ninja/poe2/builds), tìm nhân vật gần với thứ bạn muốn chơi, bấm **Copy PoB Code**, lưu thành `build-in.txt` trong một thư mục trống.
2. Trong VPoe2: **Build → Chọn build → Nhờ AI dựng build**. Chọn class, lối chơi, ngân sách rồi bấm **Chép câu lệnh**.
3. Mở thư mục đó trong AI, dán câu lệnh, trả lời câu nó hỏi.
4. Dán nội dung `build-out.txt` mà AI xuất ra vào **Tạo build mới**. VPoe2 đo lại cho bạn.

**[Hướng dẫn đầy đủ](docs/ai-build.vi.md)**: cách cài Codex, Antigravity, Grok Build, Claude Code, Gemini CLI, nên cho quyền gì, và các lỗi hay gặp.

## Có vi phạm luật game không?

VPoe2 được làm theo [quy định công cụ bên thứ ba của GGG](https://www.pathofexile.com/developer/docs), nhưng GGG chưa duyệt hay xác nhận app này. Bạn tự chịu trách nhiệm khi dùng.

- Không đọc bộ nhớ game, không chèn code, không bắt gói mạng, không ghi vào thư mục cài game. File filter chỉ ghi vào thư mục Documents của game khi bạn bấm cài hoặc bật tự cập nhật.
- Mỗi lần bấm phím chép đúng một món. Mỗi lần bấm nút gửi tối đa một dòng chat. Không bao giờ tự gửi.
- `Client.txt` chỉ đọc; chỉ theo dõi liên tục khi bạn bật.
- Không bao giờ hỏi tài khoản, mật khẩu hay `POESESSID`.
- Dữ liệu nằm trên máy bạn. Màn đầu tiên của app liệt kê mọi lúc app dùng mạng.

## Giới hạn hiện tại

- Path of Building 2 có thể cập nhật chậm sau bản vá. Hiệu ứng chưa mô phỏng được đánh dấu, khi đó số chỉ là ước tính.
- Xác suất craft là gần đúng: GGG chưa công bố trọng số mod của 1.0.
- Bản tải về không kèm hình cây Atlas, nhưng vẫn có các bước nên cộng.

## Tự build từ mã nguồn

Cần Rust (`stable-x86_64-pc-windows-gnu`) kèm [WinLibs](https://winlibs.com/), Node 22.18 trở lên và WebView2 Runtime.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\doctor.ps1
cd apps\overlay
npm ci
node scripts\fetch-tree.mjs
cd ..\..
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Exe
```

Chương trình nằm ở `target\release\poe2-overlay.exe`.

## Báo lỗi

Mở [issue](../../issues), ghi phiên bản Windows, bạn đã bấm gì và thấy gì. Cài đặt → Dữ liệu & sự cố → Copy chẩn đoán cho sẵn thông tin cần thiết. Nhớ xoá tên nhân vật và tên tài khoản khỏi log và ảnh chụp.

## Ghi công và giấy phép

VPoe2 là phần mềm tự do theo [GPL-3.0-or-later](LICENSE). Danh sách đầy đủ các dự án được dùng nằm ở Cài đặt → Bản quyền và [`third-party.txt`](apps/overlay/public/third-party.txt).

Đây là dự án của người chơi, không thuộc và không được Grinding Gear Games xác nhận. Tên, hình ảnh và dữ liệu Path of Exile 2 thuộc về Grinding Gear Games.
