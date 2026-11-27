# Đối chiếu Hư Thiên/Sỹ Sách Điện — 2026-11-27

## Phần đã thực hiện

`src/systems/social_hu_thien.rs` thay phản hồi chung của `huthien.xem` bằng trạng thái **tra cứu**: lịch Việt Nam, tư cách cơ bản từ roster tông thật, lý do đóng và quy tắc public. `moCua:false,conNhan:false,coBang:false,chiDoc:true`: chưa tạo phiên hay danh sách chốt. Không dựng roster hiện tại rồi nhận là snapshot 20:00. Cache `sect_id/sect_name` và payload không quyết định tư cách; kiểm tra tuổi tông/thành viên, cảnh giới đã biết và người còn sống.

`HuThienUI` hiển thị lý do đóng do server cung cấp, kể cả trong lịch MO; không còn báo đang mở khi runtime chưa có. Nút vào bị khóa và sổ không giả đã chốt. Các lệnh gameplay `huthien.*` trả lỗi, không tiêu tài nguyên, tạo phòng hoặc phát thưởng.

## Luật đã có nguồn

Nguồn ban đầu: module #74, `HuThienUI`, `world_data.HuThien`, bốn map và `ENEMY_DEFS`. Lịch Thứ Năm: chốt 20:00, vào 20:16–20:36, đóng 20:46; tông/thành viên 3 giờ, cần 3 người đủ tư cách, tối đa 20/tông, Luyện Khí 7. Ba Ngọc Phù mở Ải 1; Ải 1 đóng sau 15 phút; hai trụ sập mở hàng rào. Bảng thưởng top 1–3 và nhóm item đã public.

Đã đọc thêm `https://tutienpixel.online/sy-sach-dien` qua redirect từ tutien2d.com ngày 27/11. Nguồn xác nhận phù theo sát thương; hồi sinh 10 giây, tăng 10/lần, trần 90, khiên 5 giây; rớt mạng giữ chỗ 60 giây; một nạn nhân tính tối đa ba lần/kẻ hạ. Bài còn mô tả kho và Mật Thất: không được tiếp tục gọi mọi nguyên tắc đó là chưa biết. Câu cũ “22:20” lệch lịch; header và module #74 cùng xác nhận 20:36.

## Còn phải viết và phần thực sự chưa rõ

- **Thiếu triển khai local:** journal phiên/roster 20:00, admission/reconnect/exit, chuyển ải, vận/hủy/giữ/rơi đồ, hồi sinh, xếp hạng/claim tuần. Các thời gian và điều kiện public không cần người dùng cung cấp lại.
- **Thiếu dữ liệu chính xác:** bốn map có `enemies:[]`; `napQuai` là preload, không phải roster/toạ độ/lịch spawn. Thuật toán bổ sung Thủ Vệ, scaling boss, trọng số kho/bốc thăm và ngưỡng đóng góp chưa suy ra đầy đủ. Không biến `DO_CONG_BO` thành bảng rơi đều.
- Cần nối chiến đấu, fog, an toàn, PK theo tông và cấm trận cùng lifecycle trước mở cửa. Map/status không xác nhận một phiên gameplay đã chạy.

## Kiểm chứng

- `cargo test --bin tutienpixel-server hu_thien -- --nocapture`: **4/4**; lịch/boundary, tuổi/cảnh giới, roster thật/cache giả, từ chối gameplay không tạo roster/phòng/loot hoặc đổi save.
- `npm --prefix frontend run test:activities`: **2/2**; chạy module HuThien/HuThienUI thật trong DOM harness, thông báo đóng khi lịch MO và lỗi status.
- Log: `../artifacts/implementation/pixel-hu-thien-status-2026-11-27.log`, `pixel-hu-thien-ui-2026-11-27.log`. Chưa xác nhận hoạt động đầy đủ; xem [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md).
