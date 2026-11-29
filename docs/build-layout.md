# Ranh giới source, runtime và output

Áp dụng từ 29/11/2026. Đường dẫn runtime được giữ tương thích với Rust, Docker, Electron và Capacitor.

| Đường dẫn | Vai trò | Quy tắc |
| --- | --- | --- |
| `src/`, `database.sql`, `data/vetnut_public.json` | Source server và dữ liệu công khai nhúng lúc build | Giữ trong source; không dọn như cache. |
| `frontend/src/`, `frontend/tests/`, `frontend/tooling/` | Source client, test và helper Vite | `tooling/backend-target.mjs` thay cho `build/backendTarget.mjs`; tên `build/` không còn chứa source. |
| `frontend/index.html`, `frontend/admin.html` | Entry point source của Vite | Sửa tại đây rồi build để cập nhật runtime. |
| `web/` | Cây runtime hoàn chỉnh do server phân phối | Giữ nguyên khi dọn cache; chứa cả output và tài nguyên được quản lý trong Git. |
| `web/js/`, `web/assets/admin.css`, `web/index.html`, `web/admin.html` | Output frontend hiện tại, vẫn được commit để runtime/Docker độc lập hoạt động | Sinh lại bằng `npm --prefix frontend run build`; không sửa trực tiếp hoặc xóa trước khi có bản thay thế đã kiểm chứng. |
| `web/styles/`, các asset khác trong `web/assets/`, `web/landing-assets/`, `web/manifest.webmanifest` | Source/runtime static | Vite giữ `emptyOutDir: false` để bảo toàn; không dọn toàn bộ `web/` bằng lệnh clean. |
| `target/` hoặc `CARGO_TARGET_DIR` | Output và cache Cargo | Có thể tái tạo; chỉ dọn khi không có build/test đang dùng, kể cả từ repo khác. |
| `dist/`, `desktop/release/`, `mobile/www/`, Gradle build | Gói staging, bản phát hành local và output native | Có thể tái tạo nhưng có thể chứa gói cần bàn giao; lưu bản phát hành cần giữ trước khi dọn. |
| `node_modules/`, `frontend/.cache/` | Dependency/cache local | Khôi phục dependency bằng `npm ci` theo từng package; không đổi lockfile trong bước dọn. |

Không đổi tên hàng loạt engine đánh số, chunk hoặc asset: import order, catalog, CSS và các wrapper đang dùng những tên đó. File Rust dùng `snake_case`, helper/script Node mới dùng `kebab-case`, React component dùng `PascalCase`.

## Build tái lập theo lockfile

Từ repo:

```sh
npm --prefix frontend ci
make build-web
make release-backend
```

`release-backend` gọi `cargo build --locked --release --bin tutienpixel-server`; output là `${CARGO_TARGET_DIR:-./target}/release/tutienpixel-server`. `make build-backend` là build debug, cũng dùng `--locked` và binary server cụ thể. `make build-bundles` vẫn tạo đủ web/backend/PC/mobile staging, còn `make build-all` thêm native build theo cấu hình đã ghi trong README.

`CARGO_TARGET_DIR` có thể được dùng chung; không giả định `target/` cục bộ là cache duy nhất. Các target build không chạy `cargo update`, không sửa `Cargo.lock` và không biên dịch công cụ capture mạng.

## Công cụ capture tài nguyên lịch sử

Binary cũ `sync-assets` đã đổi thành `capture-assets`, source `src/bin/capture_assets.rs`. Công cụ này tải tài nguyên lịch sử từ `tutienpixel.online` và đọc catalog qua PostgreSQL; không thuộc quy trình build hay phục hồi production. Feature `asset-capture` bắt buộc để tránh đưa công cụ mạng vào build mặc định:

```sh
cargo run --locked --features asset-capture --bin capture-assets -- --help
# Chỉ chạy khi chủ động cần capture và đã chuẩn bị DATABASE_URL:
# cargo run --locked --features asset-capture --bin capture-assets
```

Mặc định đọc `web/` dưới thư mục làm việc hiện tại; có thể đặt `GAME_BASE_DIR` để chọn thư mục chứa `web/`. Không còn đường dẫn máy cá nhân được hardcode. Công cụ kiểm tra cấu hình local trước khi gửi request và trả lỗi nếu không tải đủ file còn thiếu. Không dùng capture để thay thế bundle đã build, asset đã review hoặc bản backup.
