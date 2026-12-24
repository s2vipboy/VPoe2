# Craft kiếm 2 tay cho Charged Slash Knight

Nguồn số: `pob2 craft plan-v2` (engine `ssp_v2`, PoE2 1.0.0), chạy 12/12/2026. Tỷ giá lúc đó: 1 Divine ≈ 43.1 Exalted
(poe2brain `econ rates`, poe.ninja). **Mọi xác suất là xấp xỉ**: pob2 ghi `confidence=unmeasured` vì 1.0 chưa có spawn weight
chính thức cho kiếm 2 tay. Giá currency đổi theo ngày.

Base: **Dread Longsword** (cần level 61, implicit "Intimidate enemies in your Presence on kill"), item level 75+.
Kho đồ của bạn đang trống (chưa có nhân vật), nên chưa đối chiếu được — khi có đồ, ghi `inventory.json` (mẫu ở
`schema/example-inventory.json`) rồi gọi `/poe2-craft` để xem thiếu gì.

## Lộ trình A — tiết kiệm (khuyên dùng khi mới vào map)
Mục tiêu: % increased Physical Damage (tier 5 trở lên) + Adds Physical Damage (tier 5 trở lên).
Chi phí kỳ vọng **~28 Exalted** · P50 21 · P80 45 · P95 81 · trung bình ~21 lần bấm, ~10 lần làm lại từ đầu.

1. Kiếm trắng (Normal) Dread Longsword, item level 75+. Nhặt hoặc mua base rẻ.
2. **Greater Orb of Transmutation** → cần ra % increased Physical Damage. Mỗi lần ~4.6%.
   - Ra món magic chỉ có 1 suffix (~57%): dùng **Orb of Augmentation** thêm prefix, hy vọng ra % phys.
   - Ra prefix khác (~32%): bỏ, lấy kiếm trắng khác làm lại.
3. **Essence of Abrasion** (~1 Exalted) → chắc chắn thêm Adds Physical Damage và lên Rare.
4. Tuỳ chọn: Exalted Orb thêm mod (tốc đánh, +level melee). Chưa tính trong chi phí trên.

## Lộ trình B — kiếm tốt (khi đã có thu nhập)
Mục tiêu: % phys tier 3+, flat phys tier 4+, và một trong: tốc đánh tier 3+ hoặc +4 level melee.
Chi phí kỳ vọng **~160–185 Exalted (~4 Divine)** · P50 ~130 · P80 ~300 (~7 Divine) · P95 ~540.
Với ngân sách ~5 Divine thì lộ trình này có ~20% khả năng vượt ngân sách — chỉ làm khi dư tiền.

1. **Greater Orb of Transmutation** trên kiếm trắng → % phys tier 3+ (~4.6%). Trượt thì làm lại từ kiếm trắng khác.
2. **Perfect Orb of Augmentation** → tốc đánh tier 3+ (~6.7%). Trượt: cứu bằng **Greater Essence of Haste**.
3. **Essence of Abrasion** → flat phys (chắc chắn).

## Mua hay craft
pob2 chưa so được với giá chợ (không ánh xạ được mod tốc đánh sang Trade). Trước khi craft lộ trình B, xem chợ: kiếm có
% phys + flat phys + tốc đánh tương đương mà rẻ hơn ~4 Divine thì mua.

## So với kiếm đang dùng trong build mẫu
Kiếm mẫu (Ghoul Thirst): 173% phys (T3), +125 accuracy, 15–28 flat phys (T5), 23% tốc đánh (T2) — ngang lộ trình B.
Lộ trình A cho kiếm yếu hơn kiếm mẫu; DPS sẽ thấp hơn 11 453 (chưa đo vì chưa biết số roll cụ thể).
