# Tông Môn Chiến: khán giả ngoài đội

Khán giả dùng danh sách cặp đấu thật trong `tmc.xem` và `tmc.xemTran {capId}`. Danh sách lấy phiên native của người tham dự, chọn revision mới nhất rồi loại cặp đã kết thúc; không dựng trận NPC hoặc bật nút xem khi chưa có trận. Không cần thuộc tông tham dự.

Mỗi sân tối đa 30 khán giả ngoài roster, đúng hằng số public. Kiểm tra chỗ và ghi trạng thái được tuần tự hóa trong cùng máy chủ, kể cả khi người xem vào từ những bản đồ khác nhau. Chỗ của người ngắt kết nối giữ 45 giây theo chính sách local. Quá thời gian này phải xin chỗ lại; tick đưa phiên xem cũ về ngoài thay vì tạo người thứ 31. Đây là giới hạn cho một tiến trình máy chủ, không phải bảo đảm đồng bộ nhiều tiến trình dùng chung database.

Admission lưu đường về của chính người xem, con trỏ chuyển tới sân và cờ `tmcViewer` trong giao dịch nhân vật. Các hiệp tiếp theo giữ cờ khán giả, không đưa họ vào lựa chọn Tông Chủ/Trưởng Lão/hỗn chiến. `tmc.thoiXem`, rời sân hoặc kết thúc cặp đưa họ về bản đồ ban đầu; lỗi ghi không công bố thay đổi. Reconnect dùng cùng biên nhận, giữ đường về, kiểm tra phiên và chỗ còn hiệu lực.

Người xem không tốn lượt, không có mạng thi đấu, sát thương hay hạ sát. Admission kỹ năng, kiểm tra PvP và cả callback sát thương chậm/phản kích đều chặn gây hoặc nhận sát thương của khán giả. Họ không hỗ trợ người thi đấu và không nhận Chiến Huân, điểm/quỹ tông hoặc quà khi bấm nhận thưởng. Rời chế độ xem không đánh dấu bỏ trận cho bất kỳ thành viên nào trong roster thật.

Hồi quy trong `social_activity_tmc_tests.rs` bao gồm admission/leave lỗi lưu, chống nhận thưởng, giới hạn 30, thời gian giữ chỗ, restart, projection qua hiệp và chuyển bản đồ thực qua transport WebSocket. Các kiểm thử này không tự chứng nhận lịch vòng bảng, nhánh giải hoặc mọi chính sách của server public đã được tái dựng.
