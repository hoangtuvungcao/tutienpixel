# Pixel formation: ranh giới persistence — 27/11/2026

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

## Sửa lỗi tài nguyên và ACK trước commit

`formation.rs` không còn sửa account trực tiếp rồi gọi `save_accounts()`
nuốt lỗi sau khi phát `state`/`you`/`active` hoặc `update`.

Helper mới `AppState::transact_player_state` trong `market_persistence.rs`
dùng redo journal hiện có và `account_save_lock`. Closure chỉ được đổi
đúng OnlinePlayer, không đổi market/sects và không gửi packet; không lấy
market_lock khi đang giữ room. Helper recover journal cũ trước closure,
require account thật, snapshot toàn OnlinePlayer và cập nhật save runtime
cùng vị trí/appearance của account sau publication. Khi chưa publish,
mọi lỗi rollback cả save, MP/HP/SP/BP, cooldown, lastCombat, state_q, vị
trí cùng toàn bộ runtime; credential/token đang xoay của AccountRecord
không bị phục hồi từ snapshot cũ. PostgreSQL bị từ chối trước closure.

Lỗi typed phân biệt `published`: journal đã rename nhưng directory fsync
cùng lần thử lại đều lỗi thì giữ canonical mutation và receipt. Journal
đã sync là commit record; lỗi materialize snapshot sau đó được log và
các writer tiếp theo phải recover trước khi tiếp tục.

## Activation và receipt

Begin lưu receipt `flags.formation_requests[requestId]` gồm intent public
đầy đủ, formationId, map/khu/epoch. Không tin map/item/cost do client tự
thêm. Receipt và payment (stones/item nếu có, MP, combat clock, cooldown)
nằm trong cùng journal. ACK active đọc requestId từ intent đã lưu trên
server, cho phép frontend ghép đúng yêu cầu đã hoàn thành.

Fresh begin resolve journal trước preflight, rồi commit trước mọi packet
state/you/active. Replay có receipt phải khớp intent; chỉ replay field còn
tồn tại cùng context. Không dựng lại field đã mất do crash/map change từ
receipt cũ, không thu tiền lần hai; trả deny `already_applied` kèm
`applied:true,retryable:false`. Request trùng ID nhưng khác intent bị từ
chối. Spent request IDs không bị TTL eviction; hiện chưa có compaction cho
lịch sử receipt. Điều này tránh cho request trễ trở thành payment mới.

Khi durability chưa rõ, trả đúng packet:

```
{op:"formation", act:"deny", requestId, why:"persistence_pending",
 applied:true|false, pending:true, retryable:true, protocol, ep}
```

Nếu đã applied thì phát canonical player state và you trước packet pending.
Recovery lỗi trước closure nhưng đã có matching receipt vẫn báo applied.
Field đã publish đang pending được giữ để chặn owner_busy; field bị pause,
không phát active, không có trong state snapshot, không chặn đường đạn,
không target/damage core và không chạy hồi/nổ/tấn công. Recover thành công
mới tiếp tục field gốc với expiry/cursor gốc; không tái trừ activation.
Resume tăng cả room revision lẫn entity revision, vượt tombstone mà client
tạo khi nhận snapshot ẩn field. Replay begin chỉ tự resume pending activation;
pending upkeep vẫn pause đến khi tick commit debit/cursor còn thiếu.

## Upkeep và kết thúc

Upkeep tính payment trên bản kế hoạch, commit debit cùng cursor
`flags.formation_upkeep[formationId]` trước update/budgetSpent. Khi chưa
publish, full player rollback và cursor room giữ nguyên. Khi đã publish,
giữ debit và advance cursor ngay để retry không charge lại. Cả hai trạng
thái lỗi đều pause field; snapshot ẩn field và queued impact của field bị
hủy để không có hit miễn phí trong thời gian chờ. Tick recover trước khi
resume/charge tiếp.

Kết thúc luôn loại field khỏi room. Cooldown sớm được checkpoint trước
packet balance/state. Khi chưa publish, rollback giữ cooldown bảo thủ từ
activation ban đầu (expiry + cooldown), nên lỗi không cấp reactivation
sớm; không gửi balance thành công giả. Khi đã publish, giữ cooldown mới
và trả pending. Không đổi catalog rates/costs/duration/effect formulas.

## Kiểm chứng và giới hạn

Thêm tám regression: bốn trong formation.rs (durable receipt khi mất
field/đổi intent, auth fail, upkeep pause/retry + end cooldown failure,
pending field không walls/core/effects) và bốn trong market_persistence.rs
(full runtime rollback sau rename failure, published fsync + prior journal
recovery failure, auth/SQL refusal, activation/upkeep fault integration).
Fault tests dùng TLS current-thread, tài khoản và data tạm; fixtures cũ
được sửa để đăng ký account thật thay vì bỏ qua authentication.

`rustfmt` scoped/check đã đạt. Agent không chạy Cargo theo điều phối root.
Root đã chạy `RUST_TEST_THREADS=4 make test`: suite Pixel 300/300 Rust đạt,
bao gồm tám regression mới, các ca trận pháp cũ và test WebSocket thật
bên dưới. Browser smoke kiểm tra khởi động toàn game, không thay thế
việc kiểm chứng mọi tổ hợp trận pháp trên giao diện.

Root đã bổ sung test WebSocket thật: từ chối epoch cũ, begin/replay chỉ trừ
ba Linh Thạch và mười MP đúng một lần, giữ vật phẩm reusable, xác nhận disk,
dọn field khi ngắt socket và khôi phục đúng MP/cooldown sau reconnect. Gateway
giữ requestId qua timeout/pending/send failure trong cùng account, socket,
map và epoch; không tự retry. Active xác nhận đúng owner/request hoặc deny
dứt khoát mới giải phóng intent. Mười một test Node động kiểm tra những nhánh này,
placement/budget chuẩn hóa, ACK cũ không xóa intent mới, đổi scope và reducer
thật ẩn field pending rồi nhận lại entity có revision mới, không phục sinh
field đã end từ packet trễ. ACK active cũ bị reducer từ chối chỉ được xác
nhận transport nếu entity canonical đang có cùng owner/defId và revision
không cũ hơn packet; không phát lại UI/FX hay dựng lại entity đã tombstone.
Ba ca dispatcher/reducer thật có thêm 12 trường hợp không được xác nhận
sai. Thứ tự packet gây tình huống này được dựng trong VM; chưa chứng minh
đã xảy ra ở server live. Không tuyên bố transport receipt sống qua socket
mới; durable server receipt là lớp chống chi lại yêu cầu đã tiêu. Kết quả
toàn bộ nằm trong [verification](../VERIFICATION_2026-11-27.md).

Không có exactly-once **live field** qua server crash: receipt/payment và
cooldown bền, field room không restore. Một request mới có chủ ý sau khi
recover vẫn theo cooldown và eligibility hiện tại. Lịch sử request/cursor
chưa compact; snapshot toàn accounts/market mỗi transaction có chi phí I/O
cần đo tải. Không có kiểm chứng PostgreSQL transaction hoặc production load.
