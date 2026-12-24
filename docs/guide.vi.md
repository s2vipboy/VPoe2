# Hướng dẫn sử dụng VPoe2

[English](guide.md) · **Tiếng Việt** · [Về trang chính](../README.vi.md)

**Mục lục:** [10 phút đầu tiên](#10-phút-đầu-tiên) · [Nhờ AI dựng build](#nhờ-ai-dựng-build) · [Kiểm giá một món](#kiểm-giá-một-món-alte) · [Dịch món](#dịch-món-altd) · [Craft một món](#craft-một-món) · [Nên nâng ô nào trước](#nên-nâng-ô-nào-trước) · [Chợ](#chợ-altm) · [Trade với khách](#trade-với-khách-altt) · [Bảng hướng dẫn trong game](#bảng-hướng-dẫn-trong-game-alt1-đến-alt4) · [Tìm nhanh](#tìm-nhanh-altf) · [Item filter và lọc kho](#item-filter-và-lọc-kho) · [Khi game có patch mới](#khi-game-có-patch-mới) · [Bảng phím](#bảng-phím) · [Gặp trục trặc](#gặp-trục-trặc)

Ảnh trong bài dùng dữ liệu mẫu, không phải giá thật.

## 10 phút đầu tiên

1. Trong game: **Options → Graphics**, chọn **Windowed Fullscreen**. Ở chế độ toàn màn hình thường, app không hiện đè lên game được.
2. Mở VPoe2, đọc màn giới thiệu rồi bấm **Tôi đã hiểu**.
3. **Kiểm máy:** bấm **Cài pob2** (khoảng 60 MB). pob2 là bộ máy tính DPS và EHP. App tự tìm `Client.txt`; không thấy thì bấm **Chọn file**, file nằm trong thư mục cài game, mục `logs`.
4. **Nạp nhân vật của bạn:** mở trang nhân vật trên [poe.ninja](https://poe.ninja/poe2/builds), bấm **Copy PoB Code**, dán vào ô **Tạo build mới**, bấm **Đọc**. Kiểm lại **Skill chính**, tick **Đây là nhân vật tôi đang chơi**, bấm **Tạo build**.
5. **Thử phím** theo màn hình hướng dẫn.
6. Vào game, rê chuột vào một món đồ rồi bấm `Alt+E`.

Lần đầu so món, app có thể liệt kê vài hiệu ứng của build mà pob2 chưa tính được. Đọc qua rồi bấm **Tôi hiểu, cứ tính**. App nhớ lựa chọn này.

## Nhờ AI dựng build

<img src="images/ai-vi.png" width="560" alt="Thẻ Nhờ AI dựng build trong app">

Codex, Antigravity và vài AI khác chạy được pob2 ngay trên máy bạn: bỏ điểm passive thừa, lấy node mạnh hơn, đo lại sau mỗi bước. VPoe2 soạn sẵn câu lệnh để AI làm đúng việc và đỡ tốn hạn mức.

Vào **Build → Chọn build**, bấm mở thẻ **Nhờ AI dựng build**. Từng bước, ví dụ thật và lỗi hay gặp: **[Nhờ AI chỉnh build](ai-build.vi.md)**.

## Kiểm giá một món (`Alt+E`)

<img src="images/price-vi.png" width="330" alt="Cửa sổ Kiểm giá">

Rê chuột vào món đồ, bấm `Alt+E`. Không cần bấm vào món.

| Bạn thấy | Ý nghĩa |
|---|---|
| Thẻ kết luận trên cùng | Nên mặc, giữ để craft, bán hay bỏ, kèm lý do |
| DPS, EHP, Life đổi bao nhiêu | So với món bạn đang mặc ở ô đó, do pob2 tính |
| **Tìm giá** | Tìm món tương tự trên chợ chính thức. Mỗi lần bấm là một lượt tìm |
| **Bộ lọc** | Tick chỉ số muốn giữ khi tìm, sửa min và max |
| **Mua** / **Hỏi mua** | Tin mua ngay thì mở trang chợ để bạn tự bấm mua. Tin hẹn gặp thì gửi một tin nhắn cho người bán |
| **Tôi đang mặc món này** | Thay đúng một ô trong đồ đang so. Bấm nhầm thì **Hoàn tác** |
| **Build khác dùng được** | Món này có hợp build nào bạn đã lưu không |

Cùng phím đó dùng cho loại khác:
- **Currency, rune, essence:** hiện giá theo poe.ninja, 1 Divine đổi được bao nhiêu viên, có nút thêm vào kho.
- **Unique:** hiện giá poe.ninja ngay. Chưa nhận dạng thì liệt kê các unique có thể.
- **Waystone:** **Chạy được**, **Cẩn thận** hoặc **Bỏ**, kèm mod nào nguy hiểm với build của bạn.

**Mẹo:** bấm nhanh qua nhiều món cũng được, app bỏ các món trước và chỉ tính món cuối.

## Dịch món (`Alt+D`)

<img src="images/translate-vi.png" width="420" alt="Bảng Dịch món: dòng tiếng Anh, bên dưới là câu tiếng Việt">

Rê chuột vào món đồ, bấm `Alt+D`. Mỗi dòng chỉ số có câu tiếng Việt bên dưới. Từ có gạch chân thì bấm vào để xem giải thích. Phím này không kiểm giá; muốn xem giá thì bấm **Kiểm giá món này**.

Câu tiếng Việt cũng hiện ở các chỗ khác trong app:
- **Cây passive:** bấm vào một node, thẻ của node đứng yên để bạn đọc và bấm từ khoá.
- **Build → Skill:** bấm tên gem để xem chỉ số theo level của gem.

Vài câu ít gặp chưa có bản dịch, app để nguyên tiếng Anh.

## Craft một món

1. `Alt+E` lên một base trắng (Normal) hoặc Magic.
2. App xếp các mod đáng săn cho build của bạn, ghi mỗi mod tăng bao nhiêu DPS, EHP. Tick những mod bạn muốn, tối đa 3 Prefix và 3 Suffix.
3. Bấm **Cách craft**. Sau khoảng 10 giây có các lộ trình: dùng currency nào, theo thứ tự nào, tỉ lệ trúng từng bước và chi phí thường gặp.
4. Bấm **Giá mua sẵn** để so với việc mua luôn.
5. Base đáng giữ thì bấm **Luôn hiện base này**: item filter sẽ không ẩn nó nữa (có tác dụng từ lần cài filter sau).

Tỉ lệ là **ước tính**: GGG chưa công bố trọng số mod của bản 1.0.

## Nên nâng ô nào trước

<img src="images/upgrade-vi.png" width="560" alt="Danh sách ô nên nâng, xếp theo mức tăng">

1. **Build → Nâng cấp → Nên nâng ô nào trước?** App thử từng ô ngay trên máy, khoảng 10 giây mỗi ô, rồi xếp theo mức tăng.
2. Bấm vào một ô để tính trọng số: chỉ số nào đáng tiền nhất cho ô đó.
3. Đặt ngân sách rồi tìm. App chấm 10 món đắt nhất vẫn trong ngân sách. Kết quả xếp theo mức tăng, hoặc theo mức tăng trên mỗi Exalted.

## Chợ (`Alt+M`)

<img src="images/shop-vi.png" width="380" alt="Bảng Chợ với danh sách tin">

- **Tìm món:** gõ tên món, base hoặc loại đồ, thêm chỉ số, đặt giá tối đa, bấm **Tìm**.
- **Đổi currency:** xem tỉ giá và người đổi.
- **Theo dõi giá:** bấm **Lưu tìm kiếm** ở kết quả. Lần sau bấm một cái để xem giá đã lên hay xuống. App không tự quét ở nền.

Bạn không cần đăng nhập, và app không bao giờ hỏi mật khẩu.

## Trade với khách (`Alt+T`)

<img src="images/trade-vi.png" width="360" alt="Bảng Trade, mỗi khách một thẻ">

Cần bật **Tự theo dõi Client.txt** (Cài đặt → Game). Có người nhắn mua, bảng tự hiện một thẻ: món gì, giá bao nhiêu, nằm ở đâu trong kho.

**Bán một món, bốn lần bấm:**
1. **Invite:** mời khách vào party.
2. **Trade:** khi khách tới, mở cửa sổ trade.
3. **Xong:** gửi lời cảm ơn và ghi vào lịch sử.
4. Nút đó đổi thành **Rời party**: bấm để rời party, thẻ tự đóng.

Nút đồng hồ cát nhắn khách đợi chút. Nút ba chấm có thêm: báo đã bán, kick, xong mà không nhắn gì.

**Khi bạn đi mua**, thẻ có nút **Hideout** để tới chỗ người bán. App soạn tin theo ngôn ngữ của người kia (Hàn, Nga, Bồ Đào Nha…); rê chuột lên nút để xem trước câu sẽ gửi.

Mỗi lần bấm chỉ gửi đúng **một** dòng chat. App không bao giờ tự gửi. Bấm `Alt+T` để bật hoặc tắt bảng; lịch sử ở **Đồ → Mua bán**.

## Bảng hướng dẫn trong game (`Alt+1` đến `Alt+4`)

<img src="images/endgame-vi.png" width="400" alt="Bảng Endgame">

| Phím | Bảng | Có gì |
|---|---|---|
| `Alt+1` | Nhiệm vụ | Việc cần làm ở vùng đang đứng, phần thưởng vĩnh viễn, đường tới vùng kế, bố cục map |
| `Alt+2` | Skill & Passive | Gem nên có và node nên cộng tiếp theo level |
| `Alt+3` | Endgame | Tiến trình, cách farm, Trial, boss |
| `Alt+4` | Atlas | Node nên cộng theo kiểu farm |

- Bảng không làm game mất điều khiển: đang chạy vẫn mở được.
- **Ghim:** bảng luôn hiện khi chơi. **Khoá chuột:** click xuyên qua bảng xuống game, chỉ thanh tiêu đề còn bấm được.
- `Ctrl+Shift+H` ẩn hết, bấm lần nữa thì hiện lại.
- Muốn có nút bấm thay cho phím: bật **Thanh nút** ở Cài đặt → Bảng & phím tắt.

## Tìm nhanh (`Alt+F`)

<img src="images/search-vi.png" width="420" alt="Tìm nhanh, gõ không dấu">

Gõ tên boss, currency, gem, node, mod hoặc câu hỏi về cơ chế. Gõ không dấu được, ví dụ `khang toi da`. Không cần mạng. `Esc` để đóng.

## Item filter và lọc kho

**Item filter:** vào **Đồ → Filter & lọc kho**, chọn độ gắt rồi bấm **Cài filter**. Trong game: **Options → Item Filter**, chọn đúng tên file app ghi. App lấy filter của NeverSink và thêm một phần giữ lại món đáng giá theo giá hôm nay.

**Lọc trong kho:** chọn mod bạn muốn tránh, mở kho có waystone, bấm **Dán vào ô tìm**. Waystone không có mod đó sẽ sáng lên.

## Khi game có patch mới

<img src="images/update-vi.png" width="520" alt="Mục Cập nhật tất cả">

**Cài đặt → Dữ liệu & sự cố → Cập nhật tất cả.** Một nút cho pob2, dữ liệu game, giá và item filter. Việc nào lỗi thì ghi rõ, các việc khác vẫn chạy tiếp. Có bản VPoe2 mới thì app báo, bạn tự tải.

Vài ngày đầu sau patch, Path of Building và ExileDB có thể chưa theo kịp, nên số có thể lệch. Dòng **Dữ liệu game** ghi **Chờ nguồn** nghĩa là ExileDB chưa có patch mới; không phải app lỗi, vài ngày sau bấm lại.

## Bảng phím

| Phím | Làm gì |
|---|---|
| `Alt+E` | Kiểm giá món đang rê chuột |
| `Alt+D` | Dịch chỉ số của món sang tiếng Việt |
| `Alt+M` | Chợ |
| `Alt+T` | Bật, tắt bảng Trade |
| `Alt+F` | Tìm nhanh |
| `Alt+1` `Alt+2` `Alt+3` `Alt+4` | Nhiệm vụ, Skill & Passive, Endgame, Atlas |
| `Ctrl+Shift+O` | Cửa sổ chính |
| `Ctrl+Shift+M` | Trang chợ chính thức |
| `Ctrl+Shift+L` | Đọc lại `Client.txt` |
| `Ctrl+Shift+H` | Ẩn hoặc hiện lại tất cả |

Đổi phím ở **Cài đặt → Bảng & phím tắt**: bấm vào phím rồi bấm tổ hợp mới. Ở đó còn gán được phím cho lệnh chat: về hideout, thoát ra màn chọn nhân vật, trả lời người nhắn cuối.

## Gặp trục trặc

| Bạn thấy | Làm gì |
|---|---|
| Bấm phím không có gì hiện ra | Để game ở Windowed Fullscreen. Xem phím có bị app khác chiếm không ở Cài đặt → Bảng & phím tắt |
| "Không copy được" khi bấm `Alt+E` | Rê chuột đúng vào món rồi bấm lại |
| Không có DPS, EHP | Chưa có pob2: Cài đặt → Dữ liệu & sự cố → **Cập nhật tất cả** |
| Khách nhắn mà không có thẻ Trade | Bật **Tự theo dõi Client.txt**, và kiểm đường dẫn file ở Cài đặt → Game |
| Không có nút **Rời party** | App chưa biết tên nhân vật của bạn. Nó đọc tên từ dòng lên level trong `Client.txt` |
| App chạy mà không thấy cửa sổ | RivaTuner Statistics Server có thể làm sập WebView2. Trong RivaTuner, thêm `msedgewebview2.exe` và đặt Application detection level = None |

Vẫn lỗi thì mở [issue](../../../issues) và dán nội dung **Copy chẩn đoán** (Cài đặt → Dữ liệu & sự cố). Nhớ xoá tên nhân vật trước khi gửi.
