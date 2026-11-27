import React from "react";

export const WorldAndArenaOverlays: React.FC = () => {
  return (
    <>
<div id="inspect" className="overlay hidden" role="dialog" aria-modal="true" aria-labelledby="inspect-name">
    <div className="scroll-panel narrow inspect-panel">
      <header className="inspect-head">
        <div className="inspect-id">
          <span className="sheet-kicker">XEM THÔNG TIN</span>
          <h2 id="inspect-name">Đạo hữu</h2>
          <span id="inspect-realm" className="inspect-realm"></span>
        </div>
        <button id="inspect-close" className="inspect-x" type="button" aria-label="Đóng">✕</button>
      </header>
      <div id="inspect-sect" className="inspect-sect none" aria-label="Tông môn"></div>
      <section className="inspect-paper" aria-label="Trang bị">
        <div className="equipment-board inspect-board">
          <canvas id="inspect-avatar" width="128" height="136" aria-label="Hình nhân vật"></canvas>
          <div id="inspect-slots"></div>
        </div>
        <p id="inspect-item" className="inspect-item moi" aria-live="polite"></p>
      </section>
      <section className="inspect-info" aria-label="Chỉ số">
        <h3 className="inspect-cap">Trang bị cộng thêm</h3>
        <div id="inspect-summary" className="equipment-summary"></div>
        <h3 className="inspect-cap">Chỉ số</h3>
        <div id="inspect-stats" className="inspect-stats"></div>
      </section>
    </div>
  </div>
  <div id="daihoi" className="overlay hidden" role="dialog" aria-modal="true" aria-labelledby="dh-title">
    <div className="scroll-panel narrow daihoi-panel">
      <header className="dh-head">
        <div>
          <span className="sheet-kicker">ĐÀI LUẬN VÕ</span>
          <h2 id="dh-title">Đại Hội Tu Tiên</h2>
        </div>
        <strong id="dh-clock" className="dh-clock">--:--</strong>
      </header>
      <nav id="dh-tabs" className="dh-tabs" aria-label="Mục Đại Hội">
        <button type="button" data-tab="ky" className="on" aria-pressed="true">Ghi Danh</button>
        <button type="button" data-tab="kq" aria-pressed="false">Kết Quả</button>
        <button type="button" data-tab="diem" aria-pressed="false">Đổi Điểm</button>
      </nav>
      <section id="dh-tab-ky">
        <div id="dh-phase" className="dh-phase">Chưa mở sổ</div>
        <div id="dh-info" className="dh-info"></div>
        <p id="dh-msg" className="dh-msg hidden"></p>
        <button id="dh-act" className="btn-main" type="button">Ghi Danh Dự Hội</button>
        <button id="dh-hd" className="btn-sub dh-hd" type="button"><i aria-hidden="true"></i>Xem Hướng Dẫn</button>
      </section>
      <section id="dh-tab-kq" className="hidden"><div id="dh-kq" className="dh-kq"></div></section>
      <section id="dh-tab-diem" className="hidden"><div id="dh-diem" className="dh-diem"></div></section>
      <button id="dh-close" className="btn-sub" type="button">Lui Bước</button>
    </div>
  </div>
  <div id="encyclopedia" className="overlay trong hidden" role="dialog" aria-modal="true"
       aria-labelledby="encyclopedia-title">
    <section className="encyclopedia-panel">
      <header className="encyclopedia-head">
        <div>
          <span className="sheet-kicker">BÁCH KHOA · CẬP NHẬT</span>
          <h2 id="encyclopedia-title">Bách Khoa Game</h2>
          <p>Xem vật phẩm, kỹ năng, quái và bản đồ.</p>
        </div>
        <div className="encyclopedia-head-meta">
          <span id="encyclopedia-sync" className="encyclopedia-sync">Đang đồng bộ</span>
          <button id="encyclopedia-close" className="encyclopedia-close" type="button"
                  aria-label="Đóng Bách Khoa Game">×</button>
        </div>
      </header>
      <div className="encyclopedia-body">
        <nav id="encyclopedia-rail" className="encyclopedia-rail" aria-label="Chuyên mục bách khoa"></nav>
        <main className="encyclopedia-main">
          <div className="encyclopedia-toolbar">
            <label className="encyclopedia-search">
              <span aria-hidden="true">⌕</span>
              <input id="encyclopedia-search" type="search"
                     placeholder="Tìm tên hoặc công dụng" autoComplete="off" />
            </label>
            <span className="encyclopedia-hint">Chọn mục để xem</span>
            <span id="encyclopedia-count" className="encyclopedia-count"></span>
          </div>
          <div className="encyclopedia-content">
            <section className="encyclopedia-list-wrap" aria-label="Danh sách tra cứu">
              <div id="encyclopedia-list" className="encyclopedia-list"></div>
            </section>
            <article id="encyclopedia-detail" className="encyclopedia-detail"
                     aria-live="polite"></article>
          </div>
        </main>
      </div>
    </section>
  </div>
  <div id="dialog" className="overlay trong hidden">
    <div className="scroll-panel narrow">
      <h2 id="dialog-title">Bia Đá</h2>
      <p id="dialog-text"></p>
      <div id="dialog-reward" className="reward hidden"></div>
      <div id="dialog-choices" className="dlg-choices hidden"></div>
      <button id="dialog-action" className="btn-main hidden" type="button">Nhận</button>
      <button id="dialog-close" className="btn-sub" type="button">Lui Bước</button>
    </div>
  </div>
  <div id="appearance-shop" className="overlay hidden" role="dialog" aria-modal="true"
       aria-labelledby="appearance-title">
    <section className="appearance-panel">
      <header className="appearance-head">
        <h2 id="appearance-title">Tủ Ngoại Hình</h2>
        <span className="appearance-wallet" aria-label="Linh Thạch hiện có">
          <strong id="appearance-stones">0</strong> LT
        </span>
        <button id="appearance-x" className="appearance-x" type="button"
                aria-label="Đóng Tủ Ngoại Hình">✕</button>
      </header>
      <nav id="appearance-categories" className="appearance-categories"
           aria-label="Nhóm ngoại hình"></nav>
      <div className="appearance-body">
        <section className="appearance-preview-card" aria-label="Nhân vật đang thử ngoại hình">
          <canvas id="appearance-preview" width="176" height="238"
                  aria-label="Xem trước nhân vật"></canvas>
          <strong id="appearance-preview-name">Thanh Y</strong>
          <span id="appearance-preview-state">Đang mặc</span>
          <div className="appearance-actions">
            <button id="appearance-apply" className="appearance-apply" type="button">Đang mặc</button>
            <button id="appearance-reset" className="appearance-reset" type="button">Hoàn tác</button>
          </div>
          <div id="appearance-status" className="appearance-status" aria-live="polite"></div>
        </section>
        <div id="appearance-options" className="appearance-options" aria-label="Các mẫu ngoại hình"></div>
      </div>
    </section>
  </div>
  <div id="gacha" className="overlay trong hidden" role="dialog" aria-modal="true" aria-labelledby="gacha-title">
    <div className="scroll-panel gacha-panel">
      <button id="gacha-close" className="panel-x" type="button" aria-label="Rời Tàng Kinh Các">✕</button>
      <header className="gacha-head">
        <h2 id="gacha-title">Rút Bí Tịch</h2>
        <span id="gacha-stones" className="gacha-stones">0 Linh Thạch</span>
      </header>
      <div id="gacha-pools" className="gacha-pools" role="tablist" aria-label="Chọn cấp Tàng Kinh Các"></div>
      <div id="gacha-grid" className="gacha-grid" aria-live="off"></div>
      <p id="gacha-say" className="gacha-say"></p>
      <div id="gacha-haul" className="gacha-haul hidden"></div>
      <footer className="gacha-foot">
        <button id="gacha-one" className="btn-main" type="button">Rút 1 · 100</button>
        <button id="gacha-ten" className="btn-main" type="button">Rút 10 · 1.000</button>
        <button id="gacha-rates" className="btn-sub" type="button">Tỉ Lệ</button>
      </footer>
    </div>
  </div>
  <div id="hop-mo" className="overlay trong hidden" role="dialog" aria-modal="true" aria-labelledby="hop-title">
    <div className="scroll-panel gacha-panel hop-panel">
      <button id="hop-close" className="panel-x" type="button" aria-label="Đóng hộp">✕</button>
      <header className="gacha-head">
        <h2 id="hop-title">Hộp Vạn Bảo</h2>
        <span id="hop-step" className="gacha-stones"></span>
      </header>
      <div id="hop-grid" className="gacha-grid hop-grid" aria-live="off"></div>
      <p id="hop-say" className="gacha-say"></p>
      <div id="hop-haul" className="gacha-haul hidden"></div>
      <footer className="gacha-foot">
        <button id="hop-next" className="btn-main" type="button">Tiếp ›</button>
      </footer>
    </div>
  </div>
  <div id="bitichluc" className="overlay trong hidden" role="dialog" aria-modal="true" aria-labelledby="bt-title">
    <div className="scroll-panel bt-panel">
      <button id="bt-close" className="panel-x" type="button" aria-label="Đóng Bí Tịch Lục">✕</button>
      <header className="bt-head">
        <h2 id="bt-title">Bí Tịch Lục</h2>
        <input id="bt-find" className="bt-find" type="search" placeholder="Tìm tên, hệ, hiệu ứng…" autoComplete="off" aria-label="Tìm bí tịch trong mọi đạo" />
        <span id="bt-count" className="gacha-stones">Đã có 0/0</span>
      </header>
      <div id="bt-body" className="bt-body">
        <nav id="bt-rail" className="bt-rail" aria-label="Chia theo đạo"></nav>
        <div className="bt-main">
          <div id="bt-banner" className="bt-banner"></div>
          <div id="bt-groups" className="bt-groups" aria-label="Lọc trong mục"></div>
          <div id="bt-list" className="bt-list"></div>
        </div>
        <div id="bt-detail" className="bt-detail" aria-live="polite"></div>
      </div>
      <p id="bt-note" className="bt-note"></p>
    </div>
  </div>
  <div id="worldmap" className="overlay trong hidden" role="dialog" aria-modal="true" aria-labelledby="wm-title">
    <div className="scroll-panel wm-panel">
      <button id="wm-close" className="panel-x" type="button" aria-label="Đóng bản đồ thế giới">✕</button>
      <header className="wm-head">
        <h2 id="wm-title">Bản Đồ Thế Giới</h2>
        <span id="wm-here" className="wm-here"></span>
      </header>
      <div id="wm-stage" className="wm-stage">
        <canvas id="wm-canvas" tabIndex={0}
                aria-label="Bản đồ thế giới. Kéo để xem, cuộn hoặc chụm để thu phóng, chạm một vùng để xem chi tiết."></canvas>
        <div className="wm-tools" role="group" aria-label="Thu phóng bản đồ">
          <button id="wm-zin" type="button" aria-label="Phóng to" title="Phóng to (+)">+</button>
          <button id="wm-zout" type="button" aria-label="Thu nhỏ" title="Thu nhỏ (-)">−</button>
          <button id="wm-me" type="button" aria-label="Về chỗ bạn đang đứng" title="Chỗ bạn đang đứng">
            <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3.4"/><circle cx="12" cy="12" r="8"/><path d="M12 1.5v4M12 18.5v4M1.5 12h4M18.5 12h4"/></svg>
          </button>
          <button id="wm-fit" type="button" aria-label="Xem toàn cảnh" title="Toàn cảnh (0)">
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/></svg>
          </button>
        </div>
        <aside id="wm-card" className="wm-card hidden" aria-live="polite"></aside>
      </div>
      <p className="wm-hint">
        <span className="wm-key"><i className="you"></i>Bạn</span>
        <span className="wm-key"><i className="road"></i>Đường nối</span>
        <span className="wm-key"><i className="tele"></i>Truyền tống</span>
        <span className="wm-key"><i className="quest">!</i>Nhiệm vụ</span>
        <span className="wm-tip">Kéo để xem · cuộn / chụm để thu phóng · chạm một vùng để xem chi tiết</span>
      </p>
    </div>
  </div>
<div id="downed" className="overlay hidden" role="dialog" aria-modal="true"
       aria-labelledby="downed-title">
    <div className="downed-panel">
      <div className="downed-mark" aria-hidden="true">×</div>
      <h2 id="downed-title">Gục</h2>
      <p className="downed-tale">Khí huyết đã cạn.</p>
      <p className="downed-timer">Tự hồi sau <b id="downed-count">60s</b></p>
      <button id="downed-spot" className="downed-btn primary" type="button">
        <b>Hồi sinh</b>
        <small id="downed-spot-note">Tại chỗ</small>
      </button>
      <button id="downed-home" className="downed-btn" type="button">
        <b>Về làng</b>
        <small>Miễn phí</small>
      </button>
      <button id="downed-watch" className="downed-btn ghost" type="button">
        <b>Nằm xem</b>
        <small>Để đó</small>
      </button>
    </div>
  </div>
  <button id="downed-badge" className="hidden" type="button"
          aria-label="Mở lại bảng trọng thương">Trọng Thương</button>
  <div id="skill-pop" className="overlay trong hidden" role="dialog" aria-modal="true"
       aria-label="Mô tả chiêu thức">
    <div className="scroll-panel narrow skill-pop-panel">
      <button id="skill-pop-close" className="panel-x" type="button" aria-label="Đóng mô tả chiêu">✕</button>
      <div id="skill-pop-body"></div>
      <div id="skill-pop-foot" className="skill-pop-foot hidden">
        <button id="skill-pop-use" className="btn-main hidden" type="button">Gắn vào phím 2</button>
      </div>
    </div>
  </div>
<div id="delete-account" className="hidden" role="dialog" aria-modal="true"
       aria-labelledby="delete-account-title" aria-describedby="delete-account-text">
    <div className="delete-account-panel">
      <h2 id="delete-account-title">Xoá tài khoản?<small>Delete account?</small></h2>
      <div id="delete-account-text" className="delete-account-text">
        <p>Tài khoản <b id="delete-account-name"></b>, nhân vật và toàn bộ tiến trình đã lưu trên
           máy chủ sẽ bị <b>xoá vĩnh viễn</b>. Không thể hoàn tác.</p>
        <p lang="en">Your account, character and all saved progress will be
           <b>permanently deleted</b> from our servers. This cannot be undone.</p>
      </div>
      <label id="delete-account-xac" className="delete-account-xac" htmlFor="delete-account-input">
        <span id="delete-account-hoi"></span>
        <input id="delete-account-input" type="password" maxLength={128}
               autoComplete="current-password" spellCheck="false" autoCapitalize="off" />
      </label>
      <p id="delete-account-msg" className="delete-account-msg" aria-live="assertive"></p>
      <div className="delete-account-btns">
        <button id="delete-account-cancel" className="btn-sub" type="button">Huỷ · Cancel</button>
        <button id="delete-account-confirm" className="btn-sub delete-account-danger" type="button">
          Xoá vĩnh viễn · Delete permanently
        </button>
        <button id="delete-account-done" className="btn-main hidden" type="button">OK</button>
      </div>
    </div>
  </div>
  <div id="legal" className="hidden" role="dialog" aria-modal="true" aria-labelledby="legal-title">
    <div className="legal-panel">
      <div className="legal-head">
        <h2 id="legal-title">Pháp lý</h2>
        <button id="legal-close" className="btn-sub" type="button" aria-label="Đóng">Đóng</button>
      </div>
      <div id="legal-body" className="legal-body" tabIndex={0}></div>
    </div>
  </div>
<div id="fade"></div>
  <div id="map-loading" className="hidden">
    <div className="map-load-box">
      <span id="map-load-name"></span>
      <div id="map-load-bar"><div id="map-load-fill"></div></div>
    </div>
  </div>
    </>
  );
};
