# Tu Tiên Pixel

## Chạy và kiểm tra

Từ thư mục workspace:

```sh
npm --prefix tutienpixel/frontend ci
make -C tutienpixel build-web build-backend
make -C tutienpixel run
```

Game ở `http://127.0.0.1:3001/?choi`; trang quản trị ở `http://127.0.0.1:3001/admin`. Mặc định server chỉ bind loopback. API quản trị yêu cầu `ADMIN_TOKEN` ít nhất 32 ký tự.

`make -C tutienpixel test` chạy Rust, typecheck, frontend tests và kiểm tra cấu hình mobile. Lượt kiểm tra source ngày 28/11/2026 đạt 364 Rust test, typecheck cùng 110 frontend test và 3 mobile-config test; đã chạy lại sau tối ưu snapshot. Trạng thái các giới hạn hiện tại nằm trong [tình trạng dự án](../PROJECT_STATUS.md).

## Cấu trúc mã hiện tại

- `src/`: server Rust, REST/WebSocket và các hệ thống gameplay.
- `frontend/`: React/TypeScript, test frontend và engine JavaScript trong `frontend/src/engine/`.
- `web/`: tài nguyên web được server phân phối; build frontend cập nhật output.
- `data/game_data.json`, `data/world_data.json`, `data/server_config.json`: catalog, luật/dữ liệu thế giới và cấu hình.
- `migrations/`: schema PostgreSQL. Không đặt `DATABASE_URL` thì server dùng JSON; khi đặt biến này, server cần PostgreSQL sẵn sàng và không tự fallback sang JSON.

Một số bảng có `LOCAL_RULES`: đó là lựa chọn luật của bản local, không phải bằng chứng đã phục hồi nguyên luật server public. Các thao tác journal chưa có transaction SQL tương ứng sẽ từ chối ở chế độ PostgreSQL; xem [PROJECT_STATUS.md](../PROJECT_STATUS.md).

Đặt `APP_ENV=production` (hoặc `staging`) để bật kiểm tra fail-fast: cần `DATABASE_URL`, `ADMIN_TOKEN` tối thiểu 32 byte và `CORS_ALLOWED_ORIGINS` là danh sách origin HTTPS phân cách bằng dấu phẩy. Không đặt `APP_ENV` thì server giữ chế độ local/dev để tương thích cách chạy hiện tại.

`/health` chỉ kiểm tra tiến trình còn sống; `/ready` kiểm tra PostgreSQL có thể nhận truy vấn và trả `503` nếu không sẵn sàng.

## Triển khai Docker một máy

`Dockerfile` build release nhiều stage, chạy server dưới UID không-root và chỉ đưa catalog/config mặc định, web client cùng toàn bộ SQLx migrations vào image. Accounts và các file runtime không được copy từ checkout; Compose lưu PostgreSQL và thư mục dữ liệu bổ trợ vào named volumes. Migrations được SQLx áp dụng khi server khởi động.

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

Sửa `CORS_ALLOWED_ORIGINS` trong `.env` thành origin HTTPS thật. Compose chỉ publish game server lên `127.0.0.1:3001` mặc định; đặt reverse proxy TLS phía trước, giữ PostgreSQL trên mạng nội bộ và không đưa `.env`/`.secrets/` vào Git. Sao lưu riêng cả volume `postgres-data` và `pixel-runtime-data`; volume không thay thế backup off-host. Khi bind-mount thư mục dữ liệu thay cho named volume, cấp quyền ghi cho UID/GID `10001`. Dùng `docker compose down` để dừng; không xóa volumes nếu cần giữ dữ liệu.

Compose là cấu hình single-instance tham khảo, không tự cung cấp TLS, giám sát, backup hoặc HA. Các tính năng còn dựa trên journal/JSON vẫn cần volume bền vững; chỉ bật những luồng PostgreSQL đã có transaction tương ứng.

## Build và phát triển

```sh
make -C tutienpixel build-bundles # web, backend và gói staging PC/mobile
make -C tutienpixel build-all     # thêm Linux AppImage và Android debug APK
make -C tutienpixel build-desktop-win # Windows NSIS installer
make -C tutienpixel ios-open      # chỉ trên macOS có Xcode; mở project để archive/ký
```

`build-all` chưa gọi target Windows, nên cần chạy `build-desktop-win` riêng. Các vỏ Electron/Capacitor kết nối tới máy chủ game, không đóng gói backend. Capacitor dùng URL emulator làm mặc định development; với máy chủ thật, đặt `GAME_SERVER_URL=https://...` và `APP_ENV=production` khi chạy bước build/sync native — thiếu URL hoặc dùng HTTP sẽ bị từ chối. APK hiện là debug; ký Android/iOS release, kiểm thử thiết bị và phát hành vẫn cần chứng chỉ/cấu hình riêng.

GitHub Actions có workflow thủ công **iOS build** trên runner macOS. Tạo repository secret `GAME_SERVER_URL` (HTTPS), vào **Actions → iOS build → Run workflow**; artifact trả về là app iOS Simulator chưa ký. IPA cho thiết bị/TestFlight vẫn cần Apple certificate và provisioning profile.

Khi chuyển binary, `GAME_BASE_DIR` có thể trỏ tới thư mục chứa `data/`, `web/`, `migrations/`. Trước khi triển khai ra ngoài máy local, cấu hình HTTPS/reverse proxy, `ADMIN_TOKEN`, lưu trữ và sao lưu theo môi trường thật.

Giá bán NPC Pixel có verifier riêng: `node tutienpixel/scripts/sync-item-pricing.mjs` chỉ kiểm tra nguồn, thêm `--write` để cập nhật catalog sau khi xác nhận thay đổi; `npm --prefix tutienpixel/frontend run test:pricing` chạy test offline. Không suy giá mua từ giá bán lại.
