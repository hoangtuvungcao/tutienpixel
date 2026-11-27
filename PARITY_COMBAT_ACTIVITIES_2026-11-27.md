# Chiến đấu và hoạt động Pixel — phạm vi đã kiểm chứng ngày 27/11/2026

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

Đây là phần cập nhật cho nhóm chiến đấu và hoạt động có luật công khai. Không phải chứng nhận toàn bộ hai game đạt 100%. Báo cáo audit ban đầu ở workspace mô tả phiên bản trước đợt triển khai này; không dùng danh sách thiếu cũ để kết luận các tính năng dưới đây vẫn chưa có.

## Luật đã triển khai

| Nhóm | Hành vi máy chủ |
| --- | --- |
| DOT và khống chế | Cháy, độc, thương tổn, hồi máu bị giảm, chậm, choáng, đóng băng, ngủ, giữ chân, câm ấn và giải hiệu ứng theo định nghĩa kỹ năng. Nguồn gây sát thương, thời gian, map epoch và ghi công hạ mục tiêu do server giữ. |
| Đạn và vùng đánh | Đạn thẳng và đạn dẫn có thời gian bay, hướng ngắm, giao cắt quãng đường, giới hạn số mục tiêu, sát thương lan, vật cản và ngắt hiệu ứng khi chủ rời map. |
| Sinh lực | Khiên/BP/HP, hồi phục, Nhập Định và các hệ số biến hình/giảm trị liệu tham gia sát thương thật. |
| PvP | Cờ chiến, đồng đội, tông môn, tỉ thí, Đồ Sát; trận Chiến Bảng và tranh Phong Địa dùng quyền đánh riêng theo cặp hoặc tông đăng ký. Hỗ trợ trong giải 3v3 theo đúng đội được gán cùng trận/khu, loại khán giả và đối thủ dù còn chung cờ/tổ đội/tông môn cũ; bản sao Chiến Bảng không được coi là đồng đội. Không tin cờ thắng, sát thương hoặc thưởng gửi từ client. |
| Trận pháp | Sáu định nghĩa trận pháp, vòng đời, giới hạn, tài nguyên, cooldown, hiệu ứng lên người/quái và dọn khi đổi map; dữ liệu và gói tin dùng hợp đồng frontend. |
| Vận Tiêu | Xe thật, phí/lượt/ngày/giờ/cảnh giới/NPC, tốc độ kéo riêng, tuyến đường, cướp theo đóng góp sát thương gần đây, trần DPS, bảo hộ, hồi máu, mất xe khi bỏ xa/hết hạn, đổi chủ và giao hàng một lần. Xe không chạy qua logic thưởng quái. |
| Chiến Bảng | Chín bảng, 50 bot mỗi bảng được dựng từ hàm tạo bot public; snapshot người thật, soi, phạm vi khiêu chiến, lượt/reset 22h, bản sao chiến đấu thật trong khu riêng, đếm ngược, timeout, đổi hạng, thưởng và danh hiệu. Biên nhận thưởng và hàng đợi kết quả lưu bền để thử lại sau lỗi tài khoản. |
| Phong Địa | 40 khu; thứ Năm 21:00–21:30 giờ Việt Nam, khóa sổ 20:30; quyền đăng ký, cọc quỹ 20.000, tối đa hai khu, rút đủ cọc trước khóa; điều kiện vào tông 24h, khu không tranh/chiếm Bia, HP/DPS/hồi/bảo hộ/Chấn, giữ đất một tuần, hoàn nửa cọc tông thua và Uy Danh 100/60/30. Cọc/hoàn/thưởng dùng journal và biên nhận tông môn. |

Phong Địa chọn khu vào theo `khuNenVao` public: ưu tiên khu đã đăng ký đang tranh, rồi khu thuộc tông, rồi khu trống từ 40 xuống 1. Không còn mặc định ép mọi người vào khu 1.

XP Phong Địa đã nối vào hai nguồn phát sinh tại phòng: hạ quái và ngồi tu. Khu 1–4 ×2, 5–16 ×1,5, 17–40 ×1; map khác và khu ngoài 1–40 ×1. Hệ số dùng `room.map_id/khu`, nhân rate cấu hình trước làm tròn; trần rate ngồi tu áp trước hệ số khu và phần lẻ giữ trong save. `kill.exp` khớp số thực cộng. Không nhân nhiệm vụ/thư/giftcode hoặc tự đặt hệ số tiền. Thông báo 14/11 và `PhongDia.HANG` xác nhận hệ số; áp vào hai nguồn XP tự nhiên tại phòng là phạm vi local được ghi rõ, không phải bằng chứng đã có mã server gốc.

Hồi phục hỗ trợ và hai nhánh hồi HP/MP của trận pháp dùng cùng quyết định đồng minh theo ngữ cảnh. Trong giờ tranh Phong Địa, đồng minh phải là thành viên đủ tuổi của cùng tông đã đăng ký theo roster tông thực tế; không dựa vào bản sao `sect_id`, cờ hoặc tổ đội cũ. Ngoài trận tranh, luật đồng minh thông thường được giữ. Quyết định này đọc runtime sẵn trong phòng và roster đồng bộ, không chờ khóa registry bất đồng bộ khi đang giữ khóa phòng.

## Kiểm chứng có phạm vi

Lệnh `cargo test --bin tutienpixel-server systems::combat -- --nocapture` đã đạt **22/22**, gồm kiểm thử đội giải đấu thực sự không có liên minh cũ, đối thủ còn chung tổ đội/tông môn/cờ, khán giả, khác trận/khu và áp dụng kỹ năng hỗ trợ/trận hồi MP từ định nghĩa public.

Lệnh `cargo test --bin tutienpixel-server systems::formation -- --nocapture` đã đạt **8/8** cho vòng đời, tiêu hao, đích hợp lệ, hồi MP đúng đồng minh, giới hạn mục tiêu, thời gian báo trước, sát thương, mắt Tứ Tượng và dọn hiệu ứng.

Lệnh `cargo test --bin tutienpixel-server systems::social_competitions -- --nocapture` đã đạt **36/36**: Vận Tiêu 9, Chiến Bảng 12, Phong Địa 15. Các hàng đợi dịch chuyển của Chiến Bảng/Phong Địa đọc bằng peek, chỉ gỡ bằng ACK khớp đúng lệnh sau khi chuyển và lưu tài khoản; kiểm thử gồm reload giữa peek/ACK và lỗi ghi ACK vẫn giữ lệnh.

Lệnh `cargo test --bin tutienpixel-server ws::territory_integration_tests -- --nocapture` đã đạt **4/4**. Các kiểm thử đi qua hàm spawn thật hoặc WebSocket loopback thật: kết nối lại ở đất tông khác tự chọn khu sở hữu 40, hết khu hợp lệ về làng, qua cổng với khu 0 tự vào khu tông và trả danh sách đủ 40 khu, từ chối đổi sang đất tông khác, và tick đồng thời với spawn không đảo thứ tự khóa registry/phòng. HP/BP và map epoch được giữ trong luồng chuyển.

Các tình huống đã kiểm tra gồm điều kiện và tiêu hao, hai yêu cầu cạnh tranh, sai giá/thưởng do client gửi, túi không đủ chỗ, sát thương thực của bản sao, kết quả timeout, biên nhận qua reload, người chơi offline, kết nối lại bằng snapshot cũ, lỗi ghi registry, lỗi ghi tài khoản rồi nạp lại cả hai kho lưu, và ghi lại sau lỗi không nhân đôi tiền/vật phẩm/danh hiệu.

Rà độc lập Phong Địa tìm và đã sửa ba lỗi có kiểm thử hồi quy: runtime chủ Bia bị xóa trước khi commit kết quả; cảnh báo Chấn cũ nổ ngay khi hết bảo hộ; và chi quỹ tông đồng thời với ghi danh. Hiện runtime/lịch sử chỉ dọn sau commit, chiếm Bia hủy đợt Chấn cũ và cọc dùng cùng khóa quỹ với các thao tác tông môn.

Nộp nhiệm vụ tông môn (`sect.nv.nop`, gồm Đốn Củi Linh Mộc) hiện lưu vật phẩm, tiến độ/ngày, biên nhận yêu cầu, cống hiến cá nhân/tông và lịch sử trong cùng nhật ký redo trước khi gửi thành công. Nhật ký thị trường dùng chung được mở rộng bằng snapshot `sects` tùy chọn, vẫn đọc được nhật ký cũ; các lần lưu tài khoản/tông/thị trường và khởi động đều phục hồi nhật ký trước snapshot mới. Lỗi trước công bố hoàn tác thay đổi; đã công bố thì giữ thưởng/biên nhận để phục hồi, không hoàn tác mù. PostgreSQL từ chối nộp nhiệm vụ trước thay đổi vì hai worker SQL riêng chưa phải giao dịch chung. Các thao tác tông môn khác ngoài nộp nhiệm vụ vẫn dùng cơ chế lưu riêng cũ.

Lệnh `cargo test --bin tutienpixel-server systems::social_activities::sect -- --nocapture` đạt **12/12**, và `cargo test --bin tutienpixel-server state::market_persistence -- --nocapture` đạt **8/8**. Kiểm thử mới gồm lỗi chưa công bố, lỗi fsync sau rename, chặn writer mới khi phục hồi chưa xong, chặn snapshot tài khoản hoặc tông rồi restart ngay, nộp lại không nhân thưởng/lịch sử, giữ credential đã đổi, không gửi gói thành công khi chưa commit và PostgreSQL không chạy closure thay đổi. Rời/bị trục xuất/gia nhập cập nhật tracker và lưu việc hủy nhiệm vụ sai tông; trục xuất người offline cũng xóa nhiệm vụ cũ để không sống lại khi vào lại cùng tông.

Nhiệm vụ `to_doi_huyet_sac` có hook máy chủ `multiplayer::record_sect_huyet_entry`: chỉ chạy sau khi máy chủ thực sự đưa người vào phòng đã đăng ký, kiểm tra catalog `huyetSac`/`scope:party`, roster và membership registry thật, đủ **4 thành viên duy nhất còn sống** cùng map/khu/phòng và đúng vị trí online. Bốn người có thể thuộc các tông khác nhau hoặc không có tông, đúng mô tả public “ai cũng được”; chỉ người đang nhận đúng nhiệm vụ của tông hiện tại được ghi tiến độ. Tiến độ và bằng chứng entry lưu qua `transact_sect_task` trước khi phát tracker/state; gọi lại không tăng hoặc trả thưởng lần nữa. Nộp tại NPC dùng giao dịch nhiệm vụ hiện có và phần thưởng public **50 cống hiến, 100 kinh nghiệm tông, 3 Chiến Huân**. Hook này xác nhận nhiệm vụ cùng vào, không xác nhận hoàn thành toàn bộ phó bản.

Lệnh `cargo test --bin tutienpixel-server huyet -- --nocapture` đạt **3/3**: tổ đội giả/đếm trùng/người ngoài, người gục/HP 0 hoặc không hữu hạn, sai map/khu/vị trí online, đội nhiều tông, nhiệm vụ không phù hợp, client tự gửi count/entry, lưu snapshot rồi kết nối lại và nộp lại không nhân thưởng, lỗi phục hồi không phát tiến độ thành công và thử lại được. **Nhận nhiệm vụ Huyết Sắc vẫn đóng** với lý do cụ thể vì chưa có lối vào gameplay máy chủ hợp lệ; không coi các fixture đưa người vào phòng là đường vào đã hoàn thiện.

Các kiểm thử trên dùng tài khoản/dữ liệu tạm ở local. Chưa chứng minh tải nhiều người, PostgreSQL thật, mọi thiết bị hoặc độ tương đương mọi thuật toán backend public.

## Dữ liệu còn thiếu — không tự đặt

1. **Vận Tiêu:** client public không xuất bảng tiền giao hàng `VanTieu.THUONG`, trọng số phẩm xe `HANG_TY_LE` hoặc tỷ lệ rơi vật phẩm hiếm. Server chỉ nhận tiêu sau khi có bảng tin cậy và hợp lệ, nên bản catalog hiện tại từ chối trước khi trừ phí. Các số 501–504 chỉ tồn tại trong fixture kiểm thử, không phải thưởng gameplay. Không gọi luồng nhận tiêu đang bị chặn bởi thiếu bảng là đã mở hoàn chỉnh.
2. **Mua lượt Chiến Bảng:** client public có UI nhưng không có bảng giá mua các lượt. Server cần mảng tin cậy `ChienBang.GIA_MUA`; thiếu mảng thì từ chối và không trừ tiền. Giá fixture phục vụ kiểm thử việc tuần tự hóa, không phải giá public.
3. **Phong Địa:** hệ số XP đã tham gia hạ quái/ngồi tu theo phạm vi trên. Nguồn chính thức chưa công bố hệ số Linh Thạch cụ thể theo hạng hay mọi tham số quái bị che; không dùng số tự đặt để nhận parity.
4. **Nền chiến đấu:** catalog và hình học công khai không chứng minh mọi công thức chống chịu, chí mạng, proc/kháng/nội tại kín của server gốc. Các hiệu ứng đã triển khai không đồng nghĩa mọi tình huống chiến đấu đạt tuyệt đối.
5. **Hoạt động khác:** không dùng sự hiện diện của bản đồ, nút UI hay phản hồi `ok` để tính Lãm Làng, Yên Lãng, Sỹ Sách Điện, Tông Môn Chiến, Linh Thụ, chiến trường và toàn bộ sự kiện đã có luật/luồng thưởng hoàn chỉnh. Mỗi nhóm cần đối chiếu, triển khai và kiểm chứng riêng.
6. **Huyết Sắc/Huyết Xích:** `party.enter_dungeon` và state machine phó bản còn phải viết. Hướng dẫn chính thức `https://tutienpixel.online/huyet-xich-cam-dia` đọc lại ngày 27/11 làm rõ UI/catalog cũ: 1–6 người, 100 Linh Thạch/người/lượt, 5 lượt/ngày (Trúc Cơ 4), 900 giây. Có 6 Cổ Bích Mộc, 6 Trấn Thần Thạch, 5 Địa Linh Hóa Quả, 12 Trúc Cơ Thảo; mỗi điểm vận 3 giây, cho một món và dùng chung đội. Boss cuối mở Trúc Cơ Thảo, bắt đầu hạn sụp tối đa 2 phút. Các phần này đã có luật, không còn là unknown. Tỷ lệ đồ hiếm riêng và một số tham số boss chưa công bố; hook nhiệm vụ/phòng fixture chưa phải phó bản hoàn chỉnh.

## Nguồn công khai và mã đã lưu

Đã đọc lại `https://tutienpixel.online/trang-chu` (nhật ký 14/11), `/phong-dia`, `/huyet-xich-cam-dia` ngày 27/11/2026. Bài Phong Địa ngày 11/11 có trước bổ sung XP 14/11; không dùng việc bài cũ chỉ nhắc tiền rơi để phủ nhận thông báo XP mới.

- `frontend/src/engine/03_cultivation_and_game_systems.js`: module 46 Chiến Bảng; module 78 Phong Địa; module Vận Tiêu ngay trước Phong Địa. Các hằng server dùng đều đối chiếu với bản snapshot public đã lưu.
- `frontend/src/engine/09_hud_and_modal_controllers.js`: UI Chiến Bảng, Phong Địa, Vận Tiêu và mô tả hoạt động.
- `frontend/src/engine/07_cutscenes_and_dao_animations.js`: địch/bia/xe, tốc độ kéo xe và cách client đọc `tg`/`bs` để hiển thị cảnh báo/Chấn.
- `data/chien_bang_bots_public.json`: kết quả chạy chính hàm dựng bot public với catalog item/realm public, không phải danh sách bot tự viết.
- `data/world_data.json` phần `Sect.NHIEM_VU.to_doi_huyet_sac`, `Sect.HUYET_SAC_TO_DOI` và ba map `huyetSac`; `frontend/src/engine/09_hud_and_modal_controllers.js` module 532–533 và `07_cutscenes_and_dao_animations.js` hàm `Nt` của hướng dẫn Huyết Xích: ngưỡng nhiệm vụ, phần thưởng, yêu cầu/vòng đời được công khai và mâu thuẫn phí/số người được ghi nhận ở trên.

Mục tiêu 100% chỉ đóng được khi các bảng/quy tắc còn thiếu có nguồn đủ tin cậy và các luồng thực tế được kiểm chứng. Không chuyển số lượng test thành phần trăm hoàn thiện.
