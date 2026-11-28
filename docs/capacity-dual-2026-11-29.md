# Kiểm chứng tải đồng thời ngày 29/11/2026

Trạng thái: đang kiểm chứng. Chưa có lượt đo cuối hợp lệ trên bộ mã hiện tại; chưa công bố CCU an toàn.

**Đang chốt lại H5:** lượt 834/834, release `f84c626cbfece8b9eac0c9de7e20538e492fd164ac58decc698cd305befed8eb` và sidecar đối chiếu fixture bên dưới thuộc snapshot trước các thay đổi production bắt đầu khoảng 01:41 ngày 29/11/2026 (Asia/Ho_Chi_Minh). Chúng được giữ làm bằng chứng lịch sử và không xác nhận source H5 sau đợt thay đổi này. Gate toàn bộ và build release H5 mới đang chờ hoàn tất trước khi đo cặp binary cuối. Pixel 700/700 vẫn là kết quả hiện hành của source Pixel đã chốt; chưa có kết quả tải đồng thời cuối.

## Giới hạn cần kiểm chứng

Hai game và hai PostgreSQL riêng biệt phải chạy đồng thời với đúng các giới hạn trong hai tệp `compose.vps-small.yaml`:

| Dịch vụ | CPU | RAM, tắt swap |
| --- | ---: | ---: |
| H5 game | 0,75 | 512 MiB |
| H5 PostgreSQL | 0,25 | 256 MiB |
| Pixel game | 0,75 | 512 MiB |
| Pixel PostgreSQL | 0,25 | 256 MiB |
| Tổng | 2 | 1536 MiB |

512 MiB còn lại trên VPS 2 GiB là phần dự trù cho hệ điều hành, Docker và TLS. Máy phát triển đang dùng có nhiều RAM hơn; việc giới hạn các container không tự chứng minh hệ điều hành thực tế vừa phần dự trù đó.

Máy đo cục bộ có 12 CPU logic, RAM hệ thống báo `24.300.284 kB`, Linux `7.2.15-76070215-generic` và Docker Engine `29.1.3`. Helper release và lượt đo cuối dùng Node.js `v22.23.4` qua PATH tường minh; Node `v20.20.0` chỉ là bản mặc định đã quan sát trước đó. Bốn container dùng image có sẵn, ghim theo ID `sha256:76500a7555b1f245546af93974bb208366013cf537fa3038f0bdd493efe0c612`; harness không tải image hoặc build trong cửa sổ đo.

## Bằng chứng đã có

- Bộ kiểm tra harness đạt 9/9 ở mỗi bản root và bản được theo dõi trong repo H5. Bản H5 nằm tại `scripts/dual-capacity/` và dùng hai checkout `thiendaoh5/`, `tutienpixel/` đặt cạnh nhau.
- Release H5 của snapshot lịch sử trước đợt production 01:41 biên dịch thành công ngày 29/11/2026, 01:02:33–01:05:06, múi giờ Asia/Ho_Chi_Minh. SHA256 của 134 đầu vào Rust/Cargo/SQL trước và sau build giống nhau: `f8496f1caca0b9358fbeee0088e63fe72af937887266b421ab2c73dc11c3681d`. Binary đã đóng băng có SHA256 `f84c626cbfece8b9eac0c9de7e20538e492fd164ac58decc698cd305befed8eb`.
- Tại lần đối chiếu lịch sử trước đợt production 01:41, sau build chỉ `src/ws.rs` đổi từ `64d2ae4bd73f65317842931f9f7693c47e3fb38f62bc78b578759e1a436a1044` thành `00ac427c18c43e42dba80a67dfce761cc81d7b0aee6b8bbb1dd2409a78a8a86e`. Sidecar `h5-ws-test-fixture-attestation-v1.json` ghim đúng cặp hash, chứng minh hai phép đảo ngược trong module `#[cfg(test)]` tái tạo chính xác tệp đã build và toàn bộ 133 đầu vào còn lại không đổi. SHA256 sidecar là `6b084bcc360f1fe21a18f52c6a124dae2b6d5a93cadb27abfab84018815d10f5`. Manifest của bản build và manifest nguồn tại lần đối chiếu đó được giữ riêng, không ghi đè hoặc đổi nhãn; sidecar không bao phủ các thay đổi production tiếp theo.
- Snapshot H5 trước đợt thay đổi production bắt đầu khoảng 01:41 đạt 834/834 bài, 0 lỗi trong 61,87 giây. Manifest nguồn trước/sau có cùng SHA256 `31c6bace8c17b881fe1251cfd87efb53121a46938f609a5c2688fe27ec2a1644`; manifest dependency trước/sau cùng `670963ad9950cb24352f91a12f7af71fb91e9d46da02a76da798cc639bcda47d`. Đây là hash của các tệp kê SHA256 dùng trong lượt test, khác định dạng với canonical manifest JSON của helper release; không phải manifest của source H5 sau đợt production mới.
- Trước release H5 của snapshot lịch sử này, 10 bài kiểm tra tập trung về handler thú cưng, Lôi Kiếp, deadline kiếm, world tick và nhịp cập nhật đã đạt. Đây là 10 bài kiểm tra riêng, không phải kết quả chạy toàn bộ registry 834 bài. Các handler nhanh giữ nhịp giao dịch thẩm quyền 80 ms; khối online-time chậm dùng nhịp 1000 ms.
- Binary H5 lịch sử `310bcf877a85c94097f9650ff8f9422a7a74b494d4f7447f931821f05f7fb7b8` không được dùng cho lượt đo cuối vì có thay đổi production trong `src/ws.rs` sau build đó. Bằng chứng lịch sử được giữ lại thay vì ghi đè.
- Ba lượt release Pixel biên dịch thành công nhưng bị bộ kiểm tra nguồn từ chối vì các đầu vào thay đổi trong lúc biên dịch. Chưa dùng những binary đó để đo hoặc kết luận tải cuối.

## Điều kiện để ghi nhận một lượt đạt

Harness tạo tài khoản qua API mật khẩu thật, tạo nhân vật và tham gia PvE thật. H5 gửi 5 đầu vào di chuyển/giây; Pixel gửi 10 đầu vào di chuyển/giây và tối đa một lần thử tấn công/giây. Mỗi client gửi một ping ứng dụng/giây.

Hai game dùng cùng mốc bắt đầu/kết thúc. Một lượt chỉ đạt khi mọi client còn sống trong đúng phòng, có di chuyển được server xác nhận liên tục, không mất ping/snapshot quá hai giây kể cả đã phục hồi, không lỗi giao thức/delta, không rớt kết nối, readiness đạt và đủ mẫu CPU/RAM cho cả bốn container. Cả hai game phải có chiến đấu và tổng phần thưởng tăng sau warmup; phép kiểm tra này không đòi mỗi nhân vật đều nhận được một phần thưởng riêng. Không được có OOM trong toàn bộ vòng đời fixture.

Sau lượt đo, cả hai tiến trình phải dừng sạch và khởi động lại. Mọi tài khoản phải đăng nhập bằng mật khẩu, nhận token mới rồi nạp lại nhân vật qua WebSocket native. Danh tính, tiến độ, tiền, túi và trang bị phải khớp dữ liệu đã lưu; kiểm tra này không tạo nhân vật thay thế hoặc gửi lệnh di chuyển/tấn công/tự động.

## Giới hạn của kết luận

Một lượt đạt chỉ là khối lượng công việc quan sát được trong thời lượng, binary và cấu hình ghi trong báo cáo. Nó không chứng minh trần CCU tuyệt đối, mọi hoạt động trong game, FPS trình duyệt/thiết bị, độ trễ Internet, reverse proxy/TLS, đỉnh sự kiện, tăng trưởng dữ liệu hoặc độ ổn định nhiều ngày. Những báo cáo lịch sử chạy từng game hoặc ngân sách 1792 MiB không thay thế lượt đồng thời 1536 MiB này.
