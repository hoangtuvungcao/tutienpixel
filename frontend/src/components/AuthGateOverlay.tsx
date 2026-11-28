import React from "react";

export const AuthGateOverlay: React.FC = () => {
  return (
    <div id="auth-gate" className="hidden">
    <div id="auth-scenery" aria-hidden="true">
      <div className="auth-canh"></div>
      <div className="auth-canh"></div>
      <div className="auth-suong"></div>
      <div className="auth-linh-khi"></div>
    </div>
    <div className="auth-shell">
    <header className="auth-modern-header">
      <a className="auth-brand" href="/" aria-label="Tu Tiên Pixel Online — Trang chủ">
        <img src="landing-assets/tu-tien-2d-icon.webp" width="44" height="44" alt="" draggable="false" />
        <span><strong>Tu Tiên</strong><small>PIXEL ONLINE</small></span>
      </a>
      <p className="auth-header-world"><span aria-hidden="true"></span>Tiên hiệp · Thế giới mở</p>
      <a className="auth-home-link" href="/">Trang chủ<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6" /></svg></a>
    </header>
    <main className="auth-modern-main">
    <section className="auth-story" aria-labelledby="auth-story-title">
      <p className="auth-story-eyebrow"><span aria-hidden="true"></span>MỘT THẾ GIỚI PIXEL · VÔ HẠN KỲ NGỘ</p>
      <h2 id="auth-story-title">Một niệm tu tiên.<br /><em>Vạn dặm tự do.</em></h2>
      <p className="auth-story-description">Bước qua phàm trần, viết nên tiên lộ của riêng bạn. Tu luyện, kết giao và khám phá những miền đất chưa từng đặt chân.</p>
      <div className="auth-story-features" aria-label="Khám phá thế giới Tu Tiên Pixel">
        <span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m3 18 6-12 4 7 3-5 5 10H3Z" /><path d="m7 10 2 2 2-2M15 11l1 2 1-2" /></svg>Thế giới mở</span>
        <span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m15 3 6 0 0 6-10 10-6-6L15 3Z" /><path d="m6 12-3 3 6 6 3-3M4 20l-1 1M16 4l4 4" /></svg>Tu luyện & đột phá</span>
        <span><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="9" cy="8" r="3" /><path d="M3 20v-2a6 6 0 0 1 12 0v2M16 5a3 3 0 0 1 0 6M18 14a5 5 0 0 1 3 4v2" /></svg>Kết giao đạo hữu</span>
      </div>
      <div className="auth-story-signature" aria-hidden="true"><span></span>TIÊN LỘ RỘNG MỞ. ĐẠO TẠI TỰ TÂM.</div>
    </section>
    <div className="auth-khung">
    <div className="auth-box">
      <span className="auth-goc auth-goc-tl" aria-hidden="true"></span><span className="auth-goc auth-goc-tr" aria-hidden="true"></span><span className="auth-goc auth-goc-bl" aria-hidden="true"></span><span className="auth-goc auth-goc-br" aria-hidden="true"></span>
      <div className="auth-an" aria-hidden="true">
        <svg viewBox="-60 -60 120 120" focusable="false">
          <defs>
            <radialGradient id="auth-an-loi" r="0.62">
              <stop offset="0" stopColor="#3d8a6c"/>
              <stop offset="0.55" stopColor="#15402f"/>
              <stop offset="1" stopColor="#07130d"/>
            </radialGradient>
            <linearGradient id="auth-an-vang" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stopColor="#fff2c4"/>
              <stop offset="0.5" stopColor="#e4c172"/>
              <stop offset="1" stopColor="#9a6f2c"/>
            </linearGradient>
          </defs>
          <circle r="57" fill="#0c0a07" stroke="url(#auth-an-vang)" strokeWidth="1.8"/>
          <circle r="52" fill="none" stroke="#e4c172" strokeOpacity=".3" strokeWidth=".8"/>
          <g className="auth-an-quay" fill="#e4c172">
            <g transform="rotate(0) translate(0 -44)"><rect x="-7" y="-4.5" width="14" height="1.8" rx=".5"/><rect x="-7" y="-0.9" width="14" height="1.8" rx=".5"/><rect x="-7" y="2.7" width="14" height="1.8" rx=".5"/></g>
            <circle transform="rotate(22.5)" cy="-44" r="1.3"/>
            <g transform="rotate(45) translate(0 -44)"><rect x="-7" y="-4.5" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="-4.5" width="5.6" height="1.8" rx=".5"/><rect x="-7" y="-0.9" width="14" height="1.8" rx=".5"/><rect x="-7" y="2.7" width="14" height="1.8" rx=".5"/></g>
            <circle transform="rotate(67.5)" cy="-44" r="1.3"/>
            <g transform="rotate(90) translate(0 -44)"><rect x="-7" y="-4.5" width="14" height="1.8" rx=".5"/><rect x="-7" y="-0.9" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="-0.9" width="5.6" height="1.8" rx=".5"/><rect x="-7" y="2.7" width="14" height="1.8" rx=".5"/></g>
            <circle transform="rotate(112.5)" cy="-44" r="1.3"/>
            <g transform="rotate(135) translate(0 -44)"><rect x="-7" y="-4.5" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="-4.5" width="5.6" height="1.8" rx=".5"/><rect x="-7" y="-0.9" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="-0.9" width="5.6" height="1.8" rx=".5"/><rect x="-7" y="2.7" width="14" height="1.8" rx=".5"/></g>
            <circle transform="rotate(157.5)" cy="-44" r="1.3"/>
            <g transform="rotate(180) translate(0 -44)"><rect x="-7" y="-4.5" width="14" height="1.8" rx=".5"/><rect x="-7" y="-0.9" width="14" height="1.8" rx=".5"/><rect x="-7" y="2.7" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="2.7" width="5.6" height="1.8" rx=".5"/></g>
            <circle transform="rotate(202.5)" cy="-44" r="1.3"/>
            <g transform="rotate(225) translate(0 -44)"><rect x="-7" y="-4.5" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="-4.5" width="5.6" height="1.8" rx=".5"/><rect x="-7" y="-0.9" width="14" height="1.8" rx=".5"/><rect x="-7" y="2.7" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="2.7" width="5.6" height="1.8" rx=".5"/></g>
            <circle transform="rotate(247.5)" cy="-44" r="1.3"/>
            <g transform="rotate(270) translate(0 -44)"><rect x="-7" y="-4.5" width="14" height="1.8" rx=".5"/><rect x="-7" y="-0.9" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="-0.9" width="5.6" height="1.8" rx=".5"/><rect x="-7" y="2.7" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="2.7" width="5.6" height="1.8" rx=".5"/></g>
            <circle transform="rotate(292.5)" cy="-44" r="1.3"/>
            <g transform="rotate(315) translate(0 -44)"><rect x="-7" y="-4.5" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="-4.5" width="5.6" height="1.8" rx=".5"/><rect x="-7" y="-0.9" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="-0.9" width="5.6" height="1.8" rx=".5"/><rect x="-7" y="2.7" width="5.6" height="1.8" rx=".5"/><rect x="1.4" y="2.7" width="5.6" height="1.8" rx=".5"/></g>
            <circle transform="rotate(337.5)" cy="-44" r="1.3"/>
          </g>
          <circle r="35" fill="url(#auth-an-loi)" stroke="url(#auth-an-vang)" strokeWidth="1.5"/>
          <circle r="29" fill="none" stroke="#9fe3c3" strokeOpacity=".22" strokeWidth=".8"/>
          <g className="auth-an-kiem" fill="url(#auth-an-vang)">
            <path d="M0 -28 L3.2 -22 L3.2 8 L-3.2 8 L-3.2 -22 Z"/>
            <path d="M0 -24 V6" stroke="#fff6da" strokeOpacity=".75" strokeWidth=".9" fill="none"/>
            <path d="M-11 8.5 Q0 13 11 8.5 L11 11.5 Q0 16 -11 11.5 Z"/>
            <rect x="-1.9" y="13" width="3.8" height="10" rx="1"/>
            <circle cy="26" r="3"/>
          </g>
        </svg>
      </div>
      <div id="auth-vao" className="auth-mat auth-mat-vao">
        <p className="auth-card-eyebrow">TIÊN LỘ BẮT ĐẦU TỪ ĐÂY</p>
        <h1 id="auth-title">Tu Tiên Pixel Online</h1>
        <p className="auth-sub">Đăng nhập để tiếp nối hành trình của bạn.</p>
        <div className="auth-hoa-van" aria-hidden="true"><i></i></div>
        <div className="auth-cot">
          <div className="auth-field">
            <label className="auth-nhan" htmlFor="auth-name">Đạo hiệu</label>
            <div className="auth-o">
              <svg className="auth-o-icon" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="8" r="4"/><path d="M4 21c1.2-4.2 4.4-6 8-6s6.8 1.8 8 6"/></svg>
              <input id="auth-name" type="text" autoComplete="username"
                     maxLength={64} placeholder="Nhập đạo hiệu" spellCheck="false" />
            </div>
          </div>
          <div className="auth-field">
            <div className="auth-nhan-hang">
              <label className="auth-nhan" htmlFor="auth-pass">Mật khẩu</label>
              <button id="auth-quen-mo" className="auth-quen-mo" type="button">Quên mật khẩu?</button>
            </div>
            <div className="auth-o auth-o-mat-khau">
              <svg className="auth-o-icon" viewBox="0 0 24 24" aria-hidden="true"><rect x="4.5" y="10.5" width="15" height="10" rx="2"/><path d="M8 10.5V7.5a4 4 0 0 1 8 0v3"/><path d="M12 14.5v2.5"/></svg>
              <input id="auth-pass" type="password" autoComplete="current-password"
                     maxLength={72} placeholder="Tối thiểu 6 ký tự" />
              <button id="auth-xem-pass" className="auth-xem" type="button"
                      aria-label="Hiện mật khẩu" aria-pressed="false"><svg viewBox="0 0 24 24" aria-hidden="true"><path className="mo" d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle className="mo" cx="12" cy="12" r="3"/><path className="gach" d="M4 4l16 16"/></svg></button>
            </div>
          </div>
          <div id="auth-captcha" className="auth-field auth-captcha hidden">
            <label className="auth-nhan" htmlFor="auth-captcha-ma">Mã bảo mật</label>
            <div className="auth-captcha-row">
              <input id="auth-captcha-ma" type="text" autoComplete="off" autoCapitalize="characters"
                     maxLength={8} placeholder="Mã bảo mật" spellCheck="false" />
              <button id="auth-captcha-anh" className="auth-captcha-anh" type="button"
                      title="Bấm để đổi mã khác" aria-label="Đổi mã bảo mật khác">
                <img id="auth-captcha-img" alt="Mã bảo mật" width="150" height="50" draggable="false" />
              </button>
            </div>
          </div>
          <label className="auth-terms-check">
            <input id="auth-terms" type="checkbox" />
            <span>Tôi đồng ý với <a href="terms.html" target="_blank" rel="noopener" data-legal>Điều khoản sử dụng</a>, <a href="privacy.html" target="_blank" rel="noopener" data-legal>Chính sách quyền riêng tư</a> và Quy tắc cộng đồng: không khoan dung nội dung phản cảm, quấy rối hoặc lạm dụng.</span>
          </label>
          <details className="auth-terms-details">
            <summary>Đọc nhanh quy tắc cộng đồng</summary>
            <p>Không đăng nội dung thù ghét, tình dục, đe doạ, lừa đảo hoặc vi phạm pháp luật. Bạn có thể báo cáo tin nhắn và chặn người chơi; nội dung bị báo cáo sẽ được nhà phát triển xem xét và xử lý trong vòng 24 giờ.</p>
          </details>
        </div>
        <div className="auth-cot">
          <p id="auth-msg" className="auth-msg" aria-live="polite"></p>
          <div className="auth-actions" role="group" aria-label="Chọn cách vào game">
            <button id="auth-submit" className="auth-btn is-active" type="button">Đăng nhập</button>
            <button id="auth-toggle" className="auth-btn" type="button">Đăng ký</button>
          </div>
          <div className="auth-hoac" aria-hidden="true"><span>hoặc</span></div>
          <button id="auth-guest" className="auth-guest" type="button" aria-describedby="auth-guest-note auth-msg">
            Chơi ngay không cần tài khoản
          </button>
          <p id="auth-guest-note" className="auth-guest-note">Tích đồng ý điều khoản ở trên để chơi ngay. Nhân vật khách được nhớ trên máy này.</p>
        </div>
      </div>
      <div id="auth-quen" className="auth-mat auth-mat-quen hidden">
        <button id="auth-quen-ve" className="auth-ve" type="button" aria-label="Quay lại đăng nhập">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7"/></svg><span>Quay lại</span>
        </button>
        <h2 className="auth-quen-tieu">Tìm Lại Mật Khẩu</h2>
        <p className="auth-sub">Mã 6 số gửi về email đã liên kết với đạo hiệu.</p>
        <div className="auth-hoa-van" aria-hidden="true"><i></i></div>
        <div id="auth-quen-b1">
          <div className="auth-field">
            <label className="auth-nhan" htmlFor="auth-quen-ten">Đạo hiệu</label>
            <div className="auth-o">
              <svg className="auth-o-icon" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="8" r="4"/><path d="M4 21c1.2-4.2 4.4-6 8-6s6.8 1.8 8 6"/></svg>
              <input id="auth-quen-ten" type="text" autoComplete="username"
                     maxLength={64} placeholder="Đạo hiệu đăng nhập" spellCheck="false" />
            </div>
          </div>
          <div id="auth-quen-captcha" className="auth-quen-captcha"></div>
          <button id="auth-quen-gui" className="auth-btn is-active auth-btn-rong" type="button">Gửi mã</button>
        </div>
        <div id="auth-quen-b2" className="hidden">
          <div className="auth-field">
            <label className="auth-nhan" htmlFor="auth-quen-ma">Mã 6 số</label>
            <div className="auth-o">
              <svg className="auth-o-icon" viewBox="0 0 24 24" aria-hidden="true"><rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="M4 7l8 6 8-6"/></svg>
              <input id="auth-quen-ma" type="text" inputMode="numeric" autoComplete="one-time-code"
                     maxLength={6} placeholder="Mã trong email" spellCheck="false" />
            </div>
          </div>
          <div className="auth-field">
            <label className="auth-nhan" htmlFor="auth-quen-pass">Mật khẩu mới</label>
            <div className="auth-o">
              <svg className="auth-o-icon" viewBox="0 0 24 24" aria-hidden="true"><circle cx="8" cy="15" r="4"/><path d="M11 12l8-8M16 7l2.5 2.5M14 9l2 2"/></svg>
              <input id="auth-quen-pass" type="password" autoComplete="new-password"
                     maxLength={72} placeholder="Tối thiểu 6 ký tự" />
            </div>
          </div>
          <button id="auth-quen-dat" className="auth-btn is-active auth-btn-rong" type="button">Đặt mật khẩu</button>
          <button id="auth-quen-lai" className="auth-lien" type="button">Gửi lại mã</button>
        </div>
        <p id="auth-quen-msg" className="auth-msg" aria-live="polite"></p>
        <a id="auth-quen-trang" className="auth-lien hidden" href="https://tutienpixel.online/quen-mat-khau.html"
           target="_blank" rel="noopener">Mở trang tìm lại mật khẩu</a>
      </div>
    </div>
    <div className="auth-duoi">
      <nav id="auth-tai" className="auth-tai" aria-label="Tải game về máy">
        <a id="tai-game-hub" className="auth-tai-nut" href="https://thienthuonline.vn/tai-game" rel="noopener">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v12M7 10l5 5 5-5M4 20h16"/></svg>
          <span>Tải game</span>
        </a>
      </nav>
      <nav className="auth-community" aria-label="Cộng đồng Tu Tiên Pixel">
        <details id="auth-zalo" className="auth-zalo">
          <summary className="auth-tai-nut auth-zalo-nut" aria-label="Chọn Box Zalo">
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h16v13H9l-5 3V4zM8 9h8M8 13h5"/></svg>
            <span>Box Zalo</span>
          </summary>
          <div className="auth-zalo-ds">
            <a href="https://zalo.me/g/ktb5khygwsop0fwrmp96" target="_blank" rel="noopener noreferrer">Box 1</a>
            <a href="https://zalo.me/g/qwqpir2lbrctvqp6gnix" target="_blank" rel="noopener noreferrer">Box 2</a>
            <a href="https://zalo.me/g/d7edzxxngqjd8fndmnaw" target="_blank" rel="noopener noreferrer">Box 3</a>
            <a href="https://zalo.me/g/reovr7sfk9xnmnh6kxb9" target="_blank" rel="noopener noreferrer">Box 5</a>
          </div>
        </details>
      </nav>
    </div>
    <nav className="auth-legal" aria-label="Pháp lý và hỗ trợ">
      <a href="privacy.html" target="_blank" rel="noopener" data-legal>Quyền riêng tư</a>
      <a href="terms.html" target="_blank" rel="noopener" data-legal>Điều khoản</a>
      <a href="support.html" target="_blank" rel="noopener" data-legal>Hỗ trợ</a>
    </nav>
    </div>
    </main>
    <footer className="auth-modern-footer">
      <p>Tiên lộ của bạn. Câu chuyện của bạn.</p>
      <p id="auth-canh-ten" className="auth-canh-ten" aria-hidden="true"></p>
    </footer>
    </div>
  </div>
  );
};
