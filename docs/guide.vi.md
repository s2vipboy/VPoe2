# Hướng dẫn sử dụng VPoe2

[English](guide.md) · **Tiếng Việt** · [Về trang chính](../README.vi.md)

**Mục lục:** [10 phút đầu tiên](#10-phút-đầu-tiên) · [Nhờ AI dựng build](#nhờ-ai-dựng-build) · [Kiểm giá một món](#kiểm-giá-một-món-alte) · [Craft một món](#craft-một-món) · [Tra giá currency](#tra-giá-currency) · [Nên nâng ô nào trước](#nên-nâng-ô-nào-trước) · [Chợ](#chợ-altm) · [Trade với khách](#trade-với-khách-altt) · [Bảng hướng dẫn trong game](#bảng-hướng-dẫn-trong-game-alt1-đến-alt4) · [Tìm nhanh](#tìm-nhanh-altf) · [Item filter và lọc kho](#item-filter-và-lọc-kho) · [Khi game có patch mới](#khi-game-có-patch-mới) · [Bảng phím](#bảng-phím) · [Gặp trục trặc](#gặp-trục-trặc)

Ảnh trong bài dùng dữ liệu mẫu, không phải giá thật.

## 10 phút đầu tiên

1. Trong game: **Options → Graphics**, chọn **Windowed Fullscreen**. Ở chế độ toàn màn hình thường, app không hiện đè lên game được.
2. Mở VPoe2, đọc màn giới thiệu rồi bấm **Tôi đã hiểu**.
3. **Kiểm máy:** bấm **Cài pob2** (khoảng 60 MB). pob2 là bộ máy tính DPS và EHP. App tự tìm `Client.txt`; không thấy thì bấm **Chọn file**, file nằm trong thư mục cài game, mục `logs`.
4. **Nạp nhân vật của bạn:** mở trang nhân vật trên [poe.ninja](https://poe.ninja/poe2/builds), bấm **Copy PoB Code**, dán vào ô **Tạo build mới**, bấm **Đọc**. Kiểm lại **Skill chính**, tick **Đây là nhân vật tôi đang chơi**, bấm **Tạo build**.
5. **Thử phím** theo màn hình hướng dẫn.
6. Vào game, rê chuột vào một món đồ rồi bấm `Alt+E`.

Lần đầu so món, app có thể liệt kê vài hiệu ứng của build mà pob2 chưa tính được. Đọc qua rồi bấm **Tôi hiểu, cứ tính**. App nhớ lựa chọn này.

**Bây giờ và Build:** mục **Bây giờ** là nhân vật bạn đang chơi: DPS, EHP, Life, Mana, Spirit, đồ đang mặc kèm rune trong ổ, kháng, skill kèm support, keystone và notable, tất cả trên một trang. Dán link poe.ninja ở đó, lần sau chỉ bấm **Nạp lại**. Mục **Build** là mục tiêu: **Tổng quan** có cùng bố cục, món bạn đã có thì có dấu tick, gem và notable còn thiếu được đánh dấu. Rê chuột lên một món để đọc chỉ số, bấm vào để so với món cùng ô.

<img src="images/now-vi.webp" width="560" alt="Trang Bây giờ: đồ đang mặc và bảng chỉ số so với mục tiêu">

Ở **Bây giờ**, dưới mỗi số là số của build mục tiêu và còn thiếu bao nhiêu. Ở **Build** thì ngược lại: số lớn là mục tiêu, dưới là số của bạn. Ở phần Skill, dòng có nền là skill, các gem bên dưới là support; bấm một gem để đọc chỉ số. Kháng dưới 75% và Spirit âm hiện màu đỏ.

**Đã cộng đúng cây chưa?** **Build → Cây passive** so build với nhân vật của bạn. Màu cho biết Weapon Set như trong game. Node **cần cộng** có viền trắng, **cần bỏ** màu hồng gạch chéo, sai Weapon Set thì hai nửa màu. Bấm vào số đếm để phóng tới các node đó; **Chỉ build** thì vẽ riêng cây của build. Thấy lệch so với trong game thì nạp lại nhân vật.

## Nhờ AI dựng build

<img src="images/ai-vi.webp" width="560" alt="Thẻ Nhờ AI dựng build trong app">

Codex, Antigravity và vài AI khác chạy được pob2 ngay trên máy bạn: bỏ điểm passive thừa, lấy node mạnh hơn, đo lại sau mỗi bước. VPoe2 soạn sẵn câu lệnh để AI làm đúng việc và đỡ tốn hạn mức.

Vào **Build → Chọn build**, bấm mở thẻ **Nhờ AI dựng build**. Từng bước, ví dụ thật và lỗi hay gặp: **[Nhờ AI chỉnh build](ai-build.vi.md)**.

## Kiểm giá một món (`Alt+E`)

<img src="images/price-vi.webp" width="330" alt="Cửa sổ Kiểm giá">

Rê chuột vào món đồ, bấm `Alt+E`. Không cần bấm vào món.

1. **Đọc món.** Mỗi dòng có câu tiếng Việt bên dưới; từ gạch chân thì bấm vào để xem giải thích. **P1** là Prefix tier 1, **S2** là Suffix tier 2; rê chuột lên đó để xem mọi tier.
2. **Chọn dòng để tìm.** Bấm vào một dòng để tìm theo dòng đó (dòng xanh), sửa min và max bên phải. App chọn sẵn những dòng thường quyết định giá. Vũ khí tìm theo DPS, giáp tìm theo Armour, Evasion, Energy Shield. Món có nhiều socket hơn mức thường (đồ Exceptional) thì tìm theo cả số socket.
3. **Bấm Tìm giá.** Mỗi lần bấm là một lượt tìm trên chợ chính thức.

| Bạn thấy | Ý nghĩa |
|---|---|
| Số to | **Giá thường gặp**: giá giữa của 5 giá rẻ nhất, mỗi người bán tính một giá, đã bỏ tin mồi |
| **So với món này** | Tin đó hơn (▲) và kém (▼) món của bạn mấy dòng. Rê chuột lên tin để xem từng dòng, xanh là hơn, đỏ là kém |
| **Mua ngay** | Tin Instant Buyout: mở trang chợ để bạn tự bấm mua |
| **Gặp mua** | Tin In Person: gửi một tin nhắn cho người bán |
| Dòng cuối | Thay món đang mặc bằng món này thì DPS, EHP, Life đổi bao nhiêu, do pob2 tính |
| Nút ⋯ | Tôi đang mặc món này, Thêm vào kho, Theo dõi giá, Luôn hiện base này trong filter, Craft tiếp món này |

<img src="images/compare-vi.webp" width="360" alt="Bảng so từng dòng giữa món của người bán và món của bạn">

Khi đang chơi, cửa sổ mở cạnh Inventory hoặc Stash và game không mất tiêu điểm: tiếng không tắt, nhân vật vẫn điều khiển được. Bấm vào game hoặc Esc thì cửa sổ tự đóng, bấm ghim thì giữ lại. Cửa sổ chỉ mượn bàn phím lúc bạn gõ vào ô. Muốn như cũ thì tắt **Kiểm giá không làm game mất tiêu điểm** ở **Cài đặt → Chung**.

Cùng phím đó dùng cho loại khác:
- **Currency, rune, essence:** công dụng, giá theo poe.ninja, có nút thêm vào kho (**Đồ → Kho**, dùng chung cho mọi build).
- **Unique:** hiện giá poe.ninja ngay. Chưa nhận dạng thì liệt kê các unique có thể.
- **Waystone:** **Chạy được**, **Cẩn thận** hoặc **Bỏ**, kèm mod nào nguy hiểm với build của bạn.

**Mẹo:** bấm nhanh qua nhiều món cũng được, app bỏ các món trước và chỉ tính món cuối. Món vừa soi nằm lại trong clipboard, như khi bạn tự bấm Ctrl+C.

Không cần câu tiếng Việt thì tắt **Tiếng Việt bên cạnh thuật ngữ** ở Cài đặt → Chung.

## Craft một món

<img src="images/craft-vi.webp" width="560" alt="Bàn craft: món và các bước bên trái, currency bên phải">

**Đi từng bước (Đồ → Craft).** Bạn thử trên bản sao của món, app không làm gì trong game.

1. Ctrl+C món trong game rồi bấm **Lấy món vừa copy**. Hoặc `Alt+E` rồi ⋯ → **Craft tiếp món này**. Cũng có thể bắt đầu từ một base trắng.
2. Chọn cách craft bên phải: Orb, Omen, Essence, Desecrate, Socket, hoặc Instill cho Amulet. Cách chưa dùng được thì mờ đi và ghi lý do.
3. App hiện các mod có thể ra và tỉ lệ từng tier. Bấm tier bạn muốn thử. Với Chaos Orb và Orb of Annulment, bấm mod bị mất trước.
4. Bên trái cộng dồn tiền từng bước. Dừng tay khoảng một giây thì pob2 đo món đó so với món đang mặc.

Bấm nhầm thì **Lùi 1 bước**. **Lưu** để mở lại sau ở **Đã lưu**.

**Để pob2 tìm cách giúp.** Bấm **Tìm lộ trình**, chọn base và các mod cần. pob2 đưa ra các lộ trình kèm chi phí; **Thử mọi cách** chơi thử từng cách trên hàng nghìn base trắng, mất tới khoảng một phút.

**Base này có đáng craft không?** `Alt+E` lên một base trắng hoặc Magic: app xếp các mod đáng săn cho build của bạn, ghi mỗi mod tăng bao nhiêu DPS, EHP.

Tỉ lệ luôn là **ước tính**: GGG chưa công bố trọng số mod. Vài thứ pob2 chưa mô phỏng được: Desecrate trên món đã đủ mod, Quality từ Catalyst, và các Essence of the Abyss, Hysteria, Delirium, Horror, Insanity.

## Tra giá currency

Vào **Đồ → Currency** rồi gõ tên. Bảng giá có mọi thứ poe.ninja theo dõi trên Currency Exchange: currency, rune, essence, omen, gem chưa cắt, Lineage Support Gem… với giá Exalted, giá Divine và mức đổi trong 7 ngày. **Lấy giá mới** cập nhật cả bảng, khoảng một phút.

Muốn tìm theo công dụng thì mở **Tìm theo hiệu ứng**, gõ thứ bạn cần, ví dụ `fire resistance` hoặc `kháng lửa`. App liệt kê rune, soul core, idol và unique có hiệu ứng đó kèm giá poe.ninja. Lọc thêm theo ô đồ, số tiền và level. Với unique, **Xem tin rẻ nhất** là một lượt tìm trên chợ.

Thấy giá đã cũ thì bấm mũi tên tròn cạnh tỉ giá Divine ở thanh trên cùng. App lấy lại mọi giá poe.ninja cho tất cả các trang, khoảng một phút; trong lúc đó bạn cứ chuyển trang.

## Nên nâng ô nào trước

<img src="images/upgrade-vi.webp" width="560" alt="Danh sách ô nên nâng, xếp theo mức tăng">

1. **Build → Nâng cấp → Nên nâng ô nào trước?** pob2 thử từng ô ngay trên máy, khoảng 10 giây mỗi ô: thay bằng món của build, và thay bằng một món Rare khá. Số của từng ô không cộng lại được, vì mỗi lần chỉ thay một món.
2. Bấm **Tìm món** ở một ô để xem chỉ số nào đáng tiền nhất cho ô đó.
3. Đặt ngân sách rồi tìm. App chấm 10 món đắt nhất vẫn trong ngân sách. Kết quả xếp theo mức tăng, hoặc theo mức tăng trên mỗi Exalted, và có nút mua ngay tại đó.

Trang này còn hai tab: **So một món** (dán món bất kỳ để so) và **Instill Amulet** (passive nào đáng Instill nhất, cần ba emotion nào).

## Chợ (`Alt+M`)

<img src="images/shop-vi.webp" width="380" alt="Bảng Chợ với danh sách tin">

- **Tìm món:** gõ tên món, base hoặc loại đồ, thêm chỉ số, đặt giá tối đa, bấm **Tìm**.
- **Đổi currency:** xem tỉ giá và người đổi.
- **Theo dõi giá:** bấm **Lưu tìm kiếm** ở kết quả. Lần sau bấm một cái để xem giá đã lên hay xuống. App không tự quét ở nền.

Bạn không cần đăng nhập, và app không bao giờ hỏi mật khẩu.

## Trade với khách (`Alt+T`)

<img src="images/trade-vi.webp" width="360" alt="Bảng Trade, mỗi khách một thẻ">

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

<img src="images/endgame-vi.webp" width="400" alt="Bảng Endgame">

| Phím | Bảng | Có gì |
|---|---|---|
| `Alt+1` | Nhiệm vụ | Việc cần làm ở vùng đang đứng, phần thưởng vĩnh viễn, đường tới vùng kế, bố cục map |
| `Alt+2` | Skill & Passive | Gem nên có và node nên cộng tiếp theo level |
| `Alt+3` | Endgame | Tự đổi theo nơi bạn đứng: tầng Trial, đòn của boss, ghi chú và lịch sử của map, bước kế khi ở hideout |
| `Alt+4` | Atlas | Node nên cộng theo kiểu farm |

- Ở bảng Endgame, **Mục khác** mở phần bạn muốn đọc; đổi vùng thì bảng tự quay lại.
- Bảng không làm game mất điều khiển: đang chạy vẫn mở được.
- **Ghim:** bảng luôn hiện khi chơi. **Khoá chuột:** click xuyên qua bảng xuống game, chỉ thanh tiêu đề còn bấm được.
- `Ctrl+Shift+H` ẩn hết, bấm lần nữa thì hiện lại.
- Muốn có nút bấm thay cho phím: bật **Thanh nút** ở Cài đặt → Bảng & phím tắt. Nút bánh răng trên thanh đổi cỡ (Lớn, Vừa, Nhỏ), hướng và chữ.

## Tìm nhanh (`Alt+F`)

<img src="images/search-vi.webp" width="420" alt="Tìm nhanh, gõ không dấu">

Gõ tên boss, currency, gem, node, mod hoặc câu hỏi về cơ chế. Gõ không dấu được, ví dụ `khang toi da`. Không cần mạng. `Esc` để đóng.

## Item filter và lọc kho

**Item filter:** vào **Đồ → Filter & lọc kho → Kiểu và mức lọc**, chọn style bằng hình, chọn độ gắt rồi bấm **Cài filter** ở góc trên. **Món giữ lại** là phần app thêm vào, **Giá base trắng** là các base đang có giá. App lấy filter của NeverSink và thêm một phần giữ lại món đáng giá theo giá hôm nay.

Lần đầu, trong game vào **Options → Item Filter** và chọn **VPoe2**. Từ đó đổi style, mức lọc hay ngưỡng gì cũng vậy: bấm **Cài lại**, rồi **Tải lại trong game**. Game không tự đọc file mới, nên thiếu bước tải lại thì đồ rơi ra vẫn như cũ.

Chọn **Tự chặt dần** để dùng một file cho cả league: filter tự đổi mức khi vào map, và lần nữa từ map tier 11, không phải tải lại. Khung xem trước cho biết các món hay gặp trông ra sao, kể cả style bạn chưa cài.

**Lọc trong kho** (tab cuối của trang này): chọn mod bạn muốn tránh, mở kho có waystone, bấm **Dán vào ô tìm**. Waystone không có mod đó sẽ sáng lên.

## Khi game có patch mới

<img src="images/update-vi.webp" width="520" alt="Mục Cập nhật tất cả">

**Cài đặt → Dữ liệu & sự cố → Cập nhật tất cả.** Một nút cho pob2, dữ liệu game, giá và item filter. Việc nào lỗi thì ghi rõ, các việc khác vẫn chạy tiếp. Có bản VPoe2 mới thì app báo, bạn tự tải.

Vài ngày đầu sau patch, Path of Building và ExileDB có thể chưa theo kịp, nên số có thể lệch. App tự sửa các mod Ring và Amulet mà bản 1.0.1 đã đổi khi pob2 còn dùng số cũ. Dòng **Dữ liệu game** ghi **Chờ nguồn** nghĩa là ExileDB chưa có patch mới; không phải app lỗi, vài ngày sau bấm lại.

## Bảng phím

| Phím | Làm gì |
|---|---|
| `Alt+E` | Kiểm giá món đang rê chuột |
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
