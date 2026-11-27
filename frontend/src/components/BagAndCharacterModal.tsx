import React from "react";

export const BagAndCharacterModal: React.FC = () => {
  return (
    <div id="bag" className="overlay trong hidden" role="dialog" aria-modal="true" aria-labelledby="bag-title">
    <div className="scroll-panel hanh-trang-panel">
      <button id="bag-close" className="panel-x" type="button" aria-label="Đóng hành trang">✕</button>
      <header className="bag-head">
        <div className="bag-title-row"><span className="sheet-kicker"></span><h2 id="bag-title">Hành Trang</h2>
          <button id="bag-giftcode" className="bag-giftcode" type="button" title="Nhập gift code" aria-label="Gift Code">
            <span aria-hidden="true">🎁</span> Gift Code</button></div>
        <div className="bag-head-stats">
          <div id="bag-wallet" className="wallet" aria-label="Linh Thạch hiện có">
            <span className="stone-mark" aria-hidden="true">◈</span>
            <span className="wallet-label">Linh Thạch</span><strong id="stone-count">0</strong>
            <i id="stone-day" className="wallet-ngay" aria-hidden="true"><i id="stone-day-fill"></i></i>
          </div>
          <span id="bag-count" className="bag-count">0 / 90 ô</span>
          <button id="bag-expand" className="bag-expand" type="button" aria-label="Mở thêm ô túi">+</button>
        </div>
      </header>
      <div className="ht-than">
        <nav id="ht-rail" className="ht-rail" aria-label="Mục trong hành trang">
          <button className="ht-muc on" type="button" data-tab="trang-bi">Trang Bị</button>
          <button className="ht-muc" type="button" data-tab="bi-tich">Bí Tịch</button>
          <button id="ht-muc-ls" className="ht-muc hidden" type="button" data-tab="linh-sung">Linh Sủng</button>
          <button className="ht-muc" type="button" data-tab="tu-dong">Tự Động Đánh</button>
          <button className="ht-muc" type="button" data-tab="dot-pha">Đột Phá</button>
          <button className="ht-muc" type="button" data-tab="hoat-dong">Hoạt Động</button>
          <button id="ht-menu" className="ht-muc ht-menu" type="button" data-tab="cai-dat">Cài Đặt</button>
        </nav>
        <div className="ht-chinh">
          <div id="ht-trang-bi" className="ht-tab">
            <div className="bag-shell">
              <section className="equipment-pane" aria-label="Các ô trang bị">
                <div className="equipment-board">
                  <canvas id="equipment-avatar" width="128" height="136" aria-label="Nhân vật đang trang bị"></canvas>
                  <div id="equipment-slots"></div>
                </div>
                <div id="equipment-summary" className="equipment-summary"></div>
              </section>
              <section className="inventory-pane" aria-label="Hành Trang">
                <div id="bag-filters" className="bag-filters" role="tablist" aria-label="Loại đồ trong Hành Trang">
                  <button type="button" className="bag-filter on" role="tab" aria-selected="true" data-filter="trang-bi">Trang Bị</button>
                  <button type="button" className="bag-filter" role="tab" aria-selected="false" data-filter="vat-pham">Vật Phẩm</button>
                  <button type="button" className="bag-filter" role="tab" aria-selected="false" data-filter="dao-thuat">Đạo Thuật</button>
                </div>
                <div id="bag-list" className="bag-list"></div>
                <p id="bag-empty" className="dim-note">Không có đồ trong mục này.</p>
              </section>
            </div>
          </div>
          <div id="ht-so" className="ht-tab hidden">
            <div id="skill-list" className="skill-list"></div>
          </div>
          <div id="ht-linh-sung" className="ht-tab hidden"></div>
          <div id="ht-tu-dong" className="ht-tab hidden">
            <section id="td-bo" className="td-bo thu" aria-label="Bộ combo">
              <button type="button" id="td-bo-mo" className="td-bo-mo"
                      aria-expanded="false" aria-controls="td-bo-than">Combo ▾</button>
              <div id="td-bo-than" className="td-bo-than hidden">
              <div className="td-bo-hang">
                <div id="td-bo-chip" className="td-bo-chip" role="radiogroup" aria-label="Chọn bộ combo"></div>
              </div>
              <div className="td-bo-hang td-bo-viec">
                <button type="button" id="td-bo-moi" className="td-bo-nut">+ Bộ mới</button>
                <button type="button" id="td-bo-ten" className="td-bo-nut">Đổi tên</button>
                <button type="button" id="td-bo-xoa" className="td-bo-nut td-bo-nguy">Xoá</button>
                <button type="button" id="td-bo-loai-nut" className="td-bo-nut td-bo-loai-nut"
                        aria-expanded="false" aria-controls="td-bo-loai">Tự đổi theo mục tiêu ▾</button>
              </div>
              <form id="td-bo-form" className="td-bo-form hidden" autoComplete="off">
                <label htmlFor="td-bo-input" id="td-bo-form-nhan" className="td-bo-form-nhan">Tên bộ</label>
                <input id="td-bo-input" className="td-bo-input" type="text" maxLength={14}
                       autoComplete="off" spellCheck="false" enterKeyHint="done" />
                <button type="submit" className="td-bo-nut td-bo-chinh">Lưu</button>
                <button type="button" id="td-bo-huy" className="td-bo-nut">Huỷ</button>
              </form>
              <div id="td-bo-loai" className="td-bo-loai hidden"></div>
              </div>
            </section>
            <div id="td-uu-tien" className="td-uu-tien" role="radiogroup" aria-label="Ưu tiên mục tiêu của Tự Động">
              <button type="button" role="radio" data-uu-tien="auto" title="Gần nhất">Tự động</button>
              <button type="button" role="radio" data-uu-tien="boss" title="Boss trước">Boss</button>
              <button type="button" role="radio" data-uu-tien="quai" title="Quái thường trước, né boss">Quái</button>
              <button type="button" role="radio" data-uu-tien="nguoi" title="Người đánh được (tỉ thí, đồ sát, Tông Môn Chiến) trước">Nhân vật</button>
              <button type="button" role="radio" data-uu-tien="mau" title="Con ít máu nhất trong tầm trước">Máu ít</button>
            </div>
            <div id="td-bo-dang" className="td-bo-dang hidden"></div>
            <div id="td-list" className="td-list" role="group" aria-label="Chiêu dùng cho Tự Động"></div>
            <div className="td-thao-tac">
              <button type="button" id="td-goc" className="td-goc" disabled>↺ Thứ tự gốc</button>
            </div>
          </div>
          <div id="ht-hoat-dong" className="ht-tab hidden"></div>
          <div id="menu" className="ht-tab hidden">
            <div id="cd-nhom" className="bag-filters cd-nhom" role="tablist" aria-label="Nhóm cài đặt">
              <button type="button" className="bag-filter on" role="tab" aria-selected="true" data-nhom="dieu-khien">Điều khiển</button>
              <button type="button" className="bag-filter" role="tab" aria-selected="false" data-nhom="hinh-anh">Hình ảnh</button>
              <button type="button" className="bag-filter" role="tab" aria-selected="false" data-nhom="am-thanh">Âm thanh</button>
              <button type="button" className="bag-filter" role="tab" aria-selected="false" data-nhom="khac">Khác</button>
              <button type="button" className="bag-filter" role="tab" aria-selected="false" data-nhom="tai-khoan">Tài khoản</button>
            </div>
            <section className="cd-than" data-nhom-than="dieu-khien">
              <div className="cd-dong">
                <span className="cd-nhan">Điều khiển</span>
                <div id="menu-touch" className="cd-seg" role="group" aria-label="Điều khiển">
                  <button type="button" data-gia="keyboard">Bàn phím</button>
                  <button type="button" data-gia="touch">Cảm ứng</button>
                </div>
              </div>
              <div className="cd-dong">
                <span className="cd-nhan">Kiểu di chuyển</span>
                <div id="menu-touch-style" className="cd-seg" role="group" aria-label="Kiểu di chuyển">
                  <button type="button" data-gia="dpad">Phím hướng</button>
                  <button type="button" data-gia="joystick">Joystick</button>
                </div>
              </div>
              <div id="menu-co-nut" className="cd-dong" role="group" aria-label="Cỡ nút cảm ứng">
                <span className="cd-nhan">Cỡ nút</span>
                <div className="cd-so">
                  <button type="button" data-buoc="-1" aria-label="Thu nhỏ nút">−</button>
                  <b id="menu-co-nut-pt">100%</b>
                  <button type="button" data-buoc="1" aria-label="Phóng to nút">+</button>
                </div>
              </div>
              <button id="menu-move-layout" className="cd-dong cd-nut" type="button"><span className="cd-nhan">Chỉnh nút di chuyển</span><i aria-hidden="true">›</i></button>
            </section>
            <section className="cd-than hidden" data-nhom-than="hinh-anh">
              <div className="cd-dong">
                <span className="cd-nhan">Màn hình</span>
                <div id="menu-khoa-xoay" className="cd-seg" role="group" aria-label="Hướng màn hình">
                  <button type="button" data-gia="tu-do">Tự do</button>
                  <button type="button" data-gia="ngang">Ngang</button>
                  <button type="button" data-gia="doc">Dọc</button>
                </div>
              </div>
              <div className="cd-dong">
                <span className="cd-nhan">Bố cục màn dọc</span>
                <div id="menu-doc-gon" className="cd-seg" role="group" aria-label="Bố cục màn dọc">
                  <button type="button" data-gia="1">Gọn</button>
                  <button type="button" data-gia="0">Cũ</button>
                </div>
              </div>
              <div className="cd-dong">
                <span className="cd-nhan">Đồ hoạ<small id="menu-gfx-so"></small></span>
                <div id="menu-gfx" className="cd-seg" role="group" aria-label="Đồ hoạ"></div>
              </div>
              <div className="cd-dong">
                <span className="cd-nhan">Tỉ lệ phóng<small id="menu-zoom-so"></small></span>
                <div id="menu-zoom" className="cd-seg" role="group" aria-label="Tỉ lệ phóng"></div>
              </div>
              <div className="cd-dong">
                <span className="cd-nhan">Tông cảnh vật</span>
                <div id="menu-theme" className="cd-so cd-so-ten">
                  <button type="button" data-buoc="-1" aria-label="Tông trước">‹</button>
                  <b id="menu-theme-ten">Thuỷ Mặc</b>
                  <button type="button" data-buoc="1" aria-label="Tông sau">›</button>
                </div>
              </div>
              <div className="cd-dong">
                <span className="cd-nhan">Thời tiết<small id="menu-weather-so"></small></span>
                <div id="menu-weather" className="cd-seg" role="group" aria-label="Thời tiết">
                  <button type="button" data-gia="full">Đầy đủ</button>
                  <button type="button" data-gia="visual">Không tiếng</button>
                  <button type="button" data-gia="off">Tắt</button>
                </div>
              </div>
              <div className="cd-dong">
                <span className="cd-nhan">Người chơi khác</span>
                <div id="menu-nguoi" className="cd-seg" role="group" aria-label="Người chơi khác">
                  <button type="button" data-gia="0">Hiện tất cả</button>
                  <button type="button" data-gia="1">Đồng đội</button>
                  <button type="button" data-gia="2">Ẩn hết</button>
                </div>
              </div>
              <div className="cd-dong">
                <span className="cd-nhan">Khoá FPS<small id="menu-fps-so"></small></span>
                <div id="menu-fps" className="cd-seg" role="group" aria-label="Khoá FPS">
                  <button type="button" data-gia="0">Tự động</button>
                  <button type="button" data-gia="20">20</button>
                  <button type="button" data-gia="30">30</button>
                  <button type="button" data-gia="60">60</button>
                </div>
              </div>
              <button id="menu-tuha" className="cd-dong cd-gat" type="button" role="switch" aria-checked="true"><span className="cd-nhan">Tự hạ đồ hoạ khi giật</span><i aria-hidden="true"></i></button>
            </section>
            <section className="cd-than hidden" data-nhom-than="am-thanh">
              <div className="cd-dong">
                <span className="cd-nhan">Âm lượng</span>
                <div id="audio-vol" className="cd-seg" role="group" aria-label="Âm lượng"></div>
              </div>
              <button id="audio-tick-music" className="cd-dong cd-gat" type="button" role="switch" aria-checked="true"><span className="cd-nhan">Nhạc nền</span><i aria-hidden="true"></i></button>
              <button id="audio-tick-sfx" className="cd-dong cd-gat" type="button" role="switch" aria-checked="true"><span className="cd-nhan">Hiệu ứng</span><i aria-hidden="true"></i></button>
            </section>
            <section className="cd-than hidden" data-nhom-than="khac">
              <button id="menu-guide" className="cd-dong cd-gat" type="button" role="switch" aria-checked="true"><span className="cd-nhan">Mũi tên chỉ đường</span><i aria-hidden="true"></i></button>
              <button id="menu-minimap" className="cd-dong cd-gat" type="button" role="switch" aria-checked="true"><span className="cd-nhan">Bản đồ nhỏ</span><i aria-hidden="true"></i></button>
              <h3 className="cd-muc">Chat thế giới</h3>
              <button id="chat-tick-thien-dao" className="cd-dong cd-gat" type="button" role="switch" aria-checked="true"><span className="cd-nhan">Thiên Đạo</span><i aria-hidden="true"></i></button>
              <button id="chat-tick-nguoi" className="cd-dong cd-gat" type="button" role="switch" aria-checked="true"><span className="cd-nhan">Chat người chơi</span><i aria-hidden="true"></i></button>
              <button id="chat-tick-moi-doi" className="cd-dong cd-gat" type="button" role="switch" aria-checked="true"><span className="cd-nhan">Mời tổ đội</span><i aria-hidden="true"></i></button>
              <h3 className="cd-muc">Hỗ trợ</h3>
              <button id="menu-thoat-ket" className="cd-dong cd-nut" type="button"><span className="cd-nhan">Thoát kẹt</span><i aria-hidden="true">›</i></button>
              <button id="menu-feedback" className="cd-dong cd-nut" type="button"><span className="cd-nhan">Góp ý</span><i aria-hidden="true">›</i></button>
            </section>
            <section className="cd-than hidden" data-nhom-than="tai-khoan">
              <p id="menu-player" className="menu-player" aria-live="polite"></p>
            <section className="menu-account" aria-labelledby="menu-account-title">
              <h3 id="menu-account-title">Tài khoản · Account</h3>
              <div className="menu-account-actions">
                <button id="menu-logout" className="btn-sub menu-logout" type="button">Đăng xuất</button>
                <button id="menu-delete-account" className="btn-sub menu-delete-account hidden" type="button">
                  Xoá tài khoản · Delete Account
                </button>
              </div>
              <p id="account-login-name" className="account-login-name hidden"></p>
              <div id="account-email-link" className="account-email-link hidden">
                <button id="account-email-open" className="btn-sub account-email-open" type="button">Liên kết email</button>
                <p id="account-email-done" className="account-email-done hidden"></p>
                <form id="account-email-form" className="account-email-form hidden" noValidate>
                  <div id="account-email-buoc1" className="account-email-step">
                    <p id="account-email-help" className="account-email-help"></p>
                    <input id="account-email-input" type="email" autoComplete="email"
                           placeholder="Email" maxLength={254} aria-label="Email" />
                    <input id="account-email-current" className="hidden" type="password" autoComplete="current-password"
                           placeholder="Mật khẩu hiện tại" maxLength={128} aria-label="Mật khẩu hiện tại" />
                    <input id="account-email-password" className="hidden" type="password" autoComplete="new-password"
                           placeholder="Mật khẩu mới (ít nhất 6 ký tự)" minLength={6} maxLength={72}
                           aria-label="Mật khẩu mới" />
                    <button id="account-email-send" className="btn-sub" type="submit">Gửi mã xác nhận</button>
                  </div>
                  <div id="account-email-buoc2" className="account-email-step hidden">
                    <p id="account-email-sent" className="account-email-help account-email-sent"></p>
                    <input id="account-email-code" type="text" inputMode="numeric"
                           autoComplete="one-time-code" maxLength={10}
                           placeholder="Mã xác nhận" aria-label="Mã xác nhận" />
                    <button id="account-email-confirm" className="btn-sub" type="submit">Xác nhận</button>
                    <div className="account-email-row">
                      <button id="account-email-resend" className="btn-sub" type="button">Gửi lại</button>
                      <button id="account-email-change" className="btn-sub" type="button">Đổi email</button>
                    </div>
                  </div>
                </form>
                <p id="account-email-msg" className="account-email-msg" aria-live="polite"></p>
              </div>
            </section>
            <nav className="menu-legal" aria-label="Pháp lý và hỗ trợ">
              <a href="privacy.html" target="_blank" rel="noopener" data-legal>Chính sách quyền riêng tư</a>
              <a href="terms.html" target="_blank" rel="noopener" data-legal>Điều khoản sử dụng</a>
              <a href="support.html" target="_blank" rel="noopener" data-legal>Hỗ trợ</a>
            </nav>
            </section>
          </div>
          <div id="ht-dot-pha" className="ht-tab hidden">
            <div id="cs-seg" className="cs-seg" role="tablist" aria-label="Đột Phá">
              <button type="button" role="tab" className="on" aria-selected="true" data-cs="pha-quan">Phá Quan</button>
              <button type="button" role="tab" aria-selected="false" data-cs="chi-so">Chỉ Số</button>
              <button type="button" role="tab" aria-selected="false" data-cs="linh-can">Linh Căn</button>
            </div>
            <div id="chi-so-view" className="cs-view hidden" aria-live="off"></div>
            <div id="linh-can-view" className="cs-view lc-view hidden" aria-live="polite"></div>
            <div id="breakthrough-widget">
              <button id="btn-breakthrough" type="button"
                      aria-controls="breakthrough-panel" aria-expanded="false">
                <span className="scroll-icon" aria-hidden="true"><i></i></span>
                <span id="breakthrough-button-label">Tiến Độ Đột Phá</span>
                <b id="breakthrough-badge">0/0</b>
              </button>
              <section id="breakthrough-panel" className="breakthrough-sheet hidden"
                       aria-label="Tiến độ đột phá cảnh giới" aria-live="polite">
                <div className="breakthrough-head">
                  <div>
                    <span className="sheet-kicker">PHÁ QUAN LỤC</span>
                    <h2 id="breakthrough-title">Đột Phá Cảnh Giới</h2>
                  </div>
                  <button id="breakthrough-close" type="button" aria-label="Thu tờ tiến độ">×</button>
                </div>
                <div id="breakthrough-route" className="breakthrough-route"></div>
                <div id="breakthrough-requirements"></div>
                <div id="breakthrough-status" className="breakthrough-status"></div>
                <div id="breakthrough-place" className="breakthrough-place"></div>
              </section>
            </div>
          </div>
        </div>
      </div>
      <div id="bag-detail" className="bag-detail hidden" role="dialog" aria-modal="true" aria-label="Chi tiết vật phẩm"></div>
    </div>
  </div>
  );
};
