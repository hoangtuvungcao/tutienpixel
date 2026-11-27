# Pixel — rà soát hạn chế và tài liệu ngày 27/11/2026

Đã đọc đủ 15 Markdown gốc Pixel trước đợt này, đối chiếu nguồn và sửa phần có căn cứ. Test trong báo cáo cũ là từng milestone; không cộng thành tỷ lệ hoàn thiện. Kết quả tích hợp hai game do `../VERIFICATION_2026-11-27.md` ghi riêng.

## Thay đổi chạy thực tế

- **Phong Địa:** hệ số public nối XP hạ quái/ngồi tu trong room; dùng map/khu server, kết hợp config trước làm tròn, giữ carry. Khu 0/ngoài 1–40 không nhân. Rate ngồi tu giới hạn trước hệ số khu. Không nhân thưởng cố định hoặc tự đặt tiền rơi.
- **Sỹ Sách Điện:** `huthien.xem` có lịch/tư cách/lý do chưa mở, UI thể hiện đúng. Lệnh gameplay từ chối không đổi tài nguyên. Đây là tra cứu có dữ liệu, không phải phiên hoạt động hoàn chỉnh.
- **Tài liệu:** bỏ tuyên bố phục hồi thông số kín 100%, toàn DOM là React và hỗ trợ trọn mọi lệnh v28; baseline cũ có nhãn/lối tới hiện trạng.

Phạm vi XP local là hai nguồn tự nhiên hiện có trong world loop. Public xác nhận hệ số nhưng không cung cấp mã server gốc; không mở rộng kết luận sang mọi phần thưởng.

## Kiểm chứng có kết quả

| Phạm vi | Đạt | Log trong `../artifacts/implementation/` |
| --- | --- | --- |
| `cargo test --bin tutienpixel-server territory_ -- --nocapture` (mốc đầu) | 10/10 | `pixel-territory-xp-2026-11-27.log` |
| `cargo test --bin tutienpixel-server systems::combat -- --nocapture` (sau sửa trần rate) | 47/47 | `pixel-combat-xp-final-2026-11-27.log` |
| `cargo test --bin tutienpixel-server systems::social_competitions::phong_dia -- --nocapture` | 16/16 | `pixel-phong-dia-final-2026-11-27.log` |
| `cargo test --bin tutienpixel-server hu_thien -- --nocapture` | 4/4 | `pixel-hu-thien-status-2026-11-27.log` |
| `npm --prefix frontend run test:activities` | 2/2 | `pixel-hu-thien-ui-2026-11-27.log` |

`cargo fmt --all --check` đạt; log `pixel-remediation-fmt-2026-11-27.log`. Đã đọc lại đủ 16 Markdown sau cập nhật (15 tệp cũ và chỉ mục mới), kiểm tra liên kết nội bộ và các tuyên bố README đã sửa.

XP test qua kill/world tick thật trong fixture: biên hạng, room khác cache, packet XP, tiền không nhân, config/carry. Hư Thiên test chạy handler/UI thật. Dùng dữ liệu tạm, không sửa save thật. Build web/release và tích hợp cuối do tác vụ chính thực hiện sau source freeze.

## Đối chiếu từng Markdown

| Tệp đã đọc | Hành động/kết quả |
| --- | --- |
| `README.md` | Sửa ba cam kết quá mức; phân biệt React/engine, public/thông số kín; thêm chỉ mục. |
| `AUDIT_2026-11-27.md` | Giữ milestone frontend, đổi nhãn kết quả cuối trong ngày; giới hạn native/domain/device còn có căn cứ. |
| `AUDIT_BACKEND_2026-11-27.md` | Giữ milestone 39; sửa danh sách thiếu đấu giá/tông môn và cảnh báo đã cũ. |
| `PARITY_BACKEND_2026-11-27.md` | Đánh dấu toàn bộ bảng/probe là baseline lịch sử, không coi lỗi đã sửa là checklist hiện tại. |
| `PARITY_COMBAT_ACTIVITIES_2026-11-27.md` | Ghi XP đã chạy, phạm vi/test; sửa blocker Huyết Xích theo primary public. |
| `HU_THIEN_AUDIT_2026-11-27.md` | Cập nhật status/UI thật; tách luật tìm lại, việc phải viết và dữ liệu thiếu. |
| `LEARNED_BOOK_PASSIVE_PARITY_2026-11-27.md` | Runtime được combat suite xác nhận; thêm primary source, giữ thiếu đơn vị/caller/telegraph/tỷ lệ. |
| `INVENTORY_BOXES_PARITY_2026-11-27.md` | Helper/handler hiện có; cap/binding/learned gates còn đúng; MO không phải override từ save. |
| `BINDING_PARITY_2026-11-27.md` | Receipt/bound-first và từ chối PG còn đúng; không nâng equip checkpoint thành transaction. |
| `FORMATION_DURABILITY_2026-11-27.md` | Journal/cursor còn đúng; khôi phục field sau crash, compaction và tải I/O còn lại. |
| `ITEM_PRICING_2026-11-27.md` | Giữ provenance/con số của lần đối chiếu; test 144 là lịch sử. |
| `LAM_LANG_SHOP_PARITY_2026-11-27.md` | Shop 20 dòng là nhánh đã viết; bí cảnh vẫn thiếu runtime. |
| `TOURNAMENT_PARITY_2026-11-27.md` | Giữ lịch/arena/rewards; local tie rule và thiếu thuật toán bảng nhỏ vẫn công khai. |
| `AUCTION_LOCAL_RULES_2026-11-27.md` | Giữ writer mới và ranh giới journal/market/local choices; không đảo offers/rotation. |
| `AUCTION_VERIFICATION_2026-11-27.md` | Giữ 328/328/build như milestone auction trước đợt XP/Hư Thiên. |

Các báo cáo theo hệ đều có liên kết về đợt rà soát này; giữ đúng chi tiết kiểm tra/bằng chứng cũ thay vì thay mọi số test bằng tổng mới.

## Hạn chế đã nghiên cứu tiếp

- **Có luật để viết:** lifecycle Huyết Xích; sổ phiên/roster, hồi sinh và nhiều bước Sỹ Sách. Đây là nợ triển khai local, không yêu cầu người dùng tìm lại luật đã public.
- **Thiếu contract chính xác:** trọng số hạng/tiền giao Vận Tiêu; giá mua lượt Chiến Bảng; scaling/spawn/loot và bốc thăm Sỹ Sách; hệ số tiền Phong Địa; đơn vị/selection/scaling của hai passive hỗ trợ; thuật toán bảng nhỏ/tie gốc Đại Hội. Từng đường phải từ chối trước phí hoặc ghi rõ local policy, không nhận parity.
- **Cần nối runtime:** Phong Hành Bộ hồi khi né cần đòn cận chiến có telegraph thật; không dùng đạn hết hạn/target mất. Hỏa Mạch giữ `chance:0`, không lấy tỷ lệ fixture.
- **Cần môi trường vận hành:** PostgreSQL thật và transaction SQL chung cho các kinh tế đang từ chối PG; tải/I/O; domain/TLS, thiết bị và chứng chỉ ký release. Fixture không thay kiểm tra này.

Đã primary GET, không đăng nhập/gửi lệnh tới server gốc: `https://tutienpixel.online/trang-chu`, `/phong-dia`, `/sy-sach-dien`, `/huyet-xich-cam-dia`, `/van-tieu`, `/vu-khi-bi-tich-moi`. Vận Tiêu công bố phí/lượt nhưng không nêu tiền giao/xác suất hạng. Huyết Xích làm rõ phí/số người/thu hoạch; không giữ blocker cũ. Một số bài có câu lịch cũ lệch header/module; quyết định được ghi ở báo cáo theo hệ.

## Nguồn bàn giao

Không build đè/restart hoặc sửa live save. Binary phục vụ đối chiếu SHA-256 `4acc8d8ccb1eef0a12a1ab5c01ef669c9a87c2904022661dc70656818d07b36d`; source sửa cần qua build tích hợp trước khi gọi là bản đang chạy.

| Tệp | SHA-256 |
| --- | --- |
| `src/systems/combat.rs` | `c93519bad2ccc8392b19aff2a9aa739266fc5141e3b0f715346a455e29782685` |
| `src/systems/social_phong_dia.rs` | `1f94951567b54c4f48d66065851cb1d21a740f2eb4af76557705d469362ad774` |
| `src/systems/social_hu_thien.rs` | `89588edbb2865118066966dd26ec669ac985d72a1382e25e4a5b3bf79d8b2552` |
| `src/systems/social_activities.rs` | `aa4841f9b05d285f5c0f21ec1f33e574e6cd2937ed772f5013b266c09fdb3045` |
| `frontend/src/engine/09_hud_and_modal_controllers.js` | `0c1a974540af823ff86d287b4f7cda3b3edb4546064d3ae736a5dc16c243d25f` |
| `frontend/tests/hu-thien-status.test.cjs` | `4272b3871465a9517d68697a1212caa29f75c0494015ade0cb991fae2bcfe1d9` |
