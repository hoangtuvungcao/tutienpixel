# Nguồn đồ nhiệm vụ từ quái

Backend quyết định rơi đồ khi quái tự nhiên thực sự bị hạ. Các helper trong
`src/systems/combat/quest_loot.rs` lấy điều kiện từ `Quest` và `Loot.rollKill`
ở `frontend/src/engine/02_items_skills_and_quests.js`; quái/vật phẩm lấy từ
catalog khởi tạo sạch của repo. Client không quyết định vật phẩm, số lượng,
kết quả giết hoặc bộ đếm nhiệm vụ.

## Những nguồn đã nối

- Yêu Quái Hạ Phẩm: khi nhiệm vụ bí tịch đã nhận nhưng chưa hoàn tất và chưa
  có Mảnh Bí Tịch Hạ, thử tỷ lệ public 80% trước. Nếu không rơi mảnh mới thử
  Yêu Cốt bằng tỷ lệ riêng. Một lần chọn chỉ cho một trong hai loại; điều kiện
  bí tịch dùng cờ nhiệm vụ, không tự thêm giới hạn cảnh giới/bản đồ/chặng.
- Bạch Hổ Tuyết: Nanh Hổ chắc chắn theo luật public.
- Xích Nhãn Ngưu: Ngưu Sừng; Độc Đằng Yêu: Độc Dịch; Dược Linh Thú:
  Linh Thủy. Tên vật phẩm và nguồn có trong client; các tỷ lệ riêng không có.
- Thạch Giáp Yêu: đúng một Thạch Giáp Tinh Hạch nếu đã nhận hang động,
  chưa lấy rương và chưa có khóa. Đây là đảm bảo tiến trình, không nhân lên
  theo hệ số rơi đồ và không tự thêm điều kiện bản đồ.
- Ba Hắc Y Tà Tu: mảnh giấy đúng `ENEMY_DEFS[kind].manhGiay`, chỉ ở chặng
  `HacThi.GD.AM_HIEU`, sau khi gặp Ăn Mày Gù, chưa đọc mật hiệu và chưa có
  mảnh tương ứng. Mỗi mảnh đảm bảo một đơn vị, không nhân hệ số.
- Quái có `ore: true` trong catalog: có thể cho một Huyền Thiết Khoáng mỗi
  lần rơi cơ sở thành công. Cờ này không phải số lượng khoáng.

## Tỷ lệ bí mật và chính sách local

Client public gọi nhưng không công bố các tỷ lệ `YEU_COT_DROP_RATE`,
`NGUU_SUNG_CHANCE`, `MATERIAL_DROP_CHANCE` và `ORE[kind]`. Backend ưu tiên
giá trị hợp lệ trong `game_data.LootRates`; nếu thiếu thì dùng cùng khóa ở
`game_data.LocalRules.questLoot`. Giá trị phải hữu hạn trong [0,1]. Mặc định
local cho những tỷ lệ riêng này là **0,5**, không phải tỷ lệ đã khôi phục từ
server public. Định nghĩa chính xác tên khóa cho Yêu Cốt nằm trong helper;
không đổi tỷ lệ public 0,8 của mảnh bí tịch bằng khóa private.

Hệ số cấu hình rơi đồ áp dụng cho nguyên liệu thông thường, không áp dụng
cho các khóa/mảnh mật hiệu đảm bảo nói trên. Kỳ vọng nguyên liệu được tách
thành phần nguyên chắc chắn và phần lẻ dùng RNG server; lượng tối đa một
roll là 1.000. Riêng Yêu Quái Hạ Phẩm giữ thứ tự chọn loại độc quyền trước,
rồi mới nhân lượng của loại đã chọn. Hệ số không hợp lệ hoặc không dương
không sinh nguyên liệu ngẫu nhiên; không làm tắt khóa đảm bảo tiến trình.

## Sở hữu, giao dịch và khởi động lại

Đồ dùng thực thể loot thật với chủ sở hữu, vị trí, hạn nhặt và kiểm tra nhặt
của server. Trong cùng một phòng, đồ nhiệm vụ độc nhất chưa nhặt nhưng còn
hạn được tính là đang sở hữu khi xét lần rơi tiếp theo; mảnh bí tịch đã rơi
không tiếp tục chặn nhánh Yêu Cốt. Loot của người khác hoặc đã hết hạn không
chặn người chơi này. Khi nhặt, server kiểm tra lại điều kiện nhiệm vụ và túi
hiện tại của cả năm loại khóa/mảnh: đổi khu rồi quay lại không thể cộng thêm
bản thứ hai. Một chồng đồ nhiệm vụ lớn chỉ cho nhận một món đang thiếu;
phần còn lại giữ nguyên chủ sở hữu và hạn nhặt. Loot thường vẫn nhận đủ
chồng theo quy tắc hiện có.

Cùng một bản nháp chiến đấu chứa HP/chết của quái, EXP/tiền, tiến trình và
loot. Ghi lỗi không công bố kết quả hoặc để lại phần thưởng nửa chừng.
Nhặt đồ dùng giao dịch inventory hiện có; vật phẩm sau nhặt được lưu cùng
nhân vật và tồn tại sau khởi động lại. Loot chưa nhặt vẫn là trạng thái phòng
tạm thời, không có tuyên bố khôi phục toàn bộ đồ dưới đất sau process crash.

Kiểm thử gồm điều kiện nguồn/catalog, biên tỷ lệ và RNG, loại trừ quái dựng
cho sự kiện, lỗi lưu/thử lại, chủ sở hữu loot, chống lặp khóa trước khi nhặt,
nhặt thật và đọc lại tài khoản sau khởi động.
