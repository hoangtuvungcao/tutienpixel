/**
 * Tu Tiên Pixel Online — Clean Modular Game Engine
 * File: 01_core_config_and_realms.js
 * Description: Core Configuration, Realms, Palette, Pixel, BMFont & Asset Manifest
 */

window.__ns_ = window.__ns_ || {};
var __ns_ = window.__ns_;
var __loi_ = window.__loi_ || function (err) { console.error("[TuTienEngine Error]", err); };
window.__loi_ = __loi_;

try {
// ============================================================================
// Module #1: CONFIG, USE_EXTERNAL_ASSETS, PATHS, LINH_CAN_KHAC
// ============================================================================
__ns_ = __ns_ || {}, function (n) {
    "use strict";
    var a = "so_kin";
    n.CONFIG = { NAME: "Tu Tiên 2D", VERSION: "1.0.0-phase1", TILE: 32, CHAR_W: 32, CHAR_H: 64, GFX: 2, CHAR_ANCHOR_X: 16, CHAR_ANCHOR_Y: 62, CHAR_STRETCH_X: 1.1, CHAR_NECK_CUT: 23, SHEET_COLS: 36, SHEET_ROWS: 4, DIRS: ["down", "left", "right", "up"], ANIM: { idle: { cols: [6, 7], fps: 1.8 }, walk: { cols: [0, 1, 2, 3], fps: 8 }, attack: { cols: [4, 5], fps: 7 }, sit: { cols: [8, 9], fps: 1.1 }, seal: { cols: [10, 11], fps: 6 }, palm: { cols: [12, 13], fps: 7 }, gather: { cols: [14, 15], fps: 3.2 }, guard: { cols: [16, 17], fps: 6 }, cast: { cols: [18, 19], fps: 6 }, hurt: { cols: [20, 21], fps: 7 }, down: { cols: [22, 23], fps: 1 } }, ANIM_WALK_ACT: { seal: [[24, 25], [26, 27]], palm: [[28, 29], [30, 31]], attack: [[32, 33], [34, 35]] }, PLAYER: { SPEED: 68, RUN_MULT: 1.65, WALK_MULT: 1.485, HITBOX_W: 16, HITBOX_H: 12, ATTACK_TIME: .8, REACH: 26, ATTACK_ORIGIN: 14, SPELL_GAP: 1.2, CAST_MOVE_MULT: .6, CAST_RANGE_SLACK: 40, CAST_CD_GRACE: a }, THUNDER: { COOLDOWN: 5, CAST: .34, RANGE: 96, RADIUS: 30, COEF: a, MP_COST: 14, SP_COST: 6 }, CAMERA: { LERP: 7.5, SNAP_DIST: .4 }, RENDER: { TARGET_W: 440, TARGET_H: 260, MIN_ZOOM: 2, MAX_ZOOM: 6, SHORT_SCREEN_H: 480, SHORT_MIN_ZOOM: 1, MAX_BACKING: 4096, VIEW_SCALES: [{ id: "can", name: "Cận", step: 1 }, { id: "vua", name: "Vừa", step: 0 }, { id: "rong", name: "Rộng", step: -1 }, { id: "rat_rong", name: "Rất rộng", step: -2 }], VIEW_SCALE_DEFAULT: "rong" }, MEDITATE: { MP_PER_SEC: a, HP_PER_SEC: a, SP_PER_SEC: a, BP_PER_SEC: a, EXP_PER_SEC: a, MOTE_EVERY: .22, PVP_INTERRUPT_SEC: 2 }, RESOURCES: { SP_PER_SEC: a, BP_REGEN_DELAY: a }, DOWNED: { PANEL_DELAY: 1.2, AUTO_HOME: 60, HOME_MAP: "tan_vien", HOME_HP: .6, ONSPOT_HP: .35, REVIVE_INVULN: 3, MAX_REVIVES: 3, ONSPOT_MIN: a, BLOOD_EVERY: 1.7 }, DUEL: { INVITE_RANGE: 160, INVITE_TIME: 20, LEASH: 640, LEASH_TIME: 8, DMG_SCALE: 1, RANGED_REACH_PVP: .6 }, INSPECT: { SP_COST: 5 }, PARTY: { MAX_MEMBERS: 6, INVITE_RANGE: 180, INVITE_TTL_MS: 3e4, INVITE_COOLDOWN_MS: 1500, VITAL_SYNC_MS: 250 }, DO_SAT: { PK_TU_DO_MAPS: ["dong_mach_ngam"], LINH_THACH: 2e3, DURATION: 180, REFRESH: 60, SAFE_MAPS: ["dai_hoi_cho", "dai_hoi_dau", "dai_hoi_doi", "chien_bang_dai", "san_dau_vip", "tmc_cho", "chien_truong", "chien_truong_cho", "hac_thi", "tam_canh", "lam_lang", "van_can"] }, CO_CHIEN: { DOI_CD: 10, GIAO_CHIEN: 15 }, FLY: { SPEED_MULT: 1.9, HOVER: 10, RISE_TIME: .25, TRAIL_EVERY: .05, REALM_MIN: "luyen_khi_5" }, ASCEND: { TIME: 5, FLASH_AT: 3.2 }, KHU: { TOI_DA: 20, HOI_SEC: 5, TOI_DA_BOSS: 60, BOSS_DONG: ["song_duc_ma_bao"], TOI_DA_THUONG_DOI: 100, TOI_DA_THU_XONG: 100, BANG_NOI_PX: 48 }, PHAN_THAN: { MO: !0, BAN_DO: { long_uyen: "ttxl_1", thach_phong_thung_lung: "boss_linh_ho_tran_son", bai_da_hang_gio: "boss_nhen_bach_ngoc", mo_linh_thach: "boss_song_duc_ma_bao" }, MOI_MANH: 60, TO_DOI_VUOT: 10, SO_MANH: 8, MO_TRUOC_SEC: 180, DONG_SAU_SEC: 120, BAO_MS: 250, DOI_LO: 4, DOI_MS: 250, CHO_CONG_MS: 1500 }, GOP_Y: { TOI_THIEU: 5, TOI_DA: 500, NGHI_SEC: 60 }, TARGET: { RANGE: 150, REACH_PAD: 40, KEEP_PAD: 120, TAM_DANH_MAX: 260, TAP_RADIUS: 22, APPROACH_TIME: 8, COLOR: "#f7c822" }, ENEMY: { HIT_RADIUS: 26, HURT_TIME: .5, RESPAWN_SEC: 12, LEASH_RANGE: a, TELEGRAPH_TIME: a, FLINCH_TIME: .16, BOSS_PERSIST_SEC: a, BOSS_REGEN_DELAY: a, BOSS_REGEN_PCT: a, BOSS_DONG: { LOAI: ["than_thu_xich_long", "linh_ho_tran_son", "nhen_bach_ngoc", "song_duc_ma_bao", "giao_long"], RIENG: { than_thu_xich_long: { NHAN: a }, linh_ho_tran_son: { NHAN: a }, nhen_bach_ngoc: { NHAN: a }, song_duc_ma_bao: { NHAN: a }, giao_long: { N0: a, K: a, TRAN: a, NGUONG: a, NHAN: a } }, SU_KIEN: !0, N0: a, K: a, TRAN: a, DEM_GIAY: a, NGUONG: a, NHIP: a } }, PLOT_WET_VARIANT: 31, STORAGE_KEY: "pntt_character_v1", THEME_KEY: "pntt_world_theme_v1", PROGRESS_KEY: "pntt_progress_v1", DEBUG: !1 }, n.USE_EXTERNAL_ASSETS = !0, n.PATHS = { ROOT: "assets/", SPRITES: "assets/sprites/", TILES: "assets/tiles/", UI: "assets/ui/", AUDIO: "assets/audio/", BODY: { male: "assets/sprites/body/body_male_32x48.png", female: "assets/sprites/body/body_female_32x48.png" }, OUTFIT: { thanh_y: "assets/sprites/outfit/outfit_thanh_y_32x48.png", lam_y: "assets/sprites/outfit/outfit_lam_y_32x48.png", bach_y: "assets/sprites/outfit/outfit_bach_y_32x48.png", hac_y: "assets/sprites/outfit/outfit_hac_y_32x48.png", tu_quang_y: "assets/sprites/outfit/outfit_tu_quang_y_32x48.png", thanh_lam_dao_bao: "assets/sprites/outfit/outfit_thanh_lam_dao_bao_32x48.png", bach_nguyet_hong_lien: "assets/sprites/outfit/outfit_bach_nguyet_hong_lien_32x48.png", lan_thanh_y: "assets/sprites/outfit/outfit_lan_thanh_y_32x48.png", van_lo_lao_ma_bao: "assets/sprites/outfit/outfit_van_lo_lao_ma_bao_32x48.png", man_ho_tu_bao: "assets/sprites/outfit/outfit_man_ho_tu_bao_32x48.png", ma_vuong_bao: "assets/sprites/outfit/outfit_ma_vuong_bao_32x48.png", bach_kim_an_dien_bao: "assets/sprites/outfit/outfit_bach_kim_an_dien_bao_32x48.png", nam_y_bao: "assets/sprites/outfit/outfit_nam_y_bao_32x48.png", thien_luan_kiem_y: "assets/sprites/outfit/outfit_thien_luan_kiem_y_32x48.png", tuyet_son_kiem_y: "assets/sprites/outfit/outfit_tuyet_son_kiem_y_32x48.png", man_ho_tu_y: "assets/sprites/outfit/outfit_man_ho_tu_y_32x48.png", than_kiem_y: "assets/sprites/outfit/outfit_than_kiem_y_32x48.png", hoang_cuu_bao_y: "assets/sprites/outfit/outfit_hoang_cuu_bao_y_32x48.png", ta_tu_y: "assets/sprites/outfit/outfit_ta_tu_y_32x48.png", ta_tu_y_xanh: "assets/sprites/outfit/outfit_ta_tu_y_xanh_32x48.png", sat_luc_y: "assets/sprites/outfit/outfit_sat_luc_y_32x48.png", tan_mo_y: "assets/sprites/outfit/outfit_tan_mo_y_32x48.png", quy_lao_bao: "assets/sprites/outfit/outfit_quy_lao_bao_32x48.png", tri_vu_bao: "assets/sprites/outfit/outfit_tri_vu_bao_32x48.png", bich_diep_bao: "assets/sprites/outfit/outfit_bich_diep_bao_32x48.png", kim_ngan_tien_bao: "assets/sprites/outfit/outfit_kim_ngan_tien_bao_32x48.png", nguyen_dao_y: "assets/sprites/outfit/outfit_nguyen_dao_y_32x48.png", cung_khuyet_y: "assets/sprites/outfit/outfit_cung_khuyet_y_32x48.png", bach_loc_tien_bao: "assets/sprites/outfit/outfit_bach_loc_tien_bao_32x48.png", lung_hau_y: "assets/sprites/outfit/outfit_lung_hau_y_32x48.png", tu_giac_ma_bao: "assets/sprites/outfit/outfit_tu_giac_ma_bao_32x48.png", minh_cot_ma_bao: "assets/sprites/outfit/outfit_minh_cot_ma_bao_32x48.png", long_tuong_y: "assets/sprites/outfit/outfit_long_tuong_y_32x48.png", thanh_tam_y: "assets/sprites/outfit/outfit_thanh_tam_y_32x48.png", toc_truong_y: "assets/sprites/outfit/outfit_toc_truong_y_32x48.png" }, HAIR: { dao_dong: "assets/sprites/hair/hair_dao_dong_32x48.png", lang_tu: "assets/sprites/hair/hair_lang_tu_32x48.png", phong_tran: "assets/sprites/hair/hair_phong_tran_32x48.png", tien_tu: "assets/sprites/hair/hair_tien_tu_32x48.png", bach_nguyet_tram: "assets/sprites/hair/hair_bach_nguyet_tram_32x48.png", lan_thanh_toc: "assets/sprites/hair/hair_lan_thanh_toc_32x48.png", man_ho_tu_toc: "assets/sprites/hair/hair_man_ho_tu_toc_32x48.png", ma_vuong_toc: "assets/sprites/hair/hair_ma_vuong_toc_32x48.png", nam_y_toc: "assets/sprites/hair/hair_nam_y_toc_32x48.png", thien_luan_toc: "assets/sprites/hair/hair_thien_luan_toc_32x48.png", tuyet_son_toc: "assets/sprites/hair/hair_tuyet_son_toc_32x48.png", man_ho_tu_y_toc: "assets/sprites/hair/hair_man_ho_tu_y_toc_32x48.png", than_kiem_toc: "assets/sprites/hair/hair_than_kiem_toc_32x48.png", hoang_cuu_toc: "assets/sprites/hair/hair_hoang_cuu_toc_32x48.png", sat_luc_toc: "assets/sprites/hair/hair_sat_luc_toc_32x48.png", tan_mo_toc: "assets/sprites/hair/hair_tan_mo_toc_32x48.png", quy_lao_toc: "assets/sprites/hair/hair_quy_lao_toc_32x48.png", tri_vu_toc: "assets/sprites/hair/hair_tri_vu_toc_32x48.png", huyet_quan_toc: "assets/sprites/hair/hair_huyet_quan_toc_32x48.png", ngan_diep_toc: "assets/sprites/hair/hair_ngan_diep_toc_32x48.png", long_tuong_khan: "assets/sprites/hair/hair_long_tuong_khan_32x48.png", xich_diem_toc: "assets/sprites/hair/hair_xich_diem_toc_32x48.png", xich_diem_hong_ngoc_toc: "assets/sprites/hair/hair_xich_diem_hong_ngoc_toc_32x48.png" }, AURA: { none: null, qi_ring: "assets/sprites/aura/aura_qi_ring_32x48.png", qi_mote: "assets/sprites/aura/aura_qi_mote_32x48.png" }, TILESET: "assets/tiles/tileset_tanvien_32.png", OBJECTS: "assets/tiles/objects_tanvien.png" }, n.LINH_CAN_KHAC = { kim: ["moc", "phong"], moc: ["tho", "loi"], thuy: ["hoa", "quang"], hoa: ["kim", "bang"], tho: ["thuy", "quang"], loi: ["bang", "am"], bang: ["phong", "moc"], phong: ["hoa", "loi"], am: ["tho", "thuy"], quang: ["am", "kim"] }, n.LINH_CAN_KHAC_HE_SO = .03, n.LINH_CAN_KHAC_HON = .01, n.LINH_CAN_CHI_SO = { kim: { xuyenGiap: .042 }, moc: { hpMax: .014, hutHuyet: .004 }, thuy: { giamHoiChieu: .024, mpMax: .037 }, hoa: { uyLuc: .004, chayTile: .006 }, tho: { giamSatThuong: .008, bpMax: .015 }, loi: { biKich: "LOI_BAO_KICH_CHANCE", satThuongBaoKich: .065 }, bang: { khangKhongChe: .024, lamCham: .012 }, phong: { tocChay: .015, tocDanh: .019 }, am: { chemChet: .058, giamHoiMau: .12 }, quang: { tamDanh: .029, khienPct: .019 } }, n.LINH_CAN_LUAT = { baoKichGoc: 1.5, chemChetDuoi: .4, chayGiay: 2, chamGiay: 1.5, thamThuongGiay: 2.5, khienDuoi: .3, khienGiay: 5, khienHoi: 40 }, n.TAY_LINH_CAN_DAN = "tay_linh_can_dan", n.BACKGROUND_AURAS = { qi_ring: { fps: 8, alpha: .39, alphaTheoKy: [["truc_co_3", 1], ["truc_co_2", .7]], variants: [{ he: "kim", name: "Kim", mau: "#ffc040", path: "assets/sprites/aura/aura_he_kim.png", cols: 2, fw: 62, fh: 54, frames: 3 }, { he: "moc", name: "Mộc", mau: "#4cc23a", path: "assets/sprites/aura/aura_he_moc.png", cols: 2, fw: 57, fh: 56, frames: 3 }, { he: "thuy", name: "Thủy", mau: "#2f8cf0", path: "assets/sprites/aura/aura_he_thuy.png", cols: 2, fw: 62, fh: 54, frames: 3 }, { he: "hoa", name: "Hỏa", mau: "#ff5a1a", path: "assets/sprites/aura/aura_he_hoa.png", cols: 2, fw: 57, fh: 56, frames: 3 }, { he: "tho", name: "Thổ", mau: "#c8782a", path: "assets/sprites/aura/aura_he_tho.png", cols: 2, fw: 57, fh: 56, frames: 3 }, { he: "loi", name: "Lôi", mau: "#c8c8f4", path: "assets/sprites/aura/aura_he_loi.png", cols: 2, fw: 62, fh: 54, frames: 3 }, { he: "bang", name: "Băng", mau: "#7ee6ff", path: "assets/sprites/aura/aura_he_bang.png", cols: 2, fw: 62, fh: 54, frames: 3 }, { he: "phong", name: "Phong", mau: "#3ad8a8", path: "assets/sprites/aura/aura_he_phong.png", cols: 2, fw: 57, fh: 56, frames: 3 }, { he: "am", name: "Ám", mau: "#8a3ad8", path: "assets/sprites/aura/aura_he_am.png", cols: 2, fw: 57, fh: 56, frames: 3 }, { he: "quang", name: "Quang", mau: "#fff3a0", path: "assets/sprites/aura/aura_he_quang.png", cols: 2, fw: 57, fh: 56, frames: 3 }, { he: "hon", name: "Hỗn", mau: "#c9d2e8", cauVong: !0, khongChia: !0, path: "assets/sprites/aura/aura_he_hon.png", cols: 2, fw: 57, fh: 56, frames: 3 }] } }, n.OPTIONS = { GENDERS: [{ id: "male", name: "Nam", note: "Thân hình vai rộng, đạo bào ngắn tới gối" }, { id: "female", name: "Nữ", note: "Tóc dài buộc nửa đầu, y phục giao lĩnh thanh nhã" }], HAIRS: [{ id: "dao_dong", gender: "male", name: "Tóc Ngắn Rối", note: "Tóc ngắn rối vài mũi dựng, mái chia lọn nhọn, mai cắt gọn trên vành tai" }, { id: "dao_ke", gender: "male", name: "Búi Đạo Sĩ", note: "Chải ngược lên búi tròn quấn khăn chàm, trâm gỗ cài ngang, lộ trán và tai" }, { id: "ma_vi", gender: "male", name: "Đuôi Ngựa", note: "Buộc cao dây đỏ, đuôi vồng ra sau lay theo bước; hai lọn mai rủ trước tai" }, { id: "kiem_tu_ban_ket", gender: "male", name: "Kiếm Tu Bán Kết", note: "Vấn nửa đầu cài trâm bạc ngang, hai lọn mái ôm má trùm tai, nửa dưới xõa sau lưng" }, { id: "lang_tu_truong_phat", gender: "male", name: "Lãng Tử Trường Phát", note: "Rẽ ngôi lệch, mái quét chéo, tóc thả suôn trùm tai rủ trước vai, sau lưng dài tới giữa lưng" }, { id: "cao_ke_ngoc_quan", gender: "male", name: "Cao Kế Ngọc Quan", note: "Búi cao đội ngọc quan viền kim, trâm ngà ngang, mai ôm thái dương, lộ tai" }, { id: "ma_tu_tan_phat", gender: "male", name: "Ma Tu Tán Phát", note: "Chỏm dựng năm mũi, mái răng cưa quét chéo, tóc xõa từng tầng trùm tai tới vai" }, { id: "thanh_van_bien", gender: "male", name: "Thanh Vân Biện", note: "Chải ngược bóng mượt, sợi tóc con trước trán, bím dài tới thắt lưng buộc dây ngọc" }, { id: "man_ho_tu_toc", gender: "male", requireRealm: "truc_co_1", name: "Lão Tổ Bạch Kim", note: "Tóc xám bạc pha vàng, búi sau, mai và gáy dài gợn sóng · mở từ Trúc Cơ" }, { id: "chi_ton_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Chí Tôn", note: "Tóc bạc buộc cao, đuôi dài uốn cong · mở từ Trúc Cơ" }, { id: "hoat_tu_toc_mat_na", gender: "male", requireRealm: "truc_co_1", name: "Tóc Hoạt Tử · Mặt Nạ", note: "Trường phát đen điểm đỏ, kèm mặt nạ sừng đỏ · mở từ Trúc Cơ" }, { id: "vuong_lam_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Vương Lâm", note: "Tóc bạc dài rẽ ngôi, mai xõa và quan ngân diễm · mở từ Trúc Cơ" }, { id: "huyen_cot_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Huyền Cốt", note: "Mái đen ánh lam, tóc dài xõa sau lưng · mở từ Trúc Cơ" }, { id: "ma_vuong_toc", gender: "male", requireRealm: "truc_co_1", name: "Ma Vương Tử Giác", note: "Bờm đen tím dài, tai nhọn và song giác tím cong · mở từ Trúc Cơ" }, { id: "nam_y_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Nam Y", note: "Trường phát đen ánh lam, búi thấp và dải tóc sau lưng · mở từ Trúc Cơ" }, { id: "thien_luan_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Thiên Luân", note: "Tóc bạc ánh kim dựng nhọn, đuôi dài phân lớp theo nhịp bước · mở từ Trúc Cơ" }, { id: "tuyet_son_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Tuyết Sơn", note: "Tóc lam băng buộc đuôi ngựa cao, dây lụa đỏ và mặt dây đồng · mở từ Trúc Cơ" }, { id: "man_ho_tu_y_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Mạn Hổ Tử", note: "Tóc bạc chải ngược về khóa vàng, mày bạc rậm, hai lọn bồng gợn sóng sau tai · mở từ Trúc Cơ" }, { id: "than_kiem_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Thần Kiếm", note: "Tóc đen dựng nhọn, lọn vàng quét lệch mái, trâm vàng sau đầu, tóc dài phủ lưng · mở từ Trúc Cơ" }, { id: "hoang_cuu_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Hoàng Cửu", note: "Mohawk dựng quạt đen pha bạc, hai bên cạo sát, tóc dài ngả bạc sau lưng, kèm kính lam gọng đen và khuyên tai · mở từ Trúc Cơ" }, { id: "sat_luc_toc", gender: "male", requireRealm: "truc_co_1", requireItem: "sat_luc_y", name: "Tóc Sát Lục", note: "Trường phát đỏ huyết rẽ ngôi, mái hất hai bên, lọn mai rủ vai, tóc dài phủ lưng tới hông · mở từ Trúc Cơ" }, { id: "tan_mo_toc", gender: "male", requireRealm: "truc_co_1", requireItem: "tan_mo_y", name: "Tóc Tần Mỗ", note: "Mào tóc vuốt ngược dựng quạt đen pha bạc, bên đầu cạo, vòng kim cô vàng, lọn bạc rủ thái dương, tóc dài buộc nút đỏ sau gáy, vệt lam dưới mắt, khuyên tai · mở từ Trúc Cơ" }, { id: "quy_lao_toc", gender: "male", requireRealm: "truc_co_1", requireItem: "quy_lao_bao", name: "Đầu Trọc Quy Lão", note: "Đầu trọc bóng, mày bạc rậm, kính râm gọng đỏ · mở từ Trúc Cơ khi có Quy Lão Bào" }, { id: "huyet_quan_toc", gender: "male", requireRealm: "truc_co_1", name: "Tóc Huyết Quan", note: "Tóc đen dài rẽ giữa, búi cao cài mão sao vàng khảm hồng ngọc, khuyên vàng · mở từ Trúc Cơ" }, { id: "tri_vu_toc", requireRealm: "truc_co_1", requireItem: "tri_vu_bao", name: "Tóc Trĩ Vũ", note: "Tóc bạc rẽ giữa dài tới thắt lưng, hai lọn rủ trước ngực, kim quan vàng khảm ngọc đỏ cài đôi lông trĩ đỏ thẫm bay theo bước chân và nhịp thở, dải đỏ buộc sau gáy · mở từ Trúc Cơ khi có Trĩ Vũ Bào" }, { id: "ngan_diep_toc", gender: "female", requireRealm: "truc_co_1", requireItem: "bich_diep_bao", name: "Tóc Ngân Diệp", note: "Tóc bạc pha lam tím rẽ giữa, mái xoã hai bên, dài gần tới gấu váy, đôi trâm lá bạc dựng như gạc hai bên đỉnh đầu, nút bạc kết hạt rủ giọt ngọc lam sau tai trái · mở từ Trúc Cơ khi có Bích Diệp Tiên Bào" }, { id: "long_tuong_khan", gender: "male", requireRealm: "luyen_khi_7", requireItem: "long_tuong_y", name: "Khăn Long Tướng", note: "Khăn đầu xanh đen viền thép, huy hiệu vàng giữa trán, dải khăn buông sau gáy · mở khi có Long Tướng Thanh Ngọc Bào" }, { id: "lan_thanh_toc", gender: "female", requireRealm: "truc_co_1", name: "Tóc Lan Thánh" }, { id: "dai_phu_toc", gender: "male", name: "Tóc Bạc Đại Phu", note: "Tóc bạc rẽ giữa, mai dài tới vai, đội quan đen viền kim như Đại Phu" }, { id: "tien_tu", gender: "female", name: "Tóc Dài", note: "Mái thưa rẽ giữa, hai lọn mai trùm tai rủ trước ngực, vấn nửa đầu thắt nơ lụa hồng, tóc dài tới thắt lưng" }, { id: "bach_nguyet_tram", gender: "female", requireRealm: "truc_co_1", name: "Bạch Nguyệt Trâm", note: "Búi tóc bạc cài trâm nguyệt, tóc dài chia dải sau lưng · mở từ Trúc Cơ" }, { id: "xich_diem_toc", gender: "female", name: "Tóc Xích Diễm", note: "Vuốt ngược búi cao, rẽ giữa, lọn xõa trùm tai phải, bím sau tai trái vắt trước vai buộc khoen bạc, hoa điền lửa giữa trán" }, { id: "xich_diem_hong_ngoc_toc", gender: "female", name: "Tóc Xích Diễm Hồng Ngọc", note: "Tóc đỏ hồng ngọc xõa dài tới eo, mái ôm má, trâm vàng gạc hươu cài một bên kèm dây chuỗi hạt" }], HAIR_COLORS: ["hac", "nau", "lam", "bach", "ngan", "chu", "tu"], BEARDS: [{ id: "none", name: "Không Râu" }, { id: "quai_non", gender: "male", name: "Râu Quai Nón", note: "Râu ôm hai bên má và viền hàm, nối thành chòm cằm gọn." }, { id: "ria_kiem", gender: "male", name: "Ria Kiếm", note: "Hai nét ria mảnh, nhọn và hơi xếch ở khóe miệng." }, { id: "rau_de", gender: "male", name: "Râu Dê", note: "Ria ngắn đi cùng chòm râu cằm thon, dáng mưu sĩ." }, { id: "man_ho_tu_rau", gender: "male", requireRealm: "truc_co_1", name: "Râu Lão Tổ Xám Vàng", note: "Râu dày dài phủ ngực, ria nối liền và lọn xoăn mềm · mở từ Trúc Cơ" }, { id: "dai_phu_rau", gender: "male", name: "Râu Bạc Đại Phu", note: "Ria bạc rủ hai bên, chòm râu dài quá ngực như Đại Phu" }, { id: "nam_y_rau", gender: "male", requireRealm: "truc_co_1", name: "Râu Nam Y", note: "Ria mảnh, râu dê nhọn và quai hàm gọn theo cổ áo · mở từ Trúc Cơ" }, { id: "man_ho_tu_y_rau", gender: "male", requireRealm: "truc_co_1", name: "Râu Mạn Hổ Tử", note: "Ria bạc rủ phủ môi, râu dài nhọn chữ V tới giữa ngực · mở từ Trúc Cơ" }, { id: "quy_lao_rau", gender: "male", requireRealm: "truc_co_1", requireItem: "quy_lao_bao", name: "Râu Quy Lão", note: "Ria bạc rủ rộng, râu nhọn tới ngực · mở từ Trúc Cơ khi có Quy Lão Bào" }, { id: "tam_chom", gender: "male", name: "Tam Chòm Râu", note: "Ria mảnh, chòm cằm dài và hai lọn mai rủ — dáng đạo nhân." }, { id: "tien_ong", gender: "male", name: "Tiên Ông Trường Tu", note: "Ria dài rủ, râu suôn tới bụng, đuôi râu lay theo bước." }, { id: "bat_tu", gender: "male", name: "Ria Bát Tự", note: "Ria chữ Bát rủ hai khóe miệng, chòm nhỏ dưới môi — dáng mưu sĩ." }, { id: "lang_khach", gender: "male", name: "Râu Lãng Khách", note: "Ria mỏng, quai hàm một nét và chòm cằm ngắn — kiếm khách giang hồ." }], OUTFITS: ["bach_y", "hac_y", "lam_y", "tu_quang_y", "thanh_y", "huyet_anh_y"], BO_TAN_THU: [{ id: "nam_luyen_khi_thanh_van", gender: "male", name: "Thanh Vân Đạo Y", color: "#7fa287" }, { id: "nam_luyen_khi_tram_sa", gender: "male", name: "Trầm Sa Đạo Y", color: "#b08a5a" }, { id: "nam_luyen_khi_thach_phong", gender: "male", name: "Thạch Phong Hành Y", color: "#5f6e4a" }, { id: "nu_luyen_khi_y_nu_vang_cam", gender: "female", name: "Y Nữ Vàng Cam", color: "#d9822b" }, { id: "nu_luyen_khi_y_nu_xanh_ngoc", gender: "female", name: "Y Nữ Xanh Ngọc", color: "#4f8a72" }, { id: "nu_luyen_khi_y_nu_kem_reu", gender: "female", name: "Y Nữ Kem Rêu", color: "#d8d0b0" }], EYES: ["brown", "blue", "green", "kim_dong", "huyet_dong", "tu_dong", "bang_dong", "yeu_dong", "nhat_nguyet"], SHOES: [{ id: "ink", name: "Hài đen" }, { id: "cloth", name: "Hài vải" }, { id: "van_ly", name: "Vân Lý", note: "Hài vải đen đế trắng, mũi cong cuộn mây — giày đạo nhân." }, { id: "thao_hai", name: "Thảo Hài", note: "Dép cỏ đan, quai dây chéo, lộ ngón — tán tu vân du." }, { id: "chien_ngoa", name: "Chiến Ngoa", note: "Ủng da cao cổ, ống giáp thép, viền kim — võ tu." }, { id: "bach_ngoc_ly", name: "Bạch Ngọc Lý", note: "Hài lụa trắng viền bạc, mũi đính ngọc bích." }], ACCESSORIES: [{ id: "none", name: "Không" }], BAGS: [{ id: "none", name: "Không" }], HATS: [{ id: "none", name: "Không" }, { id: "straw", name: "Nón lá" }], SKINS: ["light", "tan", "demon", "ngoc_cot", "mat_ong", "dong_co", "tram_huong", "bang_co"], NAME_RULE: /^[a-zA-Z][a-zA-Z0-9]{2,11}$/, NAME_HINT: "3–12 ký tự, bắt đầu bằng chữ cái, chỉ gồm chữ và số (vd: hanlap123)" };
    var e = n.AppearanceShop = { COST: 100, PRICES: { global: 100, outfit: {}, hair: {} }, CATEGORIES: [{ field: "outfit", source: "OUTFITS", name: "Y Phục" }, { field: "hair", source: "HAIRS", name: "Kiểu Tóc" }, { field: "hairColor", source: "HAIR_COLORS", name: "Màu Tóc" }, { field: "beard", source: "BEARDS", name: "Râu" }, { field: "eyeColor", source: "EYES", name: "Màu Mắt" }, { field: "skin", source: "SKINS", name: "Sắc Da" }, { field: "shoes", source: "SHOES", name: "Giày" }] };
    function t(a, e, t) { if (!a || !a.requireRealm)
        return !0; var _ = t || n, i = _.Progress && _.Progress.realmId || e && e.realmId; return !(!i || !_.realmIndexById) && _.realmIndexById(i) >= _.realmIndexById(a.requireRealm); }
    function _(a, e) { if (!a || !a.requireItem)
        return !0; var t = (e || n).Inventory; return !!(t && t.owns && t.owns(a.requireItem)); }
    e.setPrices = function (n) { var a = n && "object" == typeof n ? n : {}, t = function (n, a) { var e = Number(n); return Number.isSafeInteger(e) && e >= 0 && e <= 1e9 ? e : a; }, _ = function (n) { var a = {}; return !n || "object" != typeof n || Array.isArray(n) || Object.keys(n).forEach(function (e) { if (/^[a-z0-9_]{1,64}$/.test(e)) {
        var _ = t(n[e], -1);
        _ >= 0 && (a[e] = _);
    } }), a; }; return e.PRICES = { global: t(a.global, e.COST), outfit: _(a.outfit), hair: _(a.hair) }, e.PRICES; }, e.priceOf = function (n, a) { var t = e.PRICES || {}, _ = t[n], i = _ && Object.prototype.hasOwnProperty.call(_, a) ? Number(_[a]) : Number(t.global); return Number.isSafeInteger(i) && i >= 0 ? i : e.COST; }, e.category = function (n) { for (var a = 0; a < e.CATEGORIES.length; a++)
        if (e.CATEGORIES[a].field === n)
            return e.CATEGORIES[a]; return null; }, e.options = function (a, i, h) { var r = e.category(a); if (!r)
        return []; for (var o = n.OPTIONS[r.source] || [], u = i && i.gender, c = [], m = 0; m < o.length; m++) {
        var s = o[m] && "object" == typeof o[m] ? o[m] : { id: o[m], name: o[m] };
        s.gender && s.gender !== u || t(s, i, h) && _(s, h) && c.push(s);
    } return c; }, e.choice = function (n, a, t, _) { for (var i = e.options(n, t, _), h = 0; h < i.length; h++)
        if (i[h].id === a)
            return i[h]; return null; }, e.buy = function (a, t, i, h) { if (i = i || n, a = String(a || ""), t = String(t || ""), !e.category(a))
        return { ok: !1, why: "không có loại ngoại hình ấy" }; if (!h || "object" != typeof h)
        return { ok: !1, why: "chưa có đạo thể để thay đổi" }; if (!e.choice(a, t, h, i)) {
        var r = (n.OPTIONS[e.category(a).source] || []).filter(function (n) { return n && "object" == typeof n && n.id === t && (n.requireRealm || n.requireItem); })[0];
        if (r && r.requireItem && !_(r, i)) {
            var o = i.ITEMS && i.ITEMS[r.requireItem];
            return { ok: !1, why: "cần có " + (o ? o.name : "bộ y phục đi kèm") + " mới dùng được mẫu này" };
        }
        if (r) {
            var u = i.realmById ? i.realmById(r.requireRealm) : null;
            return { ok: !1, why: "cần đạt " + (u ? u.name : "Trúc Cơ") + " mới mở khóa mẫu này" };
        }
        return { ok: !1, why: "mẫu ngoại hình không hợp với đạo thể này" };
    } var c = "outfit" === a && i.Inventory && i.ITEMS && i.ITEMS[t]; if (c) {
        if (i.Inventory.owns ? i.Inventory.owns(t) : i.Inventory.has(t))
            return { ok: !1, why: "đã có bộ ấy trong Hành Trang" };
    }
    else if (h[a] === t)
        return { ok: !1, why: "đang dùng mẫu ấy rồi" }; var m = e.priceOf(a, t); return i.Progress && i.Progress.spendStones(m) ? (c ? (i.Inventory.add(t, 1), i.Inventory.equipByRule(t)) : h[a] = t, i.Quest && i.Quest.save && i.Quest.save(), { ok: !0, field: a, value: t, cost: m, stones: 0 | i.Progress.stones }) : { ok: !1, why: "không đủ Linh Thạch" }; }, n.randomAppearance = function (a, e) { var _ = n.OPTIONS, i = function (n) { var a = n[Math.floor(Math.random() * n.length)]; return a && void 0 !== a.id ? a.id : a; }, h = !e || "male" !== e.gender && "female" !== e.gender ? i(_.GENDERS) : e.gender, r = _.HAIRS.filter(function (e) { return e.gender === h && !e.requireItem && t(e, a || null, n); }); r.length || (r = _.HAIRS); var o = _.BEARDS.filter(function (e) { return (!e.gender || e.gender === h) && t(e, a || null, n); }).filter(function (n) { return "none" !== n.id; }), u = o.length && Math.random() < .5 ? i(o) : "none"; return Object.assign({}, a || n.DEFAULT_CHARACTER, { gender: h, hair: i(r), hairColor: i(_.HAIR_COLORS), beard: u, outfit: i(_.OUTFITS), eyeColor: i(_.EYES), skin: i(_.SKINS), shoes: i(_.SHOES), accessory: i(_.ACCESSORIES), bag: i(_.BAGS), hat: "none" }); }, n.REALMS = [{ id: "pham_nhan", name: "Phàm Nhân", sub: "Thân thể trọc khí, chưa cảm ứng được linh khí trời đất", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !1 }, { id: "luyen_khi_1", name: "Luyện Khí Tầng 1", sub: "Cảm Ứng Kỳ — bắt đầu cảm nhận được linh khí", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_2", name: "Luyện Khí Tầng 2", sub: "Linh khí trong người dần dày lên", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_3", name: "Luyện Khí Tầng 3", sub: "Kinh mạch thông suốt hơn trước", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_4", name: "Luyện Khí Tầng 4", sub: "Chân khí vận chuyển đã thành nếp", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_5", name: "Luyện Khí Tầng 5", sub: "Bắt đầu cảm nhận rõ vòng tuần hoàn linh khí", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_6", name: "Luyện Khí Tầng 6", sub: "Nửa chặng đường Luyện Khí", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_7", name: "Luyện Khí Tầng 7", sub: "Linh lực dồi dào, đả tọa mau tiến bộ", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_8", name: "Luyện Khí Tầng 8", sub: "Thân thể dần thoát khỏi trọc khí phàm tục", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_9", name: "Luyện Khí Tầng 9", sub: "Cảnh giới đã vững, chỉ còn chờ tích luỹ", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_10", name: "Luyện Khí Tầng 10", sub: "Bước vào hàng ngũ đệ tử có căn cơ", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_11", name: "Luyện Khí Tầng 11", sub: "Chân khí đã có thể hộ thể sơ bộ", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_12", name: "Luyện Khí Tầng 12", sub: "Chỉ còn một bước là viên mãn Luyện Khí", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "luyen_khi_13", name: "Luyện Khí Tầng 13", sub: "Viên mãn Luyện Khí — chờ cơ duyên Trúc Cơ", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "none", canMeditate: !0 }, { id: "truc_co_1", name: "Trúc Cơ Sơ Kỳ", sub: "Đạo cơ đã thành", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "qi_ring", canMeditate: !0, spRegen: a, meditateMult: a, meditateVitalsMult: a }, { id: "truc_co_2", name: "Trúc Cơ Trung Kỳ", sub: "Đạo cơ ngưng thực", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "qi_ring", canMeditate: !0, spRegen: a, meditateMult: a, meditateVitalsMult: a }, { id: "truc_co_3", name: "Trúc Cơ Hậu Kỳ", sub: "Đạo cơ viên mãn", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "qi_ring", canMeditate: !0, spRegen: a, meditateMult: a, meditateVitalsMult: a }, { id: "gia_dan", name: "Giả Đan", sub: "Linh lực ngưng tụ, đan chưa thành hình", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "qi_ring", canMeditate: !0, spRegen: a, meditateMult: a, meditateVitalsMult: a }, { id: "ket_dan_1", name: "Kết Đan Sơ Kỳ", sub: "Kim đan sơ thành", hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a, aura: "qi_ring", canMeditate: !0, spRegen: a, meditateMult: a, meditateVitalsMult: a }], n.BREAKTHROUGH = { luyen_khi_13: { item: "truc_co_dan", qty: 1 }, pham_nhan: { blocked: "Thân còn trọc khí, dẫn khí nhập thể không nổi. Phải hoàn tất nghi thức Tẩy Tuỷ Phạt Mao trước đã." }, luyen_khi_2: { questStage: 12, item: "tu_khi_dan", qty: 1 }, luyen_khi_3: { item: "tu_khi_dan", qty: 1 }, luyen_khi_4: { item: "luyen_khi_dan", qty: 1 }, luyen_khi_5: { questStage: 14, item: "luyen_khi_dan", qty: 1 }, luyen_khi_6: { item: "luyen_khi_dan", qty: 1 }, luyen_khi_7: { item: "pha_canh_dan", qty: 1 }, luyen_khi_8: { item: "pha_canh_dan", qty: 1 }, luyen_khi_9: { item: "pha_canh_dan", qty: 1 }, luyen_khi_10: { item: "pha_canh_dan", qty: 2 }, luyen_khi_11: { item: "pha_canh_dan", qty: 2 }, luyen_khi_12: { item: "pha_canh_dan", qty: 3 }, truc_co_1: { questStage: 35, items: [{ id: "ngung_nguyen_dan", qty: 1 }, { ids: ["yeu_dan_cap_2", "yeu_dan_cap_3", "yeu_dan_cap_4", "yeu_dan_cap_5", "yeu_dan_cap_6"], qty: 20, name: "Yêu Đan cấp 2+" }, { id: "truc_co_thao", qty: 30 }, { id: "bao_menh_phu", qty: 10 }], questFlag: "thang_tam_kiep", questFlagText: "Thắng Tâm Kiếp" }, truc_co_2: { questStage: 38, items: [{ id: "dinh_co_dan", qty: 1 }], questFlag: "thang_tam_kiep_hau_ky", questFlagText: "Thắng Tâm Kiếp" }, truc_co_3: { blocked: "Giả Đan chưa khai mở. Cứ tích Đạo Hạnh, cơ duyên sẽ tới." }, gia_dan: { blocked: "Kết Đan chưa khai mở. Cứ tích Đạo Hạnh, cơ duyên sẽ tới." } }, n.realmIndexById = function (a) { for (var e = 0; e < n.REALMS.length; e++)
        if (n.REALMS[e].id === a)
            return e; return 0; }, n.realmXetCua = function (n) { return n = String(n || ""), /^(?:gia_dan|ket_dan_\d+)$/.test(n) ? "truc_co_3" : n; }, n.BASE_ATK = [{ from: "pham_nhan", atk: a }, { from: "luyen_khi_4", atk: a }, { from: "luyen_khi_7", atk: a }, { from: "luyen_khi_10", atk: a }, { from: "truc_co_1", atk: a }, { from: "truc_co_2", atk: a }, { from: "truc_co_3", atk: a }, { from: "gia_dan", atk: a }, { from: "ket_dan_1", atk: a }], n.baseAttack = function (a) { for (var e = n.realmIndexById(a), t = n.BASE_ATK[0].atk, _ = 0; _ < n.BASE_ATK.length; _++)
        e >= n.realmIndexById(n.BASE_ATK[_].from) && (t = n.BASE_ATK[_].atk); return t; }, n.SKILL_POWER = { pham_nhan: a, luyen_khi_1: a, luyen_khi_2: a, luyen_khi_3: a, luyen_khi_4: a, luyen_khi_5: a, luyen_khi_6: a, luyen_khi_7: a, luyen_khi_8: a, luyen_khi_9: a, luyen_khi_10: a, luyen_khi_11: a, luyen_khi_12: a, luyen_khi_13: a, truc_co_1: a, truc_co_2: a, truc_co_3: a, gia_dan: a, ket_dan_1: a }, n.skillPower = function (a) { for (var e = n.realmIndexById(a); e >= 0; e--) {
        var t = n.SKILL_POWER[n.REALMS[e].id];
        if (t > 0)
            return t;
    } return n.SKILL_POWER.pham_nhan; }, n.meditateMult = function (a) { return n.realmById(a).meditateMult || 1; }, n.meditateVitalsMult = function (a) { return n.realmById(a).meditateVitalsMult || 1; }, n.realmSpRegen = function (a) { return n.realmById(a).spRegen || 0; }, n.realmById = function (a) { for (var e = 0; e < n.REALMS.length; e++)
        if (n.REALMS[e].id === a)
            return n.REALMS[e]; return n.REALMS[0]; }, n.REALMS_CHUA_MO = {}, n.KHUNG_CHI_SO = { truc_co_1: { than: { hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a }, chieu: { dien: a, don: a, mp: a } }, truc_co_2: { than: { hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a }, chieu: { dien: a, don: a, mp: a } }, truc_co_3: { than: { hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a }, chieu: { dien: a, don: a, mp: a } }, gia_dan: { than: { hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a }, chieu: { dien: a, don: a, mp: a } }, ket_dan_1: { than: { hpMax: a, mpMax: a, spMax: a, bpMax: a, expMax: a }, chieu: { dien: a, don: a, mp: a } } }, n.heSoGiay = function (n) { if (!(n && n.cooldown > 0))
        return 0; var a = n.effect, e = a && a.dpsCoef && a.time ? a.dpsCoef * a.time : 0; return ((n.coef || 0) * (n.shots || 1) + e) / n.cooldown; }, n.realmReached = function (a, e) { return !e || !n.REALMS_CHUA_MO[e] && n.realmIndexById(a) >= n.realmIndexById(e); }, n.realmNameById = function (a) { if (n.REALMS_CHUA_MO[a])
        return n.REALMS_CHUA_MO[a].name; for (var e = 0; e < n.REALMS.length; e++)
        if (n.REALMS[e].id === a)
            return n.REALMS[e].name; return a || ""; }, n.DEFAULT_CHARACTER = { name: "HanLap", gender: "male", hair: "dao_ke", hairColor: "hac", beard: "none", outfit: "bach_y", eyeColor: "brown", shoes: "ink", accessory: "none", hat: "none", bag: "none", skin: "light", aura: "none", weapon: "none", realm: "Phàm Nhân" };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #2: Utils, clamp, lerp, damp
// ============================================================================
!function (n) {
    "use strict";
    var r = n.Utils = {};
    r.clamp = function (n, r, e) { return n < r ? r : n > e ? e : n; }, r.lerp = function (n, r, e) { return n + (r - n) * e; }, r.damp = function (n, e, t, i) { return r.lerp(n, e, 1 - Math.exp(-t * i)); }, r.dist = function (n, r, e, t) { var i = e - n, o = t - r; return Math.sqrt(i * i + o * o); }, r.rng = function (n) { var r = n >>> 0; return function () { r = 1831565813 + (r |= 0) | 0; var n = Math.imul(r ^ r >>> 15, 1 | r); return (((n = n + Math.imul(n ^ n >>> 7, 61 | n) ^ n) ^ n >>> 14) >>> 0) / 4294967296; }; }, r.hash2 = function (n, r) { var e = 374761393 * n + 668265263 * r | 0; return e ^= e >>> 13, ((e = 0 | Math.imul(e, 1274126177)) ^ e >>> 16) >>> 0; }, r.canvas = function (n, r) { var e = document.createElement("canvas"); e.width = n, e.height = r; var t = e.getContext("2d"); return t.imageSmoothingEnabled = !1, { canvas: e, ctx: t }; };
    var e = Object.create(null), t = 0;
    function i(n) { return !!n && "object" == typeof n; }
    r.alpha = function (n, r) { var i = e[n]; if (void 0 === i) {
        var o = n.replace("#", "");
        3 === o.length && (o = o[0] + o[0] + o[1] + o[1] + o[2] + o[2]);
        var a = parseInt(o, 16);
        i = "rgba(" + (a >> 16 & 255) + "," + (a >> 8 & 255) + "," + (255 & a) + ",", ++t > 2048 && (e = Object.create(null), t = 1), e[n] = i;
    } return i + r + ")"; }, r.mix = function (n, r, e) { function t(n) { n = n.replace("#", ""); var r = parseInt(n, 16); return [r >> 16 & 255, r >> 8 & 255, 255 & r]; } for (var i = t(n), o = t(r), a = "#", u = 0; u < 3; u++) {
        var c = Math.round(i[u] + (o[u] - i[u]) * e).toString(16);
        a += c.length < 2 ? "0" + c : c;
    } return a; }, r.store = { get: function (n, r) { try {
            var e = window.localStorage.getItem(n);
            return e ? JSON.parse(e) : r;
        }
        catch (n) {
            return r;
        } }, set: function (n, r) { try {
            return window.localStorage.setItem(n, JSON.stringify(r)), !0;
        }
        catch (n) {
            return console.warn("[PNTT] Không lưu được cấu hình:", n), !1;
        } }, del: function (n) { try {
            window.localStorage.removeItem(n);
        }
        catch (n) { } } }, r.detectTouch = function () { return "ontouchstart" in window || navigator.maxTouchPoints > 0 || window.matchMedia && window.matchMedia("(pointer: coarse)").matches; }, r.$ = function (n) { return document.querySelector(n); }, r.$$ = function (n) { return Array.prototype.slice.call(document.querySelectorAll(n)); }, r.KIN = "so_kin", r.kinDaQua = function () { if ("function" == typeof Set)
        return new Set; if ("function" == typeof WeakSet)
        return new WeakSet; var n = []; return { has: function (r) { return n.indexOf(r) >= 0; }, add: function (r) { n.push(r); } }; };
    var o = "__soKin";
    function a(n, r) { return !(!n[o] || !n[o][r]); }
    function u(n, r) { Object.prototype.hasOwnProperty.call(n, o) || Object.defineProperty(n, o, { value: {}, enumerable: !1, writable: !1, configurable: !1 }), n[o][r] = !0; }
    r.dienKin = function (n, e, t, o, c, f) { if (i(n))
        if (f.has(n)) {
            if (c && void 0 !== e)
                throw new Error("Bảng số kín: " + t + " là đối tượng dùng chung — khai một lần");
        }
        else {
            f.add(n);
            for (var s = c && i(e), l = i(e), h = Object.keys(n), v = s ? {} : null, p = 0; p < h.length; p++) {
                var g = h[p], d = n[g], E = s ? e[g] : void 0;
                if (d === r.KIN) {
                    if (c) {
                        if ("number" != typeof E || !isFinite(E))
                            throw new Error("Bảng số kín thiếu " + t + "." + g);
                        n[g] = E, u(n, g);
                    }
                    else
                        n[g] = o(g, t);
                    v && (v[g] = !0);
                }
                else if (s && "number" == typeof E && a(n, g)) {
                    if (d !== E)
                        throw new Error("Bảng số kín: " + t + "." + g + " đã điền số khác");
                    v[g] = !0;
                }
                else
                    d && "object" == typeof d && r.dienKin(d, l ? e[g] : void 0, t + "." + g, o, c, f);
            }
            s && Object.keys(e).forEach(function (r) { if ("number" == typeof e[r] && !v[r])
                throw new Error("Bảng số kín có " + t + "." + r + " mà src/ không để ô KIN (số hai nhà?)"); if (i(e[r]) && !i(n[r]))
                throw new Error("Bảng số kín có nhánh " + t + "." + r + " mà src/ không có"); });
        } }, r.dienKinBang = function (n, e, t, o, a, u, f) { if (i(n)) {
        a && i(e) && Object.keys(e).forEach(function (r) { if (!Object.prototype.hasOwnProperty.call(n, r))
            throw new Error("Bảng số kín có mã lạ " + t + "." + r); });
        for (var l = !1, h = a && i(e), v = function (n, r) { return l = !0, o(n, r); }, p = Object.keys(n), g = 0; g < p.length; g++) {
            var d = p[g];
            l = !1, r.dienKin(n[d], h ? e[d] : void 0, t + "." + d, v, a, u), l && f && i(n[d]) && s(n[d], c, !0);
        }
    } }, r.dienKinSo = function (n, e, t, o, c, f) { if (i(n)) {
        var s = n[e];
        if (s !== r.KIN) {
            if (f && "number" == typeof t) {
                if (!a(n, e))
                    throw new Error("Bảng số kín có " + o + " mà src/ không để ô KIN (số hai nhà?)");
                if (s !== t)
                    throw new Error("Bảng số kín: " + o + " đã điền số khác");
            }
        }
        else if (f) {
            if ("number" != typeof t || !isFinite(t))
                throw new Error("Bảng số kín thiếu " + o);
            n[e] = t, u(n, e);
        }
        else
            n[e] = c(e, o);
    } }, r.kinSoatMuc = function (n, r, e) { i(n) && Object.keys(n).forEach(function (n) { if (r.indexOf(n) < 0)
        throw new Error("Bảng số kín " + e + " có mục lạ " + n); }); }, r.dienKinDong = function (n, e, t, o, a, u, c) { Array.isArray(n) && (u && i(t) && Object.keys(t).forEach(function (r) { if (!n.some(function (n) { return n && n[e] === r; }))
        throw new Error("Bảng số kín có mã lạ " + o + "." + r); }), n.forEach(function (n) { i(n) && r.dienKin(n, u && i(t) ? t[n[e]] : void 0, o + "." + n[e], a, u, c); })); }, r.KIN_CANH_GIOI_DU_PHONG = { REALMS: { hpMax: 100, mpMax: 100, spMax: 30, bpMax: 50, expMax: 1e3, spRegen: 0 }, BASE_ATK: { atk: 1 }, MEDITATE: {}, RESOURCES: { SP_PER_SEC: .5, BP_REGEN_DELAY: 3 }, SKILL_POWER: { "*": 10 } }, r.dienSoKinCanhGioi = function () { if (Array.isArray(n.REALMS)) {
        var e = n.NguoiSo || null, t = !!e, o = t ? e.CANH_GIOI : void 0, a = n.CONFIG || {};
        if (t && !i(o))
            throw new Error("Bảng số kín NguoiSo thiếu mục CANH_GIOI");
        t && r.kinSoatMuc(o, ["REALMS", "BASE_ATK", "MEDITATE", "RESOURCES", "SKILL_POWER"], "NguoiSo.CANH_GIOI");
        var u = function (n) { var e = r.KIN_CANH_GIOI_DU_PHONG[n] || {}; return function (n) { return "number" == typeof e[n] ? e[n] : "number" == typeof e["*"] ? e["*"] : 1; }; }, c = r.kinDaQua();
        r.dienKinDong(n.REALMS, "id", t ? o.REALMS : void 0, "REALMS", u("REALMS"), t, c), r.dienKinDong(n.BASE_ATK, "from", t ? o.BASE_ATK : void 0, "BASE_ATK", u("BASE_ATK"), t, c), r.dienKin(a.MEDITATE, t ? o.MEDITATE : void 0, "CONFIG.MEDITATE", u("MEDITATE"), t, c), r.dienKin(a.RESOURCES, t ? o.RESOURCES : void 0, "CONFIG.RESOURCES", u("RESOURCES"), t, c), r.dienKin(n.SKILL_POWER, t ? o.SKILL_POWER : void 0, "SKILL_POWER", u("SKILL_POWER"), t, c);
    } }, r.dienSoKinCanhGioi();
    var c = "__soCho", f = "__soMau";
    function s(n, r, e) { Object.prototype.hasOwnProperty.call(n, r) ? n[r] = e : Object.defineProperty(n, r, { value: e, enumerable: !1, writable: !0, configurable: !0 }); }
    var l = /\{([A-Za-z_$][\w$]*(?:\.[\w$]+)*)(%[-+]?)?\}/g;
    function h(n) { return String(Math.round(1e6 * n) / 1e6).replace(".", ","); }
    function v(n, r) { for (var e = 0; e < r.length && null != n; e++)
        n = n[r[e]]; return n; }
    var p = n.__bocMau;
    function g(n) { var r = String(n), e = p ? p.get(r) : void 0; if (void 0 !== e)
        return e; var t, i = [], o = 0; for (l.lastIndex = 0; t = l.exec(r);)
        i.push(r.slice(o, t.index), t[1].split("."), t[2] || "", t[0]), o = t.index + t[0].length; return l.lastIndex = 0, e = i.length ? { ds: i, duoi: r.slice(o) } : null, p && p.size < 2e4 && p.set(r, e), e; }
    p && "function" == typeof p.get || (p = "function" == typeof Map ? new Map : null) && Object.defineProperty(n, "__bocMau", { value: p, enumerable: !1, writable: !0, configurable: !0 }), r.dienMau = function (n, r, e) { var t = g(n); if (!t)
        return String(n); for (var i = t.ds, o = "", a = 0; a < i.length; a += 4) {
        o += i[a];
        var u = v(r, i[a + 1]);
        if ("number" == typeof u && isFinite(u))
            if (e)
                o += "…";
            else {
                var c = i[a + 2];
                "%" === c ? u *= 100 : "%-" === c ? u = 100 * (1 - u) : "%+" === c && (u = 100 * (u - 1)), o += h(u);
            }
        else
            o += i[a + 3];
    } return o + t.duoi; }, r.ganMauBang = function (n) { if (i(n))
        for (var e = Object.keys(n), t = 0; t < e.length; t++) {
            var o = n[e[t]];
            if (i(o)) {
                for (var a = null, u = Object.keys(o), c = 0; c < u.length; c++) {
                    var l = u[c], h = o[l];
                    if (!("string" != typeof h || h.indexOf("{") < 0)) {
                        var p = g(h), d = !1;
                        if (p)
                            for (var E = 1; E < p.ds.length; E += 4)
                                if ("number" == typeof v(o, p.ds[E])) {
                                    d = !0;
                                    break;
                                }
                        d && ((a || (a = {}))[l] = { m: h, r: h });
                    }
                }
                a && (s(o, f, a), r.veMau(o));
            }
        } };
    var d = "__soMauNgoai";
    function E(n, e, t) { var i = "string" == typeof n[e.k] ? n[e.k] : "", o = 0 === i.indexOf(e.r) ? i.slice(e.r.length) : ""; e.r = r.dienMau(e.m, t, !!t[c]), n[e.k] = e.r + o; }
    function y(n, r) { for (var e = n, t = 0; t < r.length && i(e); t++)
        e = e[r[t]]; return e; }
    r.ganMauNgoai = function (n, r, e) { if (i(n) && i(e) && "string" == typeof n[r] && !(n[r].indexOf("{") < 0)) {
        var t = e[d];
        t || s(e, d, t = []);
        var o = { vat: n, k: r, m: n[r], r: n[r] };
        t.push(o), E(o.vat, o, e);
    } }, r.veMau = function (n) { if (n) {
        var r = n[f];
        if (r)
            for (var e in r)
                Object.prototype.hasOwnProperty.call(r, e) && (r[e].k = e, E(n, r[e], n));
        var t = n[d];
        t && t.forEach(function (r) { E(r.vat, r, n); });
    } }, r.HIEN = "so_hien", r.dienHien = function (n, e, t, o, a) { if (i(n)) {
        var u = i(e), c = r.HIEN, f = [];
        !function n(r) { for (var i = Object.keys(r), s = 0; s < i.length; s++) {
            var l = i[s], h = r[l];
            if (h === c) {
                if (f.push(l), u) {
                    var v = y(e, f);
                    if ("number" != typeof v || !isFinite(v))
                        throw new Error("Bảng số hiển thị thiếu " + t + "." + f.join("."));
                    r[l] = v, a && (a[f.join(".")] = !0);
                }
                else
                    r[l] = o(l, t + "." + f.join("."));
                f.pop();
            }
            else
                h && "object" == typeof h && (f.push(l), n(h), f.pop());
        } }(n);
    } }, r.soHien = function (n, r, e, t, o, a) { var u = [r].concat(String(e).split(".")); if (i(n)) {
        var c = y(n, u);
        if ("number" != typeof c || !isFinite(c))
            throw new Error("Bảng số hiển thị thiếu " + t + "." + u.join("."));
        return a && (a[u.join(".")] = !0), c;
    } return o(u[u.length - 1], t + "." + u.join(".")); }, r.hienSoatDu = function (n, r, e) { if (i(n)) {
        var t = [];
        !function n(o) { for (var a = Object.keys(o), u = 0; u < a.length; u++) {
            var c = a[u];
            if (t.push(c), i(o[c]))
                n(o[c]);
            else if (!r[t.join(".")])
                throw new Error("Bảng số hiển thị có " + e + "." + t.join(".") + " mà src/ không dùng");
            t.pop();
        } }(n);
    } }, r.danhDauCho = function (n) { i(n) && Object.keys(n).forEach(function (e) { i(n[e]) && (s(n[e], c, !0), r.veMau(n[e])); }); };
    var S = { v: null, gui: null };
    n.So = S, S.BANG = { d: function () { return n.ITEMS; }, c: function () { return n.Skills && n.Skills.DEFS; }, b: function () { return n.Skills && n.Skills.PASSIVES; } };
    var w = [], O = {}, b = {}, m = 0, k = [], _ = [];
    function A() { m = 0; var n = w, r = Date.now(); w = [], O = {}; for (var e = 0; e < n.length; e += 40) {
        var t = n.slice(e, e + 40);
        S.gui && S.gui(t) && t.forEach(function (n) { b[n[0] + ":" + n[1]] = r; });
    } }
    function M(n, r) { for (var e in r)
        if (Object.prototype.hasOwnProperty.call(r, e) && "__proto__" !== e && "constructor" !== e && "prototype" !== e) {
            var t = r[e], o = n[e];
            "number" == typeof t ? "number" == typeof o && isFinite(t) && (n[e] = t) : i(t) && i(o) && M(o, t);
        } }
    S.xin = function (n, r) { if (S.gui && "string" == typeof r) {
        var e = n + ":" + r, t = Date.now();
        O[e] || b[e] && t - b[e] < 5e3 || (O[e] = 1, w.push([n, r]), m || (m = setTimeout(A, 50)));
    } }, S.cho = function (n, r, e) { return !(!r || !r[c] || (S.xin(n, "string" == typeof e ? e : r.id), 0)); }, S.khiDoi = function (n) { "function" == typeof n && _.push(n); }, S.nhan = function (n) { if (n && "object" == typeof n) {
        "string" == typeof n.v && (S.v && n.v !== S.v && (k.forEach(function (n) { n[c] = !0, r.veMau(n); }), k = [], b = {}), S.v = n.v);
        var e = {}, t = !1;
        ["d", "c", "b"].forEach(function (o) { var a = n[o], u = S.BANG[o](); if (i(a) && i(u))
            for (var f in a)
                if (Object.prototype.hasOwnProperty.call(a, f) && Object.prototype.hasOwnProperty.call(u, f)) {
                    var s = u[f];
                    i(s) && i(a[f]) && (M(s, a[f]), s[c] && (s[c] = !1, k.push(s)), delete b[o + ":" + f], r.veMau(s), (e[o] || (e[o] = [])).push(f), t = !0);
                } }), t && _.forEach(function (n) { try {
            n(e);
        }
        catch (n) {
            "undefined" != typeof console && console.warn("[PNTT] vẽ lại số hiển thị lỗi:", n);
        } });
    } }, r.sangChon = function (n, r) { n && n.querySelectorAll && Array.prototype.forEach.call(n.querySelectorAll("[data-gia]"), function (n) { var e = n.dataset.gia === String(r); n.classList.toggle("on", e), n.setAttribute("aria-pressed", e ? "true" : "false"); }); };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #3: Probe, KIND, FIX, now
// ============================================================================
!function (n) {
    "use strict";
    var t = n.Probe = { on: !1 }, r = 512, e = 600, a = t.KIND = { frame: 1, fix: 2, mapReq: 3, mapCommit: 4, mapCancel: 5, land: 6, warp: 7, revive: 8, underrun: 9, stall: 10 }, o = t.FIX = { ignored: 0, soft: 1, hard: 2, stale: 3, blocked: 4 }, i = new Uint8Array(r), u = new Float64Array(r), c = new Float64Array(r), s = new Float64Array(r), l = new Float64Array(r), f = new Float64Array(r), h = 0, d = 0;
    function p() { return "undefined" != typeof performance && performance.now ? performance.now() : Date.now(); }
    t.now = p;
    var m = {};
    function b(n) { return (n = +n) == n && n !== 1 / 0 && n !== -1 / 0 ? n : 0; }
    m[a.stall] = 1, m[a.underrun] = 1, m[a.mapCommit] = 1, m[a.mapCancel] = 1, t.sample = function (n, e, a, o, g) { (t.on || m[n]) && (i[h] = n, u[h] = p(), c[h] = b(e), s[h] = b(a), l[h] = b(o), f[h] = b(g), h = (h + 1) % r, d++); };
    var g = Object.create(null), v = 0, y = 0;
    t.count = function (n, t) { if (void 0 === g[n]) {
        if (v >= 64)
            return void y++;
        g[n] = 0, v++;
    } g[n] += void 0 === t ? 1 : t; };
    var w = Object.create(null), M = 0;
    t.time = function (n, t) { var r = function (n) { return w[n] || (M >= 64 ? null : (M++, w[n] = { buf: new Float64Array(e), n: 0, head: 0, total: 0, worst: 0, count: 0 })); }(n); r && t >= 0 && (r.buf[r.head] = t, r.head = (r.head + 1) % e, r.n < e && r.n++, r.total += t, r.count++, t > r.worst && (r.worst = t)); };
    var S = new Float64Array(e);
    function F(n) { if (!n || !n.n)
        return null; for (var t = 0; t < n.n; t++)
        S[t] = n.buf[t]; var r = S.subarray(0, n.n); Array.prototype.sort.call(r, function (n, t) { return n - t; }); var e = function (t) { var e = Math.min(n.n - 1, Math.max(0, Math.round(t * (n.n - 1)))); return Math.round(100 * r[e]) / 100; }; return { p50: e(.5), p95: e(.95), p99: e(.99), "tệ nhất": Math.round(100 * n.worst) / 100, "trung bình": Math.round(n.total / n.count * 100) / 100, "số mẫu": n.count }; }
    var x = Object.create(null), A = 0, O = 0;
    t.warn = function (n, t) { var r = p(); if (void 0 === x[n]) {
        if (A >= 64)
            return O++, !1;
        A++;
    }
    else if (r - x[n] < 1e3)
        return O++, !1; return x[n] = r, "undefined" != typeof console && console.warn && console.warn("[PNTT] " + t), !0; }, t.start = function () { return t.on = !0, "máy đo: BẬT"; }, t.stop = function () { return t.on = !1, "máy đo: TẮT"; }, t.reset = function () { h = 0, d = 0, i.fill(0), g = Object.create(null), v = 0, y = 0, w = Object.create(null), M = 0, x = Object.create(null), A = 0, O = 0; }, t.stat = function (n) { return F(w[n]); }, t.get = function (n) { return g[n] || 0; }, t.report = function () { var e = { "máy đo": t.on ? "bật" : "tắt", "nhịp": {}, "bộ đếm": {} }; for (var a in w)
        e["nhịp"][a] = F(w[a]); for (var o in g)
        e["bộ đếm"][o] = g[o]; return y && (e["bộ đếm"]["(khoá vượt trần, đã dồn)"] = y), O && (e["cảnh báo bị nén"] = O), e["vòng đệm"] = { "đang giữ": Math.min(d, r), "sức chứa": r, "tổng đã ghi": d }, e["tài nguyên"] = function () { var t = {}, r = n.SceneWorld && n.SceneWorld.cullStats; r && (t["người khác · đang biết"] = r.remotes, t["người khác · đang vẽ"] = r.remotesDrawn, t["quái · đang sống"] = r.enemies, t["quái · đang vẽ"] = r.enemiesDrawn); var e = n.SpriteFactory && n.SpriteFactory.stats && n.SpriteFactory.stats(); e && (t["sprite · số sheet"] = e.sheets, t["sprite · pixel ước lượng (MiB)"] = Math.round(e.bytes / 1048576 * 10) / 10, t["sprite · trần (MiB)"] = Math.round(e.budget / 1048576), t["sprite · đang xếp hàng dựng"] = e.queued, t["sprite · đã dựng (lát / trọn)"] = e.builds + " / " + e.sync, t["sprite · đã bỏ vì đầy trần"] = e.evicted, e.tight && (t["sprite · chật (không bỏ được gì)"] = e.tight), e.refused && (t["sprite · phải mặc bộ chung"] = e.refused)); var a = n.Pixel && n.Pixel.textCacheStats && n.Pixel.textCacheStats(); a && (t["chữ · số mảnh"] = a.entries, t["chữ · bộ nhớ (MiB)"] = Math.round(a.bytes / 1048576 * 100) / 100, t["chữ · trần (MiB)"] = Math.round(a.budget / 1048576)); try {
        var o = "undefined" != typeof performance && performance.memory;
        o && (t["JS heap đang dùng (MiB)"] = Math.round(o.usedJSHeapSize / 1048576 * 10) / 10);
    }
    catch (n) { } return t; }(), e; }, t.dump = function () { for (var n = Math.min(d, r), t = d > r ? h : 0, e = new Array(n), a = 0; a < n; a++) {
        var o = (t + a) % r;
        e[a] = [i[o], Math.round(100 * u[o]) / 100, c[o], s[o], l[o], f[o]];
    } return e; }, t.export = function () { return JSON.stringify({ "bảng loại": a, "bảng cách sửa": o, "cột": ["loại", "mốc(ms)", "a", "b", "c", "d"], "tổng kết": t.report(), "mẫu": t.dump() }); };
    try {
        "undefined" != typeof location && location.search && /[?&]probe=1\b/.test(location.search) && (t.on = !0);
    }
    catch (n) { }
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #4: Submodule_4
// ============================================================================
!function () {
    "use strict";
    var n = null;
    function e() { try {
        if (!navigator.wakeLock || "visible" !== document.visibilityState || n)
            return;
        navigator.wakeLock.request("screen").then(function (e) { n = e, e.addEventListener("release", function () { n = null; }); }, function () { });
    }
    catch (n) { } }
    document.addEventListener("visibilitychange", e), ["pointerdown", "touchend", "keydown"].forEach(function (n) { window.addEventListener(n, e, { passive: !0 }); }), e();
}();

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #5: Quality, level, tier, get
// ============================================================================
!function (e) {
    "use strict";
    var t = e.Utils, n = "pntt_gfx_quality", r = [{ id: "binh_thuong", name: "Bình thường", tier: 2, fps: 0, maxDpr: 3, density: 0, vfx: 1 }, { id: "thap", name: "Thấp", tier: 1, fps: 60, maxDpr: 2, density: 0, vfx: .5 }, { id: "sieu_lo", name: "Siêu lỏ", tier: 0, fps: 30, maxDpr: 1, density: 1, vfx: 0 }], i = { dust: 1, mote: 1, qiwisp: 1, chip: 1, blood: 1, bloodpool: 1, leaf: 1, flytrail: 1, smoke: 1, gather: 1, spark: 1, ember: 1, firepuff: 1, shard: 1, boltdust: 1, boltflash: 1, ripple: 1, hitspark: 1, springaura: 1, tieuxa: 1 }, a = { flash: 1, vignette: 1 }, o = e.Quality = { levels: r, level: r[0], tier: 2 };
    function u(e) { for (var t = 0; t < r.length; t++)
        if (r[t].id === e)
            return r[t]; return null; }
    function f(e) { o.level = e, o.tier = e.tier; var t = document.documentElement; t && t.classList && (t.classList.toggle("gfx-thap", 1 === e.tier), t.classList.toggle("gfx-sieu-lo", 0 === e.tier)); }
    function l() { return o.phone && 0 === y && !M(); }
    o.get = function () { return o.level; }, o.set = function (r) { var i = u(r); return i ? (f(i), t.store.set(n, i.id), e.Renderer && e.Renderer.display && e.Renderer.resize(), i) : o.level; }, o.next = function () { var e = r.indexOf(o.level); return o.set(r[(e + 1) % r.length].id); }, o.phone = function () { try {
        var e = window.matchMedia && window.matchMedia("(pointer: coarse)").matches, t = window.screen || {}, n = Math.min(t.width || 0, t.height || 0) || Math.min(window.innerWidth || 0, window.innerHeight || 0);
        return !!e && n > 0 && n <= 500;
    }
    catch (e) {
        return !1;
    } }(), o.PHONE_MAX_DPR = 2, o.PHONE_FPS = 30, o.maxDpr = function () { var e = o.level.maxDpr || 3; return o.phone ? Math.min(e, o.PHONE_MAX_DPR) : e; }, o.IDLE_FPS = 30, o.IDLE_FPS_SIEU_LO = 20, o.IDLE_MS = 15e3;
    var c = h();
    function h() { return "undefined" != typeof performance && performance.now ? performance.now() : Date.now(); }
    function d() { c = h(), p.length && m(), e.Game && e.Game.wake && e.Game.wake(); }
    "undefined" != typeof window && window.addEventListener && ["pointerdown", "pointermove", "touchstart", "keydown", "wheel"].forEach(function (e) { window.addEventListener(e, d, { passive: !0, capture: !0 }); }), o.markInput = d, o.AUTO_IDLE_MS = 8e3, o.idle = function (t) { if (M())
        return !1; var n = e.SceneWorld && e.SceneWorld.player; if (n && "sit" === n.state)
        return !0; if (e.Input && e.Input.hasManualMove && e.Input.hasManualMove())
        return c = null == t ? h() : t, !1; var r = (null == t ? h() : t) - c; return !!(e.SceneWorld && e.SceneWorld.autoOn && r >= o.AUTO_IDLE_MS) || r >= o.IDLE_MS; }, o.LOWPOWER_MS = 6e4, o.LOWPOWER_FPS = 10;
    var s = "pntt_tiet_kiem_pin";
    o.lowPowerOn = 0 !== +t.store.get(s, 1), o.setLowPower = function (e) { return o.lowPowerOn = !!e, t.store.set(s, e ? 1 : 0), o.lowPowerOn; }, o.lowPower = function (t) { return !(!o.lowPowerOn || M()) && !(e.Input && e.Input.hasManualMove && e.Input.hasManualMove()) && (null == t ? h() : t) - c >= o.LOWPOWER_MS; };
    var p = [], v = 0;
    function m() { var e = p; p = [], v = 0; for (var t = 0; t < e.length; t++)
        try {
            "paused" === e[t].playState && e[t].play();
        }
        catch (e) { } }
    o.nghiHoatAnh = function (e) { var t = null == e ? h() : e; if (t - c < o.IDLE_MS || M())
        return p.length && m(), !1; if (t < v)
        return !0; v = t + 1e3; var n = "undefined" != typeof document ? document : null; if (!n || "function" != typeof n.getAnimations)
        return !0; try {
        for (var r = n.getAnimations(), i = 0; i < r.length; i++) {
            var a = r[i], u = a.effect && a.effect.getTiming && a.effect.getTiming();
            u && u.iterations === 1 / 0 && "running" === a.playState && (a.pause(), p.push(a));
        }
    }
    catch (e) { } return !0; }, o.TOUCH_FPS = 60, o.touch = function () { try {
        return !(!window.matchMedia || !window.matchMedia("(pointer: coarse)").matches);
    }
    catch (e) {
        return !1;
    } }(), o.CROWD_ON = 15, o.CROWD_OFF = 10, o.CROWD_FPS = 30, o.crowd = !1, o.setCrowd = function (e, t) { !1 === t ? o.crowd = !1 : o.crowd ? e < o.CROWD_OFF && (o.crowd = !1) : e >= o.CROWD_ON && (o.crowd = !0); }, o.remoteTier = function () { var e = R(); return o.crowd && !M() ? Math.max(0, e - 1) : e; }, o.fpsCap = function (e) { var t = o.level.fps; if (t > 0 || !o.touch || (t = o.TOUCH_FPS), l() && (t = t > 0 ? Math.min(t, o.PHONE_FPS) : o.PHONE_FPS), o.lowPower(e))
        t = t > 0 ? Math.min(t, o.LOWPOWER_FPS) : o.LOWPOWER_FPS;
    else if (o.idle(e)) {
        var n = t > 0 && t <= o.IDLE_FPS ? o.IDLE_FPS_SIEU_LO : o.IDLE_FPS;
        t = t > 0 ? Math.min(t, n) : n;
    } return o.crowd && 1 === o.tier && !M() && (t = t > 0 ? Math.min(t, o.CROWD_FPS) : o.CROWD_FPS), y > 0 && (t = t > 0 ? Math.min(t, y) : y), t; };
    var g, w = "pntt_fps_khoa", _ = [0, 20, 30, 60], y = (g = +t.store.get(w, 0), _.indexOf(g) > 0 ? g : 0);
    o.fpsKhoa = function () { return y; }, o.fpsKhoaLabel = function () { return y ? y + " khung/giây" : "Tự động"; }, o.fpsKhoaDat = function (e) { return _.indexOf(e) < 0 || (y = e, t.store.set(w, y)), y; }, o.fpsKhoaNext = function () { return o.fpsKhoaDat(_[(_.indexOf(y) + 1) % _.length]); };
    var O = "pntt_tu_ha_do_hoa";
    o.autoHa = 0 !== +t.store.get(O, 1), o.setAutoHa = function (e) { return o.autoHa = !!e, t.store.set(O, e ? 1 : 0), S.n = 0, S.t0 = 0, S.xau = 0, o.autoHa; }, o.daTuHa = !1;
    var S = { t0: 0, n: 0, xau: 0 };
    function M() { var t = e.SceneWorld && e.SceneWorld.map, n = t && t.data && t.data.id; return "dai_hoi_dau" === n || "dai_hoi_doi" === n; }
    o.quanSat = function (t, n, i) { if (o.autoHa && !(o.tier <= 0)) {
        if (n >= 1e3 || n < 0 || M() || o.idle(t) || o.lowPower(t))
            return S.t0 = 0, S.n = 0, void (S.xau = 0);
        if (!S.t0)
            return S.t0 = t, void (S.n = 0);
        S.n++;
        var a = t - S.t0;
        if (!(a < 4e3)) {
            var u = 1e3 * S.n / a, c = Math.min(i > 0 ? i : 60, 60), h = l() && c <= o.PHONE_FPS ? .8 : .5;
            if (S.t0 = t, S.n = 0, u >= c * h)
                S.xau = 0;
            else if (!(++S.xau < 3)) {
                S.xau = 0;
                var d = r[r.indexOf(o.level) + 1];
                if (d && (f(d), o.daTuHa = !0, e.Renderer && e.Renderer.display && e.Renderer.resize(), e.HUD && e.HUD.toast))
                    try {
                        e.HUD.toast("Máy chậm: tự hạ đồ hoạ xuống " + d.name + ".");
                    }
                    catch (e) { }
            }
        }
    } }, o.isDecor = function (e) { return !!i[e]; }, o.vfxCap = function () { return o.tier >= 2 ? 320 : 1 === o.tier ? 200 : 100; }, o.keepVfx = function (e) { return !!(o.tier >= 2 || !e || M()) || (i[e.type] ? 0 !== o.tier && Math.random() < o.level.vfx : !a[e.type] || o.tier > 0); };
    var x = { 2: 3, 1: 0, 0: 0 }, D = [];
    function P(e, t, n) { if (!e || !t)
        return !1; var r = e.x - t.x, i = e.y - t.y; return r * r + i * i <= n * n; }
    function E(t, n) { var r = e.Camera, i = e.Renderer; return !(r && i && i.w > 0 && i.h > 0) || t >= r.x - 64 && t <= r.x + i.w + 64 && n >= r.y - 64 && n <= r.y + i.h + 64; }
    o.remoteSpell = function (t, n, r, i) { if (!t)
        return "full"; var a = e.SceneWorld && e.SceneWorld.player; if (!a || M())
        return "full"; var u = "aura" === t.shape || "self" === t.shape ? n : r && r.target ? r.target : r, f = e.Targeting, l = !(i && f && f.thuDich && !f.thuDich(i)), c = r && r.target === a || l && (P(n, a, Math.max(200, (t.range || 0) + 40)) || P(u, a, 200)); if (!(c || u && E(u.x, u.y) || n && E(n.x, n.y)))
        return "skip"; var h = o.remoteTier(); if (0 === h && !c)
        return "cham"; if (!t.vfx)
        return "full"; for (var d = ("undefined" != typeof performance && performance.now ? performance.now() : Date.now()) / 1e3, s = D.length - 1; s >= 0; s--)
        D[s] <= d && D.splice(s, 1); return !c && D.length >= (x[h] || 0) ? 0 === h ? "skip" : "lite" : (D.push(d + function (e) { return Math.min(4, (e.delay || 0) + (e.hitDelay || 0) + 1.2); }(t)), "full"); }, o.phuTroi = function (e) { return !!M() || !e && o.tier >= 2; }, o.loeManHinh = function (e) { return !e || M(); };
    var W = null;
    function R() { return W ? W.tier : o.tier; }
    o.tierThat = R, o.veNguoiKhac = function (e) { if (e && !W) {
        var t = r[r.indexOf(o.level) + 1];
        if (!t || M())
            return !1;
        W = { tier: o.tier, level: o.level }, o.level = t, o.tier = t.tier;
    }
    else
        !e && W && (o.tier = W.tier, o.level = W.level, W = null); return !!W; }, o.tranGon = function (e) { return !e && R() <= 1 && !M(); }, o.chamNguoi = function () { return 0 === o.remoteTier() && !M(); };
    var L = "pntt_an_nguoi", H = [{ id: 0, name: "Hiện tất cả" }, { id: 1, name: "Chỉ đồng đội" }, { id: 2, name: "Ẩn hết" }], F = function () { var e = +t.store.get(L, 0); return 1 === e || 2 === e ? e : 0; }();
    o.nguoiMode = function () { return F; }, o.nguoiLabel = function () { return H[F].name; }, o.nguoiDat = function (e) { return H[e] ? (F = e, t.store.set(L, F), F) : F; }, o.nguoiNext = function () { return o.nguoiDat((F + 1) % H.length); }, o.anNguoi = function (t) { if (0 === F || !t || M())
        return !1; var n = e.Targeting, r = e.Gateway; return !(n && n.thuDich && n.thuDich(t) || 1 === F && r && r.partyMember && r.partyMember(t.id)); }, o.anCua = function (t) { if (0 === F || null == t || M())
        return !1; var n = e.Gateway; if (!n || String(t) === String(n.selfId))
        return !1; var r = n.remotes && n.remotes[t]; return r ? o.anNguoi(r) : !(1 === F && n.partyMember && n.partyMember(t)); }, o.NEAR_R = 240, o.anNguoiXa = function (t, n) { if (0 !== R() || !t || !n || M())
        return !1; var r = t.x - n.x, i = t.y - n.y; if (r * r + i * i <= o.NEAR_R * o.NEAR_R)
        return !1; var a = e.Targeting, u = e.Gateway; return !(a && a.thuDich && a.thuDich(t) || u && u.partyMember && u.partyMember(t.id)); }, o.anChieuBoss = function () { var e = R(); return (0 === e || 1 === e && o.crowd) && !M(); }, o.anBayXa = function (t, n) { if (0 !== R() || null == t)
        return !1; var r = e.Gateway, i = r && r.remotes && r.remotes[t]; return !!i && o.anNguoiXa(i, n); }, o.boDonXa = function (t) { return !(!o.crowd || M() || P(t, e.SceneWorld && e.SceneWorld.player, 200)); }, o.resetSpellBudget = function () { D.length = 0; }, f(u(t.store.get(n, o.phone ? "thap" : "binh_thuong")) || u("binh_thuong"));
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #6: Palette, WORLD_THEME, WORLD, setWorldTheme
// ============================================================================
!function (e) {
    "use strict";
    e.Palette = { SKIN: { light: { name: "Sáng", base: "#f0c49a", shade: "#cd9a6e", deep: "#a97a4f", hi: "#ffe0bd", line: "#6d4227" }, tan: { name: "Ngăm", base: "#d6a072", shade: "#ac7748", deep: "#875a34", hi: "#f0c194", line: "#5b3418" }, pale: { name: "Nhợt", base: "#f7ddc4", shade: "#d5b294", deep: "#b28e6f", hi: "#fff2e4", line: "#7d5236" }, demon: { name: "Ma Tộc", base: "#3e354c", shade: "#292336", deep: "#17131f", hi: "#6f5e82", line: "#09080d" }, ngoc_cot: { name: "Ngọc Cốt", base: "#f8e4d6", shade: "#dcbfad", deep: "#b8978a", hi: "#fff6f0", line: "#7b5848", note: "Da trắng hồng như ngọc, thân thể đã gột trọc khí." }, mat_ong: { name: "Mật Ong", base: "#e4af78", shade: "#c28953", deep: "#9b6739", hi: "#f8d2a3", line: "#5f391a", note: "Da vàng mật ong, nắng gió đường tu luyện." }, dong_co: { name: "Đồng Cổ", base: "#b97e51", shade: "#955f38", deep: "#6f4326", hi: "#d89e70", line: "#432412", note: "Da đồng hun của người luyện thể, rắn như đồng cổ." }, tram_huong: { name: "Trầm Hương", base: "#8c5a3b", shade: "#6d4027", deep: "#4f2b18", hi: "#ac7751", line: "#2b150a", note: "Da nâu trầm, người phương Nam hay kẻ khổ tu." }, bang_co: { name: "Băng Cơ", base: "#e5edf6", shade: "#c1cede", deep: "#9aa9bc", hi: "#f8fbff", line: "#55627a", note: "Da lạnh trắng ánh lam — băng cơ ngọc cốt." }, xich_ma: { name: "Xích Ma", base: "#a3324a", shade: "#76233b", deep: "#4a1329", hi: "#d6727e", line: "#1d0610", note: "Da đỏ thẫm ngả tía của ma thần — chỉ có khi hoá thân." }, kim_than: { name: "Kim Thân", base: "#c48a24", shade: "#9a6812", deep: "#68400a", hi: "#eec050", line: "#34200a", note: "Da vàng đồng của thân thể cường hoá — chỉ có khi hoá thân." } }, HAIR: { hac: { name: "Hắc Phát", base: "#2b2733", shade: "#171420", deep: "#0a0910", hi: "#443d54", hi2: "#5e5570", line: "#0d0b12" }, nau: { name: "Nâu Trà", base: "#5b3c26", shade: "#3b2515", deep: "#24150c", hi: "#7d5636", hi2: "#a3754e", line: "#20130a" }, lam: { name: "Lam Ám", base: "#33445f", shade: "#1f2b40", deep: "#131c2b", hi: "#4d6688", hi2: "#6884ab", line: "#111a28" }, lan_thanh: { name: "Ngọc Lam", base: "#155b63", shade: "#0c3d4d", deep: "#071f32", hi: "#3bb9b4", hi2: "#82e4d7", line: "#051421" }, bach: { name: "Bạch Phát", base: "#ded7c9", shade: "#b0a897", deep: "#8d8574", hi: "#f4f1e8", hi2: "#ffffff", line: "#6b6355" }, ngan: { name: "Ngân Tuyết", base: "#aab7c5", shade: "#7d8b9b", deep: "#5d6a78", hi: "#d6dfe9", hi2: "#eef3f8", line: "#48525d" }, chu: { name: "Chu Sa", base: "#7d3029", shade: "#571c18", deep: "#39100d", hi: "#a54c3c", hi2: "#c96b52", line: "#2c0d0b" }, tu: { name: "Tử Yên", base: "#604372", shade: "#432c55", deep: "#281a38", hi: "#9062a3", hi2: "#b790c5", line: "#1a1025" } }, OUTFIT: { thanh_y: { name: "Thanh Y", base: "#468a5e", shade: "#2f6647", deep: "#1f4631", hi: "#78b789", trim: "#d2e9da", belt: "#294f38", line: "#12281c" }, lam_y: { name: "Lam Y", base: "#33589a", shade: "#233f73", deep: "#182a4e", hi: "#5980c0", trim: "#e8ebee", belt: "#c8a14a", line: "#0d1830" }, bach_y: { name: "Bạch Y", base: "#e6e8e6", shade: "#bac1ca", deep: "#8a92a1", hi: "#fbfbf6", trim: "#86b0d2", belt: "#3b5e9b", line: "#4b5364" }, hac_y: { name: "Hắc Y", base: "#272d41", shade: "#1a1f2f", deep: "#0f121d", hi: "#3d465f", trim: "#9199a8", belt: "#56392a", line: "#07080d" }, lan_thanh_y: { name: "Lan Thánh Y", base: "#15927d", shade: "#0c695f", deep: "#07433e", hi: "#45cbb2", trim: "#d6e8e7", belt: "#425c66", line: "#07313a" }, tu_quang_y: { name: "Tử Quang Y", base: "#6843a1", shade: "#482c73", deep: "#2d1a4b", hi: "#9871d4", trim: "#bda4e3", belt: "#2d1a4b", line: "#1b0e2c" }, huyet_anh_y: { name: "Huyết Ảnh Y", base: "#8c1a2a", shade: "#62101d", deep: "#3b0913", hi: "#c23844", trim: "#252029", belt: "#252029", line: "#1c050a" }, chi_ton_kiem_y: { name: "Chí Tôn Kiếm Y", base: "#404957", shade: "#2d3440", deep: "#1b2029", hi: "#606b78", trim: "#c6ad78", belt: "#11151c", line: "#11151c" }, hoat_tu_y: { name: "Hoạt Tử Y", base: "#393849", shade: "#272837", deep: "#191a27", hi: "#535063", trim: "#d51b42", belt: "#111922", line: "#10101a" }, nam_tu_y: { name: "Nam Tư Y", base: "#b9162c", shade: "#881027", deep: "#570c25", hi: "#e83b3e", trim: "#f6b72e", belt: "#171521", line: "#240d20" }, vuong_lam_y: { name: "Vương Lâm Y", base: "#3b3743", shade: "#2b2935", deep: "#1b1b25", hi: "#57515e", trim: "#cfced9", belt: "#aa3040", line: "#101017" }, quan_dui: { name: "Quần Đùi", base: "#17191f", shade: "#0b0c10", deep: "#07080b", hi: "#30343d", trim: "#30343d", belt: "#07080b", line: "#07080b" }, ao_thon_lac: { name: "Áo Thôn Lạc", base: "#56666a", shade: "#43545a", deep: "#35464a", hi: "#788781", trim: "#b5a27c", belt: "#856344", line: "#26343a" }, lu_hanh_moc: { name: "Lữ Hành Mộc", base: "#c8bb9b", shade: "#b9ad91", deep: "#a99d82", hi: "#e1d5b6", trim: "#ad6348", belt: "#72503a", line: "#716953" }, huyen_cot_y: { name: "Huyền Cốt Y", base: "#298fd0", shade: "#206fa6", deep: "#174c78", hi: "#6bc5ee", trim: "#b2e1ed", belt: "#174c78", line: "#102a46" }, bach_kim_an_dien_bao: { name: "Bạch Kim Ẩn Diện Bào", base: "#e5e1da", shade: "#aaa7a5", deep: "#77727a", hi: "#fffaf0", trim: "#e0b957", belt: "#9b6a1e", line: "#403b42" }, nam_y_bao: { name: "Nam Y Bào", base: "#9d1f32", shade: "#6f1325", deep: "#3b0b18", hi: "#d94a50", trim: "#e3ae42", belt: "#241923", line: "#210812" } }, AURA: { none: null, qi_ring: { name: "Vòng Chân Khí", core: "#bff3d8", glow: "#5fd8a4", deep: "#2a9d6f" }, qi_mote: { name: "Linh Vụ", core: "#e8f6c9", glow: "#a8dd63", deep: "#5e9a2c" } }, EYE: { iris: "#2c2a33", white: "#f4efe6", spark: "#ffffff" }, SHOE: { base: "#4a3a28", shade: "#31251a", hi: "#6b5439", line: "#1c1409" }, METAL: { base: "#b7bcc4", shade: "#7d838d", hi: "#e6eaf0", line: "#4a4e56" }, PANTS: { base: "#6b5f4c", shade: "#4c4335", line: "#252016" }, WORLD_THEMES: { moc: { id: "moc", name: "Thuỷ Mặc", grass: { base: "#5d8347", d1: "#4c6e39", d2: "#6d9553", d3: "#7ea862", line: "#3a5630" }, dirt: { base: "#8b7350", d1: "#77613f", d2: "#9c8461", d3: "#a99070", line: "#5b4a30" }, stone: { base: "#8a867b", d1: "#726e64", d2: "#9d998e", d3: "#b0aca1", line: "#4e4b44" }, water: { base: "#35708c", d1: "#295a72", d2: "#4a8fa9", d3: "#7fc0d3", line: "#1c4155" }, pebble: { base: "#a2947a", d1: "#8b7d64", d2: "#b8ab93", d3: "#cfc4ae", line: "#6a5e49" }, cliff: { base: "#6e685d", d1: "#565046", d2: "#847d70", d3: "#9a9285", line: "#33302a" }, wood: { base: "#8a6740", d1: "#6d4f2e", d2: "#a07c52", d3: "#b8946a", line: "#412d18" }, bamboo: { base: "#93a35c", d1: "#75844a", d2: "#adba76", line: "#4a5530" }, thatch: { base: "#b59a5c", d1: "#967c45", d2: "#cdb478", d3: "#e0cb96", line: "#5e4c28" }, pine: { dark: "#2d5233", base: "#3c6b3f", light: "#4f8a4d", hi: "#6aa55f", line: "#1b3320" }, bark: { base: "#5a4029", shade: "#3d2a18", hi: "#75563a", line: "#241708" }, flower: ["#e8dfa0", "#e5b7c9", "#d8dce8", "#e2a86a"], shadow: "rgba(18,14,10,0.32)", sky: "#20291f" }, tuoi: { id: "tuoi", name: "Tươi Rực", grass: { base: "#3ba31c", d1: "#287913", d2: "#57bd2e", d3: "#84d24d", line: "#175c0d" }, dirt: { base: "#c0a870", d1: "#a3894f", d2: "#d5bd8a", d3: "#e8d7a8", line: "#786034" }, stone: { base: "#b8b0a8", d1: "#948c84", d2: "#cfc8c0", d3: "#e4ded6", line: "#5c4f3e" }, water: { base: "#2f96ae", d1: "#1f7186", d2: "#4dbccb", d3: "#96e4e8", line: "#11536a" }, pebble: { base: "#c4b48c", d1: "#a89a73", d2: "#dbcda9", d3: "#f0e5c8", line: "#7b6d4c" }, cliff: { base: "#8d8578", d1: "#6c655a", d2: "#a89f90", d3: "#c2b9a8", line: "#3e3830" }, wood: { base: "#a37842", d1: "#7c5729", d2: "#c19558", d3: "#d9b075", line: "#472e15" }, bamboo: { base: "#a9c256", d1: "#85a03c", d2: "#c8de7e", line: "#516629" }, thatch: { base: "#d0ae5f", d1: "#ab8a40", d2: "#e8cd87", d3: "#f8e7ae", line: "#6a5324" }, pine: { dark: "#1c6b28", base: "#2c8a35", light: "#46ab48", hi: "#7bd063", line: "#0d3f17" }, bark: { base: "#6d4b29", shade: "#492f17", hi: "#8f6839", line: "#281808" }, flower: ["#ffe86b", "#ff9dbe", "#e6f0ff", "#ff9a4a"], shadow: "rgba(10,22,8,0.30)", sky: "#1c3a20" }, tuoi_moi: { id: "tuoi_moi", name: "Tươi Rực Mới", grass: { base: "#63ad45", d1: "#3f8033", d2: "#7bc45a", d3: "#a0d875", line: "#2b6428" }, dirt: { base: "#d5ac6b", d1: "#b98850", d2: "#e7c27f", d3: "#f2d89c", line: "#86623b" }, stone: { base: "#a9a18f", d1: "#817b6d", d2: "#c2baa5", d3: "#d9d1bc", line: "#625b4d" }, water: { base: "#4fc3a0", d1: "#2f947e", d2: "#70d7b5", d3: "#a9ead5", line: "#226d60" }, pebble: { base: "#c7b58c", d1: "#a18e69", d2: "#ddcba4", d3: "#efe2c2", line: "#776548" }, cliff: { base: "#a99576", d1: "#806f59", d2: "#c0ac89", d3: "#d8c59f", line: "#594b3b" }, wood: { base: "#a66f3d", d1: "#774821", d2: "#c58c50", d3: "#dfa96c", line: "#4b2b16" }, bamboo: { base: "#9fbd51", d1: "#76943a", d2: "#c1d973", line: "#4a6228" }, thatch: { base: "#d2ab58", d1: "#a67e37", d2: "#e9ca7c", d3: "#f5dfa4", line: "#684c24" }, pine: { dark: "#267238", base: "#359447", light: "#55b65a", hi: "#82d575", line: "#164b25" }, bark: { base: "#704b2d", shade: "#4b2f1b", hi: "#956840", line: "#2d1a0e" }, flower: ["#ffe477", "#f6a9c4", "#edf2ff", "#ffad61"], shadow: "rgba(20,38,18,0.28)", sky: "#315e39" }, thanh_nha: { id: "thanh_nha", name: "Thanh Nhã", grass: { base: "#7a9a6b", d1: "#68865b", d2: "#8cab7b", d3: "#96b384", line: "#54704a" }, dirt: { base: "#c1a884", d1: "#a99071", d2: "#d0ba9a", d3: "#d4c2a6", line: "#8a7458" }, stone: { base: "#a6a49b", d1: "#8d8b83", d2: "#b8b6ad", d3: "#c0beb5", line: "#6a6860" }, water: { base: "#5e97a3", d1: "#4e848f", d2: "#71a8b2", d3: "#82b4bc", line: "#3a6470" }, pebble: { base: "#beb298", d1: "#a69a81", d2: "#cfc4ad", d3: "#d5ccb8", line: "#847a64" }, cliff: { base: "#9a9285", d1: "#7f776b", d2: "#aea698", d3: "#b4aca0", line: "#5d564c" }, wood: { base: "#957450", d1: "#7a5c3d", d2: "#a98a66", d3: "#bd9f7d", line: "#523c27" }, bamboo: { base: "#9aad70", d1: "#7f9158", d2: "#b2c58c", line: "#5b6b3e" }, thatch: { base: "#c3a770", d1: "#a68c59", d2: "#d5bf8e", d3: "#e2d0a8", line: "#6f5b39" }, pine: { dark: "#3f6a45", base: "#4e8054", light: "#649867", hi: "#84b283", line: "#2c4a32" }, bark: { base: "#6b503a", shade: "#4f3a28", hi: "#85694f", line: "#33251a" }, flower: ["#ecdfa8", "#e8c0cc", "#dfe5ee", "#e9be93"], shadow: "rgba(30,28,22,0.22)", sky: "#2b3a2f" }, huyen_mac: { id: "huyen_mac", name: "Huyền Mặc", grass: { base: "#3c6b2e", d1: "#2e5623", d2: "#487f36", d3: "#57923f", line: "#1c3a16" }, dirt: { base: "#6b4f2c", d1: "#573f22", d2: "#7e5f36", d3: "#8f6d3f", line: "#38260f" }, stone: { base: "#4e5560", d1: "#3d434c", d2: "#5d6672", d3: "#6c7583", line: "#262b33" }, water: { base: "#1d5670", d1: "#133f55", d2: "#2a6f8c", d3: "#3d8ba6", line: "#0a2839" }, pebble: { base: "#7a6a4e", d1: "#63553c", d2: "#8f7d5c", d3: "#9d8a67", line: "#453a27" }, cliff: { base: "#4a4438", d1: "#393428", d2: "#5b5446", d3: "#6a6252", line: "#211d15" }, wood: { base: "#5e3d1d", d1: "#472c13", d2: "#744d27", d3: "#875b2f", line: "#2a1708" }, bamboo: { base: "#6d7f2f", d1: "#566525", d2: "#83973c", line: "#343d15" }, thatch: { base: "#8a6a2c", d1: "#6e5320", d2: "#a5813b", d3: "#b8934a", line: "#46320f" }, pine: { dark: "#12351a", base: "#1e4d25", light: "#2c6a30", hi: "#3f8a3c", line: "#0a1f0f" }, bark: { base: "#3f2a17", shade: "#2a1a0d", hi: "#57381f", line: "#170d05" }, flower: ["#d8c95e", "#d47a9e", "#9fb6d8", "#e08a3c"], shadow: "rgba(6,8,6,0.42)", sky: "#121a12" } }, WORLD: null, UI: { ink: "#241c14", parchment: "#e6d9ba", wood: "#3b2c1f", gold: "#c9a45c", jade: "#6f9c78", blood: "#a3453b", qi: "#5b93b8" } }, e.Palette.WORLD_THEME = "moc", e.Palette.WORLD = e.Palette.WORLD_THEMES.moc, e.Palette.setWorldTheme = function (a) { var d = e.Palette.WORLD_THEMES[a]; return d ? (e.Palette.WORLD_THEME = a, e.Palette.WORLD = d, a) : e.Palette.WORLD_THEME; }, e.Palette.nextWorldTheme = function () { var a = Object.keys(e.Palette.WORLD_THEMES), d = a.indexOf(e.Palette.WORLD_THEME); return a[(d + 1) % a.length]; };
    var a = ["grass", "dirt", "stone", "water", "pebble", "cliff", "wood"];
    function d(e) { var a = parseInt(e.slice(1), 16); return [a >> 16 & 255, a >> 8 & 255, 255 & a]; }
    function n(e) { return .299 * e[0] + .587 * e[1] + .114 * e[2]; }
    function b(e) { var b = 0, i = 0, h = 0; a.forEach(function (a) { var c, t = e[a], f = d(t.base); b += n(f), i += (c = f, Math.max(c[0], c[1], c[2]) - Math.min(c[0], c[1], c[2])), h += n(d(t.d3 || t.d2)) - n(d(t.d1)); }); var c = a.length; return { L: b / c, S: i / c, C: h / c }; }
    var i = {};
    e.Palette.heSoTong = function (a) { if (a = a || e.Palette.WORLD_THEME, i[a])
        return i[a]; var d = b(e.Palette.WORLD_THEMES.moc), n = e.Palette.WORLD_THEMES[a], h = { sang: 1, dam: 1, tuong: 1, giua: d.L, dongNhat: !0 }; if (n && "moc" !== a) {
        var c = b(n);
        h.sang = c.L / d.L, h.dam = c.S / d.S, h.tuong = 1 + .5 * (c.C / d.C - 1), h.dongNhat = !1;
    } return i[a] = h, h; }, e.Palette.tongAnh = function (a) { var d = e.Palette.heSoTong(); if (d.dongNhat)
        return a; for (var n = d.sang, b = d.dam, i = d.tuong, h = d.giua, c = 0; c < a.length; c += 4)
        if (0 !== a[c + 3]) {
            var t = a[c], f = a[c + 1], s = a[c + 2], l = .299 * t + .587 * f + .114 * s, o = ((l - h) * i + h) * n, m = o + (t - l) * b, r = o + (f - l) * b, g = o + (s - l) * b;
            a[c] = m < 0 ? 0 : m > 255 ? 255 : m, a[c + 1] = r < 0 ? 0 : r > 255 ? 255 : r, a[c + 2] = g < 0 ? 0 : g > 255 ? 255 : g;
        } return a; }, e.Palette.tongCanvas = function (a, d, n) { if (!e.Palette.heSoTong().dongNhat && a && a.getImageData)
        try {
            var b = a.getImageData(0, 0, d, n);
            e.Palette.tongAnh(b.data), a.putImageData(b, 0, 0);
        }
        catch (e) { } }, e.Palette.pick = function (a, d, n) { var b = e.Palette[a] || {}; return b[d] || b[n] || null; }, function () { var a = e.Palette, d = a.SKIN.kim_than; function n(e) { return [parseInt(e.substr(1, 2), 16), parseInt(e.substr(3, 2), 16), parseInt(e.substr(5, 2), 16)]; } function b(e, a, d) { for (var b = n(e), i = n(a), h = "#", c = 0; c < 3; c++) {
        var t = Math.round(b[c] + (i[c] - b[c]) * d);
        h += (t < 16 ? "0" : "") + t.toString(16);
    } return h; } a.mixHex = b, Object.keys(a.SKIN).forEach(function (e) { if ("xich_ma" !== e && 0 !== e.indexOf("kim_")) {
        var n = a.SKIN[e];
        a.SKIN["kim_" + e] = { name: "Kim " + n.name, base: b(n.base, d.base, .62), shade: b(n.shade, d.shade, .62), deep: b(n.deep, d.deep, .62), hi: b(n.hi, d.hi, .62), line: b(n.line, d.line, .5), note: "Da " + n.name + " nhuốm vàng kim — chỉ có khi hoá thân." };
    } }), Object.keys(a.HAIR).forEach(function (e) { if (0 !== e.indexOf("kim_")) {
        var d = a.HAIR[e];
        a.HAIR["kim_" + e] = { name: "Kim " + d.name, base: d.base, shade: d.shade, deep: d.deep, line: d.line, hi: b(d.hi, "#ffe58a", .62), hi2: b(d.hi2 || d.hi, "#fff4c0", .78) };
    } }), a.kimHoa = function (e) { return e.skin = a.SKIN["kim_" + e.skin] ? "kim_" + e.skin : "kim_than", a.HAIR["kim_" + e.hairColor] && (e.hairColor = "kim_" + e.hairColor), e.kimHoa = 1, e; }; var i = "#c0582a", h = "#8e3a18", c = "#5e220c", t = "#f09a5a", f = "#2e0e04"; a.SKIN.dong_than = { name: "Đồng Thân", base: i, shade: h, deep: c, hi: t, line: f, note: "Da đồng đỏ nung của Man Tượng Pháp Thân — chỉ có khi hoá thân." }, Object.keys(a.SKIN).forEach(function (e) { if ("xich_ma" !== e && 0 !== e.indexOf("kim_") && 0 !== e.indexOf("dong_")) {
        var d = a.SKIN[e];
        a.SKIN["dong_" + e] = { name: "Đồng " + d.name, base: b(d.base, i, .7), shade: b(d.shade, h, .7), deep: b(d.deep, c, .7), hi: b(d.hi, t, .7), line: b(d.line, f, .5), note: "Da " + d.name + " nhuốm đồng đỏ — chỉ có khi hoá thân." };
    } }), a.SKIN.u_minh_quy = { name: "U Minh Quỷ", base: "#6a5a86", shade: "#4a3e64", deep: "#2e2442", hi: "#9a8ab8", line: "#0c0814", note: "Da tím xám như xác quỷ — chỉ có khi hoá thân." }, Object.keys(a.HAIR).forEach(function (e) { if (0 !== e.indexOf("kim_") && 0 !== e.indexOf("dong_")) {
        var d = a.HAIR[e];
        a.HAIR["dong_" + e] = { name: "Đồng " + d.name, base: d.base, shade: d.shade, deep: d.deep, line: d.line, hi: b(d.hi, "#ff9a50", .62), hi2: b(d.hi2 || d.hi, "#ffd0a0", .78) };
    } }), a.dongHoa = function (e) { return e.skin = a.SKIN["dong_" + e.skin] ? "dong_" + e.skin : "dong_than", a.HAIR["dong_" + e.hairColor] && (e.hairColor = "dong_" + e.hairColor), e.dongHoa = 1, e; }; }();
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #7: Pixel, r, dot, blk
// ============================================================================
!function (t) {
    "use strict";
    var e = t.Pixel = {};
    function n(t) { if (a._c || "function" != typeof t.rect || "function" != typeof t.fill || "function" != typeof t.getTransform)
        return !1; var e = t.getTransform(); return !!e && "number" == typeof e.a && 0 === e.b && 0 === e.c && e.a % 1 == 0 && e.d % 1 == 0 && e.e % 1 == 0 && e.f % 1 == 0; }
    e.r = function (t, e, n, a, l, r) { !r || a <= 0 || l <= 0 || (t.fillStyle = r, t.fillRect(0 | e, 0 | n, 0 | a, 0 | l)); }, e.dot = function (t, e, n, a) { t.fillStyle = a, t.fillRect(0 | e, 0 | n, 1, 1); }, e.blk = function (t, e, n, a, l, r, i) { e |= 0, n |= 0, l |= 0, (a |= 0) <= 0 || l <= 0 || (i && (t.fillStyle = i, t.fillRect(e, n - 1, a, 1), t.fillRect(e, n + l, a, 1), t.fillRect(e - 1, n, 1, l), t.fillRect(e + a, n, 1, l)), r && (t.fillStyle = r, t.fillRect(e, n, a, l))); }, e.taper = function (t, e, n, a, l, r, i, o) { if (!((r |= 0) <= 0)) {
        var c, f, h, u = r > 1 ? r - 1 : 1;
        for (c = 0; c < r; c++)
            (f = Math.round(a + c / u * (l - a))) <= 0 || (h = Math.round(e - f / 2), i && (t.fillStyle = i, t.fillRect(h, n + c | 0, f, 1)), o && (t.fillStyle = o, t.fillRect(h - 1, n + c | 0, 1, 1), t.fillRect(h + f, n + c | 0, 1, 1)));
        if (o) {
            var d = Math.round(a), s = Math.round(l);
            t.fillStyle = o, t.fillRect(Math.round(e - d / 2), n - 1 | 0, d, 1), t.fillRect(Math.round(e - s / 2), n + r | 0, s, 1);
        }
    } }, e.ellipse = function (t, e, a, l, r, i, o) { var c, f, h; if (!(l <= 0 || r <= 0))
        if ((i || o) && n(t)) {
            if (i) {
                for (t.beginPath(), c = -r; c <= r; c++)
                    (h = Math.floor(l * Math.sqrt(Math.max(0, 1 - c * c / (r * r))) + .5)) > 0 && t.rect(Math.round(e - h), Math.round(a + c), 2 * h, 1);
                t.fillStyle = i, t.fill();
            }
            if (o) {
                for (t.beginPath(), c = -r; c <= r; c++)
                    (h = Math.floor(l * Math.sqrt(Math.max(0, 1 - c * c / (r * r))) + .5)) <= 0 || (f = Math.round(e - h), t.rect(f - 1, Math.round(a + c), 1, 1), t.rect(f + 2 * h, Math.round(a + c), 1, 1));
                t.fillStyle = o, t.fill();
            }
        }
        else
            for (c = -r; c <= r; c++)
                (h = Math.floor(l * Math.sqrt(Math.max(0, 1 - c * c / (r * r))) + .5)) <= 0 || (f = Math.round(e - h), i && (t.fillStyle = i, t.fillRect(f, Math.round(a + c), 2 * h, 1)), o && (t.fillStyle = o, t.fillRect(f - 1, Math.round(a + c), 1, 1), t.fillRect(f + 2 * h, Math.round(a + c), 1, 1))); }, e.line = function (t, e, n, a, l, r) { e |= 0, n |= 0, a |= 0, l |= 0; var i, o = Math.abs(a - e), c = e < a ? 1 : -1, f = -Math.abs(l - n), h = n < l ? 1 : -1, u = o + f, d = o >= -f, s = e, g = n; for (t.fillStyle = r; e !== a || n !== l;) {
        var v = e, M = n;
        (i = 2 * u) >= f && (u += f, e += c), i <= o && (u += o, n += h), (d ? n !== M : e !== v) && (d ? t.fillRect(Math.min(s, v), g, Math.abs(v - s) + 1, 1) : t.fillRect(s, Math.min(g, M), 1, Math.abs(M - g) + 1), s = e, g = n);
    } d ? t.fillRect(Math.min(s, e), g, Math.abs(e - s) + 1, 1) : t.fillRect(s, Math.min(g, n), 1, Math.abs(n - g) + 1); }, e.fatLine = function (t, n, a, l, r, i, o) { if (o) {
        i = Math.max(1, 0 | i);
        var c, f, h = Math.abs(l - n) >= Math.abs(r - a), u = i - 1 >> 1;
        for (c = 0; c < i; c++)
            f = c - u, h ? e.line(t, n, a + f, l, r + f, o) : e.line(t, n + f, a, l + f, r, o);
    } };
    var a = { _c: null, fillStyle: "", fillRect: function (t, e, n, a) { this._c.rect(t, e, n, a); } };
    e.gom = function (t) { return !t || a._c || "function" != typeof t.rect || "function" != typeof t.fill ? t : (t.beginPath(), a._c = t, a); }, e.to = function (t, e, n) { e === a && a._c === t && (a._c = null, n && (t.fillStyle = n, t.fill())); };
    var l = new Map, r = 4096;
    function i(t, n, a, l, r, i, o) { for (var c = n + l, f = a, h = 1; h <= i; h++) {
        var u = h * Math.PI * 2 / i, d = n + Math.cos(u) * l, s = a + Math.sin(u) * r;
        e.line(t, c, f, d, s, o), c = d, f = s;
    } }
    e.vongElip = function (t, e, a, o, c, f, h) { if (!(o < 1) && f)
        if (h = h || 28, "undefined" != typeof Path2D && n(t)) {
            var u = (o = Math.round(2 * o) / 2) + "," + (c = Math.round(2 * c) / 2) + "," + h, d = l.get(u);
            if (d)
                l.delete(u);
            else {
                var s = d = new Path2D;
                i({ fillStyle: "", fillRect: function (t, e, n, a) { s.rect(t, e, n, a); } }, r, r, o, c, h, ""), l.size >= 400 && l.delete(l.keys().next().value);
            }
            l.set(u, d);
            var g = Math.floor(e) - r, v = Math.floor(a) - r;
            t.fillStyle = f, t.translate(g, v), t.fill(d), t.translate(-g, -v);
        }
        else
            i(t, e, a, o, c, h, f); }, e.thanhAnh = function (t) { if (!t)
        return null; var e = { src: t }; if ("undefined" == typeof Image || "function" != typeof t.toDataURL)
        return e; try {
        var n = new Image;
        n.onload = function () { e.src = n; }, n.src = t.toDataURL();
    }
    catch (t) { } return e; }, e.polygon = function (t, n, a, l) { if (n && !(n.length < 2)) {
        var r, i = n.length, o = 1 / 0, c = -1 / 0;
        for (r = 0; r < i; r++)
            n[r][1] < o && (o = n[r][1]), n[r][1] > c && (c = n[r][1]);
        if (a && i >= 3) {
            var f, h, u, d, s, g, v, M = [];
            for (t.fillStyle = a, f = Math.floor(o); f <= Math.ceil(c); f++) {
                var x = f + .5;
                for (M.length = 0, r = 0, s = i - 1; r < i; s = r++)
                    h = n[s], u = n[r], h[1] > x != u[1] > x && (d = (x - h[1]) / (u[1] - h[1]), M.push(h[0] + d * (u[0] - h[0])));
                if (!(M.length < 2))
                    for (M.sort(function (t, e) { return t - e; }), r = 0; r + 1 < M.length; r += 2)
                        g = Math.round(M[r]), (v = Math.round(M[r + 1])) > g && t.fillRect(g, f, v - g, 1);
            }
        }
        if (l)
            for (r = 0; r < i; r++)
                e.line(t, n[r][0], n[r][1], n[(r + 1) % i][0], n[(r + 1) % i][1], l);
    } }, e.art = function (t, e, n, a, l) { for (var r = 0; r < a.length; r++)
        for (var i = a[r], o = 0; o < i.length; o++) {
            var c = i.charAt(o);
            if ("." !== c && " " !== c) {
                var f = l[c];
                f && (t.fillStyle = f, t.fillRect(e + o | 0, n + r | 0, 1, 1));
            }
        } }, e.noise = function (t, e, n, a, l, r, i, o) { for (var c = Math.round(a * l * (o || .12)), f = 0; f < c; f++) {
        var h = e + (r() * a | 0), u = n + (r() * l | 0);
        t.fillStyle = i[r() * i.length | 0], t.fillRect(h, u, 1, 1);
    } };
    var o = { 0: ["111", "101", "101", "101", "111"], 1: ["010", "110", "010", "010", "111"], 2: ["111", "001", "111", "100", "111"], 3: ["111", "001", "111", "001", "111"], 4: ["101", "101", "111", "001", "001"], 5: ["111", "100", "111", "001", "111"], 6: ["111", "100", "111", "101", "111"], 7: ["111", "001", "001", "010", "010"], 8: ["111", "101", "111", "101", "111"], 9: ["111", "101", "111", "001", "111"], ":": ["0", "1", "0", "1", "0"] };
    e.numWidth = function (t) { for (var e = 0, n = 0; n < t.length; n++) {
        var a = o[t.charAt(n)];
        a && (e += a[0].length + 1);
    } return Math.max(0, e - 1); }, e.num = function (t, n, a, l, r, i) { if (M(t)) {
        var c = String(null == l ? "" : l);
        v.push({ text: c, x: n + e.numWidth(c) / 2, y: a + 6, color: r, shadow: i, font: "700 7px " + e.MAP_FONT, align: "center", alpha: null == t.globalAlpha ? 1 : t.globalAlpha });
    }
    else {
        var f, h, u, d, s, g;
        for (f = i ? 0 : 1; f < 2; f++) {
            t.fillStyle = f ? r : i;
            var x = f ? 0 : 1, m = f ? 0 : 1;
            for (h = n, u = 0; u < l.length; u++)
                if (g = o[l.charAt(u)]) {
                    for (d = 0; d < g.length; d++)
                        for (s = 0; s < g[d].length; s++)
                            "1" === g[d].charAt(s) && t.fillRect(h + s + x | 0, a + d + m | 0, 1, 1);
                    h += g[0].length + 1;
                }
        }
    } };
    var c = new Map, f = 8388608, h = 0, u = Object.create(null);
    function d(t) { var e = c.get(t); return e ? (c.delete(t), c.set(t, e), e) : null; }
    function s(t, e) { for (e.bytes = e.canvas.width * e.canvas.height * 4, c.set(t, e), h += e.bytes; h > f && c.size > 1;) {
        var n = c.keys().next().value;
        h -= c.get(n).bytes, c.delete(n);
    } return e; }
    function g() { c = new Map, h = 0, w(); }
    e.textCacheClear = g, e.textCacheStats = function () { return { entries: c.size, bytes: h, budget: f }; }, e.MAP_FONT = '"Galmuri11", monospace', e.MAP_LETTER_SPACING = "1px", e.OVERLAY_LETTER_SPACING = "0.45px", e.MAP_OUTLINE = "#2b2b2b", e.SMOOTH_MAP_FONT = 'Roboto, "Segoe UI", Arial, sans-serif';
    var v = [];
    function M(e) { return !(!t.Renderer || t.Renderer.ctx !== e || !t.Renderer.dctx); }
    function x(t) { return String(t || "400 9px " + e.MAP_FONT).replace(e.MAP_FONT, e.SMOOTH_MAP_FONT); }
    var m = new Map, p = 0, y = 0, S = null;
    function w() { m && (m.forEach(function (t) { t.canvas.width = 0, t.canvas.height = 0; }), m = new Map, p = 0); }
    function T(t, n) { var a = x(t.font), l = a + "\n" + t.color + "\n" + (t.shadow || "") + "\n" + t.text, r = m.get(l); if (r)
        return m.delete(l), m.set(l, r), r; S || (S = document.createElement("canvas").getContext("2d")), S.font = a; try {
        S.letterSpacing = e.OVERLAY_LETTER_SPACING;
    }
    catch (t) { } var i = S.measureText(t.text), o = Math.max(0, i.actualBoundingBoxLeft || 0), c = Math.max(i.width, i.actualBoundingBoxRight || 0), f = i.actualBoundingBoxAscent || 9, h = i.actualBoundingBoxDescent || 3, u = document.createElement("canvas"); u.width = Math.max(1, Math.ceil((o + c) * n) + 6), u.height = Math.max(1, Math.ceil((f + h) * n) + 6); var d = 3 + o * n, s = 3 + f * n, g = u.getContext("2d"); g.setTransform(n, 0, 0, n, d, s), g.font = a, g.textAlign = "left", g.textBaseline = "alphabetic", g.lineJoin = "round"; try {
        g.letterSpacing = e.OVERLAY_LETTER_SPACING;
    }
    catch (t) { } return t.shadow && (g.strokeStyle = t.shadow, g.lineWidth = 4 / n, g.strokeText(t.text, 0, 0)), g.fillStyle = t.color, g.fillText(t.text, 0, 0), A(l, r = { canvas: u, ox: d, oy: s, adv: i.width }); }
    function A(t, e) { for (m.set(t, e), p += e.canvas.width * e.canvas.height * 4; (p > 3145728 || m.size > 600) && m.size > 1;) {
        var n = m.keys().next().value, a = m.get(n);
        m.delete(n), p -= a.canvas.width * a.canvas.height * 4, a.canvas.width = 0, a.canvas.height = 0;
    } return e; }
    e.overlayCacheSize = function () { return { items: m.size, bytes: p }; }, e.overlayQueue = function () { return v.slice(); }, e.overlayCut = function (t) { t >= 0 && t < v.length && (v.length = t); }, "undefined" != typeof document && document.fonts && document.fonts.addEventListener && document.fonts.addEventListener("loadingdone", w), e.NHAN_CAO = 10;
    var R = "700 7.8px " + e.MAP_FONT, b = "0.7px";
    function _(t, e) { var n = "nhan\n" + t.id, a = m.get(n); if (a)
        return m.delete(n), m.set(n, a), a; S || (S = document.createElement("canvas").getContext("2d")); var l = x(R); S.font = l; try {
        S.letterSpacing = b;
    }
    catch (t) { } var r = S.measureText(t.ten), i = parseFloat(b), o = r.width - i, c = Math.max(r.actualBoundingBoxAscent || 0, .95 * 7.8), f = Math.max(r.actualBoundingBoxDescent || 0, 2.34), h = Math.ceil(3.16 * e) + 2, u = Math.ceil((o + 1.92) * e) + 2 * h, d = Math.ceil((c + f) * e) + 2 * h, s = document.createElement("canvas"); s.width = u, s.height = d; var g = s.getContext("2d"), v = (u - o * e) / 2, M = h + c * e; g.setTransform(e, 0, 0, e, v, M), g.font = l, g.textAlign = "left", g.textBaseline = "alphabetic", g.lineJoin = "round", g.lineCap = "round"; try {
        g.letterSpacing = b;
    }
    catch (t) { } function p(e, n) { g.strokeStyle = e, g.lineWidth = n, g.strokeText(t.ten, 0, 0); } g.save(), g.shadowColor = t.quang, g.shadowBlur = 2.2 * e, g.globalAlpha = .9, p(t.vienNgoai, 1.92), g.restore(), p(t.vienNgoai, Math.max(1.92, 1.24 + 2 / e)), p(t.vienChu, 1.24); var y = t.mauChu, w = g.createLinearGradient(0, -6.24, 0, .78); return w.addColorStop(0, y[0]), w.addColorStop(.45, y[1]), w.addColorStop(1, y[2]), g.fillStyle = w, g.fillText(t.ten, 0, 0), A(n, { canvas: s, ox: u / 2, oy: M + 2.7 * e }); }
    function C(t, n, a) { var l = e.MAP_LETTER_SPACING || "0px", r = n + "\n" + l + "\n" + a + "\n" + t, i = d(r); if (i)
        return i; !function (t, e) { !document.fonts || u[t] || document.fonts.check(t, e) || (u[t] = !0, document.fonts.load(t, e).then(function () { g(); })); }(n, t); var o = document.createElement("canvas").getContext("2d"); o.font = n, o.letterSpacing = l; var c = o.measureText(t), f = Math.ceil(c.actualBoundingBoxAscent || 9), h = Math.ceil(c.actualBoundingBoxDescent || 3), v = document.createElement("canvas"); v.width = Math.max(1, Math.ceil(c.width) + 4), v.height = Math.max(1, f + h + 4); var M = v.getContext("2d", { willReadFrequently: !0 }); M.font = n, M.letterSpacing = l, M.textBaseline = "alphabetic", M.fillStyle = a, M.fillText(t, 2, 2 + f); for (var x = M.getImageData(0, 0, v.width, v.height), m = 3; m < x.data.length; m += 4)
        x.data[m] = x.data[m] >= 160 ? 255 : 0; return M.clearRect(0, 0, v.width, v.height), M.putImageData(x, 0, 0), s(r, { canvas: v, width: v.width, baseline: 2 + f }); }
    e.nhan = function (t, n, a, l) { M(t) ? v.push({ nhan: l, x: n, y: a, alpha: null == t.globalAlpha ? 1 : t.globalAlpha }) : e.text(t, n, a - 2.7, l.ten, l.mauChu[1], l.vienChu, R, "center"); }, e.flushTextOverlay = function (t, e) { if (v.length && t && e) {
        var n = (e.zoom || 1) * (e.dpr || 1);
        n !== y && (w(), y = n), t.save();
        // Bounds use the cached bitmap, including its outline/glow padding.
        // Other compositing modes and outer shadows/filters can affect pixels
        // outside that rectangle, so keep their original drawing behavior.
        var canCull = n > 0 && "source-over" === t.globalCompositeOperation && !t.shadowBlur && !t.shadowOffsetX && !t.shadowOffsetY && (!t.filter || "none" === t.filter), width = t.canvas.width, height = t.canvas.height, alpha = t.globalAlpha, drawnAlpha = alpha, drawnScale = null;
        for (var a = 0; a < v.length; a++) {
            var l = v[a], nextAlpha = null == l.alpha ? 1 : +l.alpha;
            // Canvas ignores invalid alpha assignments. Preserve that logical
            // state even when the entry itself never reaches the display.
            nextAlpha >= 0 && nextAlpha <= 1 && (alpha = nextAlpha);
            if (canCull && 0 === alpha)
                continue;
            var image, dx, dy, dw, dh, scale;
            if (l.img)
                image = l.img, dx = l.x, dy = l.y, dw = l.w, dh = l.h, scale = n;
            else if (l.nhan) {
                var r = _(l.nhan, n);
                image = r.canvas, dx = Math.round(l.x * n - r.ox), dy = Math.round(l.y * n - r.oy), dw = image.width, dh = image.height, scale = 1;
            }
            else if (l.text) {
                var i = T(l, n), o = l.align || "left", c = "center" === o ? l.x - i.adv / 2 : "right" === o ? l.x - i.adv : l.x;
                image = i.canvas, dx = Math.round(c * n - i.ox), dy = Math.round(l.y * n - i.oy), dw = image.width, dh = image.height, scale = 1;
            }
            else
                continue;
            if (canCull && (dx * scale >= width || dy * scale >= height || (dx + dw) * scale <= 0 || (dy + dh) * scale <= 0))
                continue;
            drawnAlpha !== alpha && (t.globalAlpha = alpha, drawnAlpha = alpha), drawnScale !== scale && (t.setTransform(scale, 0, 0, scale, 0, 0), drawnScale = scale);
            l.img ? t.drawImage(image, dx, dy, dw, dh) : t.drawImage(image, dx, dy);
        }
        t.restore(), v.length = 0;
    }
    else
        v.length = 0; }, e.text = function (t, n, a, l, r, i, o, c) { if (l = String(null == l ? "" : l), o = o || "400 9px " + e.MAP_FONT, c = c || "left", M(t))
        v.push({ text: l, x: n, y: a, color: r, shadow: i, font: o, align: c, alpha: null == t.globalAlpha ? 1 : t.globalAlpha });
    else {
        var f = i ? function (t, n, a) { var l = n + "\n" + (e.MAP_LETTER_SPACING || "0px") + "\n" + a + "\n" + t + "\nO", r = d(l); if (r)
            return r; var i = C(t, n, a), o = C(t, n, e.MAP_OUTLINE), c = document.createElement("canvas"); c.width = i.canvas.width + 4, c.height = i.canvas.height + 4; for (var f = c.getContext("2d"), h = -2; h <= 2; h++)
            for (var u = -2; u <= 2; u++)
                (u || h) && f.drawImage(o.canvas, 2 + u, 2 + h); return f.drawImage(i.canvas, 2, 2), s(l, { canvas: c, width: i.width, baseline: i.baseline, pad: 2 }); }(l, o, r) : C(l, o, r), h = Math.round(n);
        "center" === c ? h -= Math.floor(f.width / 2) : "right" === c && (h -= f.width);
        var u = f.pad || 0;
        t.drawImage(f.canvas, h - u, Math.round(a) - f.baseline - u);
    } }, e.mapImage = function (t, e, n, a, l, r, i) { a && l > 0 && r > 0 && (M(t) ? v.push({ img: a, x: e, y: n, w: l, h: r, alpha: null == i ? null == t.globalAlpha ? 1 : t.globalAlpha : i }) : t.drawImage(a, e, n, l, r)); }, e.overlayScale = function () { var e = t.Renderer; return e ? (e.zoom || 1) * (e.dpr || 1) : 1; }, e.textWidth = function (t, n) { return C(String(null == t ? "" : t), n || "400 9px " + e.MAP_FONT, "#000000").width; };
    var E = {};
    e.mapTextWidth = function (t, n) { t = String(null == t ? "" : t); var a = (n = n || "400 9px " + e.MAP_FONT) + String.fromCharCode(10) + t; if (null != E[a])
        return E[a]; var l = document.createElement("canvas").getContext("2d"); l.font = x(n); try {
        l.letterSpacing = e.OVERLAY_LETTER_SPACING;
    }
    catch (t) { } return E[a] = l.measureText(t).width, E[a]; }, e.textWidthFor = function (t, n, a) { return M(t) ? e.mapTextWidth(n, a) : e.textWidth(n, a); }, e.grassTuft = function (t, n, a, l, r) { e.r(t, n, a - 1, 1, 3, l), e.r(t, n - 1, a, 1, 2, r), e.r(t, n + 1, a, 1, 2, r); };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #8: TieuXaArt, arr, cv, c
// ============================================================================
!function (a) {
    "use strict";
    var r = a.TieuXaArt = {}, t = a.Utils, o = a.Pixel, e = "#150e08", n = 12, h = 10;
    function f(a) { return (a = Math.round(a)) < 0 ? 0 : a > 255 ? 255 : a; }
    function i(a) { var r = parseInt(a.slice(1), 16); return [r >> 16 & 255, r >> 8 & 255, 255 & r]; }
    function l(a, r, t) { var o = i(a), e = i(r); return function (a) { return "#" + ((1 << 24) + (f(a[0]) << 16) + (f(a[1]) << 8) + f(a[2])).toString(16).slice(1); }([o[0] + (e[0] - o[0]) * t, o[1] + (e[1] - o[1]) * t, o[2] + (e[2] - o[2]) * t]); }
    function c(a) { var r = { k: l(a, "#0b0604", .66), d: l(a, "#0b0604", .4), m: a, l: l(a, "#fff6e0", .26), h: l(a, "#fff6e0", .58) }; return r.arr = [r.k, r.d, r.m, r.l, r.h], r; }
    var u = [[0, 2], [3, 1]];
    function d(a, r, t, o) { var e = 4 * r + .9 * (u[1 & o][1 & t] / 4 - .375); return a.arr[e < .5 ? 0 : e < 1.5 ? 1 : e < 2.5 ? 2 : e < 3.5 ? 3 : 4]; }
    function s(a) { var r = 0 | a || 1; return function () { return (r = 1103515245 * r + 12345 & 2147483647) / 2147483647; }; }
    function p(a, r, o, e) { var n = t.canvas(a, r); this.cv = n.canvas, this.c = n.ctx, this.W = a, this.H = r, this.ox = o, this.oy = e, this.x0 = 1e9, this.y0 = 1e9, this.x1 = -1e9, this.y1 = -1e9; }
    function x(a, r, t) { a.r(r, t, 2, 2, "#8c867a"), a.px(r, t, "#d8d2c4"), a.px(r + 1, t + 2, "rgba(10,6,2,0.45)"); }
    function g(a, r, t, o, e, n, h, f) { var i, c, u, d, p = s(h), g = t; for (i = 0; i < e.length; i++) {
        for (d = e[i], a.r(r, g, o, d, i % 2 ? n.m : l(n.m, n.l, .2)), a.r(r, g, o, 1, n.l), a.r(r, g + d - 1, o, 1, n.d), u = Math.round(o / 9), c = 0; c < u; c++)
            a.r(r + 3 + p() * (o - 12), g + 2 + p() * (d - 5), 3 + 9 * p(), 1, l(n.m, n.d, .7));
        for (c = 0; c < 2; c++)
            a.r(r + 6 + p() * (o - 14), g + 1, 1, d - 2, n.d);
        if (p() > .55) {
            var m = r + 8 + p() * (o - 18), v = g + (d >> 1);
            a.el(m, v, 2, 1, n.d), a.px(m - 1, v, n.k);
        }
        !1 !== f && (x(a, r + 2, g + 2), x(a, r + o - 4, g + 2)), g += d;
    } }
    function m(a, r, t, o, n, h, f) { var i, c; for (a.r(r - 1, t, 1, n, e), a.r(r + o, t, 1, n, e), c = 0; c < n; c++)
        for (i = 0; i < o; i++)
            a.px(r + i, t + c, i + (c >> 1) & 1 ? h : f); a.r(r, t, 1, n, l(h, "#ffffff", .35)); }
    function v(a, r, t, o, n, h) { var f, i; for (a.sphere(r, t, o, n, h, { lx: -.5, ly: -.7 }), i = 2 - n; i < n - 1; i += 2)
        for (f = 2 - o; f < o - 1; f += 3)
            f / o * (f / o) + i / n * (i / n) < .72 && a.px(r + f + (i >> 1 & 1), t + i, "rgba(60,40,10,0.22)"); a.l(r - .55 * o, t + 1, r + .1 * o, t + .55 * n, l(h.m, h.d, .6)), a.l(r + .25 * o, t - .4 * n, r + .62 * o, t + .2 * n, l(h.m, h.d, .5)), a.pg([[r - 4, t - n], [r + 4, t - n], [r + 7, t - n - 5], [r + 1, t - n - 8], [r - 6, t - n - 4]], h.l, e), a.r(r - 5, t - n - 2, 11, 2, "#6e4c22"), a.r(r - 5, t - n - 2, 11, 1, "#a07838"); }
    function M(a, r, t, o, n, h) { var f; for (a.r(r - 1, t, 3, 2, e), a.r(r, t, 1, 2, n), f = -2; f <= 2; f++)
        a.r(r + f, t + 2, 1, o - Math.abs(f), 1 & f ? h : n), a.px(r + f, t + 2 + o - Math.abs(f), e); }
    function b(a, r, t, o, e, n, h) { var f, i = s(e), l = r, c = t; for (f = 0; f < o; f++) {
        var u = l + Math.round(6 * (i() - .5)), d = c + 3 + Math.round(3 * i());
        a.l(l, c, u, d, n), h && a.px(u + 1, d, h), l = u, c = d;
    } }
    p.prototype.ext = function (a, r, t, o) { a < this.x0 && (this.x0 = a), r < this.y0 && (this.y0 = r), t > this.x1 && (this.x1 = t), o > this.y1 && (this.y1 = o); }, p.prototype.r = function (a, r, t, o, e) { !e || t <= 0 || o <= 0 || (a = Math.round(a), r = Math.round(r), t = Math.round(t), o = Math.round(o), this.c.fillStyle = e, this.c.fillRect(this.ox + a, this.oy + r, t, o), this.ext(a, r, a + t, r + o)); }, p.prototype.px = function (a, r, t) { this.r(a, r, 1, 1, t); }, p.prototype.l = function (a, r, t, e, n) { o.line(this.c, this.ox + Math.round(a), this.oy + Math.round(r), this.ox + Math.round(t), this.oy + Math.round(e), n), this.ext(Math.min(a, t), Math.min(r, e), Math.max(a, t) + 1, Math.max(r, e) + 1); }, p.prototype.fat = function (a, r, t, e, n, h) { o.fatLine(this.c, this.ox + Math.round(a), this.oy + Math.round(r), this.ox + Math.round(t), this.oy + Math.round(e), n, h), this.ext(Math.min(a, t) - n, Math.min(r, e) - n, Math.max(a, t) + n, Math.max(r, e) + n); }, p.prototype.pg = function (a, r, t) { var e, n = []; for (e = 0; e < a.length; e++)
        n.push([this.ox + Math.round(a[e][0]), this.oy + Math.round(a[e][1])]), this.ext(a[e][0] - 1, a[e][1] - 1, a[e][0] + 1, a[e][1] + 1); o.polygon(this.c, n, r, t); }, p.prototype.el = function (a, r, t, e, n) { o.ellipse(this.c, this.ox + Math.round(a), this.oy + Math.round(r), t, e, n, null), this.ext(a - t - 1, r - e - 1, a + t + 1, r + e + 1); }, p.prototype.elo = function (a, r, t, o, n, h) { this.el(a, r, t + 1, o + 1, h || e), this.el(a, r, t, o, n); }, p.prototype.frame = function (a, r, t, o, e) { this.r(a - 1, r - 1, t + 2, 1, e), this.r(a - 1, r + o, t + 2, 1, e), this.r(a - 1, r, 1, o, e), this.r(a + t, r, 1, o, e); }, p.prototype.sphere = function (a, r, t, o, n, h) { var f = null == (h = h || {}).lx ? -.55 : h.lx, i = null == h.ly ? -.65 : h.ly, l = .52, c = Math.sqrt(f * f + i * i + l * l); f /= c, i /= c, l /= c; var u, s, p, x, g, m, v, M, b, y, w = h.top ? 0 : o, k = {}; for (u = -o; u <= w; u++)
        for (x = u / o, s = -(p = Math.floor(t * Math.sqrt(Math.max(0, 1 - x * x)) + .5)); s <= p; s++)
            m = (g = s / t) * f + x * i + Math.sqrt(Math.max(0, 1 - g * g - x * x)) * l, this.px(a + s, r + u, d(n, Math.max(0, Math.min(1, .5 * m + .55)), a + s, r + u)), k[s + 512 + "," + (u + 512)] = 1; if (null !== h.lo) {
        var _, T = [[1, 0], [-1, 0], [0, 1], [0, -1]], X = {};
        for (v in k) {
            var I = v.split(",");
            for (s = +I[0] - 512, u = +I[1] - 512, M = 0; M < 4; M++)
                k[_ = (b = s + T[M][0]) + 512 + "," + ((y = u + T[M][1]) + 512)] || X[_] || (X[_] = 1, this.px(a + b, r + y, h.lo || e));
        }
    } }, p.prototype.cyl = function (a, r, t, o, n, h) { var f, i, l, c; for (f = 0; f < t; f++)
        for (c = -.62 * (l = 2 * ((f + .5) / t - .5)) + .5 * Math.sqrt(Math.max(0, 1 - l * l)), i = 0; i < o; i++)
            this.px(a + f, r + i, d(n, Math.max(0, Math.min(1, .5 * c + .55)), a + f, r + i)); null !== h && (this.r(a - 1, r, 1, o, h || e), this.r(a + t, r, 1, o, h || e)); };
    var y = { trang: { mau: "#ece8dc", wood: c("#8a6a3e"), metal: c("#6f6c68"), rope: ["#e8dfc4", "#b9aa84"], sack: c("#d8c89c"), sack2: c("#cdbd90"), banh: { go: c("#8a6a3e"), nan: c("#9a7646"), tire: c("#4c4c54"), hub: c("#7a766e"), gem: "#e8e0cc" }, co: { w: 34, h: 20, hem: "#b6ae98", duoi: !1, huyHieu: "thoi" }, cotY: -130, tassel: ["#ece8dc", "#b9b2a0"] }, luc: { mau: "#58b85c", wood: c("#5a3a22"), metal: c("#3f7a4a"), rope: ["#c9b27a", "#8d7648"], tarp: c("#7ea652"), brace: c("#3f8a52"), banh: { go: c("#6a4a2a"), nan: c("#7a5632"), tire: c("#3b4a42"), hub: c("#4f7a5a"), gem: "#9be6a2" }, co: { w: 38, h: 22, hem: "#2f7a3a", duoi: !1, huyHieu: "thoi" }, cotY: -146, tassel: ["#58b85c", "#2e7a38"] }, do: { mau: "#d8442e", wood: c("#7a4a2a"), metal: c("#a8782a"), rope: ["#d9b04a", "#9a6a1c"], lacq: c("#b02a1e"), roof: c("#9e2418"), brass: c("#d9b04a"), banh: { go: c("#8e2a1c"), nan: c("#c03626"), tire: c("#332b2b"), hub: c("#d9b04a"), gem: "#ffd36a" }, co: { w: 44, h: 26, hem: "#8c1f14", duoi: !0, huyHieu: "tron" }, cotY: -168, tassel: ["#d8442e", "#d9b04a"] }, vang: { mau: "#f0c43a", wood: c("#4a2e1a"), metal: c("#b8892a"), rope: ["#f0cc66", "#b8892a"], black: c("#2a160e"), gold: c("#e0b440"), crim: c("#c02a3a"), banh: { go: c("#d9b04a"), nan: c("#2a160e"), tire: c("#b8892a"), hub: c("#f0cc66"), gem: "#e83a4a" }, co: { w: 56, h: 34, hem: "#a8791c", duoi: !0, huyHieu: "rong" }, cotY: -186, tassel: ["#f0c43a", "#c02a3a"] } };
    function w(a, r, t, o, n) { var h, f, i, u, d = n ? c(l(t.go.m, "#000000", .36)) : t.go, s = n ? c(l(t.nan.m, "#000000", .36)) : t.nan, p = n ? c(l(t.tire.m, "#000000", .3)) : t.tire, x = n ? c(l(t.hub.m, "#000000", .34)) : t.hub; for (a.el(0, 0, r + 1, r + 1, e), a.el(0, 0, r, r, p.m), f = 3.4; f < 5; f += .06)
        a.px(Math.round(Math.cos(f) * (r - .7)), Math.round(Math.sin(f) * (r - .7)), p.h); for (f = .1; f < 1.9; f += .07)
        a.px(Math.round(Math.cos(f) * (r - .7)), Math.round(Math.sin(f) * (r - .7)), p.k); for (a.el(0, 0, r - 3, r - 3, d.m), h = 0; h < 8; h++)
        f = o + h * Math.PI / 4, i = Math.cos(f), u = Math.sin(f), a.l(Math.round(i * (r - 8)), Math.round(u * (r - 8)), Math.round(i * (r - 4)), Math.round(u * (r - 4)), d.d), a.r(Math.round(Math.cos(f + .39) * (r - 1.6)) - 1, Math.round(Math.sin(f + .39) * (r - 1.6)) - 1, 2, 2, n ? p.m : p.l); for (a.el(0, 0, r - 8, r - 8, d.k), h = 0; h < 8; h++) {
        f = o + h * Math.PI / 4, i = Math.cos(f);
        var g = -(u = Math.sin(f)), m = i, v = r - 7;
        a.pg([[5 * i + 1.9 * g, 5 * u + 1.9 * m], [i * v + 1.2 * g, u * v + 1.2 * m], [i * v - 1.2 * g, u * v - 1.2 * m], [5 * i - 1.9 * g, 5 * u - 1.9 * m]], s.m, null), a.l(5 * i + 1.9 * g, 5 * u + 1.9 * m, i * v + 1.2 * g, u * v + 1.2 * m, s.l), a.l(5 * i - 1.9 * g, 5 * u - 1.9 * m, i * v - 1.2 * g, u * v - 1.2 * m, s.d);
    } for (a.el(0, 0, 7, 7, e), a.el(0, 0, 6, 6, x.m), a.el(-1, -1, 4, 4, x.l), h = 0; h < 3; h++)
        f = 1 * o + h * Math.PI * 2 / 3, a.r(Math.round(4.2 * Math.cos(f)) - 1, Math.round(4.2 * Math.sin(f)) - 1, 2, 2, x.k); a.el(0, 0, 2, 2, n ? l(t.gem, "#000000", .4) : t.gem), a.px(-1, -1, "#ffffff"); }
    function k(a, r, t) { var o, e = r ? 20 : 22, h = 2 * e + 6, f = 2 * e + 6, i = new p(h * n, f, 0, 0); for (o = 0; o < n; o++)
        i.ox = o * h + (h >> 1), i.oy = f >> 1, w(i, e, a, o / n * (Math.PI / 4), r); return { cv: i.cv, n: n, fw: h, fh: f, x0: -(h >> 1), y0: -(f >> 1) }; }
    function _(a) { var r, t, o = a.co, n = o.w, f = o.h, i = n + 8, l = f + 10 + 16, u = new p(n + 4, f + 20, 2, 2), s = c(a.mau), x = o.hem; for (t = 0; t < f; t++)
        for (r = 0; r < n; r++)
            u.px(r, t, d(s, .78 - t / f * .34 + .05 * Math.sin(.5 * r), r, t)); u.r(0, 0, n, 2, s.h), u.r(0, f - 2, n, 2, x), u.r(0, 0, 2, f, x); var g = Math.round(.42 * n), m = f >> 1; if ("thoi" === o.huyHieu)
        u.pg([[g, m - 6], [g + 6, m], [g, m + 6], [g - 6, m]], x, e), u.pg([[g, m - 3], [g + 3, m], [g, m + 3], [g - 3, m]], s.h, null);
    else if (u.elo(g, m, 8, 8, x, e), u.el(g, m, 6, 6, s.m), u.el(g - 1, m - 1, 3, 3, s.h), "rong" === o.huyHieu)
        for (u.l(g - 6, m + 2, g - 2, m - 5, x), u.l(g - 2, m - 5, g + 3, m - 1, x), u.l(g + 3, m - 1, g + 6, m + 4, x), t = 0; t < 4; t++)
            u.px(g - 5 + 3 * t, m + 7, x); if (o.duoi)
        for (t = 0; t < f; t++)
            for (r = n - Math.round(Math.abs(t - f / 2) < f / 2 ? 7 * (1 - Math.abs(t - f / 2) / (f / 2)) : 0); r < n; r++)
                u.c.clearRect(u.ox + r, u.oy + t, 1, 1); var v, b, y, w = new p(i * h, l, 0, 0); for (v = 0; v < h; v++) {
        var k = v / h * Math.PI * 2;
        for (b = 0; b < n; b++)
            y = Math.round(5 * Math.sin(k - .17 * b) * Math.pow(b / n, 1.05)), w.c.drawImage(u.cv, u.ox + b, u.oy, 1, f + 4, v * i + 2 + b, 13 + y, 1, f + 4);
        if (a.co.duoi) {
            var _ = 13 + Math.round(5 * Math.sin(k - 2) * .4) + f;
            w.ox = v * i + 2, w.oy = 0, M(w, 4, _, 6, a.tassel[0], a.tassel[1]);
        }
    } return { cv: w.cv, n: h, fw: i, fh: l, x0: -2, y0: -13 }; }
    function T(a, r, t) { var o, n = new p(40, 56, 20, 4), h = c(a); for (n.r(0, 0, 1, 6, e), n.r(-5, 6, 11, 3, e), n.r(-4, 6, 9, 2, t), n.sphere(0, 20, 9, 12, h, { lx: -.4, ly: -.5 }), o = -6; o <= 6; o += 3)
        n.l(Math.round(.9 * o), 10, Math.round(.9 * o), 30, l(a, "#000000", .45)); return n.r(-6, 15, 13, 1, r), n.r(-7, 25, 15, 1, r), n.r(-5, 33, 11, 3, e), n.r(-4, 33, 9, 2, t), M(n, 0, 36, 10, t, r), n.px(-4, 14, "#fff6d0"), n.px(-5, 16, "#fff6d0"), { cv: n.cv, x0: -20, y0: -4, fw: 40, fh: 56, hx: 0, hy: 0 }; }
    function X(a, r) { var t = new p(2 * r, 2 * r, r, r), o = t.c.createRadialGradient(r, r, 0, r, r, r); return o.addColorStop(0, "rgba(" + a + ",0.85)"), o.addColorStop(.35, "rgba(" + a + ",0.35)"), o.addColorStop(1, "rgba(" + a + ",0)"), t.c.fillStyle = o, t.c.fillRect(0, 0, 2 * r, 2 * r), { cv: t.cv, x0: -r, y0: -r, fw: 2 * r, fh: 2 * r }; }
    function I(a) { var r = new p(24, 24, 12, 12), t = r.c.createRadialGradient(12, 12, 0, 12, 12, 11); return t.addColorStop(0, "rgba(" + a + ",0.8)"), t.addColorStop(.6, "rgba(" + a + ",0.4)"), t.addColorStop(1, "rgba(" + a + ",0)"), r.c.fillStyle = t, r.c.fillRect(0, 0, 24, 24), { cv: r.cv, x0: -12, y0: -12, fw: 24, fh: 24 }; }
    function G(a, r, t, o, n, h, f) { a.fat(r, t, o, n, 5, e), a.fat(r, t, o, n, 3, f ? h.m : h.d), a.l(r, t - 1, o, n - 1, f ? h.l : h.m); }
    function P(a, r, t, o, n, h) { a.cyl(r - 1, t, 3, o - t, n), a.sphere(r, t - 1, 2, 2, h, { lo: e }); }
    function q(a, r) { var t, o, n, h, f, i = r.wood, l = r.metal; for (G(a, 30, -44, 99, -29, i, !0), G(a, 30, -37, 97, -22, i, !1), a.r(55, -41, 5, 11, e), a.r(56, -40, 3, 9, i.d), a.r(94, -46, 7, 31, e), a.r(95, -45, 5, 29, i.m), a.r(95, -45, 1, 29, i.l), t = 0; t < 14; t++)
        a.r(95, 2 * t - 44, 5, 1, r.rope[1 & t]); for (M(a, 98, -15, 12, r.tassel[0], r.tassel[1]), a.r(-75, -49, 114, 12, e), a.r(-74, -48, 112, 10, i.m), a.r(-74, -48, 112, 1, i.l), a.r(-74, -47, 112, 1, i.h), a.r(-74, -39, 112, 1, i.d), t = -68; t < 34; t += 17)
        a.r(t, -46, 1, 7, i.d); for (x(a, -72, -45), x(a, 34, -45), a.r(-71, -37, 102, 5, e), a.r(-70, -36, 100, 4, i.k), a.r(-70, -36, 100, 1, i.d), o = 0; o < 3; o++)
        for (h = 30 - 7 * o, n = -1; n <= 1.001; n += .05)
            f = (6 + 1.6 * o) * (1 - n * n) - 32 + .8 * o, a.r(n * h - 12, f, 2, 2, 0 === o ? l.l : l.m), a.r(n * h - 12, f + 2, 2, 1, l.k); a.r(-17, -35, 10, 11, e), a.r(-16, -34, 8, 9, l.d), a.r(-16, -34, 8, 1, l.l), x(a, -15, -31), x(a, -11, -31), a.r(-71, -33, 5, 12, e), a.r(-70, -33, 3, 11, i.d), a.pg([[28, -49], [42, -47], [42, -38], [28, -36]], i.d, e), x(a, 31, -45), x(a, 36, -43); }
    function H(a, r) { var t, o, e, n = []; for (t = 0; t < a.length; t++)
        o = a[t], e = a[(t + 1) % a.length], (o[1] <= r && e[1] > r || e[1] <= r && o[1] > r) && n.push(o[0] + (r - o[1]) * (e[0] - o[0]) / (e[1] - o[1])); return n.length < 2 ? null : (n.sort(function (a, r) { return a - r; }), [n[0], n[n.length - 1]]); }
    function S(a, r, t, o, n, h) { var f, i, l, c, u, d, p, x, g, m, v, M, b, y = (h = h || {}).step || 6, w = h.tw || 8, k = 0, _ = s(h.seed || 5); for (a.pg(r, n.d, e), f = t - 1; f > o; f -= y, k++)
        if (i = H(r, f - 2))
            for (v = Math.ceil(i[0]) + 1, M = Math.floor(i[1]) - 1, b = (f - o) / (t - o), l = v - (1 & k ? w >> 1 : 0); l < M; l += w)
                if (c = Math.max(l, v), !((u = Math.min(l + w, M)) <= c)) {
                    for (g = _() > .82 ? n.d : _() > .55 ? n.l : n.m, b < .25 && (g = _() > .5 ? n.l : n.h), a.r(c, f - y + 2, u - c, y - 3, g), a.r(c, f - y + 2, u - c, 1, n.h), d = c; d < u; d++)
                        p = (d + .5 - (l + w / 2)) / (w / 2), (x = Math.round((h.scale ? 3.2 : 2) * Math.sqrt(Math.max(0, 1 - p * p)))) > 0 && a.r(d, f - y + 2 + y - 3, 1, x, g), a.px(d, f - y + 2 + y - 3 + x, n.k);
                    a.r(Math.min(u, l + w) - 1, f - y + 3, 1, y - 3, n.d);
                } if (a.pg(r, null, e), h.ridge) {
        var T = h.gold, X = h.ridge[0], I = h.ridge[1], G = h.ridge[2];
        for (a.r(X, G - 1, I - X, 4, e), a.r(X, G, I - X, 2, T.m), a.r(X, G, I - X, 1, T.h), m = X + 4; m < I - 2; m += 7)
            a.r(m, G - 3, 2, 3, T.m);
        a.pg([[X, G + 2], [X - 6, G - 6], [X - 2, G - 7], [X + 3, G - 1]], T.m, e), a.pg([[I, G + 2], [I + 6, G - 6], [I + 2, G - 7], [I - 3, G - 1]], T.m, e);
    } if (h.eave && (i = H(r, t - 1)))
        for (a.r(Math.round(i[0]) + 2, t + 1, Math.round(i[1] - i[0]) - 4, 2, "rgba(0,0,0,0.38)"), m = Math.round(i[0]) + 6; m < i[1] - 4; m += 9)
            a.elo(m, t - 3, 2, 2, h.eave.m, e), a.px(m - 1, t - 4, h.eave.h); }
    var A = { trang: [function (a, r) { var t = r.wood; P(a, -66, r.cotY, -86, t, r.metal), q(a, r), g(a, -64, -86, 80, [10, 9, 10, 9], t, 11), a.r(-64, -86, 5, 38, t.d), a.r(-64, -86, 1, 38, t.m), a.r(11, -86, 5, 38, t.d), a.r(15, -86, 1, 38, t.k), a.frame(-64, -86, 80, 38, e), m(a, -45, -86, 4, 38, r.rope[0], r.rope[1]), m(a, -11, -86, 4, 38, r.rope[0], r.rope[1]), a.r(-47, -64, 8, 3, "#6e4c22"), a.r(-47, -64, 8, 1, "#a07838"), a.r(-13, -64, 8, 3, "#6e4c22"), a.r(-13, -64, 8, 1, "#a07838"), a.r(-35, -74, 15, 10, e), a.r(-34, -73, 13, 8, "#efe4c4"), a.r(-34, -73, 13, 1, "#fff8e4"), a.r(-34, -66, 13, 1, "#cbbf9a"), a.el(-27, -69, 2, 2, "#c0302a"), a.px(-28, -70, "#e86a5a"), v(a, -44, -92, 20, 11, r.sack), v(a, -10, -90, 17, 10, r.sack2); }, function (a, r, t) { b(a, -30, -86, 7, 3, "#120a05", "#cfa86a"), b(a, -58, -72, 5, 8, "#120a05", "#cfa86a"), a.pg([[-66, -60], [-62, -62], [-62, -57]], "#b08a52", e), t >= 2 && (b(a, 2, -82, 9, 21, "#120a05", "#cfa86a"), a.pg([[-26, -73], [-12, -75], [-10, -64], [-24, -62]], "#1a0d06", "#0b0603"), a.pg([[-14, -76], [-9, -80], [-11, -73]], "#b08a52", e), a.pg([[-27, -62], [-22, -58], [-19, -63]], "#b08a52", e), a.el(-40, -96, 12, 6, "rgba(0,0,0,0.28)"), a.l(-52, -88, -34, -86, "#5a3a22")); }], luc: [function (a, r) { var t, o, n, h, f, i, u = r.wood, d = r.brace; for (P(a, -66, r.cotY, -74, u, r.metal), q(a, r), g(a, -64, -74, 84, [9, 8, 9], u, 23), a.frame(-64, -74, 84, 26, e), t = 0; t < 3; t++)
                n = [-54, -22, 8][t], a.r(n, -74, 6, 26, e), a.r(n + 1, -74, 4, 26, d.m), a.r(n + 1, -74, 1, 26, d.h), x(a, n + 2, -71), x(a, n + 2, -54); for (a.r(-64, -62, 84, 3, e), a.r(-63, -62, 82, 2, d.d), a.r(-63, -62, 82, 1, d.l), a.sphere(-22, -74, 50, 44, r.tarp, { top: !0 }), o = -4; o <= 4; o++)
                for (f = 0; f < .96; f += .018)
                    i = 50 * Math.sqrt(1 - f * f) * (o / 4.4), h = -74 - 44 * f, a.px(-22 + i, h, l(r.tarp.m, r.tarp.k, .55)), o < 0 && a.px(-22 + i + 1, h, r.tarp.h); for (a.r(-72, -78, 101, 4, e), a.r(-71, -77, 99, 3, r.tarp.d), a.r(-71, -77, 99, 1, r.tarp.l), n = -66; n < 24; n += 13)
                a.r(n, -75, 3, 7, e), a.r(n + 1, -75, 1, 7, r.rope[0]), a.r(n - 1, -69, 5, 2, r.rope[1]); for (o = 0; o < 2; o++) {
                for (f = .34 + .38 * o, i = Math.round(50 * Math.sqrt(1 - f * f)), h = Math.round(-74 - 44 * f), a.r(-22 - i, h - 1, 2 * i + 1, 3, e), a.r(-22 - i, h, 2 * i + 1, 2, r.rope[1]), a.r(-22 - i, h, 2 * i + 1, 1, r.rope[0]), t = 3 - i; t < i - 2; t += 7)
                    a.px(-22 + t, h + 1, e);
                a.r((o ? 14 : -18) - 22, h - 1, 4, 4, r.rope[0]);
            } a.l(-56, -100, -46, -108, r.tarp.h), a.l(-54, -98, -44, -106, r.tarp.l), function (a, r, t) { a.r(30, t, 1, 8, "#6e4c22"), a.sphere(30, -66, 4, 5, c("#c9a03a"), {}), a.sphere(30, -72, 3, 3, c("#7ca33a"), {}), a.r(30, -56, 1, 6, "#c0302a"), a.r(29, -56, 3, 2, "#c0302a"); }(a, 0, -80); }, function (a, r, t) { if (b(a, -34, -72, 6, 4, "#120a05", "#8a6a3e"), a.pg([[-36, -100], [-30, -104], [-27, -97], [-33, -94]], "#1f2f18", "#0d1608"), a.l(-37, -100, -42, -98, r.tarp.k), a.l(-26, -102, -22, -105, r.tarp.k), t >= 2) {
                a.pg([[-8, -104], [4, -96], [-1, -86], [-12, -92], [-13, -100]], "#1a2610", "#0b1206");
                for (var o = 0; o < 6; o++)
                    a.l(2 * o - 12, 4 * (1 & o) - 92, 3 * o - 14, 5 * (1 & o) - 86, r.tarp.d);
                b(a, 6, -73, 8, 12, "#120a05", "#8a6a3e"), a.pg([[-60, -66], [-54, -68], [-52, -60], [-58, -58]], "#1a0d06", "#0b0603"), a.el(-32, -84, 14, 8, "rgba(0,0,0,0.25)");
            } }], do: [function (a, r) { var t, o, n = r.lacq, h = r.brass, f = r.roof; for (P(a, -66, r.cotY, -100, r.wood, r.metal), q(a, r), function (a, r, t, o, n, h) { var f, i, c = h.lacq, u = h.brass; for (a.r(-63, -81, 82, 34, e), i = 0; i < n; i++)
                a.r(r, t + i, o, 1, d(c, .78 - i / n * .5, r, t + i)); for (a.r(r, t, o, 2, c.h), a.r(r, -51, o, 3, c.k), f = 0; f < 2; f++) {
                var s = 38 * f - 54;
                for (a.r(s, -74, 28, 18, c.k), a.r(s + 1, -73, 26, 16, c.d), a.r(s + 2, -72, 24, 14, l(c.m, c.d, .35)), a.r(s + 1, -73, 26, 1, c.l), i = 0; i < 3; i++)
                    a.l(s + 6 + 7 * i, -68, s + 9 + 7 * i, -70, u.m), a.l(s + 9 + 7 * i, -70, s + 11 + 7 * i, -67, u.m), a.px(s + 6 + 7 * i, -68, u.h);
                a.l(s + 5, -62, s + 28 - 6, -62, u.d), a.l(s + 5, -61, s + 28 - 6, -61, u.m);
            } var p = [[r, t], [10, t], [r, -57], [10, -57]]; for (f = 0; f < 4; f++)
                a.r(p[f][0], p[f][1], 8, 9, e), a.r(p[f][0] + 1, p[f][1] + 1, 6, 7, u.m), a.r(p[f][0] + 1, p[f][1] + 1, 6, 1, u.h), x(a, p[f][0] + 2, p[f][1] + 3); a.r(-27, -72, 10, 14, e), a.r(-26, -71, 8, 12, u.m), a.r(-26, -71, 8, 2, u.h), a.el(-22, -58, 3, 3, u.d), a.el(-22, -58, 2, 2, e), a.r(-23, -67, 2, 4, e); }(a, -62, -80, 80, 32, r), a.r(-62, -100, 80, 20, "#240c08"), a.r(-62, -100, 80, 6, "#14060a"), o = -60; o < 18; o += 6)
                a.r(o, -98, 1, 5, 1 & o ? h.m : n.m); for (t = 0; t < 4; t++)
                o = [-62, -36, -10, 12][t], a.cyl(o, -100, 5, 20, n), a.r(o - 1, -100, 7, 3, h.m), a.r(o - 1, -100, 7, 1, h.h), a.r(o - 1, -83, 7, 3, h.m); a.r(-65, -104, 86, 5, e), a.r(-64, -103, 84, 3, n.d), a.r(-64, -103, 84, 1, h.l), S(a, [[-92, -111], [-88, -105], [-80, -102], [36, -102], [44, -105], [48, -111], [14, -128], [-58, -128]], -102, -128, f, { step: 6, tw: 8, seed: 7, ridge: [-58, 14, -128], gold: h, eave: h }), S(a, [[-60, -133], [-56, -128], [-50, -126], [6, -126], [12, -128], [16, -133], [-6, -146], [-38, -146]], -126, -146, f, { step: 6, tw: 8, seed: 9, ridge: [-38, -6, -146], gold: h }), a.r(-23, -153, 3, 7, h.m), a.r(-23, -153, 1, 7, h.h), a.sphere(-22, -158, 4, 4, h, {}); }, function (a, r, t) { b(a, -40, -80, 6, 6, "#120a05", "#d9b04a"), b(a, 0, -78, 5, 9, "#120a05", "#d9b04a"), a.r(-30, -111, 8, 5, "#1a0806"), a.px(-30, -111, "#4a120c"), a.l(-31, -106, -22, -106, "#4a120c"), t >= 2 && (a.r(-4, -118, 10, 7, "#1a0806"), a.r(-6, -113, 14, 4, "#1a0806"), a.px(8, -112, "#c8402e"), b(a, -22, -131, 6, 14, "#1a0806", "#d9b04a"), a.pg([[-56, -78], [-48, -80], [-46, -70], [-54, -68]], "#1a0806", "#0b0403"), a.l(-55, -77, -49, -75, "#8a6a3e"), a.el(-20, -96, 14, 6, "rgba(0,0,0,0.3)")); }], vang: [function (a, r) { var t, o, n, h = r.black, f = r.gold, i = r.crim; for (P(a, -66, r.cotY, -104, r.wood, r.metal), q(a, r), a.r(-63, -81, 82, 34, e), o = 0; o < 32; o++)
                a.r(-62, -80 + o, 80, 1, d(h, .62 - o / 32 * .45, -62, -80 + o)); for (a.r(-62, -80, 80, 3, f.m), a.r(-62, -80, 80, 1, f.h), a.r(-62, -52, 80, 4, f.d), a.r(-62, -52, 80, 1, f.m), a.r(-62, -80, 3, 32, f.m), a.r(15, -80, 3, 32, f.d), a.r(-62, -80, 1, 32, f.h), o = 0; o < 4; o++)
                for (t = 0; t < 9; t++)
                    (n = 8 * t - 56 + 4 * (1 & o)) > 8 || n > -26 && n < -2 && o > 0 && o < 3 || (a.l(n, 5 * o - 72, n + 3, 5 * o - 70, f.m), a.l(n + 3, 5 * o - 70, n + 6, 5 * o - 72, f.m), a.px(n + 3, 5 * o - 70, f.h)); for (a.elo(-14, -64, 8, 8, f.m, e), a.sphere(-14, -64, 6, 6, f, {}), a.sphere(-14, -64, 3, 3, c("#d8283a"), { lo: e }), a.px(-15, -65, "#ffd6dc"), a.pg([[-62, -52], [-56, -52], [-62, -46]], f.d, null), a.pg([[18, -52], [12, -52], [18, -46]], f.d, null), a.r(-62, -102, 80, 22, i.k), n = -60; n < 18; n += 5)
                a.r(n, -102, 1, 22, l(i.d, i.k, .5)); for (t = 0; t < 4; t++) {
                for (n = [-62, -36, -10, 12][t], a.cyl(n, -102, 5, 22, f), o = 0; o < 7; o++)
                    a.px(n + 1, 3 * o - 100, f.k), a.px(n + 3, 3 * o - 99, f.k);
                a.r(n - 1, -102, 7, 3, f.m), a.r(n - 1, -102, 7, 1, f.h), a.r(n - 1, -83, 7, 3, f.m);
            } for (a.r(-65, -106, 86, 5, e), a.r(-64, -105, 84, 3, f.d), a.r(-64, -105, 84, 1, f.h), n = -62; n < 16; n += 7)
                a.r(n, -102, 1, 5, f.l), a.sphere(n, -97, 1, 1, c("#fff4d8"), { lo: null }); for (S(a, [[-100, -121], [-96, -111], [-88, -107], [-80, -106], [36, -106], [44, -107], [52, -111], [56, -121], [14, -138], [-58, -138]], -106, -138, c("#d9a82e"), { step: 6, tw: 9, seed: 3, scale: !0, ridge: [-58, 14, -138], gold: f, eave: f }), S(a, [[-62, -143], [-58, -138], [-50, -136], [6, -136], [14, -138], [18, -143], [-6, -154], [-38, -154]], -136, -154, c("#d9a82e"), { step: 6, tw: 9, seed: 4, scale: !0, ridge: [-38, -6, -154], gold: f }), a.pg([[-100, -121], [-107, -129], [-104, -138], [-97, -134], [-95, -126]], f.m, e), a.pg([[-104, -138], [-100, -143], [-98, -136]], f.h, e), a.px(-100, -129, "#e83a4a"), a.l(-107, -127, -112, -124, f.d), a.l(-106, -125, -111, -121, f.d), a.pg([[56, -121], [63, -129], [60, -138], [53, -134], [51, -126]], f.m, e), a.pg([[60, -138], [56, -143], [54, -136]], f.h, e), a.px(56, -129, "#e83a4a"), a.l(63, -127, 68, -124, f.d), a.l(62, -125, 67, -121, f.d), n = -84; n < 40; n += 12)
                a.r(n, -105, 1, 5 + 3 * (n / 12 & 1), f.d), a.sphere(n, 3 * (n / 12 & 1) - 100, 1, 1, c("#fff4e0"), { lo: null }); a.r(-24, -161, 5, 8, f.m), a.r(-24, -161, 1, 8, f.h), a.pg([[-30, -157], [-22, -164], [-14, -157]], f.m, e), a.sphere(-22, -168, 5, 5, c("#fff0b8"), { lo: f.d }), a.px(-24, -170, "#ffffff"), a.px(-23, -171, "#ffffff"); }, function (a, r, t) { b(a, -48, -80, 6, 5, "#06040a", "#f0cc66"), b(a, -2, -78, 5, 11, "#06040a", "#f0cc66"), a.l(-80, -112, -72, -110, r.gold.k), a.l(-30, -128, -22, -130, r.gold.k), t >= 2 && (a.pg([[-6, -126], [6, -122], [4, -114], [-8, -118]], "#3a2208", "#1a0f04"), a.pg([[-40, -80], [-30, -82], [-28, -70], [-38, -68]], "#06040a", "#d9b04a"), b(a, -22, -150, 5, 16, "#3a2208", "#f0cc66"), a.pg([[-62, -118], [-58, -128], [-52, -118]], "#c02a3a", e), a.el(-24, -100, 16, 7, "rgba(0,0,0,0.3)")); }] }, D = { banhGan: { x: -20, y: -22 }, banhXa: { x: -4, y: -26 }, bui: { x: -16, y: -2 } }, C = { trang: { co: { x: -65, y: -127 }, khoi: { x: -30, y: -96 } }, luc: { co: { x: -65, y: -143 }, khoi: { x: -22, y: -108 } }, do: { co: { x: -65, y: -165 }, khoi: { x: -22, y: -138 }, denT: { x: -84, y: -102 }, denP: { x: 40, y: -102 } }, vang: { co: { x: -65, y: -183 }, khoi: { x: -22, y: -146 }, denT: { x: -90, y: -108 }, denP: { x: 46, y: -108 }, remT: { x: -72, y: -106 }, remP: { x: 28, y: -106 }, ngoc: { x: -22, y: -168 } } }, E = {};
    function N(a, r) { return r ? 2 * Math.floor(a / 2) : 2 * Math.ceil(a / 2); }
    function R(a, r, o, e, n, h) { var f = e - r, i = n - o, l = t.canvas(f, i); return l.ctx.drawImage(a.cv, a.ox + r, a.oy + o, f, i, 0, 0, f, i), { cv: O(l.canvas, f, i, h), x0: r, y0: o, fw: f, fh: i }; }
    function Y(a, r) { var o = t.canvas(a.cv.width, a.cv.height); return o.ctx.drawImage(a.cv, 0, 0), o.ctx.drawImage(r.cv, 0, 0), { cv: o.canvas, x0: a.x0, y0: a.y0, fw: a.fw, fh: a.fh }; }
    function O(a, r, o, e) { if (e >= 2)
        return a; var n = t.canvas(Math.max(1, r >> 1), Math.max(1, o >> 1)); return n.ctx.imageSmoothingEnabled = !0, "imageSmoothingQuality" in n.ctx && (n.ctx.imageSmoothingQuality = "high"), n.ctx.drawImage(a, 0, 0, r, o, 0, 0, r >> 1, o >> 1), n.canvas; }
    function F(a, r) { return r >= 2 || !a || (a.cv = O(a.cv, a.fw * (a.n || 1), a.fh, r)), a; }
    function Q(a, r) { var t = a + "@" + r; if (void 0 !== E[t])
        return E[t]; var o = y[a], n = A[a]; if (!o || !n)
        return E[t] = null; try {
        var h = new p(300, 280, 160, 236);
        n[0](h, o);
        var f = N(h.x0 - 2, !0), i = N(h.y0 - 2, !0), l = N(h.x1 + 2), u = N(h.y1 + 2), s = new p(300, 280, 160, 236);
        n[1](s, o, 1);
        var x = new p(300, 280, 160, 236);
        n[1](x, o, 2);
        var g = { S: r, hang: a, T: o, base: R(h, f, i, l, u, r), d1: R(s, f, i, l, u, r), d2: R(x, f, i, l, u, r), wG: F(k(o.banh, !1), r), wX: F(k(o.banh, !0), r), co: F(_(o), r), pt: Object.assign({}, D, C[a]), box: { x0: f, y0: i, x1: l, y1: u } };
        return g.b1 = Y(g.base, g.d1), g.b2 = Y(g.base, g.d2), "do" === a && (g.den = F(T("#d8342a", "#8c1f14", "#f0c43a"), r)), "vang" === a && (g.den = F(T("#f0c43a", "#a8791c", "#fff0b0"), r), g.rem = F(function (a) { var r, t, o = new p(32, 64, 16, 2), n = c("#c02a3a"); for (t = 0; t < 56; t++)
            for (r = -7; r <= 7; r++) {
                var h = .5 * Math.sin(.9 * r) + .5;
                o.px(r, t, d(n, .35 + .5 * h - t / 56 * .12, r, t));
            } for (o.r(-8, 0, 1, 56, e), o.r(8, 0, 1, 56, e), o.r(-8, 0, 17, 3, a.gold.m), o.r(-8, 0, 17, 1, a.gold.h), o.r(-8, 54, 17, 3, a.gold.m), o.r(-8, 56, 17, 1, a.gold.k), r = -7; r <= 7; r += 2)
            o.r(r, 57, 1, 4 - (r >> 1 & 1), a.gold.l); return { cv: o.cv, x0: -16, y0: -2, fw: 32, fh: 64, hx: 0, hy: 0 }; }(o), r)), E[t] = g;
    }
    catch (r) {
        return "undefined" != typeof console && console.error && console.error("[PNTT] bake xe tiêu " + a + ":", r), E[t] = null;
    } }
    function B(a) { var r = "chung@" + a; if (E[r])
        return E[r]; var t, o = { quangVang: F(X("255,226,120", 96), a), quangDo: F(X("255,120,70", 40), a), quangDen: F(X("255,230,150", 40), a), bui: F(I("196,170,120"), a), khoi: F(I("70,62,58"), a), sao: F((t = new p(11, 11, 5, 5), t.r(-1, -5, 3, 11, "rgba(255,230,140,0.55)"), t.r(-5, -1, 11, 3, "rgba(255,230,140,0.55)"), t.r(0, -4, 1, 9, "#fff6c0"), t.r(-4, 0, 9, 1, "#fff6c0"), t.r(-1, -1, 3, 3, "#ffffff"), { cv: t.cv, x0: -5, y0: -5, fw: 11, fh: 11 }), a) }; return E[r] = o; }
    function U(a, r, t, o) { a.drawImage(r.cv, (r.x0 + t) / 2, (r.y0 + o) / 2, r.fw / 2, r.fh / 2); }
    function V(a, r, t, o, e) { var n = r.cv.width / r.n, h = r.cv.height; a.drawImage(r.cv, t * n, 0, n, h, (r.x0 + o) / 2, (r.y0 + e) / 2, r.fw / 2, r.fh / 2); }
    r.dung = function (a, r) { return Q(a, r || 2); }, r.chung = function (a) { return B(a || 2); }, r.xoaCache = function () { E = {}; }, r.THEME = y, r.DIEM = C, r.mauManh = function (a) { return "trang" === a ? ["#6d4f2e", "#b8946a", "#d8c89c", "#a07838"] : "luc" === a ? ["#5a3a22", "#7a5232", "#a9c47a", "#3f8a52"] : "do" === a ? ["#7c1e16", "#b02a1e", "#d9b04a", "#8c2418"] : ["#2a160e", "#e0b440", "#f0cc66", "#c02a3a"]; }, r.DONG_XE = 6, r.GAN_XE = 180;
    var W = null, j = !1;
    r.ve = function (t, o) { var e = o.def.tieuXaHang, f = a.Renderer && a.Renderer.gfx || 2, i = Q(e, f); if (!i)
        return !1; var l = null != o.drawTime ? o.drawTime : o.animTime || 0, c = a.Quality, u = c ? c.tier : 2, d = o.dir < 0 ? -1 : 1, s = "lighter" === t.globalCompositeOperation; (function (t, o) { if (null == t.id)
        return !1; var e = a.SceneWorld; if (!e || !e.enemies)
        return !1; if (W !== o) {
        W = o;
        for (var n = 0, h = e.enemies, f = 0; f < h.length && n < r.DONG_XE; f++) {
            var i = h[f];
            i && !i.dead && i.def && i.def.tieuXa && n++;
        }
        j = n >= r.DONG_XE;
    } if (!j)
        return !1; var l = e.player; return !l || Math.abs(l.x - t.x) + Math.abs(l.y - t.y) > r.GAN_XE; })(o, l) && (u = 0), o._txT !== l && function (r, t, o, e, n) { var h = null == r._wx ? 0 : r.x - r._wx, f = null == r._wx ? 0 : r.y - r._wy, i = Math.abs(h) + Math.abs(f); if (r._wx = r.x, r._wy = r.y, r.banhGoc = ((r.banhGoc || 0) + Math.min(i, 40) / 11) % (2 * Math.PI), r._txDi = i > .35, e >= 1) {
        var l = r._bui || (r._bui = []);
        r._txDi && (!l.length || t - l[l.length - 1].t > .11) && (l.push({ x: r.x - 8 * n, y: r.y, t: t }), l.length > 6 && l.shift());
        for (var c = l.length - 1; c >= 0; c--)
            (t - l[c].t > .55 || t < l[c].t) && l.splice(c, 1);
    } var u = r.hpMax || 1; null != r._txHp && r.hp < r._txHp - .5 ? (r._txRung = t + .16, a.TieuXaFX && a.TieuXaFX.trung && a.TieuXaFX.trung(r)) : null != r._txHp && r.hp > r._txHp + .45 * u && a.TieuXaFX && a.TieuXaFX.doiChu && a.TieuXaFX.doiChu(r), r._txHp = r.hp, r._txGd = r.hp < .32 * u ? 2 : r.hp < .68 * u ? 1 : 0, r._txT = t; }(o, l, 0, u, d); var p, x, g, m = u >= 1 ? B(f) : null, v = i.pt, M = u >= 2 && m && !s, b = l < (o._txRung || 0) ? Math.sin(90 * l) > 0 ? .5 : -.5 : 0; t.save(), b && t.translate(b, 0), "vang" === e && M && (t.globalAlpha = .5 + .16 * Math.sin(2.4 * l), U(t, m.quangVang, -22, -96), t.globalAlpha = 1); var y = Math.floor(o.banhGoc % (Math.PI / 4) / (Math.PI / 4) * n) % n; if (V(t, i.wX, y, v.banhXa.x, v.banhXa.y), U(t, 1 === o._txGd ? i.b1 : 2 === o._txGd ? i.b2 : i.base, 0, 0), V(t, i.wG, y, v.banhGan.x, v.banhGan.y), i.rem) {
        var w = [v.remT, v.remP];
        for (p = 0; p < 2; p++)
            x = .09 * Math.sin(2.6 * l + 1.7 * p) + (o._txDi ? .04 : 0), t.save(), t.translate(w[p].x / 2, w[p].y / 2), t.transform(1, 0, x, 1, 0, 0), t.drawImage(i.rem.cv, i.rem.x0 / 2, i.rem.y0 / 2, i.rem.fw / 2, i.rem.fh / 2), t.restore();
    } if (i.den) {
        var k = [v.denT, v.denP];
        for (p = 0; p < 2; p++)
            x = .14 * Math.sin(2.3 * l + 2.1 * p) + (o._txDi ? .06 * Math.sin(9 * l) : 0), t.save(), t.translate(k[p].x / 2, k[p].y / 2), t.rotate(x), t.drawImage(i.den.cv, i.den.x0 / 2, i.den.y0 / 2, i.den.fw / 2, i.den.fh / 2), t.restore(), M && (t.globalAlpha = .3 + .1 * Math.sin(3.1 * l + p), U(t, "vang" === e ? m.quangDen : m.quangDo, k[p].x + Math.round(-22 * Math.sin(x)), k[p].y + 24), t.globalAlpha = 1);
    } if (t.save(), t.translate(v.co.x / 2, 0), t.scale(-1, 1), V(t, i.co, Math.floor(l / 1.4 % 1 * h) % h, 0, v.co.y), t.restore(), m && !s) {
        var _ = o._bui;
        if (_) {
            for (p = 0; p < _.length; p++) {
                var T = (l - _[p].t) / .55;
                g = m.bui, t.globalAlpha = .55 * (1 - T), t.drawImage(g.cv, (_[p].x - o.x) * d - g.fw / 4 * (1 + 1.2 * T), _[p].y - o.y - 3 - 5 * T - g.fh / 4 * (1 + 1.2 * T), g.fw / 2 * (1 + 1.2 * T), g.fh / 2 * (1 + 1.2 * T));
            }
            t.globalAlpha = 1;
        }
        if (u >= 2 && "vang" === e) {
            for (p = 0; p < 5; p++) {
                var X = 1.1 * l + 1.26 * p;
                (x = .5 + .5 * Math.sin(5 * l + 2 * p)) < .35 || (t.globalAlpha = x, U(t, m.sao, Math.round(Math.cos(X) * (68 + 4 * p) - 12), Math.round(44 * Math.sin(1.3 * X) - 84)));
            }
            t.globalAlpha = 1;
        }
        if (u >= 2 && 2 === o._txGd) {
            for (p = 0; p < 3; p++) {
                var I = (.7 * l + p / 3) % 1;
                t.globalAlpha = .5 * (1 - I), g = m.khoi, t.drawImage(g.cv, (v.khoi.x + 8 * Math.sin(5 * I + p)) / 2 - g.fw / 4 * (1 + I), (v.khoi.y - 52 * I) / 2 - g.fh / 4 * (1 + I), g.fw / 2 * (1 + I), g.fh / 2 * (1 + I));
            }
            t.globalAlpha = 1;
        }
    } return t.restore(), !0; }, r.khungBao = function (a) { var r = Q(a, 2); return r ? { x0: r.box.x0 / 2, y0: r.box.y0 / 2, x1: r.box.x1 / 2, y1: r.box.y1 / 2 } : null; }, r._lib = { Pen: p, ramp: c, mix: l, pick: d, THEME: y, N_BANH: n, N_CO: h, OUT: e };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// Module #9: SectEmblemArt (193 external SVG files in assets/emblems/)
(function (gameNamespace) {
  "use strict";
  gameNamespace.SectEmblemArt = {
    "am_duong": "assets/emblems/am_duong.svg",
    "am_quan": "assets/emblems/am_quan.svg",
    "ba_tieu_phien": "assets/emblems/ba_tieu_phien.svg",
    "ba_xa": "assets/emblems/ba_xa.svg",
    "bac_dau": "assets/emblems/bac_dau.svg",
    "bach_ho": "assets/emblems/bach_ho.svg",
    "bach_trach": "assets/emblems/bach_trach.svg",
    "bach_tuong": "assets/emblems/bach_tuong.svg",
    "ban_dao": "assets/emblems/ban_dao.svg",
    "bang_kiem": "assets/emblems/bang_kiem.svg",
    "bao_hap": "assets/emblems/bao_hap.svg",
    "bat_lang_chuy": "assets/emblems/bat_lang_chuy.svg",
    "bat_quai": "assets/emblems/bat_quai.svg",
    "bi_ngan_hoa": "assets/emblems/bi_ngan_hoa.svg",
    "bo_de": "assets/emblems/bo_de.svg",
    "can_khon_dai": "assets/emblems/can_khon_dai.svg",
    "canh_mai_ngoc": "assets/emblems/canh_mai_ngoc.svg",
    "cau_hon_tac": "assets/emblems/cau_hon_tac.svg",
    "chieu_yeu_kinh": "assets/emblems/chieu_yeu_kinh.svg",
    "chu_ho_lo": "assets/emblems/chu_ho_lo.svg",
    "chu_tuoc": "assets/emblems/chu_tuoc.svg",
    "chung_ngoc": "assets/emblems/chung_ngoc.svg",
    "co_cam": "assets/emblems/co_cam.svg",
    "co_quan": "assets/emblems/co_quan.svg",
    "co_tung": "assets/emblems/co_tung.svg",
    "con_bang": "assets/emblems/con_bang.svg",
    "cong_duc_can": "assets/emblems/cong_duc_can.svg",
    "cot_toa": "assets/emblems/cot_toa.svg",
    "cot_truong": "assets/emblems/cot_truong.svg",
    "cu_kinh": "assets/emblems/cu_kinh.svg",
    "cung_ky": "assets/emblems/cung_ky.svg",
    "cuong_phong": "assets/emblems/cuong_phong.svg",
    "cuong_thi": "assets/emblems/cuong_thi.svg",
    "cuu_hoan_dao": "assets/emblems/cuu_hoan_dao.svg",
    "cuu_tiet_tien": "assets/emblems/cuu_tiet_tien.svg",
    "cuu_vi_ho": "assets/emblems/cuu_vi_ho.svg",
    "dam_hoa": "assets/emblems/dam_hoa.svg",
    "dan_lo": "assets/emblems/dan_lo.svg",
    "diep_ngoc": "assets/emblems/diep_ngoc.svg",
    "doc_cot": "assets/emblems/doc_cot.svg",
    "doc_yet": "assets/emblems/doc_yet.svg",
    "duong_lang": "assets/emblems/duong_lang.svg",
    "giac_linh": "assets/emblems/giac_linh.svg",
    "hac_nha": "assets/emblems/hac_nha.svg",
    "hai_ma": "assets/emblems/hai_ma.svg",
    "ho_dau_cau": "assets/emblems/ho_dau_cau.svg",
    "ho_lo_linh_dan": "assets/emblems/ho_lo_linh_dan.svg",
    "hoa_kich": "assets/emblems/hoa_kich.svg",
    "hoa_son": "assets/emblems/hoa_son.svg",
    "hoang_chung": "assets/emblems/hoang_chung.svg",
    "hoang_long": "assets/emblems/hoang_long.svg",
    "hon_dang": "assets/emblems/hon_dang.svg",
    "hon_don": "assets/emblems/hon_don.svg",
    "hon_thien_lang": "assets/emblems/hon_thien_lang.svg",
    "hu_khong": "assets/emblems/hu_khong.svg",
    "huyen_mieu": "assets/emblems/huyen_mieu.svg",
    "huyen_vu": "assets/emblems/huyen_vu.svg",
    "huyet_buc": "assets/emblems/huyet_buc.svg",
    "huyet_liem": "assets/emblems/huyet_liem.svg",
    "huyet_nguyet": "assets/emblems/huyet_nguyet.svg",
    "huyet_nhan": "assets/emblems/huyet_nhan.svg",
    "khai_son_phu": "assets/emblems/khai_son_phu.svg",
    "khon_hon_lung": "assets/emblems/khon_hon_lung.svg",
    "khong_tuoc": "assets/emblems/khong_tuoc.svg",
    "kiem_mo": "assets/emblems/kiem_mo.svg",
    "kiem_tran": "assets/emblems/kiem_tran.svg",
    "kien_moc": "assets/emblems/kien_moc.svg",
    "kim_bat": "assets/emblems/kim_bat.svg",
    "kim_cuong_xu": "assets/emblems/kim_cuong_xu.svg",
    "kim_dan": "assets/emblems/kim_dan.svg",
    "kim_dieu": "assets/emblems/kim_dieu.svg",
    "kim_giao_tien": "assets/emblems/kim_giao_tien.svg",
    "kim_ke": "assets/emblems/kim_ke.svg",
    "kim_lien": "assets/emblems/kim_lien.svg",
    "kim_o": "assets/emblems/kim_o.svg",
    "kim_phong": "assets/emblems/kim_phong.svg",
    "kim_phu": "assets/emblems/kim_phu.svg",
    "kim_thiem": "assets/emblems/kim_thiem.svg",
    "kim_tien_kiem": "assets/emblems/kim_tien_kiem.svg",
    "ky_lan": "assets/emblems/ky_lan.svg",
    "la_ban_tinh_tu": "assets/emblems/la_ban_tinh_tu.svg",
    "lac_bao_tien": "assets/emblems/lac_bao_tien.svg",
    "lenh_bai": "assets/emblems/lenh_bai.svg",
    "lenh_xich_diem": "assets/emblems/lenh_xich_diem.svg",
    "linh_bao_thap": "assets/emblems/linh_bao_thap.svg",
    "linh_chi": "assets/emblems/linh_chi.svg",
    "linh_coc": "assets/emblems/linh_coc.svg",
    "linh_hau": "assets/emblems/linh_hau.svg",
    "linh_tuyen": "assets/emblems/linh_tuyen.svg",
    "lo_huong": "assets/emblems/lo_huong.svg",
    "loi_co": "assets/emblems/loi_co.svg",
    "loi_kiep": "assets/emblems/loi_kiep.svg",
    "loi_phu_quyen": "assets/emblems/loi_phu_quyen.svg",
    "long_ky": "assets/emblems/long_ky.svg",
    "long_ma": "assets/emblems/long_ma.svg",
    "luong_thien_xich": "assets/emblems/luong_thien_xich.svg",
    "luu_sa_tu_quang": "assets/emblems/luu_sa_tu_quang.svg",
    "luu_tinh": "assets/emblems/luu_tinh.svg",
    "ly_ngu": "assets/emblems/ly_ngu.svg",
    "ma_dien": "assets/emblems/ma_dien.svg",
    "ma_kiem": "assets/emblems/ma_kiem.svg",
    "ma_trao": "assets/emblems/ma_trao.svg",
    "mac_van": "assets/emblems/mac_van.svg",
    "man_da_la": "assets/emblems/man_da_la.svg",
    "mau_don": "assets/emblems/mau_don.svg",
    "nai_ha_kieu": "assets/emblems/nai_ha_kieu.svg",
    "ngo_cong": "assets/emblems/ngo_cong.svg",
    "ngo_dao_tra": "assets/emblems/ngo_dao_tra.svg",
    "ngoc_an": "assets/emblems/ngoc_an.svg",
    "ngoc_binh": "assets/emblems/ngoc_binh.svg",
    "ngoc_boi": "assets/emblems/ngoc_boi.svg",
    "ngoc_dinh": "assets/emblems/ngoc_dinh.svg",
    "ngoc_gian": "assets/emblems/ngoc_gian.svg",
    "ngoc_khanh": "assets/emblems/ngoc_khanh.svg",
    "ngoc_nhu_y": "assets/emblems/ngoc_nhu_y.svg",
    "ngoc_tho": "assets/emblems/ngoc_tho.svg",
    "ngoc_tieu": "assets/emblems/ngoc_tieu.svg",
    "ngu_hanh": "assets/emblems/ngu_hanh.svg",
    "ngu_kiem": "assets/emblems/ngu_kiem.svg",
    "nguu_ma": "assets/emblems/nguu_ma.svg",
    "nguyen_anh": "assets/emblems/nguyen_anh.svg",
    "nguyen_bao": "assets/emblems/nguyen_bao.svg",
    "nguyet_nha_san": "assets/emblems/nguyet_nha_san.svg",
    "nhan_sam": "assets/emblems/nhan_sam.svg",
    "nhat_thuc": "assets/emblems/nhat_thuc.svg",
    "nhiep_hon_linh": "assets/emblems/nhiep_hon_linh.svg",
    "pha_quan_thuong": "assets/emblems/pha_quan_thuong.svg",
    "phap_loa": "assets/emblems/phap_loa.svg",
    "phat_chau": "assets/emblems/phat_chau.svg",
    "phat_thu": "assets/emblems/phat_thu.svg",
    "phat_tran": "assets/emblems/phat_tran.svg",
    "phe_kim_trung": "assets/emblems/phe_kim_trung.svg",
    "phi_chu": "assets/emblems/phi_chu.svg",
    "phi_dao": "assets/emblems/phi_dao.svg",
    "phi_thang": "assets/emblems/phi_thang.svg",
    "phi_thoa": "assets/emblems/phi_thoa.svg",
    "phong_diep": "assets/emblems/phong_diep.svg",
    "phong_hoa_luan": "assets/emblems/phong_hoa_luan.svg",
    "phong_linh": "assets/emblems/phong_linh.svg",
    "phu_dao": "assets/emblems/phu_dao.svg",
    "phuong_hoang": "assets/emblems/phuong_hoang.svg",
    "quat_hoa_mai": "assets/emblems/quat_hoa_mai.svg",
    "quy_thuan": "assets/emblems/quy_thuan.svg",
    "son_ha_do": "assets/emblems/son_ha_do.svg",
    "son_mon": "assets/emblems/son_mon.svg",
    "song_kiem": "assets/emblems/song_kiem.svg",
    "song_ngu": "assets/emblems/song_ngu.svg",
    "tam_xoa_kich": "assets/emblems/tam_xoa_kich.svg",
    "te_dan": "assets/emblems/te_dan.svg",
    "thach_luu": "assets/emblems/thach_luu.svg",
    "thach_su": "assets/emblems/thach_su.svg",
    "thai_hong": "assets/emblems/thai_hong.svg",
    "than_but": "assets/emblems/than_but.svg",
    "than_co_no": "assets/emblems/than_co_no.svg",
    "thanh_hon": "assets/emblems/thanh_hon.svg",
    "thanh_lien": "assets/emblems/thanh_lien.svg",
    "thanh_long": "assets/emblems/thanh_long.svg",
    "thanh_xa": "assets/emblems/thanh_xa.svg",
    "thao_thiet": "assets/emblems/thao_thiet.svg",
    "thien_cau": "assets/emblems/thien_cau.svg",
    "thien_chu": "assets/emblems/thien_chu.svg",
    "thien_co_ky": "assets/emblems/thien_co_ky.svg",
    "thien_dao_bia": "assets/emblems/thien_dao_bia.svg",
    "thien_ha": "assets/emblems/thien_ha.svg",
    "thien_lang": "assets/emblems/thien_lang.svg",
    "thien_nhan": "assets/emblems/thien_nhan.svg",
    "thien_the": "assets/emblems/thien_the.svg",
    "thien_thu": "assets/emblems/thien_thu.svg",
    "thiet_giap": "assets/emblems/thiet_giap.svg",
    "thuong_hai": "assets/emblems/thuong_hai.svg",
    "thuy_ky_lan": "assets/emblems/thuy_ky_lan.svg",
    "thuy_lieu": "assets/emblems/thuy_lieu.svg",
    "thuy_tien": "assets/emblems/thuy_tien.svg",
    "tich_truong": "assets/emblems/tich_truong.svg",
    "tinh_mon": "assets/emblems/tinh_mon.svg",
    "tran_phap": "assets/emblems/tran_phap.svg",
    "tru_vat_gioi": "assets/emblems/tru_vat_gioi.svg",
    "truong_menh_toa": "assets/emblems/truong_menh_toa.svg",
    "tu_dang": "assets/emblems/tu_dang.svg",
    "tu_khi_dong_lai": "assets/emblems/tu_khi_dong_lai.svg",
    "tu_kim_quan": "assets/emblems/tu_kim_quan.svg",
    "tu_tinh": "assets/emblems/tu_tinh.svg",
    "tuy_tien_tuu": "assets/emblems/tuy_tien_tuu.svg",
    "tuyet_hoa": "assets/emblems/tuyet_hoa.svg",
    "ty_ba": "assets/emblems/ty_ba.svg",
    "ty_huu": "assets/emblems/ty_huu.svg",
    "u_lan": "assets/emblems/u_lan.svg",
    "van_chu": "assets/emblems/van_chu.svg",
    "van_hoa_tan": "assets/emblems/van_hoa_tan.svg",
    "van_hon_phien": "assets/emblems/van_hon_phien.svg",
    "xa_nhat_cung": "assets/emblems/xa_nhat_cung.svg",
    "yen_nguyet_dao": "assets/emblems/yen_nguyet_dao.svg",
    "yeu_nhan": "assets/emblems/yeu_nhan.svg"
  };
})(__ns_);
} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #10: SectEmblem, DS, src, coHinh
// ============================================================================
!function (t) {
    "use strict";
    var o = t.SectEmblem = {}, a = t.Pixel;
    o.DS = ["thai_cuc", "kiem", "son", "hoa", "lien", "long", "thap", "chau", "hac", "truc", "huyet_nhan", "am_duong", "doc_cot", "bang_kiem", "kim_phu", "yeu_nhan", "ma_kiem", "thanh_hon", "mac_van", "tu_tinh", "la_ban_tinh_tu", "quat_hoa_mai", "ho_lo_linh_dan", "lenh_xich_diem", "phuong_hoang", "luu_sa_tu_quang", "canh_mai_ngoc", "loi_co", "chung_ngoc", "giac_linh", "song_ngu", "ky_lan", "lo_huong", "diep_ngoc", "tinh_mon", "ngoc_an", "kiem_tran", "dan_lo", "chu_ho_lo", "loi_phu_quyen", "bat_quai", "thanh_lien", "ngu_hanh", "hoang_chung", "ngoc_boi", "thuy_ky_lan", "kim_lien", "linh_bao_thap", "thien_nhan", "long_ky", "phat_thu", "ngoc_dinh", "bach_ho", "chu_tuoc", "huyen_vu", "thanh_long", "hoang_long", "cuu_vi_ho", "kim_o", "ngoc_tho", "ty_huu", "bach_trach", "cung_ky", "thao_thiet", "con_bang", "ba_xa", "hon_don", "thien_cau", "phat_tran", "chieu_yeu_kinh", "kim_cuong_xu", "can_khon_dai", "thien_thu", "co_cam", "than_but", "xa_nhat_cung", "hoa_kich", "van_chu", "bac_dau", "tran_phap", "ngoc_binh", "co_quan", "van_hoa_tan", "linh_chi", "nhan_sam", "ban_dao", "co_tung", "loi_kiep", "thien_ha", "huyet_nguyet", "tuyet_hoa", "kim_dan", "nguyen_anh", "son_mon", "thien_the", "ngu_kiem", "thach_su", "doc_yet", "thien_chu", "huyet_buc", "nguu_ma", "ly_ngu", "hon_dang", "am_quan", "ngoc_gian", "tru_vat_gioi", "tich_truong", "phong_hoa_luan", "ngoc_nhu_y", "kim_bat", "ngoc_tieu", "lenh_bai", "quy_thuan", "hon_thien_lang", "thien_lang", "kim_thiem", "bach_tuong", "phe_kim_trung", "long_ma", "linh_hau", "khong_tuoc", "phu_dao", "thien_dao_bia", "bo_de", "phi_thang", "kiem_mo", "hoa_son", "kien_moc", "van_hon_phien", "ma_dien", "huyet_liem", "ma_trao", "cot_truong", "cuong_thi", "khai_son_phu", "yen_nguyet_dao", "tam_xoa_kich", "bat_lang_chuy", "song_kiem", "phi_dao", "thiet_giap", "tu_kim_quan", "ba_tieu_phien", "kim_giao_tien", "ty_ba", "thien_co_ky", "phap_loa", "cong_duc_can", "phat_chau", "nguyen_bao", "bi_ngan_hoa", "phong_diep", "mau_don", "thuong_hai", "cuong_phong", "luu_tinh", "nhat_thuc", "hu_khong", "ngo_cong", "hai_ma", "hac_nha", "cu_kinh", "thanh_xa", "cau_hon_tac", "ngo_dao_tra", "tuy_tien_tuu", "phong_linh", "ngoc_khanh", "lac_bao_tien", "truong_menh_toa", "bao_hap", "son_ha_do", "u_lan", "tu_dang", "dam_hoa", "thuy_tien", "thuy_lieu", "linh_coc", "thach_luu", "man_da_la", "phi_chu", "nai_ha_kieu", "thai_hong", "tu_khi_dong_lai", "linh_tuyen", "duong_lang", "kim_dieu", "huyen_mieu", "kim_ke", "kim_phong", "nhiep_hon_linh", "te_dan", "khon_hon_lung", "cot_toa", "pha_quan_thuong", "nguyet_nha_san", "ho_dau_cau", "cuu_tiet_tien", "luong_thien_xich", "than_co_no", "phi_thoa", "cuu_hoan_dao", "kim_tien_kiem"];
    var e = { thai_cuc: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#ffd85a" stop-opacity=".6"/><stop offset="1" stop-color="#f59b1c" stop-opacity="0"/></radialGradient><linearGradient id="g" x2="0" y2="1"><stop stop-color="#fff4bf"/><stop offset=".5" stop-color="#f5bd38"/><stop offset="1" stop-color="#a75b12"/></linearGradient></defs><circle cx="32" cy="32" r="31" fill="url(#a)"/><path d="M32 3 36 14 32 18 28 14Z M32 61 36 50 32 46 28 50Z M3 32 14 28 18 32 14 36Z M61 32 50 28 46 32 50 36Z" fill="url(#g)" stroke="#402715" stroke-width="2"/><circle cx="32" cy="32" r="21" fill="#172136" stroke="#553214" stroke-width="4"/><circle cx="32" cy="32" r="17" fill="url(#g)" stroke="#fff0a8" stroke-width="2"/><circle cx="32" cy="32" r="13" fill="#f7edd0"/><path d="M32 19a13 13 0 0 1 0 26 6.5 6.5 0 0 1 0-13 6.5 6.5 0 0 0 0-13Z" fill="#172136"/><circle cx="32" cy="25.5" r="2.3" fill="#fff0bf"/><circle cx="32" cy="38.5" r="2.3" fill="#172136"/><path d="M8 43q6-7 12 0-6 6-12 0M56 43q-6-7-12 0 6 6 12 0" fill="#fff2cb" stroke="#9d641e" stroke-width="2"/><path d="M10 44h8m28 0h8" stroke="#fff" stroke-width="2"/></svg>'), kiem: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#51dfff" stop-opacity=".55"/><stop offset="1" stop-color="#158aff" stop-opacity="0"/></radialGradient><linearGradient id="b" x2="1" y2="1"><stop stop-color="#fff"/><stop offset=".42" stop-color="#9feaff"/><stop offset="1" stop-color="#2875d0"/></linearGradient><linearGradient id="g" x2="0" y2="1"><stop stop-color="#fff2a4"/><stop offset="1" stop-color="#cc7a1c"/></linearGradient></defs><circle cx="32" cy="32" r="31" fill="url(#a)"/><path d="M32 4 42 31 35 43 32 39 29 43 22 31Z" fill="#112442" stroke="#10172c" stroke-width="3"/><path d="M32 7 38 30 32 37 26 30Z" fill="url(#b)" stroke="#e9ffff" stroke-width="1.5"/><path d="M31 12v21l-4-4Z" fill="#fff"/><path d="M19 31 28 32 25 39 13 37 9 33Z M45 31 36 32 39 39 51 37 55 33Z" fill="url(#g)" stroke="#442719" stroke-width="3" stroke-linejoin="round"/><path d="M28 39h8l-2 12h-4Z" fill="#172238" stroke="#a96621" stroke-width="2"/><path d="M29 43h6m-6 3h6m-6 3h6" stroke="#f6d979" stroke-width="1.5"/><path d="M32 51v7l-5-4 5-3 5 3Z" fill="#42e8ff" stroke="#14213a" stroke-width="2"/><path d="M9 19 12 22 9 25 6 22Z M54 15 57 18 54 21 51 18Z M47 49 50 52 47 55 44 52Z" fill="#b7f6ff"/></svg>'), son: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#5fe5a0" stop-opacity=".5"/><stop offset="1" stop-color="#12a774" stop-opacity="0"/></radialGradient><linearGradient id="m" x2="0" y2="1"><stop stop-color="#eaffce"/><stop offset=".28" stop-color="#64c886"/><stop offset="1" stop-color="#174c43"/></linearGradient></defs><circle cx="32" cy="32" r="30" fill="url(#a)"/><path d="M5 50 21 26 28 34 38 14 59 50Z" fill="#102b2c" stroke="#102328" stroke-width="3" stroke-linejoin="round"/><path d="m10 48 12-18 7 9 9-20 16 29Z" fill="url(#m)"/><path d="m31 34 7-15 6 11-5-2-4 5Z M17 38l5-8 5 7-4-1-3 3Z" fill="#f2fff0" stroke="#9adfc2" stroke-width="1"/><path d="M27 42 31 47 31 50 35 50 35 45 39 40" fill="none" stroke="#a9f1ff" stroke-width="3"/><path d="M6 43q6-7 12 0-6 6-12 0m29-6q6-7 12 0-6 6-12 0" fill="#fff" stroke="#9acfd1" stroke-width="2"/><path d="M14 17 17 20 14 23 11 20Z M50 15 53 18 50 21 47 18Z" fill="#ffe793" stroke="#79572a"/></svg>'), hoa: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#ffb02f" stop-opacity=".65"/><stop offset="1" stop-color="#e63820" stop-opacity="0"/></radialGradient><linearGradient id="f" x2="0" y2="1"><stop stop-color="#fff8a5"/><stop offset=".38" stop-color="#ffb321"/><stop offset="1" stop-color="#ed3d1f"/></linearGradient><linearGradient id="i" x2="0" y2="1"><stop stop-color="#fffde0"/><stop offset="1" stop-color="#ff7b18"/></linearGradient></defs><circle cx="32" cy="34" r="30" fill="url(#a)"/><path d="M31 59 22 52 18 43 20 32 26 24 27 11 34 19 37 27 44 17 43 30 50 35 49 46 42 55Z" fill="#671b20" stroke="#351722" stroke-width="3" stroke-linejoin="round"/><path d="m32 55-7-6-3-7 4-8 5-5-2-10 7 8-1 8 6-7 2 9 3 5-4 8Z" fill="url(#f)"/><path d="m32 49-4-5 5-6-1-8 6 7 3 5-5 7Z" fill="url(#i)"/><path d="M32 43 35 48 32 52 29 48Z" fill="#fff1a2" stroke="#e9501d" stroke-width="1.5"/><path d="M12 29 15 32 12 35 9 32Z M52 23 55 26 52 29 49 26Z M13 48 16 51 13 54 10 51Z" fill="#ffd04e"/></svg>'), lien: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#e5fff5" stop-opacity=".55"/><stop offset="1" stop-color="#50cfb0" stop-opacity="0"/></radialGradient><linearGradient id="p" x2="0" y2="1"><stop stop-color="#fffef0"/><stop offset=".5" stop-color="#c6fff0"/><stop offset="1" stop-color="#60c6ad"/></linearGradient><linearGradient id="g" x2="0" y2="1"><stop stop-color="#fff4a9"/><stop offset="1" stop-color="#c7781b"/></linearGradient></defs><circle cx="32" cy="32" r="30" fill="url(#a)"/><path d="M32 11 38 25 45 17 44 31 54 28 47 38 55 43 42 45 37 55 32 48 27 55 22 45 9 43 17 37 10 28 20 31 19 18 27 25Z" fill="#145547" stroke="#143a39" stroke-width="3" stroke-linejoin="round"/><path d="M32 14 36 29 32 36 28 29Z M23 21 29 31 30 37 24 33Z M41 21 35 31 34 37 40 33Z M15 31 26 36 28 40 19 38Z M49 31 38 36 36 40 45 38Z" fill="url(#p)" stroke="#ebfff6" stroke-width="1.5" stroke-linejoin="round"/><path d="M32 32 38 40 32 47 26 40Z" fill="url(#g)" stroke="#63431c" stroke-width="2"/><circle cx="32" cy="38" r="3" fill="#fff6bd"/><path d="M24 47 21 54 28 51m12-4 3 7-7-3" fill="#5fc796" stroke="#173e35" stroke-width="2"/><path d="M13 18 16 21 13 24 10 21Z M51 15 54 18 51 21 48 18Z" fill="#ffc2d7"/></svg>'), long: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#51f1df" stop-opacity=".5"/><stop offset="1" stop-color="#1685aa" stop-opacity="0"/></radialGradient><linearGradient id="d" x2="0" y2="1"><stop stop-color="#b5fff0"/><stop offset=".48" stop-color="#31c8ad"/><stop offset="1" stop-color="#126b70"/></linearGradient></defs><circle cx="32" cy="32" r="31" fill="url(#a)"/><path d="M48 18 53 12 54 22 49 27 54 31 49 37 45 41 48 48 40 51 33 47 26 50 20 46 14 48 15 40 10 35 15 30 13 23 21 25 25 20 31 24 36 19 43 21Z" fill="none" stroke="#102d39" stroke-width="10" stroke-linejoin="round"/><path d="M48 18 53 12 54 22 49 27 54 31 49 37 45 41 48 48 40 51 33 47 26 50 20 46 14 48 15 40 10 35 15 30 13 23 21 25 25 20 31 24 36 19 43 21Z" fill="none" stroke="url(#d)" stroke-width="6" stroke-linejoin="round"/><path d="m48 18 7-6-2 10-5 5 6 4-5 6-4 4" fill="none" stroke="#c8fff4" stroke-width="1.5"/><path d="M45 17 56 12 53 22 48 26 42 24Z" fill="#39cdb7" stroke="#102d39" stroke-width="3"/><path d="m48 18 4-3-1 5-4 4" fill="#fff1a6"/><circle cx="51" cy="20" r="1.4" fill="#ffed80"/><path d="M25 30 33 26 39 30 38 38 31 42 24 38Z" fill="#143c49" stroke="#e7d07a" stroke-width="2"/><circle cx="31" cy="34" r="5" fill="#74fff1" stroke="#176b71" stroke-width="2"/><path d="M7 17 10 20 7 23 4 20Z M57 42 60 45 57 48 54 45Z" fill="#c4fff5"/></svg>'), thap: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#42eac1" stop-opacity=".5"/><stop offset="1" stop-color="#138d80" stop-opacity="0"/></radialGradient><linearGradient id="b" x2="0" y2="1"><stop stop-color="#c9fff0"/><stop offset=".4" stop-color="#42c8a8"/><stop offset="1" stop-color="#13645e"/></linearGradient><linearGradient id="g" x2="0" y2="1"><stop stop-color="#fff2a1"/><stop offset="1" stop-color="#b9751e"/></linearGradient></defs><circle cx="32" cy="33" r="30" fill="url(#a)"/><path d="M32 4 36 12 34 15 30 15 28 12Z" fill="url(#g)" stroke="#34241d" stroke-width="2"/><path d="M30 15h4v5h-4zM22 24 32 17 42 24 40 27H24Z M17 34 32 26 47 34 44 37H20Z M11 45 32 36 53 45 50 49H14Z" fill="#102a30" stroke="#102a30" stroke-width="3" stroke-linejoin="round"/><path d="m22 24 10-7 10 7H38L32 20l-6 4Zm-5 10 15-8 15 8H43l-11-5-11 5Zm-6 11 21-9 21 9H46l-14-6-14 6Z" fill="url(#g)"/><path d="M25 24h14v9H25zM22 35h20v10H22zM17 47h30v7H17z" fill="url(#b)" stroke="#123438" stroke-width="2"/><path d="M28 26h8v7h-8zM27 37h10v8H27zM25 49h14v5H25z" fill="#143342"/><path d="M31 25h2v7h-2zM31 37h2v8h-2zM31 49h2v5h-2z" fill="#b9ffeb"/><path d="M8 51q6-6 11 0-5 5-11 0m37 0q6-6 11 0-5 5-11 0" fill="#f4ffff" stroke="#64cfc0" stroke-width="2"/></svg>'), chau: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#c273ff" stop-opacity=".64"/><stop offset="1" stop-color="#6f26cf" stop-opacity="0"/></radialGradient><radialGradient id="p"><stop stop-color="#fff"/><stop offset=".28" stop-color="#e5c1ff"/><stop offset=".7" stop-color="#9b5fea"/><stop offset="1" stop-color="#492079"/></radialGradient><linearGradient id="g" x2="0" y2="1"><stop stop-color="#fff2b1"/><stop offset="1" stop-color="#c07a25"/></linearGradient></defs><circle cx="32" cy="32" r="31" fill="url(#a)"/><path d="M32 4 37 14 49 10 46 23 59 32 47 40 50 54 37 50 32 61 27 50 14 54 17 40 5 32 18 23 15 10 27 14Z" fill="#211438" stroke="#100d24" stroke-width="3"/><path d="M32 8 36 17 46 14 43 25 53 32 43 39 46 50 36 47 32 56 28 47 18 50 21 39 11 32 21 25 18 14 28 17Z" fill="none" stroke="url(#g)" stroke-width="2"/><circle cx="32" cy="32" r="15" fill="#2c164c" stroke="#d89bff" stroke-width="3"/><circle cx="32" cy="32" r="11" fill="url(#p)" stroke="#ffecff" stroke-width="1.5"/><path d="M27 27 31 22 38 25 41 31 37 38 30 41 24 36Z" fill="#fff" opacity=".6"/><path d="M31 3 34 7 31 10 28 7Z M6 31 10 34 7 37 4 34Z M57 29 60 32 57 35 54 32Z M30 57 33 60 30 63 27 60Z" fill="#f4ceff"/></svg>'), hac: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#e9f8ff" stop-opacity=".58"/><stop offset="1" stop-color="#58a9e8" stop-opacity="0"/></radialGradient><linearGradient id="w" x2="0" y2="1"><stop stop-color="#fff"/><stop offset=".55" stop-color="#d8efff"/><stop offset="1" stop-color="#64a7e3"/></linearGradient><linearGradient id="g" x2="0" y2="1"><stop stop-color="#ffe896"/><stop offset="1" stop-color="#cc7c25"/></linearGradient></defs><circle cx="32" cy="31" r="30" fill="url(#a)"/><path d="M32 7 36 16 32 20 28 16Z" fill="url(#g)" stroke="#543817" stroke-width="2"/><path d="M30 15a22 22 0 0 0-21 22m25-22a22 22 0 0 1 21 22" fill="none" stroke="#e9b947" stroke-width="2"/><path d="M29 38 9 22 14 34 6 33 16 44 8 45 24 49 31 44Z M35 38 55 22 50 34 58 33 48 44 56 45 40 49 33 44Z" fill="url(#w)" stroke="#122844" stroke-width="3" stroke-linejoin="round"/><path d="m13 31 13 9-7-1-7-8m32 0-13 9 7-1 7-8" fill="none" stroke="#fff" stroke-width="2"/><path d="M32 20 27 29 29 38 32 42 35 38 37 29Z" fill="#fff" stroke="#183047" stroke-width="2"/><path d="M32 31 35 28 41 29 37 33 33 33" fill="#fff" stroke="#183047" stroke-width="2"/><path d="M39 29 43 31 39 33Z" fill="#ea5648"/><circle cx="36" cy="29" r="1.3" fill="#e7434c"/><path d="M31 41 29 53m4-12 2 12m-4-5-4 3m8-3 4 3" fill="none" stroke="#263448" stroke-width="2"/><path d="M32 52v7m0-4-5 3m5-2 5 3" fill="none" stroke="#e8ad3d" stroke-width="2"/><path d="M8 18 11 21 8 24 5 21Z M55 16 58 19 55 22 52 19Z" fill="#fff"/></svg>'), truc: "data:image/svg+xml;charset=utf-8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="crispEdges"><defs><radialGradient id="a"><stop stop-color="#65e9a0" stop-opacity=".48"/><stop offset="1" stop-color="#168c66" stop-opacity="0"/></radialGradient><linearGradient id="b" x2="1" y2="0"><stop stop-color="#123e35"/><stop offset=".5" stop-color="#85f0ae"/><stop offset="1" stop-color="#155344"/></linearGradient><linearGradient id="g" x2="0" y2="1"><stop stop-color="#fff2a6"/><stop offset="1" stop-color="#ba7320"/></linearGradient></defs><circle cx="32" cy="32" r="30" fill="url(#a)"/><path d="M20 54V12h5v42Zm18 0V7h5v47Zm-9 0V22h4v32Z" fill="url(#b)" stroke="#14342d" stroke-width="2"/><path d="M20 19h5m-5 10h5m-5 10h5m13-25h5m-5 11h5m-5 11h5m-14 3h4m-4 9h4" stroke="#baffca" stroke-width="2"/><path d="M22 20 10 13 15 24 8 27 20 30 25 27Zm20-4 11-8-4 12 8 3-13 4-5-4Zm-18 20L10 32l4 11-6 4 13 1 5-4Zm18 4 13-8-5 13 7 3-13 2-6-5Z" fill="#49bd79" stroke="#143b31" stroke-width="2" stroke-linejoin="round"/><path d="M27 54h10l-2 5h-6Z" fill="url(#g)" stroke="#41291b" stroke-width="2"/><path d="M31 54v-7h2v7" fill="#fff0a5"/><circle cx="32" cy="43" r="3" fill="#ffe99a" stroke="#87571d" stroke-width="1.5"/><path d="M9 49 12 52 9 55 6 52Z M53 32 56 35 53 38 50 35Z" fill="#d4ffd3"/></svg>') }, i = t.SectEmblemArt || {};
    Object.keys(i).forEach(function (t) { e[t] = i[t]; });
    var r = {};
    function f(t) { var o = r[t]; return o && o.complete && o.naturalWidth ? o : null; }
    function n(t, o, e, i, r) { for (var f = -i; f <= i; f++) {
        var n = Math.floor(i * Math.sqrt(Math.max(0, 1 - f * f / (i * i))) + .5), l = i - 1, s = Math.abs(f) > l ? 0 : Math.floor(l * Math.sqrt(Math.max(0, 1 - f * f / (l * l))) + .5);
        n <= 0 || (a.r(t, o - n, e + f, n - s, 1, r), a.r(t, o + s, e + f, n - s, 1, r));
    } }
    function l(t, o, e, i, r) { for (var f = -i; f <= 0; f++) {
        var n = Math.floor(i * Math.sqrt(Math.max(0, 1 - f * f / (i * i))) + .5), l = i - 1, s = Math.abs(f) > l ? 0 : Math.floor(l * Math.sqrt(Math.max(0, 1 - f * f / (l * l))) + .5);
        n <= 0 || (a.r(t, o - n, e + f, n - s, 1, r), a.r(t, o + s, e + f, n - s, 1, r));
    } }
    function s(t, o, e, i, r, f) { a.r(t, o, e, 1, i - e, r), f && a.dot(t, o, e, f); }
    "undefined" != typeof Image && Object.keys(e).forEach(function (o) { var a = new Image, i = e[o], f = t.ASSET_VERSIONS && t.ASSET_VERSIONS[i]; a.src = f ? i + "?v=" + f : i, r[o] = a; });
    var d = { thai_cuc: function (t) { var o = "#f2cf72", e = "#1c1c26", i = "#f6f3e8"; n(t, 8, 8, 6, "#7a5410"), n(t, 8, 8, 5, "#c8952e"), a.dot(t, 8, 3, o), a.dot(t, 3, 8, o), a.dot(t, 8, 13, o), a.dot(t, 13, 8, o), a.ellipse(t, 8, 8, 4, 4, i, null); for (var r = -4; r <= 4; r++) {
            var f = Math.floor(4 * Math.sqrt(Math.max(0, 1 - r * r / 16)) + .5);
            f > 0 && a.r(t, 8 - f, 8 + r, f, 1, e);
        } a.ellipse(t, 8, 6, 2, 2, e, null), a.ellipse(t, 8, 10, 2, 2, i, null), a.dot(t, 8, 6, i), a.dot(t, 8, 10, e); }, kiem: function (t) { var o = "#5e9fe0", e = "#bfe0ff", i = "#2f5c8f"; a.r(t, 3, 6, 2, 1, e), a.r(t, 2, 7, 4, 1, o), a.r(t, 1, 8, 5, 1, o), a.r(t, 2, 9, 4, 1, i), a.r(t, 11, 6, 2, 1, e), a.r(t, 10, 7, 4, 1, o), a.r(t, 10, 8, 5, 1, o), a.r(t, 10, 9, 4, 1, i), a.polygon(t, [[8, 1], [10, 4], [10, 10], [6, 10], [6, 4]], "#4d79ad"), a.r(t, 7, 4, 2, 6, "#dcecff"), a.line(t, 8, 2, 8, 9, "#ffffff"), a.r(t, 4, 10, 8, 1, "#e6c778"), a.r(t, 5, 11, 6, 1, "#a5802f"), s(t, 8, 12, 15, "#a5802f"), a.r(t, 7, 13, 2, 2, "#e6c778"); }, son: function (t) { var o = "#173a28"; l(t, 8, 10, 6, "#3f7a4a"), a.dot(t, 8, 3, "#8fd9a3"), a.polygon(t, [[8, 4], [13, 12], [3, 12]], "#2f6b46", o), a.polygon(t, [[8, 4], [11, 9], [5, 9]], "#57a870"), a.polygon(t, [[8, 4], [10, 7], [6, 7]], "#f0f7f2"), a.dot(t, 8, 5, "#ffffff"), a.r(t, 3, 10, 3, 1, "#e4f1e9"), a.dot(t, 2, 10, "#a9cdb8"), a.r(t, 10, 10, 3, 1, "#e4f1e9"), a.dot(t, 13, 10, "#a9cdb8"), a.r(t, 3, 12, 10, 1, o), s(t, 8, 13, 15, "#3f7a4a"), a.dot(t, 8, 14, "#8fd9a3"); }, hoa: function (t) { var o = "#b81f18", e = "#f2582c", i = "#ffd257"; a.polygon(t, [[8, 1], [11, 6], [10, 11], [6, 11], [5, 6]], o), a.polygon(t, [[8, 3], [10, 7], [8, 11], [6, 7]], e), a.polygon(t, [[8, 5], [9, 8], [8, 10], [7, 8]], i), a.dot(t, 8, 7, "#fff3c4"), a.polygon(t, [[3, 3], [5, 7], [4, 10], [2, 7]], o), a.polygon(t, [[3, 5], [4, 7], [3, 9]], e), a.polygon(t, [[13, 3], [14, 7], [12, 10], [11, 7]], o), a.polygon(t, [[13, 5], [14, 7], [13, 9]], e), a.polygon(t, [[8, 11], [10, 13], [8, 15], [6, 13]], o), a.dot(t, 8, 13, i); }, lien: function (t) { var o = "#7d43b5", e = "#c79bf0"; l(t, 8, 10, 6, o), a.dot(t, 8, 3, e), a.r(t, 7, 4, 2, 2, e), a.r(t, 6, 6, 4, 6, e), a.r(t, 3, 8, 2, 1, o), a.r(t, 2, 9, 3, 1, o), a.r(t, 1, 10, 4, 2, o), a.r(t, 11, 8, 2, 1, o), a.r(t, 11, 9, 3, 1, o), a.r(t, 11, 10, 4, 2, o), a.r(t, 7, 6, 2, 3, "#ffe49a"), a.dot(t, 8, 5, "#fffdf2"), a.r(t, 1, 12, 14, 1, "#33174f"), s(t, 8, 13, 15, o), a.dot(t, 8, 14, e); }, long: function (t) { var o = "#2f6fd0", e = "#9fd2ff", i = "#13305f"; a.polygon(t, [[9, 5], [13, 6], [13, 10], [9, 13], [5, 13], [4, 11], [7, 11], [10, 9], [10, 7], [7, 7]], o, i), a.line(t, 10, 6, 12, 8, e), a.line(t, 11, 10, 8, 12, e), a.dot(t, 6, 12, e), a.polygon(t, [[4, 3], [9, 3], [9, 7], [5, 7]], o, i), a.r(t, 2, 5, 3, 2, o), a.dot(t, 1, 6, i), a.dot(t, 6, 5, "#fff6cf"), a.line(t, 8, 2, 11, 1, e), a.line(t, 9, 3, 11, 2, i), a.line(t, 3, 8, 1, 9, e), s(t, 8, 14, 15, i); }, thap: function (t) { var o = "#c8952e", e = "#f6d87e", i = "#6f4a0f"; l(t, 8, 9, 7, o), a.dot(t, 8, 1, e), a.r(t, 7, 2, 2, 2, e), a.polygon(t, [[3, 6], [13, 6], [11, 4], [5, 4]], o, i), a.r(t, 6, 6, 4, 2, i), a.polygon(t, [[2, 10], [14, 10], [12, 8], [4, 8]], o, i), a.r(t, 6, 10, 4, 3, e), a.r(t, 7, 11, 2, 2, i), a.r(t, 5, 13, 6, 1, o), a.r(t, 2, 11, 3, 2, "#fff4d8"), a.r(t, 11, 11, 3, 2, "#fff4d8"), a.dot(t, 1, 12, "#e3d3ae"), a.dot(t, 14, 12, "#e3d3ae"), s(t, 8, 14, 15, i); }, chau: function (t) { var o = "#7a2fc4", e = "#e3b4ff", i = "#3a1160"; s(t, 8, 1, 15, o, e), a.r(t, 7, 2, 2, 1, e), a.r(t, 7, 13, 2, 1, e), n(t, 8, 8, 6, i), a.dot(t, 2, 6, o), a.dot(t, 14, 6, o), a.dot(t, 3, 11, o), a.dot(t, 13, 11, o), a.ellipse(t, 8, 8, 4, 4, o, i), a.ellipse(t, 8, 8, 2, 2, e, null), a.dot(t, 7, 7, "#fffdf6"); }, hac: function (t) { for (var o = "#f7f9fc", e = "#8d9cb0", i = "#2f5f96", r = 0; r <= 6; r++) {
            var f = Math.floor(6 * Math.sqrt(Math.max(0, 1 - r * r / 36)) + .5), n = r > 5 ? 0 : Math.floor(5 * Math.sqrt(Math.max(0, 1 - r * r / 25)) + .5);
            f <= 0 || (a.r(t, 8 - f, 9 + r, f - n, 1, i), a.r(t, 8 + n, 9 + r, f - n, 1, i));
        } a.polygon(t, [[1, 3], [6, 8], [6, 10], [3, 7]], o, e), a.polygon(t, [[15, 3], [13, 7], [10, 10], [10, 8]], o, e), a.line(t, 2, 4, 5, 8, "#ffffff"), a.line(t, 14, 4, 11, 8, "#ffffff"), a.r(t, 7, 7, 2, 5, o), a.dot(t, 7, 11, e), a.dot(t, 8, 11, e), a.r(t, 8, 3, 1, 4, o), a.dot(t, 7, 4, e), a.r(t, 8, 2, 2, 1, o), a.dot(t, 8, 1, "#d0342b"), a.r(t, 10, 2, 2, 1, "#e8c15a"), a.dot(t, 9, 2, "#26303f"), a.line(t, 7, 12, 6, 14, e), a.line(t, 9, 12, 10, 14, e); }, truc: function (t) { var o = "#3f8f6a", e = "#8fd9b4"; l(t, 8, 10, 6, "#c8952e"), a.dot(t, 8, 3, "#f6d87e"), a.polygon(t, [[8, 5], [12, 12], [4, 12]], "#5f93a8", "#2f5666"), a.polygon(t, [[8, 5], [10, 9], [6, 9]], "#cfeaf3"), a.r(t, 4, 12, 8, 1, "#2f5666"), a.r(t, 2, 5, 1, 8, o), a.dot(t, 2, 7, e), a.dot(t, 2, 10, e), a.r(t, 13, 5, 1, 8, o), a.dot(t, 13, 7, e), a.dot(t, 13, 10, e), a.line(t, 2, 6, 4, 4, e), a.line(t, 2, 9, 4, 8, o), a.line(t, 13, 6, 11, 4, e), a.line(t, 13, 9, 11, 8, o), s(t, 8, 13, 15, "#c8952e"), a.dot(t, 8, 14, "#f6d87e"); } }, h = {};
    o.coHinh = function (t) { return !!e[t] || !!d[t]; }, o.anhGoc = function (t) { return e[t] ? f(t) : null; }, o.veVao = function (t, a, i, r) { if (e[a]) {
        var n = f(a);
        n && t.drawImage(n, 0 | i, 0 | r, 16, 16);
    }
    else {
        var l = d[a] || d[o.DS[0]];
        i || r ? (t.save(), t.translate(0 | i, 0 | r), l(t), t.restore()) : l(t);
    } }, o.canvas = function (a) { if (e[a]) {
        if (h[a])
            return h[a];
        var i = t.Utils.canvas(32, 32), r = f(a);
        return r ? (i.ctx.imageSmoothingEnabled = !1, i.ctx.drawImage(r, 0, 0, 32, 32), h[a] = i.canvas, h[a]) : i.canvas;
    } if (d[a] || (a = o.DS[0]), !h[a]) {
        var n = t.Utils.canvas(16, 16);
        d[a](n.ctx), h[a] = n.canvas;
    } return h[a]; }, o.el = function (a, e) { e = Math.max(1, 0 | e) || 1; var i = t.Utils.canvas(16 * e, 16 * e); return i.ctx.imageSmoothingEnabled = !1, i.ctx.drawImage(o.canvas(a), 0, 0, 16 * e, 16 * e), i.canvas.className = "tm-dau-anh", i.canvas; };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #11: BMFont, load, promise, onload
// ============================================================================
!function (t) {
    "use strict";
    var e = t.BMFont = {}, r = {};
    function a(e, r) { var a = t.ASSET_VERSIONS && t.ASSET_VERSIONS[r || e]; return a ? e + "?v=" + a : e; }
    e.load = function (t, e, n) { if (r[t])
        return r[t].promise; var h = { name: t, ready: !1, promise: null }; return r[t] = h, h.promise = fetch(a(e, n)).then(function (e) { if (!e.ok)
        throw new Error("bmfont " + t + ": HTTP " + e.status); return e.text(); }).then(function (e) { var r = function (t) { for (var e = {}, r = 0, a = 0, n = String(t).split(/\r?\n/), h = 0; h < n.length; h++) {
        var i = n[h];
        if (0 !== i.indexOf("common ")) {
            if (0 === i.indexOf("char ")) {
                for (var o, c = {}, d = /(\w+)=(-?\d+)/g; o = d.exec(i);)
                    c[o[1]] = +o[2];
                if (void 0 !== c.id) {
                    e[c.id] = c;
                    var f = (c.yoffset || 0) + (c.height || 0);
                    f > a && (a = f);
                }
            }
        }
        else {
            var s = /base=(-?\d+)/.exec(i);
            s && (r = +s[1]);
        }
    } return { chars: e, base: r, bottom: a || r }; }(e); return new Promise(function (e, i) { var o = new Image; o.onload = function () { h.chars = r.chars, h.base = r.base, h.bottom = r.bottom, h.img = o, h.pages = [o], function (t) { var e = t.chars[46]; if (e && !t.chars[58] && !t.chars[33]) {
        var r = e.width, a = e.height, n = e.yoffset + e.height, h = Math.round(.75 * a), i = 2 * h + Math.round(.2 * a), o = t.chars[65] || t.chars[79], c = o ? o.yoffset : n - 1.9 * a, d = Math.round(n - c), f = Math.round(.62 * a), s = document.createElement("canvas");
        s.width = 2 * r, s.height = Math.max(i, d);
        var u = s.getContext("2d"), g = function (n, h, i, o) { u.drawImage(t.img, e.x, e.y, r, a, n, h, i, o); };
        g(0, 0, h, h), g(0, i - h, h, h);
        var v = t.chars[108] || t.chars[73], l = d - f - Math.round(.2 * a);
        v ? u.drawImage(t.img, v.x, v.y, v.width, v.height, r, 0, v.width, l) : g(r, 0, Math.round(.5 * r), l), g(r, d - f, f, f), t.pages[1] = s, t.chars[58] = { id: 58, page: 1, x: 0, y: 0, width: h, height: i, xoffset: e.xoffset, yoffset: n - i, xadvance: e.xadvance }, t.chars[33] = { id: 33, page: 1, x: r, y: 0, width: r, height: d, xoffset: e.xoffset, yoffset: n - d, xadvance: Math.round(1.05 * e.xadvance) };
    } }(h), h.ready = !0, e(h); }, o.onerror = function () { i(new Error("bmfont " + t + ": hỏng ảnh")); }, o.src = a(n); }); }).catch(function (t) { return console.warn("[PNTT]", t && t.message || t), null; }), h.promise; }, e.get = function (t) { var e = r[t]; return e && e.ready ? e : null; }, e.covers = function (t, e) { if (!t || !t.ready)
        return !1; for (var r = String(e || ""), a = 0, n = 0, h = 0; h < r.length; h++) {
        var i = r.charCodeAt(h);
        32 !== i && 9 !== i && (n++, t.chars[i] || a++);
    } return n > 0 && a <= .1 * n; }, e.renderLine = function (t, e, r) { if (!t || !t.ready)
        return null; r = r || {}; var a = String(e || ""), n = r.height || 24, h = n / t.bottom, i = Math.max(1, Math.min(3, r.dpr || window.devicePixelRatio || 1)), o = function (t, e, r) { for (var a = 0, n = t.chars[32], h = 0; h < e.length; h++) {
        var i = t.chars[e.charCodeAt(h)] || (" " === e[h] ? n : null);
        i && (a += i.xadvance);
    } return Math.ceil(a * r); }(t, a, h); if (o <= 0)
        return null; var c = document.createElement("canvas"); c.width = Math.max(1, Math.ceil(o * i)), c.height = Math.max(1, Math.ceil(n * i)), c.style.width = o + "px", c.style.height = n + "px", c.style.display = "block"; var d = c.getContext("2d"); d.imageSmoothingEnabled = !0, d.scale(i, i); for (var f = 0, s = t.chars[32], u = 0; u < a.length; u++) {
        var g = t.chars[a.charCodeAt(u)] || (" " === a[u] ? s : null);
        g && (g.width > 0 && g.height > 0 && d.drawImage(t.pages[g.page || 0] || t.img, g.x, g.y, g.width, g.height, f + g.xoffset * h, g.yoffset * h, g.width * h, g.height * h), f += g.xadvance * h);
    } return c; };
    var n = {}, h = 0;
    e.cachedLine = function (t, r, a, i) { if (!t || !t.ready)
        return null; var o = Math.max(1, Math.min(4, Math.round(2 * (i || 1)) / 2)), c = Math.round(a), d = t.name + "|" + c + "|" + o + "|" + r, f = n[d]; if (void 0 !== f)
        return f; h >= 240 && (n = {}, h = 0); var s = e.renderLine(t, r, { height: c, dpr: o }); return n[d] = s, h++, s; };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// Module #12: AssetManifestAndVersions
/* ============================================================================
 *  manifest.js — BẢNG KÊ TÀI NGUYÊN (SINH TỰ ĐỘNG — ĐỪNG SỬA TAY)
 * ----------------------------------------------------------------------------
 *  Sinh bởi: node tools/gen_asset_manifest.js
 *  Gồm 2179 file, tổng 55.20 MB.
 *
 *  Đường dẫn nào KHÔNG có trong bảng này thì bộ nạp coi như không tồn tại và
 *  bỏ qua ngay, không gọi mạng. Thêm ảnh mới vào assets/ mà quên chạy lại lệnh
 *  trên thì ảnh ấy sẽ không được nạp — phần đó vẫn vẽ bằng code như cũ.
 * ==========================================================================*/
__ns_ = __ns_ || {};
__ns_.ASSET_MANIFEST = {
  "assets/fonts/font90.png": 386673,
  "assets/items/icon_am_hon.png": 782,
  "assets/items/icon_bach_hoa_y.png": 2658,
  "assets/items/icon_bach_huyen_dao_bao.png": 2980,
  "assets/items/icon_bach_kim_an_dien_bao.png": 1888,
  "assets/items/icon_bach_kim_chien_bao.png": 2611,
  "assets/items/icon_bach_kim_khong_vong.png": 3652,
  "assets/items/icon_bach_loc_tien_bao.png": 713,
  "assets/items/icon_bach_loi_tien.png": 4249,
  "assets/items/icon_bach_nguyet_hong_lien.png": 2024,
  "assets/items/icon_bach_uong_bang_y.png": 5255,
  "assets/items/icon_bach_van_y.png": 2574,
  "assets/items/icon_bach_y.png": 497,
  "assets/items/icon_bamboo_core.png": 921,
  "assets/items/icon_bamboo_sword.png": 1515,
  "assets/items/icon_bang_linh_kiem.png": 2236,
  "assets/items/icon_bi_tich.png": 1839,
  "assets/items/icon_bi_tich_am_huyet_ma_chuong.png": 698,
  "assets/items/icon_bi_tich_anh_ky_phu.png": 775,
  "assets/items/icon_bi_tich_bang.png": 568,
  "assets/items/icon_bi_tich_bang_kiem_luan.png": 866,
  "assets/items/icon_bi_tich_bang_kiem_tran.png": 688,
  "assets/items/icon_bi_tich_bang_tam.png": 714,
  "assets/items/icon_bi_tich_bich_nguc_giang_dao.png": 769,
  "assets/items/icon_bi_tich_cat_tuong.png": 718,
  "assets/items/icon_bi_tich_cuu_huyet.png": 790,
  "assets/items/icon_bi_tich_cuu_thien_lien_am.png": 764,
  "assets/items/icon_bi_tich_cuu_u_hac_trao.png": 684,
  "assets/items/icon_bi_tich_cuu_u_ma_trao.png": 816,
  "assets/items/icon_bi_tich_dan_linh.png": 581,
  "assets/items/icon_bi_tich_dinh_than.png": 508,
  "assets/items/icon_bi_tich_hac_vu_xuyen_tam.png": 639,
  "assets/items/icon_bi_tich_ho_tam.png": 772,
  "assets/items/icon_bi_tich_hoa.png": 569,
  "assets/items/icon_bi_tich_hoa_mach.png": 649,
  "assets/items/icon_bi_tich_hoanh_tao_mac_ngan.png": 588,
  "assets/items/icon_bi_tich_huyen_anh_ma_tram.png": 680,
  "assets/items/icon_bi_tich_huyet_buc_chuong.png": 739,
  "assets/items/icon_bi_tich_huyet_liem_tram.png": 804,
  "assets/items/icon_bi_tich_huyet_nguyet_am_thuc.png": 695,
  "assets/items/icon_bi_tich_huyet_nguyet_luan_liem.png": 861,
  "assets/items/icon_bi_tich_huyet_tran.png": 580,
  "assets/items/icon_bi_tich_kiem_y.png": 585,
  "assets/items/icon_bi_tich_kim.png": 1568,
  "assets/items/icon_bi_tich_kim_chung_trao.png": 531,
  "assets/items/icon_bi_tich_kim_cuong_hoa_than.png": 814,
  "assets/items/icon_bi_tich_kim_mang.png": 519,
  "assets/items/icon_bi_tich_kim_quang_chao.png": 596,
  "assets/items/icon_bi_tich_kim_quang_cu_kiem.png": 720,
  "assets/items/icon_bi_tich_kim_thuong_giang_the.png": 818,
  "assets/items/icon_bi_tich_loi.png": 1624,
  "assets/items/icon_bi_tich_loi_chuong.png": 706,
  "assets/items/icon_bi_tich_loi_thuong_quan_dia.png": 726,
  "assets/items/icon_bi_tich_loi_xa.png": 522,
  "assets/items/icon_bi_tich_luc_tinh_truc_kiem.png": 676,
  "assets/items/icon_bi_tich_ma_bao_an.png": 785,
  "assets/items/icon_bi_tich_ma_hon_phe.png": 620,
  "assets/items/icon_bi_tich_ma_khi.png": 733,
  "assets/items/icon_bi_tich_moc.png": 2050,
  "assets/items/icon_bi_tich_moc_sinh.png": 797,
  "assets/items/icon_bi_tich_moc_xuan.png": 629,
  "assets/items/icon_bi_tich_ngoc_luu_chan_am.png": 715,
  "assets/items/icon_bi_tich_ngu_hoa_thuong_vu.png": 802,
  "assets/items/icon_bi_tich_ngu_kiem.png": 724,
  "assets/items/icon_bi_tich_ngu_kiem_thuat.png": 532,
  "assets/items/icon_bi_tich_ngu_loi_thuong_vu.png": 867,
  "assets/items/icon_bi_tich_ngu_sac_than_chuong.png": 804,
  "assets/items/icon_bi_tich_nguyet_quang.png": 825,
  "assets/items/icon_bi_tich_phi_long_tai_thien.png": 703,
  "assets/items/icon_bi_tich_phong.png": 645,
  "assets/items/icon_bi_tich_phong_hanh.png": 689,
  "assets/items/icon_bi_tich_son_ha_nhap_hoa.png": 526,
  "assets/items/icon_bi_tich_su_tu_hong.png": 561,
  "assets/items/icon_bi_tich_thanh_dang.png": 567,
  "assets/items/icon_bi_tich_thanh_lam_kiem_tru.png": 731,
  "assets/items/icon_bi_tich_thanh_long_ngam.png": 714,
  "assets/items/icon_bi_tich_thao_duoc.png": 815,
  "assets/items/icon_bi_tich_tho.png": 658,
  "assets/items/icon_bi_tich_tho_thuan.png": 812,
  "assets/items/icon_bi_tich_thuy_tien.png": 527,
  "assets/items/icon_bi_tich_tien_vu.png": 703,
  "assets/items/icon_bi_tich_tieu_canh_kiem_tran.png": 866,
  "assets/items/icon_bi_tich_tinh_tam.png": 718,
  "assets/items/icon_bi_tich_tram_ma.png": 747,
  "assets/items/icon_bi_tich_tu_anh_phuoc_tien.png": 846,
  "assets/items/icon_bi_tich_tu_linh.png": 779,
  "assets/items/icon_bi_tich_tu_van_cuong_phong.png": 732,
  "assets/items/icon_bi_tich_tu_van_ma_vuc.png": 762,
  "assets/items/icon_bi_tich_van_kiem_quy_tong.png": 762,
  "assets/items/icon_bi_tich_xich_chan.png": 612,
  "assets/items/icon_bi_tich_xich_ma_hoa_than.png": 745,
  "assets/items/icon_bich_diep_bao.png": 601,
  "assets/items/icon_bich_linh_ho.png": 2920,
  "assets/items/icon_bich_mi_linh_ton.png": 4151,
  "assets/items/icon_bich_nguc_ta_dao.png": 2375,
  "assets/items/icon_blood_herb.png": 762,
  "assets/items/icon_boi_huyet_xich.png": 900,
  "assets/items/icon_boi_thach_tam.png": 1124,
  "assets/items/icon_boi_trach_vu.png": 889,
  "assets/items/icon_boi_xa_nhan.png": 1266,
  "assets/items/icon_boi_yeu_vuong_tan.png": 1165,
  "assets/items/icon_bone.png": 717,
  "assets/items/icon_bone_crossbow.png": 1840,
  "assets/items/icon_bow.png": 587,
  "assets/items/icon_bowl.png": 739,
  "assets/items/icon_chi_ton_kiem_y.png": 6981,
  "assets/items/icon_chia_khoa.png": 562,
  "assets/items/icon_chien_huan.png": 1285,
  "assets/items/icon_chinh_khi.png": 917,
  "assets/items/icon_co_bich_moc.png": 792,
  "assets/items/icon_com_bowl.png": 755,
  "assets/items/icon_con_bang_giap.png": 744,
  "assets/items/icon_cung_khuyet_y.png": 563,
  "assets/items/icon_dan_ngu_hanh.png": 886,
  "assets/items/icon_dan_phuong.png": 843,
  "assets/items/icon_danh_hieu_chan_nhan.png": 1358,
  "assets/items/icon_danh_hieu_cu_si.png": 1335,
  "assets/items/icon_danh_hieu_lao_ma.png": 1357,
  "assets/items/icon_danh_hieu_lao_quai.png": 1358,
  "assets/items/icon_danh_hieu_lao_to.png": 1405,
  "assets/items/icon_danh_hieu_than_su.png": 1401,
  "assets/items/icon_danh_hieu_thuong_nhan.png": 1411,
  "assets/items/icon_danh_hieu_tien_tu.png": 1406,
  "assets/items/icon_danh_hieu_tinh_chu.png": 1361,
  "assets/items/icon_danh_hieu_ton_gia.png": 1341,
  "assets/items/icon_dao_si_ao_xanh.png": 4550,
  "assets/items/icon_dao_truong_toc_bac.png": 3750,
  "assets/items/icon_de_hon_thu.png": 3314,
  "assets/items/icon_dia_linh_qua.png": 916,
  "assets/items/icon_doc_tu_nam.png": 3323,
  "assets/items/icon_doc_tu_nu.png": 3041,
  "assets/items/icon_dong_hoang_chung.png": 5482,
  "assets/items/icon_essence.png": 959,
  "assets/items/icon_fish.png": 754,
  "assets/items/icon_flask.png": 849,
  "assets/items/icon_flower_hoa_duong.png": 1026,
  "assets/items/icon_flower_nguyet.png": 1055,
  "assets/items/icon_formation_board_dao_gia.png": 1269,
  "assets/items/icon_formation_board_fire.png": 5534,
  "assets/items/icon_formation_board_ma_dao.png": 1481,
  "assets/items/icon_formation_board_spirit.png": 5774,
  "assets/items/icon_formation_board_thunder.png": 1941,
  "assets/items/icon_formation_board_tu_tuong.png": 1088,
  "assets/items/icon_fungus_tu_van.png": 899,
  "assets/items/icon_giao_long_giap.png": 2069,
  "assets/items/icon_giao_long_vay.png": 1178,
  "assets/items/icon_giap_huyet_xich.png": 1631,
  "assets/items/icon_giap_moc_tam.png": 1856,
  "assets/items/icon_giap_thach_phien.png": 1717,
  "assets/items/icon_giap_trach_thao.png": 1855,
  "assets/items/icon_giap_xa_lan.png": 1742,
  "assets/items/icon_giap_yeu_vuong_tan.png": 1764,
  "assets/items/icon_giay_huyen_nham.png": 1681,
  "assets/items/icon_giay_lang_phong.png": 6564,
  "assets/items/icon_giay_tat_phong.png": 6854,
  "assets/items/icon_giay_thanh_moc.png": 1480,
  "assets/items/icon_giay_van_bo.png": 6532,
  "assets/items/icon_giay_xich_viem.png": 1523,
  "assets/items/icon_gourd.png": 1887,
  "assets/items/icon_hac_bo_y.png": 2711,
  "assets/items/icon_hac_phieu.png": 701,
  "assets/items/icon_hac_tien.png": 1041,
  "assets/items/icon_hac_tu_kiem_tran.png": 4488,
  "assets/items/icon_hac_vu_ma_phien.png": 3559,
  "assets/items/icon_hac_y.png": 488,
  "assets/items/icon_hac_y_mach_bac.png": 2221,
  "assets/items/icon_han_tinh.png": 908,
  "assets/items/icon_hao_nhien_nho_bao.png": 2011,
  "assets/items/icon_herb_bang.png": 929,
  "assets/items/icon_herb_huyet.png": 820,
  "assets/items/icon_herb_linh.png": 897,
  "assets/items/icon_herb_long_huyet.png": 1039,
  "assets/items/icon_herb_tay_ue.png": 888,
  "assets/items/icon_hiep_nghia_lenh.png": 1001,
  "assets/items/icon_ho_ly_trang_hong.png": 5342,
  "assets/items/icon_hoa_hinh_thach.png": 863,
  "assets/items/icon_hoa_kim_thuong.png": 2235,
  "assets/items/icon_hoa_lap_y.png": 4466,
  "assets/items/icon_hoa_linh_kiem.png": 2264,
  "assets/items/icon_hoang_cuu_bao_y.png": 7659,
  "assets/items/icon_hoang_lan_giap.png": 2162,
  "assets/items/icon_hoang_loi_thuong.png": 1757,
  "assets/items/icon_hoat_tu_y.png": 575,
  "assets/items/icon_hon_phien.png": 1102,
  "assets/items/icon_hop_bi_tich_hau_ky.png": 1578,
  "assets/items/icon_hop_ngoai_trang.png": 1473,
  "assets/items/icon_hop_qua_tan_thu.png": 1136,
  "assets/items/icon_hop_van_bao.png": 1082,
  "assets/items/icon_hop_y_phuc.png": 1486,
  "assets/items/icon_htd_ngoc_phu.png": 800,
  "assets/items/icon_hu_anh_phi_hanh.png": 5437,
  "assets/items/icon_hu_khong_lenh.png": 797,
  "assets/items/icon_huyen_bang_kinh.png": 2744,
  "assets/items/icon_huyen_cot_y.png": 6101,
  "assets/items/icon_huyen_quy_giap_phien.png": 929,
  "assets/items/icon_huyen_thiet_phu.png": 26586,
  "assets/items/icon_huyen_thiet_trong_kiem.png": 2336,
  "assets/items/icon_huyet_anh_y.png": 449,
  "assets/items/icon_huyet_kiem.png": 3321,
  "assets/items/icon_huyet_ma_liem.png": 618,
  "assets/items/icon_huyet_ma_phu.png": 3783,
  "assets/items/icon_huyet_ngoc_chi.png": 855,
  "assets/items/icon_huyet_ngoc_tu_y.png": 4173,
  "assets/items/icon_huyet_nguyet_ung.png": 2185,
  "assets/items/icon_huyet_tu_dao_bao.png": 3441,
  "assets/items/icon_huyet_tu_nu_huyet_nguyet.png": 3406,
  "assets/items/icon_iron_saber.png": 612,
  "assets/items/icon_iron_spear.png": 587,
  "assets/items/icon_iron_sword.png": 566,
  "assets/items/icon_khoi_loi_bich_moc.png": 8038,
  "assets/items/icon_khoi_loi_huyen_thiet.png": 9285,
  "assets/items/icon_khoi_loi_yeu_cot.png": 8619,
  "assets/items/icon_kiem_hap.png": 1458,
  "assets/items/icon_kiem_linh.png": 632,
  "assets/items/icon_kiem_tran_toc_bac.png": 4564,
  "assets/items/icon_kiem_tu_nam_thanh_tieu.png": 2500,
  "assets/items/icon_kiem_tu_nu_nguyet_lam.png": 2326,
  "assets/items/icon_kim_cang_the_bao.png": 2684,
  "assets/items/icon_kim_ho_canh_kim.png": 7070,
  "assets/items/icon_kim_ho_huyen_thiet.png": 6456,
  "assets/items/icon_kim_ho_thiet_tich.png": 5394,
  "assets/items/icon_kim_ngan_tien_bao.png": 492,
  "assets/items/icon_kim_phi_kiem.png": 1239,
  "assets/items/icon_kim_truc_y.png": 1367,
  "assets/items/icon_kim_van_dao_bao.png": 2771,
  "assets/items/icon_lam_phi_kiem.png": 2729,
  "assets/items/icon_lam_y.png": 398,
  "assets/items/icon_lan_thanh_trum_dau.png": 5629,
  "assets/items/icon_lan_thanh_y.png": 652,
  "assets/items/icon_leaf_thanh_moc.png": 984,
  "assets/items/icon_leaf_token.png": 1781,
  "assets/items/icon_linh_ho_cuu_duong.png": 3105,
  "assets/items/icon_linh_ho_thien_hoa.png": 3083,
  "assets/items/icon_linh_ho_xich_diem.png": 2803,
  "assets/items/icon_linh_ke_can.png": 932,
  "assets/items/icon_linh_lang_tan_do.png": 1508,
  "assets/items/icon_linh_noan.png": 876,
  "assets/items/icon_linh_quy_hoang_nham.png": 4277,
  "assets/items/icon_linh_quy_thach_boi.png": 3099,
  "assets/items/icon_linh_quy_tran_nhac.png": 5152,
  "assets/items/icon_linh_sung_dan.png": 446,
  "assets/items/icon_loi_oa_loi_van.png": 5546,
  "assets/items/icon_loi_oa_thien_loi.png": 11683,
  "assets/items/icon_loi_oa_tu_dien.png": 9673,
  "assets/items/icon_long_tuong_y.png": 6533,
  "assets/items/icon_luc_phi_kiem.png": 2641,
  "assets/items/icon_luc_tinh.png": 839,
  "assets/items/icon_luc_tinh_kiem.png": 2220,
  "assets/items/icon_lung_hau_y.png": 965,
  "assets/items/icon_lung_ho_y.png": 2966,
  "assets/items/icon_ly_hoa_y.png": 4221,
  "assets/items/icon_ma_tri_mac.png": 1909,
  "assets/items/icon_ma_vuong_bao.png": 2064,
  "assets/items/icon_mac_tu.png": 1031,
  "assets/items/icon_mai_ngung_y.png": 3709,
  "assets/items/icon_man_ho_tu_bao.png": 2296,
  "assets/items/icon_man_ho_tu_y.png": 520,
  "assets/items/icon_manh_bi_tich_ha.png": 851,
  "assets/items/icon_manh_bi_tich_thuong.png": 904,
  "assets/items/icon_manh_giay.png": 758,
  "assets/items/icon_manh_giay_am_hieu_2.png": 749,
  "assets/items/icon_manh_giay_am_hieu_3.png": 689,
  "assets/items/icon_manh_yeu_dan_cap_3.png": 835,
  "assets/items/icon_mi_tu_diep_vu.png": 3250,
  "assets/items/icon_mi_tu_nam_huyen_diep.png": 2880,
  "assets/items/icon_minh_chung_y.png": 3402,
  "assets/items/icon_minh_cot_ma_bao.png": 586,
  "assets/items/icon_moc_linh_giap.png": 1183,
  "assets/items/icon_mu_bach_van.png": 4479,
  "assets/items/icon_mu_nguyet_bach.png": 6086,
  "assets/items/icon_mu_tieu_dao.png": 3957,
  "assets/items/icon_mu_tieu_dao_linh.png": 1032,
  "assets/items/icon_mu_tu_lien.png": 5474,
  "assets/items/icon_nam_do_den.png": 3002,
  "assets/items/icon_nam_luyen_khi_bach_y.png": 2717,
  "assets/items/icon_nam_luyen_khi_hoang_lam.png": 3269,
  "assets/items/icon_nam_luyen_khi_huyet_anh.png": 2415,
  "assets/items/icon_nam_luyen_khi_thach_phong.png": 3477,
  "assets/items/icon_nam_luyen_khi_thanh_lam.png": 2549,
  "assets/items/icon_nam_luyen_khi_thanh_van.png": 2191,
  "assets/items/icon_nam_luyen_khi_tram_sa.png": 2472,
  "assets/items/icon_nam_luyen_khi_tu_quang.png": 2210,
  "assets/items/icon_nam_tan_tu_truc_co_mac_van.png": 1994,
  "assets/items/icon_nam_tu_y.png": 7334,
  "assets/items/icon_nanh_ho.png": 630,
  "assets/items/icon_ngan_ho_y.png": 3375,
  "assets/items/icon_ngoa_huyet_xich.png": 1459,
  "assets/items/icon_ngoa_thach_de.png": 1440,
  "assets/items/icon_ngoa_trach_thao.png": 1702,
  "assets/items/icon_ngoa_xa_bi.png": 1730,
  "assets/items/icon_ngoa_yeu_vuong_tan.png": 1648,
  "assets/items/icon_ngu_hanh_thao.png": 749,
  "assets/items/icon_ngu_lan.png": 1190,
  "assets/items/icon_ngua_hac_tho.png": 684,
  "assets/items/icon_nguu_sung.png": 482,
  "assets/items/icon_nguyen_dao_y.png": 539,
  "assets/items/icon_nhan_huyen_nham.png": 1493,
  "assets/items/icon_nhan_huyet_xich.png": 1068,
  "assets/items/icon_nhan_lang_tam.png": 6621,
  "assets/items/icon_nhan_thach_cot.png": 1017,
  "assets/items/icon_nhan_thanh_moc.png": 1885,
  "assets/items/icon_nhan_trach_linh.png": 1237,
  "assets/items/icon_nhan_tu_than.png": 6351,
  "assets/items/icon_nhan_xa_nha.png": 1136,
  "assets/items/icon_nhan_xich_viem.png": 1921,
  "assets/items/icon_nhan_yeu_vuong_tan.png": 1143,
  "assets/items/icon_nho_tu_nu_thanh_truc.png": 2353,
  "assets/items/icon_nhuyen_tien.png": 4205,
  "assets/items/icon_non_la.png": 1719,
  "assets/items/icon_nu_ao_quay_den.png": 2237,
  "assets/items/icon_nu_bach_tu.png": 3939,
  "assets/items/icon_nu_luyen_khi_hac_y.png": 2480,
  "assets/items/icon_nu_luyen_khi_thanh_y.png": 2348,
  "assets/items/icon_nu_luyen_khi_y_nu.png": 2471,
  "assets/items/icon_nu_luyen_khi_y_nu_kem_reu.png": 2490,
  "assets/items/icon_nu_luyen_khi_y_nu_vang_cam.png": 2223,
  "assets/items/icon_nu_luyen_khi_y_nu_xanh_ngoc.png": 2329,
  "assets/items/icon_nu_sung_hoa_do.png": 4745,
  "assets/items/icon_nu_thanh_ngoc.png": 2804,
  "assets/items/icon_nu_tim_den.png": 3835,
  "assets/items/icon_oan_hon.png": 838,
  "assets/items/icon_ore.png": 1018,
  "assets/items/icon_phai_linh_y.png": 2861,
  "assets/items/icon_pham_hon.png": 621,
  "assets/items/icon_phap_boi_lang_hon.png": 1823,
  "assets/items/icon_phap_boi_ngung_than.png": 1712,
  "assets/items/icon_phap_boi_tam_yeu.png": 966,
  "assets/items/icon_phap_boi_tu_linh.png": 1376,
  "assets/items/icon_phap_boi_tu_tinh.png": 1801,
  "assets/items/icon_phi_dao.png": 5295,
  "assets/items/icon_phi_diep.png": 2035,
  "assets/items/icon_phi_hanh_ho_lo.png": 6152,
  "assets/items/icon_phong_bao_hac_bao.png": 3092,
  "assets/items/icon_phong_bao_thien_anh.png": 4043,
  "assets/items/icon_phong_bao_u_phong.png": 3773,
  "assets/items/icon_phong_linh.png": 833,
  "assets/items/icon_phong_loi_si.png": 3455,
  "assets/items/icon_phong_song_duc.png": 756,
  "assets/items/icon_phong_song_si.png": 1584,
  "assets/items/icon_phong_tinh.png": 905,
  "assets/items/icon_phong_van_linh_phien.png": 5185,
  "assets/items/icon_phu_han_bang.png": 1926,
  "assets/items/icon_phu_hoa.png": 1786,
  "assets/items/icon_phu_kim_giap.png": 1884,
  "assets/items/icon_phu_kim_long.png": 1066,
  "assets/items/icon_phu_kim_o.png": 1024,
  "assets/items/icon_phu_loi_dong.png": 1848,
  "assets/items/icon_phu_thanh_tam.png": 1899,
  "assets/items/icon_phu_tho_don.png": 1324,
  "assets/items/icon_phu_toc_hanh.png": 1928,
  "assets/items/icon_pill.png": 842,
  "assets/items/icon_pill_blue.png": 876,
  "assets/items/icon_pill_crimson.png": 737,
  "assets/items/icon_pill_doi_dao.png": 780,
  "assets/items/icon_pill_gold.png": 894,
  "assets/items/icon_pill_jade.png": 765,
  "assets/items/icon_pill_tay_linh_can.png": 577,
  "assets/items/icon_pill_violet.png": 940,
  "assets/items/icon_pill_white.png": 723,
  "assets/items/icon_poison_needle.png": 2161,
  "assets/items/icon_potion.png": 772,
  "assets/items/icon_quan_dui.png": 823,
  "assets/items/icon_quan_dui_den.png": 2233,
  "assets/items/icon_quan_vu_y.png": 2671,
  "assets/items/icon_quy_dien.png": 924,
  "assets/items/icon_quy_la_phien.png": 33968,
  "assets/items/icon_quy_lao_bao.png": 574,
  "assets/items/icon_quy_tu_nam_u_minh.png": 2702,
  "assets/items/icon_quy_tu_nu_u_hon.png": 2832,
  "assets/items/icon_quy_tuc_thuy_chau.png": 846,
  "assets/items/icon_quyen_anh.png": 3400,
  "assets/items/icon_rau_trang_lao_to.png": 2977,
  "assets/items/icon_root_dia_linh.png": 898,
  "assets/items/icon_ruong_khoi_loi.png": 1002,
  "assets/items/icon_ruong_phi_hanh.png": 1170,
  "assets/items/icon_sao_ngoc_luu.png": 4282,
  "assets/items/icon_sat_luc_y.png": 807,
  "assets/items/icon_scroll.png": 2056,
  "assets/items/icon_seed_dia_linh.png": 607,
  "assets/items/icon_seed_duong.png": 550,
  "assets/items/icon_seed_huyet.png": 606,
  "assets/items/icon_seed_long.png": 667,
  "assets/items/icon_seed_luc.png": 596,
  "assets/items/icon_seed_ngoc.png": 606,
  "assets/items/icon_seed_ngu_hanh.png": 645,
  "assets/items/icon_seed_nguhanhthao.png": 971,
  "assets/items/icon_seed_thanh.png": 514,
  "assets/items/icon_seed_truc_co.png": 678,
  "assets/items/icon_seed_van.png": 643,
  "assets/items/icon_shoot.png": 880,
  "assets/items/icon_so_sach_den.png": 617,
  "assets/items/icon_spirit_fish.png": 1099,
  "assets/items/icon_spirit_stone.png": 755,
  "assets/items/icon_stone_core.png": 941,
  "assets/items/icon_ta_tu_y.png": 455,
  "assets/items/icon_ta_tu_y_xanh.png": 462,
  "assets/items/icon_tan_mo_y.png": 652,
  "assets/items/icon_tan_moc_y.png": 1657,
  "assets/items/icon_tay_niem_phu.png": 550,
  "assets/items/icon_tham_than.png": 1828,
  "assets/items/icon_than_kiem_y.png": 645,
  "assets/items/icon_than_su_phap_bao.png": 3513,
  "assets/items/icon_thanh_huyen_kiem.png": 1077,
  "assets/items/icon_thanh_lam_dao_bao.png": 1978,
  "assets/items/icon_thanh_lam_y.png": 2475,
  "assets/items/icon_thanh_loan_bich_vu.png": 2295,
  "assets/items/icon_thanh_loan_so_loan.png": 1940,
  "assets/items/icon_thanh_loan_thien_vu.png": 3099,
  "assets/items/icon_thanh_tam_y.png": 736,
  "assets/items/icon_thanh_tieu_ngoc_cam.png": 2840,
  "assets/items/icon_thanh_y.png": 468,
  "assets/items/icon_thap_lang_y.png": 2878,
  "assets/items/icon_the_tu_nam.png": 2697,
  "assets/items/icon_the_tu_nu_kim_cang.png": 2426,
  "assets/items/icon_the_tu_nu_toc_dai.png": 3210,
  "assets/items/icon_thi_khoi_bach.png": 7899,
  "assets/items/icon_thi_khoi_dong.png": 8719,
  "assets/items/icon_thi_khoi_thanh.png": 5577,
  "assets/items/icon_thien_luan_kiem_y.png": 6940,
  "assets/items/icon_thiet_hoan.png": 2207,
  "assets/items/icon_thu_hon_3.png": 941,
  "assets/items/icon_thu_hon_4.png": 947,
  "assets/items/icon_thu_hon_6.png": 1035,
  "assets/items/icon_thu_tuong_giap.png": 6984,
  "assets/items/icon_thuy_mach_bi_phien.png": 940,
  "assets/items/icon_tieu_bach_y.png": 2686,
  "assets/items/icon_tieu_truc_y.png": 2895,
  "assets/items/icon_toai_khong_linh_chi.png": 812,
  "assets/items/icon_toc_truong_y.png": 604,
  "assets/items/icon_tong_mon_lenh.png": 1071,
  "assets/items/icon_tong_ngoc_y.png": 1413,
  "assets/items/icon_tri_vu_bao.png": 749,
  "assets/items/icon_tru_ma_lenh.png": 930,
  "assets/items/icon_truc_co_bach_kim.png": 4088,
  "assets/items/icon_truc_co_thao.png": 755,
  "assets/items/icon_truc_con.png": 2250,
  "assets/items/icon_truc_tieu.png": 3237,
  "assets/items/icon_tu_giac_ma_bao.png": 674,
  "assets/items/icon_tu_khi_dan.png": 794,
  "assets/items/icon_tu_lam_thien_y.png": 4429,
  "assets/items/icon_tu_quang_y.png": 486,
  "assets/items/icon_tu_si_hon.png": 722,
  "assets/items/icon_tu_si_thuong_co.png": 2211,
  "assets/items/icon_tu_tinh.png": 892,
  "assets/items/icon_tu_van_dao_bao.png": 3251,
  "assets/items/icon_tu_van_phien.png": 2547,
  "assets/items/icon_tui_can_khon.png": 510,
  "assets/items/icon_tung_van_dai_dao.png": 446,
  "assets/items/icon_tuyet_son_kiem_y.png": 615,
  "assets/items/icon_van_hoang_huyet_lan.png": 733,
  "assets/items/icon_van_khuc_thu.png": 1471,
  "assets/items/icon_van_lo_lao_ma_bao.png": 616,
  "assets/items/icon_van_xich_nhat_tuyen.png": 6885,
  "assets/items/icon_vc_moi_huyet_tinh.png": 304,
  "assets/items/icon_vc_moi_long_huong.png": 290,
  "assets/items/icon_vc_moi_van_khau.png": 294,
  "assets/items/icon_vc_rau_con_bang.png": 341,
  "assets/items/icon_vc_vay_con_bang.png": 351,
  "assets/items/icon_vuong_lam_hac_bao.png": 3095,
  "assets/items/icon_vuong_lam_y.png": 7894,
  "assets/items/icon_vuong_lap_y.png": 3152,
  "assets/items/icon_xich_diem_quy_dan.png": 1002,
  "assets/items/icon_xich_kim_phu.png": 1071,
  "assets/items/icon_xich_long_huyet.png": 613,
  "assets/items/icon_xich_phi_kiem.png": 2629,
  "assets/items/icon_xich_viem_song_kich.png": 4655,
  "assets/items/icon_xich_viem_y.png": 2837,
  "assets/items/icon_xuyen_son_phien.png": 665,
  "assets/items/icon_xuyen_son_thiet_giap.png": 8663,
  "assets/items/icon_y_bao_chu_sa.png": 3852,
  "assets/items/icon_yeu_dan_cap_1.png": 812,
  "assets/items/icon_yeu_dan_cap_2.png": 764,
  "assets/items/icon_yeu_dan_cap_3.png": 890,
  "assets/items/icon_yeu_dan_cap_4.png": 781,
  "assets/items/icon_yeu_dan_cap_5.png": 830,
  "assets/items/icon_yeu_dan_cap_6.png": 933,
  "assets/items/icon_yeu_huyet_cap_4.png": 644,
  "assets/items/icon_yeu_huyet_cap_6.png": 631,
  "assets/items/item_tay_ue_thao_32x32.png": 447,
  "assets/items/vu_khi_moi_preview/contact_sheet.jpg": 74979,
  "assets/items/vu_khi_moi_preview/icon_cuu_chuyen_linh_chau.png": 6713,
  "assets/items/vu_khi_moi_preview/icon_huyen_quang_bao_kinh.png": 6126,
  "assets/items/vu_khi_moi_preview/icon_luong_nghi_ngoc_hoan.png": 6855,
  "assets/items/vu_khi_moi_preview/icon_ngu_sac_luu_van_tan.png": 5366,
  "assets/items/vu_khi_moi_preview/icon_pha_gioi_ngoc_thuoc.png": 3107,
  "assets/items/vu_khi_moi_preview/icon_son_ha_tran_an.png": 6710,
  "assets/items/vu_khi_moi_preview/icon_tam_muoi_hoa_lo.png": 6603,
  "assets/items/vu_khi_moi_preview/icon_that_dieu_tinh_ban.png": 7410,
  "assets/items/vu_khi_moi_preview/icon_thien_cong_khoi_loi_tam_hach.png": 6640,
  "assets/items/vu_khi_moi_preview/icon_van_tuong_dao_quyen.png": 5819,
  "assets/objects/bamboo_wanted_board.png": 21150,
  "assets/objects/bich_ngoc_co_moc_cao.png": 11389,
  "assets/objects/bich_ngoc_co_moc_tang.png": 9871,
  "assets/objects/campfire_6.png": 1262,
  "assets/objects/campfire_7.png": 1341,
  "assets/objects/campfire_8.png": 1513,
  "assets/objects/cave_entrance.png": 12189,
  "assets/objects/cave_pillar.png": 3990,
  "assets/objects/cay_la_do.png": 6497,
  "assets/objects/da_te_co_dai.png": 6604,
  "assets/objects/dan_lo_thang_long.png": 6575,
  "assets/objects/day_gai_do.png": 10429,
  "assets/objects/dlu_mat_su_tu.png": 6458,
  "assets/objects/dlu_nghe_da.png": 4250,
  "assets/objects/dlu_rong_da.png": 20756,
  "assets/objects/dlu_rong_da_lat.png": 20651,
  "assets/objects/dtv_lau_trong_tai.png": 9733,
  "assets/objects/dtv_su_tu.png": 2290,
  "assets/objects/dtv_tru_den.png": 1147,
  "assets/objects/fallen_log.png": 524,
  "assets/objects/fence_horizontal.png": 1727,
  "assets/objects/fence_vertical.png": 1303,
  "assets/objects/foothill_rock_gold.png": 1290,
  "assets/objects/foothill_rock_grey.png": 1471,
  "assets/objects/foothill_rock_small_grey.png": 776,
  "assets/objects/foothill_stone_gold.png": 554,
  "assets/objects/foothill_stone_gold_flat.png": 421,
  "assets/objects/forest_bush_cardamom.png": 1737,
  "assets/objects/forest_bush_dense.png": 1472,
  "assets/objects/forest_bush_spread.png": 1388,
  "assets/objects/forest_tree_ancient_wide.png": 9276,
  "assets/objects/forest_tree_lean.png": 6506,
  "assets/objects/forest_tree_round.png": 6195,
  "assets/objects/forest_tree_tall.png": 10607,
  "assets/objects/forest_tree_windswept_fork.png": 8289,
  "assets/objects/garden_crop_cluster.png": 5199,
  "assets/objects/ground_plant.png": 1074,
  "assets/objects/ground_shrub.png": 1034,
  "assets/objects/herb.png": 3834,
  "assets/objects/herb_plot_sheet.png": 15600,
  "assets/objects/ho_huyet_ngoc.png": 9459,
  "assets/objects/htv_dai_dau_gia.png": 3659,
  "assets/objects/htv_long_thu.png": 2708,
  "assets/objects/htv_quay.png": 2798,
  "assets/objects/htv_sap_den.png": 8629,
  "assets/objects/hut.png": 10569,
  "assets/objects/huyet_lien.png": 8743,
  "assets/objects/huyet_moc.png": 17865,
  "assets/objects/kpah_lakeside_rest.png": 1271,
  "assets/objects/kpah_reed.png": 1769,
  "assets/objects/linh_duoc_do.png": 7795,
  "assets/objects/llv_cong_rao.png": 2787,
  "assets/objects/llv_gieng.png": 1925,
  "assets/objects/llv_lao.png": 7280,
  "assets/objects/llv_nha.png": 11209,
  "assets/objects/long_uyen_banner.png": 9033,
  "assets/objects/long_uyen_brazier.png": 4201,
  "assets/objects/long_uyen_dragon_relief.png": 128766,
  "assets/objects/long_uyen_dragon_statue.png": 6874,
  "assets/objects/long_uyen_moss_rocks.png": 11702,
  "assets/objects/mach_han_tinh.png": 3734,
  "assets/objects/mach_luc_tinh.png": 4221,
  "assets/objects/mach_moc_tinh.png": 3680,
  "assets/objects/mach_ngu_hanh.png": 3692,
  "assets/objects/mach_tu_tinh.png": 3584,
  "assets/objects/mo_bao_tai.png": 3158,
  "assets/objects/mo_cot_chong.png": 5517,
  "assets/objects/mo_cuoc.png": 2837,
  "assets/objects/mo_den.png": 3475,
  "assets/objects/mo_dong_quang.png": 2643,
  "assets/objects/mo_goong.png": 2681,
  "assets/objects/mtc_cong.png": 2418,
  "assets/objects/mtc_dinh.png": 1658,
  "assets/objects/mtc_mieu.png": 12479,
  "assets/objects/nam_phat_sang.png": 9897,
  "assets/objects/nguhanhthao_plot.png": 6410,
  "assets/objects/pc_den_da.png": 1523,
  "assets/objects/pc_quan_sau.png": 5540,
  "assets/objects/pc_quan_truoc.png": 4424,
  "assets/objects/phong_linh_thao.png": 1374,
  "assets/objects/phong_tinh_mach.png": 2540,
  "assets/objects/pvd_lau_cong.png": 7210,
  "assets/objects/pvd_mieu.png": 2239,
  "assets/objects/pvd_thap.png": 4387,
  "assets/objects/quang_huyet_tinh.png": 7074,
  "assets/objects/rock_big.png": 8553,
  "assets/objects/rock_small.png": 2052,
  "assets/objects/tam_gioi_clouds.png": 269116,
  "assets/objects/tan_vien_blue_banner.png": 4803,
  "assets/objects/tan_vien_fence_lamp.png": 4752,
  "assets/objects/tan_vien_flower_bush.png": 7207,
  "assets/objects/tan_vien_lantern_banner.png": 5161,
  "assets/objects/tan_vien_log_pile.png": 6107,
  "assets/objects/tan_vien_scarecrow.png": 4422,
  "assets/objects/tan_vien_stele.png": 6183,
  "assets/objects/tay_ue_thao_1_32x32.png": 371,
  "assets/objects/tay_ue_thao_2_32x32.png": 384,
  "assets/objects/tay_ue_thao_3_32x32.png": 430,
  "assets/objects/tay_ue_thao_sheet_96x32.png": 862,
  "assets/objects/tay_ue_thao_variant_1_32x32.png": 371,
  "assets/objects/tay_ue_thao_variant_2_32x32.png": 385,
  "assets/objects/tay_ue_thao_variant_3_32x32.png": 430,
  "assets/objects/tgt_dinh_ngoc.png": 10331,
  "assets/objects/tgt_lau_ngoc.png": 20015,
  "assets/objects/tgt_ma_lau.png": 16312,
  "assets/objects/tgt_u_ma_nhai.png": 8696,
  "assets/objects/tgt_van_ma_dien.png": 10504,
  "assets/objects/tham_nui_co_bui.png": 24087,
  "assets/objects/tlg_cho.png": 6764,
  "assets/objects/tlg_dai_dien.png": 15725,
  "assets/objects/tlg_lao_sau.png": 7295,
  "assets/objects/tlg_lao_truoc.png": 5594,
  "assets/objects/tlg_mon_nam.png": 5995,
  "assets/objects/tlg_mon_tay.png": 5895,
  "assets/objects/tlg_pho_lau.png": 26072,
  "assets/objects/tlg_thap.png": 9698,
  "assets/objects/tlg_thap_canh.png": 4242,
  "assets/objects/tlg_thuy_dinh.png": 5697,
  "assets/objects/truc_co_thao.png": 1677,
  "assets/objects/uuv_thap_canh.png": 10103,
  "assets/objects/village_well.png": 2144,
  "assets/prologue/kim-dan-xich-long-v2.png": 122595,
  "assets/sprites/_TEMPLATE_body_320x192.png": 6498,
  "assets/sprites/aura/aura_d_effect_186.png": 2436,
  "assets/sprites/aura/aura_d_effect_187.png": 2510,
  "assets/sprites/aura/aura_d_effect_188.png": 2412,
  "assets/sprites/aura/aura_d_effect_189.png": 2633,
  "assets/sprites/aura/aura_d_effect_190.png": 2245,
  "assets/sprites/aura/aura_he_am.png": 5280,
  "assets/sprites/aura/aura_he_bang.png": 3848,
  "assets/sprites/aura/aura_he_hoa.png": 5752,
  "assets/sprites/aura/aura_he_hon.png": 8390,
  "assets/sprites/aura/aura_he_kim.png": 5250,
  "assets/sprites/aura/aura_he_loi.png": 3957,
  "assets/sprites/aura/aura_he_moc.png": 4419,
  "assets/sprites/aura/aura_he_phong.png": 4511,
  "assets/sprites/aura/aura_he_quang.png": 5217,
  "assets/sprites/aura/aura_he_tho.png": 5262,
  "assets/sprites/aura/aura_he_thuy.png": 4899,
  "assets/sprites/bich-mi-linh-ton-64/full-sheet.png": 176839,
  "assets/sprites/bich-mi-linh-ton-64/tay.png": 3665,
  "assets/sprites/costumes/bach-hoa-y-64/full-sheet.png": 75263,
  "assets/sprites/costumes/bach-hoa-y-64/tay.png": 3048,
  "assets/sprites/costumes/bach-huyen-dao-bao-64/full-sheet.png": 107144,
  "assets/sprites/costumes/bach-huyen-dao-bao-64/tay.png": 4130,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-00.png": 4373,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-01.png": 4445,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-02.png": 4423,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-03.png": 4385,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-04.png": 4453,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-05.png": 4509,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-06.png": 8826,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-07.png": 8795,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-08.png": 4468,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-09.png": 4419,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-10.png": 4552,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-11.png": 4520,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-12.png": 4690,
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-13.png": 4533,
  "assets/sprites/costumes/bach-kim-chien-bao-128/full-sheet.png": 123766,
  "assets/sprites/costumes/bach-kim-chien-bao-128/halo-master.png": 1215,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-00.png": 3905,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-01.png": 3904,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-02.png": 3904,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-03.png": 3873,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-04.png": 3867,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-05.png": 3975,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-06.png": 3799,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-07.png": 3808,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-08.png": 3727,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-09.png": 3728,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-10.png": 3856,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-11.png": 3807,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-12.png": 3850,
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-13.png": 4056,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-00.png": 3917,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-01.png": 3855,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-02.png": 3803,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-03.png": 3774,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-04.png": 3824,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-05.png": 3996,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-06.png": 4044,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-07.png": 3952,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-08.png": 3484,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-09.png": 3403,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-10.png": 3948,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-11.png": 3947,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-12.png": 4042,
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-13.png": 4050,
  "assets/sprites/costumes/bach-kim-chien-bao-128/tay.png": 5110,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-00.png": 4374,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-01.png": 4309,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-02.png": 4387,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-03.png": 4373,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-04.png": 4310,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-05.png": 4222,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-06.png": 4402,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-07.png": 4374,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-08.png": 4092,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-09.png": 4019,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-10.png": 4258,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-11.png": 4171,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-12.png": 4266,
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-13.png": 4245,
  "assets/sprites/costumes/bach-kim-chien-bao-64/full-sheet.png": 115073,
  "assets/sprites/costumes/bach-kim-chien-bao-64/tay.png": 4447,
  "assets/sprites/costumes/bach-kim-khong-vong-64/full-sheet.png": 119953,
  "assets/sprites/costumes/bach-kim-khong-vong-64/tay.png": 5195,
  "assets/sprites/costumes/bach-uong-bang-y-64/full-sheet.png": 147389,
  "assets/sprites/costumes/bach-uong-bang-y-64/tay.png": 3512,
  "assets/sprites/costumes/bach-y-64/full-sheet.png": 105713,
  "assets/sprites/costumes/bach-y-64/tay.png": 3833,
  "assets/sprites/costumes/bich-mi-linh-ton-64/full-sheet.png": 178245,
  "assets/sprites/costumes/bich-mi-linh-ton-64/tay.png": 3665,
  "assets/sprites/costumes/chu-sa-y-64/full-sheet.png": 122805,
  "assets/sprites/costumes/chu-sa-y-64/tay.png": 4139,
  "assets/sprites/costumes/dao-si-ao-xanh-64/full-sheet.png": 154437,
  "assets/sprites/costumes/dao-si-ao-xanh-64/tay.png": 4711,
  "assets/sprites/costumes/dao-truong-toc-bac-64/full-sheet.png": 122013,
  "assets/sprites/costumes/dao-truong-toc-bac-64/tay.png": 2767,
  "assets/sprites/costumes/doc-tu-nam-64/full-sheet.png": 110929,
  "assets/sprites/costumes/doc-tu-nam-64/tay.png": 3770,
  "assets/sprites/costumes/doc-tu-nu-64/full-sheet.png": 103404,
  "assets/sprites/costumes/doc-tu-nu-64/tay.png": 4029,
  "assets/sprites/costumes/hac-tu-kiem-tran-64/full-sheet.png": 152464,
  "assets/sprites/costumes/hac-tu-kiem-tran-64/tay.png": 3649,
  "assets/sprites/costumes/hac-y-64/full-sheet.png": 80648,
  "assets/sprites/costumes/hac-y-64/tay.png": 3926,
  "assets/sprites/costumes/hac-y-mach-bac-64/full-sheet.png": 84142,
  "assets/sprites/costumes/hac-y-mach-bac-64/tay.png": 3915,
  "assets/sprites/costumes/hao-nhien-nho-bao-64/full-sheet.png": 90123,
  "assets/sprites/costumes/hao-nhien-nho-bao-64/tay.png": 3498,
  "assets/sprites/costumes/ho-ly-trang-hong-64/full-sheet.png": 165877,
  "assets/sprites/costumes/ho-ly-trang-hong-64/tay.png": 4605,
  "assets/sprites/costumes/hoa-lap-y-64/full-sheet.png": 121745,
  "assets/sprites/costumes/hoa-lap-y-64/tay.png": 6457,
  "assets/sprites/costumes/huyet-ngoc-tu-y-64/full-sheet.png": 143572,
  "assets/sprites/costumes/huyet-ngoc-tu-y-64/tay.png": 4423,
  "assets/sprites/costumes/huyet-tu-dao-bao-64/full-sheet.png": 100970,
  "assets/sprites/costumes/huyet-tu-dao-bao-64/tay.png": 4045,
  "assets/sprites/costumes/huyet-tu-nu-huyet-nguyet-64/full-sheet.png": 109312,
  "assets/sprites/costumes/huyet-tu-nu-huyet-nguyet-64/tay.png": 4192,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/aura/down.png": 8877,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/aura/left.png": 3111,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/aura/right.png": 3119,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/aura/up.png": 8925,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/body-sheet.png": 635372,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-00.png": 13836,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-01.png": 14195,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-02.png": 14178,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-03.png": 14035,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-04.png": 13983,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-05.png": 14154,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-06.png": 18720,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-07.png": 18608,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-08.png": 11885,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-09.png": 11459,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-10.png": 13399,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-11.png": 13680,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-12.png": 14224,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-13.png": 14024,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/full-sheet.png": 680626,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-00.png": 14394,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-01.png": 14040,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-02.png": 14320,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-03.png": 14274,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-04.png": 14186,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-05.png": 14523,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-06.png": 14111,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-07.png": 14208,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-08.png": 11999,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-09.png": 11960,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-10.png": 14022,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-11.png": 14047,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-12.png": 14376,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-13.png": 14643,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-00.png": 14298,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-01.png": 14010,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-02.png": 14433,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-03.png": 14099,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-04.png": 14089,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-05.png": 14569,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-06.png": 14132,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-07.png": 14419,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-08.png": 12042,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-09.png": 12034,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-10.png": 13961,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-11.png": 14147,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-12.png": 14383,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-13.png": 14600,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/tay.png": 5182,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-00.png": 10322,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-01.png": 10474,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-02.png": 10406,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-03.png": 10394,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-04.png": 10594,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-05.png": 10886,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-06.png": 10294,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-07.png": 10323,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-08.png": 8878,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-09.png": 8855,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-10.png": 10385,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-11.png": 10283,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-12.png": 10691,
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-13.png": 11052,
  "assets/sprites/costumes/kiem-tu-nam-thanh-tieu-64/full-sheet.png": 85293,
  "assets/sprites/costumes/kiem-tu-nam-thanh-tieu-64/tay.png": 4722,
  "assets/sprites/costumes/kiem-tu-nu-nguyet-lam-64/full-sheet.png": 85635,
  "assets/sprites/costumes/kiem-tu-nu-nguyet-lam-64/tay.png": 3543,
  "assets/sprites/costumes/kim-cang-the-bao-64/full-sheet.png": 82065,
  "assets/sprites/costumes/kim-cang-the-bao-64/tay.png": 4065,
  "assets/sprites/costumes/kim-truc-y-64/full-sheet.png": 106824,
  "assets/sprites/costumes/kim-truc-y-64/tay.png": 5177,
  "assets/sprites/costumes/kim-van-dao-bao-64/full-sheet.png": 92901,
  "assets/sprites/costumes/kim-van-dao-bao-64/tay.png": 3659,
  "assets/sprites/costumes/lung-ho-y-64/full-sheet.png": 106020,
  "assets/sprites/costumes/lung-ho-y-64/tay.png": 5082,
  "assets/sprites/costumes/ly-hoa-y-64/full-sheet.png": 127105,
  "assets/sprites/costumes/ly-hoa-y-64/tay.png": 3484,
  "assets/sprites/costumes/mai-ngung-y-64/full-sheet.png": 112177,
  "assets/sprites/costumes/mai-ngung-y-64/tay.png": 3733,
  "assets/sprites/costumes/mi-tu-diep-vu-64/full-sheet.png": 101608,
  "assets/sprites/costumes/mi-tu-diep-vu-64/tay.png": 4514,
  "assets/sprites/costumes/mi-tu-nam-huyen-diep-64/full-sheet.png": 98107,
  "assets/sprites/costumes/mi-tu-nam-huyen-diep-64/tay.png": 4102,
  "assets/sprites/costumes/minh-chung-y-64/full-sheet.png": 90896,
  "assets/sprites/costumes/minh-chung-y-64/tay.png": 3775,
  "assets/sprites/costumes/nam-do-den-64/full-sheet.png": 112870,
  "assets/sprites/costumes/nam-do-den-64/tay.png": 3730,
  "assets/sprites/costumes/nam-luyen-khi-bach-y-64/full-sheet.png": 94946,
  "assets/sprites/costumes/nam-luyen-khi-bach-y-64/tay.png": 4098,
  "assets/sprites/costumes/nam-luyen-khi-hoang-lam-64/full-sheet.png": 104326,
  "assets/sprites/costumes/nam-luyen-khi-hoang-lam-64/tay.png": 3619,
  "assets/sprites/costumes/nam-luyen-khi-huyet-anh-64/full-sheet.png": 78865,
  "assets/sprites/costumes/nam-luyen-khi-huyet-anh-64/tay.png": 3866,
  "assets/sprites/costumes/nam-luyen-khi-thach-phong-64/full-sheet.png": 112812,
  "assets/sprites/costumes/nam-luyen-khi-thach-phong-64/tay.png": 3114,
  "assets/sprites/costumes/nam-luyen-khi-thanh-lam-64/full-sheet.png": 86554,
  "assets/sprites/costumes/nam-luyen-khi-thanh-lam-64/tay.png": 2651,
  "assets/sprites/costumes/nam-luyen-khi-thanh-van-64/full-sheet.png": 81431,
  "assets/sprites/costumes/nam-luyen-khi-thanh-van-64/tay.png": 3649,
  "assets/sprites/costumes/nam-luyen-khi-tram-sa-64/full-sheet.png": 80067,
  "assets/sprites/costumes/nam-luyen-khi-tram-sa-64/tay.png": 4045,
  "assets/sprites/costumes/nam-luyen-khi-tu-quang-64/full-sheet.png": 79186,
  "assets/sprites/costumes/nam-luyen-khi-tu-quang-64/tay.png": 3873,
  "assets/sprites/costumes/nam-tan-tu-truc-co-mac-van-64/full-sheet.png": 63983,
  "assets/sprites/costumes/nam-tan-tu-truc-co-mac-van-64/tay.png": 3784,
  "assets/sprites/costumes/ngan-ho-y-64/full-sheet.png": 99584,
  "assets/sprites/costumes/ngan-ho-y-64/tay.png": 2858,
  "assets/sprites/costumes/nho-tu-nu-thanh-truc-64/full-sheet.png": 90086,
  "assets/sprites/costumes/nho-tu-nu-thanh-truc-64/tay.png": 3641,
  "assets/sprites/costumes/nu-ao-quay-den-64/full-sheet.png": 65214,
  "assets/sprites/costumes/nu-ao-quay-den-64/tay.png": 4575,
  "assets/sprites/costumes/nu-bach-tu-64/full-sheet.png": 108929,
  "assets/sprites/costumes/nu-bach-tu-64/tay.png": 3285,
  "assets/sprites/costumes/nu-luyen-khi-hac-y-64/full-sheet.png": 70276,
  "assets/sprites/costumes/nu-luyen-khi-hac-y-64/tay.png": 3243,
  "assets/sprites/costumes/nu-luyen-khi-thanh-y-64/full-sheet.png": 84160,
  "assets/sprites/costumes/nu-luyen-khi-thanh-y-64/tay.png": 3752,
  "assets/sprites/costumes/nu-luyen-khi-y-nu-64/full-sheet.png": 76077,
  "assets/sprites/costumes/nu-luyen-khi-y-nu-64/tay.png": 4260,
  "assets/sprites/costumes/nu-luyen-khi-y-nu-kem-reu-64/full-sheet.png": 80318,
  "assets/sprites/costumes/nu-luyen-khi-y-nu-kem-reu-64/tay.png": 2934,
  "assets/sprites/costumes/nu-luyen-khi-y-nu-vang-cam-64/full-sheet.png": 85802,
  "assets/sprites/costumes/nu-luyen-khi-y-nu-vang-cam-64/tay.png": 4559,
  "assets/sprites/costumes/nu-luyen-khi-y-nu-xanh-ngoc-64/full-sheet.png": 76304,
  "assets/sprites/costumes/nu-luyen-khi-y-nu-xanh-ngoc-64/tay.png": 3466,
  "assets/sprites/costumes/nu-sung-hoa-do-64/full-sheet.png": 138175,
  "assets/sprites/costumes/nu-sung-hoa-do-64/tay.png": 3705,
  "assets/sprites/costumes/nu-thanh-ngoc-64/full-sheet.png": 101538,
  "assets/sprites/costumes/nu-thanh-ngoc-64/tay.png": 3817,
  "assets/sprites/costumes/nu-tim-den-64/full-sheet.png": 101070,
  "assets/sprites/costumes/nu-tim-den-64/tay.png": 3346,
  "assets/sprites/costumes/phai-linh-y-64/full-sheet.png": 98423,
  "assets/sprites/costumes/phai-linh-y-64/tay.png": 3368,
  "assets/sprites/costumes/quan-dui-den-64/full-sheet.png": 74992,
  "assets/sprites/costumes/quan-dui-den-64/tay.png": 4901,
  "assets/sprites/costumes/quan-vu-y-64/full-sheet.png": 98329,
  "assets/sprites/costumes/quan-vu-y-64/tay.png": 3798,
  "assets/sprites/costumes/quy-tu-nam-u-minh-64/full-sheet.png": 97714,
  "assets/sprites/costumes/quy-tu-nam-u-minh-64/tay.png": 4012,
  "assets/sprites/costumes/quy-tu-nu-u-hon-64/full-sheet.png": 93376,
  "assets/sprites/costumes/quy-tu-nu-u-hon-64/tay.png": 3439,
  "assets/sprites/costumes/rau-trang-lao-to-64/full-sheet.png": 98382,
  "assets/sprites/costumes/rau-trang-lao-to-64/tay.png": 5870,
  "assets/sprites/costumes/tan-moc-y-64/full-sheet.png": 109936,
  "assets/sprites/costumes/tan-moc-y-64/tay.png": 4427,
  "assets/sprites/costumes/than-su-phap-bao-64/full-sheet.png": 120110,
  "assets/sprites/costumes/than-su-phap-bao-64/tay.png": 4248,
  "assets/sprites/costumes/thanh-lam-y-64/full-sheet.png": 75187,
  "assets/sprites/costumes/thanh-lam-y-64/tay.png": 3944,
  "assets/sprites/costumes/thap-lang-y-64/full-sheet.png": 87902,
  "assets/sprites/costumes/thap-lang-y-64/tay.png": 3814,
  "assets/sprites/costumes/the-tu-nam-64/full-sheet.png": 91984,
  "assets/sprites/costumes/the-tu-nam-64/tay.png": 3712,
  "assets/sprites/costumes/the-tu-nu-kim-cang-64/full-sheet.png": 79855,
  "assets/sprites/costumes/the-tu-nu-kim-cang-64/tay.png": 4586,
  "assets/sprites/costumes/the-tu-nu-toc-dai-64/full-sheet.png": 91745,
  "assets/sprites/costumes/the-tu-nu-toc-dai-64/tay.png": 4472,
  "assets/sprites/costumes/tieu-bach-y-64/full-sheet.png": 99727,
  "assets/sprites/costumes/tieu-bach-y-64/tay.png": 3839,
  "assets/sprites/costumes/tieu-truc-y-64/full-sheet.png": 96202,
  "assets/sprites/costumes/tieu-truc-y-64/tay.png": 3643,
  "assets/sprites/costumes/toc-truong-hoa-vu-64/full-sheet.png": 148398,
  "assets/sprites/costumes/toc-truong-hoa-vu-64/tay.png": 2975,
  "assets/sprites/costumes/toc-truong-lam-vu-64/full-sheet.png": 144516,
  "assets/sprites/costumes/toc-truong-lam-vu-64/tay.png": 2675,
  "assets/sprites/costumes/toc-truong-thach-vu-64/full-sheet.png": 150646,
  "assets/sprites/costumes/toc-truong-thach-vu-64/tay.png": 3120,
  "assets/sprites/costumes/truc-co-bach-kim-64/full-sheet.png": 139549,
  "assets/sprites/costumes/truc-co-bach-kim-64/tay.png": 4000,
  "assets/sprites/costumes/tu-lam-thien-y-64/full-sheet.png": 138363,
  "assets/sprites/costumes/tu-lam-thien-y-64/tay.png": 4886,
  "assets/sprites/costumes/tu-si-thuong-co-64/full-sheet.png": 66410,
  "assets/sprites/costumes/tu-si-thuong-co-64/tay.png": 4445,
  "assets/sprites/costumes/tu-van-dao-bao-64/full-sheet.png": 101319,
  "assets/sprites/costumes/tu-van-dao-bao-64/tay.png": 3804,
  "assets/sprites/costumes/vuong-lam-hac-bao-64/full-sheet.png": 97343,
  "assets/sprites/costumes/vuong-lam-hac-bao-64/tay.png": 3714,
  "assets/sprites/costumes/vuong-lap-y-64/full-sheet.png": 112583,
  "assets/sprites/costumes/vuong-lap-y-64/tay.png": 4097,
  "assets/sprites/costumes/xich-viem-y-64/full-sheet.png": 97705,
  "assets/sprites/costumes/xich-viem-y-64/tay.png": 3736,
  "assets/sprites/fish/avatar_309.png": 255,
  "assets/sprites/fish/avatar_314.png": 260,
  "assets/sprites/fish/avatar_315.png": 282,
  "assets/sprites/fish/avatar_316.png": 1268,
  "assets/sprites/fish/avatar_329.png": 398,
  "assets/sprites/fish/avatar_330.png": 553,
  "assets/sprites/fx/am_hon.png": 8359,
  "assets/sprites/fx/anh_ky_phu_qibing.png": 12943,
  "assets/sprites/fx/anh_ky_phu_qibing2.png": 4829,
  "assets/sprites/fx/anh_ky_phu_tuowei.png": 22731,
  "assets/sprites/fx/anh_ky_pixel.png": 6897,
  "assets/sprites/fx/bach-quy/demon-six-poses.png": 76577,
  "assets/sprites/fx/bang_kiem_luan_bf.png": 53553,
  "assets/sprites/fx/bang_kiem_luan_jz.png": 58359,
  "assets/sprites/fx/bang_kiem_luan_sword.png": 2008,
  "assets/sprites/fx/bang_kiem_tran.png": 71161,
  "assets/sprites/fx/bang_kiem_tran_add.png": 1413870,
  "assets/sprites/fx/bich_nguc_ta_dao_giang.png": 176452,
  "assets/sprites/fx/cat_tuong.png": 184899,
  "assets/sprites/fx/cat_tuong_add.png": 160349,
  "assets/sprites/fx/cuu_u_no.png": 117768,
  "assets/sprites/fx/cuu_u_no_add.png": 142887,
  "assets/sprites/fx/cuu_u_set.png": 114418,
  "assets/sprites/fx/cuu_u_set_add.png": 3912,
  "assets/sprites/fx/cuu_u_thich.png": 62582,
  "assets/sprites/fx/cuu_u_thich_add.png": 102465,
  "assets/sprites/fx/cuu_u_trang.png": 79797,
  "assets/sprites/fx/cuu_u_xoay.png": 19485,
  "assets/sprites/fx/dao_gia_can.png": 31144,
  "assets/sprites/fx/dao_gia_can_add.png": 325311,
  "assets/sprites/fx/dao_gia_khon.png": 39454,
  "assets/sprites/fx/dao_gia_khon_add.png": 190118,
  "assets/sprites/fx/dao_gia_que.png": 9184,
  "assets/sprites/fx/dao_gia_van.png": 14894,
  "assets/sprites/fx/doan-truong-doc-trach-claws-v2.png": 1088,
  "assets/sprites/fx/effect_skill1_jian.png": 154691,
  "assets/sprites/fx/effect_skill1_jianzhen.png": 117352,
  "assets/sprites/fx/giao_long_body.png": 7362,
  "assets/sprites/fx/giao_long_head.png": 8936,
  "assets/sprites/fx/giao_long_head_back.png": 6086,
  "assets/sprites/fx/giao_long_head_front.png": 9139,
  "assets/sprites/fx/hac_vu.png": 141031,
  "assets/sprites/fx/hoa_kim_thuong_attack_ci.png": 1436,
  "assets/sprites/fx/hoa_kim_thuong_attack_quan.png": 1019,
  "assets/sprites/fx/hoang_loi_long_vu.png": 2200,
  "assets/sprites/fx/huyet_buc_chuong.png": 226714,
  "assets/sprites/fx/huyet_co_animated.png": 3036,
  "assets/sprites/fx/huyet_co_pixel.png": 1239,
  "assets/sprites/fx/huyet_hon.png": 2093,
  "assets/sprites/fx/huyet_kiem_blue.png": 4972,
  "assets/sprites/fx/huyet_kiem_purple.png": 5920,
  "assets/sprites/fx/huyet_kiem_red.png": 3113,
  "assets/sprites/fx/huyet_liem_tram.png": 96725,
  "assets/sprites/fx/huyet_liem_tram_add.png": 118246,
  "assets/sprites/fx/huyet_ma_liem_daoguang.png": 32377,
  "assets/sprites/fx/huyet_ma_liem_fore.png": 41277,
  "assets/sprites/fx/huyet_nguyet.png": 110208,
  "assets/sprites/fx/kiem_linh.png": 3188,
  "assets/sprites/fx/kim_long_phap_tuong_dragons.png": 470312,
  "assets/sprites/fx/kim_long_phap_tuong_guardian.png": 195304,
  "assets/sprites/fx/kim_long_phu.png": 178124,
  "assets/sprites/fx/kim_long_phu_add.png": 115441,
  "assets/sprites/fx/kim_o_phu.png": 266134,
  "assets/sprites/fx/kim_o_phu_add.png": 821767,
  "assets/sprites/fx/kim_quang_cu_kiem.png": 27199,
  "assets/sprites/fx/kim_quang_no_add.png": 159178,
  "assets/sprites/fx/kim_quang_tran_add.png": 364283,
  "assets/sprites/fx/kim_thuong_giang_the.png": 142555,
  "assets/sprites/fx/kim_thuong_giang_the_add.png": 153487,
  "assets/sprites/fx/linh-ho-bao-kich/00000.png": 8617,
  "assets/sprites/fx/linh-ho-bao-kich/00001.png": 9218,
  "assets/sprites/fx/linh-ho-bao-kich/00002.png": 9594,
  "assets/sprites/fx/linh-ho-bao-kich/00003.png": 9653,
  "assets/sprites/fx/linh-ho-bao-kich/00004.png": 9677,
  "assets/sprites/fx/linh-ho-bao-kich/00005.png": 9761,
  "assets/sprites/fx/linh-ho-bao-kich/00006.png": 9478,
  "assets/sprites/fx/linh-ho-bao-kich/00007.png": 9465,
  "assets/sprites/fx/loan_loi_bao_add.png": 71677,
  "assets/sprites/fx/loan_loi_hoa_tran.png": 864644,
  "assets/sprites/fx/loan_loi_hoa_tran_add.png": 652274,
  "assets/sprites/fx/loi_dong.png": 14601,
  "assets/sprites/fx/loi_nhap_nhay_114.png": 3945,
  "assets/sprites/fx/loi_si_dieu_side_wing.png": 244158,
  "assets/sprites/fx/loi_si_dieu_wings.png": 319251,
  "assets/sprites/fx/loi_thuong_quan_dia_no_add.png": 129805,
  "assets/sprites/fx/loi_thuong_quan_dia_nut_add.png": 68398,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Bullet_01.png": 4235,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Bullet_02.png": 4385,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Bullet_03.png": 4522,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Bullet_04.png": 5118,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_01.png": 20130,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_02.png": 21805,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_03.png": 22216,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_04.png": 21235,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_05.png": 19556,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_06.png": 20415,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_07.png": 20021,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_08.png": 18847,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_09.png": 16946,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_10.png": 15534,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_11.png": 14605,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_12.png": 14531,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_13.png": 13414,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_14.png": 12524,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_15.png": 10663,
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_16.png": 8821,
  "assets/sprites/fx/long-viem-cao/00000.png": 5116,
  "assets/sprites/fx/long-viem-cao/00001.png": 4372,
  "assets/sprites/fx/long-viem-cao/00002.png": 2790,
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0000.png": 4198,
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0001.png": 5857,
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0002.png": 3662,
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0003.png": 2454,
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0004.png": 1590,
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0005.png": 1273,
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0006.png": 1096,
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0007.png": 369,
  "assets/sprites/fx/luc_tinh_kiem/lizi01.png": 2406,
  "assets/sprites/fx/luc_tinh_kiem/lizi02.png": 3008,
  "assets/sprites/fx/luc_tinh_kiem/lizi03.png": 3026,
  "assets/sprites/fx/luc_tinh_kiem/lizi04.png": 2388,
  "assets/sprites/fx/luc_tinh_kiem/lizi05.png": 1948,
  "assets/sprites/fx/luc_tinh_kiem/lizi06.png": 1411,
  "assets/sprites/fx/luc_tinh_kiem/lizi07.png": 1229,
  "assets/sprites/fx/luc_tinh_kiem/xiaosan01.png": 6429,
  "assets/sprites/fx/luc_tinh_kiem/xiaosan02.png": 6692,
  "assets/sprites/fx/luc_tinh_kiem/xiaosan03.png": 5366,
  "assets/sprites/fx/luc_tinh_kiem/xiaosan04.png": 1484,
  "assets/sprites/fx/ma_bao_an.png": 178849,
  "assets/sprites/fx/ma_bao_an_add.png": 455219,
  "assets/sprites/fx/ma_chuong.png": 281618,
  "assets/sprites/fx/ma_chuong_add.png": 97884,
  "assets/sprites/fx/ma_hon_phe/gt_01.png": 4760,
  "assets/sprites/fx/ma_hon_phe/gt_03.png": 4422,
  "assets/sprites/fx/ma_hon_phe/gt_05.png": 4524,
  "assets/sprites/fx/ma_hon_phe/gt_07.png": 4392,
  "assets/sprites/fx/ma_hon_phe/gt_09.png": 4539,
  "assets/sprites/fx/ma_hon_phe/gt_11.png": 4902,
  "assets/sprites/fx/ma_trao.png": 112333,
  "assets/sprites/fx/ma_tri_mac_son_ha.png": 107543,
  "assets/sprites/fx/ngu_loi_thuong_vu_no_add.png": 82009,
  "assets/sprites/fx/ngu_loi_thuong_vu_nut_add.png": 38585,
  "assets/sprites/fx/nguyet_anh_kiem.png": 3700,
  "assets/sprites/fx/nguyet_quang.png": 36514,
  "assets/sprites/fx/no_lua.png": 9899,
  "assets/sprites/fx/phat_song_chuong.png": 2483,
  "assets/sprites/fx/phi_dao_xuyen.png": 90147,
  "assets/sprites/fx/phi_long.png": 20902,
  "assets/sprites/fx/phi_long_sword.png": 138708,
  "assets/sprites/fx/phong_doc/frame_4136.png": 70538,
  "assets/sprites/fx/phong_doc/frame_4137.png": 71532,
  "assets/sprites/fx/phong_doc/frame_4138.png": 79183,
  "assets/sprites/fx/phong_doc/frame_4139.png": 79064,
  "assets/sprites/fx/phong_doc/frame_4140.png": 76013,
  "assets/sprites/fx/phong_doc/frame_4141.png": 73025,
  "assets/sprites/fx/phong_song_si_tiem_than_128x64.png": 14516,
  "assets/sprites/fx/quy-mon/demon-jaw.png": 20323,
  "assets/sprites/fx/quy-mon/demon-upper.png": 120692,
  "assets/sprites/fx/quy-mon/gate.png": 99856,
  "assets/sprites/fx/quy_an.png": 22365,
  "assets/sprites/fx/sao_ngoc_luu_burst_add.png": 89911,
  "assets/sprites/fx/sao_ngoc_luu_streak_add.png": 55437,
  "assets/sprites/fx/than_chuong.png": 307652,
  "assets/sprites/fx/than_chuong_add.png": 125464,
  "assets/sprites/fx/thanh-lan-doc-mang-back-v2.png": 3323,
  "assets/sprites/fx/thanh-lan-doc-mang-body-v2.png": 2246,
  "assets/sprites/fx/thanh-lan-doc-mang-front-v2.png": 3307,
  "assets/sprites/fx/thanh-lan-doc-mang-v2.png": 2924,
  "assets/sprites/fx/thanh_bang_kiem_tru.png": 5773,
  "assets/sprites/fx/thanh_bang_kiem_tru_add.png": 168839,
  "assets/sprites/fx/thanh_lam_kiem_tru.png": 11262,
  "assets/sprites/fx/thanh_tieu.png": 126317,
  "assets/sprites/fx/thao_duoc.png": 116596,
  "assets/sprites/fx/thao_duoc_add.png": 212834,
  "assets/sprites/fx/thien_kiem.png": 5993,
  "assets/sprites/fx/tien_vu.png": 189567,
  "assets/sprites/fx/tien_vu_add.png": 34105,
  "assets/sprites/fx/tram_ma.png": 182921,
  "assets/sprites/fx/tram_ma_add.png": 40280,
  "assets/sprites/fx/trim/bang_kiem_tran.png": 4641,
  "assets/sprites/fx/trim/bang_kiem_tran_add.png": 1408064,
  "assets/sprites/fx/trim/cat_tuong.png": 204872,
  "assets/sprites/fx/trim/cat_tuong_add.png": 151988,
  "assets/sprites/fx/trim/kim_long_phu.png": 94513,
  "assets/sprites/fx/trim/kim_long_phu_add.png": 109165,
  "assets/sprites/fx/trim/kim_o_phu.png": 229748,
  "assets/sprites/fx/trim/kim_o_phu_add.png": 849995,
  "assets/sprites/fx/trim/ma_bao_an.png": 147310,
  "assets/sprites/fx/trim/ma_bao_an_add.png": 442241,
  "assets/sprites/fx/trim/thanh_bang_kiem_tru.png": 74,
  "assets/sprites/fx/trim/thanh_bang_kiem_tru_add.png": 169046,
  "assets/sprites/fx/trim/thao_duoc.png": 114222,
  "assets/sprites/fx/trim/thao_duoc_add.png": 201015,
  "assets/sprites/fx/trim/tien_vu.png": 205079,
  "assets/sprites/fx/trim/tien_vu_add.png": 26033,
  "assets/sprites/fx/trim/tram_ma.png": 143321,
  "assets/sprites/fx/trim/tram_ma_add.png": 38213,
  "assets/sprites/fx/truc_con_action2.png": 61710,
  "assets/sprites/fx/truc_con_action2_add.png": 8352,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Bullet_01.png": 4252,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Bullet_02.png": 4356,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Bullet_03.png": 4569,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Bullet_04.png": 5026,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_01.png": 19750,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_02.png": 21594,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_03.png": 22003,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_04.png": 20564,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_05.png": 19320,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_06.png": 20580,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_07.png": 19700,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_08.png": 18230,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_09.png": 16916,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_10.png": 15596,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_11.png": 14612,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_12.png": 14498,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_13.png": 13210,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_14.png": 12492,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_15.png": 10566,
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_16.png": 8913,
  "assets/sprites/fx/tu_tuong_hoa_add.png": 751515,
  "assets/sprites/fx/tu_tuong_kim_add.png": 280294,
  "assets/sprites/fx/tu_tuong_moc_add.png": 754771,
  "assets/sprites/fx/tu_tuong_nhan_add.png": 98206,
  "assets/sprites/fx/tu_tuong_skill3_add.png": 724131,
  "assets/sprites/fx/tu_tuong_skill4_add.png": 624307,
  "assets/sprites/fx/tu_tuong_thuy_add.png": 727918,
  "assets/sprites/fx/tu_van_phien_ma_khi.png": 249015,
  "assets/sprites/fx/van_can_con.png": 164714,
  "assets/sprites/fx/xich_chan.png": 71419,
  "assets/sprites/fx/xich_long_phun_lua.png": 15055,
  "assets/sprites/fx/xich_long_v2_phun_lua.png": 4189,
  "assets/sprites/linh_sung/bich_vu.png": 17005,
  "assets/sprites/linh_sung/canh_kim.png": 60177,
  "assets/sprites/linh_sung/cuu_duong.png": 20269,
  "assets/sprites/linh_sung/de_hon_thu.png": 23755,
  "assets/sprites/linh_sung/hac_bao.png": 21643,
  "assets/sprites/linh_sung/hoang_nham.png": 9142,
  "assets/sprites/linh_sung/huyen_thiet.png": 44595,
  "assets/sprites/linh_sung/loi_van.png": 31536,
  "assets/sprites/linh_sung/so_loan.png": 14823,
  "assets/sprites/linh_sung/thach_boi.png": 7357,
  "assets/sprites/linh_sung/thien_anh.png": 23958,
  "assets/sprites/linh_sung/thien_hoa.png": 19490,
  "assets/sprites/linh_sung/thien_loi.png": 64129,
  "assets/sprites/linh_sung/thien_vu.png": 24734,
  "assets/sprites/linh_sung/thiet_tich.png": 33961,
  "assets/sprites/linh_sung/tran_nhac.png": 10916,
  "assets/sprites/linh_sung/tu_dien.png": 51556,
  "assets/sprites/linh_sung/u_phong.png": 23771,
  "assets/sprites/linh_sung/vfx_bach_ho_tram.png": 53180,
  "assets/sprites/linh_sung/vfx_canh_kim_liet_dia.png": 49354,
  "assets/sprites/linh_sung/vfx_cuu_thien_cuong_phong.png": 112944,
  "assets/sprites/linh_sung/vfx_cuu_tieu_loi_phat.png": 91477,
  "assets/sprites/linh_sung/vfx_dia_mach_chan.png": 16113,
  "assets/sprites/linh_sung/vfx_dia_tru.png": 8133,
  "assets/sprites/linh_sung/vfx_hit_ma_khi.png": 54768,
  "assets/sprites/linh_sung/vfx_hoi_loan_vu.png": 25420,
  "assets/sprites/linh_sung/vfx_huyen_thiet_trao.png": 14626,
  "assets/sprites/linh_sung/vfx_kim_giap_ho_than.png": 30763,
  "assets/sprites/linh_sung/vfx_kim_o.png": 11985,
  "assets/sprites/linh_sung/vfx_lang_khong_phi_kich.png": 37954,
  "assets/sprites/linh_sung/vfx_liet_diem.png": 23722,
  "assets/sprites/linh_sung/vfx_linh_vu_phi_nhan.png": 9000,
  "assets/sprites/linh_sung/vfx_loan_minh_cuu_thien.png": 53773,
  "assets/sprites/linh_sung/vfx_loi_thiet_tien.png": 13952,
  "assets/sprites/linh_sung/vfx_loi_tri_ba.png": 54850,
  "assets/sprites/linh_sung/vfx_nham_giap.png": 6599,
  "assets/sprites/linh_sung/vfx_phong_nhan_tram.png": 10133,
  "assets/sprites/linh_sung/vfx_tan_vu_quyet.png": 38623,
  "assets/sprites/linh_sung/vfx_thach_nha.png": 2789,
  "assets/sprites/linh_sung/vfx_thanh_vu_tien.png": 4364,
  "assets/sprites/linh_sung/vfx_thien_duc_tuyet_tram.png": 18517,
  "assets/sprites/linh_sung/vfx_thien_hoa_lien.png": 10905,
  "assets/sprites/linh_sung/vfx_thien_loi_co.png": 109616,
  "assets/sprites/linh_sung/vfx_thien_van.png": 19429,
  "assets/sprites/linh_sung/vfx_thien_vu_lac.png": 35509,
  "assets/sprites/linh_sung/vfx_thiet_am_ho_khieu.png": 11025,
  "assets/sprites/linh_sung/vfx_tran_nhac_an.png": 13495,
  "assets/sprites/linh_sung/vfx_tu_loi_chau.png": 15963,
  "assets/sprites/linh_sung/vfx_xich_hoa_chau.png": 3162,
  "assets/sprites/linh_sung/xich_diem.png": 16181,
  "assets/sprites/mob/bach_ho_tuyet.png": 59090,
  "assets/sprites/mob/bach_ho_tuyet_boss_v2.png": 213418,
  "assets/sprites/mob/chick_yellow.png": 1777,
  "assets/sprites/mob/chicken_brown.png": 8831,
  "assets/sprites/mob/chicken_eggs.png": 1162,
  "assets/sprites/mob/chicken_nest.png": 900,
  "assets/sprites/mob/chicken_white.png": 4390,
  "assets/sprites/mob/cho_lang.png": 7473,
  "assets/sprites/mob/doc_dang_yeu.png": 34000,
  "assets/sprites/mob/duoc_linh_thu.png": 24907,
  "assets/sprites/mob/horse.png": 11372,
  "assets/sprites/mob/htd_loi_thu.png": 689035,
  "assets/sprites/mob/khoi_loi_bich_moc.png": 484895,
  "assets/sprites/mob/khoi_loi_huyen_thiet.png": 575003,
  "assets/sprites/mob/khoi_loi_yeu_cot.png": 588623,
  "assets/sprites/mob/linh_ho_tran_son.png": 4950879,
  "assets/sprites/mob/ll_huyet_nguyet_ung.png": 35268,
  "assets/sprites/mob/lu_long_tich.png": 43781,
  "assets/sprites/mob/ngan_mao_hong.png": 47179,
  "assets/sprites/mob/ngan_mao_hong_v2.png": 1646958,
  "assets/sprites/mob/nhen_bach_ngoc.png": 475951,
  "assets/sprites/mob/nhen_ngoc_con.png": 75991,
  "assets/sprites/mob/pd_lon_rung.png": 24273,
  "assets/sprites/mob/pd_lon_rung_dau_dan.png": 37472,
  "assets/sprites/mob/pd_lon_rung_hac.png": 21669,
  "assets/sprites/mob/sau_truc.png": 16606,
  "assets/sprites/mob/son_chuot.png": 16397,
  "assets/sprites/mob/song_duc_ma_bao.png": 315587,
  "assets/sprites/mob/thach_giap_yeu.png": 51142,
  "assets/sprites/mob/thach_mach_vuong.png": 398278,
  "assets/sprites/mob/thach_quy.png": 175769,
  "assets/sprites/mob/thach_quy_bd.png": 170484,
  "assets/sprites/mob/thach_than.png": 107100,
  "assets/sprites/mob/than_thu_xich_long.png": 51412,
  "assets/sprites/mob/than_thu_xich_long_v2.png": 118039,
  "assets/sprites/mob/thi_khoi_bach.png": 479605,
  "assets/sprites/mob/thi_khoi_dong.png": 602350,
  "assets/sprites/mob/thi_khoi_thanh.png": 397858,
  "assets/sprites/mob/u_minh_cu_mang.png": 432651,
  "assets/sprites/mob/vc_ha_giai.png": 20703,
  "assets/sprites/mob/vc_thuy_xa.png": 19356,
  "assets/sprites/mob/vc_thuy_yeu.png": 45511,
  "assets/sprites/mob/xich_ma.png": 83221,
  "assets/sprites/mob/xich_mang_vuong.png": 299785,
  "assets/sprites/mob/xich_nhan_nguu.png": 146944,
  "assets/sprites/mob/xich_nhan_nguu_ngang.png": 123879,
  "assets/sprites/mob/xich_tinh_mang.png": 32883,
  "assets/sprites/mob/xuyen_son_giap.png": 92144,
  "assets/sprites/mob/xuyen_son_giap_bd.png": 103053,
  "assets/sprites/mob/yeu_quai_ha_pham.png": 24268,
  "assets/sprites/mob/yl_hac_tien.png": 23400,
  "assets/sprites/mob/yl_tinh_son_ho.png": 23037,
  "assets/sprites/mount/hac_tien.png": 157815,
  "assets/sprites/mount/huyet_nguyet_ung.png": 142576,
  "assets/sprites/mount/kim_phi_kiem.png": 4235,
  "assets/sprites/mount/ngua_hac_tho.png": 23492,
  "assets/sprites/mount/ngua_hac_tho_2.png": 50707,
  "assets/sprites/mount/phi_hanh_ho_lo.png": 106351,
  "assets/sprites/mount/tham_than.png": 45340,
  "assets/sprites/novice/accessory-jade.png": 2155,
  "assets/sprites/novice/aura-qi_ring.png": 1821,
  "assets/sprites/novice/contact-3x.png": 31290,
  "assets/sprites/novice/eyeColor-blue.png": 1590,
  "assets/sprites/novice/eyeColor-brown.png": 1593,
  "assets/sprites/novice/eyeColor-green.png": 1593,
  "assets/sprites/novice/female-tien_tu-bach_y/accessory.png": 842,
  "assets/sprites/novice/female-tien_tu-bach_y/arms_front.png": 4594,
  "assets/sprites/novice/female-tien_tu-bach_y/aura.png": 842,
  "assets/sprites/novice/female-tien_tu-bach_y/bag.png": 2468,
  "assets/sprites/novice/female-tien_tu-bach_y/body.png": 9617,
  "assets/sprites/novice/female-tien_tu-bach_y/character.png": 21447,
  "assets/sprites/novice/female-tien_tu-bach_y/eyes.png": 1593,
  "assets/sprites/novice/female-tien_tu-bach_y/hair_back.png": 5578,
  "assets/sprites/novice/female-tien_tu-bach_y/hair_front.png": 5114,
  "assets/sprites/novice/female-tien_tu-bach_y/hat.png": 842,
  "assets/sprites/novice/female-tien_tu-bach_y/outfit.png": 7057,
  "assets/sprites/novice/female-tien_tu-bach_y/outfit_under.png": 7287,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-0.png": 849,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-1.png": 853,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-2.png": 849,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-3.png": 856,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-4.png": 852,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-5.png": 819,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-6.png": 849,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-7.png": 838,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-0.png": 731,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-1.png": 781,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-2.png": 731,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-3.png": 722,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-4.png": 757,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-5.png": 796,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-6.png": 731,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-7.png": 718,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-0.png": 728,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-1.png": 766,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-2.png": 728,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-3.png": 709,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-4.png": 754,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-5.png": 790,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-6.png": 728,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-7.png": 718,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-0.png": 663,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-1.png": 684,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-2.png": 663,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-3.png": 703,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-4.png": 664,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-5.png": 655,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-6.png": 663,
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-7.png": 653,
  "assets/sprites/novice/female-tien_tu-bach_y/shoes.png": 1690,
  "assets/sprites/novice/female-tien_tu-bach_y/sleeves_front.png": 6598,
  "assets/sprites/novice/female-tien_tu-hac_y/accessory.png": 842,
  "assets/sprites/novice/female-tien_tu-hac_y/arms_front.png": 4594,
  "assets/sprites/novice/female-tien_tu-hac_y/aura.png": 842,
  "assets/sprites/novice/female-tien_tu-hac_y/bag.png": 2468,
  "assets/sprites/novice/female-tien_tu-hac_y/body.png": 9617,
  "assets/sprites/novice/female-tien_tu-hac_y/character.png": 21176,
  "assets/sprites/novice/female-tien_tu-hac_y/eyes.png": 1593,
  "assets/sprites/novice/female-tien_tu-hac_y/hair_back.png": 5578,
  "assets/sprites/novice/female-tien_tu-hac_y/hair_front.png": 5114,
  "assets/sprites/novice/female-tien_tu-hac_y/hat.png": 842,
  "assets/sprites/novice/female-tien_tu-hac_y/outfit.png": 6727,
  "assets/sprites/novice/female-tien_tu-hac_y/outfit_under.png": 7185,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-0.png": 842,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-1.png": 848,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-2.png": 842,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-3.png": 852,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-4.png": 848,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-5.png": 830,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-6.png": 842,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-7.png": 829,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-0.png": 737,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-1.png": 771,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-2.png": 737,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-3.png": 707,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-4.png": 761,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-5.png": 796,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-6.png": 737,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-7.png": 725,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-0.png": 734,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-1.png": 761,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-2.png": 734,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-3.png": 700,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-4.png": 759,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-5.png": 793,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-6.png": 734,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-7.png": 722,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-0.png": 664,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-1.png": 684,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-2.png": 664,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-3.png": 704,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-4.png": 656,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-5.png": 646,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-6.png": 664,
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-7.png": 648,
  "assets/sprites/novice/female-tien_tu-hac_y/shoes.png": 1690,
  "assets/sprites/novice/female-tien_tu-hac_y/sleeves_front.png": 6256,
  "assets/sprites/novice/female-tien_tu-lam_y/accessory.png": 842,
  "assets/sprites/novice/female-tien_tu-lam_y/arms_front.png": 4594,
  "assets/sprites/novice/female-tien_tu-lam_y/aura.png": 842,
  "assets/sprites/novice/female-tien_tu-lam_y/bag.png": 2468,
  "assets/sprites/novice/female-tien_tu-lam_y/body.png": 9617,
  "assets/sprites/novice/female-tien_tu-lam_y/character.png": 21435,
  "assets/sprites/novice/female-tien_tu-lam_y/eyes.png": 1593,
  "assets/sprites/novice/female-tien_tu-lam_y/hair_back.png": 5578,
  "assets/sprites/novice/female-tien_tu-lam_y/hair_front.png": 5114,
  "assets/sprites/novice/female-tien_tu-lam_y/hat.png": 842,
  "assets/sprites/novice/female-tien_tu-lam_y/outfit.png": 7056,
  "assets/sprites/novice/female-tien_tu-lam_y/outfit_under.png": 7288,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-0.png": 849,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-1.png": 853,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-2.png": 849,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-3.png": 856,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-4.png": 851,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-5.png": 818,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-6.png": 849,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-7.png": 836,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-0.png": 731,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-1.png": 780,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-2.png": 731,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-3.png": 720,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-4.png": 757,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-5.png": 796,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-6.png": 731,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-7.png": 717,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-0.png": 731,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-1.png": 766,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-2.png": 731,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-3.png": 708,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-4.png": 756,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-5.png": 792,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-6.png": 731,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-7.png": 716,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-0.png": 678,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-1.png": 685,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-2.png": 678,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-3.png": 705,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-4.png": 663,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-5.png": 656,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-6.png": 678,
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-7.png": 654,
  "assets/sprites/novice/female-tien_tu-lam_y/shoes.png": 1690,
  "assets/sprites/novice/female-tien_tu-lam_y/sleeves_front.png": 6599,
  "assets/sprites/novice/male-dao_dong-bach_y/accessory.png": 842,
  "assets/sprites/novice/male-dao_dong-bach_y/arms_front.png": 4594,
  "assets/sprites/novice/male-dao_dong-bach_y/aura.png": 842,
  "assets/sprites/novice/male-dao_dong-bach_y/bag.png": 2468,
  "assets/sprites/novice/male-dao_dong-bach_y/body.png": 8930,
  "assets/sprites/novice/male-dao_dong-bach_y/character.png": 20761,
  "assets/sprites/novice/male-dao_dong-bach_y/eyes.png": 1593,
  "assets/sprites/novice/male-dao_dong-bach_y/hair_back.png": 842,
  "assets/sprites/novice/male-dao_dong-bach_y/hair_front.png": 3440,
  "assets/sprites/novice/male-dao_dong-bach_y/hat.png": 842,
  "assets/sprites/novice/male-dao_dong-bach_y/outfit.png": 7057,
  "assets/sprites/novice/male-dao_dong-bach_y/outfit_under.png": 7287,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-0.png": 845,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-1.png": 846,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-2.png": 845,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-3.png": 849,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-4.png": 851,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-5.png": 807,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-6.png": 845,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-7.png": 832,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-0.png": 694,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-1.png": 739,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-2.png": 694,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-3.png": 677,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-4.png": 716,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-5.png": 751,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-6.png": 694,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-7.png": 682,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-0.png": 687,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-1.png": 724,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-2.png": 687,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-3.png": 651,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-4.png": 712,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-5.png": 750,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-6.png": 687,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-7.png": 666,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-0.png": 652,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-1.png": 658,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-2.png": 652,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-3.png": 660,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-4.png": 646,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-5.png": 629,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-6.png": 652,
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-7.png": 638,
  "assets/sprites/novice/male-dao_dong-bach_y/shoes.png": 1690,
  "assets/sprites/novice/male-dao_dong-bach_y/sleeves_front.png": 6598,
  "assets/sprites/novice/male-dao_dong-hac_y/accessory.png": 842,
  "assets/sprites/novice/male-dao_dong-hac_y/arms_front.png": 4594,
  "assets/sprites/novice/male-dao_dong-hac_y/aura.png": 842,
  "assets/sprites/novice/male-dao_dong-hac_y/bag.png": 2468,
  "assets/sprites/novice/male-dao_dong-hac_y/body.png": 8930,
  "assets/sprites/novice/male-dao_dong-hac_y/character.png": 20506,
  "assets/sprites/novice/male-dao_dong-hac_y/eyes.png": 1593,
  "assets/sprites/novice/male-dao_dong-hac_y/hair_back.png": 842,
  "assets/sprites/novice/male-dao_dong-hac_y/hair_front.png": 3440,
  "assets/sprites/novice/male-dao_dong-hac_y/hat.png": 842,
  "assets/sprites/novice/male-dao_dong-hac_y/outfit.png": 6727,
  "assets/sprites/novice/male-dao_dong-hac_y/outfit_under.png": 7185,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-0.png": 837,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-1.png": 841,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-2.png": 837,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-3.png": 843,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-4.png": 848,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-5.png": 819,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-6.png": 837,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-7.png": 824,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-0.png": 700,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-1.png": 733,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-2.png": 700,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-3.png": 657,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-4.png": 718,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-5.png": 750,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-6.png": 700,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-7.png": 687,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-0.png": 685,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-1.png": 720,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-2.png": 685,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-3.png": 640,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-4.png": 713,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-5.png": 749,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-6.png": 685,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-7.png": 664,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-0.png": 647,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-1.png": 654,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-2.png": 647,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-3.png": 663,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-4.png": 643,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-5.png": 627,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-6.png": 647,
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-7.png": 635,
  "assets/sprites/novice/male-dao_dong-hac_y/shoes.png": 1690,
  "assets/sprites/novice/male-dao_dong-hac_y/sleeves_front.png": 6256,
  "assets/sprites/novice/male-dao_dong-lam_y/accessory.png": 842,
  "assets/sprites/novice/male-dao_dong-lam_y/arms_front.png": 4594,
  "assets/sprites/novice/male-dao_dong-lam_y/aura.png": 842,
  "assets/sprites/novice/male-dao_dong-lam_y/bag.png": 2468,
  "assets/sprites/novice/male-dao_dong-lam_y/body.png": 8930,
  "assets/sprites/novice/male-dao_dong-lam_y/character.png": 20750,
  "assets/sprites/novice/male-dao_dong-lam_y/eyes.png": 1593,
  "assets/sprites/novice/male-dao_dong-lam_y/hair_back.png": 842,
  "assets/sprites/novice/male-dao_dong-lam_y/hair_front.png": 3440,
  "assets/sprites/novice/male-dao_dong-lam_y/hat.png": 842,
  "assets/sprites/novice/male-dao_dong-lam_y/outfit.png": 7056,
  "assets/sprites/novice/male-dao_dong-lam_y/outfit_under.png": 7288,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-0.png": 845,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-1.png": 844,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-2.png": 845,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-3.png": 848,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-4.png": 851,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-5.png": 807,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-6.png": 845,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-7.png": 830,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-0.png": 693,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-1.png": 737,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-2.png": 693,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-3.png": 675,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-4.png": 715,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-5.png": 751,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-6.png": 693,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-7.png": 680,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-0.png": 691,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-1.png": 723,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-2.png": 691,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-3.png": 651,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-4.png": 712,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-5.png": 751,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-6.png": 691,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-7.png": 675,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-0.png": 655,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-1.png": 658,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-2.png": 655,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-3.png": 672,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-4.png": 648,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-5.png": 630,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-6.png": 655,
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-7.png": 638,
  "assets/sprites/novice/male-dao_dong-lam_y/shoes.png": 1690,
  "assets/sprites/novice/male-dao_dong-lam_y/sleeves_front.png": 6599,
  "assets/sprites/novice/male-dao_ke-bach_y/accessory.png": 842,
  "assets/sprites/novice/male-dao_ke-bach_y/arms_front.png": 4594,
  "assets/sprites/novice/male-dao_ke-bach_y/aura.png": 842,
  "assets/sprites/novice/male-dao_ke-bach_y/bag.png": 2468,
  "assets/sprites/novice/male-dao_ke-bach_y/body.png": 8930,
  "assets/sprites/novice/male-dao_ke-bach_y/character.png": 21157,
  "assets/sprites/novice/male-dao_ke-bach_y/eyes.png": 1593,
  "assets/sprites/novice/male-dao_ke-bach_y/hair_back.png": 842,
  "assets/sprites/novice/male-dao_ke-bach_y/hair_front.png": 3927,
  "assets/sprites/novice/male-dao_ke-bach_y/hat.png": 842,
  "assets/sprites/novice/male-dao_ke-bach_y/outfit.png": 7057,
  "assets/sprites/novice/male-dao_ke-bach_y/outfit_under.png": 7287,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-0.png": 864,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-1.png": 867,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-2.png": 864,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-3.png": 870,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-4.png": 870,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-5.png": 830,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-6.png": 864,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-7.png": 850,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-0.png": 713,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-1.png": 761,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-2.png": 713,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-3.png": 699,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-4.png": 734,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-5.png": 774,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-6.png": 713,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-7.png": 702,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-0.png": 703,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-1.png": 744,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-2.png": 703,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-3.png": 682,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-4.png": 729,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-5.png": 771,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-6.png": 703,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-7.png": 692,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-0.png": 668,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-1.png": 684,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-2.png": 668,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-3.png": 688,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-4.png": 661,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-5.png": 647,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-6.png": 668,
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-7.png": 655,
  "assets/sprites/novice/male-dao_ke-bach_y/shoes.png": 1690,
  "assets/sprites/novice/male-dao_ke-bach_y/sleeves_front.png": 6598,
  "assets/sprites/novice/male-dao_ke-hac_y/accessory.png": 842,
  "assets/sprites/novice/male-dao_ke-hac_y/arms_front.png": 4594,
  "assets/sprites/novice/male-dao_ke-hac_y/aura.png": 842,
  "assets/sprites/novice/male-dao_ke-hac_y/bag.png": 2468,
  "assets/sprites/novice/male-dao_ke-hac_y/body.png": 8930,
  "assets/sprites/novice/male-dao_ke-hac_y/character.png": 20907,
  "assets/sprites/novice/male-dao_ke-hac_y/eyes.png": 1593,
  "assets/sprites/novice/male-dao_ke-hac_y/hair_back.png": 842,
  "assets/sprites/novice/male-dao_ke-hac_y/hair_front.png": 3927,
  "assets/sprites/novice/male-dao_ke-hac_y/hat.png": 842,
  "assets/sprites/novice/male-dao_ke-hac_y/outfit.png": 6727,
  "assets/sprites/novice/male-dao_ke-hac_y/outfit_under.png": 7185,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-0.png": 857,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-1.png": 862,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-2.png": 857,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-3.png": 864,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-4.png": 868,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-5.png": 842,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-6.png": 857,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-7.png": 845,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-0.png": 720,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-1.png": 755,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-2.png": 720,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-3.png": 681,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-4.png": 737,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-5.png": 771,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-6.png": 720,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-7.png": 709,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-0.png": 702,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-1.png": 739,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-2.png": 702,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-3.png": 658,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-4.png": 729,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-5.png": 770,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-6.png": 702,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-7.png": 690,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-0.png": 672,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-1.png": 678,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-2.png": 672,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-3.png": 681,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-4.png": 658,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-5.png": 643,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-6.png": 672,
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-7.png": 651,
  "assets/sprites/novice/male-dao_ke-hac_y/shoes.png": 1690,
  "assets/sprites/novice/male-dao_ke-hac_y/sleeves_front.png": 6256,
  "assets/sprites/novice/male-dao_ke-lam_y/accessory.png": 842,
  "assets/sprites/novice/male-dao_ke-lam_y/arms_front.png": 4594,
  "assets/sprites/novice/male-dao_ke-lam_y/aura.png": 842,
  "assets/sprites/novice/male-dao_ke-lam_y/bag.png": 2468,
  "assets/sprites/novice/male-dao_ke-lam_y/body.png": 8930,
  "assets/sprites/novice/male-dao_ke-lam_y/character.png": 21147,
  "assets/sprites/novice/male-dao_ke-lam_y/eyes.png": 1593,
  "assets/sprites/novice/male-dao_ke-lam_y/hair_back.png": 842,
  "assets/sprites/novice/male-dao_ke-lam_y/hair_front.png": 3927,
  "assets/sprites/novice/male-dao_ke-lam_y/hat.png": 842,
  "assets/sprites/novice/male-dao_ke-lam_y/outfit.png": 7056,
  "assets/sprites/novice/male-dao_ke-lam_y/outfit_under.png": 7288,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-0.png": 863,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-1.png": 866,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-2.png": 863,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-3.png": 870,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-4.png": 870,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-5.png": 830,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-6.png": 863,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-7.png": 850,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-0.png": 713,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-1.png": 760,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-2.png": 713,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-3.png": 697,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-4.png": 735,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-5.png": 773,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-6.png": 713,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-7.png": 700,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-0.png": 705,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-1.png": 744,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-2.png": 705,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-3.png": 685,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-4.png": 730,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-5.png": 773,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-6.png": 705,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-7.png": 695,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-0.png": 669,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-1.png": 685,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-2.png": 669,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-3.png": 689,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-4.png": 663,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-5.png": 648,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-6.png": 669,
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-7.png": 656,
  "assets/sprites/novice/male-dao_ke-lam_y/shoes.png": 1690,
  "assets/sprites/novice/male-dao_ke-lam_y/sleeves_front.png": 6599,
  "assets/sprites/novice/male-ma_vi-bach_y/accessory.png": 842,
  "assets/sprites/novice/male-ma_vi-bach_y/arms_front.png": 4594,
  "assets/sprites/novice/male-ma_vi-bach_y/aura.png": 842,
  "assets/sprites/novice/male-ma_vi-bach_y/bag.png": 2468,
  "assets/sprites/novice/male-ma_vi-bach_y/body.png": 8930,
  "assets/sprites/novice/male-ma_vi-bach_y/character.png": 21166,
  "assets/sprites/novice/male-ma_vi-bach_y/eyes.png": 1593,
  "assets/sprites/novice/male-ma_vi-bach_y/hair_back.png": 3809,
  "assets/sprites/novice/male-ma_vi-bach_y/hair_front.png": 3975,
  "assets/sprites/novice/male-ma_vi-bach_y/hat.png": 842,
  "assets/sprites/novice/male-ma_vi-bach_y/outfit.png": 7057,
  "assets/sprites/novice/male-ma_vi-bach_y/outfit_under.png": 7287,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-0.png": 873,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-1.png": 871,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-2.png": 873,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-3.png": 872,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-4.png": 874,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-5.png": 835,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-6.png": 873,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-7.png": 860,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-0.png": 740,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-1.png": 776,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-2.png": 740,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-3.png": 734,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-4.png": 761,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-5.png": 794,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-6.png": 740,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-7.png": 727,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-0.png": 731,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-1.png": 769,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-2.png": 731,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-3.png": 717,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-4.png": 753,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-5.png": 799,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-6.png": 731,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-7.png": 718,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-0.png": 684,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-1.png": 692,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-2.png": 684,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-3.png": 695,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-4.png": 661,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-5.png": 659,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-6.png": 684,
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-7.png": 659,
  "assets/sprites/novice/male-ma_vi-bach_y/shoes.png": 1690,
  "assets/sprites/novice/male-ma_vi-bach_y/sleeves_front.png": 6598,
  "assets/sprites/novice/male-ma_vi-hac_y/accessory.png": 842,
  "assets/sprites/novice/male-ma_vi-hac_y/arms_front.png": 4594,
  "assets/sprites/novice/male-ma_vi-hac_y/aura.png": 842,
  "assets/sprites/novice/male-ma_vi-hac_y/bag.png": 2468,
  "assets/sprites/novice/male-ma_vi-hac_y/body.png": 8930,
  "assets/sprites/novice/male-ma_vi-hac_y/character.png": 20890,
  "assets/sprites/novice/male-ma_vi-hac_y/eyes.png": 1593,
  "assets/sprites/novice/male-ma_vi-hac_y/hair_back.png": 3809,
  "assets/sprites/novice/male-ma_vi-hac_y/hair_front.png": 3975,
  "assets/sprites/novice/male-ma_vi-hac_y/hat.png": 842,
  "assets/sprites/novice/male-ma_vi-hac_y/outfit.png": 6727,
  "assets/sprites/novice/male-ma_vi-hac_y/outfit_under.png": 7185,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-0.png": 864,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-1.png": 866,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-2.png": 864,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-3.png": 867,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-4.png": 871,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-5.png": 846,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-6.png": 864,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-7.png": 852,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-0.png": 746,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-1.png": 770,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-2.png": 746,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-3.png": 718,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-4.png": 763,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-5.png": 789,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-6.png": 746,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-7.png": 732,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-0.png": 732,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-1.png": 766,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-2.png": 732,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-3.png": 705,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-4.png": 752,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-5.png": 796,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-6.png": 732,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-7.png": 718,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-0.png": 678,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-1.png": 675,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-2.png": 678,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-3.png": 699,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-4.png": 654,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-5.png": 652,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-6.png": 678,
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-7.png": 658,
  "assets/sprites/novice/male-ma_vi-hac_y/shoes.png": 1690,
  "assets/sprites/novice/male-ma_vi-hac_y/sleeves_front.png": 6256,
  "assets/sprites/novice/male-ma_vi-lam_y/accessory.png": 842,
  "assets/sprites/novice/male-ma_vi-lam_y/arms_front.png": 4594,
  "assets/sprites/novice/male-ma_vi-lam_y/aura.png": 842,
  "assets/sprites/novice/male-ma_vi-lam_y/bag.png": 2468,
  "assets/sprites/novice/male-ma_vi-lam_y/body.png": 8930,
  "assets/sprites/novice/male-ma_vi-lam_y/character.png": 21153,
  "assets/sprites/novice/male-ma_vi-lam_y/eyes.png": 1593,
  "assets/sprites/novice/male-ma_vi-lam_y/hair_back.png": 3809,
  "assets/sprites/novice/male-ma_vi-lam_y/hair_front.png": 3975,
  "assets/sprites/novice/male-ma_vi-lam_y/hat.png": 842,
  "assets/sprites/novice/male-ma_vi-lam_y/outfit.png": 7056,
  "assets/sprites/novice/male-ma_vi-lam_y/outfit_under.png": 7288,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-0.png": 872,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-1.png": 871,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-2.png": 872,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-3.png": 871,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-4.png": 873,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-5.png": 833,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-6.png": 872,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-7.png": 858,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-0.png": 740,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-1.png": 774,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-2.png": 740,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-3.png": 731,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-4.png": 761,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-5.png": 793,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-6.png": 740,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-7.png": 725,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-0.png": 731,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-1.png": 769,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-2.png": 731,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-3.png": 718,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-4.png": 753,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-5.png": 800,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-6.png": 731,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-7.png": 717,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-0.png": 686,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-1.png": 691,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-2.png": 686,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-3.png": 693,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-4.png": 663,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-5.png": 661,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-6.png": 686,
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-7.png": 661,
  "assets/sprites/novice/male-ma_vi-lam_y/shoes.png": 1690,
  "assets/sprites/novice/male-ma_vi-lam_y/sleeves_front.png": 6599,
  "assets/sprites/novice/motions.png": 89588,
  "assets/sprites/novice/shoes-cloth.png": 1686,
  "assets/sprites/novice/shoes-ink.png": 1690,
  "assets/sprites/npc/banh_tien_sinh_idle.png": 4144,
  "assets/sprites/npc/cai_nguc_idle.png": 4411,
  "assets/sprites/npc/chap_phap_su_idle.png": 3896,
  "assets/sprites/npc/chap_su_dai_hoi_idle.png": 4797,
  "assets/sprites/npc/dai_phu_idle.png": 4838,
  "assets/sprites/npc/dau_gia_cac_idle.png": 19098,
  "assets/sprites/npc/hong_ty_idle.png": 4371,
  "assets/sprites/npc/huan_su_huynh_idle.png": 3955,
  "assets/sprites/npc/nu_tu_mieu_hoang_east.gif": 56419,
  "assets/sprites/npc/nu_tu_mieu_hoang_east_idle.png": 4290,
  "assets/sprites/npc/nu_tu_mieu_hoang_north.gif": 49013,
  "assets/sprites/npc/nu_tu_mieu_hoang_north_idle.png": 4521,
  "assets/sprites/npc/nu_tu_mieu_hoang_south.gif": 63634,
  "assets/sprites/npc/nu_tu_mieu_hoang_south_idle.png": 5199,
  "assets/sprites/npc/nu_tu_mieu_hoang_west.gif": 56374,
  "assets/sprites/npc/nu_tu_mieu_hoang_west_idle.png": 4278,
  "assets/sprites/npc/su_gia_doc_tu_idle.png": 6340,
  "assets/sprites/npc/su_gia_huyet_tu_idle.png": 6449,
  "assets/sprites/npc/su_gia_kiem_tu_idle.png": 6727,
  "assets/sprites/npc/su_gia_mi_tu_idle.png": 7015,
  "assets/sprites/npc/su_gia_nho_tu_idle.png": 5882,
  "assets/sprites/npc/su_gia_quy_tu_idle.png": 6438,
  "assets/sprites/npc/su_gia_the_tu_idle.png": 5298,
  "assets/sprites/npc/su_gia_thien_tu_idle.png": 5452,
  "assets/sprites/npc/tang_kinh_lao_nhan_idle.png": 4298,
  "assets/sprites/npc/thay_ong_noi_idle.png": 4507,
  "assets/sprites/npc/tho_ren_idle.png": 4840,
  "assets/sprites/npc/thuong_cong_su_idle.png": 5239,
  "assets/sprites/npc/tong_mon_quan_su_idle.png": 4971,
  "assets/sprites/npc/tran_phap_su_idle.png": 4271,
  "assets/sprites/npc/van_bao_phuong_idle.png": 4667,
  "assets/ui/formations/dao-gia.png": 7811,
  "assets/ui/formations/liet-hoa.png": 90123,
  "assets/ui/formations/loan-loi-hoa.png": 88052,
  "assets/ui/formations/ma-dao.png": 2549,
  "assets/ui/formations/tu-linh.png": 98615,
  "assets/ui/formations/tu-tuong.png": 11563,
  "assets/ui/hud-icons/icon-hud-auto.png": 2266,
  "assets/ui/hud-icons/icon-hud-doi.png": 479,
  "assets/ui/hud-icons/icon-hud-event.png": 414,
  "assets/ui/hud-icons/icon-hud-exchange.png": 1902,
  "assets/ui/hud-icons/icon-hud-fly.png": 1974,
  "assets/ui/hud-icons/icon-hud-gear.png": 577,
  "assets/ui/hud-icons/icon-hud-inspect.png": 1931,
  "assets/ui/hud-icons/icon-hud-mail.png": 2139,
  "assets/ui/hud-icons/icon-hud-meditate.png": 1957,
  "assets/ui/hud-icons/icon-hud-phi-hanh.png": 560,
  "assets/ui/hud-icons/icon-hud-sect.png": 459,
  "assets/ui/hud-icons/icon-hud-settings.png": 2208,
  "assets/ui/hud-icons/icon-hud-toa.png": 572,
  "assets/ui/hud-icons/icon-hud-tu-dong.png": 610,
  "assets/ui/hud-pixel/bat-quai-day.png": 406,
  "assets/ui/hud-pixel/bat-quai.png": 297,
  "assets/ui/hud-pixel/bien-ten.png": 186,
  "assets/ui/hud-pixel/cuon-giua.png": 123,
  "assets/ui/hud-pixel/cuon-phai.png": 209,
  "assets/ui/hud-pixel/cuon-trai.png": 214,
  "assets/ui/hud-pixel/giay-muc.png": 1006,
  "assets/ui/hud-pixel/giay.png": 1039,
  "assets/ui/hud-pixel/hat-sua-bat.png": 599,
  "assets/ui/hud-pixel/hat-sua.png": 604,
  "assets/ui/hud-pixel/huy-do.png": 306,
  "assets/ui/hud-pixel/huy-vang.png": 300,
  "assets/ui/hud-pixel/ic-giap.png": 284,
  "assets/ui/hud-pixel/ic-huyet.png": 277,
  "assets/ui/hud-pixel/ic-linh.png": 270,
  "assets/ui/hud-pixel/ic-than.png": 240,
  "assets/ui/hud-pixel/khung.png": 296,
  "assets/ui/hud-pixel/kiem.png": 547,
  "assets/ui/hud-pixel/linh-thach.png": 248,
  "assets/ui/hud-pixel/num-joystick.png": 1033,
  "assets/ui/hud-pixel/nut-banh-rang.png": 568,
  "assets/ui/hud-pixel/nut-co.png": 448,
  "assets/ui/hud-pixel/nut-thap.png": 396,
  "assets/ui/hud-pixel/nut-thu.png": 427,
  "assets/ui/hud-pixel/nut.png": 234,
  "assets/ui/hud-pixel/ruot-giap.png": 186,
  "assets/ui/hud-pixel/ruot-huyet.png": 207,
  "assets/ui/hud-pixel/ruot-linh.png": 167,
  "assets/ui/hud-pixel/ruot-than.png": 186,
  "assets/ui/hud-pixel/ruot-tu-vi.png": 178,
  "assets/ui/hud-pixel/the-bai.png": 301,
  "assets/ui/hud-pixel/truc-dau.png": 308,
  "assets/ui/hud-pixel/truc-duoi.png": 338,
  "assets/ui/hud-pixel/truc-than.png": 145,
  "assets/ui/hud-pixel/vach.png": 81,
  "assets/ui/hud-pixel/vanh-chay.png": 715,
  "assets/ui/hud-pixel/vanh-chieu.png": 876,
  "assets/ui/hud-pixel/vanh-cong.png": 1690,
  "assets/ui/hud-pixel/vong-joystick.png": 2623,
  "assets/ui/item-icons/bach_loi_tien.png": 6934,
  "assets/ui/item-icons/bach_van_phat_tran.png": 17967,
  "assets/ui/item-icons/bang_linh_kiem.png": 4460,
  "assets/ui/item-icons/bich_linh_ho.png": 6449,
  "assets/ui/item-icons/bich_nguc_ta_dao.png": 8902,
  "assets/ui/item-icons/bich_viem_tram_dao.png": 4944,
  "assets/ui/item-icons/cung_linh.png": 3122,
  "assets/ui/item-icons/dong_hoang_chung.png": 7697,
  "assets/ui/item-icons/duoc_y_boi.png": 6303,
  "assets/ui/item-icons/giap_moc_tam.png": 8382,
  "assets/ui/item-icons/giay_huyen_nham.png": 5917,
  "assets/ui/item-icons/giay_lang_phong.png": 8551,
  "assets/ui/item-icons/giay_tat_phong.png": 8731,
  "assets/ui/item-icons/giay_thanh_moc.png": 6028,
  "assets/ui/item-icons/giay_van_bo.png": 8430,
  "assets/ui/item-icons/giay_xich_viem.png": 6826,
  "assets/ui/item-icons/hac_tien.png": 5852,
  "assets/ui/item-icons/hac_vu_ma_phien.png": 5442,
  "assets/ui/item-icons/hao_nhien_truc_gian.png": 17351,
  "assets/ui/item-icons/hoa_kim_thuong.png": 5339,
  "assets/ui/item-icons/hoa_linh_kiem.png": 3666,
  "assets/ui/item-icons/hoang_lan_giap.png": 8157,
  "assets/ui/item-icons/hoang_loi_thuong.png": 4643,
  "assets/ui/item-icons/hong_lang.png": 19409,
  "assets/ui/item-icons/hu_anh_phi_hanh.png": 6749,
  "assets/ui/item-icons/huyen_bang_kinh.png": 5669,
  "assets/ui/item-icons/huyen_thiet_trong_kiem.png": 8716,
  "assets/ui/item-icons/huyet_dao.png": 4273,
  "assets/ui/item-icons/huyet_hon.png": 3807,
  "assets/ui/item-icons/huyet_kich.png": 5456,
  "assets/ui/item-icons/huyet_kiem.png": 3432,
  "assets/ui/item-icons/huyet_ma_liem.png": 4041,
  "assets/ui/item-icons/huyet_ma_phu.png": 4802,
  "assets/ui/item-icons/huyet_nguyet_ung.png": 6531,
  "assets/ui/item-icons/kim_phi_kiem.png": 3844,
  "assets/ui/item-icons/lam_phi_kiem.png": 4529,
  "assets/ui/item-icons/lan_thanh_trum_dau.png": 7244,
  "assets/ui/item-icons/lang_hon_duong_than_boi.png": 8071,
  "assets/ui/item-icons/luc_doc_cham.png": 3899,
  "assets/ui/item-icons/luc_phi_kiem.png": 4088,
  "assets/ui/item-icons/luc_tinh_kiem.png": 4489,
  "assets/ui/item-icons/ma_tri_mac.png": 3201,
  "assets/ui/item-icons/man_tuong_quyen_sao.png": 18152,
  "assets/ui/item-icons/moc_linh_giap.png": 6803,
  "assets/ui/item-icons/mu_bach_van.png": 6089,
  "assets/ui/item-icons/mu_nguyet_bach.png": 7930,
  "assets/ui/item-icons/mu_tieu_dao.png": 5073,
  "assets/ui/item-icons/mu_tieu_dao_linh.png": 5039,
  "assets/ui/item-icons/mu_tu_lien.png": 7323,
  "assets/ui/item-icons/ngua_hac_tho.png": 6682,
  "assets/ui/item-icons/ngung_than_boi.png": 7730,
  "assets/ui/item-icons/nhan_huyen_nham.png": 6857,
  "assets/ui/item-icons/nhan_lang_tam.png": 8421,
  "assets/ui/item-icons/nhan_thanh_moc.png": 7499,
  "assets/ui/item-icons/nhan_tu_than.png": 7901,
  "assets/ui/item-icons/nhan_xich_viem.png": 6431,
  "assets/ui/item-icons/nhuyen_tien.png": 6848,
  "assets/ui/item-icons/non_la.png": 5334,
  "assets/ui/item-icons/pha_son_chuy.png": 10582,
  "assets/ui/item-icons/phi_dao.png": 6591,
  "assets/ui/item-icons/phi_diep.png": 6172,
  "assets/ui/item-icons/phi_hanh_ho_lo.png": 6761,
  "assets/ui/item-icons/phong_loi_si.png": 6242,
  "assets/ui/item-icons/phong_song_si.png": 7281,
  "assets/ui/item-icons/quat_phong.png": 6912,
  "assets/ui/item-icons/sao_ngoc_luu.png": 4069,
  "assets/ui/item-icons/tham_than.png": 5263,
  "assets/ui/item-icons/thanh_huyen_kiem.png": 3876,
  "assets/ui/item-icons/thanh_minh_kiem.png": 4011,
  "assets/ui/item-icons/thanh_tieu_ngoc_cam.png": 9819,
  "assets/ui/item-icons/thiet_cot_nha_no.png": 5712,
  "assets/ui/item-icons/thiet_dao.png": 4158,
  "assets/ui/item-icons/thiet_kiem.png": 3918,
  "assets/ui/item-icons/thiet_thuong.png": 3266,
  "assets/ui/item-icons/thu_tuong_giap.png": 8635,
  "assets/ui/item-icons/truc_con.png": 3998,
  "assets/ui/item-icons/truc_diep_boi.png": 5563,
  "assets/ui/item-icons/truc_kiem.png": 4433,
  "assets/ui/item-icons/truc_tieu.png": 3812,
  "assets/ui/item-icons/tu_kim_bat.png": 3926,
  "assets/ui/item-icons/tu_linh_ngoc_boi.png": 5009,
  "assets/ui/item-icons/tu_tinh_duong_than_boi.png": 7417,
  "assets/ui/item-icons/tu_van_phien.png": 9024,
  "assets/ui/item-icons/van_xich_nhat_tuyen.png": 4385,
  "assets/ui/item-icons/xa_nha_phi_dao.png": 10156,
  "assets/ui/item-icons/xich_phi_kiem.png": 4075,
  "assets/ui/item-icons/xich_viem_song_kich.png": 6881,
  "assets/ui/item-icons/xuyen_son_thiet_giap.png": 7535,
  "assets/ui/skill-icons/co-ban/cong_thuong.png": 1275,
  "assets/ui/skill-icons/co-ban/dan_linh.png": 1358,
  "assets/ui/skill-icons/co-ban/ngu_kiem.png": 801,
  "assets/ui/skill-icons/co-ban/toa_thien.png": 1594,
  "assets/ui/skill-icons/huyet-tu/am_huyet_ma_chuong.png": 918,
  "assets/ui/skill-icons/huyet-tu/huyet_hon.png": 618,
  "assets/ui/skill-icons/huyet-tu/huyet_nguyet_am_thuc.png": 533,
  "assets/ui/skill-icons/huyet-tu/huyet_nguyet_luan_liem.png": 858,
  "assets/ui/skill-icons/huyet-tu/xich_ma_hoa_than.png": 664,
  "assets/ui/skill-icons/nho-tu/cuu_thien_lien_am.png": 902,
  "assets/ui/skill-icons/nho-tu/hoanh_tao_mac_ngan.png": 610,
  "assets/ui/skill-icons/nho-tu/ngu_sac_than_chuong.png": 1063,
  "assets/ui/skill-icons/nho-tu/nguyet_quang.png": 540,
  "assets/ui/skill-icons/nho-tu/phi_long_tai_thien.png": 839,
  "assets/ui/skill-icons/nho-tu/son_ha_nhap_hoa.png": 591,
  "assets/ui/skill-icons/nho-tu/thanh_long_ngam.png": 921,
  "assets/ui/skill-icons/so-cap/bang_thau.png": 495,
  "assets/ui/skill-icons/so-cap/dia_thich.png": 890,
  "assets/ui/skill-icons/so-cap/dinh_than.png": 759,
  "assets/ui/skill-icons/so-cap/hoa_cau.png": 583,
  "assets/ui/skill-icons/so-cap/kim_chung_trao.png": 714,
  "assets/ui/skill-icons/so-cap/kim_mang.png": 587,
  "assets/ui/skill-icons/so-cap/loi_xa.png": 736,
  "assets/ui/skill-icons/so-cap/ngu_kiem_thuat.png": 690,
  "assets/ui/skill-icons/so-cap/phong_nhan.png": 643,
  "assets/ui/skill-icons/so-cap/su_tu_hong.png": 734,
  "assets/ui/skill-icons/so-cap/thanh_dang.png": 1109,
  "assets/ui/skill-icons/so-cap/thuy_tien.png": 891,
  "assets/ui/skill-icons/so-cap/xich_chan.png": 1154,
  "assets/ui/skill-icons/thuong-pham/am_huyet_ma_chuong.png": 864,
  "assets/ui/skill-icons/thuong-pham/am_huyet_ma_chuong_huyet.png": 820,
  "assets/ui/skill-icons/thuong-pham/anh_dao_phong_tran.png": 1244,
  "assets/ui/skill-icons/thuong-pham/bach_bat_niem_chau.png": 1048,
  "assets/ui/skill-icons/thuong-pham/bang_son_quyen.png": 1183,
  "assets/ui/skill-icons/thuong-pham/bich_nguc_giang_dao.png": 839,
  "assets/ui/skill-icons/thuong-pham/bich_viem_doan_son.png": 941,
  "assets/ui/skill-icons/thuong-pham/chu_phe_dinh_toi.png": 792,
  "assets/ui/skill-icons/thuong-pham/cu_thach_thien_giang.png": 1439,
  "assets/ui/skill-icons/thuong-pham/cuu_doc_on_dich.png": 706,
  "assets/ui/skill-icons/thuong-pham/cuu_u_ma_trao.png": 1161,
  "assets/ui/skill-icons/thuong-pham/dai_nhat_kim_cuong.png": 1101,
  "assets/ui/skill-icons/thuong-pham/diep_anh_bo.png": 910,
  "assets/ui/skill-icons/thuong-pham/doan_truong_doc_trach.png": 1164,
  "assets/ui/skill-icons/thuong-pham/giang_son_nhu_hoa.png": 680,
  "assets/ui/skill-icons/thuong-pham/ham_thien_thu.png": 1139,
  "assets/ui/skill-icons/thuong-pham/hang_ma_tich_truong.png": 1143,
  "assets/ui/skill-icons/thuong-pham/hao_nhien_thuan.png": 606,
  "assets/ui/skill-icons/thuong-pham/ho_diep_phe_tam.png": 1231,
  "assets/ui/skill-icons/thuong-pham/hong_tu_doat_menh.png": 1094,
  "assets/ui/skill-icons/thuong-pham/huyen_anh_ma_tram.png": 841,
  "assets/ui/skill-icons/thuong-pham/huyet_chu_phe_mach.png": 765,
  "assets/ui/skill-icons/thuong-pham/huyet_hai_phien_thien.png": 847,
  "assets/ui/skill-icons/thuong-pham/huyet_nguyet_am_thuc.png": 1146,
  "assets/ui/skill-icons/thuong-pham/huyet_nguyet_am_thuc_huyet.png": 832,
  "assets/ui/skill-icons/thuong-pham/huyet_nguyet_luan_liem.png": 803,
  "assets/ui/skill-icons/thuong-pham/huyet_nguyet_luan_liem_huyet.png": 1029,
  "assets/ui/skill-icons/thuong-pham/huyet_te_ma_dong.png": 650,
  "assets/ui/skill-icons/thuong-pham/khai_bi_chuong.png": 1115,
  "assets/ui/skill-icons/thuong-pham/kim_long_phap_tuong.png": 1581,
  "assets/ui/skill-icons/thuong-pham/kim_quang_cu_kiem.png": 1227,
  "assets/ui/skill-icons/thuong-pham/loan_kinh_co.png": 782,
  "assets/ui/skill-icons/thuong-pham/loi_thuong_quan_dia.png": 999,
  "assets/ui/skill-icons/thuong-pham/luc_tinh_truc_kiem.png": 930,
  "assets/ui/skill-icons/thuong-pham/ma_bao_an.png": 1206,
  "assets/ui/skill-icons/thuong-pham/ma_hon_phe.png": 992,
  "assets/ui/skill-icons/thuong-pham/mong_diep_me_tran.png": 1359,
  "assets/ui/skill-icons/thuong-pham/ngu_doc_trieu_tong.png": 1004,
  "assets/ui/skill-icons/thuong-pham/ngu_hoa_thuong_vu.png": 1237,
  "assets/ui/skill-icons/thuong-pham/ngu_loi_thuong_vu.png": 1076,
  "assets/ui/skill-icons/thuong-pham/ngu_sac_than_chuong.png": 1305,
  "assets/ui/skill-icons/thuong-pham/nguyet_quang.png": 903,
  "assets/ui/skill-icons/thuong-pham/phap_luan_toan_chuong.png": 1287,
  "assets/ui/skill-icons/thuong-pham/phi_long_tai_thien.png": 633,
  "assets/ui/skill-icons/thuong-pham/thanh_an_ho_the.png": 684,
  "assets/ui/skill-icons/thuong-pham/thanh_xa_tho_tin.png": 953,
  "assets/ui/skill-icons/thuong-pham/thien_dia_vi_ky.png": 712,
  "assets/ui/skill-icons/thuong-pham/thien_ma_lien_vu.png": 1642,
  "assets/ui/skill-icons/thuong-pham/thien_thu_giang_the.png": 636,
  "assets/ui/skill-icons/thuong-pham/tieu_canh_kiem_tran.png": 1230,
  "assets/ui/skill-icons/thuong-pham/tran_ma_phan_chung.png": 920,
  "assets/ui/skill-icons/thuong-pham/truc_gian_tam_tinh.png": 399,
  "assets/ui/skill-icons/thuong-pham/van_kiem_quy_tong.png": 1451,
  "assets/ui/skill-icons/thuong-pham/van_phat_trieu_tong.png": 994,
  "assets/ui/skill-icons/thuong-pham/van_xa_quat_dia.png": 959,
  "assets/ui/skill-icons/thuong-pham/xich_nhat_quyen_an.png": 1344,
  "assets/ui/skill-icons/trung-cap/anh_ky_phu.png": 861,
  "assets/ui/skill-icons/trung-cap/bang_kiem_luan.png": 1095,
  "assets/ui/skill-icons/trung-cap/bang_kiem_tran.png": 1074,
  "assets/ui/skill-icons/trung-cap/bich_lan_phi_cham.png": 1211,
  "assets/ui/skill-icons/trung-cap/cuu_huyet_kiem_tran.png": 1321,
  "assets/ui/skill-icons/trung-cap/cuu_thien_lien_am.png": 1039,
  "assets/ui/skill-icons/trung-cap/cuu_u_hac_trao.png": 872,
  "assets/ui/skill-icons/trung-cap/hac_vu_xuyen_tam.png": 698,
  "assets/ui/skill-icons/trung-cap/hoa_dia_vi_lao.png": 834,
  "assets/ui/skill-icons/trung-cap/hoanh_tao_mac_ngan.png": 1256,
  "assets/ui/skill-icons/trung-cap/hu_kim_chuong.png": 917,
  "assets/ui/skill-icons/trung-cap/huyet_anh_tam_cham.png": 553,
  "assets/ui/skill-icons/trung-cap/huyet_buc_chuong.png": 612,
  "assets/ui/skill-icons/trung-cap/huyet_co_phe_tam.png": 424,
  "assets/ui/skill-icons/trung-cap/huyet_kiem_tran.png": 1163,
  "assets/ui/skill-icons/trung-cap/huyet_liem_tram.png": 1021,
  "assets/ui/skill-icons/trung-cap/huyet_lien_ky.png": 1436,
  "assets/ui/skill-icons/trung-cap/huyet_mau_xuyen_tam.png": 565,
  "assets/ui/skill-icons/trung-cap/huyet_ti_trien_than.png": 776,
  "assets/ui/skill-icons/trung-cap/kim_cuong_hoa_than.png": 1428,
  "assets/ui/skill-icons/trung-cap/kim_thien_doc_than.png": 722,
  "assets/ui/skill-icons/trung-cap/kim_thuong_giang_the.png": 1014,
  "assets/ui/skill-icons/trung-cap/kinh_hoa_thuy_nguyet.png": 1307,
  "assets/ui/skill-icons/trung-cap/lien_hoan_bach_quyen.png": 1132,
  "assets/ui/skill-icons/trung-cap/loi_chuong.png": 926,
  "assets/ui/skill-icons/trung-cap/mac_truc_binh_phong.png": 679,
  "assets/ui/skill-icons/trung-cap/man_tuong_phap_than.png": 1609,
  "assets/ui/skill-icons/trung-cap/mi_huong_dan.png": 925,
  "assets/ui/skill-icons/trung-cap/ngoc_luu_chan_am.png": 965,
  "assets/ui/skill-icons/trung-cap/ngu_kiem_sat.png": 1329,
  "assets/ui/skill-icons/trung-cap/nhat_chi_thien.png": 1193,
  "assets/ui/skill-icons/trung-cap/nhiep_hon_linh.png": 1183,
  "assets/ui/skill-icons/trung-cap/pham_am_su_hong.png": 961,
  "assets/ui/skill-icons/trung-cap/phan_am_tran.png": 1158,
  "assets/ui/skill-icons/trung-cap/son_ha_nhap_hoa.png": 1051,
  "assets/ui/skill-icons/trung-cap/son_ha_nhap_hoa_nho.png": 889,
  "assets/ui/skill-icons/trung-cap/thanh_lam_kiem_tru.png": 983,
  "assets/ui/skill-icons/trung-cap/thanh_long_ngam.png": 1020,
  "assets/ui/skill-icons/trung-cap/thanh_long_ngam_nho.png": 1065,
  "assets/ui/skill-icons/trung-cap/thanh_tam_chu.png": 901,
  "assets/ui/skill-icons/trung-cap/thien_hoa_loan_truy.png": 949,
  "assets/ui/skill-icons/trung-cap/thien_quan_truy.png": 1182,
  "assets/ui/skill-icons/trung-cap/thuc_kim_trung_trieu.png": 962,
  "assets/ui/skill-icons/trung-cap/tien_vu.png": 877,
  "assets/ui/skill-icons/trung-cap/to_hong_phuoc.png": 912,
  "assets/ui/skill-icons/trung-cap/toai_nhac_chuy.png": 907,
  "assets/ui/skill-icons/trung-cap/toan_phong_thoi.png": 1153,
  "assets/ui/skill-icons/trung-cap/tram_ma.png": 870,
  "assets/ui/skill-icons/trung-cap/tu_anh_phuoc_tien.png": 1128,
  "assets/ui/skill-icons/trung-cap/tu_van_cuong_phong.png": 827,
  "assets/ui/skill-icons/trung-cap/tu_van_ma_vuc.png": 809,
  "assets/ui/skill-icons/trung-cap/van_doc_chuong_vu.png": 728,
  "assets/ui/skill-icons/trung-cap/xich_ma_hoa_than.png": 816,
  "assets/ui/skill-icons/trung-cap/xich_ma_hoa_than_huyet.png": 878,
  "assets/ui/talisman-icons/han_bang.png": 45048,
  "assets/ui/talisman-icons/hoa_phu.png": 44458,
  "assets/ui/talisman-icons/kim_giap.png": 46633,
  "assets/ui/talisman-icons/kim_long.png": 49594,
  "assets/ui/talisman-icons/kim_o.png": 46911,
  "assets/ui/talisman-icons/loi_dong.png": 44797,
  "assets/ui/talisman-icons/thanh_tam.png": 44529,
  "assets/ui/talisman-icons/tho_don.png": 48912,
  "assets/ui/talisman-icons/toc_hanh.png": 46689,
  "assets/weapons/artifact-5050-pixel.png": 1071,
  "assets/weapons/bang-linh-kiem-pixel.png": 4230,
  "assets/weapons/bang-linh-kiem.png": 3943,
  "assets/weapons/bich-nguc-linh-khi.png": 45607,
  "assets/weapons/bich-nguc-ta-dao.png": 2118,
  "assets/weapons/bich-viem-tram-dao-bay.png": 3454,
  "assets/weapons/cung-linh-pixel.png": 6410,
  "assets/weapons/danhthuongga.png": 85955,
  "assets/weapons/hac-vu-ma-phien.png": 15382,
  "assets/weapons/hoa-kim-thuong-lon.png": 21246,
  "assets/weapons/hoa-kim-thuong.png": 7245,
  "assets/weapons/hoa-linh-kiem.png": 3932,
  "assets/weapons/hoa-long-tuoc-hoan-pixel.png": 19409,
  "assets/weapons/hoang-loi-thuong-lon.png": 21796,
  "assets/weapons/hoang-loi-thuong.png": 7901,
  "assets/weapons/huyet-dao-bay.png": 3068,
  "assets/weapons/huyet-kich-bay.png": 4258,
  "assets/weapons/huyet-kich-pixel.png": 10482,
  "assets/weapons/huyet-kiem-pixel.png": 5069,
  "assets/weapons/huyet-kiem.png": 21156,
  "assets/weapons/huyet-ma-liem.png": 2191,
  "assets/weapons/huyet-ma-phu-pixel.png": 5593,
  "assets/weapons/huyet-ma-phu.png": 10226,
  "assets/weapons/kim-chu-tuoc-hoan-pixel.png": 19409,
  "assets/weapons/luc-doc-cham.png": 3649,
  "assets/weapons/luc-tinh-kiem-pixel.png": 4095,
  "assets/weapons/luc-tinh-kiem.png": 12266,
  "assets/weapons/man-tuong-quyen-sao.png": 19299,
  "assets/weapons/phat-tran-nho-tu-pixel.png": 17967,
  "assets/weapons/phi-dao-pixel.png": 14657,
  "assets/weapons/phi-dao.png": 3898,
  "assets/weapons/phong-van-linh-phien.png": 23097,
  "assets/weapons/thanh-minh-kiem-bay.png": 7616,
  "assets/weapons/thanh-tieu-ngoc-cam.png": 33512,
  "assets/weapons/thien-van-kiem-pixel.png": 4116,
  "assets/weapons/thiet-cot-nha-no.png": 3454,
  "assets/weapons/truc-con.png": 12550,
  "assets/weapons/tu-kim-bat-bay.png": 1687,
  "assets/weapons/xa-nha-phi-dao.png": 627
};
__ns_.ASSET_VERSIONS = {
  "assets/fonts/font90.png": "f606fad12140",
  "assets/items/icon_am_hon.png": "a1c59da81735",
  "assets/items/icon_bach_hoa_y.png": "f02552b685a0",
  "assets/items/icon_bach_huyen_dao_bao.png": "99111b59d248",
  "assets/items/icon_bach_kim_an_dien_bao.png": "17d74e517dd1",
  "assets/items/icon_bach_kim_chien_bao.png": "0ff4c6baf6a2",
  "assets/items/icon_bach_kim_khong_vong.png": "541986da9ae3",
  "assets/items/icon_bach_loc_tien_bao.png": "5d2b45b6dfc7",
  "assets/items/icon_bach_loi_tien.png": "27618ffe0f78",
  "assets/items/icon_bach_nguyet_hong_lien.png": "d4b8ec59a126",
  "assets/items/icon_bach_uong_bang_y.png": "c6a4eee58409",
  "assets/items/icon_bach_van_y.png": "ed7b61e6e29c",
  "assets/items/icon_bach_y.png": "86836fdfecd1",
  "assets/items/icon_bamboo_core.png": "a657d0038790",
  "assets/items/icon_bamboo_sword.png": "6efa9e0f9725",
  "assets/items/icon_bang_linh_kiem.png": "b29dedab5cdb",
  "assets/items/icon_bi_tich.png": "2d6abea3d177",
  "assets/items/icon_bi_tich_am_huyet_ma_chuong.png": "08ad324e1526",
  "assets/items/icon_bi_tich_anh_ky_phu.png": "7e9bf19ca787",
  "assets/items/icon_bi_tich_bang.png": "c4ea5a1a2203",
  "assets/items/icon_bi_tich_bang_kiem_luan.png": "3ab5dc5a49c8",
  "assets/items/icon_bi_tich_bang_kiem_tran.png": "0912aa56f7b6",
  "assets/items/icon_bi_tich_bang_tam.png": "9536a0d90ad3",
  "assets/items/icon_bi_tich_bich_nguc_giang_dao.png": "f07bc40b24bc",
  "assets/items/icon_bi_tich_cat_tuong.png": "d6e1c2c8b182",
  "assets/items/icon_bi_tich_cuu_huyet.png": "5fd4931c2824",
  "assets/items/icon_bi_tich_cuu_thien_lien_am.png": "d704a14f6e77",
  "assets/items/icon_bi_tich_cuu_u_hac_trao.png": "26aa138946bd",
  "assets/items/icon_bi_tich_cuu_u_ma_trao.png": "e97e45608124",
  "assets/items/icon_bi_tich_dan_linh.png": "fdd12666f029",
  "assets/items/icon_bi_tich_dinh_than.png": "7df19bd6e812",
  "assets/items/icon_bi_tich_hac_vu_xuyen_tam.png": "cae72718fd05",
  "assets/items/icon_bi_tich_ho_tam.png": "371e2a30dbda",
  "assets/items/icon_bi_tich_hoa.png": "39dbe6a07d7c",
  "assets/items/icon_bi_tich_hoa_mach.png": "0ebbddb4f671",
  "assets/items/icon_bi_tich_hoanh_tao_mac_ngan.png": "8728079e5856",
  "assets/items/icon_bi_tich_huyen_anh_ma_tram.png": "dd64534df71b",
  "assets/items/icon_bi_tich_huyet_buc_chuong.png": "411514f388dc",
  "assets/items/icon_bi_tich_huyet_liem_tram.png": "199173696812",
  "assets/items/icon_bi_tich_huyet_nguyet_am_thuc.png": "ffe3bced232b",
  "assets/items/icon_bi_tich_huyet_nguyet_luan_liem.png": "4865ec6ad1ed",
  "assets/items/icon_bi_tich_huyet_tran.png": "dfa54e64e9ce",
  "assets/items/icon_bi_tich_kiem_y.png": "2de90feb152c",
  "assets/items/icon_bi_tich_kim.png": "58036e2cd357",
  "assets/items/icon_bi_tich_kim_chung_trao.png": "8b7abfd50dcb",
  "assets/items/icon_bi_tich_kim_cuong_hoa_than.png": "60ebd17c5e69",
  "assets/items/icon_bi_tich_kim_mang.png": "dac8892b07d0",
  "assets/items/icon_bi_tich_kim_quang_chao.png": "29ce725d128d",
  "assets/items/icon_bi_tich_kim_quang_cu_kiem.png": "4fd2106f67aa",
  "assets/items/icon_bi_tich_kim_thuong_giang_the.png": "7aae9d6abccf",
  "assets/items/icon_bi_tich_loi.png": "03ca1873aaf8",
  "assets/items/icon_bi_tich_loi_chuong.png": "ba130f7e2e3a",
  "assets/items/icon_bi_tich_loi_thuong_quan_dia.png": "9889f602213c",
  "assets/items/icon_bi_tich_loi_xa.png": "98d4d470c435",
  "assets/items/icon_bi_tich_luc_tinh_truc_kiem.png": "a939368cad6c",
  "assets/items/icon_bi_tich_ma_bao_an.png": "4520a5ec258c",
  "assets/items/icon_bi_tich_ma_hon_phe.png": "42ad348eac8f",
  "assets/items/icon_bi_tich_ma_khi.png": "6e688f2a6ff1",
  "assets/items/icon_bi_tich_moc.png": "40993a04a9b4",
  "assets/items/icon_bi_tich_moc_sinh.png": "71664e71f08e",
  "assets/items/icon_bi_tich_moc_xuan.png": "3c8b39e16ae4",
  "assets/items/icon_bi_tich_ngoc_luu_chan_am.png": "387be59ed65e",
  "assets/items/icon_bi_tich_ngu_hoa_thuong_vu.png": "641c97d014d9",
  "assets/items/icon_bi_tich_ngu_kiem.png": "adfb41083198",
  "assets/items/icon_bi_tich_ngu_kiem_thuat.png": "4750b60af53d",
  "assets/items/icon_bi_tich_ngu_loi_thuong_vu.png": "edcdf3c4cfe1",
  "assets/items/icon_bi_tich_ngu_sac_than_chuong.png": "818c2381f123",
  "assets/items/icon_bi_tich_nguyet_quang.png": "b355c3c30a5e",
  "assets/items/icon_bi_tich_phi_long_tai_thien.png": "a868799b4493",
  "assets/items/icon_bi_tich_phong.png": "9cc75a79c3b0",
  "assets/items/icon_bi_tich_phong_hanh.png": "35414e32e1b6",
  "assets/items/icon_bi_tich_son_ha_nhap_hoa.png": "3bbf9a5c560b",
  "assets/items/icon_bi_tich_su_tu_hong.png": "b3fb6a6a8269",
  "assets/items/icon_bi_tich_thanh_dang.png": "037f8c45d213",
  "assets/items/icon_bi_tich_thanh_lam_kiem_tru.png": "25a31ff86dc0",
  "assets/items/icon_bi_tich_thanh_long_ngam.png": "904f004fefc9",
  "assets/items/icon_bi_tich_thao_duoc.png": "a59ccd1f622a",
  "assets/items/icon_bi_tich_tho.png": "a309b21c0578",
  "assets/items/icon_bi_tich_tho_thuan.png": "d0690186eb9e",
  "assets/items/icon_bi_tich_thuy_tien.png": "6c6ac4146909",
  "assets/items/icon_bi_tich_tien_vu.png": "bf15b9118dcb",
  "assets/items/icon_bi_tich_tieu_canh_kiem_tran.png": "3f62e6de3226",
  "assets/items/icon_bi_tich_tinh_tam.png": "71b288ecd771",
  "assets/items/icon_bi_tich_tram_ma.png": "12e6ee3263d2",
  "assets/items/icon_bi_tich_tu_anh_phuoc_tien.png": "fe44167d4111",
  "assets/items/icon_bi_tich_tu_linh.png": "7e16773d5b38",
  "assets/items/icon_bi_tich_tu_van_cuong_phong.png": "6afb815f4e14",
  "assets/items/icon_bi_tich_tu_van_ma_vuc.png": "015e7617ceba",
  "assets/items/icon_bi_tich_van_kiem_quy_tong.png": "0bd6f2c07932",
  "assets/items/icon_bi_tich_xich_chan.png": "95e9ed13ee93",
  "assets/items/icon_bi_tich_xich_ma_hoa_than.png": "f484ec5ac419",
  "assets/items/icon_bich_diep_bao.png": "fdc14157d3b1",
  "assets/items/icon_bich_linh_ho.png": "5ae53291b76d",
  "assets/items/icon_bich_mi_linh_ton.png": "75b006926bd0",
  "assets/items/icon_bich_nguc_ta_dao.png": "5deb8d8230e7",
  "assets/items/icon_blood_herb.png": "972d88e11d13",
  "assets/items/icon_boi_huyet_xich.png": "82144e30e573",
  "assets/items/icon_boi_thach_tam.png": "3656af0cdf02",
  "assets/items/icon_boi_trach_vu.png": "e8b2c1b5c45b",
  "assets/items/icon_boi_xa_nhan.png": "01611e7a6297",
  "assets/items/icon_boi_yeu_vuong_tan.png": "6669749297b1",
  "assets/items/icon_bone.png": "43e00ae86413",
  "assets/items/icon_bone_crossbow.png": "aa38ba5e75b4",
  "assets/items/icon_bow.png": "6aed634ade10",
  "assets/items/icon_bowl.png": "be55d7af1bd2",
  "assets/items/icon_chi_ton_kiem_y.png": "686ef7c028d6",
  "assets/items/icon_chia_khoa.png": "b1400a416623",
  "assets/items/icon_chien_huan.png": "cc1a70ff46d1",
  "assets/items/icon_chinh_khi.png": "511a1427fb9a",
  "assets/items/icon_co_bich_moc.png": "a4af07bf4d75",
  "assets/items/icon_com_bowl.png": "ab35336a90b1",
  "assets/items/icon_con_bang_giap.png": "48f0296a59df",
  "assets/items/icon_cung_khuyet_y.png": "8a0837e0a0a4",
  "assets/items/icon_dan_ngu_hanh.png": "0256f26c34f8",
  "assets/items/icon_dan_phuong.png": "eabf1e880080",
  "assets/items/icon_danh_hieu_chan_nhan.png": "a8f8f319ee8c",
  "assets/items/icon_danh_hieu_cu_si.png": "cc2b682e73f2",
  "assets/items/icon_danh_hieu_lao_ma.png": "ab1c65eb62c4",
  "assets/items/icon_danh_hieu_lao_quai.png": "8a445097b492",
  "assets/items/icon_danh_hieu_lao_to.png": "fceb1b4f05b0",
  "assets/items/icon_danh_hieu_than_su.png": "eb716cdb26bd",
  "assets/items/icon_danh_hieu_thuong_nhan.png": "4b1c21440507",
  "assets/items/icon_danh_hieu_tien_tu.png": "e584b5a290ba",
  "assets/items/icon_danh_hieu_tinh_chu.png": "13e7d8488ac4",
  "assets/items/icon_danh_hieu_ton_gia.png": "d3ffb1aac685",
  "assets/items/icon_dao_si_ao_xanh.png": "6f519dd48c3a",
  "assets/items/icon_dao_truong_toc_bac.png": "afafec28911a",
  "assets/items/icon_de_hon_thu.png": "1abe0a15842d",
  "assets/items/icon_dia_linh_qua.png": "11cb871987ff",
  "assets/items/icon_doc_tu_nam.png": "c40fffb03e5c",
  "assets/items/icon_doc_tu_nu.png": "4962477149d0",
  "assets/items/icon_dong_hoang_chung.png": "9164cfd51a5c",
  "assets/items/icon_essence.png": "2990ec7d5b7d",
  "assets/items/icon_fish.png": "182746d84e48",
  "assets/items/icon_flask.png": "0ffd2407e998",
  "assets/items/icon_flower_hoa_duong.png": "51a066524819",
  "assets/items/icon_flower_nguyet.png": "0f61a7e7d478",
  "assets/items/icon_formation_board_dao_gia.png": "5c9cb83b2527",
  "assets/items/icon_formation_board_fire.png": "c7a5d898481b",
  "assets/items/icon_formation_board_ma_dao.png": "63ebcf895f32",
  "assets/items/icon_formation_board_spirit.png": "7d0d41445aed",
  "assets/items/icon_formation_board_thunder.png": "65e9198e7672",
  "assets/items/icon_formation_board_tu_tuong.png": "bcc2c1cf24d5",
  "assets/items/icon_fungus_tu_van.png": "d3c33e649d61",
  "assets/items/icon_giao_long_giap.png": "8e0a0da3eb5c",
  "assets/items/icon_giao_long_vay.png": "3af9905e51d6",
  "assets/items/icon_giap_huyet_xich.png": "63651e0b71ad",
  "assets/items/icon_giap_moc_tam.png": "9442a5b19824",
  "assets/items/icon_giap_thach_phien.png": "7fbc8ded81e5",
  "assets/items/icon_giap_trach_thao.png": "bd8604a2840a",
  "assets/items/icon_giap_xa_lan.png": "f85e12899bac",
  "assets/items/icon_giap_yeu_vuong_tan.png": "d6c5eefbf358",
  "assets/items/icon_giay_huyen_nham.png": "fc3dcf13bf75",
  "assets/items/icon_giay_lang_phong.png": "b61577f79d0e",
  "assets/items/icon_giay_tat_phong.png": "903a039b71bc",
  "assets/items/icon_giay_thanh_moc.png": "ecee0c06323c",
  "assets/items/icon_giay_van_bo.png": "f109f076042e",
  "assets/items/icon_giay_xich_viem.png": "69fa020a50fe",
  "assets/items/icon_gourd.png": "3f24bb950763",
  "assets/items/icon_hac_bo_y.png": "751d5712af59",
  "assets/items/icon_hac_phieu.png": "ef8796cc8a90",
  "assets/items/icon_hac_tien.png": "b7ad3ad0fa8e",
  "assets/items/icon_hac_tu_kiem_tran.png": "e4079e640e07",
  "assets/items/icon_hac_vu_ma_phien.png": "4c91af01f1c7",
  "assets/items/icon_hac_y.png": "01313c10baef",
  "assets/items/icon_hac_y_mach_bac.png": "696a5f598968",
  "assets/items/icon_han_tinh.png": "e5530746d0c3",
  "assets/items/icon_hao_nhien_nho_bao.png": "9f3e542c3fdb",
  "assets/items/icon_herb_bang.png": "2c0dc68f74bf",
  "assets/items/icon_herb_huyet.png": "789c4160e167",
  "assets/items/icon_herb_linh.png": "e20e84844ee4",
  "assets/items/icon_herb_long_huyet.png": "ccf273078edf",
  "assets/items/icon_herb_tay_ue.png": "9103e5d87425",
  "assets/items/icon_hiep_nghia_lenh.png": "dae5ab321da0",
  "assets/items/icon_ho_ly_trang_hong.png": "1e52532d125d",
  "assets/items/icon_hoa_hinh_thach.png": "13f77cbd7db0",
  "assets/items/icon_hoa_kim_thuong.png": "f97daea84c34",
  "assets/items/icon_hoa_lap_y.png": "478319b80903",
  "assets/items/icon_hoa_linh_kiem.png": "fc4c5e901302",
  "assets/items/icon_hoang_cuu_bao_y.png": "ffaf9a94f3b2",
  "assets/items/icon_hoang_lan_giap.png": "b0d3cd98d9fd",
  "assets/items/icon_hoang_loi_thuong.png": "54dc22245a93",
  "assets/items/icon_hoat_tu_y.png": "4b1a49908aec",
  "assets/items/icon_hon_phien.png": "b1525a464b51",
  "assets/items/icon_hop_bi_tich_hau_ky.png": "7a0e28443393",
  "assets/items/icon_hop_ngoai_trang.png": "a6aaf04ad2fe",
  "assets/items/icon_hop_qua_tan_thu.png": "0e2dcbe1ef6a",
  "assets/items/icon_hop_van_bao.png": "bfcd77f4dd98",
  "assets/items/icon_hop_y_phuc.png": "f2e35eaee12a",
  "assets/items/icon_htd_ngoc_phu.png": "33f015d90a32",
  "assets/items/icon_hu_anh_phi_hanh.png": "41b133e50f7b",
  "assets/items/icon_hu_khong_lenh.png": "ca4f690804e3",
  "assets/items/icon_huyen_bang_kinh.png": "f4a310585869",
  "assets/items/icon_huyen_cot_y.png": "ccef58c8a907",
  "assets/items/icon_huyen_quy_giap_phien.png": "15a74253768b",
  "assets/items/icon_huyen_thiet_phu.png": "d21333869c75",
  "assets/items/icon_huyen_thiet_trong_kiem.png": "c2688c7a4741",
  "assets/items/icon_huyet_anh_y.png": "285530c6a859",
  "assets/items/icon_huyet_kiem.png": "a89917046ed5",
  "assets/items/icon_huyet_ma_liem.png": "3476103606da",
  "assets/items/icon_huyet_ma_phu.png": "4c83afac1d8a",
  "assets/items/icon_huyet_ngoc_chi.png": "c2a56a08f2df",
  "assets/items/icon_huyet_ngoc_tu_y.png": "13bdd3e52ea1",
  "assets/items/icon_huyet_nguyet_ung.png": "73686f372a41",
  "assets/items/icon_huyet_tu_dao_bao.png": "d515887d6193",
  "assets/items/icon_huyet_tu_nu_huyet_nguyet.png": "a46326274d90",
  "assets/items/icon_iron_saber.png": "8077b2e17e30",
  "assets/items/icon_iron_spear.png": "796df73a4443",
  "assets/items/icon_iron_sword.png": "ed7b9d487064",
  "assets/items/icon_khoi_loi_bich_moc.png": "56aa815ae010",
  "assets/items/icon_khoi_loi_huyen_thiet.png": "4280a2378093",
  "assets/items/icon_khoi_loi_yeu_cot.png": "2fee4fbd6601",
  "assets/items/icon_kiem_hap.png": "fdcc81ff3a42",
  "assets/items/icon_kiem_linh.png": "13367f198bab",
  "assets/items/icon_kiem_tran_toc_bac.png": "8f5dce3a825f",
  "assets/items/icon_kiem_tu_nam_thanh_tieu.png": "77f2678cfa21",
  "assets/items/icon_kiem_tu_nu_nguyet_lam.png": "5da72fbc45b5",
  "assets/items/icon_kim_cang_the_bao.png": "ff741dd19f9f",
  "assets/items/icon_kim_ho_canh_kim.png": "2192d3d520bc",
  "assets/items/icon_kim_ho_huyen_thiet.png": "bd3b46a5bb77",
  "assets/items/icon_kim_ho_thiet_tich.png": "2089eb552894",
  "assets/items/icon_kim_ngan_tien_bao.png": "366d144e8124",
  "assets/items/icon_kim_phi_kiem.png": "9a2d20c6c242",
  "assets/items/icon_kim_truc_y.png": "63a8726cf580",
  "assets/items/icon_kim_van_dao_bao.png": "2c0b0ab6c453",
  "assets/items/icon_lam_phi_kiem.png": "05bc4096c9a7",
  "assets/items/icon_lam_y.png": "073e737d0aef",
  "assets/items/icon_lan_thanh_trum_dau.png": "db2a172080cd",
  "assets/items/icon_lan_thanh_y.png": "2c94a8db2435",
  "assets/items/icon_leaf_thanh_moc.png": "42f55c113bab",
  "assets/items/icon_leaf_token.png": "0a9a784920b3",
  "assets/items/icon_linh_ho_cuu_duong.png": "13dd27f3b2c5",
  "assets/items/icon_linh_ho_thien_hoa.png": "603e7033d04b",
  "assets/items/icon_linh_ho_xich_diem.png": "154cac018dbe",
  "assets/items/icon_linh_ke_can.png": "a7d5b68136f9",
  "assets/items/icon_linh_lang_tan_do.png": "6abf3d187d90",
  "assets/items/icon_linh_noan.png": "d98bbcc279f6",
  "assets/items/icon_linh_quy_hoang_nham.png": "5eae0364366a",
  "assets/items/icon_linh_quy_thach_boi.png": "fe4c3585c245",
  "assets/items/icon_linh_quy_tran_nhac.png": "a5c407aef456",
  "assets/items/icon_linh_sung_dan.png": "4618539ca32e",
  "assets/items/icon_loi_oa_loi_van.png": "0c95c5729afc",
  "assets/items/icon_loi_oa_thien_loi.png": "a7846843c19c",
  "assets/items/icon_loi_oa_tu_dien.png": "7dc30353e353",
  "assets/items/icon_long_tuong_y.png": "e1e18d94749e",
  "assets/items/icon_luc_phi_kiem.png": "c7f53e1fa294",
  "assets/items/icon_luc_tinh.png": "137b9b3dd54f",
  "assets/items/icon_luc_tinh_kiem.png": "6c56163fd901",
  "assets/items/icon_lung_hau_y.png": "4e16be32a041",
  "assets/items/icon_lung_ho_y.png": "cd8e1537126e",
  "assets/items/icon_ly_hoa_y.png": "3378e4ee645f",
  "assets/items/icon_ma_tri_mac.png": "e96e19c21604",
  "assets/items/icon_ma_vuong_bao.png": "eff2535a7409",
  "assets/items/icon_mac_tu.png": "a0a9dbb170e3",
  "assets/items/icon_mai_ngung_y.png": "8a711b71a84d",
  "assets/items/icon_man_ho_tu_bao.png": "94e8df8eeee9",
  "assets/items/icon_man_ho_tu_y.png": "8e1cf060942e",
  "assets/items/icon_manh_bi_tich_ha.png": "355afc2c7777",
  "assets/items/icon_manh_bi_tich_thuong.png": "aad693a5bed1",
  "assets/items/icon_manh_giay.png": "b73741e02237",
  "assets/items/icon_manh_giay_am_hieu_2.png": "df3d06f8b09d",
  "assets/items/icon_manh_giay_am_hieu_3.png": "3c9ed12c171e",
  "assets/items/icon_manh_yeu_dan_cap_3.png": "a0df278809e8",
  "assets/items/icon_mi_tu_diep_vu.png": "d70a7cd18bc9",
  "assets/items/icon_mi_tu_nam_huyen_diep.png": "03ce5f40baea",
  "assets/items/icon_minh_chung_y.png": "b084315fae56",
  "assets/items/icon_minh_cot_ma_bao.png": "98c4d3cdf019",
  "assets/items/icon_moc_linh_giap.png": "66c944fcfd4f",
  "assets/items/icon_mu_bach_van.png": "7caff8bb122b",
  "assets/items/icon_mu_nguyet_bach.png": "ce154aeecf11",
  "assets/items/icon_mu_tieu_dao.png": "0d5ca2824045",
  "assets/items/icon_mu_tieu_dao_linh.png": "c14a62341e0e",
  "assets/items/icon_mu_tu_lien.png": "f1d97a5d693c",
  "assets/items/icon_nam_do_den.png": "ecf8663c08a4",
  "assets/items/icon_nam_luyen_khi_bach_y.png": "e718531d9237",
  "assets/items/icon_nam_luyen_khi_hoang_lam.png": "02a8d6132928",
  "assets/items/icon_nam_luyen_khi_huyet_anh.png": "7dac417b9d93",
  "assets/items/icon_nam_luyen_khi_thach_phong.png": "15b37c59f2dc",
  "assets/items/icon_nam_luyen_khi_thanh_lam.png": "0eaddf690fee",
  "assets/items/icon_nam_luyen_khi_thanh_van.png": "aee67417a973",
  "assets/items/icon_nam_luyen_khi_tram_sa.png": "5a971251c3d5",
  "assets/items/icon_nam_luyen_khi_tu_quang.png": "b68dcf555e11",
  "assets/items/icon_nam_tan_tu_truc_co_mac_van.png": "bcf8dff7f445",
  "assets/items/icon_nam_tu_y.png": "f08e6ebc63c9",
  "assets/items/icon_nanh_ho.png": "b9cd2125c12e",
  "assets/items/icon_ngan_ho_y.png": "622b20eff872",
  "assets/items/icon_ngoa_huyet_xich.png": "f14c016e1110",
  "assets/items/icon_ngoa_thach_de.png": "21c63d0bc85e",
  "assets/items/icon_ngoa_trach_thao.png": "49f0ce3447b4",
  "assets/items/icon_ngoa_xa_bi.png": "0eb7c94f9893",
  "assets/items/icon_ngoa_yeu_vuong_tan.png": "217e9b5bdc2d",
  "assets/items/icon_ngu_hanh_thao.png": "0056823cdf20",
  "assets/items/icon_ngu_lan.png": "a89f3bbb81b2",
  "assets/items/icon_ngua_hac_tho.png": "abba2073cbdd",
  "assets/items/icon_nguu_sung.png": "486321fd18a5",
  "assets/items/icon_nguyen_dao_y.png": "937c07e567d4",
  "assets/items/icon_nhan_huyen_nham.png": "f77be52ecbf6",
  "assets/items/icon_nhan_huyet_xich.png": "efe37812f428",
  "assets/items/icon_nhan_lang_tam.png": "de4ba304f226",
  "assets/items/icon_nhan_thach_cot.png": "e6eab499decf",
  "assets/items/icon_nhan_thanh_moc.png": "86b1644ce034",
  "assets/items/icon_nhan_trach_linh.png": "11365112d11e",
  "assets/items/icon_nhan_tu_than.png": "3780f62f577e",
  "assets/items/icon_nhan_xa_nha.png": "1553455aafd3",
  "assets/items/icon_nhan_xich_viem.png": "e36f5ec36756",
  "assets/items/icon_nhan_yeu_vuong_tan.png": "04c15c667e26",
  "assets/items/icon_nho_tu_nu_thanh_truc.png": "5045c63b9204",
  "assets/items/icon_nhuyen_tien.png": "ba16df8261a3",
  "assets/items/icon_non_la.png": "2ac92e34f2cb",
  "assets/items/icon_nu_ao_quay_den.png": "55800a2c2304",
  "assets/items/icon_nu_bach_tu.png": "68a841edff67",
  "assets/items/icon_nu_luyen_khi_hac_y.png": "f52da1c9575a",
  "assets/items/icon_nu_luyen_khi_thanh_y.png": "e056db80f733",
  "assets/items/icon_nu_luyen_khi_y_nu.png": "e9986fc93d01",
  "assets/items/icon_nu_luyen_khi_y_nu_kem_reu.png": "026e940f3c71",
  "assets/items/icon_nu_luyen_khi_y_nu_vang_cam.png": "106a5504b846",
  "assets/items/icon_nu_luyen_khi_y_nu_xanh_ngoc.png": "612cff11b9b5",
  "assets/items/icon_nu_sung_hoa_do.png": "767ad94e8f98",
  "assets/items/icon_nu_thanh_ngoc.png": "607fe71c42c3",
  "assets/items/icon_nu_tim_den.png": "32dddd88dde3",
  "assets/items/icon_oan_hon.png": "e898da4a26f6",
  "assets/items/icon_ore.png": "fccd8d23dabc",
  "assets/items/icon_phai_linh_y.png": "2e4063c458c0",
  "assets/items/icon_pham_hon.png": "cd351b5a3d15",
  "assets/items/icon_phap_boi_lang_hon.png": "c2da2aa29303",
  "assets/items/icon_phap_boi_ngung_than.png": "071b50060e7d",
  "assets/items/icon_phap_boi_tam_yeu.png": "aeb2982557ee",
  "assets/items/icon_phap_boi_tu_linh.png": "0176dce526f9",
  "assets/items/icon_phap_boi_tu_tinh.png": "ae773d99d99a",
  "assets/items/icon_phi_dao.png": "0a58dcfd3dc4",
  "assets/items/icon_phi_diep.png": "f6e16f65f660",
  "assets/items/icon_phi_hanh_ho_lo.png": "2b6a474a0a73",
  "assets/items/icon_phong_bao_hac_bao.png": "04a758c97d61",
  "assets/items/icon_phong_bao_thien_anh.png": "0d4f051db2b8",
  "assets/items/icon_phong_bao_u_phong.png": "b60e3694bda9",
  "assets/items/icon_phong_linh.png": "072b0f3ba245",
  "assets/items/icon_phong_loi_si.png": "c453a632877f",
  "assets/items/icon_phong_song_duc.png": "e4c8777bb4a3",
  "assets/items/icon_phong_song_si.png": "fe39e5ee6aa2",
  "assets/items/icon_phong_tinh.png": "2603807ce31e",
  "assets/items/icon_phong_van_linh_phien.png": "63d64d8dc914",
  "assets/items/icon_phu_han_bang.png": "76e7892ca9d0",
  "assets/items/icon_phu_hoa.png": "39c71a520879",
  "assets/items/icon_phu_kim_giap.png": "c9dbacdcb8ce",
  "assets/items/icon_phu_kim_long.png": "422e4e40262d",
  "assets/items/icon_phu_kim_o.png": "48e47be4d670",
  "assets/items/icon_phu_loi_dong.png": "11e95a893a7b",
  "assets/items/icon_phu_thanh_tam.png": "5de8a8125a9b",
  "assets/items/icon_phu_tho_don.png": "586adeeff8f0",
  "assets/items/icon_phu_toc_hanh.png": "ed99068db209",
  "assets/items/icon_pill.png": "7cd4cc521d04",
  "assets/items/icon_pill_blue.png": "65f166eb30ad",
  "assets/items/icon_pill_crimson.png": "c66c3a906f79",
  "assets/items/icon_pill_doi_dao.png": "d2d374b082c1",
  "assets/items/icon_pill_gold.png": "3803556e2564",
  "assets/items/icon_pill_jade.png": "d5ff2126d01d",
  "assets/items/icon_pill_tay_linh_can.png": "6097ce2a7c90",
  "assets/items/icon_pill_violet.png": "b319387e9b7b",
  "assets/items/icon_pill_white.png": "0f260a6c7725",
  "assets/items/icon_poison_needle.png": "292a85ae428a",
  "assets/items/icon_potion.png": "9ea9305395df",
  "assets/items/icon_quan_dui.png": "ee261d0f102c",
  "assets/items/icon_quan_dui_den.png": "d8a78dedea1d",
  "assets/items/icon_quan_vu_y.png": "e6dfa45a689b",
  "assets/items/icon_quy_dien.png": "2fba4f123741",
  "assets/items/icon_quy_la_phien.png": "2c212019d9f5",
  "assets/items/icon_quy_lao_bao.png": "6ac6c1b5ab77",
  "assets/items/icon_quy_tu_nam_u_minh.png": "1928d983dd77",
  "assets/items/icon_quy_tu_nu_u_hon.png": "a856c90bf495",
  "assets/items/icon_quy_tuc_thuy_chau.png": "dea253efba97",
  "assets/items/icon_quyen_anh.png": "e1ab6bdd4ad9",
  "assets/items/icon_rau_trang_lao_to.png": "4bb291a952d2",
  "assets/items/icon_root_dia_linh.png": "69a0a641df0c",
  "assets/items/icon_ruong_khoi_loi.png": "d919c1d4d1e9",
  "assets/items/icon_ruong_phi_hanh.png": "f361ba26145c",
  "assets/items/icon_sao_ngoc_luu.png": "c6b49910ac26",
  "assets/items/icon_sat_luc_y.png": "e0b3461b8120",
  "assets/items/icon_scroll.png": "5b8612376782",
  "assets/items/icon_seed_dia_linh.png": "58fca3ec158b",
  "assets/items/icon_seed_duong.png": "4cb82049604d",
  "assets/items/icon_seed_huyet.png": "12cd1638404f",
  "assets/items/icon_seed_long.png": "d941a373bf0b",
  "assets/items/icon_seed_luc.png": "2f1bdeb934f9",
  "assets/items/icon_seed_ngoc.png": "f6b7e259e046",
  "assets/items/icon_seed_ngu_hanh.png": "9bbdea58414d",
  "assets/items/icon_seed_nguhanhthao.png": "6a8b93e13c44",
  "assets/items/icon_seed_thanh.png": "6ebea65c6dec",
  "assets/items/icon_seed_truc_co.png": "e4bd8bf7c18c",
  "assets/items/icon_seed_van.png": "bc366a6fa153",
  "assets/items/icon_shoot.png": "73d252b539a3",
  "assets/items/icon_so_sach_den.png": "1c5c310e0f6f",
  "assets/items/icon_spirit_fish.png": "a6b148b8f9bd",
  "assets/items/icon_spirit_stone.png": "5deac855c517",
  "assets/items/icon_stone_core.png": "434767b5b33c",
  "assets/items/icon_ta_tu_y.png": "55a572980e40",
  "assets/items/icon_ta_tu_y_xanh.png": "a4113c5ae898",
  "assets/items/icon_tan_mo_y.png": "32d887d210ac",
  "assets/items/icon_tan_moc_y.png": "cdc5d51f82a2",
  "assets/items/icon_tay_niem_phu.png": "f22de3ba9aaa",
  "assets/items/icon_tham_than.png": "5d2274bb3d17",
  "assets/items/icon_than_kiem_y.png": "ac0eb199e6ac",
  "assets/items/icon_than_su_phap_bao.png": "a36f27668282",
  "assets/items/icon_thanh_huyen_kiem.png": "b46e7f47f628",
  "assets/items/icon_thanh_lam_dao_bao.png": "da585a771212",
  "assets/items/icon_thanh_lam_y.png": "344355cd58d7",
  "assets/items/icon_thanh_loan_bich_vu.png": "aa28cb7f773f",
  "assets/items/icon_thanh_loan_so_loan.png": "c0b7d39a44a9",
  "assets/items/icon_thanh_loan_thien_vu.png": "5201b2d9654e",
  "assets/items/icon_thanh_tam_y.png": "85924387879e",
  "assets/items/icon_thanh_tieu_ngoc_cam.png": "e530484d9841",
  "assets/items/icon_thanh_y.png": "5bd7de2e244f",
  "assets/items/icon_thap_lang_y.png": "5649168b096a",
  "assets/items/icon_the_tu_nam.png": "bb9ccbea97c7",
  "assets/items/icon_the_tu_nu_kim_cang.png": "6fe2ce7c37ab",
  "assets/items/icon_the_tu_nu_toc_dai.png": "3efbe9ddead1",
  "assets/items/icon_thi_khoi_bach.png": "5bc816a7f86a",
  "assets/items/icon_thi_khoi_dong.png": "cabb4c764471",
  "assets/items/icon_thi_khoi_thanh.png": "82a9f0a86db1",
  "assets/items/icon_thien_luan_kiem_y.png": "887a08846abc",
  "assets/items/icon_thiet_hoan.png": "a2ad4808d279",
  "assets/items/icon_thu_hon_3.png": "4d35679d3486",
  "assets/items/icon_thu_hon_4.png": "cad36779c45b",
  "assets/items/icon_thu_hon_6.png": "a88ef8f74234",
  "assets/items/icon_thu_tuong_giap.png": "de1949aba900",
  "assets/items/icon_thuy_mach_bi_phien.png": "883bfe905619",
  "assets/items/icon_tieu_bach_y.png": "98ac999ced45",
  "assets/items/icon_tieu_truc_y.png": "c249703cbb39",
  "assets/items/icon_toai_khong_linh_chi.png": "1e989ae8c476",
  "assets/items/icon_toc_truong_y.png": "fdb7bd2184e0",
  "assets/items/icon_tong_mon_lenh.png": "e23eb99d9323",
  "assets/items/icon_tong_ngoc_y.png": "7dddf41b45a3",
  "assets/items/icon_tri_vu_bao.png": "bb21eaddce65",
  "assets/items/icon_tru_ma_lenh.png": "82fd41b34b36",
  "assets/items/icon_truc_co_bach_kim.png": "56daa0dcaf86",
  "assets/items/icon_truc_co_thao.png": "b1a898965a66",
  "assets/items/icon_truc_con.png": "192ce535268a",
  "assets/items/icon_truc_tieu.png": "ec36e4c4ca05",
  "assets/items/icon_tu_giac_ma_bao.png": "2fd69f5671d1",
  "assets/items/icon_tu_khi_dan.png": "e16c259297ec",
  "assets/items/icon_tu_lam_thien_y.png": "c20c00fafff6",
  "assets/items/icon_tu_quang_y.png": "221792f24018",
  "assets/items/icon_tu_si_hon.png": "861289544f7a",
  "assets/items/icon_tu_si_thuong_co.png": "521a370b760b",
  "assets/items/icon_tu_tinh.png": "f3bbd8064715",
  "assets/items/icon_tu_van_dao_bao.png": "70393049785f",
  "assets/items/icon_tu_van_phien.png": "0aaf19aa8f07",
  "assets/items/icon_tui_can_khon.png": "f03c28836498",
  "assets/items/icon_tung_van_dai_dao.png": "2cc710938541",
  "assets/items/icon_tuyet_son_kiem_y.png": "1a752c79b91a",
  "assets/items/icon_van_hoang_huyet_lan.png": "920433a2faf4",
  "assets/items/icon_van_khuc_thu.png": "279315fdf756",
  "assets/items/icon_van_lo_lao_ma_bao.png": "b2e526305494",
  "assets/items/icon_van_xich_nhat_tuyen.png": "f944c1d435ea",
  "assets/items/icon_vc_moi_huyet_tinh.png": "df8b41070c48",
  "assets/items/icon_vc_moi_long_huong.png": "b0ef844d0caf",
  "assets/items/icon_vc_moi_van_khau.png": "ec4f13872a90",
  "assets/items/icon_vc_rau_con_bang.png": "8022745d6650",
  "assets/items/icon_vc_vay_con_bang.png": "cfd2ac664e30",
  "assets/items/icon_vuong_lam_hac_bao.png": "295a0602673e",
  "assets/items/icon_vuong_lam_y.png": "3d5a2fdccf8b",
  "assets/items/icon_vuong_lap_y.png": "74283b960240",
  "assets/items/icon_xich_diem_quy_dan.png": "789a05c894e3",
  "assets/items/icon_xich_kim_phu.png": "8a4da4dc753c",
  "assets/items/icon_xich_long_huyet.png": "8c2381baa058",
  "assets/items/icon_xich_phi_kiem.png": "8b93c8ca0398",
  "assets/items/icon_xich_viem_song_kich.png": "a4a80430a9b3",
  "assets/items/icon_xich_viem_y.png": "de09bcd7bee6",
  "assets/items/icon_xuyen_son_phien.png": "c0510f7a5e0e",
  "assets/items/icon_xuyen_son_thiet_giap.png": "6aaedd9cb72b",
  "assets/items/icon_y_bao_chu_sa.png": "74c11bc67709",
  "assets/items/icon_yeu_dan_cap_1.png": "3dab484cbd58",
  "assets/items/icon_yeu_dan_cap_2.png": "7da5f4c93580",
  "assets/items/icon_yeu_dan_cap_3.png": "d117a0a24a2a",
  "assets/items/icon_yeu_dan_cap_4.png": "cec61313f436",
  "assets/items/icon_yeu_dan_cap_5.png": "1eea2b1a2d15",
  "assets/items/icon_yeu_dan_cap_6.png": "0646542a8232",
  "assets/items/icon_yeu_huyet_cap_4.png": "05273a2be144",
  "assets/items/icon_yeu_huyet_cap_6.png": "200eb9978d6e",
  "assets/items/item_tay_ue_thao_32x32.png": "6d0ad99df1a0",
  "assets/items/vu_khi_moi_preview/contact_sheet.jpg": "5b543f06516f",
  "assets/items/vu_khi_moi_preview/icon_cuu_chuyen_linh_chau.png": "5e2a085a2c02",
  "assets/items/vu_khi_moi_preview/icon_huyen_quang_bao_kinh.png": "f9eed7568ca9",
  "assets/items/vu_khi_moi_preview/icon_luong_nghi_ngoc_hoan.png": "01588c704c23",
  "assets/items/vu_khi_moi_preview/icon_ngu_sac_luu_van_tan.png": "3dc371e53c64",
  "assets/items/vu_khi_moi_preview/icon_pha_gioi_ngoc_thuoc.png": "f99356947f47",
  "assets/items/vu_khi_moi_preview/icon_son_ha_tran_an.png": "b3cc1c8b19dd",
  "assets/items/vu_khi_moi_preview/icon_tam_muoi_hoa_lo.png": "6ba4338f9cfd",
  "assets/items/vu_khi_moi_preview/icon_that_dieu_tinh_ban.png": "3330c8a6445b",
  "assets/items/vu_khi_moi_preview/icon_thien_cong_khoi_loi_tam_hach.png": "32a438528fd8",
  "assets/items/vu_khi_moi_preview/icon_van_tuong_dao_quyen.png": "ffb1cee97c4d",
  "assets/objects/bamboo_wanted_board.png": "e8bfb26bddbc",
  "assets/objects/bich_ngoc_co_moc_cao.png": "44af70fbd396",
  "assets/objects/bich_ngoc_co_moc_tang.png": "46e2d31291df",
  "assets/objects/campfire_6.png": "dd2ab7354aa3",
  "assets/objects/campfire_7.png": "c23fd00754b2",
  "assets/objects/campfire_8.png": "637ae590e196",
  "assets/objects/cave_entrance.png": "aa2fca2fa2c2",
  "assets/objects/cave_pillar.png": "3b2ab8689d75",
  "assets/objects/cay_la_do.png": "50c83676d433",
  "assets/objects/da_te_co_dai.png": "7c9a26c4d207",
  "assets/objects/dan_lo_thang_long.png": "7b0c446367d4",
  "assets/objects/day_gai_do.png": "46ea7583d8f7",
  "assets/objects/dlu_mat_su_tu.png": "9c64a707b3ff",
  "assets/objects/dlu_nghe_da.png": "5e352d64d015",
  "assets/objects/dlu_rong_da.png": "20ccb76bf878",
  "assets/objects/dlu_rong_da_lat.png": "a592f71fae4a",
  "assets/objects/dtv_lau_trong_tai.png": "2593427fe58a",
  "assets/objects/dtv_su_tu.png": "3fe55e492a76",
  "assets/objects/dtv_tru_den.png": "8711294ae922",
  "assets/objects/fallen_log.png": "65fbf5da9174",
  "assets/objects/fence_horizontal.png": "ec93c3e7cabf",
  "assets/objects/fence_vertical.png": "725229d50fb4",
  "assets/objects/foothill_rock_gold.png": "73f4ff090e8f",
  "assets/objects/foothill_rock_grey.png": "a378ac184751",
  "assets/objects/foothill_rock_small_grey.png": "b069ed44d370",
  "assets/objects/foothill_stone_gold.png": "a5e440ae4be1",
  "assets/objects/foothill_stone_gold_flat.png": "d1bf70fd9eec",
  "assets/objects/forest_bush_cardamom.png": "a5209f8cf20a",
  "assets/objects/forest_bush_dense.png": "77f3f6131d85",
  "assets/objects/forest_bush_spread.png": "554ba76a1834",
  "assets/objects/forest_tree_ancient_wide.png": "6324b6283194",
  "assets/objects/forest_tree_lean.png": "df0fa9c93d15",
  "assets/objects/forest_tree_round.png": "269b2f2a383d",
  "assets/objects/forest_tree_tall.png": "55b080c19dd1",
  "assets/objects/forest_tree_windswept_fork.png": "e409f575a03f",
  "assets/objects/garden_crop_cluster.png": "e626678bc84c",
  "assets/objects/ground_plant.png": "55b294cad54c",
  "assets/objects/ground_shrub.png": "8db67febee6f",
  "assets/objects/herb.png": "468996646bdc",
  "assets/objects/herb_plot_sheet.png": "52d2bfac6386",
  "assets/objects/ho_huyet_ngoc.png": "b12cef1f577d",
  "assets/objects/htv_dai_dau_gia.png": "8c1327d0f1b6",
  "assets/objects/htv_long_thu.png": "ae78eb84e0c7",
  "assets/objects/htv_quay.png": "54e52fb0277e",
  "assets/objects/htv_sap_den.png": "7b8eefd17d84",
  "assets/objects/hut.png": "59389eddb4d7",
  "assets/objects/huyet_lien.png": "a6f410a26a1d",
  "assets/objects/huyet_moc.png": "ca9164b0e34b",
  "assets/objects/kpah_lakeside_rest.png": "9aa49bac2901",
  "assets/objects/kpah_reed.png": "062a4dca77ed",
  "assets/objects/linh_duoc_do.png": "a1cd8f9af009",
  "assets/objects/llv_cong_rao.png": "305de3e5c639",
  "assets/objects/llv_gieng.png": "11dfd1945354",
  "assets/objects/llv_lao.png": "bc23f08fb0f2",
  "assets/objects/llv_nha.png": "6405b53062d7",
  "assets/objects/long_uyen_banner.png": "ff4a8dbc7265",
  "assets/objects/long_uyen_brazier.png": "83b90088d524",
  "assets/objects/long_uyen_dragon_relief.png": "f8b3a04e5bc7",
  "assets/objects/long_uyen_dragon_statue.png": "7369f1722539",
  "assets/objects/long_uyen_moss_rocks.png": "bd54df653c54",
  "assets/objects/mach_han_tinh.png": "9a01d01daf26",
  "assets/objects/mach_luc_tinh.png": "e1e99108ab89",
  "assets/objects/mach_moc_tinh.png": "7528fd9d53a2",
  "assets/objects/mach_ngu_hanh.png": "473dc428298b",
  "assets/objects/mach_tu_tinh.png": "3842b0319d93",
  "assets/objects/mo_bao_tai.png": "dc29f3fe95c0",
  "assets/objects/mo_cot_chong.png": "0d16e9e682fa",
  "assets/objects/mo_cuoc.png": "e22f13089d83",
  "assets/objects/mo_den.png": "b3074af10dc4",
  "assets/objects/mo_dong_quang.png": "02802ccbb4dc",
  "assets/objects/mo_goong.png": "81a18e94f72f",
  "assets/objects/mtc_cong.png": "803b265eb1d1",
  "assets/objects/mtc_dinh.png": "9cd05ab89426",
  "assets/objects/mtc_mieu.png": "1202a9c26740",
  "assets/objects/nam_phat_sang.png": "6fe030c92098",
  "assets/objects/nguhanhthao_plot.png": "9a6926cda51e",
  "assets/objects/pc_den_da.png": "7a8d1c91b160",
  "assets/objects/pc_quan_sau.png": "8e3d09ad225e",
  "assets/objects/pc_quan_truoc.png": "6e7c3a5b2066",
  "assets/objects/phong_linh_thao.png": "9cdbfaf0cb24",
  "assets/objects/phong_tinh_mach.png": "1ac6bc9b0aa5",
  "assets/objects/pvd_lau_cong.png": "5a4867afc07f",
  "assets/objects/pvd_mieu.png": "f2e06f884467",
  "assets/objects/pvd_thap.png": "bcc619ef0186",
  "assets/objects/quang_huyet_tinh.png": "76586ad6ae9a",
  "assets/objects/rock_big.png": "bf6e5b2d7216",
  "assets/objects/rock_small.png": "32dd5d95fc9b",
  "assets/objects/tam_gioi_clouds.png": "4df2a8f7470d",
  "assets/objects/tan_vien_blue_banner.png": "489b44eb0a66",
  "assets/objects/tan_vien_fence_lamp.png": "36abead6fc1b",
  "assets/objects/tan_vien_flower_bush.png": "cd8c729cceb3",
  "assets/objects/tan_vien_lantern_banner.png": "98c0420d2d00",
  "assets/objects/tan_vien_log_pile.png": "5894362c25af",
  "assets/objects/tan_vien_scarecrow.png": "c51258bdc3ab",
  "assets/objects/tan_vien_stele.png": "844353c8183c",
  "assets/objects/tay_ue_thao_1_32x32.png": "6986a708ca02",
  "assets/objects/tay_ue_thao_2_32x32.png": "9806cc6641be",
  "assets/objects/tay_ue_thao_3_32x32.png": "9f219198a7c5",
  "assets/objects/tay_ue_thao_sheet_96x32.png": "6930fa980129",
  "assets/objects/tay_ue_thao_variant_1_32x32.png": "d613fe8b2aca",
  "assets/objects/tay_ue_thao_variant_2_32x32.png": "3d7e7732c5b9",
  "assets/objects/tay_ue_thao_variant_3_32x32.png": "5fa24a98f049",
  "assets/objects/tgt_dinh_ngoc.png": "e5b149e939ce",
  "assets/objects/tgt_lau_ngoc.png": "39e2d2ea87cb",
  "assets/objects/tgt_ma_lau.png": "188ef8cbae4a",
  "assets/objects/tgt_u_ma_nhai.png": "acd28b52790d",
  "assets/objects/tgt_van_ma_dien.png": "b6b807739bdc",
  "assets/objects/tham_nui_co_bui.png": "e65e5797514a",
  "assets/objects/tlg_cho.png": "19409a770c3c",
  "assets/objects/tlg_dai_dien.png": "4226a22bc48c",
  "assets/objects/tlg_lao_sau.png": "811652686446",
  "assets/objects/tlg_lao_truoc.png": "c26cd2916175",
  "assets/objects/tlg_mon_nam.png": "e3d5a9489b47",
  "assets/objects/tlg_mon_tay.png": "ffbb84b48f2f",
  "assets/objects/tlg_pho_lau.png": "89ce4547528b",
  "assets/objects/tlg_thap.png": "b739e5cb7149",
  "assets/objects/tlg_thap_canh.png": "1d34f943395e",
  "assets/objects/tlg_thuy_dinh.png": "0a7d913c2317",
  "assets/objects/truc_co_thao.png": "fd89b9b8d627",
  "assets/objects/uuv_thap_canh.png": "59e28002e88f",
  "assets/objects/village_well.png": "3ed844580f76",
  "assets/prologue/kim-dan-xich-long-v2.png": "38d3e638eb06",
  "assets/sprites/_TEMPLATE_body_320x192.png": "61cedf89781f",
  "assets/sprites/aura/aura_d_effect_186.png": "ef30958d25f7",
  "assets/sprites/aura/aura_d_effect_187.png": "bfd38367336a",
  "assets/sprites/aura/aura_d_effect_188.png": "3af3f708d1be",
  "assets/sprites/aura/aura_d_effect_189.png": "1f43608280f6",
  "assets/sprites/aura/aura_d_effect_190.png": "071a29f5d802",
  "assets/sprites/aura/aura_he_am.png": "60730c3c107a",
  "assets/sprites/aura/aura_he_bang.png": "55174b2307e3",
  "assets/sprites/aura/aura_he_hoa.png": "01bf4db1b7cd",
  "assets/sprites/aura/aura_he_hon.png": "1fbec8326e7a",
  "assets/sprites/aura/aura_he_kim.png": "9ff65210808c",
  "assets/sprites/aura/aura_he_loi.png": "7f22475f9b76",
  "assets/sprites/aura/aura_he_moc.png": "83fcd57632d2",
  "assets/sprites/aura/aura_he_phong.png": "5af1dee7c2f1",
  "assets/sprites/aura/aura_he_quang.png": "395315a023f5",
  "assets/sprites/aura/aura_he_tho.png": "0b75872c0817",
  "assets/sprites/aura/aura_he_thuy.png": "bc9c91ea9507",
  "assets/sprites/bich-mi-linh-ton-64/full-sheet.png": "2e1116beecef",
  "assets/sprites/bich-mi-linh-ton-64/tay.png": "f4b5f1421452",
  "assets/sprites/costumes/bach-hoa-y-64/full-sheet.png": "ced4e9a9ab7b",
  "assets/sprites/costumes/bach-hoa-y-64/tay.png": "2a9edfe6c0e6",
  "assets/sprites/costumes/bach-huyen-dao-bao-64/full-sheet.png": "95657b0e19c0",
  "assets/sprites/costumes/bach-huyen-dao-bao-64/tay.png": "e90fe757f5cb",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-00.png": "b3f745757640",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-01.png": "75d4abaaa50f",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-02.png": "3e134bc4ea45",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-03.png": "c0cbda26cf85",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-04.png": "ea0b3dd4f0bc",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-05.png": "ccb25f269ddf",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-06.png": "9db46523bbd9",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-07.png": "aa35f8a0e0be",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-08.png": "2d09bdb7cf8b",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-09.png": "cef47a1e2f40",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-10.png": "9eed08824470",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-11.png": "436f318313f3",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-12.png": "4e70cb3d91e2",
  "assets/sprites/costumes/bach-kim-chien-bao-128/down-13.png": "a9ee7ed3165a",
  "assets/sprites/costumes/bach-kim-chien-bao-128/full-sheet.png": "a9bb61cb9b61",
  "assets/sprites/costumes/bach-kim-chien-bao-128/halo-master.png": "d9eb592c0506",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-00.png": "4240fc2aa882",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-01.png": "0d355d54328f",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-02.png": "430c54112a2f",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-03.png": "3fc4d9b70413",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-04.png": "478573996965",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-05.png": "144d3dc5bcff",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-06.png": "6ccfe758a873",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-07.png": "0bb6a55412d2",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-08.png": "df1dd5c7e434",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-09.png": "1275c7edf9ae",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-10.png": "dba6b4f17981",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-11.png": "8e99074a9d7e",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-12.png": "23c31a24050c",
  "assets/sprites/costumes/bach-kim-chien-bao-128/left-13.png": "efc3ae93e3eb",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-00.png": "73ed7d53255b",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-01.png": "7564fe726052",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-02.png": "cc1e93102268",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-03.png": "a787fe94f3b0",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-04.png": "e53d4ca5d802",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-05.png": "3ef8eaca44cf",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-06.png": "8d921982a2c9",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-07.png": "82839fa4100e",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-08.png": "1b75ac608cce",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-09.png": "ecf45204b767",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-10.png": "435f8ed3f5c1",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-11.png": "caeadef2c1e2",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-12.png": "d4d584b725f3",
  "assets/sprites/costumes/bach-kim-chien-bao-128/right-13.png": "3111b81e0407",
  "assets/sprites/costumes/bach-kim-chien-bao-128/tay.png": "e117b14fc819",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-00.png": "a286c1707361",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-01.png": "92f51b9a2784",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-02.png": "b857f1c65588",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-03.png": "db51f44099f5",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-04.png": "36f70ea5b858",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-05.png": "84721ded3ca1",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-06.png": "14b4eaa607f0",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-07.png": "c904ef00a494",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-08.png": "fc8d56418759",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-09.png": "e179f8f0da9f",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-10.png": "a4f39f49c37d",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-11.png": "6a1b8a3186dc",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-12.png": "fcc043367f1d",
  "assets/sprites/costumes/bach-kim-chien-bao-128/up-13.png": "c5f650169b64",
  "assets/sprites/costumes/bach-kim-chien-bao-64/full-sheet.png": "125e8a24c68d",
  "assets/sprites/costumes/bach-kim-chien-bao-64/tay.png": "14b9d8dfdd7e",
  "assets/sprites/costumes/bach-kim-khong-vong-64/full-sheet.png": "0aff8bb1f8ff",
  "assets/sprites/costumes/bach-kim-khong-vong-64/tay.png": "4b60af4cb450",
  "assets/sprites/costumes/bach-uong-bang-y-64/full-sheet.png": "9d46d253f6a3",
  "assets/sprites/costumes/bach-uong-bang-y-64/tay.png": "8f76e467ca04",
  "assets/sprites/costumes/bach-y-64/full-sheet.png": "cd6f7be63751",
  "assets/sprites/costumes/bach-y-64/tay.png": "2673256c653f",
  "assets/sprites/costumes/bich-mi-linh-ton-64/full-sheet.png": "674c8988baf4",
  "assets/sprites/costumes/bich-mi-linh-ton-64/tay.png": "f4b5f1421452",
  "assets/sprites/costumes/chu-sa-y-64/full-sheet.png": "82c064081f18",
  "assets/sprites/costumes/chu-sa-y-64/tay.png": "27859606a1f4",
  "assets/sprites/costumes/dao-si-ao-xanh-64/full-sheet.png": "26eec9a82a80",
  "assets/sprites/costumes/dao-si-ao-xanh-64/tay.png": "ef03b9a449cb",
  "assets/sprites/costumes/dao-truong-toc-bac-64/full-sheet.png": "8bc1ebae80ab",
  "assets/sprites/costumes/dao-truong-toc-bac-64/tay.png": "88d703f92e3d",
  "assets/sprites/costumes/doc-tu-nam-64/full-sheet.png": "2fa74859cee8",
  "assets/sprites/costumes/doc-tu-nam-64/tay.png": "a8685429b5be",
  "assets/sprites/costumes/doc-tu-nu-64/full-sheet.png": "122f03ab8c1f",
  "assets/sprites/costumes/doc-tu-nu-64/tay.png": "4f0c0a98b1a8",
  "assets/sprites/costumes/hac-tu-kiem-tran-64/full-sheet.png": "97d4294fddcf",
  "assets/sprites/costumes/hac-tu-kiem-tran-64/tay.png": "55ba75d82125",
  "assets/sprites/costumes/hac-y-64/full-sheet.png": "27d69d5a2b58",
  "assets/sprites/costumes/hac-y-64/tay.png": "577ba8fd0424",
  "assets/sprites/costumes/hac-y-mach-bac-64/full-sheet.png": "c03bd8b8363f",
  "assets/sprites/costumes/hac-y-mach-bac-64/tay.png": "6f8fbfea5bf3",
  "assets/sprites/costumes/hao-nhien-nho-bao-64/full-sheet.png": "348e4715ffa7",
  "assets/sprites/costumes/hao-nhien-nho-bao-64/tay.png": "3827bdb64b1f",
  "assets/sprites/costumes/ho-ly-trang-hong-64/full-sheet.png": "9e02d89f6da6",
  "assets/sprites/costumes/ho-ly-trang-hong-64/tay.png": "1268fbc81956",
  "assets/sprites/costumes/hoa-lap-y-64/full-sheet.png": "e962e867f9ee",
  "assets/sprites/costumes/hoa-lap-y-64/tay.png": "cfbc78ac2040",
  "assets/sprites/costumes/huyet-ngoc-tu-y-64/full-sheet.png": "8cac13e6b9b3",
  "assets/sprites/costumes/huyet-ngoc-tu-y-64/tay.png": "ee4c6c4fcc9e",
  "assets/sprites/costumes/huyet-tu-dao-bao-64/full-sheet.png": "a4d26ea099d8",
  "assets/sprites/costumes/huyet-tu-dao-bao-64/tay.png": "a7e1b5b133e0",
  "assets/sprites/costumes/huyet-tu-nu-huyet-nguyet-64/full-sheet.png": "2105d6bc82c4",
  "assets/sprites/costumes/huyet-tu-nu-huyet-nguyet-64/tay.png": "169153e2f0e1",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/aura/down.png": "e3ba5e96dc09",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/aura/left.png": "7f6cf25fad00",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/aura/right.png": "a4e5e01faec8",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/aura/up.png": "1557e0fbe24e",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/body-sheet.png": "44472bfeca7f",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-00.png": "0bc29f801c8b",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-01.png": "b91f32df5e11",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-02.png": "71356bb23668",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-03.png": "9c8dda6c2ab1",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-04.png": "5a6ae1cbad51",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-05.png": "2aad3dc3f196",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-06.png": "539fb82571d4",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-07.png": "665ddd9be331",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-08.png": "ab16d31c4b8f",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-09.png": "3fffabaf82aa",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-10.png": "d10d54e85808",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-11.png": "7dcb5620e789",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-12.png": "467bae7ba75e",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/down-13.png": "ec3dd2d8e244",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/full-sheet.png": "fea883cd8661",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-00.png": "9afa1d02983a",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-01.png": "912a5035327a",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-02.png": "fd64fd5ead74",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-03.png": "094466446db1",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-04.png": "b55f14cba2d7",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-05.png": "48b07dc08249",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-06.png": "7de6a2b003b3",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-07.png": "84d3d83dbb8d",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-08.png": "75fa33147fad",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-09.png": "c89bd122797b",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-10.png": "da3760361649",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-11.png": "6c4b35bed7af",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-12.png": "0726fbcd393f",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/left-13.png": "b6136405c8e4",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-00.png": "f5b120c3b29e",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-01.png": "f427fb38a462",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-02.png": "20b435064663",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-03.png": "abe08aab5427",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-04.png": "626018a451b4",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-05.png": "183d62d5ea11",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-06.png": "a2ce72a0c18f",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-07.png": "729200f9fd2b",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-08.png": "826c4a3dd8e8",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-09.png": "61680ec59a03",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-10.png": "02ac611c98de",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-11.png": "961a5e0edef0",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-12.png": "41ea49a31cf2",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/right-13.png": "21762b812e50",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/tay.png": "4797f8f5de06",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-00.png": "0f5d0846819e",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-01.png": "19f1ac4ac86f",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-02.png": "d240929b4c5a",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-03.png": "5090403bafeb",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-04.png": "0f4a70fbbc7c",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-05.png": "091d1a89481e",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-06.png": "16879f5c4ad3",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-07.png": "7ddc8963e0df",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-08.png": "156453f47ed1",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-09.png": "34d361bc09a9",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-10.png": "ef7ba5bcef17",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-11.png": "488914658689",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-12.png": "e375c0c8563f",
  "assets/sprites/costumes/kiem-tran-toc-bac-128/up-13.png": "9c5a86c7b7de",
  "assets/sprites/costumes/kiem-tu-nam-thanh-tieu-64/full-sheet.png": "141f66874677",
  "assets/sprites/costumes/kiem-tu-nam-thanh-tieu-64/tay.png": "ffd6216e5343",
  "assets/sprites/costumes/kiem-tu-nu-nguyet-lam-64/full-sheet.png": "bf5d35153fa7",
  "assets/sprites/costumes/kiem-tu-nu-nguyet-lam-64/tay.png": "af9b704c80f3",
  "assets/sprites/costumes/kim-cang-the-bao-64/full-sheet.png": "a7b2bf966af0",
  "assets/sprites/costumes/kim-cang-the-bao-64/tay.png": "986789b71fa0",
  "assets/sprites/costumes/kim-truc-y-64/full-sheet.png": "e43c50304328",
  "assets/sprites/costumes/kim-truc-y-64/tay.png": "12fd4a8c2bd9",
  "assets/sprites/costumes/kim-van-dao-bao-64/full-sheet.png": "b4115b6b712f",
  "assets/sprites/costumes/kim-van-dao-bao-64/tay.png": "2a31da30683a",
  "assets/sprites/costumes/lung-ho-y-64/full-sheet.png": "dfc0edc023dd",
  "assets/sprites/costumes/lung-ho-y-64/tay.png": "1324854b1026",
  "assets/sprites/costumes/ly-hoa-y-64/full-sheet.png": "9d5dffe403c8",
  "assets/sprites/costumes/ly-hoa-y-64/tay.png": "b688a8629206",
  "assets/sprites/costumes/mai-ngung-y-64/full-sheet.png": "acaddec4352b",
  "assets/sprites/costumes/mai-ngung-y-64/tay.png": "632a88006368",
  "assets/sprites/costumes/mi-tu-diep-vu-64/full-sheet.png": "df0aa0d936e5",
  "assets/sprites/costumes/mi-tu-diep-vu-64/tay.png": "50c8f6c1bbe7",
  "assets/sprites/costumes/mi-tu-nam-huyen-diep-64/full-sheet.png": "9bb83dd42112",
  "assets/sprites/costumes/mi-tu-nam-huyen-diep-64/tay.png": "3de251cc7437",
  "assets/sprites/costumes/minh-chung-y-64/full-sheet.png": "58bfffc0d7b6",
  "assets/sprites/costumes/minh-chung-y-64/tay.png": "8bb13ff298f5",
  "assets/sprites/costumes/nam-do-den-64/full-sheet.png": "3521e35a358b",
  "assets/sprites/costumes/nam-do-den-64/tay.png": "516e1909f603",
  "assets/sprites/costumes/nam-luyen-khi-bach-y-64/full-sheet.png": "21ce8c98cfa4",
  "assets/sprites/costumes/nam-luyen-khi-bach-y-64/tay.png": "d876fa54965f",
  "assets/sprites/costumes/nam-luyen-khi-hoang-lam-64/full-sheet.png": "d63936bf5dfe",
  "assets/sprites/costumes/nam-luyen-khi-hoang-lam-64/tay.png": "2edaee1fd7f1",
  "assets/sprites/costumes/nam-luyen-khi-huyet-anh-64/full-sheet.png": "aa0124afd4eb",
  "assets/sprites/costumes/nam-luyen-khi-huyet-anh-64/tay.png": "0ab2aa321876",
  "assets/sprites/costumes/nam-luyen-khi-thach-phong-64/full-sheet.png": "8618cc6ced76",
  "assets/sprites/costumes/nam-luyen-khi-thach-phong-64/tay.png": "dcfd91c183da",
  "assets/sprites/costumes/nam-luyen-khi-thanh-lam-64/full-sheet.png": "53b83202b826",
  "assets/sprites/costumes/nam-luyen-khi-thanh-lam-64/tay.png": "2b01cbb405ac",
  "assets/sprites/costumes/nam-luyen-khi-thanh-van-64/full-sheet.png": "bfd209fa2524",
  "assets/sprites/costumes/nam-luyen-khi-thanh-van-64/tay.png": "fa99ed38b269",
  "assets/sprites/costumes/nam-luyen-khi-tram-sa-64/full-sheet.png": "3ba8d622aaa8",
  "assets/sprites/costumes/nam-luyen-khi-tram-sa-64/tay.png": "168c58560405",
  "assets/sprites/costumes/nam-luyen-khi-tu-quang-64/full-sheet.png": "82cae2f39013",
  "assets/sprites/costumes/nam-luyen-khi-tu-quang-64/tay.png": "fbbc19bf2f12",
  "assets/sprites/costumes/nam-tan-tu-truc-co-mac-van-64/full-sheet.png": "9232b433e505",
  "assets/sprites/costumes/nam-tan-tu-truc-co-mac-van-64/tay.png": "e06b0568383b",
  "assets/sprites/costumes/ngan-ho-y-64/full-sheet.png": "92c73a62f1d7",
  "assets/sprites/costumes/ngan-ho-y-64/tay.png": "fa7a36843fbe",
  "assets/sprites/costumes/nho-tu-nu-thanh-truc-64/full-sheet.png": "442d4661f6f6",
  "assets/sprites/costumes/nho-tu-nu-thanh-truc-64/tay.png": "59cee867f3db",
  "assets/sprites/costumes/nu-ao-quay-den-64/full-sheet.png": "ebe95b2e461f",
  "assets/sprites/costumes/nu-ao-quay-den-64/tay.png": "1946aa71242e",
  "assets/sprites/costumes/nu-bach-tu-64/full-sheet.png": "c09fb6874882",
  "assets/sprites/costumes/nu-bach-tu-64/tay.png": "c7d85b4bb07c",
  "assets/sprites/costumes/nu-luyen-khi-hac-y-64/full-sheet.png": "887bfd55af5e",
  "assets/sprites/costumes/nu-luyen-khi-hac-y-64/tay.png": "bff1f1226899",
  "assets/sprites/costumes/nu-luyen-khi-thanh-y-64/full-sheet.png": "238d8a5ff08b",
  "assets/sprites/costumes/nu-luyen-khi-thanh-y-64/tay.png": "c74535155f13",
  "assets/sprites/costumes/nu-luyen-khi-y-nu-64/full-sheet.png": "2bb6ab70bae3",
  "assets/sprites/costumes/nu-luyen-khi-y-nu-64/tay.png": "157f9f56c2ae",
  "assets/sprites/costumes/nu-luyen-khi-y-nu-kem-reu-64/full-sheet.png": "1d622f941f3a",
  "assets/sprites/costumes/nu-luyen-khi-y-nu-kem-reu-64/tay.png": "b1367844c0c0",
  "assets/sprites/costumes/nu-luyen-khi-y-nu-vang-cam-64/full-sheet.png": "cd78bb3e893d",
  "assets/sprites/costumes/nu-luyen-khi-y-nu-vang-cam-64/tay.png": "86b78a8aedc4",
  "assets/sprites/costumes/nu-luyen-khi-y-nu-xanh-ngoc-64/full-sheet.png": "acb14b1ef371",
  "assets/sprites/costumes/nu-luyen-khi-y-nu-xanh-ngoc-64/tay.png": "d6b88bb2bfea",
  "assets/sprites/costumes/nu-sung-hoa-do-64/full-sheet.png": "002390c093cc",
  "assets/sprites/costumes/nu-sung-hoa-do-64/tay.png": "f268624651c2",
  "assets/sprites/costumes/nu-thanh-ngoc-64/full-sheet.png": "2bc43dc4c158",
  "assets/sprites/costumes/nu-thanh-ngoc-64/tay.png": "7d14b10561c5",
  "assets/sprites/costumes/nu-tim-den-64/full-sheet.png": "0e511be78a5b",
  "assets/sprites/costumes/nu-tim-den-64/tay.png": "ac5613d9300a",
  "assets/sprites/costumes/phai-linh-y-64/full-sheet.png": "5cd818b5e03b",
  "assets/sprites/costumes/phai-linh-y-64/tay.png": "c5cb1b3c03c3",
  "assets/sprites/costumes/quan-dui-den-64/full-sheet.png": "d0921c1cd53f",
  "assets/sprites/costumes/quan-dui-den-64/tay.png": "af3cac0a8c0a",
  "assets/sprites/costumes/quan-vu-y-64/full-sheet.png": "77c2f6f3a8f0",
  "assets/sprites/costumes/quan-vu-y-64/tay.png": "d86fc18bb964",
  "assets/sprites/costumes/quy-tu-nam-u-minh-64/full-sheet.png": "c12ea6b9c920",
  "assets/sprites/costumes/quy-tu-nam-u-minh-64/tay.png": "f195139c6827",
  "assets/sprites/costumes/quy-tu-nu-u-hon-64/full-sheet.png": "268b7de950a7",
  "assets/sprites/costumes/quy-tu-nu-u-hon-64/tay.png": "597ff74f5855",
  "assets/sprites/costumes/rau-trang-lao-to-64/full-sheet.png": "cb6ae2cc055b",
  "assets/sprites/costumes/rau-trang-lao-to-64/tay.png": "baa25ebf063b",
  "assets/sprites/costumes/tan-moc-y-64/full-sheet.png": "8eba2b698a97",
  "assets/sprites/costumes/tan-moc-y-64/tay.png": "00962c4d0dc8",
  "assets/sprites/costumes/than-su-phap-bao-64/full-sheet.png": "91acdff24bbd",
  "assets/sprites/costumes/than-su-phap-bao-64/tay.png": "50d97cc6ed8c",
  "assets/sprites/costumes/thanh-lam-y-64/full-sheet.png": "f6149ae2717c",
  "assets/sprites/costumes/thanh-lam-y-64/tay.png": "fe3d11bf0b51",
  "assets/sprites/costumes/thap-lang-y-64/full-sheet.png": "1ad7b6ca82b2",
  "assets/sprites/costumes/thap-lang-y-64/tay.png": "accde3d883d4",
  "assets/sprites/costumes/the-tu-nam-64/full-sheet.png": "075b05dd02e5",
  "assets/sprites/costumes/the-tu-nam-64/tay.png": "8dafc6172f93",
  "assets/sprites/costumes/the-tu-nu-kim-cang-64/full-sheet.png": "2fccc9e71537",
  "assets/sprites/costumes/the-tu-nu-kim-cang-64/tay.png": "3bda1c534d9e",
  "assets/sprites/costumes/the-tu-nu-toc-dai-64/full-sheet.png": "378db4c2b9f5",
  "assets/sprites/costumes/the-tu-nu-toc-dai-64/tay.png": "1c55d0ba66b8",
  "assets/sprites/costumes/tieu-bach-y-64/full-sheet.png": "540123d4d768",
  "assets/sprites/costumes/tieu-bach-y-64/tay.png": "6c64b8fb7356",
  "assets/sprites/costumes/tieu-truc-y-64/full-sheet.png": "928cd3ef9598",
  "assets/sprites/costumes/tieu-truc-y-64/tay.png": "aa35730249d8",
  "assets/sprites/costumes/toc-truong-hoa-vu-64/full-sheet.png": "aa85425b648d",
  "assets/sprites/costumes/toc-truong-hoa-vu-64/tay.png": "9875ab60e83c",
  "assets/sprites/costumes/toc-truong-lam-vu-64/full-sheet.png": "4e517aea393c",
  "assets/sprites/costumes/toc-truong-lam-vu-64/tay.png": "dccc8b7b6dc8",
  "assets/sprites/costumes/toc-truong-thach-vu-64/full-sheet.png": "c5b326f895f8",
  "assets/sprites/costumes/toc-truong-thach-vu-64/tay.png": "88703df1fbaa",
  "assets/sprites/costumes/truc-co-bach-kim-64/full-sheet.png": "54ea40afa9dd",
  "assets/sprites/costumes/truc-co-bach-kim-64/tay.png": "034e7cf8cfc0",
  "assets/sprites/costumes/tu-lam-thien-y-64/full-sheet.png": "3ff393409f9d",
  "assets/sprites/costumes/tu-lam-thien-y-64/tay.png": "5312d73167de",
  "assets/sprites/costumes/tu-si-thuong-co-64/full-sheet.png": "9699d4c20ddd",
  "assets/sprites/costumes/tu-si-thuong-co-64/tay.png": "c77d1c889d92",
  "assets/sprites/costumes/tu-van-dao-bao-64/full-sheet.png": "11d96b586ddb",
  "assets/sprites/costumes/tu-van-dao-bao-64/tay.png": "2a2f86156487",
  "assets/sprites/costumes/vuong-lam-hac-bao-64/full-sheet.png": "5cfff4312db7",
  "assets/sprites/costumes/vuong-lam-hac-bao-64/tay.png": "ad295f055bea",
  "assets/sprites/costumes/vuong-lap-y-64/full-sheet.png": "4788c4b0a461",
  "assets/sprites/costumes/vuong-lap-y-64/tay.png": "3f2b6e778828",
  "assets/sprites/costumes/xich-viem-y-64/full-sheet.png": "730939de3d64",
  "assets/sprites/costumes/xich-viem-y-64/tay.png": "4afce50bd982",
  "assets/sprites/fish/avatar_309.png": "c2bc371e51cf",
  "assets/sprites/fish/avatar_314.png": "3d25eb15e095",
  "assets/sprites/fish/avatar_315.png": "bbfc3ac27c67",
  "assets/sprites/fish/avatar_316.png": "eecb254337de",
  "assets/sprites/fish/avatar_329.png": "c3d8e79dae8b",
  "assets/sprites/fish/avatar_330.png": "5509527f4df1",
  "assets/sprites/fx/am_hon.png": "850f7a984ea8",
  "assets/sprites/fx/anh_ky_phu_qibing.png": "890fbad0a2ac",
  "assets/sprites/fx/anh_ky_phu_qibing2.png": "cbcf9f100bc3",
  "assets/sprites/fx/anh_ky_phu_tuowei.png": "df343bdbf2a4",
  "assets/sprites/fx/anh_ky_pixel.png": "ad16f0042a23",
  "assets/sprites/fx/bach-quy/demon-six-poses.png": "993634568c8c",
  "assets/sprites/fx/bang_kiem_luan_bf.png": "545e793078b6",
  "assets/sprites/fx/bang_kiem_luan_jz.png": "e6f95502b0cb",
  "assets/sprites/fx/bang_kiem_luan_sword.png": "721eb3395714",
  "assets/sprites/fx/bang_kiem_tran.png": "39d2d5d166f7",
  "assets/sprites/fx/bang_kiem_tran_add.png": "d1d8cfcf95ed",
  "assets/sprites/fx/bich_nguc_ta_dao_giang.png": "05f8f3b9127e",
  "assets/sprites/fx/cat_tuong.png": "3faa7d7b594e",
  "assets/sprites/fx/cat_tuong_add.png": "a47d5583ed16",
  "assets/sprites/fx/cuu_u_no.png": "c91ca240a729",
  "assets/sprites/fx/cuu_u_no_add.png": "1a50dae24871",
  "assets/sprites/fx/cuu_u_set.png": "75f7e46bf4fa",
  "assets/sprites/fx/cuu_u_set_add.png": "18245c75d973",
  "assets/sprites/fx/cuu_u_thich.png": "53a581d95ee5",
  "assets/sprites/fx/cuu_u_thich_add.png": "b6de117b0e2a",
  "assets/sprites/fx/cuu_u_trang.png": "5161aa97aa6e",
  "assets/sprites/fx/cuu_u_xoay.png": "01fa6112ea0b",
  "assets/sprites/fx/dao_gia_can.png": "c1456d6b9b6b",
  "assets/sprites/fx/dao_gia_can_add.png": "2d9e2b40e8ff",
  "assets/sprites/fx/dao_gia_khon.png": "65fb9b0d70f9",
  "assets/sprites/fx/dao_gia_khon_add.png": "f8c755fec804",
  "assets/sprites/fx/dao_gia_que.png": "fec156e536b7",
  "assets/sprites/fx/dao_gia_van.png": "cdc93e25c226",
  "assets/sprites/fx/doan-truong-doc-trach-claws-v2.png": "3b1d814217ec",
  "assets/sprites/fx/effect_skill1_jian.png": "196e3ea32861",
  "assets/sprites/fx/effect_skill1_jianzhen.png": "98dcfb01a716",
  "assets/sprites/fx/giao_long_body.png": "4908bb17ac8b",
  "assets/sprites/fx/giao_long_head.png": "a383b6f2942d",
  "assets/sprites/fx/giao_long_head_back.png": "0c8e0937f64a",
  "assets/sprites/fx/giao_long_head_front.png": "e45746feb605",
  "assets/sprites/fx/hac_vu.png": "704c24a3f9e9",
  "assets/sprites/fx/hoa_kim_thuong_attack_ci.png": "5e13357e7976",
  "assets/sprites/fx/hoa_kim_thuong_attack_quan.png": "4ea820394616",
  "assets/sprites/fx/hoang_loi_long_vu.png": "adb26ad6a098",
  "assets/sprites/fx/huyet_buc_chuong.png": "93a4489df8f2",
  "assets/sprites/fx/huyet_co_animated.png": "41a58e5fcbae",
  "assets/sprites/fx/huyet_co_pixel.png": "e2dc993307f8",
  "assets/sprites/fx/huyet_hon.png": "4901bf9c2760",
  "assets/sprites/fx/huyet_kiem_blue.png": "bd4e8c2a9a58",
  "assets/sprites/fx/huyet_kiem_purple.png": "1cccde39b897",
  "assets/sprites/fx/huyet_kiem_red.png": "1517a959c66f",
  "assets/sprites/fx/huyet_liem_tram.png": "759f36c153db",
  "assets/sprites/fx/huyet_liem_tram_add.png": "ad774297c17c",
  "assets/sprites/fx/huyet_ma_liem_daoguang.png": "97d0461a9cac",
  "assets/sprites/fx/huyet_ma_liem_fore.png": "84e9885e8cb3",
  "assets/sprites/fx/huyet_nguyet.png": "8a9f7d847872",
  "assets/sprites/fx/kiem_linh.png": "825c7053c51a",
  "assets/sprites/fx/kim_long_phap_tuong_dragons.png": "f241cd680dac",
  "assets/sprites/fx/kim_long_phap_tuong_guardian.png": "7f7b5265ddc0",
  "assets/sprites/fx/kim_long_phu.png": "b115c85f4bfc",
  "assets/sprites/fx/kim_long_phu_add.png": "8b4833daf698",
  "assets/sprites/fx/kim_o_phu.png": "83f48433cf7e",
  "assets/sprites/fx/kim_o_phu_add.png": "eb84d6d9b858",
  "assets/sprites/fx/kim_quang_cu_kiem.png": "d0cc7d38100b",
  "assets/sprites/fx/kim_quang_no_add.png": "904ab12d9bd2",
  "assets/sprites/fx/kim_quang_tran_add.png": "dd33bcc4a924",
  "assets/sprites/fx/kim_thuong_giang_the.png": "5ff36810d13c",
  "assets/sprites/fx/kim_thuong_giang_the_add.png": "e66ae5b2f6ea",
  "assets/sprites/fx/linh-ho-bao-kich/00000.png": "62b8fec45943",
  "assets/sprites/fx/linh-ho-bao-kich/00001.png": "1b18e20c6c58",
  "assets/sprites/fx/linh-ho-bao-kich/00002.png": "586dd3c03703",
  "assets/sprites/fx/linh-ho-bao-kich/00003.png": "78bf1b02bd7a",
  "assets/sprites/fx/linh-ho-bao-kich/00004.png": "0d572a373f69",
  "assets/sprites/fx/linh-ho-bao-kich/00005.png": "814c8e510a5e",
  "assets/sprites/fx/linh-ho-bao-kich/00006.png": "1e00f11ea911",
  "assets/sprites/fx/linh-ho-bao-kich/00007.png": "ecfb08f8851d",
  "assets/sprites/fx/loan_loi_bao_add.png": "fffd6f78575b",
  "assets/sprites/fx/loan_loi_hoa_tran.png": "6ad956ef7a57",
  "assets/sprites/fx/loan_loi_hoa_tran_add.png": "750e5b14e65a",
  "assets/sprites/fx/loi_dong.png": "056bcb1c37d0",
  "assets/sprites/fx/loi_nhap_nhay_114.png": "3bccb86bf875",
  "assets/sprites/fx/loi_si_dieu_side_wing.png": "15af3ba3b861",
  "assets/sprites/fx/loi_si_dieu_wings.png": "2c5a9820fa99",
  "assets/sprites/fx/loi_thuong_quan_dia_no_add.png": "da453f3ccc05",
  "assets/sprites/fx/loi_thuong_quan_dia_nut_add.png": "d5d02bcdbfcb",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Bullet_01.png": "f9a8a84b617f",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Bullet_02.png": "0760f4adc244",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Bullet_03.png": "ab086195dae8",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Bullet_04.png": "fa3efe007686",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_01.png": "eaa2914b21e0",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_02.png": "cd1c6d393f70",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_03.png": "52e6f87766ed",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_04.png": "c88053351722",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_05.png": "77f5281e8a45",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_06.png": "d2550dd593d9",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_07.png": "cda097a0b5bf",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_08.png": "c480c8a0369b",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_09.png": "1b01f54c342c",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_10.png": "e9fca29cf4dc",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_11.png": "6281f02e6977",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_12.png": "09c99d243423",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_13.png": "ba2476d2bcfb",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_14.png": "3ac508497603",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_15.png": "1bb88ffe0cac",
  "assets/sprites/fx/long-luu-tinh/FX_Skill_Hit_16.png": "d98848f85a55",
  "assets/sprites/fx/long-viem-cao/00000.png": "64603c47c218",
  "assets/sprites/fx/long-viem-cao/00001.png": "ca25b5f73b59",
  "assets/sprites/fx/long-viem-cao/00002.png": "c391d54077c9",
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0000.png": "2566010e2180",
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0001.png": "c806078b224a",
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0002.png": "f113c87b7ab1",
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0003.png": "b57883e6a443",
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0004.png": "e13fd4fb07d7",
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0005.png": "bf6548d498cd",
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0006.png": "830ed1fb4398",
  "assets/sprites/fx/luc_tinh_kiem/huxianb_0007.png": "6911434d8e98",
  "assets/sprites/fx/luc_tinh_kiem/lizi01.png": "dd3521da75c3",
  "assets/sprites/fx/luc_tinh_kiem/lizi02.png": "406aa485493e",
  "assets/sprites/fx/luc_tinh_kiem/lizi03.png": "687ffb5426df",
  "assets/sprites/fx/luc_tinh_kiem/lizi04.png": "460373184940",
  "assets/sprites/fx/luc_tinh_kiem/lizi05.png": "d5a82c72a242",
  "assets/sprites/fx/luc_tinh_kiem/lizi06.png": "9795c6932a3b",
  "assets/sprites/fx/luc_tinh_kiem/lizi07.png": "ae7965e90dcd",
  "assets/sprites/fx/luc_tinh_kiem/xiaosan01.png": "38b346dec8f2",
  "assets/sprites/fx/luc_tinh_kiem/xiaosan02.png": "60da3e440817",
  "assets/sprites/fx/luc_tinh_kiem/xiaosan03.png": "8cc56994ed3a",
  "assets/sprites/fx/luc_tinh_kiem/xiaosan04.png": "50b6c430a88f",
  "assets/sprites/fx/ma_bao_an.png": "4ac3944faf6d",
  "assets/sprites/fx/ma_bao_an_add.png": "58945f5ebf5f",
  "assets/sprites/fx/ma_chuong.png": "4976e88ccabb",
  "assets/sprites/fx/ma_chuong_add.png": "a26f36606e3a",
  "assets/sprites/fx/ma_hon_phe/gt_01.png": "bb27a5f45cab",
  "assets/sprites/fx/ma_hon_phe/gt_03.png": "08670094a054",
  "assets/sprites/fx/ma_hon_phe/gt_05.png": "e86d92beb310",
  "assets/sprites/fx/ma_hon_phe/gt_07.png": "e0360fce4795",
  "assets/sprites/fx/ma_hon_phe/gt_09.png": "e7944b605816",
  "assets/sprites/fx/ma_hon_phe/gt_11.png": "743a8ef8df0d",
  "assets/sprites/fx/ma_trao.png": "5bbd39c5d694",
  "assets/sprites/fx/ma_tri_mac_son_ha.png": "90cd31efb5f1",
  "assets/sprites/fx/ngu_loi_thuong_vu_no_add.png": "add44cd5e84e",
  "assets/sprites/fx/ngu_loi_thuong_vu_nut_add.png": "08190133d31d",
  "assets/sprites/fx/nguyet_anh_kiem.png": "aa28926a91aa",
  "assets/sprites/fx/nguyet_quang.png": "7ab669cd8afa",
  "assets/sprites/fx/no_lua.png": "9e77fb7f8df9",
  "assets/sprites/fx/phat_song_chuong.png": "28b61f96fed8",
  "assets/sprites/fx/phi_dao_xuyen.png": "94183b5e9e26",
  "assets/sprites/fx/phi_long.png": "174c11e5c132",
  "assets/sprites/fx/phi_long_sword.png": "f41472b724ad",
  "assets/sprites/fx/phong_doc/frame_4136.png": "ecf427a4676f",
  "assets/sprites/fx/phong_doc/frame_4137.png": "814a3687d806",
  "assets/sprites/fx/phong_doc/frame_4138.png": "6e6487d67b82",
  "assets/sprites/fx/phong_doc/frame_4139.png": "44c744d6a0bc",
  "assets/sprites/fx/phong_doc/frame_4140.png": "096f7523f4e2",
  "assets/sprites/fx/phong_doc/frame_4141.png": "e870230fb1e2",
  "assets/sprites/fx/phong_song_si_tiem_than_128x64.png": "1ca30c8993dd",
  "assets/sprites/fx/quy-mon/demon-jaw.png": "a892db50f12a",
  "assets/sprites/fx/quy-mon/demon-upper.png": "c9cbe10e0804",
  "assets/sprites/fx/quy-mon/gate.png": "2fb5b70c1063",
  "assets/sprites/fx/quy_an.png": "f91fd91e3b5b",
  "assets/sprites/fx/sao_ngoc_luu_burst_add.png": "c73fc8bcf8ff",
  "assets/sprites/fx/sao_ngoc_luu_streak_add.png": "cf0be784abcd",
  "assets/sprites/fx/than_chuong.png": "a08818e61d18",
  "assets/sprites/fx/than_chuong_add.png": "65726757ceab",
  "assets/sprites/fx/thanh-lan-doc-mang-back-v2.png": "5a45e7161468",
  "assets/sprites/fx/thanh-lan-doc-mang-body-v2.png": "164ba0b21f6d",
  "assets/sprites/fx/thanh-lan-doc-mang-front-v2.png": "c44e976c2f28",
  "assets/sprites/fx/thanh-lan-doc-mang-v2.png": "ef5c07f58678",
  "assets/sprites/fx/thanh_bang_kiem_tru.png": "65818936349c",
  "assets/sprites/fx/thanh_bang_kiem_tru_add.png": "7000b337b77c",
  "assets/sprites/fx/thanh_lam_kiem_tru.png": "efd17c902768",
  "assets/sprites/fx/thanh_tieu.png": "4f1bd61d1779",
  "assets/sprites/fx/thao_duoc.png": "1fd68bd54194",
  "assets/sprites/fx/thao_duoc_add.png": "34b1d6da039f",
  "assets/sprites/fx/thien_kiem.png": "6faef5db1486",
  "assets/sprites/fx/tien_vu.png": "eb147c56c9e0",
  "assets/sprites/fx/tien_vu_add.png": "1a2763bac346",
  "assets/sprites/fx/tram_ma.png": "82b69c892459",
  "assets/sprites/fx/tram_ma_add.png": "1c8929b78576",
  "assets/sprites/fx/trim/bang_kiem_tran.png": "589f2c586530",
  "assets/sprites/fx/trim/bang_kiem_tran_add.png": "a5fc1894f8cf",
  "assets/sprites/fx/trim/cat_tuong.png": "7c09c5f7a733",
  "assets/sprites/fx/trim/cat_tuong_add.png": "4e64a7c0c008",
  "assets/sprites/fx/trim/kim_long_phu.png": "02da6290c363",
  "assets/sprites/fx/trim/kim_long_phu_add.png": "0bdf635fe956",
  "assets/sprites/fx/trim/kim_o_phu.png": "dadcc3272758",
  "assets/sprites/fx/trim/kim_o_phu_add.png": "3e42c505ee1e",
  "assets/sprites/fx/trim/ma_bao_an.png": "c3d47030472f",
  "assets/sprites/fx/trim/ma_bao_an_add.png": "8994e3fc326e",
  "assets/sprites/fx/trim/thanh_bang_kiem_tru.png": "b0104b044bdf",
  "assets/sprites/fx/trim/thanh_bang_kiem_tru_add.png": "dbf776815b9a",
  "assets/sprites/fx/trim/thao_duoc.png": "ba2f59542918",
  "assets/sprites/fx/trim/thao_duoc_add.png": "4e81421450ad",
  "assets/sprites/fx/trim/tien_vu.png": "7cf2dffa3437",
  "assets/sprites/fx/trim/tien_vu_add.png": "6ac0a8932c14",
  "assets/sprites/fx/trim/tram_ma.png": "bd5cb717108c",
  "assets/sprites/fx/trim/tram_ma_add.png": "c12cb0d61dcd",
  "assets/sprites/fx/truc_con_action2.png": "9f4dc3c6e40a",
  "assets/sprites/fx/truc_con_action2_add.png": "694bf40d0fc1",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Bullet_01.png": "adcb3e3d311c",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Bullet_02.png": "120fcc46defe",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Bullet_03.png": "62f7dd7ee9e4",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Bullet_04.png": "21b4caa95511",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_01.png": "a35a050524e8",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_02.png": "69e33253acb6",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_03.png": "1b204b330113",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_04.png": "45ce1422701a",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_05.png": "e288841a10ca",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_06.png": "58940ad22a10",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_07.png": "29b9148d1e4f",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_08.png": "d15279fa87df",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_09.png": "b9273bdca8a8",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_10.png": "352fc7d08d0a",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_11.png": "faee63d9d3ab",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_12.png": "275b950680df",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_13.png": "22128b12c932",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_14.png": "ed422529d789",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_15.png": "4415804b5037",
  "assets/sprites/fx/tu-dien-thieu-thien/FX_Skill_Hit_16.png": "4c9c1bf1fd5e",
  "assets/sprites/fx/tu_tuong_hoa_add.png": "2102616fdd83",
  "assets/sprites/fx/tu_tuong_kim_add.png": "d009a8af0625",
  "assets/sprites/fx/tu_tuong_moc_add.png": "da902a278239",
  "assets/sprites/fx/tu_tuong_nhan_add.png": "021086187601",
  "assets/sprites/fx/tu_tuong_skill3_add.png": "56c8818b0534",
  "assets/sprites/fx/tu_tuong_skill4_add.png": "5d32dc6c048b",
  "assets/sprites/fx/tu_tuong_thuy_add.png": "554ccd380f53",
  "assets/sprites/fx/tu_van_phien_ma_khi.png": "eb4905af9e22",
  "assets/sprites/fx/van_can_con.png": "64da8b9bccac",
  "assets/sprites/fx/xich_chan.png": "7281ab81663d",
  "assets/sprites/fx/xich_long_phun_lua.png": "c65c5a3e69e3",
  "assets/sprites/fx/xich_long_v2_phun_lua.png": "dd4c33140b7b",
  "assets/sprites/linh_sung/bich_vu.png": "e7430f9b042e",
  "assets/sprites/linh_sung/canh_kim.png": "f8d7db5c2bda",
  "assets/sprites/linh_sung/cuu_duong.png": "e88ce85fe3d0",
  "assets/sprites/linh_sung/de_hon_thu.png": "79dede38b899",
  "assets/sprites/linh_sung/hac_bao.png": "f4e8f6112518",
  "assets/sprites/linh_sung/hoang_nham.png": "721e16b8516b",
  "assets/sprites/linh_sung/huyen_thiet.png": "6ef8edf50a09",
  "assets/sprites/linh_sung/loi_van.png": "bb0da9aea7f7",
  "assets/sprites/linh_sung/so_loan.png": "b75c16326407",
  "assets/sprites/linh_sung/thach_boi.png": "7b2bf752131e",
  "assets/sprites/linh_sung/thien_anh.png": "b65bf3d92028",
  "assets/sprites/linh_sung/thien_hoa.png": "6fd3bfa7cd14",
  "assets/sprites/linh_sung/thien_loi.png": "3d4a7aaacee0",
  "assets/sprites/linh_sung/thien_vu.png": "835d8171dd4e",
  "assets/sprites/linh_sung/thiet_tich.png": "4d847666a9e6",
  "assets/sprites/linh_sung/tran_nhac.png": "71cf9924ab2d",
  "assets/sprites/linh_sung/tu_dien.png": "c5c964785b53",
  "assets/sprites/linh_sung/u_phong.png": "f193802a656d",
  "assets/sprites/linh_sung/vfx_bach_ho_tram.png": "4adf557995e1",
  "assets/sprites/linh_sung/vfx_canh_kim_liet_dia.png": "b692db442605",
  "assets/sprites/linh_sung/vfx_cuu_thien_cuong_phong.png": "04446d8f310b",
  "assets/sprites/linh_sung/vfx_cuu_tieu_loi_phat.png": "54d8e2cc7868",
  "assets/sprites/linh_sung/vfx_dia_mach_chan.png": "0650315853bf",
  "assets/sprites/linh_sung/vfx_dia_tru.png": "6633e96a2525",
  "assets/sprites/linh_sung/vfx_hit_ma_khi.png": "e4417ab53fe1",
  "assets/sprites/linh_sung/vfx_hoi_loan_vu.png": "f5330837fda7",
  "assets/sprites/linh_sung/vfx_huyen_thiet_trao.png": "0d00e05e8f9a",
  "assets/sprites/linh_sung/vfx_kim_giap_ho_than.png": "97ebc5c90fc9",
  "assets/sprites/linh_sung/vfx_kim_o.png": "ab6c4a948ceb",
  "assets/sprites/linh_sung/vfx_lang_khong_phi_kich.png": "405e8489063b",
  "assets/sprites/linh_sung/vfx_liet_diem.png": "b38bb71809d9",
  "assets/sprites/linh_sung/vfx_linh_vu_phi_nhan.png": "9cc3ec2c8c02",
  "assets/sprites/linh_sung/vfx_loan_minh_cuu_thien.png": "3922aa106eaf",
  "assets/sprites/linh_sung/vfx_loi_thiet_tien.png": "b3f1e9dac085",
  "assets/sprites/linh_sung/vfx_loi_tri_ba.png": "0edcecbc70a2",
  "assets/sprites/linh_sung/vfx_nham_giap.png": "247db3005df0",
  "assets/sprites/linh_sung/vfx_phong_nhan_tram.png": "82a7945b8965",
  "assets/sprites/linh_sung/vfx_tan_vu_quyet.png": "27ab300ece4c",
  "assets/sprites/linh_sung/vfx_thach_nha.png": "82dfe1ee5126",
  "assets/sprites/linh_sung/vfx_thanh_vu_tien.png": "c8ecdd3315fc",
  "assets/sprites/linh_sung/vfx_thien_duc_tuyet_tram.png": "9e951cb960a0",
  "assets/sprites/linh_sung/vfx_thien_hoa_lien.png": "c4020b2cb9bc",
  "assets/sprites/linh_sung/vfx_thien_loi_co.png": "db4f4fb81782",
  "assets/sprites/linh_sung/vfx_thien_van.png": "fdd15393ec97",
  "assets/sprites/linh_sung/vfx_thien_vu_lac.png": "9f5d218d100f",
  "assets/sprites/linh_sung/vfx_thiet_am_ho_khieu.png": "72fd2eb488b8",
  "assets/sprites/linh_sung/vfx_tran_nhac_an.png": "fc508a113e7c",
  "assets/sprites/linh_sung/vfx_tu_loi_chau.png": "39ec2deb1164",
  "assets/sprites/linh_sung/vfx_xich_hoa_chau.png": "c7606eed8c86",
  "assets/sprites/linh_sung/xich_diem.png": "cffc5b93946b",
  "assets/sprites/mob/bach_ho_tuyet.png": "e7077799f0e0",
  "assets/sprites/mob/bach_ho_tuyet_boss_v2.png": "d9b0f2eb2131",
  "assets/sprites/mob/chick_yellow.png": "07239f905b94",
  "assets/sprites/mob/chicken_brown.png": "c4f5f10ab665",
  "assets/sprites/mob/chicken_eggs.png": "06a1af34d4ec",
  "assets/sprites/mob/chicken_nest.png": "bf79a09679d9",
  "assets/sprites/mob/chicken_white.png": "e52555c9216f",
  "assets/sprites/mob/cho_lang.png": "2249c70e3977",
  "assets/sprites/mob/doc_dang_yeu.png": "aaae7e5da535",
  "assets/sprites/mob/duoc_linh_thu.png": "dadeb71ffdfb",
  "assets/sprites/mob/horse.png": "7a111033ebed",
  "assets/sprites/mob/htd_loi_thu.png": "579e0f655655",
  "assets/sprites/mob/khoi_loi_bich_moc.png": "3945f779be2e",
  "assets/sprites/mob/khoi_loi_huyen_thiet.png": "340a6123c4a5",
  "assets/sprites/mob/khoi_loi_yeu_cot.png": "7946fc5ba3d7",
  "assets/sprites/mob/linh_ho_tran_son.png": "40d77236daf3",
  "assets/sprites/mob/ll_huyet_nguyet_ung.png": "9be88f483ffe",
  "assets/sprites/mob/lu_long_tich.png": "89286bd106d5",
  "assets/sprites/mob/ngan_mao_hong.png": "fcb80021e942",
  "assets/sprites/mob/ngan_mao_hong_v2.png": "4d49d4126287",
  "assets/sprites/mob/nhen_bach_ngoc.png": "2e157de87e61",
  "assets/sprites/mob/nhen_ngoc_con.png": "a323aff20e3a",
  "assets/sprites/mob/pd_lon_rung.png": "bc9847c80d18",
  "assets/sprites/mob/pd_lon_rung_dau_dan.png": "b8b705bcb3d5",
  "assets/sprites/mob/pd_lon_rung_hac.png": "bf5715cfe044",
  "assets/sprites/mob/sau_truc.png": "1d79852fa8ff",
  "assets/sprites/mob/son_chuot.png": "37d6d762d901",
  "assets/sprites/mob/song_duc_ma_bao.png": "8c7508470b40",
  "assets/sprites/mob/thach_giap_yeu.png": "1496f5a75b55",
  "assets/sprites/mob/thach_mach_vuong.png": "cbe9b25ebd4e",
  "assets/sprites/mob/thach_quy.png": "e2012b23232c",
  "assets/sprites/mob/thach_quy_bd.png": "e373167f9cb8",
  "assets/sprites/mob/thach_than.png": "68a68c13d0f6",
  "assets/sprites/mob/than_thu_xich_long.png": "2f4485785b5d",
  "assets/sprites/mob/than_thu_xich_long_v2.png": "1574558d3924",
  "assets/sprites/mob/thi_khoi_bach.png": "a39d4956cb00",
  "assets/sprites/mob/thi_khoi_dong.png": "f6034949e42b",
  "assets/sprites/mob/thi_khoi_thanh.png": "cc5913826c37",
  "assets/sprites/mob/u_minh_cu_mang.png": "d9d981b0382d",
  "assets/sprites/mob/vc_ha_giai.png": "9fc84ec11dc7",
  "assets/sprites/mob/vc_thuy_xa.png": "099b3e6d3d39",
  "assets/sprites/mob/vc_thuy_yeu.png": "c6f7461df5c8",
  "assets/sprites/mob/xich_ma.png": "e9e066a44da7",
  "assets/sprites/mob/xich_mang_vuong.png": "22244f3be508",
  "assets/sprites/mob/xich_nhan_nguu.png": "c4ee6e52f8e8",
  "assets/sprites/mob/xich_nhan_nguu_ngang.png": "b47d711e7922",
  "assets/sprites/mob/xich_tinh_mang.png": "3020afb8cbd4",
  "assets/sprites/mob/xuyen_son_giap.png": "7c0e21348afb",
  "assets/sprites/mob/xuyen_son_giap_bd.png": "b6d942bc53c7",
  "assets/sprites/mob/yeu_quai_ha_pham.png": "1ee9c91556aa",
  "assets/sprites/mob/yl_hac_tien.png": "28a06668e2dd",
  "assets/sprites/mob/yl_tinh_son_ho.png": "5571010f7ea8",
  "assets/sprites/mount/hac_tien.png": "00279c7fafc7",
  "assets/sprites/mount/huyet_nguyet_ung.png": "7dee3be640a0",
  "assets/sprites/mount/kim_phi_kiem.png": "e29d5444cebd",
  "assets/sprites/mount/ngua_hac_tho.png": "ce50dce29715",
  "assets/sprites/mount/ngua_hac_tho_2.png": "6189a913afd0",
  "assets/sprites/mount/phi_hanh_ho_lo.png": "38685eca73dd",
  "assets/sprites/mount/tham_than.png": "97438a31e5d0",
  "assets/sprites/novice/accessory-jade.png": "269fa6ec7a72",
  "assets/sprites/novice/aura-qi_ring.png": "a26f46030823",
  "assets/sprites/novice/contact-3x.png": "070ea8caa6a2",
  "assets/sprites/novice/eyeColor-blue.png": "03c837aeccf0",
  "assets/sprites/novice/eyeColor-brown.png": "61739f8ce4dc",
  "assets/sprites/novice/eyeColor-green.png": "e619c5d5f675",
  "assets/sprites/novice/female-tien_tu-bach_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-bach_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/female-tien_tu-bach_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-bach_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/female-tien_tu-bach_y/body.png": "9207aa507b78",
  "assets/sprites/novice/female-tien_tu-bach_y/character.png": "37ba29daa38a",
  "assets/sprites/novice/female-tien_tu-bach_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/female-tien_tu-bach_y/hair_back.png": "2de8a5969fbb",
  "assets/sprites/novice/female-tien_tu-bach_y/hair_front.png": "5b178d2c13bb",
  "assets/sprites/novice/female-tien_tu-bach_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-bach_y/outfit.png": "4c959d260749",
  "assets/sprites/novice/female-tien_tu-bach_y/outfit_under.png": "ba04968fe740",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-0.png": "0ff72c299137",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-1.png": "e4d93bb6591d",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-2.png": "0ff72c299137",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-3.png": "8ac49db8280b",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-4.png": "2b8f5c0d26f2",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-5.png": "c9a0b6215eec",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-6.png": "0ff72c299137",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/down-7.png": "d0394315635d",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-0.png": "d8f7b79a054f",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-1.png": "2dc6b53197d4",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-2.png": "d8f7b79a054f",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-3.png": "f10bd5045b6f",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-4.png": "94cfd7e29ae5",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-5.png": "9b0fcdfe9804",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-6.png": "d8f7b79a054f",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/left-7.png": "ca2dad9447ae",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-0.png": "9827b7aa487d",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-1.png": "8b6b2848ac8d",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-2.png": "9827b7aa487d",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-3.png": "ef1c57d373fd",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-4.png": "c38e62203f93",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-5.png": "9673e9df6a49",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-6.png": "9827b7aa487d",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/right-7.png": "b277a9c0ee5f",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-0.png": "139dfa757778",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-1.png": "66051b4f41a9",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-2.png": "139dfa757778",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-3.png": "57e50bdb1ae7",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-4.png": "ddd7ac4aad2f",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-5.png": "d4022e0f1694",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-6.png": "139dfa757778",
  "assets/sprites/novice/female-tien_tu-bach_y/poses/up-7.png": "40d06fbf1aea",
  "assets/sprites/novice/female-tien_tu-bach_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/female-tien_tu-bach_y/sleeves_front.png": "a4803b2d806c",
  "assets/sprites/novice/female-tien_tu-hac_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-hac_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/female-tien_tu-hac_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-hac_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/female-tien_tu-hac_y/body.png": "9207aa507b78",
  "assets/sprites/novice/female-tien_tu-hac_y/character.png": "363f0eb0997f",
  "assets/sprites/novice/female-tien_tu-hac_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/female-tien_tu-hac_y/hair_back.png": "2de8a5969fbb",
  "assets/sprites/novice/female-tien_tu-hac_y/hair_front.png": "5b178d2c13bb",
  "assets/sprites/novice/female-tien_tu-hac_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-hac_y/outfit.png": "d2fdec9a17dd",
  "assets/sprites/novice/female-tien_tu-hac_y/outfit_under.png": "588a8376e10f",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-0.png": "ec20b7bcc215",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-1.png": "da0d24766571",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-2.png": "ec20b7bcc215",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-3.png": "23898bbd5ab0",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-4.png": "ff26908960a7",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-5.png": "7f10159cc9bb",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-6.png": "ec20b7bcc215",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/down-7.png": "a3ce88796c31",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-0.png": "24b8957980ce",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-1.png": "5ab41cabf7d5",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-2.png": "24b8957980ce",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-3.png": "951227ceb1ba",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-4.png": "16e573922f8f",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-5.png": "98c1c6299e7c",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-6.png": "24b8957980ce",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/left-7.png": "d679dd82d1bf",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-0.png": "b8560f1ff3ed",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-1.png": "7400a724f51c",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-2.png": "b8560f1ff3ed",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-3.png": "7043cd1fdfc4",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-4.png": "0df3cfe0fa6d",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-5.png": "f09f96b533a3",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-6.png": "b8560f1ff3ed",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/right-7.png": "eb5ad9b94a4f",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-0.png": "ad0c8324c6c8",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-1.png": "d66e3dc16704",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-2.png": "ad0c8324c6c8",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-3.png": "07fbe94054cc",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-4.png": "137ba35459d1",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-5.png": "3014ba32a198",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-6.png": "ad0c8324c6c8",
  "assets/sprites/novice/female-tien_tu-hac_y/poses/up-7.png": "c720a3ef6f6a",
  "assets/sprites/novice/female-tien_tu-hac_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/female-tien_tu-hac_y/sleeves_front.png": "10f97a2dbf56",
  "assets/sprites/novice/female-tien_tu-lam_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-lam_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/female-tien_tu-lam_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-lam_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/female-tien_tu-lam_y/body.png": "9207aa507b78",
  "assets/sprites/novice/female-tien_tu-lam_y/character.png": "9dcbd449dde6",
  "assets/sprites/novice/female-tien_tu-lam_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/female-tien_tu-lam_y/hair_back.png": "2de8a5969fbb",
  "assets/sprites/novice/female-tien_tu-lam_y/hair_front.png": "5b178d2c13bb",
  "assets/sprites/novice/female-tien_tu-lam_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/female-tien_tu-lam_y/outfit.png": "f30bfc4edf33",
  "assets/sprites/novice/female-tien_tu-lam_y/outfit_under.png": "9bbf0b154db3",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-0.png": "20471546bf97",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-1.png": "b614e8d04cf1",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-2.png": "20471546bf97",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-3.png": "0e9570bf0778",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-4.png": "be6cd7c7574f",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-5.png": "0eaac3caf6c9",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-6.png": "20471546bf97",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/down-7.png": "e9f60401a5ac",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-0.png": "14915cd15436",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-1.png": "14148a173c8d",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-2.png": "14915cd15436",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-3.png": "6d7bb49809ab",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-4.png": "ef1cdb3691a2",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-5.png": "fdb3741e95f7",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-6.png": "14915cd15436",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/left-7.png": "ff1f020541fa",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-0.png": "6b0c50e96755",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-1.png": "b23ac0bfc3a4",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-2.png": "6b0c50e96755",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-3.png": "24c997ecdbb7",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-4.png": "529eaa144093",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-5.png": "74cc395a8f2b",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-6.png": "6b0c50e96755",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/right-7.png": "f04033801e26",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-0.png": "85ab8b8db771",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-1.png": "4d1312e5f012",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-2.png": "85ab8b8db771",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-3.png": "e90de0faa1ea",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-4.png": "c46e9adbb827",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-5.png": "baac1e741495",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-6.png": "85ab8b8db771",
  "assets/sprites/novice/female-tien_tu-lam_y/poses/up-7.png": "e3acf969975d",
  "assets/sprites/novice/female-tien_tu-lam_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/female-tien_tu-lam_y/sleeves_front.png": "e9ad8169d5e1",
  "assets/sprites/novice/male-dao_dong-bach_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-bach_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-dao_dong-bach_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-bach_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-dao_dong-bach_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-dao_dong-bach_y/character.png": "1d39badfc5b6",
  "assets/sprites/novice/male-dao_dong-bach_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-dao_dong-bach_y/hair_back.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-bach_y/hair_front.png": "2ae61c5a49c1",
  "assets/sprites/novice/male-dao_dong-bach_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-bach_y/outfit.png": "4c959d260749",
  "assets/sprites/novice/male-dao_dong-bach_y/outfit_under.png": "ba04968fe740",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-0.png": "dd252e0ea3e2",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-1.png": "cb39084b77a7",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-2.png": "dd252e0ea3e2",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-3.png": "954dc79f8ee8",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-4.png": "57158adab947",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-5.png": "8b3a4789194e",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-6.png": "dd252e0ea3e2",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/down-7.png": "1a625ae57e30",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-0.png": "cdce8c1ce662",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-1.png": "70fc45171fa3",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-2.png": "cdce8c1ce662",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-3.png": "af8599dc50ca",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-4.png": "b507f0a189ac",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-5.png": "6a24decab3ee",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-6.png": "cdce8c1ce662",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/left-7.png": "c21291eadb24",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-0.png": "31bdbc4c3e42",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-1.png": "3676bfc3b312",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-2.png": "31bdbc4c3e42",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-3.png": "d7020f05ccc1",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-4.png": "92dc97adaddc",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-5.png": "8c7a4457c8df",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-6.png": "31bdbc4c3e42",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/right-7.png": "cd865606e91e",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-0.png": "4d54809e285d",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-1.png": "a81858403f74",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-2.png": "4d54809e285d",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-3.png": "78ede2e6fd02",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-4.png": "e16700029520",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-5.png": "dfc066dcc74e",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-6.png": "4d54809e285d",
  "assets/sprites/novice/male-dao_dong-bach_y/poses/up-7.png": "3c6b3d833182",
  "assets/sprites/novice/male-dao_dong-bach_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-dao_dong-bach_y/sleeves_front.png": "a4803b2d806c",
  "assets/sprites/novice/male-dao_dong-hac_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-hac_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-dao_dong-hac_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-hac_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-dao_dong-hac_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-dao_dong-hac_y/character.png": "f9b895432cbe",
  "assets/sprites/novice/male-dao_dong-hac_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-dao_dong-hac_y/hair_back.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-hac_y/hair_front.png": "2ae61c5a49c1",
  "assets/sprites/novice/male-dao_dong-hac_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-hac_y/outfit.png": "d2fdec9a17dd",
  "assets/sprites/novice/male-dao_dong-hac_y/outfit_under.png": "588a8376e10f",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-0.png": "2ecab613a338",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-1.png": "377e4ddb1a76",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-2.png": "2ecab613a338",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-3.png": "ba948c66117c",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-4.png": "4abfecc78265",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-5.png": "805daee8dee9",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-6.png": "2ecab613a338",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/down-7.png": "eb9f21bb5cbe",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-0.png": "e679cea66878",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-1.png": "a91d7fa1c384",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-2.png": "e679cea66878",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-3.png": "e01ace03500f",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-4.png": "4b14c24a91e6",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-5.png": "be5395000663",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-6.png": "e679cea66878",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/left-7.png": "052ef2d68a07",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-0.png": "829daa4fd5a5",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-1.png": "499177d5e197",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-2.png": "829daa4fd5a5",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-3.png": "653426b9d62c",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-4.png": "47353faeec8e",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-5.png": "e27ada5fead3",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-6.png": "829daa4fd5a5",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/right-7.png": "9475f8f918e4",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-0.png": "b4310a292183",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-1.png": "e5a640ce914b",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-2.png": "b4310a292183",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-3.png": "16152104eb33",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-4.png": "39d726b0790f",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-5.png": "94c5cadf510f",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-6.png": "b4310a292183",
  "assets/sprites/novice/male-dao_dong-hac_y/poses/up-7.png": "d4491ae7c09c",
  "assets/sprites/novice/male-dao_dong-hac_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-dao_dong-hac_y/sleeves_front.png": "10f97a2dbf56",
  "assets/sprites/novice/male-dao_dong-lam_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-lam_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-dao_dong-lam_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-lam_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-dao_dong-lam_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-dao_dong-lam_y/character.png": "b30d515bb221",
  "assets/sprites/novice/male-dao_dong-lam_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-dao_dong-lam_y/hair_back.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-lam_y/hair_front.png": "2ae61c5a49c1",
  "assets/sprites/novice/male-dao_dong-lam_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_dong-lam_y/outfit.png": "f30bfc4edf33",
  "assets/sprites/novice/male-dao_dong-lam_y/outfit_under.png": "9bbf0b154db3",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-0.png": "15e1e4edfe1b",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-1.png": "1dd2c0e8fdd5",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-2.png": "15e1e4edfe1b",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-3.png": "8bc3df4b09bd",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-4.png": "e13cef480cc7",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-5.png": "ef653976f47c",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-6.png": "15e1e4edfe1b",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/down-7.png": "e8244937f4d1",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-0.png": "aa893c695155",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-1.png": "891366bce455",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-2.png": "aa893c695155",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-3.png": "a5e3806c9e19",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-4.png": "a7ce5cac2b45",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-5.png": "387da20848f5",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-6.png": "aa893c695155",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/left-7.png": "5b6bf945392d",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-0.png": "342382d109cf",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-1.png": "b6d6f2f1fd4b",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-2.png": "342382d109cf",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-3.png": "070b64f71c7d",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-4.png": "30bcbdb89eed",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-5.png": "842ab5e47892",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-6.png": "342382d109cf",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/right-7.png": "d0708cd118e5",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-0.png": "9ccf896545a6",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-1.png": "43f4ce154ab0",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-2.png": "9ccf896545a6",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-3.png": "4e6242433cbf",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-4.png": "71034f5978f9",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-5.png": "12aab188af0b",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-6.png": "9ccf896545a6",
  "assets/sprites/novice/male-dao_dong-lam_y/poses/up-7.png": "ff12a88bb8d8",
  "assets/sprites/novice/male-dao_dong-lam_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-dao_dong-lam_y/sleeves_front.png": "e9ad8169d5e1",
  "assets/sprites/novice/male-dao_ke-bach_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-bach_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-dao_ke-bach_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-bach_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-dao_ke-bach_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-dao_ke-bach_y/character.png": "a0e84316cb50",
  "assets/sprites/novice/male-dao_ke-bach_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-dao_ke-bach_y/hair_back.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-bach_y/hair_front.png": "36bff63d76b5",
  "assets/sprites/novice/male-dao_ke-bach_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-bach_y/outfit.png": "4c959d260749",
  "assets/sprites/novice/male-dao_ke-bach_y/outfit_under.png": "ba04968fe740",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-0.png": "3711fec33e06",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-1.png": "adae30aedbc6",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-2.png": "3711fec33e06",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-3.png": "8e0ecb1e334d",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-4.png": "331f5480e962",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-5.png": "3bf86b845ef3",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-6.png": "3711fec33e06",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/down-7.png": "94d10ac3e14a",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-0.png": "0babb73cccdf",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-1.png": "7348a637d36d",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-2.png": "0babb73cccdf",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-3.png": "936262e00088",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-4.png": "922e6216711e",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-5.png": "ccfaaba00b44",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-6.png": "0babb73cccdf",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/left-7.png": "0432efbe3ac0",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-0.png": "11370c8260b6",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-1.png": "a5081f904519",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-2.png": "11370c8260b6",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-3.png": "02cd4a9662b7",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-4.png": "6c1ffb05b82f",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-5.png": "86e1fed8c882",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-6.png": "11370c8260b6",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/right-7.png": "33745a18a383",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-0.png": "e518fad07801",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-1.png": "9b15ee3cdbe7",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-2.png": "e518fad07801",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-3.png": "9ef31c36aa09",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-4.png": "c3d62de59554",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-5.png": "41f3fd94e6cc",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-6.png": "e518fad07801",
  "assets/sprites/novice/male-dao_ke-bach_y/poses/up-7.png": "8ce66ea3ad1a",
  "assets/sprites/novice/male-dao_ke-bach_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-dao_ke-bach_y/sleeves_front.png": "a4803b2d806c",
  "assets/sprites/novice/male-dao_ke-hac_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-hac_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-dao_ke-hac_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-hac_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-dao_ke-hac_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-dao_ke-hac_y/character.png": "81bc3bf8d413",
  "assets/sprites/novice/male-dao_ke-hac_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-dao_ke-hac_y/hair_back.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-hac_y/hair_front.png": "36bff63d76b5",
  "assets/sprites/novice/male-dao_ke-hac_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-hac_y/outfit.png": "d2fdec9a17dd",
  "assets/sprites/novice/male-dao_ke-hac_y/outfit_under.png": "588a8376e10f",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-0.png": "734e43e838ee",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-1.png": "661e2193d651",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-2.png": "734e43e838ee",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-3.png": "043794a8b0bc",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-4.png": "07caba6024de",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-5.png": "d93aaeace6c0",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-6.png": "734e43e838ee",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/down-7.png": "1de37c9afee9",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-0.png": "fb0daea2ca77",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-1.png": "e81d5bcee92b",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-2.png": "fb0daea2ca77",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-3.png": "4598339b8ff0",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-4.png": "fa51b75bd54a",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-5.png": "8eb26bbaa07e",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-6.png": "fb0daea2ca77",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/left-7.png": "45f33da1ff90",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-0.png": "cf601f210dcd",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-1.png": "81d89d806c77",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-2.png": "cf601f210dcd",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-3.png": "3fb97e054161",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-4.png": "3b283a1ddfc7",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-5.png": "5be78b17d09d",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-6.png": "cf601f210dcd",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/right-7.png": "e432f886c238",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-0.png": "e48ee452804e",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-1.png": "4ef845eb430e",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-2.png": "e48ee452804e",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-3.png": "b0d9246149cb",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-4.png": "b6382f29224e",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-5.png": "4ca73f868dff",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-6.png": "e48ee452804e",
  "assets/sprites/novice/male-dao_ke-hac_y/poses/up-7.png": "3b165546e67d",
  "assets/sprites/novice/male-dao_ke-hac_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-dao_ke-hac_y/sleeves_front.png": "10f97a2dbf56",
  "assets/sprites/novice/male-dao_ke-lam_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-lam_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-dao_ke-lam_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-lam_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-dao_ke-lam_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-dao_ke-lam_y/character.png": "97ddf4fac16b",
  "assets/sprites/novice/male-dao_ke-lam_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-dao_ke-lam_y/hair_back.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-lam_y/hair_front.png": "36bff63d76b5",
  "assets/sprites/novice/male-dao_ke-lam_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-dao_ke-lam_y/outfit.png": "f30bfc4edf33",
  "assets/sprites/novice/male-dao_ke-lam_y/outfit_under.png": "9bbf0b154db3",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-0.png": "1bc395487c86",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-1.png": "41c9a5d3ee4e",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-2.png": "1bc395487c86",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-3.png": "c3a735ab3a69",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-4.png": "02f5a505757c",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-5.png": "ea3284744e4c",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-6.png": "1bc395487c86",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/down-7.png": "3a5f25d094a7",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-0.png": "a76138f2c5e7",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-1.png": "f264a9b2e972",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-2.png": "a76138f2c5e7",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-3.png": "935622841987",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-4.png": "dfab53586294",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-5.png": "61d8fedee284",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-6.png": "a76138f2c5e7",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/left-7.png": "aae4e80a735f",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-0.png": "e92d64bb39c8",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-1.png": "eb3aee8d8818",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-2.png": "e92d64bb39c8",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-3.png": "f903310a07ae",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-4.png": "db7ebb7d67af",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-5.png": "bdb1a2695135",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-6.png": "e92d64bb39c8",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/right-7.png": "9a3d545c0226",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-0.png": "896d50d230b7",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-1.png": "5505c048cd00",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-2.png": "896d50d230b7",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-3.png": "ce76178ede0e",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-4.png": "6256c13b8e96",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-5.png": "634d8be10841",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-6.png": "896d50d230b7",
  "assets/sprites/novice/male-dao_ke-lam_y/poses/up-7.png": "e0064a61ac34",
  "assets/sprites/novice/male-dao_ke-lam_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-dao_ke-lam_y/sleeves_front.png": "e9ad8169d5e1",
  "assets/sprites/novice/male-ma_vi-bach_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-bach_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-ma_vi-bach_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-bach_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-ma_vi-bach_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-ma_vi-bach_y/character.png": "a0eab8eaac2c",
  "assets/sprites/novice/male-ma_vi-bach_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-ma_vi-bach_y/hair_back.png": "ed3dd65f6087",
  "assets/sprites/novice/male-ma_vi-bach_y/hair_front.png": "1adc85add76f",
  "assets/sprites/novice/male-ma_vi-bach_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-bach_y/outfit.png": "4c959d260749",
  "assets/sprites/novice/male-ma_vi-bach_y/outfit_under.png": "ba04968fe740",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-0.png": "5cdbab7be54b",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-1.png": "ee3d3fc8e861",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-2.png": "5cdbab7be54b",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-3.png": "ae6ecb99bdb1",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-4.png": "7b0a43e327b0",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-5.png": "316d4522a27f",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-6.png": "5cdbab7be54b",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/down-7.png": "511335c15281",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-0.png": "20e9de90c459",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-1.png": "3142fbf0a973",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-2.png": "20e9de90c459",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-3.png": "e5517f2fed43",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-4.png": "95b5999585e9",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-5.png": "8dc4ecde1610",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-6.png": "20e9de90c459",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/left-7.png": "49050efd82a6",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-0.png": "d5f8bb518450",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-1.png": "30e085824f22",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-2.png": "d5f8bb518450",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-3.png": "243826c8b5b6",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-4.png": "4a4217467dec",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-5.png": "895a243657c9",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-6.png": "d5f8bb518450",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/right-7.png": "d37038630dd6",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-0.png": "14771fa59d5d",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-1.png": "c244887df750",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-2.png": "14771fa59d5d",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-3.png": "ce7fc0cf0bd2",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-4.png": "12aff7b58891",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-5.png": "ec048d076a10",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-6.png": "14771fa59d5d",
  "assets/sprites/novice/male-ma_vi-bach_y/poses/up-7.png": "4c4bb6c20353",
  "assets/sprites/novice/male-ma_vi-bach_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-ma_vi-bach_y/sleeves_front.png": "a4803b2d806c",
  "assets/sprites/novice/male-ma_vi-hac_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-hac_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-ma_vi-hac_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-hac_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-ma_vi-hac_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-ma_vi-hac_y/character.png": "b1dc892e25c5",
  "assets/sprites/novice/male-ma_vi-hac_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-ma_vi-hac_y/hair_back.png": "ed3dd65f6087",
  "assets/sprites/novice/male-ma_vi-hac_y/hair_front.png": "1adc85add76f",
  "assets/sprites/novice/male-ma_vi-hac_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-hac_y/outfit.png": "d2fdec9a17dd",
  "assets/sprites/novice/male-ma_vi-hac_y/outfit_under.png": "588a8376e10f",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-0.png": "f73e2e8c8862",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-1.png": "7bc601738c75",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-2.png": "f73e2e8c8862",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-3.png": "4cb4ea4281ae",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-4.png": "d7d2885e214d",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-5.png": "e3965c0026f7",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-6.png": "f73e2e8c8862",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/down-7.png": "7baf07c1c6d4",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-0.png": "c3aa96e2e0a0",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-1.png": "ad1119c17567",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-2.png": "c3aa96e2e0a0",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-3.png": "2df65a2ba8fa",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-4.png": "df2060c4190e",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-5.png": "32d301a19158",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-6.png": "c3aa96e2e0a0",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/left-7.png": "7b7841e382da",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-0.png": "db43a0d6fd42",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-1.png": "a5e4a9e500a5",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-2.png": "db43a0d6fd42",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-3.png": "cca4ab6e67ca",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-4.png": "1ba466711a8b",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-5.png": "94a7bd6cc373",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-6.png": "db43a0d6fd42",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/right-7.png": "dfa330dfb473",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-0.png": "1d305a32ccc1",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-1.png": "0689fb63cf87",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-2.png": "1d305a32ccc1",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-3.png": "a3f2ce3d5029",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-4.png": "c55b9ec70c95",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-5.png": "cbcbcde75f20",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-6.png": "1d305a32ccc1",
  "assets/sprites/novice/male-ma_vi-hac_y/poses/up-7.png": "c82703c6c679",
  "assets/sprites/novice/male-ma_vi-hac_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-ma_vi-hac_y/sleeves_front.png": "10f97a2dbf56",
  "assets/sprites/novice/male-ma_vi-lam_y/accessory.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-lam_y/arms_front.png": "39a14d5661c1",
  "assets/sprites/novice/male-ma_vi-lam_y/aura.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-lam_y/bag.png": "9ed8d99f91ff",
  "assets/sprites/novice/male-ma_vi-lam_y/body.png": "1d910560844d",
  "assets/sprites/novice/male-ma_vi-lam_y/character.png": "5eb019696e12",
  "assets/sprites/novice/male-ma_vi-lam_y/eyes.png": "61739f8ce4dc",
  "assets/sprites/novice/male-ma_vi-lam_y/hair_back.png": "ed3dd65f6087",
  "assets/sprites/novice/male-ma_vi-lam_y/hair_front.png": "1adc85add76f",
  "assets/sprites/novice/male-ma_vi-lam_y/hat.png": "4d35b865ae81",
  "assets/sprites/novice/male-ma_vi-lam_y/outfit.png": "f30bfc4edf33",
  "assets/sprites/novice/male-ma_vi-lam_y/outfit_under.png": "9bbf0b154db3",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-0.png": "2f2a26ecb6b9",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-1.png": "af007f89ca0d",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-2.png": "2f2a26ecb6b9",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-3.png": "6191068ed9af",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-4.png": "3a4b4ca08ba1",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-5.png": "365abdd6c194",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-6.png": "2f2a26ecb6b9",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/down-7.png": "c086258ab38a",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-0.png": "9919e6cbfb18",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-1.png": "8c37059d23f0",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-2.png": "9919e6cbfb18",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-3.png": "27b884d4a9ae",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-4.png": "1fa3a21071f9",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-5.png": "0f02618f91c1",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-6.png": "9919e6cbfb18",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/left-7.png": "955cdd0781de",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-0.png": "66abe4a9eb6c",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-1.png": "edc6b07a8bfa",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-2.png": "66abe4a9eb6c",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-3.png": "5686d2d688e1",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-4.png": "64375cd5b365",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-5.png": "c75140a885c0",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-6.png": "66abe4a9eb6c",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/right-7.png": "3be99eb28010",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-0.png": "4f13ed603a10",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-1.png": "34681db2ba26",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-2.png": "4f13ed603a10",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-3.png": "0df3f5834764",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-4.png": "d278a51eb022",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-5.png": "7090f4ef8a81",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-6.png": "4f13ed603a10",
  "assets/sprites/novice/male-ma_vi-lam_y/poses/up-7.png": "3728238f6ce7",
  "assets/sprites/novice/male-ma_vi-lam_y/shoes.png": "7d10dc3fd837",
  "assets/sprites/novice/male-ma_vi-lam_y/sleeves_front.png": "e9ad8169d5e1",
  "assets/sprites/novice/motions.png": "af8aa77a47dd",
  "assets/sprites/novice/shoes-cloth.png": "aa9c3ddac143",
  "assets/sprites/novice/shoes-ink.png": "7d10dc3fd837",
  "assets/sprites/npc/banh_tien_sinh_idle.png": "9b8ca5183777",
  "assets/sprites/npc/cai_nguc_idle.png": "ce8fefa69efc",
  "assets/sprites/npc/chap_phap_su_idle.png": "6ad1ea3e1c3d",
  "assets/sprites/npc/chap_su_dai_hoi_idle.png": "a1f1ef1e3a9e",
  "assets/sprites/npc/dai_phu_idle.png": "91bdf18571b7",
  "assets/sprites/npc/dau_gia_cac_idle.png": "4597cb0216d4",
  "assets/sprites/npc/hong_ty_idle.png": "3296db404979",
  "assets/sprites/npc/huan_su_huynh_idle.png": "29c1e75333a2",
  "assets/sprites/npc/nu_tu_mieu_hoang_east.gif": "f5196c9481d1",
  "assets/sprites/npc/nu_tu_mieu_hoang_east_idle.png": "744696222e7f",
  "assets/sprites/npc/nu_tu_mieu_hoang_north.gif": "7c46ec6809db",
  "assets/sprites/npc/nu_tu_mieu_hoang_north_idle.png": "a2ac4b6b3f96",
  "assets/sprites/npc/nu_tu_mieu_hoang_south.gif": "d55674d50c23",
  "assets/sprites/npc/nu_tu_mieu_hoang_south_idle.png": "2158eca4f27c",
  "assets/sprites/npc/nu_tu_mieu_hoang_west.gif": "179381f6690a",
  "assets/sprites/npc/nu_tu_mieu_hoang_west_idle.png": "fe3eb066e3d5",
  "assets/sprites/npc/su_gia_doc_tu_idle.png": "a166de0cd352",
  "assets/sprites/npc/su_gia_huyet_tu_idle.png": "6ded81c2f8f4",
  "assets/sprites/npc/su_gia_kiem_tu_idle.png": "73159066e827",
  "assets/sprites/npc/su_gia_mi_tu_idle.png": "62590b482780",
  "assets/sprites/npc/su_gia_nho_tu_idle.png": "e6e659c2c3d1",
  "assets/sprites/npc/su_gia_quy_tu_idle.png": "ccc5d2f8376e",
  "assets/sprites/npc/su_gia_the_tu_idle.png": "0d95d28ed32d",
  "assets/sprites/npc/su_gia_thien_tu_idle.png": "f588678ae99a",
  "assets/sprites/npc/tang_kinh_lao_nhan_idle.png": "b91b7a0be426",
  "assets/sprites/npc/thay_ong_noi_idle.png": "a3727237f560",
  "assets/sprites/npc/tho_ren_idle.png": "52c1b02f8185",
  "assets/sprites/npc/thuong_cong_su_idle.png": "db4261961633",
  "assets/sprites/npc/tong_mon_quan_su_idle.png": "adc6ccd67e71",
  "assets/sprites/npc/tran_phap_su_idle.png": "73291c3a8a9a",
  "assets/sprites/npc/van_bao_phuong_idle.png": "7bad990e3c48",
  "assets/ui/formations/dao-gia.png": "1b89f3ff0b44",
  "assets/ui/formations/liet-hoa.png": "9b82c70064e8",
  "assets/ui/formations/loan-loi-hoa.png": "7ff9fa7f8f58",
  "assets/ui/formations/ma-dao.png": "487d696a0fb0",
  "assets/ui/formations/tu-linh.png": "a45fca815b6f",
  "assets/ui/formations/tu-tuong.png": "d411f241bde6",
  "assets/ui/hud-icons/icon-hud-auto.png": "e019e526d4d8",
  "assets/ui/hud-icons/icon-hud-doi.png": "19cc34ec45a4",
  "assets/ui/hud-icons/icon-hud-event.png": "fba19efc6db3",
  "assets/ui/hud-icons/icon-hud-exchange.png": "c93d6661e11a",
  "assets/ui/hud-icons/icon-hud-fly.png": "087ba16a5fcf",
  "assets/ui/hud-icons/icon-hud-gear.png": "198760d94e95",
  "assets/ui/hud-icons/icon-hud-inspect.png": "c4a115c72216",
  "assets/ui/hud-icons/icon-hud-mail.png": "0b3b34e03095",
  "assets/ui/hud-icons/icon-hud-meditate.png": "d3dc0abdd530",
  "assets/ui/hud-icons/icon-hud-phi-hanh.png": "7b0348c2ef12",
  "assets/ui/hud-icons/icon-hud-sect.png": "c0b01cee0268",
  "assets/ui/hud-icons/icon-hud-settings.png": "e3d9aaab006b",
  "assets/ui/hud-icons/icon-hud-toa.png": "c510ee532739",
  "assets/ui/hud-icons/icon-hud-tu-dong.png": "3f7d11a806d4",
  "assets/ui/hud-pixel/bat-quai-day.png": "c362a2c5c86b",
  "assets/ui/hud-pixel/bat-quai.png": "1fb80dd83edf",
  "assets/ui/hud-pixel/bien-ten.png": "ab0425f753bd",
  "assets/ui/hud-pixel/cuon-giua.png": "6f2c9f545c86",
  "assets/ui/hud-pixel/cuon-phai.png": "8a344f1d863a",
  "assets/ui/hud-pixel/cuon-trai.png": "a116c9ae9642",
  "assets/ui/hud-pixel/giay-muc.png": "a02ec3b3f710",
  "assets/ui/hud-pixel/giay.png": "d58b60fdd31e",
  "assets/ui/hud-pixel/hat-sua-bat.png": "6aa655bbf248",
  "assets/ui/hud-pixel/hat-sua.png": "4a668461a7bd",
  "assets/ui/hud-pixel/huy-do.png": "a74deccfa2ed",
  "assets/ui/hud-pixel/huy-vang.png": "76a99c589e22",
  "assets/ui/hud-pixel/ic-giap.png": "117e1a6811e2",
  "assets/ui/hud-pixel/ic-huyet.png": "79252e7119e6",
  "assets/ui/hud-pixel/ic-linh.png": "07f0b06f35c6",
  "assets/ui/hud-pixel/ic-than.png": "4ba4870ba5cb",
  "assets/ui/hud-pixel/khung.png": "1640144b115b",
  "assets/ui/hud-pixel/kiem.png": "05159edea948",
  "assets/ui/hud-pixel/linh-thach.png": "ae7057c1b132",
  "assets/ui/hud-pixel/num-joystick.png": "58639b85c450",
  "assets/ui/hud-pixel/nut-banh-rang.png": "b95b17af149f",
  "assets/ui/hud-pixel/nut-co.png": "458ca68ecdf4",
  "assets/ui/hud-pixel/nut-thap.png": "52bbb2d2e607",
  "assets/ui/hud-pixel/nut-thu.png": "82b680247738",
  "assets/ui/hud-pixel/nut.png": "a143fb53eab0",
  "assets/ui/hud-pixel/ruot-giap.png": "b1b3066aa4bc",
  "assets/ui/hud-pixel/ruot-huyet.png": "6e9cd38d7b43",
  "assets/ui/hud-pixel/ruot-linh.png": "5fca223287e4",
  "assets/ui/hud-pixel/ruot-than.png": "1b1f928ec1a7",
  "assets/ui/hud-pixel/ruot-tu-vi.png": "6bd0e329331a",
  "assets/ui/hud-pixel/the-bai.png": "931524fc41a4",
  "assets/ui/hud-pixel/truc-dau.png": "61efc6d79900",
  "assets/ui/hud-pixel/truc-duoi.png": "da14a19f3900",
  "assets/ui/hud-pixel/truc-than.png": "9660f063cb0c",
  "assets/ui/hud-pixel/vach.png": "83ce18b3537a",
  "assets/ui/hud-pixel/vanh-chay.png": "4e192c71c1e5",
  "assets/ui/hud-pixel/vanh-chieu.png": "e5608dc57391",
  "assets/ui/hud-pixel/vanh-cong.png": "46a74d6d4d40",
  "assets/ui/hud-pixel/vong-joystick.png": "906740cb5c53",
  "assets/ui/item-icons/bach_loi_tien.png": "50a95c07e228",
  "assets/ui/item-icons/bach_van_phat_tran.png": "f902b0b74828",
  "assets/ui/item-icons/bang_linh_kiem.png": "828c6f11ec0f",
  "assets/ui/item-icons/bich_linh_ho.png": "08f5ed9fc604",
  "assets/ui/item-icons/bich_nguc_ta_dao.png": "e3cd32d22ad3",
  "assets/ui/item-icons/bich_viem_tram_dao.png": "cac6c3a8157d",
  "assets/ui/item-icons/cung_linh.png": "20041ec1bb20",
  "assets/ui/item-icons/dong_hoang_chung.png": "4b0ddb482fa2",
  "assets/ui/item-icons/duoc_y_boi.png": "8b727066f2bc",
  "assets/ui/item-icons/giap_moc_tam.png": "4b13dcfaf2c1",
  "assets/ui/item-icons/giay_huyen_nham.png": "a4db4c157107",
  "assets/ui/item-icons/giay_lang_phong.png": "d71cc9719a03",
  "assets/ui/item-icons/giay_tat_phong.png": "ac7f06bf42b6",
  "assets/ui/item-icons/giay_thanh_moc.png": "c9237dd06e80",
  "assets/ui/item-icons/giay_van_bo.png": "e9b36ed97113",
  "assets/ui/item-icons/giay_xich_viem.png": "3627d6fea8d9",
  "assets/ui/item-icons/hac_tien.png": "12b8ec0363d6",
  "assets/ui/item-icons/hac_vu_ma_phien.png": "0e453ac03b9e",
  "assets/ui/item-icons/hao_nhien_truc_gian.png": "5349241de7fe",
  "assets/ui/item-icons/hoa_kim_thuong.png": "28f827563c33",
  "assets/ui/item-icons/hoa_linh_kiem.png": "eb275926c727",
  "assets/ui/item-icons/hoang_lan_giap.png": "2634ff7040eb",
  "assets/ui/item-icons/hoang_loi_thuong.png": "e48957c4e134",
  "assets/ui/item-icons/hong_lang.png": "6855d0f365c9",
  "assets/ui/item-icons/hu_anh_phi_hanh.png": "8208a34acfb7",
  "assets/ui/item-icons/huyen_bang_kinh.png": "7c62cc575ccd",
  "assets/ui/item-icons/huyen_thiet_trong_kiem.png": "d4485a80bfe4",
  "assets/ui/item-icons/huyet_dao.png": "09555b1a0920",
  "assets/ui/item-icons/huyet_hon.png": "cae342cd686b",
  "assets/ui/item-icons/huyet_kich.png": "d9b28bbd4ded",
  "assets/ui/item-icons/huyet_kiem.png": "24289782c166",
  "assets/ui/item-icons/huyet_ma_liem.png": "ff6a66229852",
  "assets/ui/item-icons/huyet_ma_phu.png": "4a6e7aca9735",
  "assets/ui/item-icons/huyet_nguyet_ung.png": "907a2da430b4",
  "assets/ui/item-icons/kim_phi_kiem.png": "fb68ab667a8e",
  "assets/ui/item-icons/lam_phi_kiem.png": "2600187d0359",
  "assets/ui/item-icons/lan_thanh_trum_dau.png": "b37b93e086d9",
  "assets/ui/item-icons/lang_hon_duong_than_boi.png": "3c3a7c2294ca",
  "assets/ui/item-icons/luc_doc_cham.png": "614cd088934a",
  "assets/ui/item-icons/luc_phi_kiem.png": "6784f31bb667",
  "assets/ui/item-icons/luc_tinh_kiem.png": "5209d88a3f00",
  "assets/ui/item-icons/ma_tri_mac.png": "74e008277164",
  "assets/ui/item-icons/man_tuong_quyen_sao.png": "5e886bccc5b8",
  "assets/ui/item-icons/moc_linh_giap.png": "b272fccb50b7",
  "assets/ui/item-icons/mu_bach_van.png": "d205bb91d0c9",
  "assets/ui/item-icons/mu_nguyet_bach.png": "f0d605b35ac4",
  "assets/ui/item-icons/mu_tieu_dao.png": "8da10e716da4",
  "assets/ui/item-icons/mu_tieu_dao_linh.png": "56724667c5e3",
  "assets/ui/item-icons/mu_tu_lien.png": "e397e7989674",
  "assets/ui/item-icons/ngua_hac_tho.png": "26012517d024",
  "assets/ui/item-icons/ngung_than_boi.png": "ee348c301bf8",
  "assets/ui/item-icons/nhan_huyen_nham.png": "60eadc98f39b",
  "assets/ui/item-icons/nhan_lang_tam.png": "145ac7541324",
  "assets/ui/item-icons/nhan_thanh_moc.png": "a384fa4fb6e7",
  "assets/ui/item-icons/nhan_tu_than.png": "4e9ca48e7d3c",
  "assets/ui/item-icons/nhan_xich_viem.png": "ed7afe64f1af",
  "assets/ui/item-icons/nhuyen_tien.png": "41f2a929331a",
  "assets/ui/item-icons/non_la.png": "2a30ddbc005b",
  "assets/ui/item-icons/pha_son_chuy.png": "24c87c7b31c3",
  "assets/ui/item-icons/phi_dao.png": "aa87869430ba",
  "assets/ui/item-icons/phi_diep.png": "de6073083cb4",
  "assets/ui/item-icons/phi_hanh_ho_lo.png": "343878b4fb23",
  "assets/ui/item-icons/phong_loi_si.png": "6caf0c7bb647",
  "assets/ui/item-icons/phong_song_si.png": "b6ffaa25a7c9",
  "assets/ui/item-icons/quat_phong.png": "38bd05bdd0fd",
  "assets/ui/item-icons/sao_ngoc_luu.png": "1e6ab313d1aa",
  "assets/ui/item-icons/tham_than.png": "7ab08ac3042e",
  "assets/ui/item-icons/thanh_huyen_kiem.png": "4cb8fe5f899e",
  "assets/ui/item-icons/thanh_minh_kiem.png": "9dfc246e70df",
  "assets/ui/item-icons/thanh_tieu_ngoc_cam.png": "460c32bffcf3",
  "assets/ui/item-icons/thiet_cot_nha_no.png": "9ae4b6f35015",
  "assets/ui/item-icons/thiet_dao.png": "4c02a969b421",
  "assets/ui/item-icons/thiet_kiem.png": "dd8d9a3b2381",
  "assets/ui/item-icons/thiet_thuong.png": "0b9af42f77b7",
  "assets/ui/item-icons/thu_tuong_giap.png": "4bf331f035a5",
  "assets/ui/item-icons/truc_con.png": "958f1cfbebc2",
  "assets/ui/item-icons/truc_diep_boi.png": "6169f3472f6f",
  "assets/ui/item-icons/truc_kiem.png": "d97386d5f67a",
  "assets/ui/item-icons/truc_tieu.png": "31a65303aa55",
  "assets/ui/item-icons/tu_kim_bat.png": "eb45bf78f8da",
  "assets/ui/item-icons/tu_linh_ngoc_boi.png": "0fc0eb7ade6d",
  "assets/ui/item-icons/tu_tinh_duong_than_boi.png": "0380bec11959",
  "assets/ui/item-icons/tu_van_phien.png": "266e53f762da",
  "assets/ui/item-icons/van_xich_nhat_tuyen.png": "61190c454693",
  "assets/ui/item-icons/xa_nha_phi_dao.png": "c5168d40cfe7",
  "assets/ui/item-icons/xich_phi_kiem.png": "d95e9cb5f2d8",
  "assets/ui/item-icons/xich_viem_song_kich.png": "15b33c3412d9",
  "assets/ui/item-icons/xuyen_son_thiet_giap.png": "edd19e4d1e39",
  "assets/ui/skill-icons/co-ban/cong_thuong.png": "273db8b7d589",
  "assets/ui/skill-icons/co-ban/dan_linh.png": "a71540ad7130",
  "assets/ui/skill-icons/co-ban/ngu_kiem.png": "58a7208ceaac",
  "assets/ui/skill-icons/co-ban/toa_thien.png": "d6991c8794e7",
  "assets/ui/skill-icons/huyet-tu/am_huyet_ma_chuong.png": "597d33435e70",
  "assets/ui/skill-icons/huyet-tu/huyet_hon.png": "06d56ca21410",
  "assets/ui/skill-icons/huyet-tu/huyet_nguyet_am_thuc.png": "2d2253a759df",
  "assets/ui/skill-icons/huyet-tu/huyet_nguyet_luan_liem.png": "9cf82f040297",
  "assets/ui/skill-icons/huyet-tu/xich_ma_hoa_than.png": "b3f3cd83adac",
  "assets/ui/skill-icons/nho-tu/cuu_thien_lien_am.png": "6612a95fb1b5",
  "assets/ui/skill-icons/nho-tu/hoanh_tao_mac_ngan.png": "4f69752ade01",
  "assets/ui/skill-icons/nho-tu/ngu_sac_than_chuong.png": "38611af8fe51",
  "assets/ui/skill-icons/nho-tu/nguyet_quang.png": "0e4ab759c3c6",
  "assets/ui/skill-icons/nho-tu/phi_long_tai_thien.png": "46c9d5a94d90",
  "assets/ui/skill-icons/nho-tu/son_ha_nhap_hoa.png": "7ae31e0162a5",
  "assets/ui/skill-icons/nho-tu/thanh_long_ngam.png": "b25f8eead4d6",
  "assets/ui/skill-icons/so-cap/bang_thau.png": "3b2f2a8d5789",
  "assets/ui/skill-icons/so-cap/dia_thich.png": "1d0bd2f470f0",
  "assets/ui/skill-icons/so-cap/dinh_than.png": "09f882724987",
  "assets/ui/skill-icons/so-cap/hoa_cau.png": "ea94ee1dcaac",
  "assets/ui/skill-icons/so-cap/kim_chung_trao.png": "95c82f7230bf",
  "assets/ui/skill-icons/so-cap/kim_mang.png": "82779cf4f889",
  "assets/ui/skill-icons/so-cap/loi_xa.png": "bcf590ff2491",
  "assets/ui/skill-icons/so-cap/ngu_kiem_thuat.png": "f7607231b86b",
  "assets/ui/skill-icons/so-cap/phong_nhan.png": "6fea070dd01b",
  "assets/ui/skill-icons/so-cap/su_tu_hong.png": "01a7549acada",
  "assets/ui/skill-icons/so-cap/thanh_dang.png": "0ef5c7581595",
  "assets/ui/skill-icons/so-cap/thuy_tien.png": "1e24c5218092",
  "assets/ui/skill-icons/so-cap/xich_chan.png": "5647f2a9da7d",
  "assets/ui/skill-icons/thuong-pham/am_huyet_ma_chuong.png": "b0783c7dc345",
  "assets/ui/skill-icons/thuong-pham/am_huyet_ma_chuong_huyet.png": "b6e523dff357",
  "assets/ui/skill-icons/thuong-pham/anh_dao_phong_tran.png": "96b06d729b0e",
  "assets/ui/skill-icons/thuong-pham/bach_bat_niem_chau.png": "b6aaaf62e542",
  "assets/ui/skill-icons/thuong-pham/bang_son_quyen.png": "b6bab737c4f4",
  "assets/ui/skill-icons/thuong-pham/bich_nguc_giang_dao.png": "86e51f339f9b",
  "assets/ui/skill-icons/thuong-pham/bich_viem_doan_son.png": "c5797bf1776d",
  "assets/ui/skill-icons/thuong-pham/chu_phe_dinh_toi.png": "9a714d3fffae",
  "assets/ui/skill-icons/thuong-pham/cu_thach_thien_giang.png": "9270b3eecf11",
  "assets/ui/skill-icons/thuong-pham/cuu_doc_on_dich.png": "39cc465c5552",
  "assets/ui/skill-icons/thuong-pham/cuu_u_ma_trao.png": "479a324c88bd",
  "assets/ui/skill-icons/thuong-pham/dai_nhat_kim_cuong.png": "b9e6568d1519",
  "assets/ui/skill-icons/thuong-pham/diep_anh_bo.png": "877b3f29ad5d",
  "assets/ui/skill-icons/thuong-pham/doan_truong_doc_trach.png": "90505b2e19ae",
  "assets/ui/skill-icons/thuong-pham/giang_son_nhu_hoa.png": "dafbae4a8e1f",
  "assets/ui/skill-icons/thuong-pham/ham_thien_thu.png": "b8601dc2f1ad",
  "assets/ui/skill-icons/thuong-pham/hang_ma_tich_truong.png": "2b93562a2204",
  "assets/ui/skill-icons/thuong-pham/hao_nhien_thuan.png": "5644ebc69c8c",
  "assets/ui/skill-icons/thuong-pham/ho_diep_phe_tam.png": "7799004f866b",
  "assets/ui/skill-icons/thuong-pham/hong_tu_doat_menh.png": "fcbbabef9008",
  "assets/ui/skill-icons/thuong-pham/huyen_anh_ma_tram.png": "b64fcd99816a",
  "assets/ui/skill-icons/thuong-pham/huyet_chu_phe_mach.png": "b4ee37ad5a8b",
  "assets/ui/skill-icons/thuong-pham/huyet_hai_phien_thien.png": "3e4ac1f71c96",
  "assets/ui/skill-icons/thuong-pham/huyet_nguyet_am_thuc.png": "2bd2d2e83588",
  "assets/ui/skill-icons/thuong-pham/huyet_nguyet_am_thuc_huyet.png": "a8d4a9b1fdc5",
  "assets/ui/skill-icons/thuong-pham/huyet_nguyet_luan_liem.png": "3bd270b864a1",
  "assets/ui/skill-icons/thuong-pham/huyet_nguyet_luan_liem_huyet.png": "8fb34c8806f5",
  "assets/ui/skill-icons/thuong-pham/huyet_te_ma_dong.png": "35bf32401e73",
  "assets/ui/skill-icons/thuong-pham/khai_bi_chuong.png": "c0525aa673ad",
  "assets/ui/skill-icons/thuong-pham/kim_long_phap_tuong.png": "a73cfbfe70ed",
  "assets/ui/skill-icons/thuong-pham/kim_quang_cu_kiem.png": "3ad97c4e6875",
  "assets/ui/skill-icons/thuong-pham/loan_kinh_co.png": "05fba6a869eb",
  "assets/ui/skill-icons/thuong-pham/loi_thuong_quan_dia.png": "2043a9550e20",
  "assets/ui/skill-icons/thuong-pham/luc_tinh_truc_kiem.png": "c0645f0a5b7f",
  "assets/ui/skill-icons/thuong-pham/ma_bao_an.png": "7fc5ad3c0293",
  "assets/ui/skill-icons/thuong-pham/ma_hon_phe.png": "f3714734f50e",
  "assets/ui/skill-icons/thuong-pham/mong_diep_me_tran.png": "8181b4c1a9c8",
  "assets/ui/skill-icons/thuong-pham/ngu_doc_trieu_tong.png": "1a1fbe132070",
  "assets/ui/skill-icons/thuong-pham/ngu_hoa_thuong_vu.png": "d85303c0b4b1",
  "assets/ui/skill-icons/thuong-pham/ngu_loi_thuong_vu.png": "aaab7a425d03",
  "assets/ui/skill-icons/thuong-pham/ngu_sac_than_chuong.png": "faad3f286ee3",
  "assets/ui/skill-icons/thuong-pham/nguyet_quang.png": "ce4ce53cc504",
  "assets/ui/skill-icons/thuong-pham/phap_luan_toan_chuong.png": "2aee4a346292",
  "assets/ui/skill-icons/thuong-pham/phi_long_tai_thien.png": "20dd6a44dec3",
  "assets/ui/skill-icons/thuong-pham/thanh_an_ho_the.png": "3918b855b4ad",
  "assets/ui/skill-icons/thuong-pham/thanh_xa_tho_tin.png": "31e00265c5a0",
  "assets/ui/skill-icons/thuong-pham/thien_dia_vi_ky.png": "b460c8c1816e",
  "assets/ui/skill-icons/thuong-pham/thien_ma_lien_vu.png": "20d3e07c5882",
  "assets/ui/skill-icons/thuong-pham/thien_thu_giang_the.png": "5dfec985567d",
  "assets/ui/skill-icons/thuong-pham/tieu_canh_kiem_tran.png": "5b23ec7f9b9e",
  "assets/ui/skill-icons/thuong-pham/tran_ma_phan_chung.png": "b96f09b20507",
  "assets/ui/skill-icons/thuong-pham/truc_gian_tam_tinh.png": "4b8c8d047077",
  "assets/ui/skill-icons/thuong-pham/van_kiem_quy_tong.png": "2c669b2b2a04",
  "assets/ui/skill-icons/thuong-pham/van_phat_trieu_tong.png": "6cfd1eb96d14",
  "assets/ui/skill-icons/thuong-pham/van_xa_quat_dia.png": "f66efc28f38b",
  "assets/ui/skill-icons/thuong-pham/xich_nhat_quyen_an.png": "8f4cbc49663d",
  "assets/ui/skill-icons/trung-cap/anh_ky_phu.png": "948057b13b65",
  "assets/ui/skill-icons/trung-cap/bang_kiem_luan.png": "99d0d7591f8c",
  "assets/ui/skill-icons/trung-cap/bang_kiem_tran.png": "21bfd4ea0579",
  "assets/ui/skill-icons/trung-cap/bich_lan_phi_cham.png": "5ff0fdf963aa",
  "assets/ui/skill-icons/trung-cap/cuu_huyet_kiem_tran.png": "8c77c3d21aaa",
  "assets/ui/skill-icons/trung-cap/cuu_thien_lien_am.png": "9d34dc956ce8",
  "assets/ui/skill-icons/trung-cap/cuu_u_hac_trao.png": "c2576f3d50f2",
  "assets/ui/skill-icons/trung-cap/hac_vu_xuyen_tam.png": "4337baf73171",
  "assets/ui/skill-icons/trung-cap/hoa_dia_vi_lao.png": "240827738a4e",
  "assets/ui/skill-icons/trung-cap/hoanh_tao_mac_ngan.png": "03c06aa4de0a",
  "assets/ui/skill-icons/trung-cap/hu_kim_chuong.png": "e00bcde82ebc",
  "assets/ui/skill-icons/trung-cap/huyet_anh_tam_cham.png": "0ccb348a541c",
  "assets/ui/skill-icons/trung-cap/huyet_buc_chuong.png": "e346f5bb8406",
  "assets/ui/skill-icons/trung-cap/huyet_co_phe_tam.png": "48d8691ba31a",
  "assets/ui/skill-icons/trung-cap/huyet_kiem_tran.png": "d7fabed420ba",
  "assets/ui/skill-icons/trung-cap/huyet_liem_tram.png": "0369171c2927",
  "assets/ui/skill-icons/trung-cap/huyet_lien_ky.png": "5e510845860a",
  "assets/ui/skill-icons/trung-cap/huyet_mau_xuyen_tam.png": "0929b441f332",
  "assets/ui/skill-icons/trung-cap/huyet_ti_trien_than.png": "8cba083511d3",
  "assets/ui/skill-icons/trung-cap/kim_cuong_hoa_than.png": "763a1dcfbcc7",
  "assets/ui/skill-icons/trung-cap/kim_thien_doc_than.png": "1d1607b28e46",
  "assets/ui/skill-icons/trung-cap/kim_thuong_giang_the.png": "dfc27becae1d",
  "assets/ui/skill-icons/trung-cap/kinh_hoa_thuy_nguyet.png": "dcb813e656f7",
  "assets/ui/skill-icons/trung-cap/lien_hoan_bach_quyen.png": "d16d4f72d007",
  "assets/ui/skill-icons/trung-cap/loi_chuong.png": "5b14dbf7de17",
  "assets/ui/skill-icons/trung-cap/mac_truc_binh_phong.png": "775c9c6dd089",
  "assets/ui/skill-icons/trung-cap/man_tuong_phap_than.png": "e805f40d91f7",
  "assets/ui/skill-icons/trung-cap/mi_huong_dan.png": "69ba65cb4072",
  "assets/ui/skill-icons/trung-cap/ngoc_luu_chan_am.png": "3c20de9887f8",
  "assets/ui/skill-icons/trung-cap/ngu_kiem_sat.png": "dce505930b81",
  "assets/ui/skill-icons/trung-cap/nhat_chi_thien.png": "49ede2b839e8",
  "assets/ui/skill-icons/trung-cap/nhiep_hon_linh.png": "b197c64b5cd8",
  "assets/ui/skill-icons/trung-cap/pham_am_su_hong.png": "9aa8e62dcdc5",
  "assets/ui/skill-icons/trung-cap/phan_am_tran.png": "088290376614",
  "assets/ui/skill-icons/trung-cap/son_ha_nhap_hoa.png": "bd5a8d0f92b4",
  "assets/ui/skill-icons/trung-cap/son_ha_nhap_hoa_nho.png": "7f419d3a03ae",
  "assets/ui/skill-icons/trung-cap/thanh_lam_kiem_tru.png": "b39013b75894",
  "assets/ui/skill-icons/trung-cap/thanh_long_ngam.png": "5661d1ecdb10",
  "assets/ui/skill-icons/trung-cap/thanh_long_ngam_nho.png": "03d8fcf88db6",
  "assets/ui/skill-icons/trung-cap/thanh_tam_chu.png": "ebcef38d1532",
  "assets/ui/skill-icons/trung-cap/thien_hoa_loan_truy.png": "89bbcc0e4f3a",
  "assets/ui/skill-icons/trung-cap/thien_quan_truy.png": "32d6845473ca",
  "assets/ui/skill-icons/trung-cap/thuc_kim_trung_trieu.png": "af308cc0a295",
  "assets/ui/skill-icons/trung-cap/tien_vu.png": "ed2b1c830638",
  "assets/ui/skill-icons/trung-cap/to_hong_phuoc.png": "cf83c97db219",
  "assets/ui/skill-icons/trung-cap/toai_nhac_chuy.png": "245b3c4f771b",
  "assets/ui/skill-icons/trung-cap/toan_phong_thoi.png": "c219c22dae0a",
  "assets/ui/skill-icons/trung-cap/tram_ma.png": "b6879fd6a5a2",
  "assets/ui/skill-icons/trung-cap/tu_anh_phuoc_tien.png": "edfbb481d4a3",
  "assets/ui/skill-icons/trung-cap/tu_van_cuong_phong.png": "d10d640492e4",
  "assets/ui/skill-icons/trung-cap/tu_van_ma_vuc.png": "fa26356e7274",
  "assets/ui/skill-icons/trung-cap/van_doc_chuong_vu.png": "e217db36df73",
  "assets/ui/skill-icons/trung-cap/xich_ma_hoa_than.png": "285ad19e19a7",
  "assets/ui/skill-icons/trung-cap/xich_ma_hoa_than_huyet.png": "c11e1ddde39a",
  "assets/ui/talisman-icons/han_bang.png": "d35a56edee00",
  "assets/ui/talisman-icons/hoa_phu.png": "26c08eeaabc3",
  "assets/ui/talisman-icons/kim_giap.png": "76bfa4218224",
  "assets/ui/talisman-icons/kim_long.png": "4cb5c10e09ca",
  "assets/ui/talisman-icons/kim_o.png": "3a757cad98f0",
  "assets/ui/talisman-icons/loi_dong.png": "2070985a5244",
  "assets/ui/talisman-icons/thanh_tam.png": "e41b4c6e4308",
  "assets/ui/talisman-icons/tho_don.png": "d1c2a1a01740",
  "assets/ui/talisman-icons/toc_hanh.png": "b33e69c5f493",
  "assets/weapons/artifact-5050-pixel.png": "8a4da4dc753c",
  "assets/weapons/bang-linh-kiem-pixel.png": "20e61b0ffe72",
  "assets/weapons/bang-linh-kiem.png": "7ca71ee53c36",
  "assets/weapons/bich-nguc-linh-khi.png": "a1d3385ac52a",
  "assets/weapons/bich-nguc-ta-dao.png": "40f49f10788d",
  "assets/weapons/bich-viem-tram-dao-bay.png": "bf7b0645330a",
  "assets/weapons/cung-linh-pixel.png": "1f1a5ed88f96",
  "assets/weapons/danhthuongga.png": "c3c38275b39a",
  "assets/weapons/hac-vu-ma-phien.png": "a83d0cba00ac",
  "assets/weapons/hoa-kim-thuong-lon.png": "554c429d4ba9",
  "assets/weapons/hoa-kim-thuong.png": "f1c6bbd3151d",
  "assets/weapons/hoa-linh-kiem.png": "ccb8895e0746",
  "assets/weapons/hoa-long-tuoc-hoan-pixel.png": "6855d0f365c9",
  "assets/weapons/hoang-loi-thuong-lon.png": "9b809512ca4c",
  "assets/weapons/hoang-loi-thuong.png": "53743a898373",
  "assets/weapons/huyet-dao-bay.png": "d2cb226d697a",
  "assets/weapons/huyet-kich-bay.png": "88015265d235",
  "assets/weapons/huyet-kich-pixel.png": "edd0ae2f6b48",
  "assets/weapons/huyet-kiem-pixel.png": "7bfc7e4d2b51",
  "assets/weapons/huyet-kiem.png": "74f2a7b144f5",
  "assets/weapons/huyet-ma-liem.png": "11361d6542b4",
  "assets/weapons/huyet-ma-phu-pixel.png": "dccdc807ebab",
  "assets/weapons/huyet-ma-phu.png": "7745db133ca0",
  "assets/weapons/kim-chu-tuoc-hoan-pixel.png": "6855d0f365c9",
  "assets/weapons/luc-doc-cham.png": "ae8beaafc530",
  "assets/weapons/luc-tinh-kiem-pixel.png": "66622f822b79",
  "assets/weapons/luc-tinh-kiem.png": "4dd36bdf7596",
  "assets/weapons/man-tuong-quyen-sao.png": "df744a7636bf",
  "assets/weapons/phat-tran-nho-tu-pixel.png": "f902b0b74828",
  "assets/weapons/phi-dao-pixel.png": "65521ce3da2d",
  "assets/weapons/phi-dao.png": "83503027fd3d",
  "assets/weapons/phong-van-linh-phien.png": "2ad8d754ba04",
  "assets/weapons/thanh-minh-kiem-bay.png": "d72ac8880178",
  "assets/weapons/thanh-tieu-ngoc-cam.png": "a46f440ca031",
  "assets/weapons/thien-van-kiem-pixel.png": "878aebe4c4f2",
  "assets/weapons/thiet-cot-nha-no.png": "f2aad3c7e60b",
  "assets/weapons/truc-con.png": "bba116eb0f27",
  "assets/weapons/tu-kim-bat-bay.png": "955b1649bd06",
  "assets/weapons/xa-nha-phi-dao.png": "dec4c1d763c6"
};
/* Sheet hiệu ứng đã CẮT VIỀN TRONG SUỐT từng khung: đường dẫn gốc -> { pack: atlas
 * nhỏ được nạp thay bản gốc, w, h, f: [x, y, w, h, ox, oy] mỗi khung }. */
__ns_.ASSET_TRIM = {"assets/sprites/fx/bang_kiem_tran.png":{"pack":"assets/sprites/fx/trim/bang_kiem_tran.png","w":256,"h":139,"f":[[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,80,17,148,355],[81,0,80,17,148,355],[162,0,80,17,148,355],[0,18,80,17,148,355],[81,18,80,17,148,355],[162,18,80,17,148,355],[0,36,80,17,148,355],[81,36,80,17,148,355],[162,36,80,17,148,355],[0,54,80,17,148,355],[81,54,80,17,148,355],[162,54,80,17,148,355],[0,72,80,17,148,355],[81,72,80,17,148,355],[162,72,80,17,148,355],[0,90,80,17,148,355],[81,90,80,17,148,355],[162,90,81,17,147,355],[0,108,82,17,146,355],[83,108,80,15,146,356],[164,108,71,13,155,357],[0,126,66,11,158,357],[67,126,57,11,165,357],[125,126,49,9,168,358],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]},"assets/sprites/fx/bang_kiem_tran_add.png":{"pack":"assets/sprites/fx/trim/bang_kiem_tran_add.png","w":1024,"h":1910,"f":[[0,414,149,224,26,83],[844,0,175,236,71,157],[270,414,164,220,84,176],[673,0,170,237,102,165],[512,0,160,245,111,167],[0,639,239,207,10,212],[382,847,241,197,13,220],[631,1050,193,170,61,240],[339,1241,177,155,73,250],[639,1241,200,140,91,262],[0,1548,163,137,102,264],[164,1548,144,137,114,268],[309,1548,131,115,117,290],[0,1799,122,109,121,293],[224,0,111,298,125,95],[150,414,119,224,122,168],[768,414,124,213,121,187],[249,1050,194,188,51,215],[444,1050,186,187,54,227],[825,1050,144,169,95,250],[0,1241,137,166,105,253],[517,1241,121,155,121,261],[0,0,223,413,124,1],[336,0,175,287,128,123],[548,639,327,204,57,256],[624,847,321,196,46,272],[435,414,332,216,36,257],[0,847,381,202,28,253],[240,639,307,206,67,249],[0,1050,248,190,72,246],[138,1241,200,165,118,246],[0,1408,200,139,118,272],[201,1408,186,139,129,272],[388,1408,186,139,129,272],[575,1408,181,138,129,272],[757,1408,181,138,129,272],[441,1548,174,112,135,272],[616,1548,174,112,135,272],[791,1548,107,112,136,272],[899,1548,107,112,136,272],[0,1686,107,112,136,272],[108,1686,107,112,136,272],[216,1686,82,112,145,272],[299,1686,82,112,145,272],[382,1686,82,112,145,272],[465,1686,82,112,145,272],[548,1686,82,112,145,272],[631,1686,78,112,149,272],[710,1686,78,112,149,272],[789,1686,78,111,149,273],[868,1686,76,110,150,273],[945,1686,76,110,150,273],[123,1799,52,55,174,318],[176,1799,52,54,174,319],[229,1799,52,54,174,319],[282,1799,51,53,175,320],[0,0,0,0,0,0]]},"assets/sprites/fx/thanh_bang_kiem_tru.png":{"pack":"assets/sprites/fx/trim/thanh_bang_kiem_tru.png","w":256,"h":1,"f":[[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]},"assets/sprites/fx/thanh_bang_kiem_tru_add.png":{"pack":"assets/sprites/fx/trim/thanh_bang_kiem_tru_add.png","w":384,"h":2149,"f":[[304,2059,13,34,34,225],[281,2059,22,76,25,224],[217,2059,63,79,24,222],[153,2059,63,82,24,220],[88,2059,64,85,23,218],[0,2059,87,88,11,216],[184,1804,89,90,10,215],[274,1804,89,90,10,215],[0,1968,91,90,9,215],[92,1968,92,90,8,215],[185,1968,91,90,9,215],[277,1968,91,90,9,214],[92,1804,91,141,9,163],[0,1804,91,163,9,160],[283,1250,91,273,9,50],[187,1250,95,280,7,47],[206,951,95,284,7,43],[104,951,101,288,4,40],[104,1534,101,265,4,63],[0,1534,103,269,3,59],[0,951,103,298,3,30],[215,642,106,301,2,27],[108,642,106,304,2,24],[0,642,107,308,2,20],[212,325,107,311,2,17],[104,325,107,314,2,14],[212,0,107,317,2,11],[106,0,105,321,3,7],[0,0,105,324,3,4],[0,325,103,316,4,1],[0,1250,103,283,4,13],[104,1250,82,281,15,4],[206,1534,82,242,15,14],[289,1534,28,230,54,20],[326,1534,17,181,58,14],[318,1534,7,182,64,7],[0,0,0,0,0,0]]},"assets/sprites/fx/tien_vu.png":{"pack":"assets/sprites/fx/trim/tien_vu.png","w":768,"h":1029,"f":[[135,970,101,26,53,50],[0,888,90,81,89,37],[362,458,163,150,41,10],[199,458,162,169,67,39],[0,251,196,206,55,48],[249,0,242,248,9,6],[0,0,248,250,29,10],[197,251,214,203,63,57],[412,251,258,194,19,66],[492,0,228,237,49,23],[0,458,198,179,79,81],[526,458,179,138,98,122],[0,638,184,124,98,136],[185,638,184,124,98,136],[370,638,184,124,98,136],[555,638,184,124,98,136],[0,763,184,124,98,136],[185,763,184,124,98,136],[370,763,184,102,98,136],[555,763,184,102,98,136],[91,888,184,80,98,158],[276,888,184,79,98,159],[461,888,183,63,99,175],[0,970,134,57,99,176],[0,0,0,0,0,0]]},"assets/sprites/fx/tien_vu_add.png":{"pack":"assets/sprites/fx/trim/tien_vu_add.png","w":384,"h":1021,"f":[[0,1004,92,15,53,49],[0,928,87,75,84,33],[202,616,158,147,40,7],[208,437,154,171,58,28],[0,237,185,199,49,43],[0,0,236,236,3,3],[0,437,207,178,18,8],[0,616,201,165,47,47],[0,782,218,145,18,64],[186,237,185,179,41,18],[219,782,127,125,69,64],[167,928,131,64,89,118],[88,928,78,72,162,145],[299,928,47,32,194,184],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]},"assets/sprites/fx/tram_ma.png":{"pack":"assets/sprites/fx/trim/tram_ma.png","w":1024,"h":365,"f":[[0,337,40,26,72,41],[946,259,55,35,65,35],[874,259,71,46,57,28],[684,259,86,55,50,22],[771,259,102,54,42,20],[566,259,117,61,35,15],[432,259,133,70,27,9],[720,178,143,77,22,5],[288,178,143,78,22,4],[432,178,143,78,22,4],[0,178,143,80,22,3],[567,91,143,81,22,3],[136,91,143,85,22,1],[280,91,143,85,22,1],[0,0,143,90,22,-1],[144,0,143,90,22,-1],[288,0,143,90,22,-1],[432,0,143,90,22,-1],[288,259,143,74,22,6],[144,259,143,75,22,6],[864,178,143,77,22,5],[0,259,143,77,22,5],[576,178,143,78,22,4],[144,178,143,80,22,3],[711,91,143,81,22,3],[855,91,143,81,22,3],[424,91,142,85,23,1],[576,0,142,90,23,-1],[719,0,142,89,23,-1],[862,0,142,89,23,-1],[0,91,135,86,27,0],[0,0,0,0,0,0]]},"assets/sprites/fx/tram_ma_add.png":{"pack":"assets/sprites/fx/trim/tram_ma_add.png","w":384,"h":1455,"f":[[151,1404,37,21,73,46],[88,1404,62,35,60,38],[0,1404,87,49,46,31],[269,1327,112,62,33,24],[0,1327,137,76,20,17],[172,1233,163,90,6,9],[0,1133,178,99,-1,2],[0,0,178,102,-1,-1],[179,0,178,102,-1,-1],[0,103,178,102,-1,-1],[179,103,178,102,-1,-1],[0,206,178,102,-1,-1],[179,206,178,102,-1,-1],[0,309,178,102,-1,-1],[179,309,178,102,-1,-1],[0,412,178,102,-1,-1],[179,412,178,102,-1,-1],[0,515,178,102,-1,-1],[179,515,178,102,-1,-1],[0,618,178,102,-1,-1],[179,618,178,102,-1,-1],[0,721,178,102,-1,-1],[179,721,178,102,-1,-1],[0,824,178,102,-1,-1],[179,824,178,102,-1,-1],[0,927,178,102,-1,-1],[179,927,178,102,-1,-1],[0,1030,178,102,-1,-1],[179,1030,178,101,-1,0],[179,1133,178,99,-1,2],[0,1233,171,93,2,5],[138,1327,130,70,23,17]]},"assets/sprites/fx/ma_bao_an.png":{"pack":"assets/sprites/fx/trim/ma_bao_an.png","w":2048,"h":568,"f":[[0,0,130,188,47,7],[131,0,130,188,47,7],[262,0,130,188,47,7],[393,0,130,188,47,7],[524,0,130,188,47,7],[655,0,130,188,47,7],[786,0,130,188,47,7],[917,0,130,188,47,7],[1048,0,130,188,47,7],[1179,0,130,188,47,7],[1310,0,130,188,47,7],[1441,0,130,188,47,7],[1572,0,130,188,47,7],[1703,0,130,188,47,7],[1834,0,130,188,47,7],[0,189,130,188,47,7],[131,189,130,188,47,7],[262,189,130,188,47,7],[393,189,130,188,47,7],[524,189,130,188,47,7],[655,189,130,188,47,7],[786,189,130,188,47,7],[917,189,130,188,47,7],[1048,189,130,188,47,7],[1179,189,130,188,47,7],[1310,189,130,188,47,7],[1441,189,130,188,47,7],[1572,189,130,188,47,7],[1703,189,130,188,47,7],[1834,189,130,188,47,7],[0,378,130,188,47,7],[131,378,130,188,47,7],[262,378,130,188,47,7],[393,378,130,188,47,7],[524,378,130,188,47,7],[655,378,130,188,47,7],[786,378,130,188,47,7],[917,378,130,188,47,7],[1048,378,130,188,47,7],[1179,378,130,188,47,7],[1310,378,129,188,48,7],[1440,378,129,186,48,8],[1570,378,125,180,49,12],[1696,378,124,178,50,13],[1821,378,120,170,52,19],[1942,378,100,139,63,42],[0,0,0,0,0,0],[0,0,0,0,0,0]]},"assets/sprites/fx/ma_bao_an_add.png":{"pack":"assets/sprites/fx/trim/ma_bao_an_add.png","w":2048,"h":1073,"f":[[0,0,225,225,-1,-1],[226,0,225,225,-1,-1],[452,0,225,225,-1,-1],[678,0,225,225,-1,-1],[904,0,225,225,-1,-1],[1130,0,225,225,-1,-1],[1356,0,225,225,-1,-1],[1582,0,225,225,-1,-1],[1808,0,223,223,0,0],[0,226,221,221,1,1],[222,226,217,218,2,3],[440,226,214,213,4,5],[655,226,206,207,8,8],[862,226,206,207,8,8],[1069,226,206,207,8,8],[1276,226,210,207,8,8],[1487,226,207,207,8,8],[1695,226,210,207,8,8],[0,448,216,207,8,8],[217,448,219,207,5,8],[437,448,222,207,2,8],[660,448,210,207,8,8],[871,448,209,207,8,8],[1081,448,216,207,8,8],[1298,448,219,207,5,8],[1518,448,223,207,1,8],[1742,448,208,207,8,8],[0,656,215,207,8,8],[216,656,216,207,8,8],[433,656,219,207,5,8],[653,656,222,207,2,8],[876,656,206,207,8,8],[1083,656,206,207,8,8],[1290,656,206,207,8,8],[1497,656,206,207,8,8],[1704,656,206,207,8,8],[0,864,206,207,8,8],[207,864,206,207,8,8],[414,864,206,207,8,8],[621,864,205,207,8,8],[827,864,203,202,9,11],[1031,864,195,195,14,14],[1227,864,186,186,18,19],[1414,864,168,170,27,28],[1583,864,137,139,43,43],[1721,864,36,39,93,93],[0,0,0,0,0,0],[0,0,0,0,0,0]]},"assets/sprites/fx/cat_tuong.png":{"pack":"assets/sprites/fx/trim/cat_tuong.png","w":512,"h":427,"f":[[328,372,47,39,27,31],[280,372,47,40,27,31],[61,372,48,44,27,27],[0,372,60,53,20,18],[294,305,90,60,14,15],[385,305,90,60,14,15],[0,305,97,66,9,13],[98,305,97,66,9,13],[196,305,97,66,9,13],[313,231,103,71,3,12],[105,231,103,72,3,11],[209,231,103,72,3,11],[206,155,104,73,2,10],[311,155,104,73,2,10],[0,231,104,73,2,10],[102,155,103,74,2,9],[390,78,101,75,3,9],[0,155,101,75,3,9],[99,0,99,76,5,8],[199,0,99,76,5,8],[299,0,99,76,5,8],[0,0,98,77,7,7],[399,0,98,76,8,8],[0,78,98,76,8,8],[99,78,96,76,10,8],[196,78,96,76,10,8],[293,78,96,76,10,8],[110,372,84,42,18,9],[195,372,84,42,18,9],[0,0,0,0,0,0]]},"assets/sprites/fx/cat_tuong_add.png":{"pack":"assets/sprites/fx/trim/cat_tuong_add.png","w":1024,"h":182,"f":[[719,101,90,67,11,19],[419,101,101,76,6,14],[472,0,112,90,0,5],[0,0,117,100,-1,-1],[118,0,117,100,-1,-1],[236,0,117,100,-1,-1],[354,0,117,98,-1,-1],[620,101,98,71,5,9],[521,101,98,72,5,9],[689,0,100,83,4,-1],[790,0,102,83,3,-1],[585,0,103,84,3,-1],[893,0,101,81,5,-1],[0,101,94,79,9,-1],[95,101,95,79,9,-1],[191,101,74,77,29,-1],[266,101,75,77,29,-1],[342,101,76,77,29,-1],[810,101,74,61,29,11],[885,101,40,24,36,33],[926,101,40,24,36,33],[967,101,12,13,64,44],[980,101,12,13,64,44],[993,101,12,12,64,44],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]},"assets/sprites/fx/thao_duoc.png":{"pack":"assets/sprites/fx/trim/thao_duoc.png","w":256,"h":504,"f":[[174,444,15,25,65,60],[158,444,15,27,65,58],[110,444,47,51,35,52],[112,201,51,60,34,43],[0,0,58,70,29,33],[59,0,62,69,25,34],[122,0,63,68,24,34],[186,0,64,68,24,34],[0,71,64,67,24,34],[65,71,63,65,25,34],[129,71,62,62,26,34],[192,71,62,62,26,34],[164,201,62,60,26,34],[55,324,60,59,28,34],[0,263,56,60,32,34],[57,263,56,60,32,34],[0,139,56,61,32,34],[57,139,55,61,32,34],[113,139,55,61,32,34],[169,139,55,61,32,34],[0,201,55,61,32,34],[56,201,55,61,32,34],[114,263,55,60,32,34],[170,263,54,60,32,34],[0,324,54,60,32,34],[116,324,54,58,32,33],[171,324,53,58,33,33],[0,385,54,58,32,33],[55,385,54,58,32,33],[110,385,54,58,32,33],[165,385,54,58,32,33],[0,444,54,58,32,33],[55,444,54,58,32,33]]},"assets/sprites/fx/thao_duoc_add.png":{"pack":"assets/sprites/fx/trim/thao_duoc_add.png","w":768,"h":299,"f":[[683,214,66,44,24,59],[0,214,67,83,24,20],[598,0,91,98,11,11],[432,0,95,103,9,7],[332,0,99,104,7,7],[115,0,105,112,4,1],[221,0,110,112,1,1],[0,0,114,115,-1,-1],[528,0,69,100,30,-1],[248,116,70,96,30,0],[0,116,83,97,22,0],[84,116,83,97,22,0],[168,116,79,97,17,1],[319,116,80,95,16,2],[400,116,85,92,11,2],[486,116,84,87,11,7],[571,116,102,85,16,8],[674,116,93,84,10,9],[163,214,94,68,8,17],[68,214,94,70,8,15],[258,214,93,64,7,17],[352,214,92,64,8,15],[445,214,88,57,9,22],[534,214,86,57,9,21],[621,214,61,53,13,20],[750,214,5,6,69,58],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]},"assets/sprites/fx/kim_o_phu.png":{"pack":"assets/sprites/fx/trim/kim_o_phu.png","w":486,"h":872,"f":[[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[408,816,17,13,323,96],[389,816,18,14,329,95],[295,816,93,50,277,64],[198,816,96,52,276,63],[0,706,98,54,275,62],[99,706,98,54,275,62],[198,706,97,54,394,64],[0,600,267,105,334,23],[0,125,336,119,331,8],[0,364,387,117,329,6],[0,482,432,117,324,6],[0,0,460,124,329,6],[0,245,484,118,332,6],[268,600,98,55,742,70],[367,600,98,55,761,70],[296,706,98,54,776,71],[0,761,98,54,787,71],[99,761,98,54,792,71],[198,761,98,54,792,71],[297,761,98,54,792,71],[0,816,98,54,792,71],[99,816,98,54,792,71]]},"assets/sprites/fx/kim_o_phu_add.png":{"pack":"assets/sprites/fx/trim/kim_o_phu_add.png","w":2048,"h":1032,"f":[[1055,905,43,78,271,62],[1099,905,43,76,271,63],[851,905,44,79,270,61],[896,905,44,79,270,61],[941,905,44,79,270,61],[986,905,68,79,270,61],[388,905,77,102,270,50],[1784,597,127,139,247,31],[1812,406,151,177,236,11],[0,206,166,199,229,0],[0,0,177,205,224,-1],[1627,406,184,187,221,17],[772,406,193,189,219,15],[966,406,190,189,219,15],[1157,406,193,189,214,15],[1351,406,275,189,212,15],[1059,206,482,190,115,14],[0,406,771,190,-1,14],[178,0,891,203,-1,1],[1070,0,891,203,-1,1],[167,206,891,191,-1,1],[0,597,891,172,-1,1],[892,597,891,152,-1,3],[0,770,891,134,-1,3],[892,770,891,127,-1,3],[0,905,387,125,494,5],[466,905,384,102,502,29],[1143,905,110,57,776,73],[1254,905,112,57,774,73],[1367,905,112,57,774,73],[1480,905,107,57,779,73]]},"assets/sprites/fx/kim_long_phu.png":{"pack":"assets/sprites/fx/trim/kim_long_phu.png","w":768,"h":464,"f":[[440,203,104,87,8,1],[545,203,104,87,8,1],[628,0,122,100,6,1],[412,292,128,84,8,20],[541,292,117,82,18,23],[0,380,117,82,18,23],[250,0,129,103,1,31],[122,0,127,104,0,41],[391,107,129,90,-1,52],[521,107,129,90,-1,52],[266,380,136,76,0,62],[118,380,147,79,2,59],[0,292,155,87,1,55],[156,292,155,87,1,55],[234,107,156,91,2,51],[0,203,145,88,6,45],[146,203,146,88,5,41],[293,203,146,88,5,41],[0,107,130,95,21,28],[0,0,121,106,26,11],[380,0,123,102,23,1],[504,0,123,102,23,1],[131,107,102,94,26,1],[312,292,99,85,30,1],[403,380,96,75,28,1],[500,380,96,75,28,1],[597,380,67,57,54,1],[665,380,49,38,74,1],[0,0,0,0,0,0]]},"assets/sprites/fx/kim_long_phu_add.png":{"pack":"assets/sprites/fx/trim/kim_long_phu_add.png","w":1024,"h":239,"f":[[634,0,91,78,17,1],[726,0,91,78,17,1],[369,94,106,70,15,27],[131,169,111,67,17,28],[407,169,99,65,28,32],[507,169,99,65,28,32],[216,0,113,89,9,40],[437,0,110,88,8,49],[0,94,112,74,6,63],[113,94,112,74,6,63],[607,169,119,63,8,71],[727,169,132,63,9,67],[476,94,141,70,8,62],[618,94,141,70,8,62],[226,94,142,73,9,58],[760,94,130,70,13,53],[891,94,130,68,14,51],[0,169,130,68,14,51],[818,0,115,77,28,37],[330,0,106,89,33,20],[0,0,107,93,31,1],[108,0,107,93,31,1],[548,0,85,85,34,1],[934,0,82,76,39,1],[243,169,81,67,36,1],[325,169,81,67,36,1],[860,169,49,47,63,1],[910,169,33,29,82,1],[0,0,0,0,0,0]]}};

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #13: Assets, PRIO, lane, started
// ============================================================================
!function (e) {
    "use strict";
    var t = e.ASSET_MANIFEST || null, n = e.ASSET_VERSIONS || null, s = e.Assets = { images: {}, missing: [], pending: 0, ready: !1, TIMEOUT_MS: 15e3, HEAVY_BYTES: 65536, BUDGET_BYTES: 25165824, MAX_PARALLEL: 6, PREFETCH_PARALLEL: 2, GUESS_BYTES: 24576, REQUEST_COST: 6144 }, a = s.PRIO = { CRITICAL: 0, NORMAL: 1, PREFETCH: 2 }, r = [[], [], []], i = {}, o = 0;
    function u() { for (var e = 0; e < r.length; e++)
        for (; r[e].length;) {
            // Neighbor-map warming must leave download slots available for a
            // newly entered map or an effect requested by active gameplay.
            if (e === a.PREFETCH && o >= Math.max(1, Math.min(s.PREFETCH_PARALLEL, s.MAX_PARALLEL - 1))) return null;
            var t = r[e].shift();
            if (t.lane === e && !t.started)
                return t;
        } return null; }
    function p() { for (; o < s.MAX_PARALLEL;) {
        var e = u();
        if (!e)
            return;
        g(e);
    } }
    function h(n) { var s = e.ASSET_TRIM && e.ASSET_TRIM[n]; return !s || t && !Object.prototype.hasOwnProperty.call(t, s.pack) ? n : s.pack; }
    function g(e) { e.started = !0, o++; var t, r, i = new Image; "fetchPriority" in i && (i.fetchPriority = e.lane === a.CRITICAL ? "high" : e.lane === a.PREFETCH ? "low" : "auto"), i.onload = function () { l(e, i); }, i.onerror = function () { c(e.path), l(e, null); }, e.timer = setTimeout(function () { console.warn("[PNTT] Nạp quá lâu, bỏ qua: " + e.path), i.onload = i.onerror = null, i.src = "", c(e.path), l(e, null); }, s.TIMEOUT_MS), i.src = (t = h(e.path), (r = n && n[t]) ? t + "?v=" + r : t); }
    function l(e, t) { if (!e.done) {
        e.done = !0, e.timer && (clearTimeout(e.timer), e.timer = 0), o--, s.pending--, s.images[e.path] = t, delete i[e.path];
        if (t) {
            var a = s.missing.indexOf(e.path);
            a >= 0 && s.missing.splice(a, 1);
        }
        for (var n = 0; n < e.waiting.length; n++)
            e.waiting[n](t);
        p();
    } }
    function c(e) { s.images[e] = null, s.missing.indexOf(e) < 0 && s.missing.push(e); }
    function f(e) { for (var t = {}, n = [], s = 0; s < e.length; s++) {
        var a = e[s];
        a && !t[a] && (t[a] = 1, n.push(a));
    } return n; }
    s.fxTrim = function (t) { var n = e.ASSET_TRIM && e.ASSET_TRIM[t]; return n && h(t) === n.pack ? n : null; }, s.loadImage = function (e, n) { var o = null == n ? a.NORMAL : n; return new Promise(function (n) { if (e)
        if (Object.prototype.hasOwnProperty.call(s.images, e))
            n(s.images[e]);
        else {
            if (t && !Object.prototype.hasOwnProperty.call(t, e))
                return c(e), void n(null);
            var a = i[e];
            if (a)
                return o < a.lane && !a.started && (a.lane = o, r[o].push(a), p()), void a.waiting.push(n);
            a = i[e] = { path: e, lane: o, started: !1, waiting: [n] }, s.pending++, r[o].push(a), p();
        }
    else
        n(null); }); }, s.bytesOf = function (e) { if (t) {
        var n = t[e];
        return null == n ? 0 : n;
    } return s.GUESS_BYTES; }, s.isHeavy = function (e) { return s.bytesOf(e) >= s.HEAVY_BYTES; }, s.load = function (e, n) { var a = (n = n || {}).onProgress || null, r = function (e) { for (var n = [], a = 0; a < e.length; a++) {
        var r = e[a];
        r && (Object.prototype.hasOwnProperty.call(s.images, r) || (!t || Object.prototype.hasOwnProperty.call(t, r) ? n.push(r) : c(r)));
    } return n; }(f(e || [])); if (!r.length)
        return a && a(1), Promise.resolve([]); var i, o = 0; for (i = 0; i < r.length; i++)
        o += s.bytesOf(r[i]) + s.REQUEST_COST; o <= 0 && (o = 1); var u = 0, p = []; return a && a(0), Promise.all(r.map(function (e) { return s.loadImage(e, n.priority).then(function (t) { return u += s.bytesOf(e) + s.REQUEST_COST, t && p.push(e), a && a(Math.min(1, u / o)), t; }); })).then(function () { return a && a(1), p; }); };
    // A failed critical bundle must reach the loading screen's retry action.
    // Only paths accepted by the manifest are required: legacy layer settings
    // deliberately use procedural art and must never turn into network calls.
    s.loadRequired = function (e, n) {
        var a = f(e || []).filter(function (e) { return !t || Object.prototype.hasOwnProperty.call(t, e); });
        for (var r = 0; r < a.length; r++)
            s.images[a[r]] === null && delete s.images[a[r]];
        return s.load(a, n).then(function (e) {
            var t = a.filter(function (e) { return !s.images[e]; });
            if (t.length) {
                var n = new Error("Không tải được tài nguyên trò chơi. Kiểm tra kết nối rồi thử lại.");
                n.assetPaths = t;
                throw n;
            }
            return e;
        });
    };
    var _ = {};
    s.giaiMaDang = 0, s.dangGiaiMa = function (e) { return s.giaiMaDang > 0 && !!_[e]; }, s.predecode = function (e) { return s.load(e).then(function () { return Promise.all((e || []).map(function (e) { var t, n = s.images[e]; if (!n || "undefined" != typeof ImageBitmap && n instanceof ImageBitmap)
        return null; if (_[e])
        return _[e]; t = "function" == typeof createImageBitmap ? createImageBitmap(n).then(function (t) { if (s.images[e] === n)
        s.images[e] = t; else if (t && "function" == typeof t.close)
        try { t.close(); } catch (e) { } }, function () { return null; }) : n.decode ? n.decode().catch(function () { return null; }) : Promise.resolve(null), _[e] = t, s.giaiMaDang++; var a = function () { delete _[e], s.giaiMaDang--; }; return t.then(a, a), t; })); }); }, s.loadFx = function (t) { if (e.USE_EXTERNAL_ASSETS) {
        for (var n = [], a = Array.isArray(t) ? t : [t], r = 0; r < a.length; r++) {
            var o = a[r];
            !o || i[o] || _[o] || Object.prototype.hasOwnProperty.call(s.images, o) || n.push(o);
        }
        n.length && s.predecode(n).then(function () { s.idle(function () { try {
            m || (m = document.createElement("canvas").getContext("2d")), m.canvas.width = 1, m.canvas.height = 1;
            for (var e = 0; e < n.length; e++) {
                var t = s.images[n[e]];
                t && m.drawImage(t, 0, 0, 1, 1, 0, 0, 1, 1);
            }
        }
        catch (e) { } }); });
    } };
    var m = null;
    function d(e) { var t = /^assets\/objects\/(.+)\.png$/.exec(e || ""); return t ? t[1] : null; }
    s.get = function (t) { return e.USE_EXTERNAL_ASSETS && t && s.images[t] || null; }, s.layerSheet = function (t, n) { if (!e.USE_EXTERNAL_ASSETS)
        return null; var a = e.PATHS[t]; return a ? s.get(a[n]) : null; }, s.objectPath = function (e) { return "assets/objects/" + e + ".png"; }, s.tilePath = function (e) { return "assets/tiles/tile_" + e + ".png"; }, s.mobPath = function (e) { return "assets/sprites/mob/" + e + ".png"; }, s.itemPath = function (e) { return "assets/items/icon_" + e + ".png"; }, s.object = function (e) { return s.get(s.objectPath(e)); }, s.tile = function (e) { return s.get(s.tilePath(e)); }, s.mob = function (e) { return s.get(s.mobPath(e)); }, s.item = function (e) { return s.get(s.itemPath(e)); }, s.coreBundle = function () { var t, n, a, r = [], i = ["BODY", "OUTFIT", "HAIR", "AURA"]; for (t = 0; t < i.length; t++)
        for (n in a = e.PATHS[i[t]])
            a[n] && r.push(a[n]); var o = e.BACKGROUND_AURAS || {}; for (n in o) {
        var u = o[n].variants || [];
        for (t = 0; t < u.length; t++)
            u[t] && u[t].path && r.push(u[t].path);
    } e.PATHS.TILESET && r.push(e.PATHS.TILESET), e.PATHS.OBJECTS && r.push(e.PATHS.OBJECTS), r.push("assets/objects/nguhanhthao_plot.png"), r.push("assets/objects/herb_plot_sheet.png"); var p = e.Tileset; if (p && p.index)
        for (n in p.index)
            r.push(s.tilePath(n)); var h = {}; for (n in e.ITEMS || {})
        if ("bi_tich" !== e.ITEMS[n].type) {
            var g = e.ITEMS[n].icon;
            g && !h[g] && (h[g] = 1, r.push(s.itemPath(g)));
        } for (t = 0; t < 2; t++) {
        var l = 0 === t ? "truc_co_thao" : "co_bich_moc";
        h[l] || (h[l] = 1, r.push(s.itemPath(l)));
    } var c = e.itemIconArtPaths ? e.itemIconArtPaths() : []; for (t = 0; t < c.length; t++)
        r.push(c[t]); var _ = ["tu-dong", "mail", "gear", "sect", "event", "phi-hanh", "doi", "toa"]; for (t = 0; t < _.length; t++)
        r.push("assets/ui/hud-icons/icon-hud-" + _[t] + ".png"); r.push("assets/weapons/luc-doc-cham.png"), r.push("assets/weapons/phi-dao.png"), r.push("assets/sprites/fx/phi_dao_xuyen.png"), r.push("assets/weapons/huyet-kiem.png"), r.push("assets/weapons/bich-nguc-ta-dao.png"), r.push("assets/weapons/bich-nguc-linh-khi.png"), r.push("assets/sprites/fx/bich_nguc_ta_dao_giang.png"), r.push("assets/sprites/fx/am_hon.png"), r.push("assets/sprites/fx/kiem_linh.png"), r.push("assets/sprites/fx/huyet_hon.png"), r.push("assets/weapons/bang-linh-kiem.png"), r.push("assets/weapons/hoa-linh-kiem.png"), r.push("assets/weapons/huyet-ma-liem.png"), r.push("assets/sprites/costumes/chu-sa-y-64/full-sheet.png"), r.push("assets/sprites/costumes/ngan-ho-y-64/full-sheet.png"), r.push("assets/sprites/costumes/bach-y-64/full-sheet.png"), r.push("assets/sprites/costumes/hac-y-64/full-sheet.png"), r.push("assets/sprites/costumes/quan-dui-den-64/full-sheet.png"), r.push("assets/sprites/costumes/nu-ao-quay-den-64/full-sheet.png"), r.push("assets/weapons/truc-con.png"), r.push("assets/weapons/luc-tinh-kiem.png"), r.push("assets/sprites/fx/sao_ngoc_luu_streak_add.png"), r.push("assets/sprites/fx/sao_ngoc_luu_burst_add.png"), r.push("assets/sprites/fx/truc_con_action2.png"), r.push("assets/sprites/fx/truc_con_action2_add.png"), r.push("assets/sprites/fx/huyet_ma_liem_daoguang.png"), r.push("assets/sprites/fx/huyet_ma_liem_fore.png"), r.push("assets/sprites/mount/ngua_hac_tho_2.png"), r.push("assets/sprites/mount/hac_tien.png"), r.push("assets/sprites/mount/phi_hanh_ho_lo.png"), r.push("assets/sprites/mount/kim_phi_kiem.png"), r.push("assets/sprites/mount/tham_than.png"), r.push("assets/sprites/mount/huyet_nguyet_ung.png"), r.push("assets/sprites/fx/loi_nhap_nhay_114.png"), r.push("assets/sprites/fx/huyet_kiem_blue.png"), r.push("assets/sprites/fx/huyet_kiem_purple.png"), r.push("assets/sprites/fx/huyet_kiem_red.png"), r.push("assets/sprites/fx/effect_skill1_jian.png"), r.push("assets/sprites/fx/effect_skill1_jianzhen.png"), r.push("assets/sprites/fx/bang_kiem_luan_bf.png"), r.push("assets/sprites/fx/bang_kiem_luan_jz.png"), r.push("assets/sprites/fx/bang_kiem_luan_sword.png"); var m = e.ObjectArt; if (m)
        for (n in m.defs)
            if (!m.defs[n].noExternal) {
                var d = s.objectPath(n);
                s.isHeavy(d) || r.push(d);
            } return f(r); }, s.mapBundle = function (t) { if (!t)
        return []; var n, a, r = [], i = e.TileMap && e.TileMap.objectNames ? e.TileMap.objectNames(t) : [], o = e.ObjectArt; for (n = 0; n < i.length; n++) {
        var u = o && o.defs[i[n]];
        u && u.noExternal || r.push(s.objectPath(i[n]));
    } var p = (t.napQuai || []).map(function (e) { return { type: e }; }), h = [t.enemies || [], t.critters || [], p]; for (n = 0; n < h.length; n++)
        for (a = 0; a < h[n].length; a++) {
            var g = h[n][a].type;
            if (g) {
                var l = e.ENEMY_DEFS && e.ENEMY_DEFS[g];
                if (!l || !l.giaoLong) {
                    r.push(l && l.thanDa ? "assets/sprites/mob/thach_than.png" : s.mobPath(l && l.anhMob || g));
                    var c = e.ENEMY_DEFS && e.ENEMY_DEFS[g];
                    if (c && c.bienDi && c.bienDi.anhMob && r.push(s.mobPath(c.bienDi.anhMob)), c && c.ngang && c.ngang.anh && r.push(s.mobPath(c.ngang.anh)), c && c.ngoaiHinh && e.SpriteFactory && e.SpriteFactory.bo64Duong)
                        for (var _ = 0; _ < c.ngoaiHinh.length; _++)
                            r = r.concat(e.SpriteFactory.bo64Duong(c.ngoaiHinh[_]));
                    c && c.fireNova && r.push("assets/sprites/fx/no_lua.png"), c && c.fireSheet && c.fireSheet.path && r.push(c.fireSheet.path);
                }
            }
        } var m = t.props || []; for (n = 0; n < m.length; n++) {
        var d = m[n].npcSprite, v = d && d.paths;
        if (v)
            for (a = 0; a < v.length; a++)
                v[a] && r.push(v[a]);
    } if (e.PondFish && e.PondFish.assetPaths) {
        var b = e.PondFish.assetPaths(t.id);
        for (n = 0; n < b.length; n++)
            r.push(b[n]);
    } return "thien_dao_khuyet" === t.id && r.push("assets/objects/tam_gioi_clouds.png"), "bat_quai_thach_phan" === t.id && r.push("assets/objects/tlg_dai_dien.png", "assets/objects/tlg_pho_lau.png", "assets/objects/tlg_thap.png", "assets/objects/tlg_thuy_dinh.png", "assets/objects/tlg_mon_tay.png", "assets/objects/tlg_mon_nam.png", "assets/objects/tlg_cho.png", "assets/objects/tlg_thap_canh.png", "assets/objects/tlg_lao_sau.png", "assets/objects/tlg_lao_truoc.png"), "lam_lang" === t.id && r.push("assets/objects/llv_nha.png", "assets/objects/llv_gieng.png", "assets/objects/llv_cong_rao.png", "assets/objects/llv_lao.png"), "hac_thi" === t.id && r.push("assets/objects/htv_sap_den.png", "assets/objects/htv_quay.png", "assets/objects/htv_dai_dau_gia.png", "assets/objects/htv_long_thu.png"), t.terrace && r.push("assets/objects/tham_nui_co_bui.png"), f(r); };
    var v = {}, b = {}, E = 0, S = null;
    function T() { var e = {}, t = 0; for (var n in v)
        for (var a = 0; a < v[n].length; a++) {
            var r = v[n][a];
            e[r] || (e[r] = 1, s.images[r] && (t += s.bytesOf(r)));
        } return t; }
    function y(t) { if (!s.images[t])
        return 0; var n = s.bytesOf(t); delete s.images[t]; var a = d(t); return a && e.ObjectArt && e.ObjectArt.forget && e.ObjectArt.forget(a), n; }
    function P(e, t, n) { if (e) {
        for (var a = [], r = 0; r < t.length; r++)
            s.isHeavy(t[r]) && a.push(t[r]);
        a.length && (v[e] = f((v[e] || []).concat(a)), n ? b[e] = ++E : null == b[e] && (b[e] = 0));
    } }
    function A(e) { for (var t in v)
        if (v[t].indexOf(e) >= 0)
            return !0; return !1; }
    function j() { var e = 0; for (var n in s.images)
        s.images[n] && e++; console.info("[PNTT] Tài nguyên: đang giữ " + e + " ảnh (" + (T() / 1048576).toFixed(2) + " MB thuộc gói bản đồ)" + (t ? "" : " — CHƯA CÓ assets/manifest.js, chạy `node tools/gen_asset_manifest.js` để nạp lười đúng cách") + ". Gõ PNTT.Assets.debugState() để xem chi tiết."); }
    s.heldBytes = T, s.nhaNeuThua = function (e) { return !e || A(e) ? 0 : y(e); }, s.trim = function () { if (T() <= s.BUDGET_BYTES)
        return 0; var e = Object.keys(v).filter(function (e) { return e !== S; }); e.sort(function (e, t) { return (b[e] || 0) - (b[t] || 0); }); for (var t = 0, n = 0; n < e.length && T() > s.BUDGET_BYTES; n++) {
        var a = e[n], r = v[a];
        delete v[a], delete b[a];
        for (var i = 0; i < r.length; i++)
            A(r[i]) || (t += y(r[i]));
    } return t; }, s.ensureMap = function (t, n, o) { if (!t || !e.USE_EXTERNAL_ASSETS)
        return n && n(1), Promise.resolve([]); var r = s.mapBundle(t); return P(t.id, r, !0), (o ? s.loadRequired : s.load)(r, { priority: a.CRITICAL, onProgress: n }).then(function (t) { for (var n = 0; n < t.length; n++) {
        var a = d(t[n]);
        a && e.ObjectArt && e.ObjectArt.forget && e.ObjectArt.forget(a);
    } return function (e) { if ("function" != typeof createImageBitmap)
        return Promise.resolve(); for (var t = [], n = 0; n < e.length; n++) {
        var a = e[n];
        0 === a.indexOf("assets/sprites/mob/") && s.images[a] && s.bytesOf(a) >= 204800 && t.push(a);
    } if (!t.length)
        return Promise.resolve(); var r = new Promise(function (e) { setTimeout(e, 1500); }); return Promise.race([s.predecode(t), r]); }(r).then(function () { return t; }); }); }, s.pinMap = function (e) { return S = e || null, e && (b[e] = ++E), s.trim(); }, s.prefetchNeighbors = function (t, n) { if (!t || !e.USE_EXTERNAL_ASSETS)
        return Promise.resolve([]); if ((r = "undefined" != typeof navigator && navigator.connection) && (r.saveData || /(^|-)2g$/.test(r.effectiveType || "")))
        return Promise.resolve([]); for (var r, i = function (t, n) { var s = {}, a = [], r = [t]; s[t.id] = 1; for (var i = 0; i < n; i++) {
        for (var o = [], u = 0; u < r.length; u++)
            for (var p = r[u].portals || [], h = 0; h < p.length; h++) {
                var g = p[h].toMap;
                if (g && !s[g]) {
                    s[g] = 1, a.push(g);
                    var l = e.MapData && e.MapData.get ? e.MapData.get(g) : null;
                    l && o.push(l);
                }
            }
        if (!(r = o).length)
            break;
    } return a; }(t, n || 1), o = [], u = 0; u < i.length; u++) {
        var p = e.MapData && e.MapData.get ? e.MapData.get(i[u]) : null;
        if (p) {
            var h = s.mapBundle(p);
            P(p.id, h, !1), o = o.concat(h);
        }
    } return s.load(o, { priority: a.PREFETCH }); }, s.idle = function (e, t) { "function" == typeof requestIdleCallback ? requestIdleCallback(e, { timeout: 2e3 }) : setTimeout(e, t || 400); }, s.loadCore = function (t) { return s.ready = !1, e.USE_EXTERNAL_ASSETS ? s.loadRequired(s.coreBundle(), { priority: a.CRITICAL, onProgress: t }).then(function (e) { return s.ready = !0, j(), e; }) : (s.ready = !0, t && t(1), Promise.resolve([])); }, s.preload = function () { if (!e.USE_EXTERNAL_ASSETS)
        return s.ready = !0, Promise.resolve(); var t = s.coreBundle(); for (var n in e.MapData || {}) {
        var r = e.MapData[n];
        r && r.id && r.ground && (t = t.concat(s.mapBundle(r)));
    } return s.loadRequired(t, { priority: a.CRITICAL }).then(function () { s.ready = !0, j(); }); }, s.debugState = function () { var e = 0; for (var n in s.images)
        s.images[n] && e++; return { manifest: !!t, loaded: e, missing: s.missing.length, pending: s.pending, active: o, queued: r[0].length + r[1].length + r[2].length, pinned: S, heldMaps: Object.keys(v), heldBytes: T() }; }, s.debugReset = function () { s.images = {}, s.missing = [], s.pending = 0, s.ready = !1, r = [[], [], []], i = {}, o = 0, v = {}, b = {}, E = 0, S = null, _ = {}, s.giaiMaDang = 0; };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #14: DanhHieu, DOI_CD_MS, NOI_MS, DS
// ============================================================================
!function () {
    "use strict";
    var n = __ns_.DanhHieu = {}, a = "danh_hieu_";
    n.DOI_CD_MS = 3e3, n.NOI_MS = 216e5, n.DS = [{ id: "thuong_nhan", ten: "Thượng Nhân", sang: "#f7ad45", nen: "#d9761a", toi: "#99480b", vien: "#3f1c04", mauChu: ["#fff6d6", "#ffc053", "#f27a10"], vienChu: "#a02c04", vienNgoai: "#2c0b00", quang: "#ff8a1e", hat: "#ffeeb0", kieu: "thoi" }, { id: "chan_nhan", ten: "Chân Nhân", sang: "#43d3c3", nen: "#149089", toi: "#0a5c5c", vien: "#032a2b", mauChu: ["#f2fffc", "#7af0de", "#14ad9e"], vienChu: "#06606a", vienNgoai: "#011d22", quang: "#2fe3cf", hat: "#c4faf0", kieu: "tron" }, { id: "cu_si", ten: "Cư Sĩ", sang: "#93d263", nen: "#4f9a33", toi: "#2c651d", vien: "#12300a", mauChu: ["#fbffe8", "#bdf27e", "#55b532"], vienChu: "#1f5e14", vienNgoai: "#082004", quang: "#86e553", hat: "#e4f8ae", kieu: "tron" }, { id: "lao_ma", ten: "Lão Ma", sang: "#b72c37", nen: "#7c1320", toi: "#3c0710", vien: "#160104", mauChu: ["#ffe9e0", "#ff7563", "#d41a2a"], vienChu: "#560410", vienNgoai: "#120003", quang: "#ff2a3a", hat: "#ff6a52", kieu: "thoi" }, { id: "lao_quai", ten: "Lão Quái", sang: "#9d5ddb", nen: "#6a2ea8", toi: "#3c156b", vien: "#1a0533", mauChu: ["#f8eeff", "#d29cff", "#9442ea"], vienChu: "#3a0e78", vienNgoai: "#10022a", quang: "#a6ff4e", hat: "#b9ff70", kieu: "tron" }, { id: "tien_tu", ten: "Tiên Tử", sang: "#ffa3cf", nen: "#e8649f", toi: "#b43774", vien: "#4f0f30", mauChu: ["#ffffff", "#ffc6e2", "#ff6aa9"], vienChu: "#a8215f", vienNgoai: "#3a061f", quang: "#ff9fcf", hat: "#fff2b0", kieu: "sao" }, { id: "lao_to", ten: "Lão Tổ", sang: "#ffe680", nen: "#dca521", toi: "#8c620b", vien: "#352202", mauChu: ["#fffbe2", "#ffe073", "#e69b12"], vienChu: "#9a1a08", vienNgoai: "#2a0602", quang: "#ffcf3a", hat: "#fff9d6", kieu: "sao" }, { id: "than_su", ten: "Thần Sư", sang: "#609fff", nen: "#2a62d0", toi: "#143688", vien: "#051433", mauChu: ["#f0fbff", "#8cd6ff", "#2b86ff"], vienChu: "#0d3a96", vienNgoai: "#030d2e", quang: "#4aa8ff", hat: "#ffe38f", kieu: "thoi" }, { id: "tinh_chu", ten: "Tinh Chủ", sang: "#3f43a3", nen: "#20226a", toi: "#0d0e36", vien: "#03031a", mauChu: ["#ffffff", "#d8dcff", "#9a9cff"], vienChu: "#3a2a9e", vienNgoai: "#0a0630", quang: "#8a7bff", hat: "#ffec80", kieu: "sao" }, { id: "ton_gia", ten: "Tôn Giả", sang: "#f7f9fc", nen: "#c3cede", toi: "#8391a7", vien: "#232b38", mauChu: ["#ffffff", "#f1f4f9", "#b4c0d4"], vienChu: "#4a5770", vienNgoai: "#10151f", quang: "#ffffff", hat: "#ffffff", kieu: "thoi" }, { id: "van_can_dieu_khach", ten: "Vạn Cân Điếu Khách", sang: "#5fc8e8", nen: "#1f7fae", toi: "#0f4a6e", vien: "#04202f", mauChu: ["#f4fdff", "#9fe6ff", "#2fa8e0"], vienChu: "#0b4a78", vienNgoai: "#021626", quang: "#5fd8ff", hat: "#e8fbff", kieu: "tron", obtain: "Hạng 1 bảng cá nặng nhất tuần — Câu Cá Vạn Cân." }, { id: "ngu_tien", ten: "Ngư Tiên", sang: "#7ff0c8", nen: "#2fae8a", toi: "#16705a", vien: "#06302a", mauChu: ["#ffffff", "#b8ffe6", "#3fd0a0"], vienChu: "#0e5e4a", vienNgoai: "#03201a", quang: "#8fffd8", hat: "#fff6c8", kieu: "sao", obtain: "Câu đủ mọi loài trong Ngư Phổ — Câu Cá Vạn Cân." }, { id: "con_bang_khach", ten: "Côn Bằng Khách", sang: "#ffd36a", nen: "#3a4fa8", toi: "#1c2766", vien: "#070b2a", mauChu: ["#fffbe8", "#ffe08a", "#ffb02e"], vienChu: "#22307a", vienNgoai: "#050820", quang: "#8fb0ff", hat: "#ffe9a8", kieu: "thoi", obtain: "Câu được một con cá trên 150.000 cân — Câu Cá Vạn Cân." }, { id: "tan_nien_khach", ten: "Tân Niên Khách", sang: "#ffd36a", nen: "#c0262c", toi: "#7a0e14", vien: "#2a0406", mauChu: ["#fffbe0", "#ffe07a", "#ffb02e"], vienChu: "#8a1018", vienNgoai: "#240204", quang: "#ff8a5a", hat: "#ffe9a8", kieu: "sao", obtain: "Có mặt trong game lúc Giao Thừa 2027 — sự kiện Tân Niên." }, { id: "de_nhat_tan_tu", ten: "Đệ Nhất Tán Tu", sang: "#d8e6f0", nen: "#8aa2b8", toi: "#4a5e72", vien: "#16202a", mauChu: ["#ffffff", "#dbe9f5", "#93b3cf"], vienChu: "#2e4660", vienNgoai: "#0a121c", quang: "#bfe0ff", hat: "#ffffff", kieu: "sao", coHan: 1 }, { id: "de_nhat_kiem_tu", ten: "Đệ Nhất Kiếm Tu", sang: "#ffe27a", nen: "#d4a017", toi: "#8a6508", vien: "#2e2002", mauChu: ["#fffbe6", "#ffe27a", "#e0a514"], vienChu: "#7a3c04", vienNgoai: "#241000", quang: "#ffd84a", hat: "#fff6c8", kieu: "sao", coHan: 1 }, { id: "de_nhat_the_tu", ten: "Đệ Nhất Thể Tu", sang: "#f0a466", nen: "#b8622a", toi: "#6e3410", vien: "#2a1104", mauChu: ["#fff2e4", "#ffb57a", "#d0692a"], vienChu: "#6a2408", vienNgoai: "#200802", quang: "#ff9a4a", hat: "#ffe0c0", kieu: "sao", coHan: 1 }, { id: "de_nhat_nho_tu", ten: "Đệ Nhất Nho Tu", sang: "#a6dcc6", nen: "#4f9a80", toi: "#2a5e4c", vien: "#0c261e", mauChu: ["#f4fffa", "#b6ecd6", "#5fb092"], vienChu: "#1c5442", vienNgoai: "#061a14", quang: "#9fe8cc", hat: "#f0ffe0", kieu: "sao", coHan: 1 }, { id: "de_nhat_thien_tu", ten: "Đệ Nhất Thiền Tu", sang: "#ffb366", nen: "#e07a1a", toi: "#93460a", vien: "#361803", mauChu: ["#fff8e8", "#ffc27a", "#f0821e"], vienChu: "#8a3006", vienNgoai: "#2a0c00", quang: "#ffa840", hat: "#fff0b8", kieu: "sao", coHan: 1 }, { id: "de_nhat_quy_tu", ten: "Đệ Nhất Quỷ Tu", sang: "#c88cff", nen: "#7d3fc4", toi: "#45197a", vien: "#18062e", mauChu: ["#fbf3ff", "#d9a8ff", "#9a4ff0"], vienChu: "#3c0d70", vienNgoai: "#0f0222", quang: "#b06bff", hat: "#e9d2ff", kieu: "sao", coHan: 1 }, { id: "de_nhat_mi_tu", ten: "Đệ Nhất Mị Tu", sang: "#ff9cc8", nen: "#e04d8e", toi: "#9a2358", vien: "#3c0a22", mauChu: ["#ffffff", "#ffb0d4", "#ff5a9e"], vienChu: "#901e54", vienNgoai: "#2e0418", quang: "#ff8cc4", hat: "#ffe6f2", kieu: "sao", coHan: 1 }, { id: "de_nhat_huyet_tu", ten: "Đệ Nhất Huyết Tu", sang: "#f27088", nen: "#b82440", toi: "#6e0c20", vien: "#26020a", mauChu: ["#fff0f0", "#ff8a9a", "#e0283e"], vienChu: "#5e0614", vienNgoai: "#1a0004", quang: "#ff3a52", hat: "#ffc4c4", kieu: "sao", coHan: 1 }, { id: "de_nhat_doc_tu", ten: "Đệ Nhất Độc Tu", sang: "#9ae878", nen: "#4ea52e", toi: "#286414", vien: "#0c2604", mauChu: ["#f6ffe8", "#b8f28a", "#5cc030"], vienChu: "#1e5a0a", vienNgoai: "#061a02", quang: "#9cff5a", hat: "#e4ffb0", kieu: "sao", coHan: 1 }, { id: "van_tong_chi_chu", ten: "Vạn Tông Chi Chủ", sang: "#f6d98a", nen: "#8a4fb0", toi: "#4c1f6a", vien: "#1c0630", mauChu: ["#fffdf0", "#ffe79a", "#f0b434"], vienChu: "#5a1a7a", vienNgoai: "#1a0428", quang: "#d48bff", hat: "#e9b8ff", kieu: "sao", coHan: 1 }, { id: "van_dao_chan_quan", ten: "Vấn Đạo Chân Quân", sang: "#fff3d8", nen: "#b8a274", toi: "#6e5c38", vien: "#241c0c", mauChu: ["#ffffff", "#fff6e0", "#dcc796"], vienChu: "#2a4058", vienNgoai: "#0a121c", quang: "#fff0c0", hat: "#bfe4ff", kieu: "tron", coHan: 1 }, { id: "hang_long_phuc_ho", ten: "Hàng Long Phục Hổ", sang: "#ff9a4a", nen: "#c23a14", toi: "#701a06", vien: "#280602", mauChu: ["#fff0b0", "#ff8f2e", "#c81e14"], vienChu: "#4a0606", vienNgoai: "#1a0202", quang: "#ff6a2a", hat: "#ffe27a", kieu: "thoi", coHan: 1 }, { id: "huyet_tay_sy_sach", ten: "Huyết Tẩy Sỹ Sách", sang: "#e8463c", nen: "#5e0a10", toi: "#2c0206", vien: "#120002", mauChu: ["#ffe2da", "#ff3d32", "#b00812"], vienChu: "#1c0003", vienNgoai: "#000000", quang: "#ff1414", hat: "#ff3a30", kieu: "thoi", coHan: 1 }, { id: "bat_son_cu_dinh", ten: "Bạt Sơn Cử Đỉnh", sang: "#e0b070", nen: "#8a6a3a", toi: "#4c3818", vien: "#1c1206", mauChu: ["#fff2d2", "#e0a860", "#8f5c24"], vienChu: "#1c4a3e", vienNgoai: "#061a14", quang: "#7ad0a8", hat: "#9fe6c4", kieu: "tron", coHan: 1 }, { id: "van_hoang_chien_than", ten: "Vạn Hoang Chiến Thần", sang: "#ffb070", nen: "#c04a20", toi: "#6a1e30", vien: "#1c0420", mauChu: ["#ffffff", "#ffd0a0", "#ff5a1e"], vienChu: "#2e0a40", vienNgoai: "#0c0216", quang: "#ff4a1a", hat: "#ffb06a", kieu: "sao", coHan: 1 }, { id: "ho_tong_than_tuong", ten: "Hộ Tông Thần Tướng", sang: "#dbe3ee", nen: "#8d2230", toi: "#4e0c18", vien: "#1e0206", mauChu: ["#ffffff", "#d4dde8", "#8ea6c4"], vienChu: "#7a1020", vienNgoai: "#1e0206", quang: "#ff8a7a", hat: "#ff9a8a", kieu: "thoi", coHan: 1 }, { id: "hu_khong_sat_than", ten: "Hư Không Sát Thần", sang: "#8fb8ff", nen: "#4a2aa0", toi: "#22104e", vien: "#0a0222", mauChu: ["#eafcff", "#7ae0ff", "#7a48f0"], vienChu: "#1a0a4e", vienNgoai: "#04001a", quang: "#7a4aff", hat: "#9ff0ff", kieu: "thoi", coHan: 1 }, { id: "tien_hoi_khoi_thu", ten: "Tiên Hội Khôi Thủ", sang: "#cfeaff", nen: "#4a7ab8", toi: "#233f6a", vien: "#08142a", mauChu: ["#ffffff", "#cfeaff", "#ffcf4a"], vienChu: "#1c3f7e", vienNgoai: "#06122c", quang: "#ffe08a", hat: "#fff0b0", kieu: "sao", coHan: 1 }], n.PHONG_VAN = { tong: "van_tong_chi_chu", tusi: "van_dao_chan_quan", boss: "hang_long_phuc_ho", hasat: "huyet_tay_sy_sach", dinh: "bat_son_cu_dinh", chientruong: "van_hoang_chien_than", tmc: "ho_tong_than_tuong", vetnut: "hu_khong_sat_than", daihoi: "tien_hoi_khoi_thu" };
    var f = Object.create(null);
    function e(n, a, f) { var e = n && n.danhHieuHan; if (!Array.isArray(e))
        return 0; for (var i = 0; i < e.length; i++)
        if (e[i] && e[i].id === a && e[i].han > f)
            return e[i].han; return 0; }
    function i(n, a, i) { var u = f[a]; if (!u)
        return !1; if (u.coHan)
        return e(n, a, i) > 0; var t = n && n.danhHieuCo; return Array.isArray(t) && t.indexOf(a) >= 0; }
    n.DS.forEach(function (n) { f[n.id] = n; }), n.def = function (n) { return f[n] || null; }, n.maVat = function (n) { return a + n; }, n.tuVat = function (f) { var e = String(f || ""); return 0 === e.indexOf(a) ? n.def(e.slice(10)) : null; }, n.hanCua = function (n, a, f) { return e(n, a, null == f ? Date.now() : f); }, n.co = function (n, a) { null == a && (a = Date.now()); var e = n && n.danhHieuCo, i = Array.isArray(e) ? e.filter(function (n) { return !!f[n] && !f[n].coHan; }) : [], u = n && n.danhHieuHan; return Array.isArray(u) && u.forEach(function (n) { n && f[n.id] && f[n.id].coHan && n.han > a && i.indexOf(n.id) < 0 && i.push(n.id); }), i; }, n.dang = function (n, a) { if (!n)
        return ""; null == a && (a = Date.now()); var f = n.danhHieuDeo; return f && i(n, f, a) || (f = n.danhHieuTruoc) && i(n, f, a) ? f : ""; }, n.trao = function (a, i, u, t, h) { var o = f[i]; if (!(a && o && o.coHan && u > 0))
        return !1; if (null == t && (t = Date.now()), u <= t)
        return !1; var c = e(a, i, t - n.NOI_MS) > 0, d = Array.isArray(a.danhHieuHan) ? a.danhHieuHan.filter(function (n) { return n && f[n.id] && n.han > t && n.id !== i; }) : []; if (d.push({ id: i, han: u }), a.danhHieuHan = d, c || h)
        return !1; var r = n.dang(a, t); return r && !f[r].coHan && (a.danhHieuTruoc = r), a.danhHieuDeo = i, !0; }, n.boHan = function (n, a) { var f = n && n.danhHieuHan; if (!Array.isArray(f))
        return !1; var e = f.filter(function (n) { return !(n && n.id === a); }); return e.length !== f.length && (n.danhHieuHan = e, !0); }, n.mo = function (a, e) { var i = n.tuVat(e); if (!i || i.coHan)
        return { ok: !1, why: "Không phải thẻ danh hiệu." }; if (!a.Inventory.has(e))
        return { ok: !1, why: "Không có thẻ này." }; var u = a.Quest.flags, t = Array.isArray(u.danhHieuCo) ? u.danhHieuCo.filter(function (n) { return !!f[n] && !f[n].coHan; }) : []; return t.indexOf(i.id) >= 0 ? { ok: !1, why: "Đã có danh hiệu này." } : (a.Inventory.remove(e, 1), u.danhHieuCo = t.concat(i.id), u.danhHieuDeo = i.id, u.danhHieuTruoc = "", { ok: !0, def: i }); }, n.thuHoi = function (a, f) { var e = a.Quest.flags, i = n.maVat(f), u = e.danhHieuCo, t = !1, h = a.Inventory.count(i); return h > 0 && (a.Inventory.remove(i, h), t = !0), Array.isArray(u) && u.indexOf(f) >= 0 && (e.danhHieuCo = u.filter(function (n) { return n !== f; }), t = !0), e.danhHieuDeo === f && (e.danhHieuDeo = "", t = !0), e.danhHieuTruoc === f && (e.danhHieuTruoc = ""), t; }, n.deo = function (a, f) { if ("" === f)
        return a.danhHieuDeo = "", a.danhHieuTruoc = "", { ok: !0, def: null }; var e = n.def(f); return e && i(a, f, Date.now()) ? (a.danhHieuDeo = f, a.danhHieuTruoc = "", { ok: !0, def: e }) : { ok: !1, why: "Chưa có danh hiệu này." }; };
}();

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #15: TanNien, NAM, BAT_DAU, GIAO_THUA
// ============================================================================
!function () {
    "use strict";
    var n = __ns_.TanNien = {};
    n.NAM = 2027, n.BAT_DAU = Date.UTC(2026, 11, 31, 5, 0, 0), n.GIAO_THUA = Date.UTC(2026, 11, 31, 17, 0, 0), n.KET_THUC = Date.UTC(2027, 0, 1, 17, 0, 0);
    var t = 864e5;
    n.HIEN_TRUOC = 7 * t, n.HIEN_SAU = 2 * t, n.PHAO = "phao_hoa_tan_nien", n.FLAG = "tan_nien_2027", n.DANH_HIEU = "tan_nien_khach", n.HOI_MS = 1500, n.MAU = 6, n.DEM_NGUOC_MS = 1e4, n.PHU_TROI_MS = 4e4, n.moc = function (t) { return { bd: t && t.bd || n.BAT_DAU, gt: t && t.gt || n.GIAO_THUA, kt: t && t.kt || n.KET_THUC }; }, n.dangMo = function (t, e) { var r = n.moc(e), a = Number(t); return a >= r.bd && a < r.kt; }, n.trangThai = function (t, e) { var r = n.moc(e), a = Number(t); return a < r.bd ? "chua" : a < r.kt ? "mo" : "het"; }, n.coHien = function (t, e) { var r = n.moc(e), a = Number(t); return a >= r.bd - n.HIEN_TRUOC && a < r.kt + n.HIEN_SAU; }, n.mocDat = function (n, t) { for (var e = 0, r = 0; r < (t || []).length; r++)
        n >= t[r] && (e = r + 1); return e; }, n.so = function (t, e) { var r = t && t.Quest && t.Quest.flags; if (!r)
        return null; var a = r[n.FLAG]; return a && "object" == typeof a ? a : e ? (r[n.FLAG] = a = { p: 0, m: 0, n: 0, g: 0 }, a) : null; }, n.ngayVN = function (n) { return Math.floor(((null == n ? Date.now() : n) + 252e5) / t); };
}();

} catch (err) { __loi_(err); }
