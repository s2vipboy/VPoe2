# Nhờ AI chỉnh build

[English](ai-build.md) · **Tiếng Việt**

AI chạy [pob2](https://github.com/Path-of-Agents/pob4agents) trên máy bạn, đọc một build có sẵn, thử từng thay đổi và đo DPS, EHP thật. Xong bạn dán mã vào VPoe2.

<img src="images/ai-vi.webp" width="560" alt="Thẻ Nhờ AI dựng build trong VPoe2">

**Mục lục:** [Ví dụ thật](#ví-dụ-thật) · [Chọn AI](#chọn-ai) · [Chuẩn bị](#chuẩn-bị-một-lần) · [Làm một build](#làm-một-build) · [Nên trả lời AI thế nào](#nên-trả-lời-ai-thế-nào) · [Từng AI](#từng-ai) · [Nên cho quyền gì](#nên-cho-quyền-gì) · [Lỗi hay gặp](#lỗi-hay-gặp)

Kiểm ngày 24/12/2026, trên Windows 11, với pob2 0.2.24. Câu lệnh đã chạy thử thật với Codex và Antigravity bản terminal, bằng tài khoản miễn phí. Các bước trong app và ba AI còn lại viết theo tài liệu chính thức, chưa chạy thử.

## Ví dụ thật

Cùng một build mẫu (Knight, level 79, skill *Charged Slash*), cùng câu lệnh "cận chiến, dọn map nhanh", hai tài khoản miễn phí:

| | Trước | Codex | Antigravity |
|---|---:|---:|---:|
| DPS | 17.467 | 22.561 (+29%) | **28.200 (+61%)** |
| EHP | 6.422 | 6.422 | 6.422 |
| Điểm passive | 123/123 | 123/123 | 123/123 |

Không đổi món đồ nào. Build này có nhiều điểm passive nằm ở nhánh không giúp gì; AI dời chúng sang chỗ có ích:

| Bỏ (DPS và EHP đều 0%) | Lấy | DPS sau bước đó |
|---|---|---:|
| Nhánh *Battle Trance*, 4 điểm | *Forces of Nature* | 22.561 |
| Nhánh *Prolonged Fury*, 4 điểm | *Crystal Elixir* | 24.628 |
| Nhánh *Finality*, 3 điểm | *Giantslayer* | 26.636 |
| *Authority* và *Ripping Blade*, 3 điểm | *Lightning Rod* | 28.200 |

Codex dừng sau dòng đầu tiên. Cả hai còn chỉ ra việc phải tự làm trong game: thiếu Fire và Lightning Resistance, bật 3 charm mà chỉ có 2 ô, dễ hết mana. VPoe2 đo lại file kết quả của Antigravity và ra đúng số đó.

**Đọc con số này thế nào:** đây là DPS đơn mục tiêu do pob2 tính, chưa gồm hai hiệu ứng pob2 không mô phỏng. Build đã tối ưu sẵn sẽ tăng ít hơn nhiều, và mỗi lần chạy AI có thể chọn khác nhau.

## Chọn AI

| AI | Tài khoản miễn phí | Ghi chú |
|---|---|---|
| [Codex](#codex) | Dùng được, có hạn mức | Nằm trong app ChatGPT cho Windows |
| [Antigravity](#antigravity) | Dùng được, hạn mức tính theo tuần | Của Google |
| [Grok Build](#grok-build-cursor-cũ) | Dùng được, có hạn mức | Tên mới của Cursor |
| [Claude Code](#claude-code) | Không | Cần gói trả phí |
| [Gemini CLI](#gemini-cli) | Không | Chỉ còn cho tài khoản tổ chức hoặc API key. Tài khoản cá nhân dùng Antigravity |
| ChatGPT, Gemini, Claude trên web | Dùng được | Chỉ gợi ý được build, xem [AI chỉ chat](#ai-chỉ-chat) |

## Chuẩn bị một lần

1. Cài pob2. Trong VPoe2, vào Cài đặt → Dữ liệu & sự cố, bấm **Cập nhật tất cả**. Không dùng VPoe2 thì mở PowerShell, dán lệnh này rồi nhấn Enter.
   ```powershell
   irm https://raw.githubusercontent.com/Path-of-Agents/pob4agents/main/install-poe2.ps1 | iex
   ```
2. Mở cửa sổ PowerShell **mới**, gõ `pob2 --version`. Thấy số phiên bản là được. Nếu cài bằng lệnh thì chạy thêm `pob2 update` một lần.
3. Tạo một thư mục trống, ví dụ `Documents\poe2-ai`. Đừng dùng thư mục có giấy tờ hay file riêng.

## Làm một build

1. **Tìm build gốc.** Trên [poe.ninja](https://poe.ninja/poe2/builds), tìm nhân vật gần với thứ bạn muốn chơi, bấm **Copy PoB Code**. Mở Notepad, dán vào, lưu thành `build-in.txt` trong thư mục vừa tạo. Nếu có link dạng `pobb.in/…` hoặc `poe.ninja/poe2/pob/…` thì dùng link đó, khỏi cần file.
2. **Lấy câu lệnh.** Trong VPoe2: **Build → Chọn build → Nhờ AI dựng build**. Chọn class, lối chơi, ngân sách, dán link nếu có, bấm **Chép câu lệnh**.
3. **Mở thư mục đó trong AI**, dán câu lệnh, gửi. Cách mở của từng AI ở bên dưới.
4. **Duyệt quyền.** AI xin chạy `pob2` ngoài sandbox: đồng ý. Xem [Nên cho quyền gì](#nên-cho-quyền-gì).
5. **Trả lời câu hỏi.** AI báo số hiện tại, các hiệu ứng pob2 chưa tính, rồi hỏi phải giữ gì. Ví dụ: `Đồng ý. Giữ hết unique và ascendancy, làm tiếp.`
6. **Lấy kết quả.** Mở `build-out.txt`, `Ctrl+A`, `Ctrl+C`, dán vào **Tạo build mới** trong VPoe2 rồi bấm **Đọc**. VPoe2 đo lại DPS và EHP, nên so với số AI báo.

### Nên trả lời AI thế nào

AI hỏi lại một lần, sau khi đọc build. Trả lời gọn trong một tin nhắn, ví dụ:

| Bạn muốn | Nhắn |
|---|---|
| Để AI tự chọn | `Đồng ý, chấp nhận số đo. Giữ hết unique, ascendancy và skill chính. Làm tiếp.` |
| Trâu hơn, không cần thêm DPS | `Đồng ý. Ưu tiên EHP và kháng, DPS giữ nguyên là được.` |
| Rẻ, ít tẩy điểm | `Đồng ý. Đổi tối đa 8 điểm passive, không đổi đồ.` |
| Hỏi thêm sau khi xong | `Ô đồ nào đang yếu nhất, cần chỉ số gì? Chạy pob2 để đo, đừng đoán.` |

Đừng nhắn "đồng ý" khi chưa đọc danh sách hiệu ứng AI nêu: đó là phần sức mạnh mà con số không thấy được.

### Tiết kiệm hạn mức miễn phí
- Một build tốn hai lượt: một lượt đọc, một lượt sửa. Câu lệnh đã giới hạn số lệnh và dặn AI không đọc thêm tài liệu.
- Mỗi build mở một cuộc trò chuyện mới. Chat càng dài, mỗi lượt càng tốn.
- Trả lời đủ trong một tin nhắn, gồm việc muốn làm và thứ phải giữ.
- Để mức suy nghĩ (effort) thấp hoặc vừa là đủ.
- Hết hạn mức giữa chừng: khi hạn mức hồi lại, mở đúng cuộc trò chuyện đó, nhắn `làm tiếp`.

## Từng AI

### Codex
1. Cài [app ChatGPT cho Windows](https://learn.chatgpt.com/docs/windows/windows-app), hoặc chạy `winget install --id 9PLM9XGG6VKS -s msstore`. Đăng nhập.
2. Chọn **Codex** ở ô chọn sản phẩm, rồi mở thư mục của bạn.
3. Nút quyền nằm dưới khung chat: chọn **Ask for approval** để tự duyệt từng lệnh, hoặc **Approve for me** để Codex tự xét. Đừng chọn **Full access**.

Thích dùng terminal thì [cài Codex CLI](https://learn.chatgpt.com/docs/codex/cli), mở PowerShell trong thư mục đó rồi gõ `codex`. Đổi quyền bằng `/permissions`.

Sandbox của Codex chặn mạng và chặn thư mục của pob2. Lệnh `pob2` phải chạy ngoài sandbox, và Codex sẽ hỏi bạn việc này.

### Antigravity
1. Cài từ [antigravity.google/download](https://antigravity.google/download), đăng nhập bằng tài khoản Google.
2. Bấm biểu tượng **New Project** (thư mục có dấu cộng) → **Add Folder** → chọn thư mục của bạn → **Create**. Có hỏi chế độ thì chọn **Local mode**.
3. Để quyền ở **Request Review** (mặc định). Đừng chọn **Turbo**.

Bản terminal: cài bằng `irm https://antigravity.google/cli/install.ps1 | iex`, vào thư mục đó rồi gõ `agy`.

### Grok Build (Cursor cũ)
Cursor đổi tên thành Grok Build cuối tháng 11/2026.
1. Cài từ [cursor.com/download](https://cursor.com/download), đăng nhập.
2. **File → Open Folder**, chọn thư mục của bạn. Mở khung Agent bằng `Ctrl+I`.
3. Vào **Settings → Agents → Approvals & Execution**, để **Auto-review** hoặc **Allowlist**. Đừng chọn **Run Everything**.

### Claude Code
1. Cần gói Pro trở lên. Cài [app Claude](https://code.claude.com/docs/en/desktop-quickstart) rồi mở tab **Code**, hoặc cài bản terminal bằng `irm https://claude.ai/install.ps1 | iex`.
2. Trong app: chọn **Local** và thư mục của bạn. Trong terminal: vào thư mục đó rồi gõ `claude`.
3. Mỗi lần nó hỏi chạy `pob2`, chọn **Yes**. Claude Code trên Windows không có sandbox, nên đọc lệnh trước khi đồng ý.

### Gemini CLI
Từ 18/06/2026, Gemini CLI [không còn phục vụ](https://geminicli.com/docs/) tài khoản cá nhân miễn phí và Google One. Bạn dùng Antigravity. Nếu có Gemini API key hoặc tài khoản tổ chức thì cài bằng `npm install -g @google/gemini-cli` (cần Node 20 trở lên), vào thư mục đó rồi gõ `gemini`.

## AI chỉ chat
AI trên web hay điện thoại không chạy được pob2. Mã PoB và số DPS mà nó tự viết ra thường sai.
1. Trong **Nhờ AI dựng build**, chọn **AI chỉ chat**, bấm **Chép câu lệnh**, dán vào khung chat.
2. Chọn một build được gợi ý. Lên poe.ninja lọc theo class và skill AI đưa, mở một nhân vật tương tự.
3. Bấm **Copy PoB Code**, dán vào **Tạo build mới** trong VPoe2.

## Nên cho quyền gì

| AI xin | Trả lời |
|---|---|
| Chạy `pob2 …` | Cho. Đọc hết dòng lệnh: sau `pob2` không được có `;`, `&&` hay lệnh khác |
| Tạo `spec.json`, `build-out.txt` trong thư mục của bạn | Cho |
| Đọc hoặc sửa file ngoài thư mục đó | Không |
| Cài phần mềm, chạy script tải về, xoá file | Không |
| Tên tài khoản, mật khẩu, `POESESSID` | Không bao giờ. pob2 không cần để làm việc này |

Đừng bật chế độ chạy mọi thứ không hỏi (Full access, Turbo, Run Everything). Đừng dán tên tài khoản, nội dung kho đồ hay đoạn chat trong game cho AI.

## Lỗi hay gặp

| Bạn thấy | Làm gì |
|---|---|
| Không có lệnh `pob2` | Tắt hẳn app AI rồi mở lại, vì nó chưa thấy lệnh mới cài |
| `POE2-RUNTIME-DIR-PERMISSION`, `EPERM`, `POE2-ENGINE-NOT-FOUND` | Lệnh đang chạy trong sandbox. Nhắn: `Xin quyền chạy pob2 ngoài sandbox` |
| `POE2-IMPORT-ERROR … HTTP GET` | Sandbox chặn mạng, hoặc link hỏng. Cho chạy ngoài sandbox, hoặc dùng `build-in.txt` |
| `RED-TEXT-GATE`, `RED_TEXT_GATE_REQUIRED` | Build có hiệu ứng pob2 chưa tính, nên số thật có thể khác. pob2 chỉ làm tiếp khi bạn đồng ý: trả lời AI là bạn chấp nhận và muốn giữ gì |
| DPS bằng 0 | pob2 chưa tính được skill chính. Trong VPoe2, chọn Skill chính khác |
| Lấy một passive mà DPS tăng vọt, lệch xa số trong `tree plan` | Lỗi của pob2, hay gặp với Master at Arms: node của Weapon Set 3 bị chuyển thành node chung. Câu lệnh đã dặn AI tự kiểm và hoàn tác; nếu nó bỏ sót, bảo nó `pob2 undo`. Với build Master at Arms, AI thường chỉ sửa được gem và chỉ ra lỗi |
| AI đưa số mà không chạy lệnh | Đừng tin. Nhắn: `Chạy pob2 để đo lại` |

## Muốn làm nhiều hơn
pob2 có sẵn hướng dẫn đầy đủ cho AI (craft, giá, waystone). Mở PowerShell trong thư mục của bạn rồi chạy:
```powershell
pob2 setup
```
Nó chép hướng dẫn vào `.agents\skills` (Codex, Antigravity, Grok Build) và `.claude\skills` (Claude Code) của thư mục đó. Bản này viết bằng tiếng Trung và khá dài, nên tốn hạn mức hơn. Chỉ chỉnh build thì không cần.
