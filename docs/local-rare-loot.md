# Đồ hiếm boss tự nhiên

`src/systems/combat/public_rare_loot.rs` bổ sung các nhánh còn thiếu trong
`Loot.rollKill`, module 25 của
`frontend/src/engine/02_items_skills_and_quests.js`. Danh sách pháp bảo lấy
từ `PhapBao.SHOP`/`rollDrop` ở module 30. Helper chỉ lập kế hoạch đồ rơi:
không cộng túi, sửa tài khoản, phát gói tin hoặc tự ghi dữ liệu.

## Tỷ lệ có thật trong client

| Boss | Nhánh | Tỷ lệ mỗi lượt cơ sở |
| --- | --- | --- |
| Thần Thú Xích Long | Hoàng Lân Giáp, nếu không thì Xích Long Huyết | Tỷ lệ giáp riêng; máu chiếm khoảng kế tiếp dài 0,2 trên cùng một số ngẫu nhiên |
| Thần Thú Xích Long | Một pháp bảo | 0,005 |
| Linh Hổ Trấn Sơn | Một pháp bảo | 0,01 |
| Song Dực Ma Báo | Quần Đùi | 0,05 |
| Song Dực Ma Báo | Một trong Tuyết Sơn Kiếm Y, Man Hổ Tử Y, Thần Kiếm Y | 0,05; chọn đều ba món |
| Song Dực Ma Báo | Thanh Tâm Y | 0,01 |
| Song Dực Ma Báo | Phi Long Tại Thiên; Cửu U Ma Trảo | Mỗi bí tịch 0,02 |
| Song Dực Ma Báo | Ma Hồn Phệ; Kim Quang Cự Kiếm | Mỗi bí tịch 0,1 |
| Song Dực Ma Báo | Lôi Thương Quán Địa | 0,01 |
| Song Dực Ma Báo | Nguyệt Quang; Ngũ Sắc Thần Chưởng; Ngũ Lôi Thương Vũ; Huyết Nguyệt Âm Thực; Âm Huyết Ma Chưởng; Ngũ Hỏa Thương Vũ | Mỗi bí tịch 0,005 |

Giáp và máu Xích Long là hai kết quả loại trừ nhau; không thử hai lần riêng.
Các nhánh pháp bảo, quần áo, bí tịch và vũ khí khác độc lập. Một lượt boss
có thể rơi nhiều món. Các tỷ lệ số nói trên không bị khóa private ghi đè.

Pháp bảo chọn đều từ 14 ID của module 30 sau khi lọc catalog và giới tính
nhân vật. Adapter giết boss dùng `drops_for_gender` với giới tính xác thực
của người hạ boss. Hàm `drops` giữ API mặc định theo thứ tự public:
`Progress.gender`, `DEFAULT_CHARACTER.gender`, rồi `male`. Không lọc cảnh
giới vì public `rollDrop` cũng không lọc cảnh giới. Nếu không còn lựa chọn,
giữ fallback ID nam/nữ của client nhưng vẫn phải có trong catalog.

## Tỷ lệ riêng và mặc định local

Thứ tự tra cứu: `game_data.LootRates[KEY]`, sau đó
`game_data.LocalRules.bossLoot[KEY]`. Chỉ nhận số hữu hạn trong [0,1]; giá
trị 0 tắt rõ ràng. Nếu thiếu hoặc sai kiểu, dùng mặc định local dưới đây.
Các số này **không phải tỷ lệ đã khôi phục từ máy chủ public**.

| Khóa private | Mặc định local |
| --- | --- |
| `XICH_LONG_GIAP_CHANCE` | 0,01 |
| `LINH_HO_HAC_THO_CHANCE` | 0,001 |
| `MA_BAO_HOANG_LOI_THUONG_CHANCE` | 0,001 |
| `MA_BAO_BANG_LINH_KIEM_CHANCE` | 0,001 |
| `MA_BAO_HAC_VU_CHANCE` | 0,001 |
| `NHEN_HOA_KIM_THUONG_CHANCE` | 0,001 |
| `NHEN_HOANG_LOI_THUONG_CHANCE` | 0,001 |
| `NHEN_BANG_LINH_KIEM_CHANCE` | 0,001 |
| `NHEN_THANH_TIEU_CHANCE` | 0,001 |
| `NHEN_HAC_VU_CHANCE` | 0,001 |

Nhện Bạch Ngọc có năm lượt độc lập cho Hỏa Kim Thương, Hoàng Lôi Thương,
Băng Linh Kiếm, Thanh Tiêu Ngọc Cầm, Hắc Vụ Ma Phiên. Hắc Thố của Linh Hổ
và ba vũ khí Ma Báo dùng đúng các khóa public nêu trên.

Nhánh vũ khí Nhện còn đi qua `ChinhDao.choRoi`: adapter kiểm tra `SAP_CO`
và các dòng đạo đã đăng ký nhưng chưa mở bằng cấu hình server, sau khi giữ
nguyên năm lượt RNG cơ sở. Không áp điều kiện riêng này sang các nhánh boss
khác mà public không gọi nó.

## Phạm vi và lưu dữ liệu

Chỉ boss tự nhiên mới được lập các phần thưởng này. Boss dựng cho sự kiện,
đấu tập hoặc bản sao không được nhân đồ hiếm qua nhánh này. Không tạo ID
mới, không sửa catalog, không thay core, máu yêu thú, Tam Yêu Linh Bội,
rương chốt hạ, vật liệu nhiệm vụ/biến dị, tiền hoặc quà xếp hạng/đóng góp.
Các nhánh `ROI_DONG` còn có điều kiện mở dòng đạo trong public được tách
khỏi planner hữu hạn này; không bật mọi dòng đạo bằng suy đoán.

Hệ số cấu hình áp dụng **sau khi chọn kết quả cơ sở**: phần nguyên thành
số lượng chắc chắn, phần lẻ dùng thêm RNG server; mỗi ID tối đa 1.000 món.
Đây là chính sách nhân lượng local để giữ nhánh giáp/máu loại trừ nhau và
thứ tự roll cơ sở; không tuyên bố là công thức nhân hệ số của public.
Hệ số không hữu hạn/không dương không tạo đồ. Không đọc kết quả rơi hay
số ngẫu nhiên từ gói lệnh client. Danh sách chỉ nhận ID catalog hợp lệ;
thiếu một bộ áo không khiến lựa chọn đó được quay lại thành áo khác.

Death adapter đưa kế hoạch vào cùng `CombatDraft` với HP/chết, EXP và tiến
trình. Nó dùng ground loot thật, chủ sở hữu, vị trí, hạn nhặt và cơ chế nhặt
hiện có. Ghi tài khoản thất bại không công bố loot hoặc gói tin; thử lại đi
qua ranh giới giao dịch hiện có. Loot chưa nhặt vẫn là trạng thái phòng tạm,
không có tuyên bố phục hồi mọi vật phẩm dưới đất sau process crash.
