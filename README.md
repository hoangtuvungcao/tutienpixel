# Tu Tiên Pixel

> Game nhập vai tu tiên 2D phong cách pixel art, chạy trên trình duyệt. Máy chủ Rust quản lý phiên game và PostgreSQL; client game hiển thị thế giới 2D, còn bộ công cụ quản trị dùng React/TypeScript.

| Chơi thử trên trình duyệt | Bảng điều hành web |
| --- | --- |
| <img src="docs/images/gameplay-smoke.png" alt="Ảnh chơi thử Tu Tiên Pixel trên trình duyệt, mở cửa sổ hành trang" width="560"> | <img src="docs/images/admin-overview.png" alt="Bảng điều hành web Tu Tiên Pixel với dữ liệu kiểm thử" width="560"> |

Ảnh game và bảng điều hành là ảnh chụp từ browser smoke test, dùng tài khoản/dữ liệu kiểm thử; ảnh game đang mở hành trang và thông tin giá NPC, không phải ảnh server production.

Các hệ thống gồm khám phá bản đồ, nhiệm vụ/tu luyện, kỹ năng/chiến đấu, trang bị, chợ/đấu giá, tông môn, Vận Tiêu, Chiến Bảng, Phong Địa, hoạt động và boss. Tân Niên dùng lịch server; Tâm Ma có vòng chơi cơ bản và chế độ nâng cao do chủ phòng đồng môn bật trong phòng chờ, mặc định tắt. Chế độ nâng cao đã nối Huyễn Hình, Thủy Kính, Chiêu Hồn, Tẩu Hỏa, nhiệm vụ nhiều bước, phá/sửa cầu và kính, Linh Khuyển, Linh Thuyền và Kẹt Thuyền. Xem [luật sự kiện và Tâm Ma](docs/local-events.md) cùng [hợp đồng nâng cao và các quyết định local](docs/local-tam-ma-advanced.md). Bản desktop/mobile dùng Electron hoặc Capacitor để kết nối cùng máy chủ game.

**Công nghệ:** Rust, JavaScript/Canvas, React, TypeScript, PostgreSQL, WebSocket.

Repo có thể build và chạy độc lập. [`database.sql`](database.sql) cùng cấp README chứa schema `pixel`, catalog và cấu hình mặc định an toàn; không chứa tài khoản hoặc trạng thái người chơi đã chuyển từ môi trường cũ. Source Rust nhúng file này bằng `include_str!("../database.sql")` từ `src/`, nên không cần thư mục workspace cha hoặc repo khác.

**Trạng thái kiểm chứng ngày 29/11/2026:** frontend `frontend-current14` đạt **229/229 test**, typecheck, production build và staging web/mobile, 97 đầu vào không đổi lúc **05:32:20–05:33:07**. Backend `current15` đạt **844/844**, PostgreSQL thật **2/2**, release và cả ba bước browser/assets, basic, admin/browser trên cùng 112 đầu vào/source `ee836a69…`. Release SHA256 `0c349ae70a314594ca89890d40c0a974fe161dba4e4323cfa467c043e3dd37f6` giữ nguyên khi tích hợp lúc **05:39:06–05:39:58**. Tooling/mobile đạt riêng **91/91**. [Bài tải đồng thời](docs/capacity-dual-2026-11-29.md) đạt workload **5 H5 + 10 Pixel / 180 giây**, có restart/nạp lại đủ 15 nhân vật và provenance không đổi; kết quả này chưa phải trần CCU production. Xem [phạm vi và bằng chứng từng gate](docs/VERIFICATION.md).

## Chạy và kiểm tra

Yêu cầu Node.js 22.12 trở lên, npm, Rust/Cargo và PostgreSQL. Chạy từ thư mục repo `tutienpixel/`:

```sh
npm --prefix frontend ci
make build-web build-backend
export DATABASE_URL='postgres://user:password@127.0.0.1:5432/tutienpixel'
make run
```

Tạo database và tài khoản PostgreSQL tương ứng trước khi chạy, rồi thay URL ví dụ bằng thông tin local. Game ở `http://127.0.0.1:3001/?choi`; trang quản trị ở `http://127.0.0.1:3001/admin`. Mặc định server chỉ bind loopback. API quản trị yêu cầu `ADMIN_TOKEN` ít nhất 32 ký tự.

Server yêu cầu `DATABASE_URL` cho mọi môi trường. SQL đã nhúng được tự áp dụng trong transaction lúc khởi động; database mới không có người chơi hoặc trạng thái gameplay cũ. Chạy `make test` để kiểm tra source hiện tại; [báo cáo xác minh ngày 29/11](docs/VERIFICATION.md) ghi rõ các snapshot test/build/SQL/browser đã đạt, lượt retry và phần source bổ sung cần đối chiếu. [Bài tải đồng thời hai game đúng ngân sách](docs/capacity-dual-2026-11-29.md) đã đạt workload 5 H5 + 10 Pixel trong 180 giây; đây chưa phải trần CCU production. [Báo cáo sức tải ngày 28/11](docs/capacity-2026-11-28.md) chỉ áp dụng cho executable/workload và giới hạn được ghi tại đó. Có thể chuẩn bị SQL thủ công trước khi chạy server, từ thư mục repo:

```sh
psql "$DATABASE_URL" --set=ON_ERROR_STOP=1 --single-transaction --file database.sql
```

Chạy lại seed giữ runtime, catalog và cấu hình đang có. Sao lưu database trước khi nâng cấp; không dùng database vận hành cho test. `make test` chạy Rust, typecheck, frontend tests và kiểm tra cấu hình mobile. `make test-postgres` kiểm tra giao dịch SQL trong PostgreSQL tạm bằng Docker.

## Cấu trúc mã hiện tại

- `src/`: server Rust, REST/WebSocket và các hệ thống gameplay.
- `frontend/`: React/TypeScript, test frontend và engine JavaScript trong `frontend/src/engine/`.
- `frontend/tooling/`: mã nguồn hỗ trợ Vite; không phải output/cache để dọn. Helper proxy hiện ở `backend-target.mjs`.
- `web/`: tài nguyên web được server phân phối; build frontend cập nhật output.
- `database.sql`: schema `pixel`, seed catalog và cấu hình mặc định của game. SQL được nhúng vào binary khi build và áp dụng trong giao dịch khi server khởi động.
- `data/vetnut_public.json`: dữ liệu tĩnh công khai của năm bản đồ Vết Nứt, được nhúng vào binary khi build; Docker chỉ đưa riêng catalog này vào build context. Đây không phải dữ liệu người chơi hoặc kho lưu runtime.
- PostgreSQL dùng schema `pixel`. Bản triển khai đi kèm dùng database, user và volume riêng với H5. Accounts, nhân vật, chợ và tông môn được ghi bằng giao dịch SQL. Catalog/cấu hình và document gameplay linh hoạt được lưu trong `JSONB` của PostgreSQL.

Một số catalog đánh dấu `LOCAL_RULES`: đây là luật của dự án, xây dựng từ các tương tác client public. Các thao tác kinh tế dùng giao dịch, kiểm tra quyền phiên và mã yêu cầu để xử lý gửi lại; lỗi lưu không được báo thành công giả.

Đặt `APP_ENV=production` (hoặc `staging`) để bật kiểm tra fail-fast: cần `DATABASE_URL`, `ADMIN_TOKEN` tối thiểu 32 byte và `CORS_ALLOWED_ORIGINS` là danh sách origin HTTPS phân cách bằng dấu phẩy.

`/health` chỉ kiểm tra tiến trình còn sống; `/ready` kiểm tra PostgreSQL có thể nhận truy vấn và trả `503` nếu không sẵn sàng.

`WS_MAX_CONNECTIONS` giới hạn tổng WebSocket trên cả `/` và `/ws`, kể cả socket đang xác thực; nhận số nguyên 1–10000. Dev/test giữ mặc định 512; `staging`/`production` phải đặt rõ giới hạn đã đo cho đúng release, database và VPS, nếu không server dừng trước khi mở cổng. Đây là chặn admission chứ không phải CCU đã chứng minh. Đầy trả HTTP 503, mã `server_full`; chưa xác thực sau 10 giây sẽ bị đóng.

## Triển khai Docker một máy

`Dockerfile` build release nhiều stage từ repo hiện tại, nhúng `database.sql` trong repo vào binary, chạy server dưới UID không-root và đưa web client vào image. Docker build context là thư mục `tutienpixel/`, không cần repo bên cạnh. Dữ liệu game được lưu trong PostgreSQL; Compose dùng named volume `postgres-data`. Schema và catalog mặc định được áp dụng tự động khi server khởi động; dữ liệu đang có không bị ghi đè bởi seed.

```sh
cp .env.example .env
install -d -m 700 .secrets
(set -C; umask 077; openssl rand -hex 32 > .secrets/postgres_password)
(set -C; umask 077; openssl rand -hex 32 > .secrets/admin_token)
chmod 0444 .secrets/postgres_password .secrets/admin_token
# Set WS_MAX_CONNECTIONS in .env from a load test of this exact release/database/VPS.
docker compose --env-file .env config --quiet
docker compose --env-file .env up --build -d
docker compose --env-file .env ps
```

Lệnh tạo khóa từ chối ghi đè file đã có; giữ nguyên khóa PostgreSQL khi dùng lại volume. Thư mục `0700` bảo vệ khóa trên host, còn file `0444` cho phép UID không đặc quyền trong container đọc Compose secret.

Sửa `CORS_ALLOWED_ORIGINS` trong `.env` thành origin HTTPS thật. Đặt `WS_MAX_CONNECTIONS` sau khi đo đúng release, PostgreSQL Pixel riêng và VPS đích; chưa có phép đo đó thì chưa mở production. Compose đặt project mặc định `tutienpixel`, chỉ publish game server lên `127.0.0.1:3001`; database, network, volume và secret riêng với H5. Đặt reverse proxy TLS phía trước, giữ PostgreSQL trên mạng nội bộ và không đưa `.env`/`.secrets/` vào Git. Backup PostgreSQL bằng archive custom-format và diễn tập restore cách ly; volume không thay thế backup off-host. Chạy từ thư mục repo, với PostgreSQL Compose đang chạy:

```sh
./scripts/backup-compose-db.sh /secure/backups/pixel-2026-11-29.dump
./scripts/restore-rehearsal.sh /secure/backups/pixel-2026-11-29.dump
```

Backup từ chối ghi đè, tạo file mode `0600`, kiểm tra archive rồi mới công bố và in SHA-256. Archive chứa thông tin người chơi; lưu ở nơi hạn chế truy cập, mã hóa khi chuyển/lưu off-host và không commit vào Git. Restore rehearsal dùng một PostgreSQL 16 mới, `--network none`, không publish port/volume và chỉ khôi phục vào database mới trong container tạm; nó không đọc `.env`/Compose hay kết nối production. Nó kiểm tra archive và sự hiện diện của bảng ứng dụng nhưng không thay thế một cuộc diễn tập phục hồi production/staging hoặc xác nhận backup off-host. Không khôi phục đè lên database đang phục vụ người chơi. `pixel-runtime-data` là thư mục bổ trợ tương thích cho asset/tooling, không chứa trạng thái game. Khi bind-mount thư mục bổ trợ thay cho named volume, cấp quyền ghi cho UID/GID `10001`. Dùng `docker compose down` để dừng; không xóa volumes nếu cần giữ dữ liệu.

Nếu hai game cùng chạy trên VPS **2 vCPU / 2 GiB**, có thể áp dụng ngân sách riêng bằng `docker compose -f compose.yaml -f compose.vps-small.yaml up --detach --wait`. Mỗi game giới hạn 0,75 CPU/512 MiB và PostgreSQL riêng 0,25 CPU/256 MiB, không swap; tổng hai stack là 2 CPU/1.536 MiB, còn 512 MiB dự trù cho host và TLS. [Workload đồng thời ngày 29/11](docs/capacity-dual-2026-11-29.md) đã đạt 5 H5 + 10 Pixel trong 180 giây trên đúng release; chưa chứng minh trần CCU hoặc phần dự trù host trên VPS đích. Build image trên máy build/CI rồi chuyển lên VPS nhỏ; chọn giới hạn người chơi sau khi đo trên cấu hình vận hành thực tế.

Thế giới có 39 map độc lập, 250 điểm spawn tĩnh và 13 điểm boss; alias không được tính thành map mới. `node scripts/audit-world-content.mjs` kiểm tra tham chiếu, vị trí, đường đi và việc bảo toàn catalog do admin chỉnh. Báo cáo tải ghi riêng cùng khu, nhiều khu và phép đo hai game cùng dùng một ngân sách CPU/RAM khi có kết quả.

Compose là cấu hình single-instance tham khảo, không tự cung cấp TLS, giám sát, backup hoặc HA. Không còn cờ import JSON hay fallback lưu file; giữ `database.sql` trong repo và build context để biên dịch server và cập nhật catalog/cấu hình mặc định.

## Build và phát triển

```sh
make build-bundles     # web, backend và gói staging PC/mobile
make release-backend  # riêng server release, Cargo.lock cố định
make build-all         # thêm Linux AppImage và Android debug APK
make build-desktop-win # Windows NSIS installer
make ios-open          # chỉ trên macOS có Xcode; mở project để archive/ký
```

`build-all` chưa gọi target Windows, nên cần chạy `build-desktop-win` riêng. Các vỏ Electron/Capacitor kết nối tới máy chủ game, không đóng gói backend. Capacitor dùng URL emulator làm mặc định development; với máy chủ thật, đặt `GAME_SERVER_URL=https://...` và `APP_ENV=production` khi chạy bước build/sync native — thiếu URL hoặc dùng HTTP sẽ bị từ chối. APK hiện là debug; ký Android/iOS release, kiểm thử thiết bị và phát hành vẫn cần chứng chỉ/cấu hình riêng.

`build-backend` giữ profile debug cho phát triển; `release-backend` và `build-bundles` dùng profile release. Các target này đều khóa dependency bằng `--locked` và chỉ biên dịch binary `tutienpixel-server`. Xem [ranh giới source, runtime và output](docs/build-layout.md) trước khi đổi tên hoặc dọn build/cache.

Android dùng Capacitor 7, JDK 21 và Android SDK 35; hỗ trợ từ Android 6 (API 23). Gradle 8.11.1 được tải qua wrapper trong repo. Bộ công cụ desktop/mobile yêu cầu Node.js từ 22.12.

APK/AAB release phải được ký bằng keystore do chủ sở hữu phát hành quản lý; không tạo key mặc định và không commit keystore hoặc mật khẩu vào repo. Gradle đọc `ANDROID_KEYSTORE_PATH`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` và `ANDROID_KEY_PASSWORD` từ môi trường. Thiếu bất kỳ giá trị nào, `assembleRelease`/`bundleRelease` sẽ dừng trước khi tạo artifact; build/sync debug vẫn dùng được không cần các biến này. Tạo và sao lưu keystore bằng quy trình bảo mật của nhà phát hành; trong CI dùng secret store của nền tảng và không in các giá trị ra log. Ví dụ build AAB sau khi đã cấu hình URL HTTPS production và bốn secret:

```sh
cd mobile
APP_ENV=production GAME_SERVER_URL=https://game.example.com npm run sync
cd android
./gradlew bundleRelease
```

Artifact AAB sẽ nằm dưới `mobile/android/app/build/outputs/bundle/release/`. Không phân phối cho người chơi trước khi xác minh chữ ký, phiên bản, URL server và cài/chạy thử trên thiết bị thật.

GitHub Actions tự chạy test, build và kiểm tra PostgreSQL dùng một lần khi push/PR (`.github/workflows/ci.yml`). Workflow này không đo tải production. Workflow thủ công **iOS build** chạy trên runner macOS: tạo repository secret `GAME_SERVER_URL` (HTTPS), vào **Actions → iOS build → Run workflow**; artifact trả về là app iOS Simulator chưa ký. IPA cho thiết bị/TestFlight vẫn cần Apple certificate và provisioning profile.

Khi chuyển binary, `GAME_BASE_DIR` có thể trỏ tới thư mục chứa `web/` và các asset bổ trợ. SQL đã được nhúng vào binary, không cần thư mục `migrations/` hay file dữ liệu JSON bên cạnh. Trước khi triển khai ra ngoài máy local, cấu hình HTTPS/reverse proxy, `ADMIN_TOKEN`, PostgreSQL và sao lưu theo môi trường thật.

Giá bán NPC Pixel có verifier riêng: `node scripts/sync-item-pricing.mjs` chỉ kiểm tra nguồn, thêm `--write` để cập nhật catalog trong `database.sql` của repo sau khi xác nhận thay đổi; `npm --prefix frontend run test:pricing` chạy test offline. Không suy giá mua từ giá bán lại.
