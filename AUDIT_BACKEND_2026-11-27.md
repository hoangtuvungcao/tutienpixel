# Kiểm tra backend và lưu tiến trình — 2026-11-27

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

Phạm vi đợt này: `src/main.rs`, `src/state.rs`, `src/ws.rs`. Không sửa dữ liệu tài khoản/save hiện có, không thay schema hay cấu hình PostgreSQL thật.

## Lỗi đã sửa

1. Tiến trình chỉ đổi trong world tick, như EXP khi ngồi thiền hoặc HP/MP hiện tại, chưa được chép vào snapshot tài khoản trước khi máy chủ dừng. Backend nay chụp trạng thái nhân vật đang online mỗi 15 giây và chụp lần cuối khi tắt, gồm save, ngoại hình, vị trí và dữ liệu runtime. Việc chụp chỉ cập nhật dữ liệu nhân vật; thông tin mật khẩu và token hiện tại được giữ lại.
2. Đã có cơ chế đợi PostgreSQL ghi xong nhưng luồng tắt máy chủ chưa gọi nó. Khi nhận SIGINT/SIGTERM, server nay báo dừng tới cả WebSocket đang đứng im, ngừng world loop, đợi tối đa 10 giây để các phiên lưu và giải phóng session, tạo checkpoint cuối và đợi PostgreSQL xác nhận tối đa 15 giây. Lỗi checkpoint hoặc hết thời gian chờ làm tiến trình thoát với lỗi để người vận hành nhận biết.
3. Các lần lưu thông thường tiếp tục ghi log nếu lỗi; checkpoint định kỳ và cuối cùng nay nhận được lỗi ghi JSON thay vì coi là thành công. Vẫn thử lưu tông môn khi ghi tài khoản lỗi.
4. Hồi sinh về làng từ bản đồ khác từng dựng lại nhân vật từ `AccountRecord` cũ: có thể làm mất tiến trình mới và hồi đầy MP/bỏ cooldown. Luồng này nay mang trạng thái authoritative của nhân vật sang bản đồ làng trước khi hồi sinh.

## Kiểm tra

- `cargo fmt --all --check`: đạt.
- `CARGO_TARGET_DIR=/tmp/tutienpixel-backend-target cargo test --all-targets`: 39/39 test đạt, tăng từ 34 test trước đợt sửa.
- `CARGO_TARGET_DIR=/tmp/tutienpixel-backend-target cargo check --all-targets`: đạt.
- Các test thêm kiểm tra: checkpoint và khởi động lại giữ EXP/túi đồ/vitals/vị trí/cooldown và token đã xoay; lỗi ghi JSON được báo và không bỏ lưu store khác; worker PostgreSQL ngừng phải báo lỗi; WebSocket đang đứng im được dọn và lưu khi shutdown; hồi sinh về làng giữ EXP/túi đồ/MP/cooldown.

## Giới hạn

- Test PostgreSQL ở đợt này kiểm tra giao thức revision/ack bằng kênh fixture; chưa kiểm tra với PostgreSQL thật, mất kết nối thật hoặc tải lớn. Không có PostgreSQL server/test URL được cung cấp cho đợt chạy này.
- Checkpoint định kỳ giảm mất tiến trình tick khi tiến trình bị dừng đột ngột; không bảo đảm mất điện/SIGKILL giữ được mọi thay đổi sau checkpoint gần nhất. Các JSON store riêng biệt cũng chưa phải một giao dịch chung cho toàn bộ thế giới.
- Mốc 39 test trên chỉ sửa checkpoint/shutdown/hồi sinh. Sau đó, đấu giá công khai, quản lý tông môn, chợ và nhiều hoạt động đã có triển khai riêng; xem `AUCTION_LOCAL_RULES_2026-11-27.md`, `PARITY_COMBAT_ACTIVITIES_2026-11-27.md` và `REMEDIATION_REVIEW_2026-11-27.md`. Không dùng danh sách thiếu ở mốc cũ như trạng thái source hiện tại.
- Danh sách cảnh báo trong log cũ không phải hiện trạng. Lượt combat mới ghi ba cảnh báo `EnemyInstance.name`, `AppState::save_market`, `effects::damage_player`; helper XP Phong Địa đã được gọi thực tế. Cảnh báo không chứng minh cả hệ tương ứng chưa hoạt động.
