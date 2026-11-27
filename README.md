# Tu Tiên Pixel Online — Rust, React/TypeScript và engine JavaScript

## Chạy và kiểm tra hiện tại

```sh
cd tutienpixel # từ thư mục workspace game2
npm --prefix frontend ci
make build-web
make run
# http://127.0.0.1:3001/?choi
```

Mặc định server bind `127.0.0.1` và lưu JSON trong `data/`. PostgreSQL là tùy chọn qua `DATABASE_URL`; khi biến này được đặt, lỗi kết nối/khởi tạo khiến server dừng thay vì âm thầm đổi kho dữ liệu. Không có mật khẩu database cố định trong mã khởi động. API quản trị yêu cầu `ADMIN_TOKEN` ít nhất 32 ký tự. Tắt bằng Ctrl+C/SIGTERM để chụp trạng thái người chơi online và chờ ghi dữ liệu còn lại.

`make test` chạy kiểm tra Rust, TypeScript và frontend. Từ workspace, `make smoke-browser` kiểm tra cả hai game bằng dữ liệu tạm và trình duyệt thật. `make build-bundles` tạo bản server/web cùng gói PC/mobile mà không đòi Android SDK; `make build-all` chạy thêm đóng gói native. Bản phân phối cần `GAME_BASE_DIR` trỏ tới thư mục `dist/` chứa `data/`, `web/`, `migrations/` (launcher Linux đã cấu hình biến này).

Đọc [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md) cho trạng thái sửa/kiểm tra mới và chỉ mục 15 tài liệu đã đối chiếu. Các báo cáo audit giữ từng mốc lịch sử; `../VERIFICATION_2026-11-27.md` ghi kết quả tích hợp hai game. Các module/giao diện bên dưới không phải cam kết toàn bộ gameplay đã hoàn thiện.

1. **Frontend (`frontend/`) — React 18 + TypeScript + Vite**:
   - Ứng dụng dùng React/TypeScript và engine JavaScript chia theo nhóm chức năng; snapshot bundle public vẫn lưu ở `../artifacts/parity/public/tutienpixel/` để đối chiếu nguồn.
   - Các lớp giao diện React TypeScript (`.tsx`) nằm tại `frontend/src/components/`; nhiều bảng/hộp thoại gameplay vẫn do engine JavaScript tạo DOM:
     - [LoadingOverlay.tsx](frontend/src/components/LoadingOverlay.tsx)
     - [AuthGateOverlay.tsx](frontend/src/components/AuthGateOverlay.tsx)
     - [CharacterCreatorOverlay.tsx](frontend/src/components/CharacterCreatorOverlay.tsx)
     - [HudOverlay.tsx](frontend/src/components/HudOverlay.tsx)
     - [TouchControlsOverlay.tsx](frontend/src/components/TouchControlsOverlay.tsx)
     - [BagAndCharacterModal.tsx](frontend/src/components/BagAndCharacterModal.tsx)
     - [WorldAndArenaOverlays.tsx](frontend/src/components/WorldAndArenaOverlays.tsx)
   - Engine materialized được định dạng và chia theo chức năng tại `frontend/src/engine/`. Hằng/hàm nhìn thấy có thể đối chiếu snapshot public; `so_kin`, dữ liệu chỉ có trên server và giá trị thay thế không trở thành thông số gốc chỉ vì dựng lại mã. Các thiếu hụt được ghi theo từng hệ, không có cam kết khôi phục 100%:
     - [01_core_config_and_realms.js](frontend/src/engine/01_core_config_and_realms.js)
     - [02_items_skills_and_quests.js](frontend/src/engine/02_items_skills_and_quests.js)
     - [03_cultivation_and_game_systems.js](frontend/src/engine/03_cultivation_and_game_systems.js)
     - [04_character_and_weapon_sprites.js](frontend/src/engine/04_character_and_weapon_sprites.js)
     - [05_world_maps_and_environment_art.js](frontend/src/engine/05_world_maps_and_environment_art.js)
     - [06_tilemap_audio_and_combat_vfx.js](frontend/src/engine/06_tilemap_audio_and_combat_vfx.js)
     - [07_cutscenes_and_dao_animations.js](frontend/src/engine/07_cutscenes_and_dao_animations.js)
     - [08_entities_network_and_gateway.js](frontend/src/engine/08_entities_network_and_gateway.js)
     - [09_hud_and_modal_controllers.js](frontend/src/engine/09_hud_and_modal_controllers.js)
     - [10_scenes_and_game_bootstrap.js](frontend/src/engine/10_scenes_and_game_bootstrap.js)
   - Toàn bộ 20 file CSS được chuẩn hóa tên sạch sẽ tại `web/styles/` (`main.css`, `auth.css`, `hud-skin.css`, `creator.css`, v.v.).

2. **Tài Nguyên Hình Ảnh, Icon, Logo & Âm Thanh (`web/assets/` & `web/landing-assets/`)**:
   - **1.837+ file tài nguyên thật** (`.png`, `.webp`, `.svg`, `.woff2`, `.mp3`, `.mp4`):
     - `web/assets/emblems/*.svg`: **193 file `.svg` huy hiệu tông môn** đã được trích xuất thành file ảnh `.svg` độc lập thay vì chuỗi mã hóa trong `.js`.
     - `web/assets/logos/*.svg`: Logo ấn kiếm đạo gia (`auth-seal.svg`) và bộ đồ họa Tam Lộ (`tam-lo-art-1..3.svg`).
     - `web/assets/items/` (489 file `.png`), `web/assets/ui/` (295 file `.png` icon kỹ năng, vật phẩm, phù chú, trận pháp, HUD), `web/assets/sprites/` (672 file `.png` nhân vật, trang phục, NPC, yêu thú, linh sủng, phi kiếm, hiệu ứng), `web/assets/objects/` (121 file `.png`), `web/assets/weapons/` (39 file `.png`), `web/assets/audio/` (nhạc nền `.mp3`), `web/assets/fonts/` (`Galmuri11-vi.woff2`, `font90.png`).

3. **Backend Rust (`src/`) & Cơ Sở Dữ Liệu PostgreSQL 16 (`migrations/0001_init_tutienpixel.sql`)**:
   - **Rust Authoritative Server** (`Axum` + `Tokio` + `SQLx` + `DashMap`):
     - [src/main.rs](src/main.rs): HTTP REST API + WebSocket Upgrade + Static File Server.
     - [src/database.rs](src/database.rs): Kết nối PostgreSQL qua `DATABASE_URL`, chạy migration [migrations/0001_init_tutienpixel.sql](migrations/0001_init_tutienpixel.sql), seed danh mục vật phẩm/kỹ năng/bản đồ và đồng bộ dữ liệu được server hỗ trợ. Khi không đặt `DATABASE_URL`, dùng kho JSON cục bộ.
     - [src/ws.rs](src/ws.rs): Cổng WebSocket v28 cho khởi tạo, trạng thái, di chuyển, chiến đấu và các lệnh đã có handler. Tên lệnh xuất hiện trong gateway không chứng minh toàn bộ hệ tương ứng đã mở; hệ chưa có runtime trả lỗi rõ ràng.

4. **Build Đa Nền Tảng (`Web`, `PC Desktop`, `Mobile Android/iOS`)**:
   - Chạy một lệnh duy nhất để build tất cả các nền tảng:
     ```bash
     cd /home/vantrong/Downloads/game2/tutienpixel
     make build-all
     # Hoặc: bash scripts/build-all.sh
     ```
   - Sản phẩm đầu ra tại `dist/`:
     - **Backend Server**: `dist/backend/tutienpixel-server`
     - **Web Production**: `dist/web/` & `web/`
     - **PC Desktop (Linux / Windows / Electron)**: `dist/pc/` (`launch-pc-linux.sh`, `launch-pc-windows.bat`, `main.cjs`)
     - **Mobile (Android / iOS Capacitor & PWA)**: `dist/mobile/` (`AndroidManifest.xml`, `capacitor.config.ts`, `www/`)
