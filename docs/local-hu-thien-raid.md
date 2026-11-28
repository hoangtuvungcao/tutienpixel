# Sỹ Sách Điện / Hư Thiên — bản chung người thật

`social_hu_thien_raid.rs` thay đường thử luyện Hư Thiên bằng một kỳ chung của máy chủ, có nhân vật thật từ các tông đối địch. Không tự tạo người chơi giả, không tự nhận cả tông khi một người báo danh, không lấy gói thưởng tuần hạng nhất làm phần thưởng hoàn thành bản.

## Nguồn công khai và lịch

Hợp đồng giao diện lấy từ module `HuThien` trong `frontend/src/engine/03_cultivation_and_game_systems.js`, `HuThienUI` và đường nhặt đồ trong `09_hud_and_modal_controllers.js`, cùng bản đồ/định nghĩa quái trong seed sạch **của repo này**. Không dùng SQL cấp workspace, tài khoản vận hành hoặc dịch vụ đang chạy.

- Múi giờ Việt Nam, thứ Năm: chốt lúc 20:00, mở lúc 20:16, ngừng nhận người lúc 20:36, kết thúc lúc 20:46.
- Tông và thành viên đủ ba giờ tuổi tại mốc chốt; Luyện Khí tầng 7 trở lên; ít nhất ba tài khoản hợp lệ mỗi tông và hai tông mỗi kỳ. Tông chủ cũng phải có dữ liệu tuổi thành viên hợp lệ. Kỳ thiếu điều kiện được hoãn.
- Danh sách chốt lưu thành tài liệu độc lập. Nếu máy chủ chỉ quan sát lần đầu sau 20:00, nó chốt dữ liệu hiện có với `lockedAt` và `observedAt` riêng; không thể tái tạo lịch sử cảnh giới hay lịch sử thành viên chưa từng lưu. Không tuyên bố đây là bản sao lịch sử hoàn chỉnh.
- Tối đa 20 người đang tham gia mỗi tông. Mỗi người tự tới Thủ Điện Sỹ Sách tại Miếu Ông Trường Con để vào; kiểm tra nhân vật thật, tài khoản tồn tại, vị trí, cảnh giới, hoạt động khác, trọng thương và giao chiến gần đây. Đổi tông sau chốt không được vào theo tông mới.

Một `id` kỳ và một khu riêng được dùng cho cả bốn ải. Từng người giữ vị trí ải riêng; quái, cửa, đóng góp và đồ rơi là trạng thái chung. Vào lại không tạo dòng nhân vật thứ hai hay xóa đóng góp. Thoát/ngắt mạng thả đồ đang giữ; lần vào lại từ NPC cũng dứt quyền giữ cũ khi không còn người online quan sát lần ngắt mạng.

## Chiến đấu, cửa và di chuyển

Ải 1 dùng chín vị trí Thủ Vệ công khai. Ngọc Phù vào người gây nhiều sát thương HP thực nhất lên quái đó, tối đa ba/người; hòa được chốt ổn định theo ID. Tông đủ ba viên mở cửa riêng. Sau 15 phút, người ở ải 1 thuộc tông chưa mở cửa được đưa ra. Ngọc Phù là trạng thái bản, không được thêm vào túi đồ.

Ải 2 dùng vị trí hai Trận Nhãn công khai. Hạ cả Trụ Băng và Trụ Hỏa mở hàng rào/cửa ải 3 cho mọi tông. Máy chủ chặn tọa độ hàng rào khi chưa mở; kiểm tra này bổ sung cho va chạm bản đồ thông thường. Hành lang `htCamChe` gây một đòn sát thương gốc bằng **7,5% HP tối đa mỗi giây**, kể cả đang bay, qua đường sát thương/passive bản địa. Đây là **mức local**, vì client chỉ công bố vùng và luật đốt máu, không công bố bảng sát thương server.

Ải 3 có một Sỹ Sách Đỉnh `htd_dinh`; mật thất có một Lôi Thú `htd_loi_thu`. Tất cả HP và trạng thái chết được lưu; không hồi quái để tạo thêm thưởng. Template sức mạnh local dựa vào người mở kỳ được giữ để dùng được với hệ thống chiến đấu hiện tại; số quái riêng, thông số cân bằng và xác suất private không được suy đoán thành dữ liệu gốc. Tọa độ Thủ Vệ, Trận Nhãn, Lôi Thú, spawn và đích portal lấy từ map public. Vòng xoáy local ở ải 2 tại `(26,18)` mở sau khi Đỉnh vỡ và đi vào mật thất; điều kiện/mốc bí mật private chưa có trong public.

`PK_AI` công khai là `{1:false,2:false,3:true,4:true}`. Chỉ người thật đã vào cùng kỳ, cùng map/khu, còn sống, khác tông chốt mới đánh nhau ở ải 3–4. Đòn gây chết thật tạo Hạ Sát; client báo thắng, quái giả và sát thương vượt HP không tạo điểm giả. Thời gian hồi sinh tăng 10/20/…/90 giây, hồi 70% HP và có ba giây miễn thương. Cả bốn bản đồ cấm đặt trận pháp qua chốt đặt trận bản địa.

Nội Điện lọc danh sách nhân vật và quái ở máy chủ: mục tiêu ngoài 224 px bị ẩn; mục tiêu nấp trong lụa `htNhin=2` chỉ lộ trong 52 px; vách/kệ `htNhin=1` chặn tia nhìn theo DDA public, góc chéo chỉ kín khi cả hai ô bên chặn. Tia dùng độ cao chân trừ 8 px; nhân vật đồng tông chốt luôn thấy nhau. Các hằng số giữ hình `RA/AN_HAN_MS/NHIP_MS` không có nơi gọi public được tìm thấy nên không tự suy ra bộ nhớ nhìn thấy. Cùng phép tính nhìn được dùng cho snapshot theo từng người nhận, danh sách quái trong `activity`/`legacy_status.session`, và chốt mục tiêu chính qua `client_target_visible` trước khi nhận đòn đánh/thi triển. Đòn diện rộng và hiệu ứng sát thương đang chạy giữ luật đánh trúng bản địa, không kiểm tra lại sương ở mọi lần trừ HP.

Đỉnh có pha hỏa công local khi còn sống và HP không quá 20%. UI public nói phun lửa xanh tím khi còn 10–20%; định nghĩa `htd_dinh.fireNova` công bố cảnh báo hai giây và bán kính 170 px, nhưng ẩn cooldown (`so_kin`) và không cung cấp sát thương thật. Bản local chọn ngưỡng 20%, cảnh báo hai giây tại vị trí Đỉnh, gây một đòn gốc bằng **20% HP tối đa** qua sát thương/passive/khiên bản địa, kể cả đang bay; sau khi xử lý chờ **sáu giây** mới cảnh báo lượt tiếp. Không tự thêm DOT. Né ra ngoài 170 px trước lúc nổ không trúng. Đây là lựa chọn local, không phải bảng chiêu private hoặc các con số minh họa trong hoạt cảnh hướng dẫn.

Cảnh báo dùng gói `act/long_luu_tinh` màu `xanh_tim` có sẵn, không sửa giao diện hay giả trường snapshot nova. Chỉ người sống cùng kỳ, cùng ải/khu được xem: người trong vùng nguy hiểm luôn được báo, kể cả bên kia kệ; người ngoài vùng chỉ được báo nếu nhìn thấy điểm nổ theo sương. Gói không chứa ID boss, nguồn đạn hay danh sách nhân vật/quái ẩn. Sát thương chốt theo vị trí thật khi nổ, không kiểm tra lại sương; chỉ người đã được gửi cảnh báo lượt đó trước hạn ít nhất 300 ms trong cùng phiên kết nối/map epoch mới trúng. Sequence, vị trí, lượt đang báo và cooldown nằm trong mob canonical; cảnh báo, HP, chết và revision cùng giao dịch `CombatDraft`. Chết boss, HP hồi trên ngưỡng hoặc hết kỳ hủy lượt chưa nổ; kỳ mới không kế thừa chiêu cũ. Restart giữ tối đa một lượt đang báo, gửi lại thời gian cảnh báo còn lại; không gây đòn đã hết cảnh báo khi cache người nhận bị mất. Lượt quá hạn hơn một giây bị bỏ và bắt đầu cooldown từ tick hiện tại, không dồn nhiều đòn bù.

## Kho chung local và quyền sở hữu

Mỗi boss tạo đúng một kho hữu hạn cho cả kỳ. Danh sách dưới đây là lựa chọn local bảo thủ từ ứng viên công khai, **không phải xác suất hay định mức private**:

| Nguồn | Vật phẩm | Số lượng | Cách chốt |
| --- | --- | ---: | --- |
| Sỹ Sách Đỉnh | `manh_yeu_dan_cap_3` | 2 | Giữ 30 giây |
| Sỹ Sách Đỉnh | `truc_co_dan` | 1 | Giữ 30 giây |
| Sỹ Sách Đỉnh | `phu_kim_giap` | 1 | Quang cầu phong ấn |
| Lôi Thú | `yeu_dan_cap_2` | 1 | Quang cầu phong ấn |
| Lôi Thú | `tu_khi_dan` | 1 | Quang cầu phong ấn |

Đồ cần đóng góp chiến đấu thật dương mới nhặt được; Ngọc Phù rơi ở ải 1 là ngoại lệ. Đồ vừa rơi có 1.200 ms nóng. Mỗi người chỉ giữ một món thường; đủ 30 giây mới có chủ, đang giữ không qua cửa. Chết, rời hoặc ngắt mạng thả lại món đó tại vị trí đã ghi nhận gần nhất trong đúng ải.

Quang cầu yêu cầu đứng trong bán kính 72 px, lệch không quá 8 px trong ba giây để ghi tên. Mốc bốc thăm local là 12 giây cộng 4.500 ms theo thứ tự món. Trọng số là đóng góp thực đã ghi. Di chuyển hoặc chết xóa tên; không có người đủ điều kiện thì lượt đóng không có chủ. Tick đầu sau khi hết kỳ không biến quyền giữ hay phiếu chưa xong thành vật phẩm.

Món có chủ được chiếu vào `flags.huthienOwned[lootId]`. Khi nhận, vật phẩm, lượng khóa bản địa `save.bound` và `flags.huthienClaimed[lootId]` được lưu chung một giao dịch. Bản sao có sẵn chưa khóa vẫn giữ trạng thái cũ. Túi đầy không mất quyền sở hữu; dọn túi rồi gọi lại lệnh nhận. Thử lại sau lỗi lưu hoặc khởi động lại không tạo thêm vật phẩm, lượng khóa hay biên nhận.

## Giao dịch, replay và giao diện

Mỗi thay đổi chiến đấu/cửa/đồ dùng `CombatDraft`. Tài liệu độc lập `huthien_raid_<startMillis>` giữ bản chính và CAS revision; hai ải cùng sửa từ một revision không được cùng ghi đè. Canonical còn tồn tại sau khi toàn bộ tài khoản thay hoặc bỏ `svActivity`. Danh sách thưởng Hư Thiên từ đường settle chung luôn rỗng; thưởng tuần Hạ Sát/Sát Thương Đỉnh do sổ xếp hạng riêng chịu trách nhiệm.

Trước khi kiểm tra vào lại bản đồ riêng, `recover_save` chiếu revision canonical và inbox có chủ vào bản lưu nhân vật cũ, giữ các trường return/biên nhận cá nhân. Bước khôi phục không thêm đồ vào túi. Hết giờ hoặc dòng nhân vật đã rời thì không tự mở lại tư cách tham dự.

Đường Hạ Sát giữ dấu chết bản địa trước khi đổi đồng hồ hồi sinh tăng dần. Replay cùng lần gục dùng lại dấu đó, không tạo thêm biên nhận hạ sát.

Lệnh public: `huthien.xem`, `huthien.vao`, `huthien.nhat {id}`, `huthien.roi`; `huthien.thuong`/`nhan`/`nhanThuong` thử nhận inbox. Đồng hồ gục gửi `act:"hs"` với `den/lan/cho`. Đồ rơi đi qua `loot`/`loot_gone` nhưng không vào kho `room.loot` thông thường, vì kho đó sẽ bỏ qua sổ chủ sở hữu. Cờ `cam:true` của Ngọc Phù được giữ để client public chuyển tương tác tới `huthien.nhat`. Quang cầu dùng `vn:3000, pa:null` để client gửi tương tác đứng yên thay vì bỏ qua món có `vnPa`.

## Kiểm chứng

`social_hu_thien_raid_tests.rs` có 20 kiểm thử native cho mốc lịch/tuổi, người thật đối địch, rollback admission/HP/điểm/thưởng, token và cửa, sát thương HP thực, chỉ một kho boss, giữ 30 giây, chết/di chuyển/ngắt mạng/vào lại, túi đầy và lượng khóa, CAS cạnh tranh, mất nhân chứng cuối, đóng kỳ, tia nhìn/sương, lọc quái theo người nhận trong snapshot/trạng thái, chốt mục tiêu chính, khôi phục canonical và hỏa công thấp máu/cảnh báo/né đòn/reconnect. Chúng nằm trong lượt đầy đủ `gameplay-current11` đạt 844/844 với 112 đầu vào không đổi; PostgreSQL thật 2/2, release và kiểm tra runtime trên đúng binary đều đạt. Xem [báo cáo xác minh](VERIFICATION.md) và [checksum bản chốt](capacity-evidence/2026-11-29/SHA256SUMS.pixel-gameplay-current11). Hai kiểm thử giao diện `hu-thien-status.test.cjs` đã qua; đối chiếu trực tiếp module HuThien public xác nhận bảy điều kiện lịch/PK/tầm nhìn và đích spawn bốn map. Các bộ kiểm tra có phạm vi riêng, không cộng thành tổng mới.
