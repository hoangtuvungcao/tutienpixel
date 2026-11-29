# Hũ nhu cầu Hắc Thị

Client public, module `HacThi` (#70) và hướng dẫn Hắc Thị, xác nhận mỗi món có hũ riêng, hồi đầy trong 24 giờ và bán càng nhiều thì giá càng giảm. Trạng thái native là `hacThi.ho[id] = { con, at }`. Nguồn public không cung cấp dung lượng hũ, bảng giá cơ sở hoặc đường giá của server gốc.

Bản local dùng 20 đơn vị mỗi hũ, hồi tuyến tính liên tục trong 24 giờ. Giá từng đơn vị giảm tuyến tính theo phần còn lại trong hũ, từ 100% xuống sàn 50% giá cơ sở local; giá nguyên được làm tròn xuống. Một lô được tính theo tổng giá từng món liên tiếp, nên tách lô không tạo giá tốt hơn ở cùng thời điểm. Giao diện lấy tổng giá lô từ backend để hiển thị đúng lượng phiếu/Linh Thạch trước khi gửi. Các giá trị cân bằng này là lựa chọn local, không phải công thức private đã khôi phục.

Không đặt lại hũ lúc nửa đêm. Backend lưu tín dụng nhu cầu bằng số nguyên và giữ mốc thời gian không lùi để reconnect, restart, retry hoặc đồng hồ lùi không tự phục hồi hạn mức. Nhu cầu, Tay Nải, ví, điểm và biên nhận cùng giao dịch nhân vật; lỗi lưu không tiêu hao một phần lô. Dữ liệu local cũ chỉ lưu tổng bán theo ngày: phần đã dùng được giữ và thời điểm bán cuối được ước lượng bảo thủ là thời điểm muộn nhất trong ngày đã ghi, giới hạn bởi lúc chuyển đổi. Không thể phục dựng thời điểm bán lịch sử chưa lưu.

Phiếu bán hàng dùng tỷ lệ public 80% / 20 Linh Thạch mỗi phiếu, giữ đến hai chữ số thập phân; 20% còn lại trả bằng Linh Thạch nguyên. Mỗi phiếu bán kiếm được cộng một Hắc Danh như hướng dẫn public. Thưởng hộ tống được xử lý riêng, không làm tăng hạn mức phiếu bán hoặc Hắc Danh.

Khi hũ còn dưới một đơn vị, lệnh Cống chuyển hàng thành điểm BXH local, không tăng ví hoặc Hắc Danh và không dùng thêm nhu cầu. Hạn mức Cống vẫn là 20 mỗi món/ngày Việt Nam, tương thích `congNgay.mon`. Public không công bố hạn mức này hay công thức điểm; local tiếp tục dùng tổng giá cơ sở chia 20 cho điểm Cống. BXH local không tái dựng hoặc phát thưởng mùa Hắc Thị public đã kết thúc.
