import React from "react";

export const HudOverlay: React.FC = () => {
  return (
    <div id="hud" className="hidden">
    <div id="tay-trai" className="tay-trai">
      <nav id="tt-cot" className="tt-cot" aria-label="Cột lệnh"></nav>
      <button id="tt-mo" className="tt-mo" type="button" aria-controls="tt-cot"
              aria-expanded="false" aria-label="Mở cột lệnh"><span aria-hidden="true"></span></button>
    </div>
    <div id="hud-left" className="panel" role="button" tabIndex={0}
         aria-label="Mở Hành Trang" aria-controls="bag"
         aria-haspopup="dialog" aria-expanded="false"
         title="Mở Hành Trang (B)">
      <div className="hud-id">
        <div className="face-frame">
          <canvas id="hud-face" width="96" height="96"></canvas>
        </div>
        <div className="hud-info">
          <div id="hud-name">Đạo hữu</div>
          <div id="hud-realm">Phàm Nhân</div>
        </div>
        <div id="hud-wallet" className="hud-wallet" aria-label="Linh Thạch hiện có: 0"
             title="Linh Thạch hiện có">
          <span className="stone-mark" aria-hidden="true">◈</span>
          <strong id="hud-stones">0</strong>
        </div>
        <div className="hon-thu" id="row-hq" hidden title="Oán Hồn" aria-label="Oán Hồn"></div>
        <div className="bar thin" id="row-hs" hidden title="Huyết Sát" aria-label="Huyết Sát"><i id="bar-hs" className="fill hs"></i></div>
      </div>
      <div className="bar resource-bar" id="row-hp">
        <i id="bar-hp" className="fill hp"></i><span className="resource-icon hp-icon" aria-hidden="true">♥</span>
        <span className="bar-label">Khí Huyết</span><strong id="value-hp" className="bar-value">100 / 100</strong>
      </div>
      <div className="bar resource-bar" id="row-mp">
        <i id="bar-mp" className="fill mp"></i><span className="resource-icon mp-icon" aria-hidden="true">✦</span>
        <span id="label-mp" className="bar-label">Linh Lực</span><strong id="value-mp" className="bar-value">0 / 0</strong>
      </div>
      <div className="bar resource-bar" id="row-sp">
        <i id="bar-sp" className="fill sp"></i><span className="resource-icon sp-icon" aria-hidden="true">◉</span>
        <span className="bar-label">Thần Thức</span><strong id="value-sp" className="bar-value">20 / 20</strong>
      </div>
      <div className="bar resource-bar" id="row-bp">
        <i id="bar-bp" className="fill bp"></i><span className="resource-icon bp-icon" aria-hidden="true">◆</span>
        <span className="bar-label">Giáp</span><strong id="value-bp" className="bar-value">40 / 40</strong>
      </div>
      <div className="bar thin" id="row-xp"><i id="bar-xp" className="fill xp"></i><span id="xp-label">Đạo Hạnh</span></div>
    </div>
    <div id="hud-btns" className="hud-btns">
      <button id="btn-su-kien" type="button" title="Sự Kiện" aria-label="Mở bảng Sự Kiện"
              aria-haspopup="dialog">
        <img className="hud-icon" src="assets/ui/hud-icons/icon-hud-event.png" alt="" />
        <span className="hud-action-label" aria-hidden="true">Sự kiện</span>
      </button>
      <button id="btn-fishing-stop" className="hidden" type="button"
              title="Dừng tự động câu cá" aria-label="Dừng tự động câu cá">
        Dừng câu
      </button>
      <button id="btn-chat-compose" type="button" title="Chat nhanh (Enter)"
              aria-label="Mở thanh chat" aria-controls="quick-chat"
              aria-expanded="false">
        <svg className="hud-line-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M5 4.5h14a1.5 1.5 0 0 1 1.5 1.5v10a1.5 1.5 0 0 1-1.5 1.5h-9L4 21V6a1.5 1.5 0 0 1 1-1.5Z"/><path d="M8 9h9M8 13h6"/></svg>
        <span className="hud-action-label" aria-hidden="true">Chat</span>
      </button>
      <button id="btn-chat" title="Thư" aria-label="Mở khung Thư"
              aria-controls="thu" aria-haspopup="dialog" aria-expanded="false">
        <img className="hud-icon" src="assets/ui/hud-icons/icon-hud-mail.png" alt="" />
        <span className="hud-action-label" aria-hidden="true">Thư</span>
      </button>
      <button id="btn-sect" title="Tông Môn" aria-label="Mở Tông Môn">
        <img className="hud-icon" src="assets/ui/hud-icons/icon-hud-sect.png" alt="" />
        <span className="hud-action-label" aria-hidden="true">Tông môn</span>
      </button>
      <button id="btn-settings" type="button" title="Cài Đặt · Settings"
              aria-label="Cài Đặt và tài khoản (Settings &amp; Account)">
        <img className="hud-icon" src="assets/ui/hud-icons/icon-hud-gear.png" alt="" />
        <span className="hud-action-label" aria-hidden="true">Cài đặt</span>
      </button>
    </div>
    <div id="hud-journal">
      <div id="hud-buffs" className="hud-buffs hidden" aria-live="off"></div>
      <div id="quest-tracker" className="panel hidden">
        <div className="quest-head">
          <button id="quest-open" type="button" title="Xem chi tiết việc đang làm">
            <span className="q-stage" id="quest-stage">
              <span className="q-stage-full" id="quest-stage-full">Giai đoạn 1</span>
              <span className="q-stage-short" id="quest-stage-short">Giai đoạn 1</span>
            </span>
            <span className="q-more" aria-hidden="true">☰</span>
          </button>
          <button id="quest-collapse" type="button" className="q-collapse"
                  aria-controls="quest-objectives" aria-expanded="true"
                  aria-label="Thu gọn nhiệm vụ" title="Thu gọn nhiệm vụ">▴</button>
        </div>
        <ul id="quest-objectives"></ul>
        <div className="q-hint" id="quest-hint" hidden></div>
      </div>
    </div>
    <div id="hud-right" className="panel">
      <canvas id="minimap" width="180" height="135"
              aria-label="Chạm để nhân vật tự di chuyển tới vị trí trên bản đồ"
              title="Chạm để nhân vật tự di chuyển tới vị trí trên bản đồ"></canvas>
      <div id="hud-map">Chân Núi Tản Viên</div>
      <div id="hud-weather" className="hidden" role="status" aria-live="off"></div>
    </div>
    <section id="party-hud" className="panel hidden" aria-label="Tổ đội">
      <header className="party-head">
        <span>Tổ Đội</span>
        <button id="party-fold" className="party-fold" type="button" aria-expanded="true"
                aria-controls="party-members" aria-label="Thu gọn tổ đội"
                title="Thu gọn tổ đội"><i aria-hidden="true"></i><b id="party-count">0/6</b></button>
        <button id="party-chat" className="party-manage party-chat" type="button"
                aria-label="Chat tổ đội" title="Chat tổ đội"><svg viewBox="0 0 12 12" width="12" height="12"
                aria-hidden="true"><path d="M1.5 2h9a.5.5 0 0 1 .5.5v5a.5.5 0 0 1-.5.5H5l-2.5 2V8h-1a.5.5 0 0 1-.5-.5v-5a.5.5 0 0 1 .5-.5z"
                fill="currentColor"/></svg></button>
        <button id="party-manage" className="party-manage" type="button"
                aria-label="Quản lý tổ đội" title="Rời đội · nhường · mời rời">☰</button>
      </header>
      <div id="party-buff" className="party-buff hidden"></div>
      <div id="party-members"></div>
      <div id="party-say" className="party-say hidden" role="status" aria-live="polite"></div>
    </section>
    <div id="hud-target" className="panel hidden">
      <div className="t-head">
        <span id="target-name">Bọ Ngựa</span>
        <span id="target-level">CG.1</span>
      </div>
      <div className="bar"><i id="bar-target-hp" className="fill hp"></i><span id="target-hp">2 / 2</span></div>
    </div>
    <section id="invite-hud" className="panel hidden" role="dialog"
             aria-live="assertive" aria-label="Lời mời đang chờ" aria-hidden="true">
      <div className="invite-kicker">LỜI MỜI</div>
      <div className="invite-head">
        <strong id="invite-title">Lời mời</strong>
        <span id="invite-from"></span>
      </div>
      <p id="invite-text"></p>
      <div id="invite-actions" className="invite-actions">
        <button id="invite-accept" className="invite-action accept" type="button">Đồng ý</button>
        <button id="invite-decline" className="invite-action decline" type="button">Không</button>
      </div>
    </section>
    <div id="ritual-caption" className="hidden"></div>
    <div id="world-chat-banner" className="world-chat-banner hidden" role="status"
         aria-live="polite" aria-label="Chat Thế Giới">
      <span id="world-chat-line"></span>
    </div>
    <div id="quick-chat" className="panel quick-chat hidden" role="group"
         aria-label="Thanh chat">
      <div className="quick-chat-channels" role="tablist" aria-label="Kênh chat">
        <button id="quick-chat-map" className="quick-chat-channel on" type="button"
                role="tab" aria-selected="true">Bản Đồ</button>
        <button id="quick-chat-world" className="quick-chat-channel" type="button"
                role="tab" aria-selected="false">Thế Giới</button>
        <button id="quick-chat-party" className="quick-chat-channel hidden" type="button"
                role="tab" aria-selected="false">Tổ Đội</button>
      </div>
      <input id="quick-chat-input" type="text" maxLength={200} autoComplete="off"
             spellCheck="false" placeholder="Nhập lời muốn nói…"
             aria-label="Lời muốn nói" />
      <button id="quick-chat-send" className="quick-chat-action" type="button">Gửi</button>
      <button id="quick-chat-close" className="quick-chat-action secondary" type="button">Đóng</button>
    </div>
    <div id="hud-foot">
      <div id="game-clock" title="Giờ máy chủ (UTC+7)">--:--:--</div>
      <div id="hud-where"><span id="hud-pos">( 0 , 0 )</span> · <span id="hud-fps">60 FPS</span></div>
    </div>
    <div id="hud-keys" className="panel dim">
      <b>WASD</b>/<b>↑↓←→</b> di chuyển · <b>Space</b> xuất chiêu ·
      <b>E</b> quan sát · <b>Tab</b> đổi mục tiêu · <b>Q</b> đả tọa · <b>1–8</b> tung chiêu · <b>F</b> ngự kiếm · <b>B</b> túi đồ · <b>N</b> kỹ năng · <b>H J K L</b> vòng chiêu · <b>P</b> tỉ thí · <b>Shift</b> bật/tắt chạy · <b>T</b> tự động · <b>Enter</b> nói chuyện · <b>Esc</b> menu
    </div>
    <section id="thu" className="panel hidden" role="dialog" aria-label="Khung Thư">
      <header className="thu-head">
        <span className="thu-nhan">✉</span>
        <div className="thu-danh">
          <span id="thu-title" className="thu-title">Bản Đồ</span>
          <span id="thu-note" className="thu-note"></span>
        </div>
        <button id="thu-chan" className="thu-close thu-chan hidden" type="button"
                aria-label="Danh sách đã chặn">⊘</button>
        <button id="thu-close" className="thu-close" type="button"
                aria-label="Đóng khung Thư">✕</button>
      </header>
      <div id="thu-chan-list" className="thu-chan-list hidden" aria-label="Người đã chặn"></div>
      <div className="thu-than">
        <nav id="thu-rail" className="thu-rail" aria-label="Danh sách mục"></nav>
        <div className="thu-chinh">
          <div id="thu-log" className="thu-log" role="log" aria-live="polite"></div>
          <div id="thu-act" className="thu-act hidden"></div>
          <div className="thu-row">
            <input id="thu-input" type="text" maxLength={200} autoComplete="off"
                   spellCheck="false" placeholder="Nói với đồng đạo quanh đây…"
                   aria-label="Lời muốn nói" />
            <button id="thu-send" className="thu-send" type="button" aria-label="Gửi">Gửi</button>
          </div>
        </div>
      </div>
    </section>
    <div id="hotbar" className="hotbar hidden" role="group" aria-label="Thanh chiêu">
      <button id="hb-thu" className="hb-thu" type="button" aria-expanded="true"
              aria-label="Ẩn thanh chiêu" title="Ẩn / hiện thanh chiêu">▾</button>
    </div>
    <div id="phu-bar" className="phu-bar hidden" role="group" aria-label="Thanh phù chú"></div>
  </div>
  );
};
