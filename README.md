# Tu Tiên Pixel

## Chạy và kiểm tra

Từ thư mục workspace:

```sh
npm --prefix tutienpixel/frontend ci
make -C tutienpixel build-web build-backend
make -C tutienpixel run
```

Game ở `http://127.0.0.1:3001/?choi`; trang quản trị ở `http://127.0.0.1:3001/admin`. Mặc định server chỉ bind loopback. API quản trị yêu cầu `ADMIN_TOKEN` ít nhất 32 ký tự.

`make -C tutienpixel test` chạy Rust, typecheck và frontend tests. Trạng thái các giới hạn hiện tại nằm trong [tình trạng dự án](../PROJECT_STATUS.md).

## Cấu trúc mã hiện tại

- `src/`: server Rust, REST/WebSocket và các hệ thống gameplay.
- `frontend/`: React/TypeScript, test frontend và engine JavaScript trong `frontend/src/engine/`.
- `web/`: tài nguyên web được server phân phối; build frontend cập nhật output.
- `data/game_data.json`, `data/world_data.json`, `data/server_config.json`: catalog, luật/dữ liệu thế giới và cấu hình.
- `migrations/`: schema PostgreSQL. Không đặt `DATABASE_URL` thì server dùng JSON; khi đặt biến này, server cần PostgreSQL sẵn sàng và không tự fallback sang JSON.

Một số bảng có `LOCAL_RULES`: đó là lựa chọn luật của bản local, không phải bằng chứng đã phục hồi nguyên luật server public. Các thao tác journal chưa có transaction SQL tương ứng sẽ từ chối ở chế độ PostgreSQL; xem [PROJECT_STATUS.md](../PROJECT_STATUS.md).

## Build và phát triển

```sh
make -C tutienpixel build-bundles # web, backend và gói staging PC/mobile
make -C tutienpixel build-all     # thêm Linux AppImage và Android debug APK
```

`build-all` không tạo Windows native hoặc iOS release. Gói PC Windows hiện là launcher trình duyệt; bundle mobile staging không đồng nghĩa APK đã cài và kiểm tra trên thiết bị. Chưa có chứng nhận phát hành native/ký release cho mọi nền tảng.

Khi chuyển binary, `GAME_BASE_DIR` có thể trỏ tới thư mục chứa `data/`, `web/`, `migrations/`. Trước khi triển khai ra ngoài máy local, cấu hình HTTPS/reverse proxy, `ADMIN_TOKEN`, lưu trữ và sao lưu theo môi trường thật.

Giá bán NPC Pixel có verifier riêng: `node tutienpixel/scripts/sync-item-pricing.mjs` chỉ kiểm tra nguồn, thêm `--write` để cập nhật catalog sau khi xác nhận thay đổi; `npm --prefix tutienpixel/frontend run test:pricing` chạy test offline. Không suy giá mua từ giá bán lại.
