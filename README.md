# Tu Tiên Pixel

> Game nhập vai tu tiên 2D phong cách pixel art, chạy trên trình duyệt. Máy chủ Rust quản lý phiên game và PostgreSQL; client game hiển thị thế giới 2D, còn bộ công cụ quản trị dùng React/TypeScript.

| Thế giới Chân Núi Tàn Viên | Bảng điều hành |
| --- | --- |
| <img src="web/landing-assets/dang-nhap/chan-nui.webp" alt="Khu vực Chân Núi Tàn Viên trong Tu Tiên Pixel" width="560"> | <img src="docs/images/admin-overview.png" alt="Dashboard quản trị Tu Tiên Pixel với dữ liệu minh họa" width="560"> |

Ảnh quản trị dùng dữ liệu minh họa từ môi trường kiểm thử.

Các hệ thống hiện có gồm khám phá bản đồ, nhiệm vụ/tu luyện, chiến đấu, trang bị, chợ, tông môn và hoạt động cộng đồng. Bản desktop/mobile dùng Electron hoặc Capacitor để kết nối máy chủ game; đây không phải bản build native đã ký.

**Công nghệ:** Rust, JavaScript/Canvas, React, TypeScript, PostgreSQL, WebSocket.

Repo có thể build và chạy độc lập. [`database.sql`](database.sql) cùng cấp README chứa schema `pixel`, catalog và cấu hình mặc định an toàn; không chứa tài khoản hoặc trạng thái người chơi đã chuyển từ môi trường cũ. Source Rust nhúng file này bằng `include_str!("../database.sql")` từ `src/`, nên không cần thư mục workspace cha hoặc repo khác.

## Chạy và kiểm tra

Yêu cầu Node.js 20.10 trở lên, npm, Rust/Cargo và PostgreSQL. Chạy từ thư mục repo `tutienpixel/`:

```sh
npm --prefix frontend ci
make build-web build-backend
export DATABASE_URL='postgres://user:password@127.0.0.1:5432/tutienpixel'
make run
```

Tạo database và tài khoản PostgreSQL tương ứng trước khi chạy, rồi thay URL ví dụ bằng thông tin local. Game ở `http://127.0.0.1:3001/?choi`; trang quản trị ở `http://127.0.0.1:3001/admin`. Mặc định server chỉ bind loopback. API quản trị yêu cầu `ADMIN_TOKEN` ít nhất 32 ký tự.

Server yêu cầu `DATABASE_URL` cho mọi môi trường và không còn fallback sang runtime JSON. SQL đã nhúng được tự áp dụng trong transaction lúc khởi động; database mới không có người chơi hoặc trạng thái gameplay cũ. Có thể chuẩn bị SQL thủ công trước khi chạy server, từ thư mục repo:

```sh
psql "$DATABASE_URL" --set=ON_ERROR_STOP=1 --single-transaction --file database.sql
```

Chạy lại seed giữ runtime, catalog và cấu hình đang có. Sao lưu database trước khi nâng cấp; không dùng database vận hành cho test. `make test` chạy Rust, typecheck, frontend tests và kiểm tra cấu hình mobile. `make test-postgres` kiểm tra giao dịch SQL trong PostgreSQL tạm bằng Docker.

## Cấu trúc mã hiện tại

- `src/`: server Rust, REST/WebSocket và các hệ thống gameplay.
- `frontend/`: React/TypeScript, test frontend và engine JavaScript trong `frontend/src/engine/`.
- `web/`: tài nguyên web được server phân phối; build frontend cập nhật output.
- `database.sql`: schema `pixel`, seed catalog và cấu hình mặc định của game. SQL được nhúng vào binary khi build và áp dụng trong giao dịch khi server khởi động.
- PostgreSQL dùng schema `pixel`; có thể dùng chung database với Thiên Kiếp Lục H5 trong schema `h5`. Accounts, nhân vật, chợ và tông môn được ghi bằng giao dịch SQL. Catalog/cấu hình và document gameplay linh hoạt được lưu trong các cột `JSONB` của PostgreSQL, không đọc/ghi file JSON.

Một số bảng có `LOCAL_RULES`: đó là lựa chọn luật của bản local, không phải bằng chứng đã phục hồi nguyên luật server public. Runtime PostgreSQL vẫn dùng snapshot giao dịch cho nhiều miền; chưa có bảo chứng durability/concurrency cho mọi luồng.

Đặt `APP_ENV=production` (hoặc `staging`) để bật kiểm tra fail-fast: cần `DATABASE_URL`, `ADMIN_TOKEN` tối thiểu 32 byte và `CORS_ALLOWED_ORIGINS` là danh sách origin HTTPS phân cách bằng dấu phẩy.

`/health` chỉ kiểm tra tiến trình còn sống; `/ready` kiểm tra PostgreSQL có thể nhận truy vấn và trả `503` nếu không sẵn sàng.

## Triển khai Docker một máy

`Dockerfile` build release nhiều stage từ repo hiện tại, nhúng `database.sql` trong repo vào binary, chạy server dưới UID không-root và đưa web client vào image. Docker build context là thư mục `tutienpixel/`, không cần repo bên cạnh. Dữ liệu game được lưu trong PostgreSQL; Compose dùng named volume `postgres-data`. Schema và catalog mặc định được áp dụng tự động khi server khởi động; dữ liệu đang có không bị ghi đè bởi seed.

```sh
cp .env.example .env
mkdir -p .secrets && chmod 700 .secrets
umask 077
openssl rand -hex 32 > .secrets/postgres_password
openssl rand -hex 32 > .secrets/admin_token
docker compose --env-file .env config --quiet
docker compose --env-file .env up --build -d
docker compose --env-file .env ps
```

Sửa `CORS_ALLOWED_ORIGINS` trong `.env` thành origin HTTPS thật. Compose chỉ publish game server lên `127.0.0.1:3001` mặc định; đặt reverse proxy TLS phía trước, giữ PostgreSQL trên mạng nội bộ và không đưa `.env`/`.secrets/` vào Git. Sao lưu PostgreSQL bằng `pg_dump` và thử khôi phục; volume không thay thế backup off-host. `pixel-runtime-data` là thư mục bổ trợ tương thích cho asset/tooling, không chứa trạng thái game. Khi bind-mount thư mục bổ trợ thay cho named volume, cấp quyền ghi cho UID/GID `10001`. Dùng `docker compose down` để dừng; không xóa volumes nếu cần giữ dữ liệu.

Compose là cấu hình single-instance tham khảo, không tự cung cấp TLS, giám sát, backup hoặc HA. Không còn cờ import JSON hay fallback lưu file; giữ `database.sql` trong repo và build context để biên dịch server và cập nhật catalog/cấu hình mặc định.

## Build và phát triển

```sh
make build-bundles     # web, backend và gói staging PC/mobile
make build-all         # thêm Linux AppImage và Android debug APK
make build-desktop-win # Windows NSIS installer
make ios-open          # chỉ trên macOS có Xcode; mở project để archive/ký
```

`build-all` chưa gọi target Windows, nên cần chạy `build-desktop-win` riêng. Các vỏ Electron/Capacitor kết nối tới máy chủ game, không đóng gói backend. Capacitor dùng URL emulator làm mặc định development; với máy chủ thật, đặt `GAME_SERVER_URL=https://...` và `APP_ENV=production` khi chạy bước build/sync native — thiếu URL hoặc dùng HTTP sẽ bị từ chối. APK hiện là debug; ký Android/iOS release, kiểm thử thiết bị và phát hành vẫn cần chứng chỉ/cấu hình riêng.

GitHub Actions có workflow thủ công **iOS build** trên runner macOS. Tạo repository secret `GAME_SERVER_URL` (HTTPS), vào **Actions → iOS build → Run workflow**; artifact trả về là app iOS Simulator chưa ký. IPA cho thiết bị/TestFlight vẫn cần Apple certificate và provisioning profile.

Khi chuyển binary, `GAME_BASE_DIR` có thể trỏ tới thư mục chứa `web/` và các asset bổ trợ. SQL đã được nhúng vào binary, không cần thư mục `migrations/` hay file dữ liệu JSON bên cạnh. Trước khi triển khai ra ngoài máy local, cấu hình HTTPS/reverse proxy, `ADMIN_TOKEN`, PostgreSQL và sao lưu theo môi trường thật.

Giá bán NPC Pixel có verifier riêng: `node scripts/sync-item-pricing.mjs` chỉ kiểm tra nguồn, thêm `--write` để cập nhật catalog trong `database.sql` của repo sau khi xác nhận thay đổi; `npm --prefix frontend run test:pricing` chạy test offline. Không suy giá mua từ giá bán lại.
