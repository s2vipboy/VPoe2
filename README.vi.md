# VPoe2

[English](README.md) · **Tiếng Việt**

Overlay trong game cho **Path of Exile 2** biết build của bạn: soi một món là biết nên mặc hay bán, trade bằng vài lần bấm, và **nhờ AI chỉnh build ngay trên máy bạn, đo bằng số thật**.

[**Tải bản mới nhất**](../../releases/latest) · [Trang hướng dẫn](https://s2vipboy.github.io/VPoe2/#vi) · [Nhờ AI dựng build](docs/ai-build.vi.md) · Windows 10/11 · miễn phí, mã nguồn mở

<p>
  <img src="docs/images/price-vi.webp" width="300" alt="Cửa sổ Kiểm giá: chỉ số, giá thường gặp và bảng so từng tin">
  <img src="docs/images/trade-vi.webp" width="340" alt="Bảng Trade, mỗi khách một thẻ">
</p>

## Nhờ AI dựng build

Codex, Antigravity và vài AI khác có thể chạy Path of Building trên máy bạn, thử từng thay đổi rồi đo lại. VPoe2 soạn sẵn câu lệnh, bạn chỉ việc dán. **Tài khoản miễn phí dùng được.**

Kết quả thật trên một build mẫu Knight level 79, không đổi món đồ nào:

| | Trước | Codex | Antigravity |
|---|---:|---:|---:|
| DPS | 17.467 | 22.561 (+29%) | **28.200 (+61%)** |
| EHP | 6.422 | 6.422 | 6.422 |
| Điểm passive | 123/123 | 123/123 | 123/123 |

AI tìm ra 14 điểm passive không giúp gì cho build và dời chúng sang node mạnh. Đây là DPS đơn mục tiêu do pob2 tính; build đã tối ưu sẵn sẽ tăng ít hơn.

<img src="docs/images/ai-vi.webp" width="560" alt="Thẻ Nhờ AI dựng build trong app">

1. Trên [poe.ninja](https://poe.ninja/poe2/builds), mở nhân vật của bạn hoặc một nhân vật bạn thích, bấm **Copy PoB Code**, lưu thành `build-in.txt` trong một thư mục trống.
2. Trong VPoe2: **Build → Chọn build → Nhờ AI dựng build**. Chọn class, lối chơi, ngân sách rồi bấm **Chép câu lệnh**.
3. Mở thư mục đó trong AI, dán câu lệnh. AI đọc build, báo lỗi rồi hỏi bạn muốn giữ gì.
4. Dán nội dung `build-out.txt` vào **Tạo build mới**. VPoe2 đo lại, bạn thấy ngay số có đúng không.

App không tự gọi AI và không gửi gì cho AI. **[Hướng dẫn đầy đủ](docs/ai-build.vi.md)**: cách cài từng AI, nên trả lời thế nào, nên cho quyền gì, lỗi hay gặp.

## Soi một món: `Alt+E`

Rê chuột vào món đồ, bấm `Alt+E`. Vài giây sau bạn biết:
- Mỗi dòng chỉ số nghĩa là gì, bằng tiếng Việt, và ở tier mấy.
- Món tương tự **thường bán giá nào**, mỗi tin hơn và kém món của bạn ở đâu.
- DPS và EHP của **build bạn đang chơi** đổi bao nhiêu nếu mặc nó.

Dùng được cho cả currency, unique và waystone (waystone nào chạy được, waystone nào nên bỏ).

## Craft thử trước khi tốn tiền

<img src="docs/images/craft-vi.webp" width="560" alt="Bàn craft từng bước: món, các bước, tổng tiền và currency">

Đưa món vào **Đồ → Craft** rồi bấm từng orb, omen, essence. Mỗi bước cho biết mod nào có thể ra, tỉ lệ ước tính từng tier, tốn bao nhiêu, và món đó làm build của bạn mạnh lên bao nhiêu. Mọi thứ chỉ là bản sao, app không làm gì trong game.

## Trade gọn trong vài lần bấm: `Alt+T`

Có người nhắn mua là một thẻ hiện ra: món gì, giá bao nhiêu, nằm ở đâu trong kho. Bấm lần lượt **Invite → Trade → Xong → Rời party**. App soạn tin theo ngôn ngữ của người kia, và mỗi lần bấm chỉ gửi đúng một dòng.

## Biết nên nâng ô nào trước

<img src="docs/images/upgrade-vi.webp" width="560" alt="Các ô xếp theo mức tăng DPS và EHP">

App thử từng ô đồ trên build của bạn rồi xếp hạng, sau đó tìm món đáng tiền nhất trên chợ theo ngân sách.

## Và còn nữa

| | |
|---|---|
| **Chợ** (`Alt+M`) | Tìm món, đổi currency trên chợ chính thức, theo dõi giá. Không cần đăng nhập |
| **Bảng hướng dẫn** (`Alt+1` đến `Alt+4`) | Nhiệm vụ và phần thưởng ở vùng đang đứng, node nên cộng tiếp. Bảng Endgame tự đổi theo Trial, boss hay map bạn đang đứng |
| **Tìm nhanh** (`Alt+F`) | Tra boss, currency, gem, node, cơ chế; không cần mạng, gõ không dấu được |
| **Item filter** | Filter của NeverSink, thêm phần giữ lại món đáng giá theo giá hôm nay |
| **Cập nhật tất cả** | Có patch mới thì bấm một nút: pob2, dữ liệu game, giá, item filter |

Mọi phím đổi được. Giao diện có tiếng Việt và tiếng Anh; tên món và chỉ số giữ tiếng Anh như trong game. **[Hướng dẫn từng tính năng, có hình](https://s2vipboy.github.io/VPoe2/#vi)** (hoặc [đọc ngay trên GitHub](docs/guide.vi.md)).

## Cài đặt

1. Tải `VPoe2_1.4.0_x64-setup.exe` ở [Releases](../../releases/latest) rồi chạy.
2. Bộ cài chưa có chữ ký số nên Windows SmartScreen có thể báo "Windows protected your PC". Bấm **More info → Run anyway**. Muốn chắc hơn thì so mã SHA-256 với mã ghi ở trang tải:
   ```powershell
   Get-FileHash .\VPoe2_1.4.0_x64-setup.exe
   ```
3. Để game ở **Windowed Fullscreen** rồi làm theo 3 bước thiết lập.
4. Nên có: [pob2](https://github.com/Path-of-Agents/pob4agents) để tính DPS và EHP. Bấm **Cài pob2** ở màn thiết lập, khoảng 60 MB. Không có pob2 thì app vẫn chạy, chỉ thiếu phần so với build.
5. Game có patch mới thì bấm **Cập nhật tất cả** ở Cài đặt → Dữ liệu & sự cố: pob2, dữ liệu game, giá và item filter được cập nhật một lượt.

Để nạp nhân vật của bạn: chép link trang nhân vật trên poe.ninja (hoặc bấm **Copy PoB Code**), rồi dán ở **Bây giờ → Nhân vật**. Build bạn hướng tới thì tạo ở Build → Chọn build.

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

VPoe2 là phần mềm tự do theo [GPL-3.0-or-later](LICENSE). Các file dữ liệu lấy từ [PoE2 Wiki](https://www.poe2wiki.net/wiki/Path_of_Exile_2_Wiki) giữ giấy phép CC BY-NC-SA 3.0 (phi thương mại). Danh sách đầy đủ các dự án được dùng nằm ở Cài đặt → Bản quyền và [`third-party.txt`](apps/overlay/public/third-party.txt).

Đây là dự án của người chơi, không thuộc và không được Grinding Gear Games xác nhận. Tên, hình ảnh và dữ liệu Path of Exile 2 thuộc về Grinding Gear Games.
