// Câu lệnh để nhờ AI ngoài app chỉnh build. App chỉ chép chữ, không gọi AI (docs/ai-build.vi.md).
// Ngắn và nêu sẵn từng lệnh: bản miễn phí của Codex, Antigravity tính hạn mức theo lượng việc.

export type AiKind = "run" | "chat";
export interface AiAsk {
  kind: AiKind;
  /** Rỗng: để AI chọn. */
  cls: string;
  style: string;
  budget: string;
  /** Link build công khai; rỗng: chưa có. */
  base: string;
}

export const CLASSES = ["Druid", "Duelist", "Huntress", "Mercenary", "Monk", "Ranger", "Shadow", "Sorceress", "Warrior", "Witch"];

/** Chỉ nhận link chia sẻ không chứa tên tài khoản hay nhân vật. */
export const isShareLink = (s: string) => /^https:\/\/(pobb\.in\/[\w-]+|poe\.ninja\/poe2\/pob\/[\w-]+)\/?$/.test(s.trim());

export function aiPrompt(a: AiAsk): string {
  const style = a.style.trim() || "chưa nói, hãy hỏi tôi một câu";
  const want = ["YÊU CẦU", `- Class: ${a.cls || "bạn gợi ý"}`, `- Lối chơi: ${style}`, `- Ngân sách: ${a.budget}`];
  const find = [
    "Với mỗi build, ghi:",
    "- Ascendancy, skill chính, các support quan trọng, vì sao hợp yêu cầu.",
    "- Điểm yếu và món đồ bắt buộc phải có.",
    "- Cách lọc trên poe.ninja (PoE2 → Builds): class, skill chính, level, để tôi tìm nhân vật tương tự.",
  ];
  if (a.kind === "chat") {
    return [
      "Tôi chơi Path of Exile 2 bản 1.0. Trả lời ngắn gọn bằng tiếng Việt, tên gem, item, passive giữ tiếng Anh.",
      "", ...want, "",
      "Gợi ý 3 build hợp yêu cầu, xếp từ hợp nhất. Tra được web thì chỉ dùng thông tin của bản 1.0 và kèm link.",
      ...find, "",
      "LUẬT",
      "- Đừng tạo mã PoB: mã do chat viết ra không dùng được. Tôi sẽ lấy mã thật bằng nút Copy PoB Code trên trang nhân vật ở poe.ninja, rồi dán vào VPoe2 để đo.",
      "- Đừng đưa số DPS hay EHP. Điều không chắc còn đúng ở bản 1.0 thì nói là không chắc.",
      "- Đừng hỏi tên tài khoản, mật khẩu hay POESESSID.",
    ].join("\n");
  }
  const intro = "Giúp tôi chỉnh một build Path of Exile 2 bản 1.0 bằng pob2 (Path of Building 2 dạng dòng lệnh, đã cài trên máy này). Trả lời bằng tiếng Việt, tên gem, item, passive giữ tiếng Anh.";
  const base = a.base.trim();
  const src = base || "@build-in.txt";
  const start = base
    ? [`- Build gốc: ${base}`]
    : [
        "- Build gốc: mã PoB trong file build-in.txt ở thư mục này. Chỉ nạp bằng lệnh bên dưới, đừng mở ra đọc.",
        "",
        "Nếu không có file build-in.txt thì đừng dựng từ đầu. Gợi ý 3 build hợp yêu cầu, chỉ tôi bấm Copy PoB Code trên poe.ninja và lưu thành build-in.txt, rồi dừng.",
        ...find,
      ];
  return [
    intro, "", ...want, ...start, "",
    "LƯỢT 1: CHỈ ĐỌC",
    `1. pob2 load "${src}" --target main`,
    "2. pob2 diagnose --target main",
    "3. pob2 skills --target main",
    "Rồi báo tôi thật gọn: DPS, EHP, kháng; lỗi của build (thiếu attribute, thừa gem group, thừa điểm passive); các hiệu ứng pob2 chưa tính (mục RED-TEXT-GATE), nói rõ là bạn sẽ giữ nguyên chúng. Hỏi tôi: chấp nhận số đo thiếu các hiệu ứng đó không, và món đồ, passive nào phải giữ. DỪNG chờ tôi trả lời.",
    "",
    "LƯỢT 2: SAU KHI TÔI TRẢ LỜI",
    "Tôi đồng ý ở trên thì cảnh báo RED-TEXT-GATE lặp lại chỉ là lời nhắc: cứ làm tiếp, đừng hỏi lại, đừng thêm --red-text-ack.",
    "1. pob2 tree inspect --target main (dòng Points: còn bao nhiêu điểm chưa dùng)",
    "2. pob2 tree plan --target main (passive nên lấy, nên bỏ, kèm số đo; chạy khoảng 15 giây, chờ nó xong)",
    "3. Chọn tối đa 4 thay đổi hợp yêu cầu, sửa lỗi của build trước, tăng DPS sau. Làm từng cái một:",
    "   Lấy node: pob2 what-if tree --tree-node <id> --apply --target main (<id> là số sau dấu # ở mục (b) của tree plan; pob2 tự lấy cả đường đi)",
    "   Bỏ node: ghi {\"tree\":{\"tree_node\":<id>,\"remove\":true}} vào spec.json, rồi pob2 what-if apply --spec-file spec.json --apply --target main",
    "   Gem (đếm từ 1): pob2 what-if skill --gem-group <n> --gem-index <n> --gem-level <n> --apply --target main (tắt gem: --gem-enabled false)",
    "4. Ngay sau mỗi lần sửa node: pob2 tree inspect --target main. Số Ascendancy phải giữ nguyên; lấy node thì số Passives phải tăng đúng bằng số điểm ghi trong tree plan. Sai là pob2 đã đổi nhầm node khác (hay gặp với Master at Arms): chạy ngay pob2 undo --target main rồi thử node khác. Số đo không tốt hơn cũng undo.",
    "5. pob2 summary --target main",
    "6. pob2 export --target main --out build-out.txt",
    "7. pob2 stop",
    "Báo tôi: bảng trước và sau; đã đổi gì, vì sao; việc tôi phải tự làm trong game; điều chưa chắc. Nhắc tôi mở build-out.txt, chép hết rồi dán vào VPoe2: Build → Chọn build → Tạo build mới. Đừng in mã ra đây.",
    "",
    "LUẬT",
    "- pob2 cần mạng và thư mục riêng, không chạy được trong sandbox: xin quyền chạy ngoài sandbox ngay từ lệnh đầu. Chỉ xin cho pob2.",
    "- Mỗi lần đúng một lệnh pob2, đọc xong mới chạy lệnh sau. Đừng nối bằng ; hay &&.",
    "- Không có lệnh pob2 thì dùng: & \"$env:LOCALAPPDATA\\pob4agents2\\bin\\pob2.exe\". Vẫn không có thì dừng, bảo tôi cài từ https://github.com/Path-of-Agents/pob4agents",
    "- Báo chưa nạp build (NO-BUILD) thì nạp lại rồi làm tiếp.",
    "- Số chỉ lấy từ pob2, không đoán. Thứ pob2 chưa tính thì ghi \"chưa đo được\".",
    "- Đừng dùng --red-text-ack hay --custom-mods.",
    "- Chỉ lấy thêm node khi còn điểm (số \"unallocated\" ở dòng Points). Hết điểm thì bỏ node thừa trước, theo mục (a) của tree plan.",
    "- Tiết kiệm lượt: đừng đọc skill hay tài liệu, đừng tra web, đừng viết script, tối đa 20 lệnh, chừa 3 lệnh cuối cho summary, export, stop.",
    "- Đừng mở file ngoài thư mục này. Đừng hỏi tên tài khoản, mật khẩu hay POESESSID.",
  ].join("\n");
}
