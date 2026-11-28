# Bảng Phong Vân và Vinh Danh cục bộ

Máy chủ trả đủ chín bảng mà giao diện đang dùng: Tông Môn, Tu Sĩ, Boss,
Hạ Sát, Sỹ Sách Đỉnh, Chiến Trường, Tông Môn Chiến, Vết Nứt và Đại Hội.
`xephang.xem` trả toàn bộ hàng hợp lệ để giao diện tự chia trang mười hàng.
Đọc bảng không sửa tiến độ, cấp danh hiệu hoặc phát quà. Chỉ tên nhân vật
công khai được hiển thị; thiếu tên dùng “Tu sĩ”, không thay bằng tên đăng nhập.

## Nguồn điểm

Tu Sĩ xếp theo thứ tự cảnh giới trong catalog, sau đó kinh nghiệm ở cảnh giới
đó. Tông Môn dùng công thức Uy Danh công khai từ kinh nghiệm tông, Tông Môn
Chiến, Hạ Sát, Linh Thụ và Phong Địa. Điểm bằng nhau dùng tên và mã ổn định.

Các bảng hoạt động dùng sổ `flags.svRankings` đã được backend ghi trong cùng
giao dịch với hành động thật. Không suy điểm lịch sử từ tiền, số mạng quái,
túi đồ hoặc dữ liệu khách gửi:

- Boss chỉ tính lượng HP thực sự mất của Xích Long, Linh Hổ và Ma Báo tự nhiên.
  Bản sao trong hoạt động và quái luyện tập không tính.
- Hạ Sát, Tông Môn Chiến, Chiến Trường và Vết Nứt chỉ nhận lần hạ người thật
  cùng phiên đã được máy chủ nhận. Kiểm tra cả hai danh sách, bản đồ, khu,
  thời gian bắt đầu/kết thúc, quan chiến và trạng thái sống/chết. Hạ Sát và
  Tông Môn Chiến còn đòi hai tông khác nhau. NPC luyện tập không tính.
- Chiến Trường/Vết Nứt tính một nạn nhân tối đa một lần trong một trận.
  Hạ Sát/Tông Môn Chiến phân biệt từng lần chết thực sự bằng mốc trọng thương.
- Sỹ Sách Đỉnh tính HP thực mất của đỉnh cục bộ `htd_hu_anh` ở ải 3 (cũng
  nhận tên public `htd_dinh`). Đây là mô hình đỉnh cục bộ, không khẳng định
  trùng thuật toán phòng private. Checkpoint cộng dồn chống tính lại sau retry.
- Đại Hội chỉ tính bảng Trúc Cơ: thắng thật +10; thưởng hạng solo 100/50/30
  cho hạng 1/2/3–4, đội 50/25/15, nhân `min(1, số đấu thủ / 16)` và làm tròn
  như client. Không thưởng hạng nếu chưa thắng trận nào. Thắng trận và hạng
  cuối có biên nhận riêng nên không cộng đôi. Quà xếp hàng cũ thiếu thời điểm
  hoặc số đấu thủ không được dùng để dựng điểm quá khứ.

## Chốt bảng và quà

Lịch và gói vật phẩm lấy từ client đang giao trong
`frontend/src/engine/03_cultivation_and_game_systems.js`: TopBoss (#47),
TopChienTruong (#40), TopTongMonChien (#53), TopVetNut (#54), TopDaiHoi (#55)
và HuThien. Danh hiệu dùng `DanhHieu.PHONG_VAN` trong catalog (#14).

| Bảng | Giờ chốt Việt Nam | Hạng có quà |
| --- | --- | --- |
| Boss | Chủ nhật 22:00 | 1–3 |
| Hạ Sát / Sỹ Sách Đỉnh | Thứ năm 23:00 | 1–3 |
| Chiến Trường | 28 ngày; mốc public đầu 08/11/2026 23:00 | 1–10 |
| Tông Môn Chiến | Sau bốn phiên thứ ba/thứ bảy; đếm từ 24/10/2026 | 1–10 |
| Vết Nứt / Đại Hội | Chủ nhật 23:00 | 1–10 |
| Tu Sĩ / Tông Môn | Chủ nhật 23:00, chính sách cục bộ bên dưới | Chỉ danh hiệu #1 |

Private server không công khai cadence Tu Sĩ/Tông Môn và cách cấp danh hiệu.
Chính sách cục bộ cố định là chốt tuần Chủ nhật 23:00: lưu người đang dẫn
trong tuần qua tick máy chủ; khi sang tuần đóng người dẫn đã quan sát trước
đó, không đoán người thắng tuần cũ từ trạng thái sau khi cài/khởi động lại.
Tu Sĩ cấp Vấn Đạo Chân Quân cho #1. Tông Môn cấp Vạn Tông Chi Chủ cho tông
chủ của tông #1 tại lần quan sát cuối. Không phát thêm vật phẩm chưa có quy
tắc public. Các danh hiệu #1 và ngôi Boss có hạn tới lần chốt tiếp theo;
giao chậm quá hạn không tự gia hạn. Đây là luật cấp/hạn cục bộ.

Sau chốt có một phút chờ checkpoint. Máy chủ đóng thứ hạng bất biến trong
SQL runtime document `rankings_closed_v1` trước khi phát quà. Đại Hội còn
đợi hàng quà trận liên quan được xử lý xong. Mỗi phần thưởng và biên nhận
`svRankingPaid` được ghi nguyên tử vào nhân vật/tài khoản, online hoặc offline.
Máy chủ đặt trọn quyền nhận vào `flags.svRankingEscrow` trong cùng giao dịch
với biên nhận, rồi chuyển phần tiền/vật phẩm đang nhận được vào tài khoản/túi.
Túi đầy không làm mất quà: số dư chờ không hết hạn theo lịch sử bảng, được
thử lại từng phần khi có chỗ, kể cả sau khởi động lại và khi bảng cũ đã dọn.
Mỗi mã vật phẩm chỉ có một bộ đếm tổng và số lượng khóa; chỉ nhận mã trong
catalog quà máy chủ, tối đa 64 mã, không thêm bản ghi cho từng kỳ. Bộ đếm
không vượt 9.007.199.254.740.991; phép cộng lỗi không ghi nhận đã trao.
Vật phẩm khóa được chuyển trước và giữ nguyên khóa khi chuyển từng phần.
Mỗi tick thử tối đa 32 lượt trao và 32 tài khoản có số dư chờ, xoay cửa sổ
để người bị kẹt không chặn vĩnh viễn người khác. Người đang có bản lưu ngắt
kết nối chờ retry không bị sửa ngoại tuyến đè lên bản lưu đó. Nhân vật online
nhận trạng thái túi và thông báo khi quà được lưu/chuyển. Bí tịch ngôi Boss và Hư Không Lệnh bị khóa;
giáp Boss đổi sang Tống Ngọc Y cho nhân vật nữ theo public client.

Chỉ khi tất cả hạng có quà được giao hoặc giữ quyền nhận bền vững, bảng cũ mới xuất hiện ở
các trường “tuần/kỳ/đợt trước — đã chốt, đã trao thưởng”. Lỗi lưu trạng thái
công bố sau khi đã phát quà không phát lần hai: retry đọc biên nhận tài khoản.
Giữ tám kỳ lịch sử đã trao/đã giữ quyền nhận mỗi bảng và sàn kỳ tăng đơn điệu;
chỉ dọn bảng đã hoàn tất. Tối đa tám bảng chưa hoàn tất được giữ riêng khi lỗi
lưu kéo dài; đạt giới hạn thì ghi lỗi và hoãn đóng bảng mới, vẫn thử xử lý các
bảng đã lưu để có thể phục hồi. Biên nhận của bảng chưa hoàn tất được giữ qua
mốc tám kỳ để lần công bố lại không nhân đôi quà. Không dựng lại lịch sử
đã hết hạn. Sổ điểm mỗi nhân vật chỉ giữ kỳ hiện tại và kỳ trước thực sự
quan sát được, không cộng bù quá khứ chưa từng ghi nhận.
Nếu lỗi lưu hoặc một phiên chờ xử lý kéo dài qua hơn tám lần chốt liên tiếp,
việc đóng bảng mới cần vận hành can thiệp; dữ liệu điểm của kỳ chưa kịp đóng
vẫn chịu giới hạn hai kỳ của sổ điểm. Cơ chế này bảo toàn các bảng/quyền nhận
đã lưu, không hứa phục hồi những kỳ chưa từng được đóng trong sự cố kéo dài.

Xóa tài khoản và đóng thứ hạng dùng chung transaction barrier. Thứ hạng đã
đóng giữ nguyên tên/vị trí cũ; phần quà chưa nhận của tài khoản bị xóa bị bỏ,
không đẩy người sau lên hạng cao hơn. Không khẳng định đây là chính sách
xóa tài khoản của máy chủ public.
Nếu kỳ Đại Hội có điểm của tài khoản nhưng còn chờ quà trận để chốt, yêu cầu
xóa phải chờ xử lý xong để không làm mất vị trí trước khi đóng bảng.

## Vinh Danh

Hai ô Đại Hội đọc nhà vô địch thật từ sổ giải đã lưu, gồm tên các thành viên
đội. Hai ô Phong Vân/Tông Môn đọc các lần chốt đã trao danh hiệu ở trên,
kèm giờ chốt và lịch sử giữ lại. Không có nhà vô địch giả trước lần chốt thật.
Giao diện chỉ có một ô Chiến Bảng nhưng engine có chín bảng, nên chính sách
cục bộ hiển thị và ghi rõ “Chiến Bảng Tán Tu”; đọc nhà vô địch và lịch sử
đã lưu của bảng Tán Tu. Không trộn nhà vô địch từ các đường tu khác.

Kiểm thử kiểm tra đủ tab/phân trang, riêng tư và đọc thuần; biên lịch Việt Nam;
nguồn HP/người thật; biên nhận giải; checkpoint nguyên tử; lỗi đóng bảng,
lỗi phát quà, lỗi công bố, túi đầy, thử lại, khởi động lại, xóa người thắng,
hạn danh hiệu và không dựng lịch sử cũ; số dư chờ qua hơn tám kỳ, lỗi lưu khi
chuyển quà, giới hạn bộ đếm, chuyển một phần và giữ khóa vật phẩm.
