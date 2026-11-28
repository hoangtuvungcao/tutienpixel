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

## Tông Môn Chiến người thật

Tông Chủ, hoặc Trưởng Lão khi Tông Chủ offline, chọn **Tông Môn Chiến → Ghép hai tông**. Mỗi bên phải là một tông khác nhau, có 3–10 tài khoản thật cùng khu, vào tông đủ 3 giờ và còn lượt. Luật ghép cục bộ mở cả ngày, gom phòng 5 giây, hàng chờ tự hủy sau 2 phút. Chờ hoặc hủy ghép không tiêu lượt; chỉ khi cả hai tông được nhận vào, máy chủ mới trừ một lượt/người/ngày. Thành viên thường có thể rút riêng, chỉ người có quyền ghi danh mới hủy được cả hàng ghép tông.

Một cặp gồm ba hiệp theo vai và hằng số public: Tông Chủ ưu tiên đấu 1v1, hai Trưởng Lão mạnh nhất còn lại ưu tiên đấu 2v2, rồi hỗn chiến toàn đội tối đa 10v10. Khi thiếu đúng chức danh, chọn người mạnh nhất còn lại; thứ tự sức mạnh cục bộ dùng cảnh giới rồi kinh nghiệm, hòa thì mã tài khoản. Mỗi hiệp chờ vào tối đa 30 giây, đếm ngược 3 giây, đánh 90 giây, nghỉ 20 giây; reset sinh lực khi vào hiệp mới. Mỗi người có một mạng trong từng hiệp. Hết giờ so tổng tỷ lệ Khí Huyết còn lại, làm tròn tới phần nghìn, bằng nhau thì hòa. Cặp cục bộ kết thúc trong tối đa 8 phút, không tự nhận đã tái dựng lịch đấu bảng hoặc nhánh giải public.

Thắng hiệp +1 điểm, hòa +1 cho mỗi bên; thắng cặp thêm 2 điểm. Quỹ tông nhận 10.000 Linh Thạch khi thắng, 5.000 khi hòa, 0 khi thua. Người thực sự ra sân nhận 10/6/3 Chiến Huân theo thắng/hòa/thua; người bỏ trận hoặc chưa thi đấu không nhận. Kết quả, điểm tông, quỹ tông, sổ chống cấp trùng và trạng thái nhân vật được ghi trong cùng giao dịch. Lỗi ghi không công bố sát thương, kết quả, quà hoặc tiền quỹ; lần thử sau chỉ chốt một lần.

Đánh và hỗ trợ đi qua combat thật giữa người chơi: hai phe đối địch mới gây sát thương, chỉ người được chọn còn sống trong hiệp đang đánh được hỗ trợ đồng phe. Dự bị, người đã gục và người bỏ trận không giúp người đang thi đấu; tổ đội hoặc cờ Đồ Sát mang theo không thay đổi phe. Hạ sát người thật được ghi vào bảng Tông Môn Chiến, NPC thử luyện không được tính. Mất kết nối giữ chỗ 45 giây theo chính sách cục bộ; vào lại giữ hiệp, mạng, sát thương và đường về, không trừ thêm lượt. Quá hạn bị tính bỏ trận; hết người đủ tư cách ở một phe thì xử thua. Danh sách cuối được giữ cho tài khoản offline trước khi người khác bắt đầu hoạt động mới.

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
