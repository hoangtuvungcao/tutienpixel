# Pixel — lĩnh ngộ và chọn bí pháp bị động, ngày 27/11/2026

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

Báo cáo này phân biệt phần dữ liệu/giao thức và luật runtime đã triển khai với phần còn thiếu quy tắc công khai. Không phải xác nhận toàn bộ hệ bị động hoặc hai game đạt 100% như bản public.

## Đã triển khai

- `cultivation::book_is_learned` đọc cả giá trị số `flags.linhNgo[book] = 1` của public và marker cũ `flags.learned_{book} = true`. Chuỗi, boolean trong `linhNgo` hoặc số khác 1 không được coi là đã lĩnh ngộ.
- `bitich.linhNgo` ghi cả hai marker, giữ danh sách `learnedSkills` tương thích và chỉ tiêu một sách khi học mới. Học lại bị từ chối trước tiêu hao. Các cổng chọn chiêu, thi triển, đột phá chiêu, sở hữu bí pháp bị động, hoàn tiền trùng gacha, ưu tiên sách còn thiếu trong hộp và điều kiện hết sách gacha dùng cùng quyết định canonical/legacy.
- `normalize_learned_books(&AppState, &mut Value) -> bool` bổ sung marker public cho sách đã có bằng chứng server cũ. Chỉ nhận sách loại `bi_tich` được catalog `Skills_DEFS`/`Skills_PASSIVES` xác nhận, marker legacy boolean `true`, alias `legacyBook` đã khai báo hoặc ID trong `learnedSkills` khớp catalog. Lôi Chưởng được xử lý riêng vì không có dòng `Skills_DEFS`. Không suy ra đã học chỉ vì đang có sách trong túi; không chuyển ID không biết thành quyền sở hữu. Hàm không tiêu vật phẩm, không xóa marker cũ hoặc dữ liệu không liên quan và gọi lại không tạo thay đổi.
- Luồng spawn gọi normalizer sau khi khôi phục runtime trước đó và trước khi gửi trạng thái khởi tạo; thay đổi được đưa vào checkpoint tài khoản. Root đã thêm kiểm thử WebSocket cho tài khoản legacy.
- `skill.biDong` ghi đúng mảng public `flags.bi_dong_chon`, trả `list` trong kết quả, giới hạn **5** bí pháp, dùng đúng thứ tự public gồm 14 ID. Khi chưa có mảng lựa chọn, `equipped_passive_skills` lấy tối đa năm bí pháp hợp lệ đầu tiên; mảng explicit được lọc ID lạ, trùng, chưa sở hữu hoặc chưa đủ cảnh giới. Mảng rỗng là chủ ý không trang bị.
- Điều kiện trang bị khớp `Inventory.owns`: có sách trong túi **hoặc** đã lĩnh ngộ, sau đó kiểm tra `requireRealm`. `on` nhận boolean hoặc số 0/1; `false` và 0 tháo đúng bí pháp. Có thể tháo sau khi bán sách chưa học hoặc mất điều kiện cảnh giới. Yêu cầu lỗi không đổi save. Marker `passive_{id}` cũ vẫn được ghi để giữ tương thích, nhưng mảng public là lựa chọn canonical.

## Runtime đã tích hợp

`combat::passives` đọc đúng lựa chọn canonical qua `equipped_passive_skills`, kiểm tra sở hữu/cảnh giới, loại trạng thái gục và khán giả. Runtime do server giữ tại `save.svCombatStatus.passiveRuntime`, gắn `map_epoch`; đổi epoch vô hiệu hóa dữ liệu cũ, gục xóa cùng các trạng thái chiến đấu. Tick định kỳ không cộng dồn tài nguyên sau khoảng ngắt vòng lặp hoặc thời gian chạy lùi.

- **Kim Quang Cháo, Mộc Xuân:** chỉ tiêu SP và đặt cooldown khi còn sát thương xuyên qua khiên/giáp vào HP. Ưu tiên Kim Quang trước Mộc Xuân như public, không theo thứ tự người chơi chọn. Mộc Xuân hồi sau khi trừ HP nhưng trước xét gục; chịu hệ số vết thương. Đòn bất tử hoặc chỉ mất giáp không tiêu tài nguyên bị động phòng thủ.
- **Hộ Tâm, Ma Khí Hộ Thể:** giảm trước Nhập Định, giáp biến hình, lá chắn và BP. Hộ Tâm dùng đúng ngưỡng, thời gian và cooldown catalog. Ma Khí chỉ nhận đòn nặng trực tiếp; đường DOT truyền `over_time = true` nên không kích hoạt, gia hạn hoặc tiêu Ma Khí. Các nguồn sát thương người chơi trong combat và Chấn của Phong Địa đã gọi API có `state`.
- **Tụ Linh, Thổ Thuẫn:** tick người chơi thật áp dụng hồi MP mỗi năm giây, khiên sau hai giây đứng yên, SP/cooldown catalog. Không tiêu SP khi MP đầy hoặc thay một khiên đang sống mạnh hơn. Vị trí và thời gian lấy từ server.
- **Kiếm Ý Sơ Thành:** đòn kiếm thứ tư thực có mục tiêu hợp lệ được tăng sát thương và tiêu SP, có cửa sổ ba giây; đánh hụt hoặc đổi sang vũ khí không phải kiếm xóa chuỗi. Mục tiêu PvP bất tử không tiêu proc. **Mộc Sinh:** nhánh xác nhận hạ quái thật hồi cho người hạ đúng một lần; đánh xác không hồi, vật thể đoàn xe/bia được xử lý trước nhánh thưởng quái.
- **Băng Tâm:** giảm thời gian `slow`, `root`, `stun`, `freeze`, `fear`, `me`, `ngu`, `cam_an` sau kiểm tra xác suất và miễn nhiễm, giữ đúng SP/cooldown. Danh sách tám loại dựa trên hàm public thật, gồm `applyFreeze` gọi qua `applyStun`; không chỉ dựa vào ba loại trong tooltip.
- **Tĩnh Tâm:** lần thi triển thành công sau bốn giây không ra chiêu áp dụng giảm MP/SP và thêm phí bị động; nếu lựa chọn giảm giá không đủ tài nguyên thì thử đúng giá gốc như public. Yêu cầu mục tiêu/range/epoch/cooldown lỗi không tiêu tài nguyên và không xóa thời gian chờ. Giá gốc nay dùng đúng `Skills.giaChieu`: 13 chiêu `SO_CAP` và Lôi Chưởng giữ giá catalog; chiêu khác nhân **1,2**, làm tròn riêng MP/SP, rồi mới áp dụng Tĩnh Tâm.

Đó là mười luật bị động có đủ dữ liệu runtime công khai đã được nối vào gameplay. Hai phần khác có mức hoàn thành riêng: **Phong Hành Bộ** tăng 5% tốc độ chạy trên mặt đất trong cả bộ kiểm tra di chuyển WebSocket và helper chiến đấu, nhưng chưa có hồi khi né; **Hỏa Mạch** đã có hook sao chép hiệu ứng cháy khi thi triển và kéo dài đúng phần burn, nhưng catalog gốc `chance = 0` được giữ nguyên. Không tự đặt tỷ lệ proc khác để tuyên bố hiệu ứng đã hoạt động như máy chủ public.

Các API cũ không nhận `state` được giữ để tương thích các kiểm thử/điểm gọi cũ; đường production trong combat dùng `damage_player_with_passives`, `apply_status_with_passives` và bộ kiểm tra di chuyển dùng `movement_multiplier_with_passives`. FX bị động `act k:bi_dong` gửi ngay một lần cho người kích hoạt, rồi phát cùng packet một lần cho từng người còn lại trong phòng đang khóa, gồm người quan sát. Bộ đệm FX chỉ tồn tại trên stack của lần xử lý; không ghi vào save, không phát sang khu khác và không phát lại ở tick kế. Các đường sát thương, khống chế, thi triển thành công, tick định kỳ, chuỗi kiếm và hạ quái đều dùng đường phát này; nhánh trả sớm Nhập Định hoặc gục vẫn phát đúng sự kiện đã xác nhận.

Luật đánh thức `ngu` đã nối vào cùng đường sát thương: đòn dương sau giảm sát thương đánh thức trước Nhập Định, giáp biến hình, lá chắn và BP. DOT cháy/thương tổn đi qua đường này nên cũng đánh thức khi sát thương bị khiên hấp thụ hết; đòn 0 hoặc bị chặn bởi bất tử không đánh thức. Server lưu ngủ và choáng riêng, nên chỉ gỡ ngủ và giữ nguyên choáng độc lập. Nguồn là `Player.takeDamage`/`Player.danhThuc` trong `07_cutscenes_and_dao_animations.js:31924,32133–32143`, cùng các caller DOT `31838,31856`; không suy rộng thay đổi này thành hoàn chỉnh mọi tương tác khống chế hoặc mọi loại DOT.

## Kiểm chứng có phạm vi

Các kiểm thử đã được bổ sung trong `cultivation.rs` cho migration canonical/legacy/alias, Lôi Chưởng, bảo toàn ID lạ và dữ liệu không liên quan, idempotency, không suy ra học từ sách trong túi, lựa chọn mặc định và explicit, cap 5, lọc trùng/khóa/chưa sở hữu, cổng cảnh giới, boolean false/0, yêu cầu lỗi và tháo sau mất điều kiện. Kiểm thử chiến đấu canonical-only thi triển Hỏa Cầu qua handler thật đã được bổ sung ở `combat.rs`; kiểm thử gacha trùng và học lại kiểm tra cả tiêu hao.

Có **21** kiểm thử `passive_runtime_*` trong `combat/passives.rs`, bao phủ BP trước HP/ưu tiên phòng thủ, vết thương và hồi trước gục, bất tử, Ma Khí không nhận DOT, Hộ Tâm, Băng Tâm tám loại/miễn nhiễm/SP/cooldown, Tụ Linh không hồi khi đầy/thiếu SP/đổi epoch/khoảng ngắt, Thổ Thuẫn đứng yên/khiên mạnh hơn, Tĩnh Tâm fallback và handler thi triển lỗi/thành công, giá 1,2 trước giảm giá và các ngoại lệ sơ cấp, chuỗi Kiếm Ý, Hỏa Mạch giữ tỷ lệ 0 và fixture catalog tin cậy, tốc độ chạy/cổng cảnh giới/trang bị, Mộc Sinh hạ quái một lần và đường tick DOT thật. Bảy kiểm thử mới gồm năm ca FX người cùng phòng (sát thương/khống chế/cách ly khu, gục và Nhập Định, sáu đường thi triển thật và yêu cầu lặp lỗi, tick định kỳ, Kiếm Ý/Mộc Sinh qua handler đánh thật) và hai ca đánh thức ngủ (đòn trực tiếp/0/bất tử/khiên/Nhập Định và tick cháy/thương tổn thật, giữ choáng độc lập).

Đã rustfmt phần thay đổi. Review độc lập phát hiện thiếu phụ phí chiêu trung cấp và Băng Tâm ngoài ba loại tooltip; cả hai đã được sửa theo hàm public trước khi gửi root kiểm thử. Agent phụ trách không chạy Cargo. Root đã chạy `RUST_TEST_THREADS=4 make test`, gồm 300/300 Rust Pixel và đủ 21 regression runtime, migration và kiểm thử WebSocket liên quan. Kết quả/log của lượt chốt hiện tại được ghi trong [verification](../VERIFICATION_2026-11-27.md).

## Runtime còn thiếu hoặc thiếu quy tắc gốc

| Phần chưa hoàn chỉnh | Bằng chứng và điều kiện cần giữ |
| --- | --- |
| Cát Tường Hộ Giáp, Thảo Dược Hồi Xuân | Catalog có `sp:4`, `cooldown:10`, `range:8`, `maxTargets:5`, lần lượt BP `pct:0.12/below:0.95` và HP `pct:0.08/below:0.9`. `02_items_skills_and_quests.js:2286–2290` chỉ định nghĩa `hoTroIds/San/Kich/Can/Luong/Fx`; tìm toàn bộ JS frontend không thấy caller chọn mục tiêu, đổi đơn vị `range`, hoặc truyền hệ số đối số thứ ba của `hoTroLuong`. Không suy đoán 8 pixel hay 8 ô, cách giảm hiệu quả nhiều mục tiêu hoặc thứ tự chọn người. Khi có luật gốc phải dùng quan hệ đồng minh theo phòng/giải đấu/Chiến Bảng/Phong Địa và hệ số hồi HP vết thương. |
| Phong Hành Bộ — hồi khi né | `07_cutscenes_and_dao_animations.js:33388–33389` chỉ rõ sự kiện: khi hết giai đoạn telegraph của đòn tiếp xúc quái, người chơi còn sống, khoảng cách `u <= s < 3*u`, gọi `Player.onDodge` → `Skills.phongHanhNe` (`32111`). AI server hiện đánh tức thời khi đủ khoảng cách; chưa có giai đoạn telegraph tương đương để xác nhận né. Không coi hết hạn đạn hoặc mất mục tiêu là né thành công. |
| Hỏa Mạch — tỷ lệ thực | Hook và phí/duration đã có, nhưng `data/game_data.json` công khai cho `chance:0`; không có bằng chứng tỷ lệ runtime khác. Fixture xác suất 1 chỉ dùng trong kiểm thử, không thay catalog live. |

## Nguồn đối chiếu trong workspace

Đã đọc lại `https://tutienpixel.online/vu-khi-bi-tich-moi` ngày 27/11. Bài xác nhận hai passive hỗ trợ tốn 4 SP, cooldown 10 giây, tối đa 5 người, BP 12%/HP 8%; không cho đơn vị `range:8`, thứ tự chọn người hoặc tham số giảm hiệu quả nhiều đích. Vì vậy chưa có căn cứ tự chọn 8 pixel/8 ô. Đoạn lịch Sỹ Sách cũ ở bài này không thay module #74 và hướng dẫn chuyên biệt.

- `frontend/src/engine/02_items_skills_and_quests.js`: `Inventory.owns`, `Inventory.daLinhNgo`, `Skills.PASSIVE_FLAG`, `PASSIVE_MAX`, `PASSIVE_ORDER`, `knownPassive`, `passiveList`, `setPassiveEquipped` và các hàm hiệu ứng bị động.
- `frontend/src/engine/07_cutscenes_and_dao_animations.js`: bind intent `skill.biDong`, `spellCost`, `triggerHealthDefense` và callback né.
- `data/game_data.json`: `Skills_DEFS`, `Skills_PASSIVES`, catalog item và các điều kiện public đã lưu.
- `src/systems/cultivation.rs`, `src/systems/combat.rs`, `src/systems/combat/effects.rs`, `src/systems/combat/passives.rs`, `src/systems/inventory.rs`, `src/systems/inventory_boxes.rs`, `src/ws.rs`: các helper, cổng lệnh, đường runtime và kiểm thử được nêu trên.
