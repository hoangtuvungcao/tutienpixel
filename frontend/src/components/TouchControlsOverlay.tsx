import React from "react";

export const TouchControlsOverlay: React.FC = () => {
  return (
    <>
<aside id="skill-test-panel" className="hidden" aria-label="Bảng thử tám bí tịch">
    <div className="skill-test-title">LOCAL · TEST 8 BÍ TỊCH</div>
    <div className="skill-test-buttons">
      <button type="button" data-test-skill="hoa_cau"><kbd>3</kbd> Hỏa Cầu</button>
      <button type="button" data-test-skill="phong_nhan"><kbd>4</kbd> Phong Nhẫn</button>
      <button type="button" data-test-skill="phong_doc"><kbd>9</kbd> Cơn Lốc Phong Độc</button>
      <button type="button" data-test-skill="bang_thau"><kbd>5</kbd> Băng Châm</button>
      <button type="button" data-test-skill="dia_thich"><kbd>6</kbd> Địa Thích</button>
      <button type="button" data-test-skill="ma_hon_phe"><kbd>0</kbd> Ma Hồn Phệ</button>
      <button type="button" data-test-skill="nguyet_quang"><kbd>-</kbd> Nguyệt Quang</button>
      <button type="button" data-test-skill="kim_quang_cu_kiem"><kbd>=</kbd> Cự Kiếm</button>
      <button type="button" data-test-skill="ngu_sac_than_chuong"><kbd>9</kbd> Thiên Kiếm</button>
      <button type="button" data-test-skill="huyet_buc_chuong"><kbd>[</kbd> Huyết Bức</button>
      <button type="button" data-test-skill="huyet_liem_tram"><kbd>]</kbd> Liêm Trảm</button>
      <button type="button" data-test-skill="tu_anh_phuoc_tien"><kbd>\</kbd> Tứ Ảnh</button>
      <button type="button" data-test-skill="xich_ma_hoa_than"><kbd>'</kbd> Quỷ Thân</button>
      <button type="button" data-test-skill="kim_cuong_hoa_than"><kbd>;</kbd> Kim Cương</button>
      <button type="button" data-test-skill="cuu_u_ma_trao"><kbd>,</kbd> Ma Trảo</button>
      <button type="button" data-test-skill="phi_long_tai_thien"><kbd>.</kbd> Phi Long</button>
      <button type="button" data-test-skill="hoanh_tao_mac_ngan"><kbd>/</kbd> Hoành Tảo</button>
      <button type="button" data-test-skill="son_ha_nhap_hoa"><kbd>`</kbd> Sơn Hà</button>
      <button type="button" data-test-skill="tu_van_cuong_phong">Cuồng Phong</button>
      <button type="button" data-test-skill="tu_van_ma_vuc">Ma Vực</button>
      <button type="button" data-test-skill="cuu_u_hac_trao">Hắc Trảo</button>
      <button type="button" data-test-skill="hac_vu_xuyen_tam">Xuyên Tâm</button>
      <button type="button" data-test-skill="thanh_long_ngam">Long Ngâm</button>
      <button type="button" data-test-skill="cuu_thien_lien_am">Liên Âm</button>
      <button type="button" data-test-skill="bich_nguc_giang_dao">Giáng Đao</button>
      <button type="button" data-test-skill="bich_viem_doan_son">Đoạn Sơn</button>
      <button type="button" data-test-skill="ngoc_luu_chan_am">Trấn Hà</button>
      <button type="button" data-test-skill="huyet_nguyet_am_thuc">Câu Hồn</button>
      <button type="button" data-test-skill="am_huyet_ma_chuong">Quỷ Môn</button>
      <button type="button" data-test-skill="ngu_hoa_thuong_vu">Hoả Vũ</button>
      <button type="button" data-test-skill="tieu_canh_kiem_tran">Canh Kiếm</button>
      <button type="button" data-test-skill="huyet_nguyet_luan_liem">Bách Quỷ</button>
      <button type="button" data-test-skill="anh_dao_phong_tran">Anh Đào</button>
      <button type="button" data-test-skill="kim_long_phap_tuong">Pháp Tướng</button>
      <button type="button" data-test-passive="kim_quang_chao"><kbd>7</kbd> <span data-passive-label>Kim Quang</span></button>
      <button type="button" data-test-passive="moc_xuan"><kbd>8</kbd> <span data-passive-label>Mộc Xuân</span></button>
    </div>
    <small>0, 3–6, 9: công kích · 7–8: bị động khi mất Khí Huyết · Không hao Linh Lực · Có hồi chiêu</small>
  </aside>
  <div id="touch-ui" className="hidden">
    <div id="dpad" aria-label="Điều khiển di chuyển">
      <button className="dpad-btn up" type="button" data-dx="0" data-dy="-1" aria-label="Đi lên">▲</button>
      <button className="dpad-btn left" type="button" data-dx="-1" data-dy="0" aria-label="Đi sang trái">◀</button>
      <button id="btn-run" className="dpad-run" type="button" aria-label="Bật tắt chạy">Chạy</button>
      <button className="dpad-btn right" type="button" data-dx="1" data-dy="0" aria-label="Đi sang phải">▶</button>
      <button className="dpad-btn down" type="button" data-dx="0" data-dy="1" aria-label="Đi xuống">▼</button>
    </div>
    <div id="joystick" className="hidden" aria-label="Joystick di chuyển">
      <div className="joystick-ring" aria-hidden="true"></div>
      <div id="joystick-thumb" className="joystick-thumb" aria-hidden="true"></div>
      <button id="joystick-run" className="joystick-run" type="button"
              aria-label="Bật tắt chạy">Chạy</button>
    </div>
    <div id="touch-buttons">
      <button id="btn-target" className="tbtn utility target-touch" type="button" aria-label="Đổi mục tiêu">
        <img className="hud-icon" src="assets/ui/hud-icons/icon-hud-doi.png" alt="" />
        <span className="skill-name">Đổi</span>
      </button>
      <button id="btn-fly" className="tbtn utility fly-touch" type="button" aria-label="Ngự kiếm">
        <img className="hud-icon" src="assets/ui/hud-icons/icon-hud-phi-hanh.png" alt="" />
        <span className="skill-name">Phi Hành</span>
      </button>
      <button id="btn-auto-touch" className="tbtn utility auto-touch" type="button"
              aria-label="Bật tắt Tự Động" aria-pressed="false">
        <img className="hud-icon" src="assets/ui/hud-icons/icon-hud-tu-dong.png" alt="" />
        <span className="skill-name">Auto</span>
      </button>
      <button id="btn-fishing-stop-touch" className="tbtn utility fishing-stop-touch hidden"
              type="button" aria-label="Dừng tự động câu cá" aria-pressed="false">
        <span className="skill-glyph">×</span>
        <span className="skill-name">Dừng câu</span>
      </button>
      <button id="btn-meditate-touch" className="tbtn utility meditate-touch" type="button"
              aria-label="Tọa thiền" aria-pressed="false">
        <img className="hud-icon" src="assets/ui/hud-icons/icon-hud-toa.png" alt="" />
        <span className="skill-name">Tọa</span>
      </button>
      <button id="qs-0" className="tbtn skill qs-o qs-pos-0 trong dim" type="button" data-qs="0" aria-label="Phím H: ô trống">
        <span className="skill-key">H</span>
        <img className="qs-img hidden" alt="" draggable="false" />
        <span className="skill-glyph">+</span>
        <b className="skill-count hidden"></b>
        <span className="skill-name">Trống</span>
        <strong className="skill-cooldown hidden"></strong>
      </button>
      <button id="qs-1" className="tbtn skill qs-o qs-pos-1 trong dim" type="button" data-qs="1" aria-label="Phím J: ô trống">
        <span className="skill-key">J</span>
        <img className="qs-img hidden" alt="" draggable="false" />
        <span className="skill-glyph">+</span>
        <b className="skill-count hidden"></b>
        <span className="skill-name">Trống</span>
        <strong className="skill-cooldown hidden"></strong>
      </button>
      <button id="qs-2" className="tbtn skill qs-o qs-pos-2 trong dim" type="button" data-qs="2" aria-label="Phím K: ô trống">
        <span className="skill-key">K</span>
        <img className="qs-img hidden" alt="" draggable="false" />
        <span className="skill-glyph">+</span>
        <b className="skill-count hidden"></b>
        <span className="skill-name">Trống</span>
        <strong className="skill-cooldown hidden"></strong>
      </button>
      <button id="qs-3" className="tbtn skill qs-o qs-pos-3 trong dim" type="button" data-qs="3" aria-label="Phím L: ô trống">
        <span className="skill-key">L</span>
        <img className="qs-img hidden" alt="" draggable="false" />
        <span className="skill-glyph">+</span>
        <b className="skill-count hidden"></b>
        <span className="skill-name">Trống</span>
        <strong className="skill-cooldown hidden"></strong>
      </button>
      <button id="qs-edit" className="qs-edit" type="button" aria-label="Sửa vòng phím H J K L">✎</button>
      <button id="btn-attack" className="tbtn attack-touch" type="button" aria-label="Đánh thường">
        <span className="skill-key">SPC</span><span className="attack-slash" aria-hidden="true"></span>
        <span className="skill-name">Công Thường</span>
      </button>
    </div>
    <div id="qs-picker" className="qs-picker hidden" role="dialog" aria-label="Chọn thứ gán vào phím"></div>
  </div>
  <div id="mate-menu" className="hidden" role="dialog" aria-label="Việc làm với đạo hữu">
    <button id="mate-close" className="mate-x" type="button" aria-label="Đóng">✕</button>
    <div className="mate-head">
      <span id="mate-name">đạo hữu</span>
      <span id="mate-sub" className="mate-sub"></span>
    </div>
    <div id="mate-acts"></div>
  </div>
  <aside id="dh-toast" className="dh-toast hidden" aria-live="polite" aria-label="Đại Hội Tu Tiên">
    <button id="dh-toast-pill" className="dh-toast-pill hidden" type="button" aria-label="Mở thông báo Đại Hội">
      <span className="dh-toast-icon" aria-hidden="true">⚔</span>
      <b id="dh-toast-pill-clock">--:--</b>
    </button>
    <div id="dh-toast-card" className="dh-toast-card">
      <header className="dh-toast-head">
        <div className="dh-toast-title">
          <strong id="dh-toast-label">Chốt sổ sau</strong>
          <small id="dh-toast-sub">Đại Hội Tu Tiên</small>
        </div>
        <b id="dh-toast-clock">--:--</b>
        <button id="dh-toast-min" className="dh-toast-min" type="button" aria-label="Thu gọn" title="Thu gọn">–</button>
      </header>
      <p id="dh-toast-msg" className="dh-toast-msg hidden"></p>
      <div className="dh-toast-actions">
        <button id="dh-toast-act" className="dh-toast-btn main" type="button">Ghi Danh</button>
        <button id="dh-toast-more" className="dh-toast-btn" type="button">Chi tiết</button>
      </div>
    </div>
  </aside>
    </>
  );
};
