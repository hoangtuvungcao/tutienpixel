import React from "react";

export const CharacterCreatorOverlay: React.FC = () => {
  return (
    <div id="creator" className="overlay hidden" aria-labelledby="cc-tieu-de">
    <div className="cc-khung">
      <h1 id="cc-tieu-de" className="sr-only">Tạo Đạo Thể</h1>
      <section className="sel-card cc-gioi-o">
        <h3 className="sr-only"><span className="sel-title">Giới tính</span><span className="sel-count" aria-hidden="true"></span></h3>
        <div className="row sel" id="opt-gender"></div>
      </section>
      <section className="sel-card cc-ao">
        <h3 className="sr-only"><span className="sel-title">Y phục</span></h3>
        <div className="preview-stage cc-san" title="Kéo ngang để xoay">
          <div className="cc-ten-dau" aria-hidden="true">
            <b id="cc-ten-dau"></b>
            <span id="cc-canh-gioi"></span>
          </div>
          <canvas id="preview" width="256" height="384" aria-label="Nhân vật xem trước"></canvas>
        </div>
        <div className="row sel" id="opt-outfit"></div>
        <div className="cc-ao-ten" aria-live="polite"><span className="sel-count"></span></div>
      </section>
      <div className="cc-duoi">
        <section className="creator-name-section">
          <label className="sr-only" htmlFor="opt-name">Đạo hiệu</label>
          <input id="opt-name" type="text" maxLength={12} spellCheck="false"
                 autoComplete="off" autoCapitalize="none" autoFocus
                 aria-describedby="name-hint" placeholder="Nhập đạo hiệu" />
          <small id="name-hint">3–12 ký tự, bắt đầu bằng chữ cái, chỉ gồm chữ và số</small>
        </section>
        <button id="btn-enter" className="btn-enter" type="button"><span>Bước Vào Tiên Đồ</span></button>
      </div>
    </div>
  </div>
  );
};
