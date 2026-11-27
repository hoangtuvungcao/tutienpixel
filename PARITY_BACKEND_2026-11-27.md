# Tu Tiên Pixel — kiểm toán ban đầu các intent giao diện (lịch sử)

> Đây là baseline trước nhiều đợt sửa trong ngày 27/11/2026. Các bảng lỗi, số lệnh, số dòng và probe phía dưới mô tả **mốc ban đầu**, không phải checklist chưa làm của source hiện tại. Quest, forge/ritual, party/tỉ thí, phù/thức ăn, trận pháp, bí tịch, tông môn, chợ và đấu giá đã có các đợt triển khai/kiểm tra tiếp. Xem [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md) để tới báo cáo theo hệ và các giới hạn còn đúng.

Ngày kiểm tra: **27/11/2026**. Phạm vi: backend Rust trong `src/`, giao diện `frontend/src/engine/`, dữ liệu `data/game_data.json` và `data/world_data.json`. Đợt baseline này chỉ kiểm toán và probe, không sửa gameplay hay dữ liệu thật. Các đợt sửa tiếp được liên kết trong chỉ mục hiện trạng phía trên.

## Kết luận và giới hạn bằng chứng

Ở mốc kiểm toán ban đầu, backend **chưa bao phủ đầy đủ tính năng mà giao diện cung cấp**. Việc có nhánh xử lý cho một tên lệnh không đồng nghĩa tính năng đã được triển khai: có nhánh báo chưa mở, nhánh chỉ trả thành công, nhánh trả sai cấu trúc dữ liệu, và nhánh áp dụng luật đơn giản khác bộ luật đang có trong giao diện.

- **LOCAL**: đường gọi giao diện và hành vi Rust đọc được trực tiếp trong cùng workspace. Đây là bằng chứng chắc chắn về sự không khớp nội bộ, không cần suy luận cách máy chủ gốc vận hành.
- **PUBLIC**: mã/dữ liệu giao diện công khai từ snapshot bên dưới. Chỉ dùng làm bằng chứng luật phía client; không coi đây là mã máy chủ gốc.
- **UNKNOWN**: hành vi, trọng số kín hoặc chính sách chỉ tồn tại trên máy chủ gốc chưa quan sát được. Không tự đặt quy tắc thay thế để tuyên bố tương đương.
- **TEST**: kiểm thử nội bộ vượt qua chỉ chứng minh những tình huống đã được kiểm thử, không chứng minh tương đương tính năng với bản công khai.

Snapshot công khai do tác vụ chính thu thập: `../artifacts/parity/public/tutienpixel/7b5c47a2d0ae0a31.js`; thông tin URL, HTTP status và hash nằm trong `../artifacts/parity/public/tutienpixel/manifest.json`. Nguồn vào `https://tutien2d.online/` chuyển tới `https://tutien2d.com/`; bundle `https://tutien2d.com/src/game.d72f502f81ee.js`, SHA-256 `0f4185895dda26b13bed97fedb4715061fde09988c0207bc05601676c06b21df`. `data/item_pricing_source.json:1` cũng lưu provenance của phép đối chiếu giá riêng trước đó.

### Bằng chứng PUBLIC đã kiểm tra

Đã đọc artifact `../artifacts/parity/pixel-reference-comparison.json`; có thể tái lập từ workspace gốc bằng `node scripts/compare-pixel-reference.mjs`. Script chỉ parse nguồn, lấy thứ tự node-kind TypeScript cùng giá trị identifier/literal, operator unary và cờ khai báo let/const, bỏ khác biệt khoảng trắng/comment/cách viết dấu nháy/số và băm initializer; **không thực thi bundle**. Bản chạy cuối có self-check phân biệt `!x`/`-x`, `x++`/`x--`, let/const, toán tử nhị phân và optional chain; kết quả module vẫn giữ nguyên. Các initializer sau có cây cú pháp chuẩn hóa bằng nhau giữa local và snapshot công khai:

| Module | Local initializer | Dòng initializer trong bundle công khai | Kết quả |
| --- | --- | --- | --- |
| Inventory | `02_items_skills_and_quests.js:16` | 4426 | 1/1 bằng nhau |
| Quest | `02_items_skills_and_quests.js:1021` | 4429 | 1/1 bằng nhau |
| Food | `02_items_skills_and_quests.js:3861` | 4459 | 1/1 bằng nhau |
| Talismans | `02_items_skills_and_quests.js:3915` | 4462 | 1/1 bằng nhau |
| ThanBinh | `02_items_skills_and_quests.js:4166` | 4474 | 1/1 bằng nhau |
| DotPhaChieu | `02_items_skills_and_quests.js:4219` | 4477 | 1/1 bằng nhau |
| LinhCanTang | `02_items_skills_and_quests.js:4297` | 4480 | 1/1 bằng nhau |
| SceneWorld | 4 initializer chung ở file `07` và initializer chính `09_hud_and_modal_controllers.js:8230` | 5563, 5566, 5569, 5593, 5971 | 5/5 bằng nhau |

Vì vậy các khác biệt Rust so với luật **Food, Talismans, ThanBinh, DotPhaChieu, Inventory/Quest/LinhCanTang** dẫn ở phần sau có thêm cơ sở PUBLIC, không chỉ là so với một frontend local chưa xác thực. Các đường core `forge/ritual.tayTuy/qi.surge/revive` nằm trong SceneWorld chính cũng có bằng chứng cùng cây cú pháp với bản công khai. Điều này vẫn không chứng minh luật kín phía máy chủ gốc hoặc mọi module khác.

**Gateway không có bằng chứng bằng nhau toàn bộ:** 4 initializer chung khớp, nhưng initializer chính local `07_cutscenes_and_dao_animations.js:34855` khác public line 5749. Artifact đánh dấu `Gateway.equal=false`. Báo cáo không nâng toàn bộ bộ lệnh/protocol Gateway thành PUBLIC-equivalent, và không gọi riêng sự khác biệt hash này là lỗi nếu chưa phân tích nội dung. Các mismatch namespace/act ở backend vẫn được xác nhận theo request mà frontend local thực sự gửi.

Không đăng nhập máy chủ gốc, không gọi lệnh thay đổi tài khoản gốc, không thử nghiệm trên save thật. Đây không phải chứng nhận toàn bộ gameplay, bảo mật hay kinh tế của hai máy chủ tương đương nhau.

## Phương pháp và độ bao phủ lệnh

Đã parse mọi file JavaScript trong `frontend/src/engine/` bằng `@babel/parser`, duyệt mọi lời gọi member `.cmd(...)`, sau đó lần các tham số của hàm bao tới nơi gọi bằng binding/reference của `@babel/traverse`. Với biểu thức điều kiện, xét cả hai kết quả; với ghép prefix, ghi riêng họ lệnh khi chưa giải hết suffix. Đã đọc các điểm gọi trung gian để xác nhận chúng chuyển tới Gateway, không chỉ tìm chuỗi bằng grep.

Kết quả tĩnh tại thời điểm kiểm tra:

| Nhóm quan sát | Kết quả |
| --- | --- |
| Tên lệnh viết bằng chuỗi trực tiếp ở `.cmd(...)` | 134 tên khác nhau, 149 điểm gọi |
| Điểm gọi `.cmd(...)` dùng biểu thức/tham số động | 25 điểm gọi |
| Tên cụ thể bổ sung lần được qua hàm bao/điều kiện | 107 tên khác nhau, không trùng 134 tên trên |
| Tổng tên cụ thể quan sát được | 241; **không phải tổng số tính năng** |
| 107 tên bổ sung so với nhánh Rust | 5 tên `linhthu.*` gặp prefix guard; 102 tên còn lại gặp fallback chưa hỗ trợ |
| Họ prefix chưa liệt kê mọi suffix | `tmc.*`, `chientruong.*`, `tamlo.*`, `vetnut.*` |
| Điểm pass-through chưa giải toàn bộ theo data flow | `08_entities_network_and_gateway.js:108`, `09_hud_and_modal_controllers.js:9382`, `:9385`; các UI con Đấu Giá/Chợ đã được đọc riêng nhưng không tuyên bố bộ phân tích là đầy đủ hình thức |

Cả 134 tên viết trực tiếp đều xuất hiện trong một nhánh handler Rust. Không được dùng con số này làm tỷ lệ hoàn thiện: 25 tên nằm cùng nhánh chỉ trả `{ok:true}`, và nhiều tên khác bị vô hiệu hóa.

Đường dispatch thực tế là `src/ws.rs:973–1043`: `op=cmd`/`act` có `cmd` lần lượt vào cultivation, inventory, social; social có fallback lỗi tại `src/systems/social_activities.rs:465`. `Gateway.cmd` luôn đặt `op="cmd"` và tên ở `cmd` (`frontend/src/engine/07_cutscenes_and_dao_animations.js:36009`). Một handler `op` riêng không tự động hỗ trợ lệnh cùng tên trong namespace `cmd`.

## Các khoảng trống ưu tiên cao

| Mức | Phát hiện LOCAL chắc chắn | Bằng chứng và tác động |
| --- | --- | --- |
| P1 | Nút hồi sinh gửi sai namespace so với backend | `09_hud_and_modal_controllers.js:10393` gọi hàm `r("revive",{mode:"home"/"spot"})`; `r` gửi `Gateway.cmd` tại `:8237`. Rust có **op** `revive` ở `src/ws.rs:531`, nhưng không có **cmd** `revive`; rơi lỗi ở `social_activities.rs:465`. Các kiểm thử helper hồi sinh không bao phủ đường gọi từ nút UI này. |
| P1 | Nhiệm vụ chính chưa đi hết | `quest_stage_complete` chỉ có case 0–18 và `_=>false` tại `src/systems/inventory.rs:235–286`; dữ liệu `Quest.STAGE_COUNT=38` trong `data/world_data.json`. Stage 17 đòi `bach_khoa_done` (`inventory.rs:283`), nhưng `quest.bachKhoaAnswer` bị từ chối ở `:966` và không có nơi nào khác trong backend đặt cờ đó. Với save chưa có cờ sẵn, luồng Bách Khoa không hoàn thành trên server. Stage từ 19 trở đi luôn bị `quest.turnIn` từ chối (`:909–914`). |
| P1 | Rèn đồ và các đường ritual không có handler tương ứng | `forge` gửi từ `09_hud_and_modal_controllers.js:10090`; `lake.scoop` tại `:9281`; `ritual.tayTuy` tại `:9891`; `qi.surge` tại `:10258`; đều đi qua `:8237` và fallback `social_activities.rs:465`. Riêng `bag.useItem` có đường khác dùng Tẩy Tuỷ Thang/Tụ Khí Dược tại `inventory.rs:518–549`, nên đây là lỗi đường gọi/luật nghi thức, **không suy rộng thành mọi cách dùng hai vật phẩm đều hỏng**. |
| P1 | Đột phá chiêu trả thành công nhưng không nâng cấp | `src/systems/cultivation.rs:345–357` chỉ lấy ID tùy ý, push state, trả `ok:true`; không kiểm tra sở hữu, nguyên liệu, tiền, Đạo Hạnh hay cập nhật tầng. UI gọi ở `09_hud_and_modal_controllers.js:2880`, chờ `goc/tang/h/kho/thanh/gia` tại `:2870–2876`. Bộ luật đầy đủ của client nằm ở `02_items_skills_and_quests.js:4221–4290`. |
| P1 | Tỉ thí không bắt đầu theo hành động UI đang gửi | Gateway gửi `act:"challenge"` (`07_cutscenes_and_dao_animations.js:36054`) và `decline/yield` (`:36055`); `src/ws.rs:842–922` chỉ xử lý `invite` và `accept`, bỏ qua hành động còn lại. |
| P1 | Party mới là phản hồi một người | UI có invite/accept/decline/kick/promote/enter_dungeon/tuyen/vao_tuyen (`07_cutscenes_and_dao_animations.js:36034`); `src/ws.rs:927–962` trả một party tự tạo gồm chính người gửi cho mọi act trừ leave. Không có cập nhật nhóm/mời/chuyển trưởng/thành viên; `party_id` không được dùng để vận hành nhóm (`src/state.rs:536`). |
| P1 | Phù chú áp dụng một hiệu ứng chung cho mọi loại | `inventory.rs:759–795` chỉ kiểm tra item thuộc `Talismans.DEFS`, trừ một lá rồi hồi 25% HP, đầy BP và gửi cố định `sh=150,shT=8,ht=6,hm=1.35`. Không dùng aim, SP, cooldown, damage/restoreMp/shield riêng, requestId/mapEpoch. Chín định nghĩa khác nhau ở `02_items_skills_and_quests.js:3917–3940`; ví dụ Thanh Tâm Phù phải hồi MP, không phải một lá bùa hồi HP chung. Gateway gửi đủ aim/requestId/mapEpoch ở `07_cutscenes_and_dao_animations.js:36018`. |
| P1 | Bán được trận bàn nhưng chưa thi triển được | Mua trận có xử lý ở `inventory.rs:670`; Gateway gửi `op=formation,act=begin/dismiss` tại `07_cutscenes_and_dao_animations.js:36027–36031`; `src/ws.rs:965–967` luôn trả lỗi chưa mở. Sự tồn tại bảng `Formations.DEFS` không phải triển khai cơ chế trận. |
| P1 | Thức ăn không duy trì hiệu lực theo dữ liệu | `inventory.rs:797–820` tiêu hao món rồi hồi đầy HP/MP/SP ngay, không lưu giờ hết hạn/giới hạn cộng dồn/hiệu lực hồi theo giây/đổi món/minRealm. Client `Food.eat/tick/serialize` tại `02_items_skills_and_quests.js:3863–3899` quản lý các quy tắc đó và đánh dấu nhiệm vụ ăn món. Không đồng nhất mua món đã có với ăn món đúng luật. |
| P1 | Thần Binh Luân là một pool giản lược | `inventory.rs:637–668` trừ 10.000 LT rồi chọn đều trong 6 ID cố định, không kiểm tra realm, đạo, bảo đảm, hoàn khi trùng hay trạng thái quay. Client `ThanBinh` ở `02_items_skills_and_quests.js:4168–4212` có 40 hàng (gồm `bi_an`), 6 nhánh bí ẩn, realm Trúc Cơ, bảo đảm 50, hoàn 3.000/1.000, flags và trạng thái kết quả. **Trọng số kín/ThanBinhHauKy của máy chủ gốc là UNKNOWN; không thể lấy chia đều pool40 làm bản sửa đúng.** |

P1 nghĩa là ảnh hưởng trực tiếp khả năng dùng một tính năng/tiến trình hoặc luật tiêu hao/phần thưởng; đây là thứ tự xử lý, không phải kết luận về mức độ khai thác của máy chủ công khai.

## Các nhánh bị chặn rõ ràng

| Nhóm | Lệnh và kết quả hiện tại | Nguồn |
| --- | --- | --- |
| Tẩy niệm | `item.tayNiem` luôn lỗi chưa mở | `src/systems/inventory.rs:495` |
| Bách Khoa | `quest.bachKhoaAnswer` luôn lỗi chưa mở | `inventory.rs:966` |
| Dược Công | `seed.start`, `seed.collect`, `seed.complete`, `seed.escortComplete`, `seed.cancel` luôn lỗi. `seed.buyPack` riêng đã có thực hiện trừ Dược Công/cấp hạt; đó không làm chuỗi kiếm Dược Công hoàn chỉnh. | `inventory.rs:1074–1130` |
| Mở hộp/dùng vật phẩm | `bag.useItem`/`hop.mo` chỉ chấp nhận `tay_tuy_thang`, `tu_khi_duoc`; mọi hộp khác bị báo chưa hỗ trợ | `inventory.rs:518–528`; UI hộp tại `09_hud_and_modal_controllers.js:3020` |
| Đấu giá/đổi lệnh | `daugia.tra`, `daugia.nhan`, `daogia.buy`, `doilenh.doi` luôn lỗi | `social_activities.rs:439–444` |
| Tông môn | `sect.nangCap`, `sect.sua`, `sect.muaLenh`, `sect.xinVao`, `sect.huyDon`, `sect.moi`, `sect.traLoiMoi`, `sect.nv.xem`, `sect.nv.chatCay`, `sectskill.buy` cùng báo chưa mở. `sect.roi/giaiTan/chat` được xử lý riêng trong cùng nhánh, không được gộp là đều disabled. Giải tán còn bị chặn riêng khi dùng PostgreSQL. | `social_activities.rs:177–231` |
| Hoạt động theo prefix | `chientruong.*`, `tamlo.*`, `tmc.*`, `vetnut.*`, `linhthu.*` luôn lỗi chưa mở, **trừ** `vetnut.muaVe` khớp nhánh ack-only trước đó | `social_activities.rs:445–462`; wrappers tại `07_cutscenes_and_dao_animations.js:36007,36055–36056` và `09_hud_and_modal_controllers.js:741` |

## Nhánh chỉ báo thành công và dữ liệu giả/lệch schema

`src/systems/social_activities.rs:445–453` trả chính xác `{ok:true}` cho **25 tên** dưới đây; không đọc payload, không tính phí, không cập nhật trạng thái nghiệp vụ trong save, không cấp phần thưởng và không trả state của hệ thống (outer dispatcher vẫn có thể persist bản save không đổi):

```text
hoatdong.xem, sukien.xem,
chienbang.xem, chienbang.soi, chienbang.danh, chienbang.mua,
linhsung.xem, hacthi.tayNai, hacthi.dauGia,
huthien.xem, huthien.nhat, lamlang.xem, tamma.xem, phongdia.xem,
daihoi.doi, daiphu.thachDau, vetnut.muaVe, tanNien.xem, tanNien.phong,
pref.thanhChieu, pref.vongCung, ui.mo, gopy, khaosat.gui, email.soat
```

Các tên đột biến như `chienbang.mua`, `huthien.nhat`, `daihoi.doi`, `vetnut.muaVe` không thể coi đã thực hiện vì có ack. Với `ui.mo` hay preference, tác động có thể chỉ là telemetry/tuỳ chọn; mức quan trọng thấp hơn, chưa có bằng chứng cần phần thưởng. Không gộp mọi ack-only thành cùng một mức lỗi nghiệp vụ.

Các trường hợp riêng:

- `hon.tuDong`: UI gửi `bat` tại `07_cutscenes_and_dao_animations.js:36016`; nhánh chung `cultivation.rs:759–803` không đọc `bat`, không lưu bật/tắt và không triển khai đánh tự động của tín vật.
- `bitich.point`/`bitich.equipTask`: `cultivation.rs:600–658` kiểm tra stage/realm, push state rồi báo thành công; hai tên này không có mutation riêng. `bitich.start` và `bitich.finish` trong cùng nhánh **có** thay đổi trạng thái/phần thưởng, không nên gọi cả nhóm là no-op.
- `keThu`: luôn `ds:[]` (`social_activities.rs:263`), không truy vấn danh sách kẻ thù.
- `daugia.xem`: dựng lại hai listing cố định với hạn `now+1h` (`social_activities.rs:416–437`), nhưng trả `ds`; UI thực sự đọc `phien`, `cho`, `bayGio` (`08_entities_network_and_gateway.js:43–52`). Vì vậy hai hàng dựng sẵn cũng không đúng contract hiển thị phiên.
- `linhcan.xem`: trả `{he,tang}` (`cultivation.rs:272–291`); UI chỉ cập nhật state khi có `n.lc` (`09_hud_and_modal_controllers.js:4882`). Các bảng nâng cấp khác của Linh Căn cũng chưa có handler, xem bảng lệnh động.
- `xephang.xem`, `xephang.tusi`, `vinhdanh.xem`: dùng cùng danh sách `exp+kills*10`, cùng trả `ds/tusi`, `tong:[]` (`social_activities.rs:370–413`). UI `xephang.tusi` gửi tên và đòi detail `ten/hang/canhGioi/tong/online` (`09_hud_and_modal_controllers.js:12683`); backend không lọc người cần xem hoặc trả contract đó. Các bảng boss, tông chiến, vết nứt, đại hội không được chứng minh bằng bảng này.
- `sect.chat` gửi lại chính người gửi bằng `send_to_player`, không gửi tới các đồng môn (`social_activities.rs:215–225`).
- `truyentong.di` và `thoatKet` cùng đặt tọa độ `(272,848)` trong **map hiện tại**, bỏ qua đích truyền tống (`social_activities.rs:287–301`); UI truyền tống chọn đích ở `09_hud_and_modal_controllers.js:6572`.

## Lệnh ghép động/hàm bao chưa được backend phục vụ

Tất cả tên trong bảng sau đều là call path của giao diện đọc được, không chỉ là tên xuất hiện trong dữ liệu. Trừ nhóm Linh Thú có prefix guard, các tên này không có nhánh trong ba handler và đi vào lỗi `Máy chủ chưa hỗ trợ: ...` (`social_activities.rs:465`). Tổng: **107 tên**, gồm **102 fallback** và **5 bị guard từ chối**.

Đường dẫn rút gọn `07`, `08`, `09` trong bảng lần lượt là các file đầy đủ trong `frontend/src/engine/`: `07_cutscenes_and_dao_animations.js`, `08_entities_network_and_gateway.js`, `09_hud_and_modal_controllers.js`.

| Hệ thống / số tên | Tên cụ thể bổ sung | Điểm chuyển lệnh và nơi cấp giá trị |
| --- | --- | --- |
| Chợ / 6 | `market.xem`, `market.dang`, `market.cuatoi`, `market.rut`, `market.mua`, `market.nhan` | `07:37689`, nguồn giá trị `:37654,37674,37680,37683,37700,37704,37707`; Gateway inject tại `09:9382` |
| Vạn Côn / 10 | `vc.ra`, `vc.thu`, `vc.giat`, `vc.giu`, `vc.con`, `vc.quang`, `vc.xem`, `vc.bang`, `vc.doi`, `vc.vao` | `08:2416`, các caller `:2449–2477,2576,2660–2676,3019–3054,3137` |
| Linh Thú / 5 | `linhthu.hoiSinh`, `linhthu.roi`, `linhthu.ghiDanh`, `linhthu.huy`, `linhthu.xem` | `09:741`, caller `:778,856,952,955`; bị prefix guard `social_activities.rs:459` |
| Tông môn / 9 | `sect.nv.nop`, `sect.nv.bo`, `sect.nv.nhan`, `sect.duyet`, `sect.duyetHet`, `sect.phong`, `sect.giang`, `sect.nhuong`, `sect.duoi` | `09:1204` → `:1224–1229`; `09:2529` → `:2488,2509–2510` |
| Tín vật / 1 | `hon.luyen` | `09:1392`, caller `:1343–1385` |
| Khôi lỗi / 2 | `khoiloi.thu`, `khoiloi.goi` | điều kiện tại `09:1437` |
| Linh Sủng / 11 | `linhsung.hoi`, `linhsung.thu`, `linhsung.goi`, `linhsung.an`, `linhsung.tienHoa`, `linhsung.khoa`, `linhsung.tha`, `linhsung.cheDo`, `linhsung.no`, `linhsung.ap`, `linhsung.khai` | `09:1574`, caller `:1494–1541` |
| Hắc Thị / 13 | `hacthi.amHieu`, `hacthi.noi`, `hacthi.giaoSo`, `hacthi.dongGoi`, `hacthi.giaoChuyen`, `hacthi.tamKiep`, `hacthi.nhan`, `hacthi.cong`, `hacthi.ban`, `hacthi.doi`, `hacthi.goRa`, `hacthi.boPhieu`, `hacthi.xem` | `09:1795`, caller `:1804–1935`; điều kiện `:1854` |
| Linh Căn / 8 | `linhcan.boi`, `linhcan.tayCan`, `linhcan.tayChot`, `linhcan.dinhCan`, `linhcan.songMo`, `linhcan.songDoi`, `linhcan.honDo`, `linhcan.chonDau` | `09:4880`, bảng/nút gọi tại `:4905` |
| Core / 5 | `lake.scoop`, `ritual.tayTuy`, `forge`, `qi.surge`, `revive` | `09:8237`, caller `:9281,9891,10090,10258,10393` |
| Vận Tiêu / 3 | `vantieu.giao`, `vantieu.nhan`, `vantieu.bo` | `09:10308` → `:8817,8824`; `09:11684` → `:11686–11688` |
| Lãm Làng / 6 | `lamlang.mo`, `lamlang.vao`, `lamlang.doi`, `lamlang.roi`, `lamlang.the`, `lamlang.moLao` | `09:10570`, caller `:10573–10634` |
| Tâm Ma / 24 | `tamma.thuyen`, `tamma.soi`, `tamma.chuong`, `tamma.giu`, `tamma.lam`, `tamma.bao`, `tamma.phe`, `tamma.don`, `tamma.kiep`, `tamma.tim`, `tamma.vao`, `tamma.mo`, `tamma.vanHon`, `tamma.hoPhap`, `tamma.chieuAnh`, `tamma.huyen`, `tamma.banhBao`, `tamma.chieuHon`, `tamma.roi`, `tamma.noi`, `tamma.caiDat`, `tamma.khai`, `tamma.linhPhu`, `tamma.phieu` | `09:10669`, caller `:10712–11042` |
| Phong Địa / 2 | `phongdia.huy`, `phongdia.ghiDanh` | điều kiện tại `09:11637` |
| Hư Thiên / 2 | `huthien.roi`, `huthien.vao` | `09:11790`, caller `:11813,11849` |

## Các op riêng cần tách khỏi cmd

- `formation`: explicit unavailable ở `src/ws.rs:965`; không được suy từ `formation.buy` rằng đã đặt/duy trì trận được.
- `kn`: chỉ ack `ok:true` ở `src/ws.rs:969–970`; Gateway gửi `act/id/ma` của Khảo Nghiệm tại `07_cutscenes_and_dao_animations.js:36056`, backend không xử lý chúng.
- `daihoi`: Gateway gửi op này tại `07_cutscenes_and_dao_animations.js:36055`; không có case trong `src/ws.rs`, nên bị bỏ qua ở fallback `src/ws.rs:1044`. `daihoi.doi` riêng cũng chỉ ack-only.
- `duel`, `party`: các mismatch cụ thể đã nêu ở bảng ưu tiên; không nên ghi đơn giản là “đã có PvP/party” chỉ vì có handler op.
- `revive`: helper/op đã có thực hiện hồi sinh, nhưng UI cmd route không khớp. Cần kiểm tra cả request thực của client sau khi sửa, không chỉ unit test helper.

## Có xử lý thật nhưng chưa được chứng minh tương đương toàn bộ luật

Các nhóm sau có đọc điều kiện và thay đổi state thực; **không gọi là stub**, cũng **không xác nhận parity** chỉ từ sự tồn tại của nhánh:

- Cultivation: meditate/breakthrough, tẩy Linh Căn cơ bản, chọn skill/bị động, lĩnh ngộ sách, gacha bí tịch, nhận/trả tín vật, chuyển đạo, cúng/tẩy nghiệp, mua sách/đan/trận Cửu U (`src/systems/cultivation.rs:153–908`). `bitich.start/finish` có tiến trình/tiêu hao riêng. Chưa kiểm thử mọi điều kiện realm/đạo/pool/hiệu ứng đánh của các hệ thống này.
- Inventory: equip/unequip/sell/discard, mở túi, nhặt loot, một số đan phương, mua phù/trận/thức ăn, ngoại hình, một phần quest, thu thập, hang đá, mua gói hạt, trồng/tưới/thu hoạch, câu cá (`src/systems/inventory.rs:332–1274`). Khác biệt đã xác nhận: `item.discard` chỉ kiểm tra số lượng/sở hữu (`:483–493`) trong khi client cấm một số vật phẩm/đòi realm và phân loại sách (`02_items_skills_and_quests.js:70–80`).
- `brew` chỉ có 9 recipe hardcode và không kiểm tra recipe unlock/realm/cự ly lò/timer (`inventory.rs:43–81,597–635`). Các recipe nâng cao/ghép Yêu Đan cần đối chiếu riêng; không coi việc có brew là toàn bộ luyện đan.
- Câu cá có luật server 3 giây, 80% thành công rồi 5% Linh Ngư/95% Cá Sống (`inventory.rs:1234–1273`). Đã xác nhận đây là luật hiện tại; chưa xác nhận xác suất/timer kín của máy chủ gốc, nên không kết luận các con số đó đúng hoặc sai bản gốc.
- Tông môn có tạo/danh sách/xem/đóng góp/rời/giải tán một phần (`social_activities.rs:22–232`); gia nhập/quản lý/nhiệm vụ/quyền chưa đủ để hình thành vòng đời tông môn hoàn chỉnh. Check-in dùng ngày Việt Nam, giftcode dùng catalog local có kiểm tra đã nhận (`:304–368`); lịch thưởng và catalog công khai đầy đủ chưa được chứng minh.
- `coChien`, `danhHieu`/`danhHieu.mo` hiện nhận chuỗi tùy ý và đặt runtime (`social_activities.rs:234–261`), không xác nhận quyền sở hữu/catalog/tiêu hao. Đây là thiếu kiểm chứng quyền trong local; quy tắc mở khóa đầy đủ của từng loại phải đối chiếu riêng trước khi port.

Giá bán vật phẩm đã được sửa/đối chiếu ở tác vụ trước: 578 ID có `sellPrice`, 290 giá dương và 288 giá 0 (không bán NPC). Không ghi nhầm 288 giá 0 là vật phẩm thiếu giá và không suy rằng mọi món đều có cửa hàng NPC bán. Handler `item.sell` dùng giá dữ liệu tại `inventory.rs:18–26,433–481`; provenance là `data/item_pricing_source.json`.

## Kiểm tra đã chạy và công việc còn cần làm

Ngày 27/11/2026 chạy lại `cargo test --all-targets --quiet`: **44/44 test qua**, binary test phụ 0 test; 4 cảnh báo dead-code nền liên quan `party_id`, `EnemyInstance.name`, `formations/formation_rev`, `save_market`. Không chỉnh source/test trong đợt kiểm toán này. Kết quả này không kiểm tra thành công đầy đủ 241 intent UI hoặc chứng minh hành vi của máy chủ gốc.

Đã đọc thêm kết quả kiểm tra qua kết nối local trong `../artifacts/parity/local-feature-probes.json`, sinh lúc `2026-11-27T01:46:05.877Z`, `completed=true`. Tác vụ chính dùng tài khoản fixture tạm và catalog sao chép; artifact xác nhận không dùng tài khoản thật hoặc thao tác gameplay từ xa. Chín quan sát của Tu Tiên Pixel:

| Request đã gửi | Phản hồi/quan sát thực tế |
| --- | --- |
| `op=cmd, cmd=revive, mode=home, rid=701` | `ok:false`, `Máy chủ chưa hỗ trợ: revive` |
| `op=cmd, cmd=forge, itemId=truc_kiem, rid=702` | `ok:false`, `Máy chủ chưa hỗ trợ: forge` |
| `op=cmd, cmd=quest.bachKhoaAnswer, i=0, rid=703` | `ok:false`, `Bách Khoa chưa mở trên máy chủ.` |
| `op=cmd, cmd=dotpha.chieu, id=audit_nonexistent_skill, rid=704` | `ok:true`, echo skill ID không tồn tại và toast thành công; so trước/sau thấy `stones`, `bag`, `flags` đều không đổi |
| `op=cmd, cmd=linhsung.xem, rid=705` | chỉ `ok:true/op/rid`, không có `ls` |
| `op=cmd, cmd=daugia.xem, rid=706` | `ok:true/mo:true`, 2 hàng `ds` cứng; không có `phien` |
| `op=cmd, cmd=linhcan.xem, rid=707` | `ok:true,he:kim,tang:1`; không có `lc` |
| `op=cmd, cmd=market.xem, rid=708` | `ok:false`, `Máy chủ chưa hỗ trợ: market.xem` |
| `op=formation, act=cast` | `act:error,ok:false`, thông báo chưa mở; đây là payload probe, còn act UI `begin/dismiss` được kiểm tra từ source |

Các quan sát tại mốc probe ban đầu xác nhận trực tiếp binary local lúc đó chạy tới các nhánh nêu trên. Chúng không đo mọi điều kiện đầu vào, không phải kiểm tra toàn bộ 241 tên lệnh và không xác nhận hành vi máy chủ công khai.

Thứ tự đề xuất để triển khai sau khi người dùng chọn phạm vi: (1) nối đúng các đường core/protocol và chặn thông báo thành công giả; (2) hoàn thành quest theo từng stage có fixture; (3) đưa phù/thức ăn/trận/đột phá về các contract và state thực; (4) triển khai vòng đời tông môn/party/thương mại trước các hoạt động phụ thuộc; (5) mở từng hoạt động bằng kiểm thử request → state → phản hồi → hiển thị. Những luật kín phải đánh dấu chưa biết, không thay bằng số tự đoán.

Không dùng phần trăm hoàn thiện trong báo cáo này: số tên lệnh không cân bằng về độ lớn tính năng, các prefix chưa giải hết suffix, và hành vi máy chủ gốc vẫn có phần không quan sát được.

## Phụ lục: 134 tên viết trực tiếp đã kiểm kê

Các danh sách này chỉ ghi dispatch target. Trạng thái blocked/ack-only/mismatch đã phân loại ở trên; xuất hiện trong danh sách không phải dấu “đã hoàn thành”.

**Cultivation — 40 tên**, nhánh `src/systems/cultivation.rs:152–909`:

```text
bitich.equipTask, bitich.finish, bitich.gacha, bitich.linhNgo, bitich.point,
bitich.start, breakthrough, cuuu.buy, dao.muaDan, doctu.mua, dotpha.chieu,
hon.doiDao, hon.thinhChau, hon.thinhHap, hon.thinhHoLo, hon.thinhHoan,
hon.thinhKet, hon.thinhNiemChau, hon.thinhPhien, hon.thinhThu, hon.traVat,
hon.tuDong, hophoan.mua, huyettu.mua, kimcuong.buy, kimquang.buy,
linhcan.tay, linhcan.xem, mabaoan.buy, mahonphe.buy, meditate, nghiep.cung,
nghiep.uongDan, nhotu.mua, skill.biDong, skill.select, thetu.mua,
thientu.mua, vankiem.buy, xichma.buy
```

**Inventory — 35 tên**, nhánh `src/systems/inventory.rs:331–1275`:

```text
appearance.buy, bag.expand, bag.useItem, brew, cave.chest, cave.start,
farm.harvest, farm.sow, farm.water, fishing.catch, food.buy, food.eat,
formation.buy, gather, hop.mo, item.discard, item.equip, item.sell,
item.tayNiem, item.unequip, loot.pick, quest.bachKhoaAnswer, quest.binhKhi,
quest.turnIn, resource.harvest, seed.buyPack, seed.cancel, seed.collect,
seed.complete, seed.escortComplete, seed.start, talisman.buy, talisman.use,
talk, thanbinh.quay
```

**Social/activities — 59 tên**, nhánh `src/systems/social_activities.rs:20–465`:

```text
chienbang.danh, chienbang.mua, chienbang.soi, chienbang.xem, coChien,
daihoi.doi, daiphu.thachDau, danhHieu, danhHieu.mo, daogia.buy, daugia.nhan,
daugia.tra, daugia.xem, doilenh.doi, email.soat, giftcode, gopy,
hacthi.dauGia, hacthi.tayNai, hoatdong.xem, huthien.nhat, huthien.xem,
keThu, khaosat.gui, lamlang.xem, linhsung.xem, phongdia.xem,
phucloi.diemdanh, player.inspect, pref.thanhChieu, pref.vongCung,
sect.chat, sect.danhSach, sect.dongGop, sect.giaiTan, sect.huyDon,
sect.lap, sect.moi, sect.muaLenh, sect.nangCap, sect.nv.chatCay,
sect.nv.xem, sect.roi, sect.sua, sect.traLoiMoi, sect.xem, sect.xinVao,
sectskill.buy, sukien.xem, tamma.xem, tanNien.phong, tanNien.xem,
thoatKet, truyentong.di, ui.mo, vetnut.muaVe, vinhdanh.xem,
xephang.tusi, xephang.xem
```
