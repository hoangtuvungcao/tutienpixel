# Tiệm Chiến Huân Lãm Làng — 2026-11-27

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

## Phạm vi và nguồn

`src/systems/social_lam_lang.rs` thực hiện đúng nhánh cửa hàng độc lập với bí cảnh. Nguồn là `LamLang.TIEM` và UI `LamLangUI` trong bản public lưu tại `artifacts/parity/public/tutienpixel/7b5c47a2d0ae0a31.js` (đường dẫn tính từ thư mục gốc chứa hai game).

Đã trích biểu thức mảng `_.TIEM=[...]` trực tiếp từ archive và so sánh JSON: **20/20 dòng trùng toàn bộ `world_data.LamLang.TIEM`**, gồm mã, item, số lượng, giá, nhóm và cờ khoá. Không suy diễn phần `so_kin` của trận đấu Lãm Làng.

Lệnh UI thực tế là **`lamlang.doi`**, payload `{ma,requestId}`; Gateway gắn `rid`. Callback lấy `chienHuan` kiểu số để làm mới số dư. Không có lệnh public `lamlang.mua` trong nhánh này.

## Hành vi đã viết

- Giá, số lượng, item và khoá lấy duy nhất từ catalog máy chủ; bỏ qua giá/qty/item/khoa do client gửi. Chỉ đổi một dòng cho mỗi yêu cầu.
- Tiêu vật phẩm `LamLang.CHIEN_HUAN` trong túi; không dùng Linh Thạch hoặc Cống Hiến. Kiểm tra kiểu số và số dư trước khi tiêu.
- 20 dòng đúng public; Huyền Thiết Khoáng nhận 5 với giá 8, Ngưu Sừng/Nanh Hổ/Yêu Đan Cấp 1 là đồ khoá, 17 dòng còn lại không tự gắn khoá.
- Stage toàn bộ thay đổi trong save clone; kiểm tra stack 9999 và sức chứa sau khi tiêu tiền. Tiêu hết Chiến Huân có thể giải phóng một ô cho vật phẩm mới. Tôn trọng canonical `bagSlots` và công thức fallback cờ túi cũ.
- Giữ binding cũ, tiêu bound currency trước, không lan binding của tiền sang hàng không khoá.
- Không tự thêm điều kiện giới tính, cảnh giới hoặc thành viên tông: UI vẫn cho bấm mua y phục nam, ghi giới tính cho lúc trang bị; UI nói Chiến Huân theo nhân vật, rời tông vẫn giữ. Không thêm cổng NPC không có trong luật public đã thấy.
- `requestId` phải là chuỗi không rỗng, tối đa 128 byte và gắn với `ma`. Lưu 128 receipt gần nhất; replay cập nhật số dư hiện tại và không tiêu lại. Khi có active session, dùng session do server quản lý cùng `rid` hợp lệ; high-water mark từ chối rid cũ kể cả receipt đã được dọn. Receipt còn lưu tiếp tục nhận diện retry qua reconnect; đây không phải ledger vô hạn cho mọi requestId cũ sau khi bị dọn và đổi session.
- `transact_market` lưu currency, item và receipt cùng journal account. Tra receipt sau recovery, chỉ đẩy state/success sau commit. Lỗi chưa publish giữ save cũ; lỗi đã publish giữ state canonical, trả `applied:true,pending:true`, chỉ dẫn dùng lại đúng requestId.
- PostgreSQL từ chối như các giao dịch account dùng journal hiện tại. Không giả thành công.

## Tích hợp đã ghép

1. `social_activities.rs` đã đăng ký module và dispatch **chỉ** `lamlang.doi` trước fallback.
2. Router giữ `state.market_lock` trước room write lock cho `lamlang.doi`, truyền nguyên `rid` Gateway. `handle` gọi `transact_market` một lần.
3. `lamlang.xem/mo/vao/roi/the/...` còn đóng khi chưa có lifecycle thật. Module này không tuyên bố bí cảnh đã chạy.
4. `market_persistence.rs` đã có kiểm thử fsync publish `[2,3]`, sau đó lỗi recovery `[1]`: lần đầu pending/applied + canonical state, retry tiếp tục báo applied khi chưa recovery được, replay đúng requestId sau recovery không tiêu thêm.
5. `ws.rs` kiểm tra qua socket thật với dòng `phu_thanh_tam`: sáu Chiến Huân còn ba sau mua, retry cùng requestId/rid mới vẫn còn ba, mã yêu cầu mới còn không; đọc lại disk sau mỗi lần.
6. `LamLangUI` giữ requestId theo tài khoản và mặt hàng qua phản hồi thiếu/retryable/pending, đóng/mở cửa hàng và offline rồi thử lại thủ công; ACK cũ không giải phóng yêu cầu mới hoặc sửa UI của tài khoản khác. Không tự gửi lặp.

## Kiểm chứng

Đã `rustfmt` và đọc lại mã; static catalog extraction/JSON equality xác nhận 20 dòng. Có 11 test mới: toàn catalog, giả payload, thiếu tiền/sai kiểu, sức chứa sau tiêu tiền, túi canonical/legacy/stack có sẵn, stack overflow, binding, replay đổi mã, session/rid và receipt eviction, journal không phục hồi được, receipt đã áp dụng nhưng retry vẫn lỗi recovery phải tiếp tục trả `applied:true`.

Root đã chạy đạt cả 11 test module, kiểm thử lỗi fsync và WebSocket ở trên trong lượt backend ghi tại `../artifacts/implementation/tests-admin-timeout-2026-11-27.log`; lượt đó có một timeout admin không thuộc cửa hàng, chạy lại riêng đã đạt. Chín regression LamLang UI đạt trong bộ `test:market` tổng 22/22 ngày 27/11/2026. Kết quả toàn bộ trạng thái cuối được ghi riêng tại `../VERIFICATION_2026-11-27.md`, không suy từ các kết quả riêng này thành chứng nhận toàn sản phẩm.

## Giới hạn

Không mở bí cảnh Lãm Làng và không trả status như thể đang có một lượt thật. Nhiều thông số combat của LamLang trong public bị che hoặc materialize thành giá trị thay thế; shop là nhánh xác định đầy đủ có thể hoàn thiện độc lập.
