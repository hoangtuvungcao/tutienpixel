# Sự kiện tại máy chủ Pixel

Máy chủ dùng luật cục bộ có công bố, dựa trên giao diện và vật phẩm hiện có. Các bộ đếm, điều kiện, số lượng và quà đều do backend quyết định.

## Tân Niên

Mặc định mỗi năm mở từ 12:00 ngày 31/12 đến 00:00 ngày 02/01, giờ Việt Nam. Giao Thừa là 00:00 ngày 01/01. Lịch tự chuyển sang năm tiếp theo, có thể thay bằng `public_events.tanNien` trong bảng SQL `pixel.runtime_documents`.

- Từ Luyện Khí tầng 7: đăng nhập hoặc mở Sự Kiện nhận 10 pháo bị khóa mỗi ngày Việt Nam, không cộng bù ngày vắng mặt.
- Phóng trong Hành Trang, mỗi lần tiêu 1 pháo, hồi 1,5 giây. Người cùng khu nhìn thấy hiệu ứng.
- Tổng máy chủ đạt 10 / 50 / 200 pháo: người đã phóng ít nhất 3 quả nhận lần lượt 200 Linh Thạch / 1 Phá Cảnh Đan / 1 Yêu Đan cấp 1. Mỗi mốc nhận một lần.
- Có mặt trong 5 phút đầu Giao Thừa nhận 500 Linh Thạch và Thẻ Tân Niên Khách một lần. Máy chủ ghi nhận có mặt trong vòng mô phỏng, không dựa vào giờ hoặc cờ do trình duyệt gửi.
- Quà vật phẩm bị khóa. Túi đầy trong lúc ghi nhận có mặt vẫn giữ quyền nhận: dọn túi rồi mở Sự Kiện. Nếu phóng pháo đồng thời mở mốc nhưng túi không chứa nổi quà, cả lần phóng bị hủy, giữ nguyên pháo và bộ đếm.
- Bộ đếm chung và thay đổi nhân vật ghi trong cùng giao dịch. Gửi lại cùng mã yêu cầu không tiêu thêm pháo. Dữ liệu tiếp tục sau khi khởi động lại.

Ví dụ cấu hình đầy đủ, mốc thời gian tính bằng mili giây Unix:

```json
{
  "tanNien": {
    "enabled": true,
    "id": "tan_nien_2027",
    "year": 2027,
    "begins": 1798693200000,
    "midnight": 1798736400000,
    "ends": 1798822800000,
    "minimumRealm": "luyen_khi_7",
    "dailyFireworks": 10,
    "minimumFired": 3,
    "cooldownMs": 1500,
    "midnightWindowMs": 300000,
    "thresholds": [10, 50, 200],
    "milestoneRewards": [
      [{ "id": "linh_thach", "n": 200 }],
      [{ "id": "pha_canh_dan", "n": 1 }],
      [{ "id": "yeu_dan_cap_1", "n": 1 }]
    ],
    "midnightRewards": [
      { "id": "linh_thach", "n": 500 },
      { "id": "danh_hieu_tan_nien_khach", "n": 1 }
    ]
  }
}
```

Giữ nguyên `id` trong một đợt. Đổi `id` bắt đầu sổ mới và đặt lại quyền nhận từng đợt. Không đổi lịch, mốc hoặc quà giữa đợt đã có người tham gia. Đặt `enabled: false` để đóng. Cấu hình sai bị từ chối; không tiêu vật phẩm hoặc cấp quà. Thay đổi SQL trực tiếp cần khởi động lại để nạp lại bộ nhớ cấu hình.

## Bảng Hắc Thị và Vận Tiêu

Hai bảng tích lũy dùng bộ đếm đã được lưu: `hacThi.duaTop` và `flags.vanTieuTuNhanLt`. Vận Tiêu chỉ tính Linh Thạch của xe tự nhận giao thành công; xe cướp không tính. Điểm bằng nhau sắp theo mã nhân vật để ổn định giữa các lần đọc.

Đây là bảng tích lũy của máy chủ. Phần thưởng nhận trực tiếp lúc bán/cống hàng hoặc giao xe; bảng này không trao thêm gói quà đua top theo lịch public cũ. Giao diện hiển thị cả hai bảng, luật và phần thưởng đúng với hành vi đang chạy.

## Chiến Trường · ghép người thật

Mở **Bí Cảnh** rồi chọn **Ghép người thật** ở Vạn Hoang Chiến Trường. Đây là đường mặc định của các lệnh vào hoạt động này. Hàng ghép cục bộ gom 2–16 tài khoản thật, chia Luyện Khí/Trúc Cơ và chỉ ghép người đang cùng bản đồ/khu nguồn; đồng môn và tổ đội không tạo liên minh trong trận. Sau 5 giây gom phòng, đủ ít nhất hai người hợp lệ thì cả danh sách cùng được nhận vào một khu riêng. Đây là luật ghép cục bộ, không phải lịch mở, số người tối thiểu, giới hạn IP hay thuật toán chia đảo của public.

Đang chờ chưa tiêu lượt, có thể hủy miễn phí; sau 2 phút hàng ghép tự hủy. Máy chủ kiểm tra lại điều kiện từng tài khoản ngay trước khi nhận, rồi lưu cả danh sách và lượt/ngày Việt Nam trong cùng giao dịch; lỗi lưu không nhận một phần danh sách. Chiến Trường cần Luyện Khí tầng 7, 2 lượt/ngày. Tham gia một lần rồi rời không hoàn lượt. Đường tạo phiên NPC `start()` được giữ riêng cho thử luyện và kiểm thử, có cờ `training: true`; quái của phiên đó không tạo điểm hạ người thật.

Chiến Trường dùng các hằng số trong module `ChienTruong` của client public đã lưu: 14 phút, 3 mạng, khiên mở màn 8 giây, khóa chân mở màn 5 giây, chờ hồi sinh 5 giây với 70% Khí Huyết và khiên 3 giây, từ mốc vòng bo thứ tư (510 giây) gục là bị loại. Sáu mốc bo, thời gian đứng/thu, tỉ lệ bán kính và sát thương theo giây lấy từ `BO_GD`. Tâm bo cố định [64,64], mười Huyết Lan có thể hái trong 2 giây, cách tìm điểm xuất hiện và cách chốt hòa theo mạng → hạ sát → sát thương → mã nhân vật là luật local. Người cuối còn mạng thắng; hết giờ chốt theo thứ tự trên. Hạ người thật được tính qua sát thương và trạng thái gục do máy chủ xác nhận; đánh quái không tăng số hạ sát.

Quà Chiến Trường lấy `QUA_TOP`, `QUA_THAM_GIA`, `QUA_TOP_THEM` và `QUA_HANG_NHAT` của client public: hạng 1–5 nhận 2.000 Linh Thạch, Kim Ô Phù và Kim Long Phù; hạng 6 trở xuống nhận 50 Linh Thạch và Thanh Tâm Phù; hạng 1–10 có thêm bảy vật phẩm trong `QUA_TOP_THEM`, hạng nhất thêm Rương Phi Hành. Hạng bị loại hợp lệ vẫn nhận quà vị trí; rời sớm hoặc bỏ trận không nhận. Không có quà Linh Thạch riêng cho từng lần hạ sát trong luật local này.

Danh sách, mạng, đóng góp, vật phẩm, quà, đường về và bản chụp phiên mới nhất được lưu cùng trạng thái nhân vật. Mất kết nối được giữ chỗ 45 giây theo hằng số public của Chiến Trường; quay lại đúng phiên không tiêu lượt mới. Khi vắng quá hạn, người còn trong phòng đánh dấu bỏ trận; tài khoản vắng nhập bản chụp đã lưu mới nhất khi quay lại và kết thúc không thưởng. Nếu toàn bộ phòng ngắt kết nối, trạng thái được kiểm tra theo hạn phiên lúc người đầu tiên quay lại. Túi đầy giữ quyền nhận quà đến khi dọn túi và nhận lại; gửi lại yêu cầu nhận không cấp thêm. Các bảng xếp hạng hạ sát chỉ nhận người thật theo hợp đồng bảng xếp hạng riêng, không nhận thủ vệ NPC hoặc lượt thử luyện.

## Vết Nứt · năm mê cung và tranh đoạt vật phẩm

Vết Nứt dùng đường vào native lúc 22:00 giờ Việt Nam, nhận người trong 10 phút, qua cổng ở Thạch Phong Thung Lũng hoặc Long Uyên theo ngày; cần Luyện Khí tầng 13 và một Hư Không Lệnh. Năm bản đồ `vet_nut_1`…`vet_nut_5`, các cửa/ấn/tường động, 3 mạng, kéo về sảnh, khu hòm PvP và sổ vật phẩm tranh đoạt được chạy bởi engine riêng. Giao thức tối thiểu và giới hạn ba người/IP lấy từ kết nối máy chủ đã xác thực. [Hợp đồng Vết Nứt native](local-vet-nut-native.md) mô tả đầy đủ phần lấy từ client public, phần luật local, lịch, điều kiện, đồ rơi, quyền giữ và kiểm thử; hàng ghép local cùng năm thủ vệ cũ chỉ còn được giữ cho kiểm thử riêng, không phải đường vào mặc định.

## Tông Môn Chiến · lịch public, người thật và khán giả

Kỳ chính mở lúc 21:00 Thứ Ba và Thứ Bảy, giờ Việt Nam; cửa sổ thông tin mở từ 20:45. Thứ Ba kéo dài 30 phút, Thứ Bảy 40 phút. Đúng giờ, máy chủ tự nhận các tông có ít nhất ba tài khoản thật đang trực tuyến, đã vào tông đủ ba giờ và còn đủ điều kiện hoạt động; không cần Tông Chủ bấm ghép, không giới hạn các thành viên trong cùng khu nguồn. Danh sách đã chốt và đường về từng người được lưu trước khi chuyển tới Phòng Chờ. [Lịch và thể thức Tông Môn Chiến](local-tmc-calendar.md) ghi đầy đủ các hằng số public cùng chính sách local trong phần thuật toán không công khai.

Thứ Ba chạy hệ Thụy Sĩ, mỗi tông năm lượt. Thứ Bảy có ít nhất tám tông thì chia bảng ba hoặc bốn tông, sau đó vào nhánh loại trực tiếp tối đa 64 tông; tông bị loại tiếp tục nhánh phụ tới đủ năm lượt. Nếu không đủ điều kiện chia bảng thì dùng hệ Thụy Sĩ. Tối đa 32 cặp đấu đồng thời; các đợt đã bốc được giữ trong nhật ký, không mất khi hết sân hoặc khởi động lại. Bảng nhóm giữ riêng kết quả vòng bảng sau khi đã chuyển sang nhánh giải. Thuật toán tránh tái đấu, phân lượt miễn đấu và chốt hòa loại trực tiếp dùng luật local xác định, có lưu để retry không bốc lại.

Cặp thường có ba hiệp: Tông Chủ ưu tiên 1v1, hai Trưởng Lão còn lại ưu tiên 2v2, rồi hỗn chiến; vòng bảng và các vòng loại trực tiếp lớn hơn tứ kết chỉ đánh hiệp hỗn chiến. Hỗn chiến thường chọn tối đa mười người/tông, còn hỗn chiến loại trực tiếp dùng toàn bộ danh sách đã chốt. Mỗi hiệp chờ vào tối đa 30 giây, đếm ngược ba giây, đánh 90 giây, nghỉ 20 giây; reset sinh lực khi sang hiệp và mỗi người có một mạng/hiệp. Hết giờ so tỷ lệ Khí Huyết còn lại theo luật combat native. Đánh, hỗ trợ và hạ sát đi qua chiến đấu người thật; dự bị, người đã gục hoặc bỏ trận không tác động trận, tổ đội và Đồ Sát không đổi phe.

Người thực sự ra sân nhận 10/6/3 Chiến Huân theo thắng/hòa/thua; quỹ tông nhận 10.000/5.000/0 Linh Thạch. Uy Danh nhánh loại trực tiếp là 150/100/60/40/20 cho vô địch, á quân, bán kết, tứ kết và các tông vào nhánh trước đó. Nhất bảng nhận Rương Phi Hành; chính sách local cấp quyền nhận cho từng thành viên trong danh sách tông đã chốt, vì client không công khai chính xác người nhận ở server gốc. Quyền nhận là biên nhận bất biến theo tài khoản, gồm cả người offline; túi đầy giữ nguyên toàn bộ phần chờ, tick sau thử lại. Lỗi ghi không công bố nhận vào, sát thương, tiền quỹ hoặc quà một phần, retry không cấp lại.

**Xem Trận** chọn cặp thật đang diễn ra, tối đa 30 người ngoài danh sách thi đấu/sân. Khán giả có đường về và biên nhận reconnect riêng, không tiêu lượt, hỗ trợ, gây/nhận sát thương hoặc nhận quà. **Thôi Xem**, hết cặp hoặc rời sân đưa về điểm xuất phát; chỗ ngắt kết nối giữ 45 giây theo luật local. [Hợp đồng khán giả](local-tmc-spectators.md) mô tả giới hạn, chống vượt chỗ và phục hồi. Người thi đấu cũng có hạn vắng 45 giây: quay lại giữ hiệp, mạng và sát thương; quá hạn bị tính bỏ trận.

Đường ghép hai tông thủ công cũ vẫn là chế độ local riêng: Tông Chủ, hoặc Trưởng Lão khi chủ vắng, gom 3–10 người cùng khu, chờ năm giây và hết hàng sau hai phút. Lượt thử này có sổ riêng với kỳ theo lịch; nó không thay cho thể thức public tự nhận lúc 21:00.

## Tam Lộ · 5v5 người thật, ba đường và khán giả

Đường vào mặc định ghép mười tài khoản thật thành hai đội, tách bảng Luyện Khí tầng 7–13 và Trúc Cơ, hai lượt/người/ngày. Hàng ghép local mở cả ngày và chỉ gom người cùng bản đồ/khu nguồn; gom 5 giây, hết hạn sau hai phút. Máy chủ yêu cầu xác nhận 20 giây, chia đội 20 giây, tải 10 giây và chuẩn bị 25 giây. Chỉ trừ lượt khi cả mười người đồng ý; từ chối, hết hạn hoặc hủy trước đó không tiêu lượt. Các gói native `cn`, `man`, `ghep`, `khoi`, `nhip`, `bang` và `ketqua` điều khiển đúng cửa sổ public. Phiên NPC cũ vẫn dành riêng cho thử luyện/kiểm thử, không phải đường ghép mặc định hay nguồn thống kê PvP.

Trận chạy 25 phút trên bản đồ ba đường thật, có lính di chuyển, trụ, nhà chính, bãi rừng, Rồng và Baron. Hành động đánh người, đánh đơn vị, tầm nhìn đội và người xem đi qua trạng thái chiến đấu do backend quản lý; đồng môn hoặc tổ đội mang theo không đổi phe. Lịch ghép mở cả ngày và bộ hệ số chiến đấu ẩn được thay bằng luật local công khai trong trạng thái, không tự nhận là thuật toán ghép hay cân bằng private của server gốc.

**Về Thành** niệm sáu giây và bị khóa tám giây sau giao chiến. Hồi sinh theo bộ đếm 8–36 giây. Từ phút thứ mười, đội được mở bỏ phiếu đầu hàng: cần 70% đồng đội, cửa sổ phiếu 30 giây và chờ ba phút trước lần tiếp. Vắng quá 45 giây bị tính rời trận. Nhật ký phiên, lựa chọn, mạng, sát thương, đường về và kết quả đều được lưu; retry hoặc reconnect không tiêu thêm lượt hay chốt lại phần thưởng. Hết giờ so số trụ đã phá, số hạ sát rồi tỷ lệ máu nhà chính; nếu vẫn bằng nhau thì hòa theo luật local.

Tab **Xem Trận** liệt kê tối đa ba trận người thật đang diễn ra và đưa khán giả vào đúng phiên, tối đa 30 người xem/trận. Người xem không tiêu lượt, gây sát thương, bị chọn làm mục tiêu, hỗ trợ chiến đấu hoặc nhận quà. **Thôi Xem** quay về nơi xuất phát; khi trận kết thúc, người xem được trả về sau tám giây.

Thắng nhận 300 Linh Thạch và 10 Điểm Tam Lộ; thua/hòa hợp lệ nhận 150 và 5; rời sớm hoặc xem không thưởng. Thống kê PvP dùng kết quả người thật đã chốt, riêng với sổ thử luyện NPC cũ; tiêu điểm không giảm tổng điểm tích lũy. Quầy đổi dùng danh mục/giá public, nhận `n` từ 1 đến 99, tính tổng giá và kiểm tra túi sau khi trừ điểm. Lỗi lưu không công bố giao dịch thành công, gửi lại yêu cầu không trừ điểm/cấp quà lần hai.

## Lãm Làng · lời mời đồng môn và hai tuyến phối hợp

Tông Chủ hoặc người được máy chủ xác nhận quyền Trưởng Lão mở tại Quân Sư; đồng môn nhận lời mời, kể cả đang ở khu khác, để vào một phiên riêng. Tập hợp 60 giây, cần 3–15 người từ Luyện Khí tầng 7 và ít nhất ba người đã có mặt; thiếu người thì hủy và chưa trừ lượt. Mỗi tông mở một lượt/ngày, mỗi người một lượt/ngày; được vào muộn trước khi boss xuất hiện. Phiên có giới hạn 15 phút, ba mạng mỗi người và Tông Mệnh chung; kết quả giữ 20 giây rồi đóng. Đường mời/tập hợp này thay luồng thử luyện tuần tự cũ làm đường vào mặc định.

Hai tuyến cứu lồng và phá trụ hoạt động đồng thời trên vị trí public; Tà Soái xuất hiện muộn nhất phút thứ bảy. Server chạy các cơ chế phối hợp, Huyết Ấn, xích, Bóng Tàn, khiên/giáp/kháng và lịch đổi chiêu của boss; trạng thái native và gói hiệu ứng phục vụ giao diện public. Hệ số máu, sát thương và nhịp chiến đấu không có trong client public dùng bộ cân bằng local được công khai trong trạng thái, không coi là công thức server gốc đã khôi phục.

Ba Thệ lấy hằng số từ `LamLang.THE`: Liệt Kiếm tăng sát thương; Hồi Xuân có nhịp hồi máu; Hộ Mệnh giảm Tông Mệnh mất khi gục. Các tương tác với Huyết Ấn và Bóng Tàn đi qua engine native. Tông Mệnh bắt đầu 100, gục mất 5, Hộ Mệnh còn 2,5; cứu lồng +4, xong tuyến lồng +20, phá trụ +5, tối đa 100. Về 0 thì cả đội thua. Máy chủ kiểm tra vị trí, vệ binh và thời gian niệm khi cứu lồng; biên nhận gục/cứu lồng và trạng thái chung được lưu trước khi phát hiệu ứng.

Thắng nhận 1.500 Linh Thạch, 20 Chiến Huân, 8% Tu Vi yêu cầu của cảnh giới và 60 Cống Hiến; thua hợp lệ nhận 300, 5, 2% và 15. Thắng cho cả tông thêm 5% Đạo Hạnh diệt quái và 1% tỷ lệ rơi đồ trong 24 giờ, được dùng trong đường thưởng chiến đấu thật. Rời sớm không nhận quà. Nhật ký phiên, kết quả, vật phẩm, Tu Vi, Cống Hiến, buff tông và biên nhận chốt thưởng được lưu cùng giao dịch; lỗi lưu hoặc reconnect không cấp một phần hay cấp lại.

## Linh Thụ · hai tông thật và phân thân đồng môn

Đường vào mặc định dùng lịch public: Thứ Ba và Thứ Bảy, ghi danh từ 20:00 đến 20:16 giờ Việt Nam, chuẩn bị 30 giây, tranh cây 15 phút rồi nán lại 45 giây. Mỗi tông cần ít nhất ba tài khoản thật đã vào tông ba giờ; tối đa ba đăng ký từ cùng địa chỉ kết nối đã được máy chủ xác minh. Khóa sổ kiểm tra lại tông, có mặt, trọng thương, giao chiến và hoạt động khác. Quá giờ khóa hơn hai phút thì hủy kỳ, không dựng trận bù. Xếp cặp dùng thứ hạng Uy Danh tông thực tế, sức mạnh và thứ tự đăng ký; tông đứng ngoài do số lẻ hoặc hết 60 sân được giữ ưu tiên kỳ sau.

Mỗi bên được bổ sung tối đa mười phân thân từ tài khoản đồng môn thật đang vắng, đã vào tông đủ ba giờ và có lần trực tuyến trong bảy ngày gần nhất. Phân thân lấy ngoại hình, cảnh giới và trang bị của chủ, hiện bằng nhân vật có hướng/đi/đánh/chết, canh và giữ cây; không tạo tài khoản hay người trực tuyến giả và không nhận quà cá nhân. Hướng đi, chọn mục tiêu, nhịp đánh và các hệ số không được client public công bố dùng cân bằng local, được ghi trong trạng thái trận; không tự nhận đã khôi phục AI private của bản gốc.

Cây cần hai người giữ để tăng 0,5 điểm/giây, từ ba người tăng một điểm/giây, nhân hệ số Linh Căn; đủ 600 điểm thắng, hết giờ so điểm. Máy chủ chạy ba phiến Linh Quả, niệm và khiên, cắt/nối Linh Căn, Thụ Tâm hai phút cuối, bẫy, sương che tầm nhìn, Bia Tiền Đồn, trụ nhà và hồi máu nhà theo hằng số public. Hạ người, hỗ trợ, chuỗi hạ, sát thương, đóng góp và hoạt động thực được ghi vào nhật ký chung. Hồi sinh tự động sau năm giây hoặc ba giây khi thua 40 điểm, bảo hộ ba giây; nút Bia chỉ chọn nơi hồi sinh. Không thể rời giữa trận. Sương lọc cả người thật và phân thân ngay trong snapshot gửi riêng từng người; dữ liệu lưu gửi client không chứa toàn bộ bẫy, AI hay trận ẩn.

Bậc đủ đóng góp nhận 500 Linh Thạch, bốn Chiến Huân và Phù Thanh Tâm ×3, Tốc Hành ×2, Kim Giáp ×1; thắng cộng 1.000, sáu Chiến Huân, Hỏa ×2, Lôi Động ×2, Kim Ô ×1; hòa cộng 300, hai Chiến Huân, Hỏa ×1, Lôi Động ×1. Bậc ít nhận 150 Linh Thạch và Thanh Tâm ×1, AFK không có quà. Phù đều khóa. Tông thắng được 10.000 quỹ, hòa 5.000, thua không cộng; lịch sử và số thắng/hòa/thua được chốt một lần. Đủ bậc khi đóng góp ít nhất 30 hoặc hoạt động 120 giây kèm đóng góp ít nhất năm; bậc ít khi đóng góp ít nhất năm hoặc hoạt động 30 giây.

Đăng ký lưu mốc riêng nhưng vẫn cho nhân vật đi lại. Nhật ký kỳ, phân cặp, kết quả và biên nhận dùng chung giữa các phòng; reconnect trước khi được đưa vào trận, sau nhiều ngày hoặc sau restart vẫn tìm lại đúng phiên. Trận hết giờ đưa nhân vật về Bát Quái Thạch Phần để chốt phần còn chờ. Túi đầy giữ nguyên toàn bộ quyền nhận, không phát một phần, vẫn đưa về sau thời gian nán lại; dọn túi rồi nhận lại không cấp trùng. Phiên thử luyện NPC chỉ dùng khi yêu cầu rõ `training:true`, riêng với đường tông đối chiến thật.

## Hắc Thị · hũ nhu cầu, hộ tống, cướp hàng và khám chợ

[Hũ nhu cầu Hắc Thị](local-hac-thi-demand.md) mô tả bảng giá và đường giá local: mỗi món một hũ, hồi liên tục trong 24 giờ, bán nhiều thì giá giảm, không đặt lại lúc nửa đêm. Giới hạn phiếu/ngày, tỷ lệ trả phiếu/Linh Thạch và Hắc Danh theo hướng dẫn public; Cống chỉ đổi thành điểm bảng local khi hũ đã cạn. Đồng đội thật đang có mặt trong chợ khi người bán giao hàng được chia riêng thưởng 10% Hắc Phiếu; phần chờ nhận được lưu để tới Quỷ Nha nhận sau, không trừ vào phần người bán.

Hắc Phong Lĩnh cho PK tự do. Người gục chỉ rơi Tay Nải: hàng khóa bị mất, hàng không khóa trở thành Túi Mù trên đất dành cho người hạ đối thủ; túi thường và trang bị không rơi. Nhặt Túi Mù đưa hàng vào Tay Nải, tối đa sáu loại/bốn mươi món; phần chưa chứa được vẫn trên đất. Mỗi người cướp tối đa năm chuyến/ngày Việt Nam, quá số thì người gục giữ hàng. Dữ liệu đã nhặt và số cướp được lưu; đồ còn trên đất có hạn tồn tại như đồ rơi khác. Ánh túi dùng bậc hiển thị thứ nhất vì ngưỡng giá trị đổi màu của server gốc không được công bố.

Khám chợ báo trước 60 giây, trong lúc đó Quỷ Nha ngừng thu mua/Cống. Đến giờ khám, ai còn trong Hắc Thị mất một nửa từng loại hàng, làm tròn lên và trừ hàng khóa trước, rồi được giải qua đường dịch chuyển thật ra Ma Động. Chợ đóng mười phút. Biên nhận riêng ngăn tịch thu lặp khi lỗi lưu, lỗi dịch chuyển, reconnect hoặc restart; đường về không ghi đè nhật ký hoạt động khác. Client public không chứa lịch kích hoạt: lịch local là báo phút 49, khám từ phút 50 đến tròn giờ, trong khung chợ 11:00–24:00 Việt Nam.

## Tâm Ma · Huyền Không Cổ Viện

Tâm Ma mở hằng ngày, có hai lối vào bên dưới. Chế độ cơ bản là mặc định; chủ phòng đồng môn có thể bật chế độ nâng cao trong phòng chờ. [Hợp đồng Tâm Ma nâng cao](local-tam-ma-advanced.md) mô tả các cơ chế bổ sung, hằng số public và luật mô phỏng local.

- Phòng đồng môn: tới gần **Tông Môn Quản Sự → Huyền Không Cổ Viện**, chọn **Mở phòng** hoặc **Vào phòng**. Người tham gia phải cùng tông môn. Phòng chứa 5–15 người; khi mọi người đã vào Cổ Viện, chủ phòng bấm **Khai Kiếp** để bắt đầu.
- Ghép ngẫu nhiên: chọn **Chấp Sự Đại Hội → Huyền Không Cổ Viện**, không cần tông môn. Phòng chứa tối đa 15 người; đủ ít nhất 10 người thì đếm ngược 10 giây để tự bắt đầu. Nếu số người xuống dưới 10, đếm ngược bị hủy.

Trước khi vào, nhân vật phải còn sống, rời tổ đội, kết thúc tỉ thí và các hoạt động đang tham gia, chờ ít nhất 10 giây từ lần giao chiến gần nhất, tắt Đồ Sát và trở về vùng an toàn; không thể vào khi đang bị giam. Chỉ phòng đang chờ mới nhận người mới. Phòng chờ hết hạn sau 3 phút sẽ đưa người chơi về.

Chủ phòng đồng môn có các tùy chọn: **Số Ma** (Tự động hoặc 1–3, được giới hạn theo số người), **Bàn bạc** (45/60/90 giây), **Vai phụ** (Tắt/Từ 9 người/Luôn), **Phong ấn lộ vai**, **Nâng cao**, **Thắp Hương** và **Linh Khuyển** (Có/Không). Mặc định vai phụ và nâng cao tắt, phong ấn lộ vai bật. Tự động chọn 1 Ma với 5–6 người, 2 Ma với 7–10 người, 3 Ma với 11–15 người. Máy chủ chia vai kín; mỗi người thấy vai của mình và vai phụ của mình, Tâm Ma biết đồng phe, các phiếu của người khác chỉ công bố khi kiểm phiếu. Chỉ chủ phòng đồng môn được đổi luật khi phòng đang chờ; phòng ghép ngẫu nhiên không cho đổi.

Vai phụ dùng tên, mô tả, khoảng cách và giao thức trong public client đã lưu ở `artifacts/parity/recovered-public/tutienpixel/client-current/src/game.d72f502f81ee.js` (`VAI_PHU`, `VAI_PHU_TU`, `tamma.hoPhap`, `tamma.vanHon`, gói `den`). Luật phân vai cục bộ: khi bật, mỗi ván bốc ngẫu nhiên tối đa một Hộ Pháp, một Vấn Hồn Sư và một Chưởng Đăng trong số Đệ Tử, không cấp cho Ma. Chế độ **Từ 9 người** đòi đủ 9 người khi khai kiếp; **Luôn** dùng từ 5 người. Không khẳng định đây là thuật toán chia vai của máy chủ public.

- **Hộ Pháp:** bấm **Hộ Pháp** để che người còn sống gần nhất trong 96 đơn vị, không tự che. Kim Cang Phù đỡ một lần Giết; Ma vẫn dùng hồi chiêu 25 giây, không có xác hoặc Du Hồn mới. Mỗi vòng chỉ dán một lần. Bắt đầu nghị sự xóa phù còn lại; xong nghị sự cấp lại lượt dán cho vòng sau.
- **Vấn Hồn Sư:** đứng trong 80 đơn vị của xác rồi bấm **Vấn Hồn** để biết người đó đã chết bao nhiêu giây theo giờ máy chủ. Không công bố vai hay kẻ ra tay; không dùng được khi chết hoặc đang họp.
- **Chưởng Đăng:** thấy **Hồn Đăng Bích** từ bất cứ đâu khi còn sống. Người khác xem trong 88 đơn vị quanh bích. Bích chỉ hiện người đã hoàn thành Thắp Bản Mệnh Đăng, và đèn tắt nếu họ chết/rời ván; không hiện vai. Đây là luật kích hoạt đèn cục bộ.

**Linh Phù** dùng hai tên/mô tả trong `LINH_PHU` của public client đã lưu: Hộ Thân đỡ một lần bị giết; Chiếu Ảnh kiểm tra người trong 80 đơn vị có Huyết Ảnh Độn trong 30 giây qua không. Hộp chọn sau Tông Vụ và giao thức `tamma.linhPhu` / `tamma.chieuAnh` cũng có trong client đó. Phần máy chủ không công khai, nên các quy tắc sau là chính sách cục bộ: chỉ Đệ Tử còn sống, làm xong toàn bộ Tông Vụ riêng khi ván còn đang đêm, được chọn đúng một lá trong ván; không cấp cho Ma hay Du Hồn, không mở chọn nếu toàn phe vừa thắng nhờ nhiệm vụ.

- **Hộ Thân Phù:** nhận khi chọn, không cần bấm dùng; đỡ đúng một lần Giết và vẫn làm Ma hồi 25 giây (15 giây nếu đòn được chấp nhận trong Huyết Nguyệt nâng cao). Phù còn giữ qua nghị sự. Nếu cùng có Kim Cang Phù của Hộ Pháp, Kim Cang tiêu trước, không tiêu hai phù trong một đòn. Phong ấn và rời ván không phải đòn Giết nên không bị phù chặn.
- **Chiếu Ảnh Phù:** bấm **Chiếu Ảnh** bên người còn sống khác để dùng một lần. Máy chủ kiểm tra mục tiêu, bản đồ, khoảng cách và lịch sử Độn thực sự; không suy từ hồi chiêu hoặc thời gian do client gửi. Đúng mốc 30 giây vẫn tính, quá 30 giây không tính. Kết quả Có/Không đều tiêu lượt; yêu cầu sai không tiêu. Chỉ người dùng nhận kết quả, người khác chỉ thấy hiệu ứng chiếu. Không công bố vai. Cả hai loại phù là năng lực tạm của ván, không vào túi đồ hoặc tiền.

**Phong ấn lộ vai** chỉ công bố vai của người thực sự bị phong ấn sau kiểm phiếu; khi tắt không gửi trường vai ở kết quả nghị sự. Cuối ván luôn công bố đầy đủ vai/vai phụ. Chế độ nâng cao đã nối Huyễn Hình, Thủy Kính, Chiêu Hồn, Tẩu Hỏa, Thắp Hương/Gánh Linh Thủy, Đoạn Kiều/Đục Thủy Kính, Linh Khuyển và Linh Thuyền/Kẹt Thuyền; xem [luật nâng cao](local-tam-ma-advanced.md) cho điều kiện, thời gian và giới hạn. Huyết Nguyệt/Vân Triều, dấu chân tuyết và phong linh dùng đồng hồ/vị trí do máy chủ kiểm tra theo các quy tắc bên dưới; phần chưa có trong private server public được ghi rõ là chính sách local trong hợp đồng nâng cao.

**Môi trường nâng cao:** Huyết Nguyệt đến sau 150 giây kể từ chia vai, rồi mỗi 180 giây, kéo dài 30 giây và báo trước 5 giây. Khi đang có trăng máu, tầm nhìn giảm còn 72%, không bắt đầu Phá được, đòn Giết hợp lệ hồi 15 giây; mỗi 4 giây, mắt Ma lóe đỏ cho người sống không phải Ma ở trong 96 đơn vị và nhìn thấy được. Vân Triều đến sau 75 giây, rồi mỗi 150 giây, kéo dài 40 giây; người ở viền đảo có mây bị che với người sống cách xa hơn 64 đơn vị. Máy chủ lọc người hiện trong snapshot theo tầm nhìn, vật cản, bụi cây và thời tiết; dữ liệu tài khoản không bị sửa.

Người sống đi bộ trên Tuyết Đài để lại dấu chân màu thật trong tối đa 12 giây, kể cả khi Huyễn Hình. Đi bộ trên cầu làm phong linh ở cầu đó ngân, người trong 384 đơn vị nghe được; mỗi cầu ngân cách nhau ít nhất 1,5 giây. Du Hồn, người đứng yên, người mất kết nối và hành khách trên đò không tạo dấu chân/tiếng cầu. Giờ thời tiết vẫn trôi qua nghị sự nhưng các hiệu ứng và dấu bước tạm ngừng; vết chân cũ được dọn. Nhịp lấy dấu chân, quy tắc viền mây, người thấy mắt đỏ và điều kiện làm chuông ngân là luật local đã nêu riêng, không tự nhận trùng backend private của public.

Cách chơi trong ván:

- **Đệ Tử:** xem Tông Vụ bên trái, đến đúng địa điểm rồi bấm **Dùng** (nút đổi thành tên Tông Vụ) và hoàn thành bảng tương tác. Rời vị trí giữa chừng sẽ ngắt nhiệm vụ. Đệ Tử thành Du Hồn vẫn làm Tông Vụ giúp phe; Du Hồn chỉ trò chuyện với Du Hồn.
- **Tâm Ma:** đứng sát Đệ Tử còn sống rồi bấm **Giết** khi hết hồi chiêu; đứng trên Ma Ấn bấm **Độn** để đi tới ấn liên kết. Bấm **Phá** để chọn Âm Vụ hoặc Trận Nhãn Nứt.
- **Hoá Giải:** người còn sống tới điểm sửa, bấm **Hoá Giải → Đặt tay**. Âm Vụ cần giữ Đèn Linh Quang 3 giây. Trận Nhãn Nứt cần hai người cùng giữ Trận Nhãn Tây và Đông ít nhất 1 giây trước hạn 45 giây; bấm lại để buông, đi khỏi điểm sẽ ngừng giữ.
- **Nghị Sự:** đứng gần xác bấm **Báo Tang**, hoặc tới chuông ở Nghị Sự Đảo bấm **Gõ Chuông**. Mỗi người dùng chuông một lần mỗi ván; không gõ được khi đang phá trận. Sau thời gian bàn bạc là lượt bỏ phiếu tối đa 30 giây: bấm một người để chọn, bấm lần nữa để xác nhận, hoặc chọn **Bỏ qua**. Có thể đổi phiếu trước khi đóng; chỉ phong ấn khi một người có nhiều phiếu hơn mọi lựa chọn khác, kể cả Bỏ qua. Hòa phiếu hoặc Bỏ qua dẫn đầu thì không ai bị phong ấn; người chưa bỏ phiếu được tính Bỏ qua. Du Hồn được theo dõi nhưng không bỏ phiếu.

Đệ Tử thắng khi phong ấn hết Ma hoặc hoàn thành toàn bộ Tông Vụ của phe. Ma thắng khi số Ma còn sống bằng hoặc nhiều hơn số Đệ Tử còn sống, Trận Nhãn Nứt hết hạn chưa được sửa, hoặc hết 20 phút của ván. Kết quả công bố vai và diễn biến; sau 14 giây, người còn ở lại trở về phòng chờ. Bấm **Rời** rồi xác nhận để về Bát Quái Thạch Phần. Ván không phát vật phẩm hoặc tiền.

Tiến độ cốt truyện dùng cờ `xong_huyen_khong`, theo phạm vi chặng 26–31 của `Quest.ghiHuyenKhong` trong public client. Chính sách hoàn thành cục bộ là có mặt trong danh sách tham gia chưa rời khi máy chủ chốt một kết quả thật: cả hai phe, Du Hồn và người tạm mất kết nối trong thời gian chờ 60 giây đều được tính, không đòi thắng. Đang chơi, hủy phòng chờ, rời sớm hoặc hết hạn mất kết nối trước kết quả không được tính. Cờ được ghi bằng giao dịch lưu nhân vật (hoặc tài khoản khi đã ngắt hẳn kết nối); lỗi ghi không công bố thành công và được thử lại qua phòng chờ, hoặc ghi chung với giao dịch Rời/tự về khi hết hạn phòng. Đây là tiến độ nhiệm vụ, không phải quà ván hay cờ do client tự gửi.

Từ lúc được nhận vào phòng đến khi trở về, các lệnh đánh thường, dùng kỹ năng, Đồ Sát, tỉ thí, tổ đội, trận pháp, Đại Hội và nhắn riêng bị khóa; PvP thường bị tắt trong Cổ Viện, hành động trong ván dùng các nút Tâm Ma. Máy chủ kiểm tra vị trí, thời gian làm Tông Vụ, khoảng cách, hồi chiêu và quyền hành động; gửi lại cùng yêu cầu không thực hiện thêm lần nữa, yêu cầu cũ không thể đưa người chơi vào hoặc rời một phòng mới.

Đường vào và đường về được lưu trước khi chuyển bản đồ. Mất kết nối rồi đăng nhập lại trong thời gian chờ 60 giây sẽ nhận lại vai và tiến độ của ván đang chạy; quá hạn bị xử lý rời ván. Vai, phiếu và tiến độ ván được giữ trong bộ nhớ khi máy chủ chạy. Sau khi khởi động lại máy chủ, ván dang dở được đóng và người quay lại được đưa về Bát Quái Thạch Phần.

## Đấu giá tại Hắc Thị

Mặc Tam Nương mở cùng sàn Đấu Giá Các: trả giá công khai bằng **Linh Thạch**, không dùng Hắc Phiếu. Đây là một sổ đấu giá chung, không phải sàn độc lập: giá dẫn, tiền ký quỹ, tiền chờ hoàn và vật phẩm chờ nhận giống nhau ở cả hai lối vào.

Phiên luân chuyển mỗi 30 phút với danh mục cố định do backend quyết định. Giá mới tăng tối thiểu theo bước của phiên (xấp xỉ 5% giá khởi điểm) hoặc 3% giá dẫn, lấy mức lớn hơn; phần 3% được làm tròn lên. Giá sát giờ chốt giữ cho phiên còn ít nhất 60 giây. Người bị vượt giá nhận lại tiền qua nút Nhận; người thắng nhận vật phẩm bị khóa sau khi kết phiên. Gửi lại cùng mã trả giá không trừ tiền lần nữa. `hacthi.dauGia` chỉ giới thiệu lối vào; `daugia.xem`, `daugia.tra` và `daugia.nhan` thực hiện giao dịch qua engine và giao dịch SQL hiện có. Lệnh phiếu kín cũ bị từ chối.

## Kiểm thử

Backend kiểm tra vòng đời, biên giờ mở/đóng, đổi ngày Việt Nam, điều kiện cảnh giới, có mặt Giao Thừa, túi đầy, gửi lại yêu cầu, bộ đếm chung giữa hai người, khởi động lại và rollback khi ghi SQL thất bại. Frontend chạy module sự kiện thật trong DOM kiểm thử để kiểm tra lịch tùy chỉnh, lượng quà, đổi bảng, lỗi, tab đóng và phản hồi đến muộn.

Lối vào đấu giá được kiểm tra qua NPC, giao diện sàn thực tế, yêu cầu trả giá và phản hồi bị từ chối. Backend kiểm tra tiền ký quỹ, gửi lại, hoàn tiền, nhận đồ, khởi động lại, túi đầy và đấu giá đồng thời giữa nhiều phòng.

Tâm Ma có kiểm thử quyền chủ phòng, bí mật vai/phiếu/vai phụ, nhiệm vụ, khoảng cách/hồi chiêu, Du Hồn, phá/sửa trận, timeout, gửi lại, lỗi lưu và quay về sau restart. Vai phụ kiểm tra phân vai theo tùy chọn, dán phù một lần mỗi vòng, đỡ Giết rồi tiêu phù, cấm Du Hồn dùng vai, Vấn Hồn theo xác gần nhất và giờ máy chủ, phạm vi Hồn Đăng, và lộ/giấu vai khi phong ấn. Linh Phù kiểm tra cấp sau nhiệm vụ thật, không cấp cho Ma/Du Hồn hoặc sau khi thắng, lựa chọn một lần, hai lớp khiên, lịch sử Độn/mốc 30 giây, kiểm tra mục tiêu, riêng tư kết quả và xóa trạng thái khi sang ván mới. Cờ cốt truyện kiểm tra chặng 29 cho người sống/Du Hồn/cả hai phe, không tính rời sớm, rollback/thử lại qua phòng chờ và ghi cờ cùng đường về. Kiểm thử WebSocket thật đi qua vào phòng, từ chối giao thức chiến đấu thường, chia vai, hạ người, ẩn Du Hồn khỏi snapshot, báo tang, chat và rời ván; kiểm thử DOM dùng giao diện thật để xác nhận giai đoạn bỏ phiếu, tùy chọn được máy chủ hỗ trợ, nút vai phụ, chọn/dùng Linh Phù, đóng bảng khi chết và hướng dẫn giới hạn.
