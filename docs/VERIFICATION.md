# Xác minh Tu Tiên Pixel — 2026-11-29

Báo cáo ghi lại các lượt kiểm thử đã hoàn tất trong vòng sửa lỗi ngày 29/11/2026. Lượt Rust toàn bộ cuối cùng đạt 700/700 với mã nguồn, Cargo và SQL không đổi trước/sau. Các nhóm frontend, build, SQL thật và browser có kết quả riêng, thuộc những snapshot được ghi rõ bên dưới; không cộng chúng thành một tổng mới và không coi đây là cam kết phần mềm không còn lỗi.

## Chốt gameplay `current3` ngày 29/11/2026

Đây là lượt Rust/build mới hơn bản ghi 700/700 trong 188,54 giây ở phần lịch sử bên dưới. Artifact của vòng gameplay được giữ tại [thư mục evidence chung](../../artifacts/verification/gameplay-logic-2026-11-29/); các lượt frontend, PostgreSQL và audit tĩnh giữ nguyên tên snapshot riêng.

| Phạm vi và snapshot | Kết quả thực tế | Evidence và giới hạn |
| --- | --- | --- |
| Rust toàn bộ `current3` | `cargo test --all-targets`: 700 đạt, 0 thất bại, 191,94 giây. | [Log đầy đủ](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-current3-20261129.log). Hai bài PostgreSQL tự trả về nếu không đặt URL fixture; kết quả SQL thật nằm ở hai lượt riêng dưới đây. |
| Build backend `current3` | Debug build thành công trong 24,60 giây; còn 17 cảnh báo của compiler. | [Log build](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-build3-20261129.log). Không phải release/native build. |
| Frontend gameplay trước `current3` | 219/219 đạt; TypeScript typecheck, Vite production build và stage bundle thành công. | [Log frontend](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-frontend-20261129.log); [manifest trước](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-fe-before-20261129.sha256) và [sau](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-fe-after-20261129.sha256) giống nhau. Lượt 32 test bị ảnh hưởng sau đó vẫn là lượt tập trung riêng, không cộng thành 251 test. |
| PostgreSQL core `current2` | 1/1 integration đạt trên PostgreSQL 16 dùng một lần, 9,74 giây; 699 test được lọc. | [Log SQL thật](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-postgres-current2-20261129.log): escrow/biên nhận chợ và đấu giá, check-in, survey, writer fencing, delta/targeted delete, rollback/thử lại và commit tài khoản đồng thời. |
| PostgreSQL bảng thưởng tuần `current2` | 1/1 integration đạt trên PostgreSQL 16 dùng một lần, 4,32 giây; 699 test được lọc. | [Log SQL thật](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-postgres-weekly-current2-20261129.log): thứ hạng bất biến qua xóa người thắng/restart; lỗi SQL rollback phần thưởng, xóa và tài liệu; thử lại không phát trùng. |
| Browser/assets `current3` | Toàn bộ bước integration đã chọn đạt. | [Log browser](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-browser-current3-20261129.log): HTML + 31 tài nguyên local, đăng nhập/token/nhân vật/WebSocket, giá bán NPC do server quyết định, chợ gửi lại và khôi phục qua restart; Chrome hiển thị giá NPC và tải game xong; không tạo JSON persistence. |
| Basic audit `current3` | Toàn bộ bước audit đã chọn đạt. | [Log basic](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-basic-current3-20261129.log): xác thực feedback, receipt retry/cooldown, quyền admin và xử lý báo cáo; restart giữ nhân vật, biên nhận, trạng thái xử lý và chống trùng. |
| Dữ liệu thế giới `current2` | 39 map riêng biệt, 53 mục kể cả alias, 106 định nghĩa quái; stock spawn tăng 189 → 250, boss 8 → 13. | [Log](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-world-current2-20261129.log) và [JSON](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-world-current2-20261129.json): vị trí thêm tham chiếu quái có thật, đi tới được, tránh portal/mục tiêu truyện và nghề. Đây là audit dữ liệu khai báo, không phải số quái đồng thời hoặc kiểm thử runtime mọi map. |
| Tham chiếu dữ liệu thế giới `current2` | Không phát hiện tham chiếu thiếu trong 328 tham chiếu vật phẩm, 173 tham chiếu quái, 7 tham chiếu map và 41 vị trí NPC được xét. | [JSON tham chiếu](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-world-references-current2-20261129.json). Phạm vi là SQL sạch trong repo, các trường Loot có kiểu và bảng có khóa đã biết; không bao hàm mọi nguồn sinh dữ liệu runtime. |
| Giao tranh vượt ngưỡng giữa trận | 1/1 test tập trung đạt, 0,85 giây; 691 test được lọc ở snapshot khi đó. | [Log midfight](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-midfight-integrated-20261129.log): vượt ngưỡng báo, rollback/thử lại và chỉ đặt lại khi sang một mạng mới. Không gọi đây là lượt toàn bộ 692 test. |
| Fixture chọn binh khí `current3` | Test sau sửa fixture đạt 1/1 trong 0,78 giây; 699 test được lọc. | [Log tập trung](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-weapon-fixture-current3-20261129.log). Vòng toàn bộ 700 test ở trên đã chạy sau sửa fixture này. |

87 đầu vào source và 6 đầu vào Cargo/SQL/frontend được đối chiếu không đổi trước/sau vòng `current3`: [source trước](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-current3-src-before-20261129.sha256), [source sau](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-current3-src-after-20261129.sha256), [đầu vào khác trước](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-current3-deps-before-20261129.sha256) và [sau](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-gameplay-current3-deps-after-20261129.sha256). Browser và basic chạy sau build này trên cùng binary SHA256 `36fb2b130a7d1c4b262135c8a1e760ed7b10b2184446a8c26b66435ac547d175`, không đổi trước/sau từng lượt: [hash browser](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-browser-binaryhash-current3-20261129.log), [hash basic](../../artifacts/verification/gameplay-logic-2026-11-29/game2-pixel-basic-binaryhash-current3-20261129.log). Hai harness dùng tài khoản/dữ liệu tạm và PostgreSQL dùng một lần, không dùng tài khoản đang vận hành.

Hợp đồng tính năng và giới hạn luật local được ghi riêng: [câu cá/Côn Bằng](local-fishing-rules.md), [nguồn đồ nhiệm vụ](local-quest-loot.md), [boss và ngưỡng Phong Song Dực](local-boss-loot.md), [đồ hiếm boss tự nhiên](local-rare-loot.md), [biến thể quái](local-enemy-variants.md), [bài học trang bị Bí Tịch](stage14-equipment.md) và [Tâm Ma nâng cao](local-tam-ma-advanced.md). Các kết quả trên xác nhận những nhánh đã chạy; chưa xác nhận mọi nội dung, môi trường triển khai hoặc sức tải đồng thời.

## Các sửa lỗi đã được kiểm thử tập trung

| Phạm vi | Kết quả đã hoàn tất | Nội dung được kiểm tra |
| --- | --- | --- |
| WebSocket và phiên game | 76 test đạt | Xử lý thông điệp, phiên xác thực và hiển thị người chơi; gồm các nhóm di chuyển và ngoại hình bên dưới. |
| Di chuyển phía server | 13 test đạt, nằm trong nhóm WebSocket | Va chạm địa hình, kích thước chân nhân vật, đường đi quanh góc và ngân sách tốc độ; quyền bay dựa vào trạng thái/trang bị đã lưu, không dựa vào số tùy ý client gửi. |
| Ngoại hình | 5 test đạt, nằm trong nhóm WebSocket | Whitelist trường công khai; kiểm tra lựa chọn theo catalog, giới tính và điều kiện mở khóa; suy cảnh giới, trang bị và hiệu ứng từ dữ liệu server; chuẩn hóa dữ liệu tài khoản cũ. |
| Chợ | 10 test đạt | Giới hạn dữ liệu chợ, biên nhận và luồng giao dịch/lưu dữ liệu liên quan. |
| Đấu giá | 15 test đạt | Trạng thái đấu giá, nghĩa vụ tài khoản và xử lý giao dịch/gửi lại liên quan. |
| Xóa tài khoản | 3 test đạt | Kiểm tra lại token, phiên, nghĩa vụ tông môn/đấu giá và lỗi lưu tại thời điểm commit; bao gồm 24 vòng tranh chấp giữa vào phiên và xóa tài khoản. |
| Frontend | 219/219 test đạt ở snapshot gameplay bổ sung | Hợp đồng giao thức, luồng UI, gửi lại giao dịch, xóa tài khoản và bài học trang bị; đây là snapshot sau các lượt 207/207 và 209/209. Thay đổi client sau snapshot này cần được kiểm tra riêng. |
| Frontend sau thay đổi loot/Tâm Ma cuối | 32/32 test bị ảnh hưởng đạt | Bốn tệp kiểm thử snapshot, Tâm Ma, crowd và cập nhật loot; đây là lượt tập trung sau snapshot 219 test, không phải một lượt frontend đầy đủ 251 test. Web sau đó typecheck, Vite build và stage thành công bằng Node.js 22.23.4; 69 tệp liên kết từ bản build đều tồn tại. |
| TypeScript | Typecheck đạt trong `r4` và các lượt frontend đã hoàn tất | Snapshot gameplay 219 test còn chạy Vite production build và stage bundle web thành công. |
| Cấu hình mobile | 3/3 test đạt sau khi nâng Capacitor lên 7.6.11 | Kiểm tra URL development/production và chặn cấu hình thiếu HTTPS hoặc chứa thông tin đăng nhập. |
| Phụ thuộc npm | Frontend, mobile và desktop đều 0 lỗ hổng được audit báo cáo | Chạy audit toàn bộ từng thư mục, gồm công cụ build. Kết quả chỉ áp dụng cho lockfile và cơ sở advisory tại thời điểm kiểm tra. |

Các số ở bảng thuộc những lượt chạy tập trung, có phạm vi lồng nhau. Không cộng 76, 13 và 5 thành tổng mới; không dùng tổng các hàng làm số test toàn dự án.

## Các thay đổi bảo vệ dữ liệu và giao thức

Cấu hình khóa Tâm Ma được nạp và dùng lại qua trạng thái server, tránh đọc lại toàn bộ theo mỗi kết nối. Trường animation `ps` được giới hạn theo giá trị renderer hỗ trợ; dữ liệu ngoại hình công khai chỉ giữ các trường đã kiểm tra. Client không thể dùng payload ngoại hình để tự gán tiến trình hoặc quyền trang bị.

Server kiểm tra cả vị trí đích, va chạm trên đường đi và chi phí di chuyển. Đường đi hợp lệ quanh góc được xét phù hợp với client gửi tọa độ đã làm tròn; quyền bay, tốc độ và các trường hợp hoạt động đặc biệt được đối chiếu dữ liệu server.

Xóa tài khoản kiểm tra lại điều kiện trong cùng thứ tự khóa với việc vào phiên và ghi tài khoản. Phản hồi/gửi lại giao dịch phải theo trạng thái đã lưu; dữ liệu chợ và lịch sử liên quan được giới hạn để tránh tăng không kiểm soát. Các lỗi lưu không được chuyển thành thành công giả.

Client xóa tài khoản tạm dừng tự nối lại, đóng WebSocket thật và giữ token trong lúc chờ server hoàn tất tháo phiên/lưu dữ liệu. Chỉ mã `account_online` được thử lại, với thời hạn 5 giây; lỗi xác nhận hoặc nghĩa vụ tông môn/đấu giá không tự thử lại. Lỗi thì nối lại game; thành công chỉ dọn phiên/local save khi account và token vẫn khớp, tránh đăng xuất tài khoản vừa chuyển. Chợ gửi `requestId` cùng `requestSeq` lấy từ phản hồi đọc của server; lịch sử chống gửi lại được giới hạn nhưng sequence cũ không được thực thi lại sau khi cache hết hạn.

Mô tả luật sự kiện và Tâm Ma đang dùng nằm tại [local-events.md](local-events.md); [hợp đồng Tâm Ma nâng cao](local-tam-ma-advanced.md) ghi riêng các cơ chế đã nối và quyết định luật local. Các kiểm tra trên không chứng minh mọi nhánh gameplay hoặc mọi môi trường triển khai đều đã được chạy.

## Xác minh bộ công cụ native sau cập nhật bảo mật

Các lượt này dùng Node.js 22.23.4; yêu cầu build/đóng gói chung của repo là Node.js từ 22.12. Mobile đã đồng bộ Capacitor CLI/core/Android/iOS 7.6.11, thay cho nhánh 6 có advisory ở tar và các phụ thuộc liên quan. Desktop đã nâng Electron 32.3.3 lên 45.5.0 và electron-builder lên 26.18.0 để khắc phục advisory của runtime và công cụ tạo AppImage. Override minimatch chỉ áp dụng cho dải bị ảnh hưởng `>=7 <11.0.1`; mã vỏ `main.cjs` không thay đổi.

| Đích | Kết quả đã hoàn tất | Phạm vi và giới hạn |
| --- | --- | --- |
| Android | `prepare-www`, `cap sync android` và `assembleDebug` thành công; 85 tác vụ Gradle đã chạy trong 47 giây; APK debug 121.749.475 byte. | JDK 21, SDK 35, Gradle 8.11.1; API tối thiểu 23. Kiểm tra tương thích toolchain và gói fallback web, chưa phải APK release đã ký hoặc kiểm thử gameplay trên thiết bị thật. |
| Linux Electron | Runtime xác nhận 45.5.0; build Linux AppImage thành công, 125.933.341 byte; kiểm tra archive chứa đúng `main.cjs`, `icon.png`, `package.json`. | Mở được ứng dụng unpacked, nhưng chưa kiểm chứng gameplay vì máy chủ mặc định không chạy tại thời điểm smoke test. Artifact là sản phẩm kiểm chứng local, chưa ký/phân phối. |
| Windows | Chưa chạy build cuối trong vòng này. | Không suy kết quả Windows từ build Linux. |
| iOS | Workflow đã cài Node.js 22 rõ ràng; chưa biên dịch trong môi trường Linux này. | Cần macOS/Xcode, simulator/thiết bị và chứng chỉ/provisioning để phát hành. |

`npm audit --audit-level=low` trả 0 cho cả `frontend/`, `mobile/`, `desktop/` sau cập nhật. CI cài đủ các bộ phụ thuộc và chạy ba audit này để advisory làm thất bại kiểm tra. Workflow iOS cài theo lockfile bằng `npm ci`. Các kết quả native xác nhận lần nâng công cụ này; chưa xác nhận mọi thay đổi gameplay chốt sau đó đều có trong artifact.

## Chuỗi xác minh đã hoàn tất và tải đồng thời

| Lượt/phạm vi | Kết quả đã đối chiếu | Cách hiểu kết quả |
| --- | --- | --- |
| Snapshot `r4`: Rust Pixel | 545/545 test đạt. | Đây là toàn bộ registry tại thời điểm lượt này biên dịch; không suy ra các module thêm sau đó đã được chạy toàn bộ. |
| Snapshot `r4`: frontend/mobile/tooling | Frontend 207/207; mobile config 3/3; scripts 88/88; scripts ở workspace gốc 5/5; typecheck đạt. | Là các bộ riêng, có phần kiểm tra chung; không cộng thành một tổng Rust hoặc frontend mới. |
| Frontend sau `r4` | 209/209 test đạt; typecheck, Vite build và stage bundle web đạt. | Kết quả nằm trong log frontend riêng, không phải số của snapshot `r4`. Hai đường dẫn ảnh được Vite để phân giải lúc runtime; lượt browser/assets riêng đã tải game thành công. |
| Frontend gameplay bổ sung | 219/219 test đạt; typecheck, Vite build và stage bundle web đạt. | Manifest frontend trước/sau giống nhau; log `/tmp/game2-pixel-gameplay-frontend-20261129.log`. Không bao hàm thay đổi client phát sinh sau lượt này. |
| SQL chung hai game | 7/7 bước xác minh đạt. | Khởi tạo độc lập, cách ly schema, chạy seed lại, nâng cấp schema cũ, giữ tài khoản/cấu hình và không làm sống lại tài khoản đã xóa. |
| PostgreSQL Pixel | 1/1 lượt integration đạt, registry biên dịch khi đó 553 test. | Kiểm tra chợ/đấu giá, escrow, gửi lại, check-in, survey, giữ nguyên hàng không đổi và rollback/targeted delete. Không gọi đây là toàn bộ 553 test đạt. |
| PostgreSQL: bảng thưởng tuần và xóa tài khoản | 1/1 bài integration mới đạt trên PostgreSQL 16 dùng một lần ở lượt `current2`, 4,32 giây; registry biên dịch 700 test, 699 test được lọc. | Thực thi assertion SQL thật: lỗi ghi phần thưởng rollback rồi thử lại; hạng nhất bị xóa, nạp lại tài khoản và tài liệu từ SQL thì hạng nhì vẫn giữ hạng nhì; lỗi constraint tài liệu ngăn xóa nguyên tử; restart và gửi lại không phát thưởng trùng. Lượt này có đặt URL fixture, không phải nhánh tự bỏ qua khi thiếu PostgreSQL. [Log đã lưu](capacity-evidence/2026-11-29/game2-pixel-postgres-weekly-current2-20261129.log). |
| Build backend/web | Đạt trong `r4`; web được build lại thành công ở lượt frontend cuối. | Không thay cho kiểm thử native release hoặc thiết bị. |
| Production authority | Cả Pixel và H5 đạt ở lượt chạy tiếp. | Quyền ghi PostgreSQL độc quyền, readiness/admission sau khi thu hồi quyền, dừng tiến trình cũ và khởi động lại từ dữ liệu đã giữ. |
| Browser/game/assets | Cả hai game đạt. | Pixel chạy WebSocket thật, bán NPC theo giá server, post/replay/withdraw chợ qua restart, UI giá NPC; Chrome giải mã 1.618 ảnh runtime và tải game xong; không tạo JSON persistence. |
| Admin Pixel | Lượt chạy lại bằng fixture mới đạt toàn bộ API và Chrome. | Cấp tiền, cấu hình, giftcode, khóa/mở tài khoản, audit, restart, nhập liệu thật và layout desktop/mobile. Lượt trước dừng ở timeout giành quyền ghi PostgreSQL khi khởi tạo; kết quả retry được ghi riêng. |
| Basic audit Pixel | Đạt. | Feedback thật: validate, cooldown, receipt retry, phân quyền admin, xử lý báo cáo và giữ trạng thái/chống trùng qua restart. |
| Module Rust bổ sung | 20/20 test tập trung đạt, registry khi biên dịch 571 test. | Gồm 8 fishing, 7 quest và 5 Tâm Ma hoàn tất trận; đây không phải toàn bộ 571 test đạt. Một số source fishing/encounters/combat còn thay đổi trong lúc chạy, nên lượt này không chứng minh snapshot sau các thay đổi ấy. |
| Lượt Rust đầy đủ tiếp theo | 595/595 test đạt trong 139,06 giây ở snapshot đã biên dịch. | Manifest trước/sau ghi nhận 7 đường dẫn source thay đổi hoặc thêm trong lúc chạy. Không gọi đây là lượt đầy đủ sạch cho source hiện tại; Cargo/dependency/database không đổi và lượt này không thay thế integration PostgreSQL riêng. |
| Lượt Rust 700 test đầu tiên, trước `current3` | 699/700 test đạt, 1 test thất bại trong 176,78 giây; toàn bộ đầu vào không đổi trước/sau. | Test chọn binh khí đặt nhân vật cạnh Thầy Ông Nội thay vì Đại Phu nên bị cổng vị trí từ chối đúng. Đã sửa fixture sang phòng Dược Viên và tọa độ Đại Phu lấy từ catalog, giữ nguyên kiểm tra production; test đó sau sửa đạt 1/1. [Log lượt thất bại](capacity-evidence/2026-11-29/game2-pixel-final-current-alltargets-20261129.log). |
| Lượt Rust 700/700 sau sửa fixture, trước `current3` | `cargo test --all-targets` đạt 700/700, 0 thất bại trong 188,54 giây; từ 01:39:32 đến 01:42:41 ngày 29/11/2026, Asia/Ho_Chi_Minh. | Chờ toàn bộ source ổn định ít nhất 120 giây trước chạy; manifest của mọi tệp `src`, Cargo, SQL và script PostgreSQL giống nhau trước/sau. Hai bài integration PostgreSQL trong lượt này tự trả về khi không có URL fixture, nên không tính chúng là SQL thật; kết quả PostgreSQL thật nằm ở các lượt riêng. [Log lượt đạt](capacity-evidence/2026-11-29/game2-pixel-final-current-retry-alltargets-20261129.log). |
| Bảng thưởng tuần Vân Cân bất biến | 6/6 test tập trung đạt trong 1,60 giây; registry biên dịch 657 test, 651 test được lọc. | Khóa thứ hạng đã chốt trước lần nhận đầu, xóa tài khoản trước/sau lần nhận đầu, restart, lỗi lưu bảng/tài khoản rồi thử lại, giữ tối đa 52 tuần và không tái dựng tuần đã hết hạn. Biên nhận phát thưởng vẫn nằm cùng giao dịch tài khoản và vật phẩm; không coi đây là toàn bộ 657 test đạt. |
| Côn Bằng: lưu thưởng, khôi phục và giới hạn lịch sử | 25/25 test tập trung đạt trong 17,03 giây; 660 test khác được lọc. | Giữ các khoản chưa nhận dù quá 7 ngày hoặc đầy túi; khởi tạo lại khu ghi chuẩn sau restart dù không có người vào hồ; giới hạn lượt mới khi tồn 32 khoản chưa nhận. Trường hợp ghi ledger thành công nhưng lưu tài khoản lỗi không làm mất công/thưởng; phần thưởng cũ vẫn nhận được khi marker lượt mới đã được trả. Kiểm tra lỗi lưu, nhận đúng một lần, né đòn và biên nhận sát thương. |

Chuỗi `make verify` ở snapshot `r4` dừng khi fixture production chưa đặt `WS_MAX_CONNECTIONS` theo yêu cầu fail-fast mới. Sau khi bổ sung giới hạn 8 cho fixture dùng một lần, production authority riêng đạt cho cả hai game. Lượt browser/game/assets và H5 admin đạt; admin Pixel từng dừng do `statement timeout` khi giành quyền ghi PostgreSQL, rồi đạt toàn bộ ở lượt chạy lại bằng fixture mới. Không diễn giải chuỗi chạy tiếp thành một log `make verify` duy nhất có exit code 0.

Log local đã đối chiếu: `/tmp/game2-final-verify-20261129-r4.log`, `/tmp/game2-pixel-frontend-final-20261129.log`, `/tmp/game2-final-smoke-20261129.log`, `/tmp/game2-final-pixel-admin-20261129.log`, `/tmp/game2-final-sepay-basic-20261129.log`, `/tmp/game2-pixel-current-focused-20261129.log`, `/tmp/game2-pixel-current-full-20261129.log`, `/tmp/game2-pixel-weekly-freeze-fix-20261129.log` và `/tmp/game2-pixel-focused-con-final.log`. Manifest source của lượt 595 test nằm tại `/tmp/game2-pixel-current-src-before-20261129.sha256` và `/tmp/game2-pixel-current-src-after-20261129.sha256`. Các số thuộc snapshot khác nhau hoặc các bộ lọc lồng nhau không được cộng thành tổng mới.

**Bản ghi lượt Rust đã chốt trước `current3`:** lượt toàn bộ 700/700 sau sửa fixture thay cho kế hoạch chỉ chạy các module thay đổi. Manifest trước/sau có cùng SHA256 `95a8655517d0ceb38c4adbde8d16af1efe3899f3ed118c287625b7e1f9577224`. Log lượt thất bại, lượt đạt, hai cặp manifest và bài PostgreSQL tuần thật đã được lưu trong thư mục evidence của cả hai repo; [chỉ mục checksum](capacity-evidence/2026-11-29/SHA256SUMS.pixel-current-tests) kiểm tra toàn bộ bảy artifact. Kết quả frontend 219/219 trước đó và 32/32 tệp bị ảnh hưởng sau đó vẫn là hai lượt riêng.

Snapshot H5 lịch sử sau sửa cadence dùng giao dịch combat 80 ms cho đòn linh thú, deadline Lôi Kiếp và chuyển trạng thái ngự kiếm. Sau mười test tập trung khác nhau, lượt H5 đầy đủ `current2` đạt 834/834 trong 61,87 giây với manifest source và Cargo/SQL không đổi trước/sau tại lượt đó. Binary `310bcf877a85c94097f9650ff8f9422a7a74b494d4f7447f931821f05f7fb7b8` được thay bởi release build ngày 29/11/2026, 01:02:33–01:05:06 (Asia/Ho_Chi_Minh), với 134 đầu vào Rust/Cargo/SQL không đổi trước/sau build và SHA256 `f84c626cbfece8b9eac0c9de7e20538e492fd164ac58decc698cd305befed8eb`. Sidecar fixture chỉ bao phủ cặp source lịch sử này. Các thay đổi production H5 bắt đầu khoảng 01:41 ngày 29/11 nằm ngoài bằng chứng 834 test/release/sidecar đó; H5 đang chờ gate toàn bộ và build release mới. Kết quả Pixel 700/700 ở trên vẫn hiện hành cho source Pixel đã chốt. Chưa có kết quả tải đồng thời cuối.

**Đang kiểm chứng:** [bài tải đồng thời Pixel và H5 đúng ngân sách](capacity-dual-2026-11-29.md). Mục tiêu là chạy hai game với PostgreSQL riêng, tổng cộng 2 CPU/1.536 MiB RAM, chừa 512 MiB của máy 2 GiB cho host/TLS. Chưa có kết quả tải cuối trong báo cáo này và chưa công bố CCU an toàn. `WS_MAX_CONNECTIONS` là giới hạn admission, không tự chứng minh sức tải.

[Báo cáo sức tải ngày 28/11](capacity-2026-11-28.md) chỉ áp dụng cho executable, workload và giới hạn tài nguyên được ghi tại đó; không thay thế kết quả hai game trên ngân sách mới.

Các lệnh kiểm tra từ thư mục repo Pixel:

```sh
make test
make test-postgres
make build-web build-backend
npm --prefix frontend audit --audit-level=low
npm --prefix mobile audit --audit-level=low
npm --prefix desktop audit --audit-level=low
```

Chưa có xác nhận native release hoặc kiểm thử gameplay trên thiết bị cuối trong báo cáo này. Build Android debug và Linux AppImage không thay thế ký, kiểm thử thiết bị hay build Windows/iOS. HTTPS, sao lưu/khôi phục và phép đo trên VPS đích vẫn cần được xác minh theo môi trường triển khai. Không suy ra kết luận “100% không còn lỗi” từ các lượt kiểm thử tập trung.
