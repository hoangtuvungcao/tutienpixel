# Phát hành frontend có kiểm tra phiên bản

Vite giữ entry `web/js/app.js` và `web/js/admin.js` để Rust, Electron và Capacitor tiếp tục dùng cùng cây runtime. Chunk nội bộ và asset do Vite sinh có hash nội dung trong tên; import thường và import động trỏ đúng URL của build đó. CSS và art do server quản lý vẫn nằm tại đường dẫn hiện có.

Mỗi build sinh `web/frontend-release.json`: danh sách file Vite vừa sinh, CSS server-owned và web manifest, kèm số byte và SHA-256 của từng file. `releaseSha256` là digest của danh sách này; cùng byte tạo cùng mã bản phát hành. Art/audio/font ngoài output Vite không bị copy hay băm lại bởi helper; kiểm tra closure, catalog size/hash và PNG hiện có vẫn chạy riêng. Inventory dùng để phát hiện artifact bị trộn hoặc sửa sau build, không phải chữ ký xác thực nguồn phát hành.

Build tạo sẵn `.br` (Brotli quality 5) và `.gz` (gzip level 6) cho JS/CSS do Vite sinh và CSS trong `styles/` được khai báo `extraPaths`, với kích thước ít nhất 1 KiB; chỉ giữ bản nén nhỏ hơn file gốc. Sidecar được kiểm tra SHA-256 và đi cùng staging; file gốc luôn còn cho client không hỗ trợ encoding hoặc cần Range. Helper xử lý từng file, không sửa CSS gốc, không nén art/audio hoặc JS cũ ngoài output. Sidecar bị xóa khi file mới nhỏ, nén không còn lợi, hoặc CSS gốc đã bị bỏ. `web/styles/**/*.css.br` và `.css.gz` là output build được Git ignore; CSS gốc vẫn là source/runtime. Máy chủ phục vụ precompressed cần thương lượng `Accept-Encoding`/`Vary`. Hash tên file dùng hex cho output thường và worker.

## Build và xác minh

Từ thư mục repo `tutienpixel`:

```sh
npm --prefix frontend ci
npm --prefix frontend run build
node scripts/frontend-release.mjs --verify web
```

Build vẫn chạy TypeScript, sau đó Vite, kiểm tra closure và inventory bắt buộc. Generated HTML có marker yêu cầu inventory; thiếu inventory hoặc sai byte làm đóng gói thất bại. `copyWebBundle` mang inventory sang staging PC/mobile/web và xác minh lại các file đã copy. Không sửa JS/HTML/CSS trực tiếp sau build; sửa source rồi build lại.

`emptyOutDir: false` bảo toàn cây `web/` có tài nguyên source/runtime. Inventory chỉ ghi các file build hiện tại và CSS/web manifest được chỉ định. File hash cũ có thể được giữ cho phiên chơi trước; sự hiện diện của chúng không biến chúng thành dependency của bản mới. Không dùng lệnh clean toàn bộ `web/` để dọn chunk.

## Đổi bản và rollback

1. Build trong checkout/staging riêng, không build trực tiếp vào `web/` đang phục vụ. Lưu artifact cùng `releaseSha256`, phiên bản backend và kết quả smoke. Không cần nhân đôi kho art nhiều GB khi hạ tầng có thể cung cấp cùng asset bất biến đã kiểm chứng.
2. Chuẩn bị đủ bộ runtime và chạy gate inventory/closure trước khi publish. Publish các URL có hash theo kiểu thêm file; không ghi byte khác vào tên đã có hash.
3. Giữ URL chunk/asset có hash của các bản còn phiên chơi đang mở và còn trong cửa sổ rollback. Chuyển cả cây runtime/container/reverse-proxy bằng thao tác atomic đã được hạ tầng hỗ trợ. Bản mới vẫn cần phục vụ hash cũ; đổi symlink/container đơn thuần chưa đủ nếu bản mới không có các file đó.
4. Đổi cùng bộ HTML, entry cố định, CSS, web manifest và inventory. HTML, `frontend-release.json`, `js/app.js`, `js/admin.js` và CSS tên cố định cần revalidate hoặc `no-store`; chỉ URL bất biến có hash phù hợp với cache `immutable`.
5. Smoke đăng nhập, vào map, tải engine lazy, trang admin và reconnect. Nếu cần rollback, chuyển cả artifact frontend và backend tương thích về bản đã lưu, xác minh inventory và smoke lại. Giữ hash của bản vừa rút đủ lâu cho các tab đã mở nó hoàn tất hoặc reconnect.

`copyWebBundle` là bước tạo staging local, không phải cơ chế hot deploy atomic; nó thay file trong thư mục đích nên không trỏ thẳng vào thư mục live. Các helper không tự đổi reverse proxy, giữ lịch sử release hay rollback máy chủ. Không dùng `rsync --delete` trên kho hash còn phục vụ phiên cũ.

Bundle lịch sử chưa có marker/inventory vẫn đọc/đóng gói được để hỗ trợ rollback; khi quay về bundle đó, staging bỏ inventory của bản mới thay vì để lại metadata sai. Các build mới luôn có marker và inventory bắt buộc. Có thể chạy gate CLI ở trên với `required` mặc định để từ chối bundle lịch sử khi chuẩn bị phát hành mới.

## Test nhỏ, không copy kho art

```sh
cd frontend
node --test tests/frontend-release.test.mjs tests/packaging.test.mjs
```

Fixture Vite xác nhận entry cố định và hash của dependency/lazy/worker; fixture packaging kiểm tra inventory đi cùng output, phát hiện trộn bản trước khi thay staging và đọc lại staging sau copy. Các test này không thay thế smoke browser, tải điện thoại hoặc kiểm thử tải thật.
