# Khóa Thần Niệm và Tẩy Niệm — 27/11/2026

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

Phạm vi: `src/systems/inventory.rs`, policy dùng chung với `social_activities::market_item_error` / `social_market::tradable`, và nhật ký giao dịch JSON hiện có. Đây là triển khai theo luật client public nhìn thấy, không phải chứng nhận toàn bộ game hay backend public.

## Nguồn đối chiếu

Snapshot `artifacts/parity/public/tutienpixel/7b5c47a2d0ae0a31.js` có SHA-256 `0f4185895dda26b13bed97fedb4715061fde09988c0207bc05601676c06b21df`, được ghi trong manifest ngày 27/11/2026. Có thể tra lại bản chia module ở `frontend/src/engine/02_items_skills_and_quests.js` (`Inventory.tayNiemLoi`, `tayNiem`, hàm `y` và `unequip`) và `03_cultivation_and_game_systems.js` (`Market.whyNot`).

- `TAY_NIEM_PHU = "tay_niem_phu"`. Chỉ trang bị có `slot`, có ít nhất một bản sao liên kết trong túi, qua được `Market.whyNot`, và có một phù mới được gỡ khóa.
- Mỗi lần thành công tiêu thụ một phù theo luật bound-first và giảm một bản sao liên kết của trang bị. Không tăng số lượng trang bị, không thay món đang mặc, không thay tiền, không bỏ khóa tiến trình vĩnh viễn của Market.
- Trang bị được thay ra hoặc tháo vào túi luôn tăng một bản sao liên kết. Không thể gỡ khóa bằng cách mặc rồi tháo. Khi chọn cùng loại đang mặc, vẫn cần một bản sao thực trong túi như hàm `y` public.
- Luồng mạng public gửi `item.tayNiem` với `itemId`; `Gateway.cmd` bọc yêu cầu bằng `rid` tăng dần trong một kết nối. Server gắn biên nhận vào phiên WebSocket do chính server cấp và `rid`, kèm fingerprint lệnh/vật phẩm. Gửi lại cùng yêu cầu trả kết quả cũ; một `rid` mới vẫn có thể gỡ thêm một bản sao nếu còn đủ phù. Phiên mới có không gian `rid` mới; không diễn giải mọi lần người dùng bấm lại là cùng một giao dịch.

## Triển khai và lưu trữ

Tẩy Niệm và mở hộp chạy dưới thứ tự khóa `market_lock` → room → `account_save_lock`. Server dùng số lượng túi, bound và catalog của mình; bỏ qua `qty`, `bound` hay giá trị kết quả do client tự thêm. Giao dịch dùng `AppState::transact_market`: trong nhánh này market không thay đổi, nhật ký lưu cùng snapshot tài khoản, biên nhận và escrow hiện hành để phục hồi trước mọi writer mới. Chỉ xác nhận thành công sau commit. Journal đã công bố được giữ làm nguồn phục hồi nếu bước vật hóa snapshot lỗi.

Nếu rename journal đã thành công nhưng cả fsync thư mục lẫn lần thử đồng bộ ngay sau đó lỗi, không thể hoàn tác một snapshot có thể được phát lại sau restart. Handler gửi hành trang hiện tại và `ok:false, code:inventory_persistence_pending, applied:true`; không báo thất bại rồi khuyên tạo giao dịch mới. Phát lại cùng `rid` phải giải quyết journal trước khi đọc biên nhận và xác nhận thành công. Client không thể giả session bằng trường payload. Cache giữ 128 kết quả mỗi phiên và một high-water mark để yêu cầu cũ đã bị đẩy khỏi cache không tiêu thêm vật phẩm. Đây là bảo vệ truyền lại của protocol hiện có, không phải bằng chứng endpoint gốc có cùng thiết kế lưu trữ.

Chế độ PostgreSQL từ chối trước khi thay đổi do chưa có transaction SQL tương ứng. Việc đổi/tháo trang bị vẫn theo cơ chế checkpoint hiện hành của các lệnh inventory; báo cáo này không nâng cơ chế đó thành giao dịch SQL hoặc cam kết bền vững sau mọi mất điện.

Để tránh mất vật phẩm với save legacy có stack đạt trần biểu diễn `u32::MAX`, server từ chối trả thêm món trước khi đổi/tháo. Đây là biện pháp giữ dữ liệu, không phải khẳng định trần stack public là `u32::MAX`.

## Kiểm thử

Các test Rust dùng dữ liệu/tài khoản tạm: tiêu thụ phù bound-first và gỡ từng bản sao; đọc lại file trước khi đối chiếu state; từ chối item sai, đồ không phải trang bị, đồ chỉ đang mặc, thiếu bound/phù và khóa Market; lỗi kho lưu không tiêu phù hoặc phát state thành công; yêu cầu đồng thời không vượt số phù; đổi/tháo giữ bound; tràn số/ô trống không mất món. Các regression bổ sung gồm lỗi fsync sau publish và lỗi recovery tiếp theo cho cả Tẩy Niệm/mở hộp, replay/collision/rid không hợp lệ, cache eviction, session giả và kết nối mới, cùng WebSocket thật đọc lại file sau replay. Kết quả toàn bộ lần chạy sau cùng nằm trong `../VERIFICATION_2026-11-27.md`.
