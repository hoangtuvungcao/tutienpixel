# Đối chiếu và sửa giá vật phẩm — 2026-11-27

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

## Kết quả

Đã đối chiếu dữ liệu công khai tại `https://tutien2d.online/`, hiện chuyển sang `https://tutien2d.com/`. Bundle được trang tham chiếu là `src/game.d72f502f81ee.js`; SHA-256: `0f4185895dda26b13bed97fedb4715061fde09988c0207bc05601676c06b21df`. URL, thời điểm và hash bảng giá được lưu trong `data/item_pricing_source.json`.

- Đủ **578 vật phẩm** được kiểm tra ID, type/grade/slot dùng tính giá và kết quả luật bán NPC công khai. **290 món có giá bán dương, 288 món không bán NPC**. Bao gồm 6 món được khởi tạo sau catalog chính, và các thẻ danh hiệu.
- **30 dòng SHOP** khớp nguồn: Talismans 9, Formations 4, Food 3, PhapBao 14. PhapBao vẫn `DROP_ONLY=true`: những cost này không làm đồ đó thành hàng mua NPC.
- Không tạo giá mua giả cho vật phẩm không có quầy bán. Giá bán lại NPC, giá mua tại quầy, phí chế tạo và giá người chơi tự rao là các cơ chế riêng.

## Lỗi đã sửa

Frontend gốc đã có `Inventory.salePrice` và các ngoại lệ, nhưng backend `item.sell` cộng cố định **25 Linh Thạch/món**, kể cả item vốn không bán được. Nay `ITEMS[id].sellPrice` materialize đúng kết quả luật gốc; server chỉ nhận giá dương từ catalog, không tin giá client gửi, từ chối item lạ/thiếu giá/sai kiểu và kiểm tra tràn số trước khi đổi túi hoặc tiền. Phản hồi có giá đơn vị, số lượng và tổng thật. Bản khóa trong stack được trừ trước, giữ hành vi gốc và không để bound vượt số còn lại.

Hành trang và Sổ Vật Phẩm dùng chung nhãn giá từ resolver hiện có. Trang bị đang mặc vẫn có thông tin giá nhưng không có nút bán trực tiếp; món giá 0 hiện “Không thể bán cho NPC”. Không thay bố cục, biểu tượng hay luật trang bị.

Ví dụ giá đã kiểm chứng: Linh Ngư 4, Thanh Tâm Phù 2, Thiết Kiếm 6, Lục Tinh Thạch 30 Linh Thạch/món. Cá Sông, sách và nhiều vật phẩm nhiệm vụ không bán NPC. Không suy rằng mọi y phục đều cấm bán: chỉ những ID thuộc ngoại lệ gốc có giá 0; giữ đúng các y phục khác giá 24 nếu luật gốc cho phép.

## Tái kiểm tra và cập nhật

```sh
node scripts/sync-item-pricing.mjs
node scripts/sync-item-pricing.mjs --write
npm --prefix frontend run test:pricing
```

Script lấy bundle từ HTML công khai, chỉ chạy các initializer catalog/danh hiệu/Huyết Xích trong VM tách biệt không có API mạng/file, so sánh với luật local độc lập, kiểm tra OUTFITS và các khai báo SHOP. Nếu catalog hay luật không khớp sẽ dừng trước khi ghi. `--write` chỉ thay trường giá trong catalog và metadata nguồn, kiểm tra catalog không đổi trong thời gian tải, ghi file tạm rồi rename; hai file có hash đối chiếu nhưng không phải một giao dịch filesystem chung. Không đăng nhập hay gửi giao dịch lên website tham chiếu, không sao chép tài khoản/save.

Đối chiếu này xác nhận các luật/khai báo giá NPC trong bundle công khai ở thời điểm ghi metadata. Nó không xác nhận giá thị trường giữa người chơi, cấu hình bí mật trên server tham chiếu, các phí/tiền tệ gameplay khác hoặc mọi cơ chế kinh tế của game. Không khẳng định hai game hoàn toàn giống nhau ở mọi chức năng.

## Kiểm chứng bản sửa

- Pixel Rust **44/44**, gồm 5 test mới về giá đúng, giả giá client, item cấm/thiếu giá, bound và giao dịch lỗi không đổi trạng thái.
- Frontend giá **12/12**, gồm render DOM thật cho túi/trang bị/Sổ và parity/hash đủ 578 giá. Security 27/27, bootstrap 12/12, packaging 5/5; TypeScript đạt.
- Toàn workspace `make test`: **144/144**. H5 không thay code ở lượt sửa giá này; kết quả test không có nghĩa H5 hoàn thiện 100%.
- Build web/server và staging web/PC/mobile thành công; đồng bộ Capacitor Android. Không tạo APK/AppImage mới.
- Smoke bằng source lẫn bản `dist`: HTTP/auth/WebSocket và restart đạt. Bán 2 Linh Ngư nhận đúng **8**, giá giả bị bỏ qua; Cá Sông bị từ chối, tiền/túi vẫn đúng sau restart. Chỉ dùng tài khoản và dữ liệu tạm.
- Chrome hai game vào bản đồ không exception/lỗi tài nguyên. Giá Linh Ngư hiển thị thật, ảnh đã kiểm tra: `../artifacts/smoke/tutienpixel-item-price.png`.
- 1.866 file web đồng nhất giữa source và mỗi bản staging `dist/web`, `dist/mobile/www`, `mobile/www`, tài nguyên Android; binary và catalog trong `dist` khớp source build.

Khi chạy bản đóng gói phải chuyển **binary cùng `data/game_data.json` mới**. Binary mới dùng catalog cũ thiếu `sellPrice` sẽ từ chối bán để tránh tự chế giá. Chưa triển khai hay khởi động lại server vận hành thật trong lượt này.
