const __vite__mapDeps=(i,m=__vite__mapDeps,d=(m.f||(m.f=["js/engineModules.js","js/engine-core-data.js","js/engine-sprites-maps.js","js/engine-vfx-cutscenes.js","js/engine-network-ui.js"])))=>i.map(i=>d[i]);
import "./modulepreload-polyfill.js";
import { j as jsxRuntimeExports, r as reactExports, z as ReactDOM } from "./react-vendor.js";
const LoadingOverlay = ({ bootError, onRetry }) => {
  return /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "loading", className: bootError ? "failed" : void 0, role: bootError ? "alert" : void 0, children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "load-box", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsx("h1", { children: "Tu Tiên Pixel" }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "load-phase", children: bootError ? "Không thể khởi động trò chơi." : "Đang khai mở Tiên Đồ…" }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "load-bar", role: "progressbar", "aria-labelledby": "load-phase", children: /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "load-bar-fill" }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "load-meta", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "load-pct", children: "0%" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "load-detail", children: bootError || "" })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "load-tip" }),
    bootError && /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", onClick: onRetry, children: "Thử lại" })
  ] }) });
};
const AuthGateOverlay = () => {
  return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "auth-gate", className: "hidden", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "auth-scenery", "aria-hidden": "true", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "auth-canh" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "auth-canh" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "auth-suong" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "auth-linh-khi" })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "auth-canh-ten", className: "auth-canh-ten", "aria-hidden": "true" }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-khung", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-box", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "auth-goc auth-goc-tl", "aria-hidden": "true" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "auth-goc auth-goc-tr", "aria-hidden": "true" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "auth-goc auth-goc-bl", "aria-hidden": "true" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "auth-goc auth-goc-br", "aria-hidden": "true" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "auth-an", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("svg", { viewBox: "-60 -60 120 120", focusable: "false", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("defs", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("radialGradient", { id: "auth-an-loi", r: "0.62", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("stop", { offset: "0", stopColor: "#3d8a6c" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("stop", { offset: "0.55", stopColor: "#15402f" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("stop", { offset: "1", stopColor: "#07130d" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("linearGradient", { id: "auth-an-vang", x1: "0", y1: "0", x2: "0", y2: "1", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("stop", { offset: "0", stopColor: "#fff2c4" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("stop", { offset: "0.5", stopColor: "#e4c172" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("stop", { offset: "1", stopColor: "#9a6f2c" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { r: "57", fill: "#0c0a07", stroke: "url(#auth-an-vang)", strokeWidth: "1.8" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { r: "52", fill: "none", stroke: "#e4c172", strokeOpacity: ".3", strokeWidth: ".8" }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { className: "auth-an-quay", fill: "#e4c172", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { transform: "rotate(0) translate(0 -44)", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-4.5", width: "14", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-0.9", width: "14", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "2.7", width: "14", height: "1.8", rx: ".5" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { transform: "rotate(22.5)", cy: "-44", r: "1.3" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { transform: "rotate(45) translate(0 -44)", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-4.5", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "-4.5", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-0.9", width: "14", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "2.7", width: "14", height: "1.8", rx: ".5" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { transform: "rotate(67.5)", cy: "-44", r: "1.3" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { transform: "rotate(90) translate(0 -44)", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-4.5", width: "14", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-0.9", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "-0.9", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "2.7", width: "14", height: "1.8", rx: ".5" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { transform: "rotate(112.5)", cy: "-44", r: "1.3" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { transform: "rotate(135) translate(0 -44)", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-4.5", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "-4.5", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-0.9", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "-0.9", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "2.7", width: "14", height: "1.8", rx: ".5" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { transform: "rotate(157.5)", cy: "-44", r: "1.3" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { transform: "rotate(180) translate(0 -44)", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-4.5", width: "14", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-0.9", width: "14", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "2.7", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "2.7", width: "5.6", height: "1.8", rx: ".5" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { transform: "rotate(202.5)", cy: "-44", r: "1.3" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { transform: "rotate(225) translate(0 -44)", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-4.5", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "-4.5", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-0.9", width: "14", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "2.7", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "2.7", width: "5.6", height: "1.8", rx: ".5" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { transform: "rotate(247.5)", cy: "-44", r: "1.3" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { transform: "rotate(270) translate(0 -44)", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-4.5", width: "14", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-0.9", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "-0.9", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "2.7", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "2.7", width: "5.6", height: "1.8", rx: ".5" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { transform: "rotate(292.5)", cy: "-44", r: "1.3" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { transform: "rotate(315) translate(0 -44)", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-4.5", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "-4.5", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "-0.9", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "-0.9", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-7", y: "2.7", width: "5.6", height: "1.8", rx: ".5" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "1.4", y: "2.7", width: "5.6", height: "1.8", rx: ".5" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { transform: "rotate(337.5)", cy: "-44", r: "1.3" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { r: "35", fill: "url(#auth-an-loi)", stroke: "url(#auth-an-vang)", strokeWidth: "1.5" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { r: "29", fill: "none", stroke: "#9fe3c3", strokeOpacity: ".22", strokeWidth: ".8" }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("g", { className: "auth-an-kiem", fill: "url(#auth-an-vang)", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M0 -28 L3.2 -22 L3.2 8 L-3.2 8 L-3.2 -22 Z" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M0 -24 V6", stroke: "#fff6da", strokeOpacity: ".75", strokeWidth: ".9", fill: "none" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M-11 8.5 Q0 13 11 8.5 L11 11.5 Q0 16 -11 11.5 Z" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "-1.9", y: "13", width: "3.8", height: "10", rx: "1" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { cy: "26", r: "3" })
          ] })
        ] }) }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "auth-vao", className: "auth-mat auth-mat-vao", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("h1", { id: "auth-title", children: "Tu Tiên Pixel Online" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { className: "auth-sub", children: "Tiên lộ mở ra, đạo hữu cùng hành." }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "auth-hoa-van", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("i", {}) }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-cot", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-field", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("label", { className: "auth-nhan", htmlFor: "auth-name", children: "Đạo hiệu" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-o", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("svg", { className: "auth-o-icon", viewBox: "0 0 24 24", "aria-hidden": "true", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { cx: "12", cy: "8", r: "4" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M4 21c1.2-4.2 4.4-6 8-6s6.8 1.8 8 6" })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "input",
                  {
                    id: "auth-name",
                    type: "text",
                    autoComplete: "username",
                    maxLength: 64,
                    placeholder: "Nhập đạo hiệu",
                    spellCheck: "false"
                  }
                )
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-field", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-nhan-hang", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("label", { className: "auth-nhan", htmlFor: "auth-pass", children: "Mật khẩu" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "auth-quen-mo", className: "auth-quen-mo", type: "button", children: "Quên mật khẩu?" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-o auth-o-mat-khau", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("svg", { className: "auth-o-icon", viewBox: "0 0 24 24", "aria-hidden": "true", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "4.5", y: "10.5", width: "15", height: "10", rx: "2" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M8 10.5V7.5a4 4 0 0 1 8 0v3" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M12 14.5v2.5" })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "input",
                  {
                    id: "auth-pass",
                    type: "password",
                    autoComplete: "current-password",
                    maxLength: 72,
                    placeholder: "Tối thiểu 6 ký tự"
                  }
                ),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "button",
                  {
                    id: "auth-xem-pass",
                    className: "auth-xem",
                    type: "button",
                    "aria-label": "Hiện mật khẩu",
                    "aria-pressed": "false",
                    children: /* @__PURE__ */ jsxRuntimeExports.jsxs("svg", { viewBox: "0 0 24 24", "aria-hidden": "true", children: [
                      /* @__PURE__ */ jsxRuntimeExports.jsx("path", { className: "mo", d: "M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z" }),
                      /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { className: "mo", cx: "12", cy: "12", r: "3" }),
                      /* @__PURE__ */ jsxRuntimeExports.jsx("path", { className: "gach", d: "M4 4l16 16" })
                    ] })
                  }
                )
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "auth-captcha", className: "auth-field auth-captcha hidden", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("label", { className: "auth-nhan", htmlFor: "auth-captcha-ma", children: "Mã bảo mật" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-captcha-row", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "input",
                  {
                    id: "auth-captcha-ma",
                    type: "text",
                    autoComplete: "off",
                    autoCapitalize: "characters",
                    maxLength: 8,
                    placeholder: "Mã bảo mật",
                    spellCheck: "false"
                  }
                ),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "button",
                  {
                    id: "auth-captcha-anh",
                    className: "auth-captcha-anh",
                    type: "button",
                    title: "Bấm để đổi mã khác",
                    "aria-label": "Đổi mã bảo mật khác",
                    children: /* @__PURE__ */ jsxRuntimeExports.jsx("img", { id: "auth-captcha-img", alt: "Mã bảo mật", width: "150", height: "50", draggable: "false" })
                  }
                )
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { className: "auth-terms-check", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("input", { id: "auth-terms", type: "checkbox" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
                "Tôi đồng ý với ",
                /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "terms.html", target: "_blank", rel: "noopener", "data-legal": true, children: "Điều khoản sử dụng" }),
                ", ",
                /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "privacy.html", target: "_blank", rel: "noopener", "data-legal": true, children: "Chính sách quyền riêng tư" }),
                " và Quy tắc cộng đồng: không khoan dung nội dung phản cảm, quấy rối hoặc lạm dụng."
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("details", { className: "auth-terms-details", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("summary", { children: "Đọc nhanh quy tắc cộng đồng" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Không đăng nội dung thù ghét, tình dục, đe doạ, lừa đảo hoặc vi phạm pháp luật. Bạn có thể báo cáo tin nhắn và chặn người chơi; nội dung bị báo cáo sẽ được nhà phát triển xem xét và xử lý trong vòng 24 giờ." })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-cot", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "auth-msg", className: "auth-msg", "aria-live": "polite" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-actions", role: "group", "aria-label": "Chọn cách vào game", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "auth-submit", className: "auth-btn is-active", type: "button", children: "Đăng nhập" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "auth-toggle", className: "auth-btn", type: "button", children: "Đăng ký" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "auth-hoac", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "hoặc" }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "auth-guest", className: "auth-guest", type: "button", children: "Chơi ngay không cần tài khoản" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("p", { className: "auth-guest-note", children: "Tài khoản khách nhớ trên máy này · đăng ký để giữ nhân vật lâu dài" })
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "auth-quen", className: "auth-mat auth-mat-quen hidden", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "auth-quen-ve", className: "auth-ve", type: "button", "aria-label": "Quay lại đăng nhập", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("svg", { viewBox: "0 0 24 24", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M15 5l-7 7 7 7" }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Quay lại" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { className: "auth-quen-tieu", children: "Tìm Lại Mật Khẩu" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { className: "auth-sub", children: "Mã 6 số gửi về email đã liên kết với đạo hiệu." }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "auth-hoa-van", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("i", {}) }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "auth-quen-b1", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-field", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("label", { className: "auth-nhan", htmlFor: "auth-quen-ten", children: "Đạo hiệu" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-o", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("svg", { className: "auth-o-icon", viewBox: "0 0 24 24", "aria-hidden": "true", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { cx: "12", cy: "8", r: "4" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M4 21c1.2-4.2 4.4-6 8-6s6.8 1.8 8 6" })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "input",
                  {
                    id: "auth-quen-ten",
                    type: "text",
                    autoComplete: "username",
                    maxLength: 64,
                    placeholder: "Đạo hiệu đăng nhập",
                    spellCheck: "false"
                  }
                )
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "auth-quen-captcha", className: "auth-quen-captcha" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "auth-quen-gui", className: "auth-btn is-active auth-btn-rong", type: "button", children: "Gửi mã" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "auth-quen-b2", className: "hidden", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-field", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("label", { className: "auth-nhan", htmlFor: "auth-quen-ma", children: "Mã 6 số" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-o", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("svg", { className: "auth-o-icon", viewBox: "0 0 24 24", "aria-hidden": "true", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("rect", { x: "3.5", y: "5.5", width: "17", height: "13", rx: "2" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M4 7l8 6 8-6" })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "input",
                  {
                    id: "auth-quen-ma",
                    type: "text",
                    inputMode: "numeric",
                    autoComplete: "one-time-code",
                    maxLength: 6,
                    placeholder: "Mã trong email",
                    spellCheck: "false"
                  }
                )
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-field", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("label", { className: "auth-nhan", htmlFor: "auth-quen-pass", children: "Mật khẩu mới" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-o", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("svg", { className: "auth-o-icon", viewBox: "0 0 24 24", "aria-hidden": "true", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { cx: "8", cy: "15", r: "4" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M11 12l8-8M16 7l2.5 2.5M14 9l2 2" })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "input",
                  {
                    id: "auth-quen-pass",
                    type: "password",
                    autoComplete: "new-password",
                    maxLength: 72,
                    placeholder: "Tối thiểu 6 ký tự"
                  }
                )
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "auth-quen-dat", className: "auth-btn is-active auth-btn-rong", type: "button", children: "Đặt mật khẩu" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "auth-quen-lai", className: "auth-lien", type: "button", children: "Gửi lại mã" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "auth-quen-msg", className: "auth-msg", "aria-live": "polite" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(
            "a",
            {
              id: "auth-quen-trang",
              className: "auth-lien hidden",
              href: "https://tutienpixel.online/quen-mat-khau.html",
              target: "_blank",
              rel: "noopener",
              children: "Mở trang tìm lại mật khẩu"
            }
          )
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-duoi", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("nav", { id: "auth-tai", className: "auth-tai", "aria-label": "Tải game về máy", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("a", { id: "tai-game-hub", className: "auth-tai-nut", href: "https://thienthuonline.vn/tai-game", rel: "noopener", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("svg", { viewBox: "0 0 24 24", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M12 3v12M7 10l5 5 5-5M4 20h16" }) }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Tải game" })
        ] }) }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("nav", { className: "auth-community", "aria-label": "Cộng đồng Tu Tiên Pixel", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("details", { id: "auth-zalo", className: "auth-zalo", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("summary", { className: "auth-tai-nut auth-zalo-nut", "aria-label": "Chọn Box Zalo", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("svg", { viewBox: "0 0 24 24", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M4 4h16v13H9l-5 3V4zM8 9h8M8 13h5" }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Box Zalo" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "auth-zalo-ds", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "https://zalo.me/g/ktb5khygwsop0fwrmp96", target: "_blank", rel: "noopener noreferrer", children: "Box 1" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "https://zalo.me/g/qwqpir2lbrctvqp6gnix", target: "_blank", rel: "noopener noreferrer", children: "Box 2" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "https://zalo.me/g/d7edzxxngqjd8fndmnaw", target: "_blank", rel: "noopener noreferrer", children: "Box 3" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "https://zalo.me/g/reovr7sfk9xnmnh6kxb9", target: "_blank", rel: "noopener noreferrer", children: "Box 5" })
          ] })
        ] }) })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("nav", { className: "auth-legal", "aria-label": "Pháp lý và hỗ trợ", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "privacy.html", target: "_blank", rel: "noopener", "data-legal": true, children: "Quyền riêng tư" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "terms.html", target: "_blank", rel: "noopener", "data-legal": true, children: "Điều khoản" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "support.html", target: "_blank", rel: "noopener", "data-legal": true, children: "Hỗ trợ" })
      ] })
    ] })
  ] });
};
const HudOverlay = () => {
  return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "hud", className: "hidden", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "tay-trai", className: "tay-trai", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("nav", { id: "tt-cot", className: "tt-cot", "aria-label": "Cột lệnh" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx(
        "button",
        {
          id: "tt-mo",
          className: "tt-mo",
          type: "button",
          "aria-controls": "tt-cot",
          "aria-expanded": "false",
          "aria-label": "Mở cột lệnh",
          children: /* @__PURE__ */ jsxRuntimeExports.jsx("span", { "aria-hidden": "true" })
        }
      )
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs(
      "div",
      {
        id: "hud-left",
        className: "panel",
        role: "button",
        tabIndex: 0,
        "aria-label": "Mở Hành Trang",
        "aria-controls": "bag",
        "aria-haspopup": "dialog",
        "aria-expanded": "false",
        title: "Mở Hành Trang (B)",
        children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "hud-id", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "face-frame", children: /* @__PURE__ */ jsxRuntimeExports.jsx("canvas", { id: "hud-face", width: "96", height: "96" }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "hud-info", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hud-name", children: "Đạo hữu" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hud-realm", children: "Phàm Nhân" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs(
              "div",
              {
                id: "hud-wallet",
                className: "hud-wallet",
                "aria-label": "Linh Thạch hiện có: 0",
                title: "Linh Thạch hiện có",
                children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "stone-mark", "aria-hidden": "true", children: "◈" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "hud-stones", children: "0" })
                ]
              }
            ),
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "hon-thu", id: "row-hq", hidden: true, title: "Oán Hồn", "aria-label": "Oán Hồn" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "bar thin", id: "row-hs", hidden: true, title: "Huyết Sát", "aria-label": "Huyết Sát", children: /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "bar-hs", className: "fill hs" }) })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bar resource-bar", id: "row-hp", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "bar-hp", className: "fill hp" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "resource-icon hp-icon", "aria-hidden": "true", children: "♥" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "bar-label", children: "Khí Huyết" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "value-hp", className: "bar-value", children: "100 / 100" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bar resource-bar", id: "row-mp", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "bar-mp", className: "fill mp" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "resource-icon mp-icon", "aria-hidden": "true", children: "✦" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "label-mp", className: "bar-label", children: "Linh Lực" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "value-mp", className: "bar-value", children: "0 / 0" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bar resource-bar", id: "row-sp", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "bar-sp", className: "fill sp" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "resource-icon sp-icon", "aria-hidden": "true", children: "◉" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "bar-label", children: "Thần Thức" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "value-sp", className: "bar-value", children: "20 / 20" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bar resource-bar", id: "row-bp", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "bar-bp", className: "fill bp" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "resource-icon bp-icon", "aria-hidden": "true", children: "◆" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "bar-label", children: "Giáp" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "value-bp", className: "bar-value", children: "40 / 40" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bar thin", id: "row-xp", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "bar-xp", className: "fill xp" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "xp-label", children: "Đạo Hạnh" })
          ] })
        ]
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "hud-btns", className: "hud-btns", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx(
        "button",
        {
          id: "btn-su-kien",
          type: "button",
          title: "Sự Kiện",
          "aria-label": "Mở bảng Sự Kiện",
          "aria-haspopup": "dialog",
          children: /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "hud-icon", src: "assets/ui/hud-icons/icon-hud-event.png", alt: "" })
        }
      ),
      /* @__PURE__ */ jsxRuntimeExports.jsx(
        "button",
        {
          id: "btn-fishing-stop",
          className: "hidden",
          type: "button",
          title: "Dừng tự động câu cá",
          "aria-label": "Dừng tự động câu cá",
          children: "Dừng câu"
        }
      ),
      /* @__PURE__ */ jsxRuntimeExports.jsx(
        "button",
        {
          id: "btn-chat-compose",
          type: "button",
          title: "Chat nhanh (Enter)",
          "aria-label": "Mở thanh chat",
          "aria-controls": "quick-chat",
          "aria-expanded": "false",
          children: "Chat"
        }
      ),
      /* @__PURE__ */ jsxRuntimeExports.jsx(
        "button",
        {
          id: "btn-chat",
          title: "Thư",
          "aria-label": "Mở khung Thư",
          "aria-controls": "thu",
          "aria-haspopup": "dialog",
          "aria-expanded": "false",
          children: /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "hud-icon", src: "assets/ui/hud-icons/icon-hud-mail.png", alt: "" })
        }
      ),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "btn-sect", title: "Tông Môn", "aria-label": "Mở Tông Môn", children: /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "hud-icon", src: "assets/ui/hud-icons/icon-hud-sect.png", alt: "" }) }),
      /* @__PURE__ */ jsxRuntimeExports.jsx(
        "button",
        {
          id: "btn-settings",
          type: "button",
          title: "Cài Đặt · Settings",
          "aria-label": "Cài Đặt và tài khoản (Settings & Account)",
          children: /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "hud-icon", src: "assets/ui/hud-icons/icon-hud-gear.png", alt: "" })
        }
      )
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "hud-journal", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hud-buffs", className: "hud-buffs hidden", "aria-live": "off" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "quest-tracker", className: "panel hidden", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "quest-head", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "quest-open", type: "button", title: "Xem chi tiết việc đang làm", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "q-stage", id: "quest-stage", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "q-stage-full", id: "quest-stage-full", children: "Giai đoạn 1" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "q-stage-short", id: "quest-stage-short", children: "Giai đoạn 1" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "q-more", "aria-hidden": "true", children: "☰" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(
            "button",
            {
              id: "quest-collapse",
              type: "button",
              className: "q-collapse",
              "aria-controls": "quest-objectives",
              "aria-expanded": "true",
              "aria-label": "Thu gọn nhiệm vụ",
              title: "Thu gọn nhiệm vụ",
              children: "▴"
            }
          )
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("ul", { id: "quest-objectives" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "q-hint", id: "quest-hint", hidden: true })
      ] })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "hud-right", className: "panel", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx(
        "canvas",
        {
          id: "minimap",
          width: "180",
          height: "135",
          "aria-label": "Chạm để nhân vật tự di chuyển tới vị trí trên bản đồ",
          title: "Chạm để nhân vật tự di chuyển tới vị trí trên bản đồ"
        }
      ),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hud-map", children: "Chân Núi Tản Viên" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hud-weather", className: "hidden", role: "status", "aria-live": "off" })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { id: "party-hud", className: "panel hidden", "aria-label": "Tổ đội", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "party-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Tổ Đội" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs(
          "button",
          {
            id: "party-fold",
            className: "party-fold",
            type: "button",
            "aria-expanded": "true",
            "aria-controls": "party-members",
            "aria-label": "Thu gọn tổ đội",
            title: "Thu gọn tổ đội",
            children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "party-count", children: "0/6" })
            ]
          }
        ),
        /* @__PURE__ */ jsxRuntimeExports.jsx(
          "button",
          {
            id: "party-chat",
            className: "party-manage party-chat",
            type: "button",
            "aria-label": "Chat tổ đội",
            title: "Chat tổ đội",
            children: /* @__PURE__ */ jsxRuntimeExports.jsx(
              "svg",
              {
                viewBox: "0 0 12 12",
                width: "12",
                height: "12",
                "aria-hidden": "true",
                children: /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "path",
                  {
                    d: "M1.5 2h9a.5.5 0 0 1 .5.5v5a.5.5 0 0 1-.5.5H5l-2.5 2V8h-1a.5.5 0 0 1-.5-.5v-5a.5.5 0 0 1 .5-.5z",
                    fill: "currentColor"
                  }
                )
              }
            )
          }
        ),
        /* @__PURE__ */ jsxRuntimeExports.jsx(
          "button",
          {
            id: "party-manage",
            className: "party-manage",
            type: "button",
            "aria-label": "Quản lý tổ đội",
            title: "Rời đội · nhường · mời rời",
            children: "☰"
          }
        )
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "party-buff", className: "party-buff hidden" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "party-members" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "party-say", className: "party-say hidden", role: "status", "aria-live": "polite" })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "hud-target", className: "panel hidden", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "t-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "target-name", children: "Bọ Ngựa" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "target-level", children: "CG.1" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bar", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "bar-target-hp", className: "fill hp" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "target-hp", children: "2 / 2" })
      ] })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs(
      "section",
      {
        id: "invite-hud",
        className: "panel hidden",
        role: "dialog",
        "aria-live": "assertive",
        "aria-label": "Lời mời đang chờ",
        "aria-hidden": "true",
        children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "invite-kicker", children: "LỜI MỜI" }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "invite-head", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "invite-title", children: "Lời mời" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "invite-from" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "invite-text" }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "invite-actions", className: "invite-actions", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "invite-accept", className: "invite-action accept", type: "button", children: "Đồng ý" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "invite-decline", className: "invite-action decline", type: "button", children: "Không" })
          ] })
        ]
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "ritual-caption", className: "hidden" }),
    /* @__PURE__ */ jsxRuntimeExports.jsx(
      "div",
      {
        id: "world-chat-banner",
        className: "world-chat-banner hidden",
        role: "status",
        "aria-live": "polite",
        "aria-label": "Chat Thế Giới",
        children: /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "world-chat-line" })
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsxs(
      "div",
      {
        id: "quick-chat",
        className: "panel quick-chat hidden",
        role: "group",
        "aria-label": "Thanh chat",
        children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "quick-chat-channels", role: "tablist", "aria-label": "Kênh chat", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(
              "button",
              {
                id: "quick-chat-map",
                className: "quick-chat-channel on",
                type: "button",
                role: "tab",
                "aria-selected": "true",
                children: "Bản Đồ"
              }
            ),
            /* @__PURE__ */ jsxRuntimeExports.jsx(
              "button",
              {
                id: "quick-chat-world",
                className: "quick-chat-channel",
                type: "button",
                role: "tab",
                "aria-selected": "false",
                children: "Thế Giới"
              }
            ),
            /* @__PURE__ */ jsxRuntimeExports.jsx(
              "button",
              {
                id: "quick-chat-party",
                className: "quick-chat-channel hidden",
                type: "button",
                role: "tab",
                "aria-selected": "false",
                children: "Tổ Đội"
              }
            )
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(
            "input",
            {
              id: "quick-chat-input",
              type: "text",
              maxLength: 200,
              autoComplete: "off",
              spellCheck: "false",
              placeholder: "Nhập lời muốn nói…",
              "aria-label": "Lời muốn nói"
            }
          ),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "quick-chat-send", className: "quick-chat-action", type: "button", children: "Gửi" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "quick-chat-close", className: "quick-chat-action secondary", type: "button", children: "Đóng" })
        ]
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "hud-foot", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "game-clock", title: "Giờ máy chủ (UTC+7)", children: "--:--:--" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "hud-where", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "hud-pos", children: "( 0 , 0 )" }),
        " · ",
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "hud-fps", children: "60 FPS" })
      ] })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "hud-keys", className: "panel dim", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "WASD" }),
      "/",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "↑↓←→" }),
      " di chuyển · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Space" }),
      " xuất chiêu ·",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "E" }),
      " quan sát · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Tab" }),
      " đổi mục tiêu · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Q" }),
      " đả tọa · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "1–8" }),
      " tung chiêu · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "F" }),
      " ngự kiếm · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "B" }),
      " túi đồ · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "N" }),
      " kỹ năng · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "H J K L" }),
      " vòng chiêu · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "P" }),
      " tỉ thí · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Shift" }),
      " bật/tắt chạy · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "T" }),
      " tự động · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Enter" }),
      " nói chuyện · ",
      /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Esc" }),
      " menu"
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { id: "thu", className: "panel hidden", role: "dialog", "aria-label": "Khung Thư", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "thu-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "thu-nhan", children: "✉" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "thu-danh", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "thu-title", className: "thu-title", children: "Bản Đồ" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "thu-note", className: "thu-note" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx(
          "button",
          {
            id: "thu-chan",
            className: "thu-close thu-chan hidden",
            type: "button",
            "aria-label": "Danh sách đã chặn",
            children: "⊘"
          }
        ),
        /* @__PURE__ */ jsxRuntimeExports.jsx(
          "button",
          {
            id: "thu-close",
            className: "thu-close",
            type: "button",
            "aria-label": "Đóng khung Thư",
            children: "✕"
          }
        )
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "thu-chan-list", className: "thu-chan-list hidden", "aria-label": "Người đã chặn" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "thu-than", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("nav", { id: "thu-rail", className: "thu-rail", "aria-label": "Danh sách mục" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "thu-chinh", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "thu-log", className: "thu-log", role: "log", "aria-live": "polite" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "thu-act", className: "thu-act hidden" }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "thu-row", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(
              "input",
              {
                id: "thu-input",
                type: "text",
                maxLength: 200,
                autoComplete: "off",
                spellCheck: "false",
                placeholder: "Nói với đồng đạo quanh đây…",
                "aria-label": "Lời muốn nói"
              }
            ),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "thu-send", className: "thu-send", type: "button", "aria-label": "Gửi", children: "Gửi" })
          ] })
        ] })
      ] })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hotbar", className: "hotbar hidden", role: "group", "aria-label": "Thanh chiêu", children: /* @__PURE__ */ jsxRuntimeExports.jsx(
      "button",
      {
        id: "hb-thu",
        className: "hb-thu",
        type: "button",
        "aria-expanded": "true",
        "aria-label": "Ẩn thanh chiêu",
        title: "Ẩn / hiện thanh chiêu",
        children: "▾"
      }
    ) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "phu-bar", className: "phu-bar hidden", role: "group", "aria-label": "Thanh phù chú" })
  ] });
};
const TouchControlsOverlay = () => {
  return /* @__PURE__ */ jsxRuntimeExports.jsxs(jsxRuntimeExports.Fragment, { children: [
    /* @__PURE__ */ jsxRuntimeExports.jsxs("aside", { id: "skill-test-panel", className: "hidden", "aria-label": "Bảng thử tám bí tịch", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "skill-test-title", children: "LOCAL · TEST 8 BÍ TỊCH" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "skill-test-buttons", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "hoa_cau", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "3" }),
          " Hỏa Cầu"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "phong_nhan", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "4" }),
          " Phong Nhẫn"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "phong_doc", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "9" }),
          " Cơn Lốc Phong Độc"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "bang_thau", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "5" }),
          " Băng Châm"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "dia_thich", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "6" }),
          " Địa Thích"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "ma_hon_phe", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "0" }),
          " Ma Hồn Phệ"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "nguyet_quang", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "-" }),
          " Nguyệt Quang"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "kim_quang_cu_kiem", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "=" }),
          " Cự Kiếm"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "ngu_sac_than_chuong", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "9" }),
          " Thiên Kiếm"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "huyet_buc_chuong", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "[" }),
          " Huyết Bức"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "huyet_liem_tram", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "]" }),
          " Liêm Trảm"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "tu_anh_phuoc_tien", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "\\" }),
          " Tứ Ảnh"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "xich_ma_hoa_than", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "'" }),
          " Quỷ Thân"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "kim_cuong_hoa_than", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: ";" }),
          " Kim Cương"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "cuu_u_ma_trao", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "," }),
          " Ma Trảo"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "phi_long_tai_thien", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "." }),
          " Phi Long"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "hoanh_tao_mac_ngan", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "/" }),
          " Hoành Tảo"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-skill": "son_ha_nhap_hoa", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "`" }),
          " Sơn Hà"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "tu_van_cuong_phong", children: "Cuồng Phong" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "tu_van_ma_vuc", children: "Ma Vực" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "cuu_u_hac_trao", children: "Hắc Trảo" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "hac_vu_xuyen_tam", children: "Xuyên Tâm" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "thanh_long_ngam", children: "Long Ngâm" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "cuu_thien_lien_am", children: "Liên Âm" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "bich_nguc_giang_dao", children: "Giáng Đao" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "bich_viem_doan_son", children: "Đoạn Sơn" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "ngoc_luu_chan_am", children: "Trấn Hà" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "huyet_nguyet_am_thuc", children: "Câu Hồn" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "am_huyet_ma_chuong", children: "Quỷ Môn" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "ngu_hoa_thuong_vu", children: "Hoả Vũ" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "tieu_canh_kiem_tran", children: "Canh Kiếm" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "huyet_nguyet_luan_liem", children: "Bách Quỷ" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "anh_dao_phong_tran", children: "Anh Đào" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-test-skill": "kim_long_phap_tuong", children: "Pháp Tướng" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-passive": "kim_quang_chao", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "7" }),
          " ",
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { "data-passive-label": true, children: "Kim Quang" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { type: "button", "data-test-passive": "moc_xuan", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("kbd", { children: "8" }),
          " ",
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { "data-passive-label": true, children: "Mộc Xuân" })
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "0, 3–6, 9: công kích · 7–8: bị động khi mất Khí Huyết · Không hao Linh Lực · Có hồi chiêu" })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "touch-ui", className: "hidden", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "dpad", "aria-label": "Điều khiển di chuyển", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "dpad-btn up", type: "button", "data-dx": "0", "data-dy": "-1", "aria-label": "Đi lên", children: "▲" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "dpad-btn left", type: "button", "data-dx": "-1", "data-dy": "0", "aria-label": "Đi sang trái", children: "◀" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "btn-run", className: "dpad-run", type: "button", "aria-label": "Bật tắt chạy", children: "Chạy" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "dpad-btn right", type: "button", "data-dx": "1", "data-dy": "0", "aria-label": "Đi sang phải", children: "▶" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "dpad-btn down", type: "button", "data-dx": "0", "data-dy": "1", "aria-label": "Đi xuống", children: "▼" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "joystick", className: "hidden", "aria-label": "Joystick di chuyển", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "joystick-ring", "aria-hidden": "true" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "joystick-thumb", className: "joystick-thumb", "aria-hidden": "true" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx(
          "button",
          {
            id: "joystick-run",
            className: "joystick-run",
            type: "button",
            "aria-label": "Bật tắt chạy",
            children: "Chạy"
          }
        )
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "touch-buttons", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "btn-target", className: "tbtn utility target-touch", type: "button", "aria-label": "Đổi mục tiêu", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "hud-icon", src: "assets/ui/hud-icons/icon-hud-doi.png", alt: "" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Đổi" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "btn-fly", className: "tbtn utility fly-touch", type: "button", "aria-label": "Ngự kiếm", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "hud-icon", src: "assets/ui/hud-icons/icon-hud-phi-hanh.png", alt: "" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Phi Hành" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs(
          "button",
          {
            id: "btn-auto-touch",
            className: "tbtn utility auto-touch",
            type: "button",
            "aria-label": "Bật tắt Tự Động",
            "aria-pressed": "false",
            children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "hud-icon", src: "assets/ui/hud-icons/icon-hud-tu-dong.png", alt: "" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Auto" })
            ]
          }
        ),
        /* @__PURE__ */ jsxRuntimeExports.jsxs(
          "button",
          {
            id: "btn-fishing-stop-touch",
            className: "tbtn utility fishing-stop-touch hidden",
            type: "button",
            "aria-label": "Dừng tự động câu cá",
            "aria-pressed": "false",
            children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-glyph", children: "×" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Dừng câu" })
            ]
          }
        ),
        /* @__PURE__ */ jsxRuntimeExports.jsxs(
          "button",
          {
            id: "btn-meditate-touch",
            className: "tbtn utility meditate-touch",
            type: "button",
            "aria-label": "Tọa thiền",
            "aria-pressed": "false",
            children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "hud-icon", src: "assets/ui/hud-icons/icon-hud-toa.png", alt: "" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Tọa" })
            ]
          }
        ),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "qs-0", className: "tbtn skill qs-o qs-pos-0 trong dim", type: "button", "data-qs": "0", "aria-label": "Phím H: ô trống", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-key", children: "H" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "qs-img hidden", alt: "", draggable: "false" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-glyph", children: "+" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("b", { className: "skill-count hidden" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Trống" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { className: "skill-cooldown hidden" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "qs-1", className: "tbtn skill qs-o qs-pos-1 trong dim", type: "button", "data-qs": "1", "aria-label": "Phím J: ô trống", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-key", children: "J" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "qs-img hidden", alt: "", draggable: "false" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-glyph", children: "+" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("b", { className: "skill-count hidden" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Trống" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { className: "skill-cooldown hidden" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "qs-2", className: "tbtn skill qs-o qs-pos-2 trong dim", type: "button", "data-qs": "2", "aria-label": "Phím K: ô trống", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-key", children: "K" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "qs-img hidden", alt: "", draggable: "false" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-glyph", children: "+" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("b", { className: "skill-count hidden" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Trống" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { className: "skill-cooldown hidden" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "qs-3", className: "tbtn skill qs-o qs-pos-3 trong dim", type: "button", "data-qs": "3", "aria-label": "Phím L: ô trống", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-key", children: "L" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "qs-img hidden", alt: "", draggable: "false" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-glyph", children: "+" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("b", { className: "skill-count hidden" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Trống" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { className: "skill-cooldown hidden" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "qs-edit", className: "qs-edit", type: "button", "aria-label": "Sửa vòng phím H J K L", children: "✎" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "btn-attack", className: "tbtn attack-touch", type: "button", "aria-label": "Đánh thường", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-key", children: "SPC" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "attack-slash", "aria-hidden": "true" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "skill-name", children: "Công Thường" })
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "qs-picker", className: "qs-picker hidden", role: "dialog", "aria-label": "Chọn thứ gán vào phím" })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "mate-menu", className: "hidden", role: "dialog", "aria-label": "Việc làm với đạo hữu", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "mate-close", className: "mate-x", type: "button", "aria-label": "Đóng", children: "✕" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "mate-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "mate-name", children: "đạo hữu" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "mate-sub", className: "mate-sub" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "mate-acts" })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("aside", { id: "dh-toast", className: "dh-toast hidden", "aria-live": "polite", "aria-label": "Đại Hội Tu Tiên", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "dh-toast-pill", className: "dh-toast-pill hidden", type: "button", "aria-label": "Mở thông báo Đại Hội", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "dh-toast-icon", "aria-hidden": "true", children: "⚔" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "dh-toast-pill-clock", children: "--:--" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "dh-toast-card", className: "dh-toast-card", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "dh-toast-head", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "dh-toast-title", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "dh-toast-label", children: "Chốt sổ sau" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("small", { id: "dh-toast-sub", children: "Đại Hội Tu Tiên" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "dh-toast-clock", children: "--:--" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "dh-toast-min", className: "dh-toast-min", type: "button", "aria-label": "Thu gọn", title: "Thu gọn", children: "–" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "dh-toast-msg", className: "dh-toast-msg hidden" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "dh-toast-actions", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "dh-toast-act", className: "dh-toast-btn main", type: "button", children: "Ghi Danh" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "dh-toast-more", className: "dh-toast-btn", type: "button", children: "Chi tiết" })
        ] })
      ] })
    ] })
  ] });
};
const BagAndCharacterModal = () => {
  return /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "bag", className: "overlay trong hidden", role: "dialog", "aria-modal": "true", "aria-labelledby": "bag-title", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel hanh-trang-panel", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "bag-close", className: "panel-x", type: "button", "aria-label": "Đóng hành trang", children: "✕" }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "bag-head", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bag-title-row", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sheet-kicker" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "bag-title", children: "Hành Trang" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "bag-giftcode", className: "bag-giftcode", type: "button", title: "Nhập gift code", "aria-label": "Gift Code", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { "aria-hidden": "true", children: "🎁" }),
          " Gift Code"
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bag-head-stats", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "bag-wallet", className: "wallet", "aria-label": "Linh Thạch hiện có", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "stone-mark", "aria-hidden": "true", children: "◈" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "wallet-label", children: "Linh Thạch" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "stone-count", children: "0" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "stone-day", className: "wallet-ngay", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("i", { id: "stone-day-fill" }) })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "bag-count", className: "bag-count", children: "0 / 90 ô" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "bag-expand", className: "bag-expand", type: "button", "aria-label": "Mở thêm ô túi", children: "+" })
      ] })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "ht-than", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("nav", { id: "ht-rail", className: "ht-rail", "aria-label": "Mục trong hành trang", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "ht-muc on", type: "button", "data-tab": "trang-bi", children: "Trang Bị" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "ht-muc", type: "button", "data-tab": "bi-tich", children: "Bí Tịch" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "ht-muc-ls", className: "ht-muc hidden", type: "button", "data-tab": "linh-sung", children: "Linh Sủng" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "ht-muc", type: "button", "data-tab": "tu-dong", children: "Tự Động Đánh" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "ht-muc", type: "button", "data-tab": "dot-pha", children: "Đột Phá" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "ht-muc", type: "button", "data-tab": "hoat-dong", children: "Hoạt Động" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "ht-menu", className: "ht-muc ht-menu", type: "button", "data-tab": "cai-dat", children: "Cài Đặt" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "ht-chinh", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "ht-trang-bi", className: "ht-tab", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bag-shell", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "equipment-pane", "aria-label": "Các ô trang bị", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "equipment-board", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("canvas", { id: "equipment-avatar", width: "128", height: "136", "aria-label": "Nhân vật đang trang bị" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "equipment-slots" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "equipment-summary", className: "equipment-summary" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "inventory-pane", "aria-label": "Hành Trang", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "bag-filters", className: "bag-filters", role: "tablist", "aria-label": "Loại đồ trong Hành Trang", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", className: "bag-filter on", role: "tab", "aria-selected": "true", "data-filter": "trang-bi", children: "Trang Bị" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", className: "bag-filter", role: "tab", "aria-selected": "false", "data-filter": "vat-pham", children: "Vật Phẩm" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", className: "bag-filter", role: "tab", "aria-selected": "false", "data-filter": "dao-thuat", children: "Đạo Thuật" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "bag-list", className: "bag-list" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "bag-empty", className: "dim-note", children: "Không có đồ trong mục này." })
          ] })
        ] }) }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "ht-so", className: "ht-tab hidden", children: /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "skill-list", className: "skill-list" }) }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "ht-linh-sung", className: "ht-tab hidden" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "ht-tu-dong", className: "ht-tab hidden", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { id: "td-bo", className: "td-bo thu", "aria-label": "Bộ combo", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(
              "button",
              {
                type: "button",
                id: "td-bo-mo",
                className: "td-bo-mo",
                "aria-expanded": "false",
                "aria-controls": "td-bo-than",
                children: "Combo ▾"
              }
            ),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "td-bo-than", className: "td-bo-than hidden", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "td-bo-hang", children: /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "td-bo-chip", className: "td-bo-chip", role: "radiogroup", "aria-label": "Chọn bộ combo" }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "td-bo-hang td-bo-viec", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", id: "td-bo-moi", className: "td-bo-nut", children: "+ Bộ mới" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", id: "td-bo-ten", className: "td-bo-nut", children: "Đổi tên" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", id: "td-bo-xoa", className: "td-bo-nut td-bo-nguy", children: "Xoá" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "button",
                  {
                    type: "button",
                    id: "td-bo-loai-nut",
                    className: "td-bo-nut td-bo-loai-nut",
                    "aria-expanded": "false",
                    "aria-controls": "td-bo-loai",
                    children: "Tự đổi theo mục tiêu ▾"
                  }
                )
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { id: "td-bo-form", className: "td-bo-form hidden", autoComplete: "off", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("label", { htmlFor: "td-bo-input", id: "td-bo-form-nhan", className: "td-bo-form-nhan", children: "Tên bộ" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "input",
                  {
                    id: "td-bo-input",
                    className: "td-bo-input",
                    type: "text",
                    maxLength: 14,
                    autoComplete: "off",
                    spellCheck: "false",
                    enterKeyHint: "done"
                  }
                ),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "submit", className: "td-bo-nut td-bo-chinh", children: "Lưu" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", id: "td-bo-huy", className: "td-bo-nut", children: "Huỷ" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "td-bo-loai", className: "td-bo-loai hidden" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "td-uu-tien", className: "td-uu-tien", role: "radiogroup", "aria-label": "Ưu tiên mục tiêu của Tự Động", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", role: "radio", "data-uu-tien": "auto", title: "Gần nhất", children: "Tự động" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", role: "radio", "data-uu-tien": "boss", title: "Boss trước", children: "Boss" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", role: "radio", "data-uu-tien": "quai", title: "Quái thường trước, né boss", children: "Quái" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", role: "radio", "data-uu-tien": "nguoi", title: "Người đánh được (tỉ thí, đồ sát, Tông Môn Chiến) trước", children: "Nhân vật" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", role: "radio", "data-uu-tien": "mau", title: "Con ít máu nhất trong tầm trước", children: "Máu ít" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "td-bo-dang", className: "td-bo-dang hidden" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "td-list", className: "td-list", role: "group", "aria-label": "Chiêu dùng cho Tự Động" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "td-thao-tac", children: /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", id: "td-goc", className: "td-goc", disabled: true, children: "↺ Thứ tự gốc" }) })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "ht-hoat-dong", className: "ht-tab hidden" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu", className: "ht-tab hidden", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "cd-nhom", className: "bag-filters cd-nhom", role: "tablist", "aria-label": "Nhóm cài đặt", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", className: "bag-filter on", role: "tab", "aria-selected": "true", "data-nhom": "dieu-khien", children: "Điều khiển" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", className: "bag-filter", role: "tab", "aria-selected": "false", "data-nhom": "hinh-anh", children: "Hình ảnh" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", className: "bag-filter", role: "tab", "aria-selected": "false", "data-nhom": "am-thanh", children: "Âm thanh" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", className: "bag-filter", role: "tab", "aria-selected": "false", "data-nhom": "khac", children: "Khác" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", className: "bag-filter", role: "tab", "aria-selected": "false", "data-nhom": "tai-khoan", children: "Tài khoản" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "cd-than", "data-nhom-than": "dieu-khien", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Điều khiển" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-touch", className: "cd-seg", role: "group", "aria-label": "Điều khiển", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "keyboard", children: "Bàn phím" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "touch", children: "Cảm ứng" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Kiểu di chuyển" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-touch-style", className: "cd-seg", role: "group", "aria-label": "Kiểu di chuyển", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "dpad", children: "Phím hướng" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "joystick", children: "Joystick" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-co-nut", className: "cd-dong", role: "group", "aria-label": "Cỡ nút cảm ứng", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Cỡ nút" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-so", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-buoc": "-1", "aria-label": "Thu nhỏ nút", children: "−" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "menu-co-nut-pt", children: "100%" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-buoc": "1", "aria-label": "Phóng to nút", children: "+" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "menu-move-layout", className: "cd-dong cd-nut", type: "button", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Chỉnh nút di chuyển" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true", children: "›" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "cd-than hidden", "data-nhom-than": "hinh-anh", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Màn hình" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-khoa-xoay", className: "cd-seg", role: "group", "aria-label": "Hướng màn hình", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "tu-do", children: "Tự do" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "ngang", children: "Ngang" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "doc", children: "Dọc" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Bố cục màn dọc" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-doc-gon", className: "cd-seg", role: "group", "aria-label": "Bố cục màn dọc", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "1", children: "Gọn" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "0", children: "Cũ" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "cd-nhan", children: [
                "Đồ hoạ",
                /* @__PURE__ */ jsxRuntimeExports.jsx("small", { id: "menu-gfx-so" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "menu-gfx", className: "cd-seg", role: "group", "aria-label": "Đồ hoạ" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "cd-nhan", children: [
                "Tỉ lệ phóng",
                /* @__PURE__ */ jsxRuntimeExports.jsx("small", { id: "menu-zoom-so" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "menu-zoom", className: "cd-seg", role: "group", "aria-label": "Tỉ lệ phóng" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Tông cảnh vật" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-theme", className: "cd-so cd-so-ten", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-buoc": "-1", "aria-label": "Tông trước", children: "‹" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "menu-theme-ten", children: "Thuỷ Mặc" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-buoc": "1", "aria-label": "Tông sau", children: "›" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "cd-nhan", children: [
                "Thời tiết",
                /* @__PURE__ */ jsxRuntimeExports.jsx("small", { id: "menu-weather-so" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-weather", className: "cd-seg", role: "group", "aria-label": "Thời tiết", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "full", children: "Đầy đủ" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "visual", children: "Không tiếng" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "off", children: "Tắt" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Người chơi khác" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-nguoi", className: "cd-seg", role: "group", "aria-label": "Người chơi khác", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "0", children: "Hiện tất cả" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "1", children: "Đồng đội" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "2", children: "Ẩn hết" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "cd-nhan", children: [
                "Khoá FPS",
                /* @__PURE__ */ jsxRuntimeExports.jsx("small", { id: "menu-fps-so" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "menu-fps", className: "cd-seg", role: "group", "aria-label": "Khoá FPS", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "0", children: "Tự động" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "20", children: "20" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "30", children: "30" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-gia": "60", children: "60" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "menu-tuha", className: "cd-dong cd-gat", type: "button", role: "switch", "aria-checked": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Tự hạ đồ hoạ khi giật" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "cd-than hidden", "data-nhom-than": "am-thanh", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cd-dong", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Âm lượng" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "audio-vol", className: "cd-seg", role: "group", "aria-label": "Âm lượng" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "audio-tick-music", className: "cd-dong cd-gat", type: "button", role: "switch", "aria-checked": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Nhạc nền" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "audio-tick-sfx", className: "cd-dong cd-gat", type: "button", role: "switch", "aria-checked": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Hiệu ứng" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "cd-than hidden", "data-nhom-than": "khac", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "menu-guide", className: "cd-dong cd-gat", type: "button", role: "switch", "aria-checked": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Mũi tên chỉ đường" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "menu-minimap", className: "cd-dong cd-gat", type: "button", role: "switch", "aria-checked": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Bản đồ nhỏ" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { className: "cd-muc", children: "Chat thế giới" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "chat-tick-thien-dao", className: "cd-dong cd-gat", type: "button", role: "switch", "aria-checked": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Thiên Đạo" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "chat-tick-nguoi", className: "cd-dong cd-gat", type: "button", role: "switch", "aria-checked": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Chat người chơi" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "chat-tick-moi-doi", className: "cd-dong cd-gat", type: "button", role: "switch", "aria-checked": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Mời tổ đội" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { className: "cd-muc", children: "Hỗ trợ" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "menu-thoat-ket", className: "cd-dong cd-nut", type: "button", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Thoát kẹt" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true", children: "›" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "menu-feedback", className: "cd-dong cd-nut", type: "button", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "cd-nhan", children: "Góp ý" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true", children: "›" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "cd-than hidden", "data-nhom-than": "tai-khoan", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "menu-player", className: "menu-player", "aria-live": "polite" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "menu-account", "aria-labelledby": "menu-account-title", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { id: "menu-account-title", children: "Tài khoản · Account" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "menu-account-actions", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "menu-logout", className: "btn-sub menu-logout", type: "button", children: "Đăng xuất" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "menu-delete-account", className: "btn-sub menu-delete-account hidden", type: "button", children: "Xoá tài khoản · Delete Account" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "account-login-name", className: "account-login-name hidden" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "account-email-link", className: "account-email-link hidden", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "account-email-open", className: "btn-sub account-email-open", type: "button", children: "Liên kết email" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "account-email-done", className: "account-email-done hidden" }),
                /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { id: "account-email-form", className: "account-email-form hidden", noValidate: true, children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "account-email-buoc1", className: "account-email-step", children: [
                    /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "account-email-help", className: "account-email-help" }),
                    /* @__PURE__ */ jsxRuntimeExports.jsx(
                      "input",
                      {
                        id: "account-email-input",
                        type: "email",
                        autoComplete: "email",
                        placeholder: "Email",
                        maxLength: 254,
                        "aria-label": "Email"
                      }
                    ),
                    /* @__PURE__ */ jsxRuntimeExports.jsx(
                      "input",
                      {
                        id: "account-email-current",
                        className: "hidden",
                        type: "password",
                        autoComplete: "current-password",
                        placeholder: "Mật khẩu hiện tại",
                        maxLength: 128,
                        "aria-label": "Mật khẩu hiện tại"
                      }
                    ),
                    /* @__PURE__ */ jsxRuntimeExports.jsx(
                      "input",
                      {
                        id: "account-email-password",
                        className: "hidden",
                        type: "password",
                        autoComplete: "new-password",
                        placeholder: "Mật khẩu mới (ít nhất 6 ký tự)",
                        minLength: 6,
                        maxLength: 72,
                        "aria-label": "Mật khẩu mới"
                      }
                    ),
                    /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "account-email-send", className: "btn-sub", type: "submit", children: "Gửi mã xác nhận" })
                  ] }),
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "account-email-buoc2", className: "account-email-step hidden", children: [
                    /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "account-email-sent", className: "account-email-help account-email-sent" }),
                    /* @__PURE__ */ jsxRuntimeExports.jsx(
                      "input",
                      {
                        id: "account-email-code",
                        type: "text",
                        inputMode: "numeric",
                        autoComplete: "one-time-code",
                        maxLength: 10,
                        placeholder: "Mã xác nhận",
                        "aria-label": "Mã xác nhận"
                      }
                    ),
                    /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "account-email-confirm", className: "btn-sub", type: "submit", children: "Xác nhận" }),
                    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "account-email-row", children: [
                      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "account-email-resend", className: "btn-sub", type: "button", children: "Gửi lại" }),
                      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "account-email-change", className: "btn-sub", type: "button", children: "Đổi email" })
                    ] })
                  ] })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "account-email-msg", className: "account-email-msg", "aria-live": "polite" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("nav", { className: "menu-legal", "aria-label": "Pháp lý và hỗ trợ", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "privacy.html", target: "_blank", rel: "noopener", "data-legal": true, children: "Chính sách quyền riêng tư" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "terms.html", target: "_blank", rel: "noopener", "data-legal": true, children: "Điều khoản sử dụng" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("a", { href: "support.html", target: "_blank", rel: "noopener", "data-legal": true, children: "Hỗ trợ" })
            ] })
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "ht-dot-pha", className: "ht-tab hidden", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "cs-seg", className: "cs-seg", role: "tablist", "aria-label": "Đột Phá", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", role: "tab", className: "on", "aria-selected": "true", "data-cs": "pha-quan", children: "Phá Quan" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", role: "tab", "aria-selected": "false", "data-cs": "chi-so", children: "Chỉ Số" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", role: "tab", "aria-selected": "false", "data-cs": "linh-can", children: "Linh Căn" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "chi-so-view", className: "cs-view hidden", "aria-live": "off" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "linh-can-view", className: "cs-view lc-view hidden", "aria-live": "polite" }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "breakthrough-widget", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs(
              "button",
              {
                id: "btn-breakthrough",
                type: "button",
                "aria-controls": "breakthrough-panel",
                "aria-expanded": "false",
                children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "scroll-icon", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("i", {}) }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "breakthrough-button-label", children: "Tiến Độ Đột Phá" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "breakthrough-badge", children: "0/0" })
                ]
              }
            ),
            /* @__PURE__ */ jsxRuntimeExports.jsxs(
              "section",
              {
                id: "breakthrough-panel",
                className: "breakthrough-sheet hidden",
                "aria-label": "Tiến độ đột phá cảnh giới",
                "aria-live": "polite",
                children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "breakthrough-head", children: [
                    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                      /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sheet-kicker", children: "PHÁ QUAN LỤC" }),
                      /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "breakthrough-title", children: "Đột Phá Cảnh Giới" })
                    ] }),
                    /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "breakthrough-close", type: "button", "aria-label": "Thu tờ tiến độ", children: "×" })
                  ] }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "breakthrough-route", className: "breakthrough-route" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "breakthrough-requirements" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "breakthrough-status", className: "breakthrough-status" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "breakthrough-place", className: "breakthrough-place" })
                ]
              }
            )
          ] })
        ] })
      ] })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "bag-detail", className: "bag-detail hidden", role: "dialog", "aria-modal": "true", "aria-label": "Chi tiết vật phẩm" })
  ] }) });
};
const CharacterCreatorOverlay = () => {
  return /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "creator", className: "overlay hidden", "aria-labelledby": "cc-tieu-de", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cc-khung", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsx("h1", { id: "cc-tieu-de", className: "sr-only", children: "Tạo Đạo Thể" }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "sel-card cc-gioi-o", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("h3", { className: "sr-only", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sel-title", children: "Giới tính" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sel-count", "aria-hidden": "true" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "row sel", id: "opt-gender" })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "sel-card cc-ao", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { className: "sr-only", children: /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sel-title", children: "Y phục" }) }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "preview-stage cc-san", title: "Kéo ngang để xoay", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cc-ten-dau", "aria-hidden": "true", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "cc-ten-dau" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "cc-canh-gioi" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("canvas", { id: "preview", width: "256", height: "384", "aria-label": "Nhân vật xem trước" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "row sel", id: "opt-outfit" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "cc-ao-ten", "aria-live": "polite", children: /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sel-count" }) })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "cc-duoi", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "creator-name-section", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("label", { className: "sr-only", htmlFor: "opt-name", children: "Đạo hiệu" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx(
          "input",
          {
            id: "opt-name",
            type: "text",
            maxLength: 12,
            spellCheck: "false",
            autoComplete: "off",
            autoCapitalize: "none",
            autoFocus: true,
            "aria-describedby": "name-hint",
            placeholder: "Nhập đạo hiệu"
          }
        ),
        /* @__PURE__ */ jsxRuntimeExports.jsx("small", { id: "name-hint", children: "3–12 ký tự, bắt đầu bằng chữ cái, chỉ gồm chữ và số" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "btn-enter", className: "btn-enter", type: "button", children: /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Bước Vào Tiên Đồ" }) })
    ] })
  ] }) });
};
const WorldAndArenaOverlays = () => {
  return /* @__PURE__ */ jsxRuntimeExports.jsxs(jsxRuntimeExports.Fragment, { children: [
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "inspect", className: "overlay hidden", role: "dialog", "aria-modal": "true", "aria-labelledby": "inspect-name", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel narrow inspect-panel", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "inspect-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "inspect-id", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sheet-kicker", children: "XEM THÔNG TIN" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "inspect-name", children: "Đạo hữu" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "inspect-realm", className: "inspect-realm" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "inspect-close", className: "inspect-x", type: "button", "aria-label": "Đóng", children: "✕" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "inspect-sect", className: "inspect-sect none", "aria-label": "Tông môn" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "inspect-paper", "aria-label": "Trang bị", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "equipment-board inspect-board", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("canvas", { id: "inspect-avatar", width: "128", height: "136", "aria-label": "Hình nhân vật" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "inspect-slots" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "inspect-item", className: "inspect-item moi", "aria-live": "polite" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "inspect-info", "aria-label": "Chỉ số", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { className: "inspect-cap", children: "Trang bị cộng thêm" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "inspect-summary", className: "equipment-summary" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { className: "inspect-cap", children: "Chỉ số" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "inspect-stats", className: "inspect-stats" })
      ] })
    ] }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "daihoi", className: "overlay hidden", role: "dialog", "aria-modal": "true", "aria-labelledby": "dh-title", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel narrow daihoi-panel", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "dh-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sheet-kicker", children: "ĐÀI LUẬN VÕ" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "dh-title", children: "Đại Hội Tu Tiên" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "dh-clock", className: "dh-clock", children: "--:--" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("nav", { id: "dh-tabs", className: "dh-tabs", "aria-label": "Mục Đại Hội", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-tab": "ky", className: "on", "aria-pressed": "true", children: "Ghi Danh" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-tab": "kq", "aria-pressed": "false", children: "Kết Quả" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "data-tab": "diem", "aria-pressed": "false", children: "Đổi Điểm" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { id: "dh-tab-ky", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "dh-phase", className: "dh-phase", children: "Chưa mở sổ" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "dh-info", className: "dh-info" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "dh-msg", className: "dh-msg hidden" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "dh-act", className: "btn-main", type: "button", children: "Ghi Danh Dự Hội" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "dh-hd", className: "btn-sub dh-hd", type: "button", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("i", { "aria-hidden": "true" }),
          "Xem Hướng Dẫn"
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("section", { id: "dh-tab-kq", className: "hidden", children: /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "dh-kq", className: "dh-kq" }) }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("section", { id: "dh-tab-diem", className: "hidden", children: /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "dh-diem", className: "dh-diem" }) }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "dh-close", className: "btn-sub", type: "button", children: "Lui Bước" })
    ] }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx(
      "div",
      {
        id: "encyclopedia",
        className: "overlay trong hidden",
        role: "dialog",
        "aria-modal": "true",
        "aria-labelledby": "encyclopedia-title",
        children: /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "encyclopedia-panel", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "encyclopedia-head", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "sheet-kicker", children: "BÁCH KHOA · CẬP NHẬT" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "encyclopedia-title", children: "Bách Khoa Game" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Xem vật phẩm, kỹ năng, quái và bản đồ." })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "encyclopedia-head-meta", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "encyclopedia-sync", className: "encyclopedia-sync", children: "Đang đồng bộ" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx(
                "button",
                {
                  id: "encyclopedia-close",
                  className: "encyclopedia-close",
                  type: "button",
                  "aria-label": "Đóng Bách Khoa Game",
                  children: "×"
                }
              )
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "encyclopedia-body", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("nav", { id: "encyclopedia-rail", className: "encyclopedia-rail", "aria-label": "Chuyên mục bách khoa" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("main", { className: "encyclopedia-main", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "encyclopedia-toolbar", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { className: "encyclopedia-search", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("span", { "aria-hidden": "true", children: "⌕" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx(
                    "input",
                    {
                      id: "encyclopedia-search",
                      type: "search",
                      placeholder: "Tìm tên hoặc công dụng",
                      autoComplete: "off"
                    }
                  )
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "encyclopedia-hint", children: "Chọn mục để xem" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "encyclopedia-count", className: "encyclopedia-count" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "encyclopedia-content", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("section", { className: "encyclopedia-list-wrap", "aria-label": "Danh sách tra cứu", children: /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "encyclopedia-list", className: "encyclopedia-list" }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(
                  "article",
                  {
                    id: "encyclopedia-detail",
                    className: "encyclopedia-detail",
                    "aria-live": "polite"
                  }
                )
              ] })
            ] })
          ] })
        ] })
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "dialog", className: "overlay trong hidden", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel narrow", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "dialog-title", children: "Bia Đá" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "dialog-text" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "dialog-reward", className: "reward hidden" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "dialog-choices", className: "dlg-choices hidden" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "dialog-action", className: "btn-main hidden", type: "button", children: "Nhận" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "dialog-close", className: "btn-sub", type: "button", children: "Lui Bước" })
    ] }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx(
      "div",
      {
        id: "appearance-shop",
        className: "overlay hidden",
        role: "dialog",
        "aria-modal": "true",
        "aria-labelledby": "appearance-title",
        children: /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "appearance-panel", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "appearance-head", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "appearance-title", children: "Tủ Ngoại Hình" }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "appearance-wallet", "aria-label": "Linh Thạch hiện có", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "appearance-stones", children: "0" }),
              " LT"
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx(
              "button",
              {
                id: "appearance-x",
                className: "appearance-x",
                type: "button",
                "aria-label": "Đóng Tủ Ngoại Hình",
                children: "✕"
              }
            )
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(
            "nav",
            {
              id: "appearance-categories",
              className: "appearance-categories",
              "aria-label": "Nhóm ngoại hình"
            }
          ),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "appearance-body", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "appearance-preview-card", "aria-label": "Nhân vật đang thử ngoại hình", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(
                "canvas",
                {
                  id: "appearance-preview",
                  width: "176",
                  height: "238",
                  "aria-label": "Xem trước nhân vật"
                }
              ),
              /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { id: "appearance-preview-name", children: "Thanh Y" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "appearance-preview-state", children: "Đang mặc" }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "appearance-actions", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "appearance-apply", className: "appearance-apply", type: "button", children: "Đang mặc" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "appearance-reset", className: "appearance-reset", type: "button", children: "Hoàn tác" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "appearance-status", className: "appearance-status", "aria-live": "polite" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "appearance-options", className: "appearance-options", "aria-label": "Các mẫu ngoại hình" })
          ] })
        ] })
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "gacha", className: "overlay trong hidden", role: "dialog", "aria-modal": "true", "aria-labelledby": "gacha-title", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel gacha-panel", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "gacha-close", className: "panel-x", type: "button", "aria-label": "Rời Tàng Kinh Các", children: "✕" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "gacha-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "gacha-title", children: "Rút Bí Tịch" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "gacha-stones", className: "gacha-stones", children: "0 Linh Thạch" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "gacha-pools", className: "gacha-pools", role: "tablist", "aria-label": "Chọn cấp Tàng Kinh Các" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "gacha-grid", className: "gacha-grid", "aria-live": "off" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "gacha-say", className: "gacha-say" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "gacha-haul", className: "gacha-haul hidden" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("footer", { className: "gacha-foot", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "gacha-one", className: "btn-main", type: "button", children: "Rút 1 · 100" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "gacha-ten", className: "btn-main", type: "button", children: "Rút 10 · 1.000" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "gacha-rates", className: "btn-sub", type: "button", children: "Tỉ Lệ" })
      ] })
    ] }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hop-mo", className: "overlay trong hidden", role: "dialog", "aria-modal": "true", "aria-labelledby": "hop-title", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel gacha-panel hop-panel", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "hop-close", className: "panel-x", type: "button", "aria-label": "Đóng hộp", children: "✕" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "gacha-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "hop-title", children: "Hộp Vạn Bảo" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "hop-step", className: "gacha-stones" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hop-grid", className: "gacha-grid hop-grid", "aria-live": "off" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "hop-say", className: "gacha-say" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "hop-haul", className: "gacha-haul hidden" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("footer", { className: "gacha-foot", children: /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "hop-next", className: "btn-main", type: "button", children: "Tiếp ›" }) })
    ] }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "bitichluc", className: "overlay trong hidden", role: "dialog", "aria-modal": "true", "aria-labelledby": "bt-title", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel bt-panel", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "bt-close", className: "panel-x", type: "button", "aria-label": "Đóng Bí Tịch Lục", children: "✕" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "bt-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "bt-title", children: "Bí Tịch Lục" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("input", { id: "bt-find", className: "bt-find", type: "search", placeholder: "Tìm tên, hệ, hiệu ứng…", autoComplete: "off", "aria-label": "Tìm bí tịch trong mọi đạo" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "bt-count", className: "gacha-stones", children: "Đã có 0/0" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "bt-body", className: "bt-body", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("nav", { id: "bt-rail", className: "bt-rail", "aria-label": "Chia theo đạo" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "bt-main", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "bt-banner", className: "bt-banner" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "bt-groups", className: "bt-groups", "aria-label": "Lọc trong mục" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "bt-list", className: "bt-list" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "bt-detail", className: "bt-detail", "aria-live": "polite" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "bt-note", className: "bt-note" })
    ] }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "worldmap", className: "overlay trong hidden", role: "dialog", "aria-modal": "true", "aria-labelledby": "wm-title", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel wm-panel", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "wm-close", className: "panel-x", type: "button", "aria-label": "Đóng bản đồ thế giới", children: "✕" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "wm-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "wm-title", children: "Bản Đồ Thế Giới" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "wm-here", className: "wm-here" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "wm-stage", className: "wm-stage", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx(
          "canvas",
          {
            id: "wm-canvas",
            tabIndex: 0,
            "aria-label": "Bản đồ thế giới. Kéo để xem, cuộn hoặc chụm để thu phóng, chạm một vùng để xem chi tiết."
          }
        ),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "wm-tools", role: "group", "aria-label": "Thu phóng bản đồ", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "wm-zin", type: "button", "aria-label": "Phóng to", title: "Phóng to (+)", children: "+" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "wm-zout", type: "button", "aria-label": "Thu nhỏ", title: "Thu nhỏ (-)", children: "−" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "wm-me", type: "button", "aria-label": "Về chỗ bạn đang đứng", title: "Chỗ bạn đang đứng", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("svg", { viewBox: "0 0 24 24", "aria-hidden": "true", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { cx: "12", cy: "12", r: "3.4" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("circle", { cx: "12", cy: "12", r: "8" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M12 1.5v4M12 18.5v4M1.5 12h4M18.5 12h4" })
          ] }) }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "wm-fit", type: "button", "aria-label": "Xem toàn cảnh", title: "Toàn cảnh (0)", children: /* @__PURE__ */ jsxRuntimeExports.jsx("svg", { viewBox: "0 0 24 24", "aria-hidden": "true", children: /* @__PURE__ */ jsxRuntimeExports.jsx("path", { d: "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" }) }) })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("aside", { id: "wm-card", className: "wm-card hidden", "aria-live": "polite" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("p", { className: "wm-hint", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "wm-key", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("i", { className: "you" }),
          "Bạn"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "wm-key", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("i", { className: "road" }),
          "Đường nối"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "wm-key", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("i", { className: "tele" }),
          "Truyền tống"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "wm-key", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("i", { className: "quest", children: "!" }),
          "Nhiệm vụ"
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "wm-tip", children: "Kéo để xem · cuộn / chụm để thu phóng · chạm một vùng để xem chi tiết" })
      ] })
    ] }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx(
      "div",
      {
        id: "downed",
        className: "overlay hidden",
        role: "dialog",
        "aria-modal": "true",
        "aria-labelledby": "downed-title",
        children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "downed-panel", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "downed-mark", "aria-hidden": "true", children: "×" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "downed-title", children: "Gục" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { className: "downed-tale", children: "Khí huyết đã cạn." }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("p", { className: "downed-timer", children: [
            "Tự hồi sau ",
            /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "downed-count", children: "60s" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "downed-spot", className: "downed-btn primary", type: "button", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Hồi sinh" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("small", { id: "downed-spot-note", children: "Tại chỗ" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "downed-home", className: "downed-btn", type: "button", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Về làng" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "Miễn phí" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { id: "downed-watch", className: "downed-btn ghost", type: "button", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Nằm xem" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "Để đó" })
          ] })
        ] })
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsx(
      "button",
      {
        id: "downed-badge",
        className: "hidden",
        type: "button",
        "aria-label": "Mở lại bảng trọng thương",
        children: "Trọng Thương"
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsx(
      "div",
      {
        id: "skill-pop",
        className: "overlay trong hidden",
        role: "dialog",
        "aria-modal": "true",
        "aria-label": "Mô tả chiêu thức",
        children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "scroll-panel narrow skill-pop-panel", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "skill-pop-close", className: "panel-x", type: "button", "aria-label": "Đóng mô tả chiêu", children: "✕" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "skill-pop-body" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "skill-pop-foot", className: "skill-pop-foot hidden", children: /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "skill-pop-use", className: "btn-main hidden", type: "button", children: "Gắn vào phím 2" }) })
        ] })
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsx(
      "div",
      {
        id: "delete-account",
        className: "hidden",
        role: "dialog",
        "aria-modal": "true",
        "aria-labelledby": "delete-account-title",
        "aria-describedby": "delete-account-text",
        children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "delete-account-panel", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("h2", { id: "delete-account-title", children: [
            "Xoá tài khoản?",
            /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "Delete account?" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "delete-account-text", className: "delete-account-text", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("p", { children: [
              "Tài khoản ",
              /* @__PURE__ */ jsxRuntimeExports.jsx("b", { id: "delete-account-name" }),
              ", nhân vật và toàn bộ tiến trình đã lưu trên máy chủ sẽ bị ",
              /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "xoá vĩnh viễn" }),
              ". Không thể hoàn tác."
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("p", { lang: "en", children: [
              "Your account, character and all saved progress will be",
              /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "permanently deleted" }),
              " from our servers. This cannot be undone."
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { id: "delete-account-xac", className: "delete-account-xac", htmlFor: "delete-account-input", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "delete-account-hoi" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx(
              "input",
              {
                id: "delete-account-input",
                type: "password",
                maxLength: 128,
                autoComplete: "current-password",
                spellCheck: "false",
                autoCapitalize: "off"
              }
            )
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { id: "delete-account-msg", className: "delete-account-msg", "aria-live": "assertive" }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "delete-account-btns", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "delete-account-cancel", className: "btn-sub", type: "button", children: "Huỷ · Cancel" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "delete-account-confirm", className: "btn-sub delete-account-danger", type: "button", children: "Xoá vĩnh viễn · Delete permanently" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "delete-account-done", className: "btn-main hidden", type: "button", children: "OK" })
          ] })
        ] })
      }
    ),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "legal", className: "hidden", role: "dialog", "aria-modal": "true", "aria-labelledby": "legal-title", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "legal-panel", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "legal-head", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { id: "legal-title", children: "Pháp lý" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { id: "legal-close", className: "btn-sub", type: "button", "aria-label": "Đóng", children: "Đóng" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "legal-body", className: "legal-body", tabIndex: 0 })
    ] }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "fade" }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "map-loading", className: "hidden", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "map-load-box", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("span", { id: "map-load-name" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "map-load-bar", children: /* @__PURE__ */ jsxRuntimeExports.jsx("div", { id: "map-load-fill" }) })
    ] }) })
  ] });
};
const scriptRel = "modulepreload";
const assetsURL = function(dep) {
  return "/" + dep;
};
const seen = {};
const __vitePreload = function preload(baseModule, deps, importerUrl) {
  let promise = Promise.resolve();
  if (deps && deps.length > 0) {
    let allSettled2 = function(promises) {
      return Promise.all(
        promises.map(
          (p) => Promise.resolve(p).then(
            (value) => ({ status: "fulfilled", value }),
            (reason) => ({ status: "rejected", reason })
          )
        )
      );
    };
    document.getElementsByTagName("link");
    const cspNonceMeta = document.querySelector(
      "meta[property=csp-nonce]"
    );
    const cspNonce = (cspNonceMeta == null ? void 0 : cspNonceMeta.nonce) || (cspNonceMeta == null ? void 0 : cspNonceMeta.getAttribute("nonce"));
    promise = allSettled2(
      deps.map((dep) => {
        dep = assetsURL(dep);
        if (dep in seen) return;
        seen[dep] = true;
        const isCss = dep.endsWith(".css");
        const cssSelector = isCss ? '[rel="stylesheet"]' : "";
        if (document.querySelector(`link[href="${dep}"]${cssSelector}`)) {
          return;
        }
        const link = document.createElement("link");
        link.rel = isCss ? "stylesheet" : scriptRel;
        if (!isCss) {
          link.as = "script";
        }
        link.crossOrigin = "";
        link.href = dep;
        if (cspNonce) {
          link.setAttribute("nonce", cspNonce);
        }
        document.head.appendChild(link);
        if (isCss) {
          return new Promise((res, rej) => {
            link.addEventListener("load", res);
            link.addEventListener(
              "error",
              () => rej(new Error(`Unable to preload CSS for ${dep}`))
            );
          });
        }
      })
    );
  }
  function handlePreloadError(err) {
    const e = new Event("vite:preloadError", {
      cancelable: true
    });
    e.payload = err;
    window.dispatchEvent(e);
    if (!e.defaultPrevented) {
      throw err;
    }
  }
  return promise.then((res) => {
    for (const item of res || []) {
      if (item.status !== "rejected") continue;
      handlePreloadError(item.reason);
    }
    return baseModule().catch(handlePreloadError);
  });
};
function initializeRuntimeConfig() {
  var _a;
  try {
    if (typeof window !== "undefined" && window.location && ((_a = window.history) == null ? void 0 : _a.replaceState)) {
      const search = window.location.search || "";
      if (!/(?:^|[?&])choi(?:[=&]|$)/.test(search)) {
        const nextQuery = search ? `${search}&choi` : "?choi";
        window.history.replaceState(
          null,
          "",
          `${window.location.pathname}${nextQuery}${window.location.hash || ""}`
        );
      }
    }
  } catch (err) {
    console.warn("[RuntimeConfig] Could not normalize query string:", err);
  }
  const config = {
    supabaseUrl: window.location.origin,
    supabaseAnonKey: "tutienpixel-rust-standalone-key",
    serverUrl: "auto",
    serverUrlTrongNuoc: "",
    saveIntervalSec: 20,
    netTickHz: 10,
    eventBudgetHz: 30,
    turnstileSiteKey: "",
    environment: "production"
  };
  window.PNTT_RUNTIME_CONFIG = config;
  return config;
}
const authRevisions = /* @__PURE__ */ new Map();
function initializeSupabaseAuthClient() {
  function createSupabaseCompatibleClient(supabaseUrl, supabaseKey, options) {
    var _a;
    const baseUrl = String(supabaseUrl || window.location.origin).replace(/\/+$/, "");
    const storageKey = ((_a = options == null ? void 0 : options.auth) == null ? void 0 : _a.storageKey) || "pntt_session_v1";
    const authListeners = [];
    function authRevision() {
      return authRevisions.get(storageKey) || 0;
    }
    function beginAuthChange() {
      const revision = authRevision() + 1;
      authRevisions.set(storageKey, revision);
      return revision;
    }
    function validationIsCurrent(session, revision) {
      var _a2;
      return authRevision() === revision && ((_a2 = loadStoredSession()) == null ? void 0 : _a2.access_token) === session.access_token;
    }
    function supersededAuthResult() {
      return {
        data: { user: null, session: null },
        error: { message: "Yêu cầu đăng nhập đã được thay thế bởi thao tác mới hơn." }
      };
    }
    function loadStoredSession() {
      var _a2;
      try {
        const raw = window.localStorage.getItem(storageKey);
        if (!raw) return null;
        const parsed = JSON.parse(raw);
        if (parsed && parsed.access_token && parsed.user) {
          return parsed;
        }
        if ((_a2 = parsed == null ? void 0 : parsed.currentSession) == null ? void 0 : _a2.access_token) {
          return parsed.currentSession;
        }
        return null;
      } catch {
        return null;
      }
    }
    function saveStoredSession(session) {
      try {
        if (session) {
          window.localStorage.setItem(storageKey, JSON.stringify(session));
        } else {
          window.localStorage.removeItem(storageKey);
        }
      } catch {
      }
    }
    function notifyAuthListeners(event, session) {
      for (const listener of authListeners) {
        try {
          listener(event, session);
        } catch (err) {
          console.error("[SupabaseAuthClient] Listener error:", err);
        }
      }
    }
    async function requestApi(path, method = "GET", body, accessToken) {
      const headers = {
        "Content-Type": "application/json",
        Accept: "application/json",
        apikey: supabaseKey || ""
      };
      if (accessToken) {
        headers.Authorization = `Bearer ${accessToken}`;
      }
      const response = await fetch(`${baseUrl}${path}`, {
        method,
        headers,
        body: body !== void 0 ? JSON.stringify(body) : void 0
      });
      const data = await response.json().catch(() => ({}));
      return { ok: response.ok, status: response.status, data };
    }
    const auth = {
      onAuthStateChange(callback) {
        if (typeof callback === "function") {
          authListeners.push(callback);
        }
        return {
          data: {
            subscription: {
              unsubscribe() {
                const index = authListeners.indexOf(callback);
                if (index >= 0) authListeners.splice(index, 1);
              }
            }
          }
        };
      },
      async getSession() {
        var _a2;
        const session = loadStoredSession();
        const revision = authRevision();
        if (!session) {
          return { data: { session: null }, error: null };
        }
        try {
          const result = await requestApi("/auth/v1/user", "GET", void 0, session.access_token);
          if (!validationIsCurrent(session, revision)) {
            return { data: { session: loadStoredSession() }, error: null };
          }
          if (result.ok && ((_a2 = result.data) == null ? void 0 : _a2.id)) {
            session.user = result.data;
            saveStoredSession(session);
          } else if (result.status === 401 || result.status === 403) {
            saveStoredSession(null);
            notifyAuthListeners("SIGNED_OUT", null);
            return { data: { session: null }, error: { message: "Phiên đăng nhập đã hết hạn." } };
          }
          return { data: { session }, error: null };
        } catch {
          return { data: { session: validationIsCurrent(session, revision) ? session : loadStoredSession() }, error: null };
        }
      },
      async refreshSession() {
        var _a2;
        const session = loadStoredSession();
        const revision = authRevision();
        if (!session) {
          return { data: { session: null, user: null }, error: { message: "No session" } };
        }
        try {
          const result = await requestApi("/auth/v1/user", "GET", void 0, session.access_token);
          if (!validationIsCurrent(session, revision)) {
            const current2 = loadStoredSession();
            return { data: { session: current2, user: (current2 == null ? void 0 : current2.user) || null }, error: null };
          }
          if (result.ok && ((_a2 = result.data) == null ? void 0 : _a2.id)) {
            session.user = result.data;
            saveStoredSession(session);
            notifyAuthListeners("TOKEN_REFRESHED", session);
          } else if (result.status === 401 || result.status === 403) {
            saveStoredSession(null);
            notifyAuthListeners("SIGNED_OUT", null);
            return { data: { session: null, user: null }, error: { message: "Phiên đăng nhập đã hết hạn." } };
          }
          const current = validationIsCurrent(session, revision) ? session : loadStoredSession();
          return { data: { session: current, user: (current == null ? void 0 : current.user) || null }, error: null };
        } catch {
          const current = validationIsCurrent(session, revision) ? session : loadStoredSession();
          return { data: { session: current, user: (current == null ? void 0 : current.user) || null }, error: null };
        }
      },
      async signUp(params) {
        var _a2, _b, _c, _d;
        const revision = beginAuthChange();
        const email = (params == null ? void 0 : params.email) || "";
        const password = (params == null ? void 0 : params.password) || "";
        const metadata = ((_a2 = params == null ? void 0 : params.options) == null ? void 0 : _a2.data) || {};
        try {
          const result = await requestApi("/auth/v1/signup", "POST", {
            email,
            password,
            data: metadata
          });
          if (authRevision() !== revision) return supersededAuthResult();
          if (!result.ok || result.data.error) {
            return {
              data: { user: null, session: null },
              error: {
                message: ((_b = result.data) == null ? void 0 : _b.error_description) || ((_c = result.data) == null ? void 0 : _c.msg) || ((_d = result.data) == null ? void 0 : _d.error) || "Không tạo được tài khoản."
              }
            };
          }
          const session = result.data.session || {
            access_token: result.data.access_token,
            token_type: "bearer",
            expires_in: 31536e3,
            refresh_token: result.data.refresh_token || result.data.access_token,
            user: result.data.user
          };
          saveStoredSession(session);
          notifyAuthListeners("SIGNED_IN", session);
          return { data: { user: session.user, session }, error: null };
        } catch (err) {
          if (authRevision() !== revision) return supersededAuthResult();
          return {
            data: { user: null, session: null },
            error: { message: (err == null ? void 0 : err.message) || "Failed to fetch" }
          };
        }
      },
      async signInWithPassword(params) {
        var _a2, _b, _c;
        const revision = beginAuthChange();
        const email = (params == null ? void 0 : params.email) || "";
        const password = (params == null ? void 0 : params.password) || "";
        try {
          const result = await requestApi(
            "/auth/v1/token?grant_type=password",
            "POST",
            { email, password }
          );
          if (authRevision() !== revision) return supersededAuthResult();
          if (!result.ok || result.data.error) {
            return {
              data: { user: null, session: null },
              error: {
                message: ((_a2 = result.data) == null ? void 0 : _a2.error_description) || ((_b = result.data) == null ? void 0 : _b.msg) || ((_c = result.data) == null ? void 0 : _c.error) || "Invalid login credentials"
              }
            };
          }
          const session = result.data.session || {
            access_token: result.data.access_token,
            token_type: "bearer",
            expires_in: 31536e3,
            refresh_token: result.data.refresh_token || result.data.access_token,
            user: result.data.user
          };
          saveStoredSession(session);
          notifyAuthListeners("SIGNED_IN", session);
          return { data: { user: session.user, session }, error: null };
        } catch (err) {
          if (authRevision() !== revision) return supersededAuthResult();
          return {
            data: { user: null, session: null },
            error: { message: (err == null ? void 0 : err.message) || "Failed to fetch" }
          };
        }
      },
      async signOut() {
        beginAuthChange();
        saveStoredSession(null);
        notifyAuthListeners("SIGNED_OUT", null);
        return { error: null };
      }
    };
    function fromTable(tableName) {
      let filterUserId = null;
      const queryBuilder = {
        select() {
          return queryBuilder;
        },
        eq(column, value) {
          if (column === "user_id") filterUserId = value;
          return queryBuilder;
        },
        async maybeSingle() {
          var _a2;
          const session = loadStoredSession();
          const query = filterUserId ? `?user_id=${encodeURIComponent(filterUserId)}` : "";
          try {
            const result = await requestApi(
              `/rest/v1/${tableName}${query}`,
              "GET",
              void 0,
              session == null ? void 0 : session.access_token
            );
            if (!result.ok) {
              return { data: null, error: { message: "Failed to load record" } };
            }
            const record = ((_a2 = result.data) == null ? void 0 : _a2.data) !== void 0 ? result.data.data : result.data;
            return { data: record, error: null };
          } catch (err) {
            return { data: null, error: err };
          }
        },
        async upsert(payload) {
          const session = loadStoredSession();
          try {
            const result = await requestApi(
              `/rest/v1/${tableName}`,
              "POST",
              payload,
              session == null ? void 0 : session.access_token
            );
            if (!result.ok) {
              return { data: null, error: { message: "Failed to save record" } };
            }
            return { data: result.data, error: null };
          } catch (err) {
            return { data: null, error: err };
          }
        }
      };
      return queryBuilder;
    }
    return {
      auth,
      from: fromTable
    };
  }
  window.supabase = {
    createClient: createSupabaseCompatibleClient
  };
}
let hasBooted = false;
let bootPromise = null;
function initializeTuTienGameEngine() {
  if (hasBooted) return Promise.resolve();
  if (bootPromise) return bootPromise;
  bootPromise = (async () => {
    var _a;
    initializeRuntimeConfig();
    initializeSupabaseAuthClient();
    await __vitePreload(() => import("./engineModules.js"), true ? __vite__mapDeps([0,1,2,3,4]) : void 0);
    if (typeof ((_a = window.__ns_) == null ? void 0 : _a.bootEngine) !== "function") {
      throw new Error("Không tìm thấy bộ khởi động trò chơi. Hãy tải lại trang.");
    }
    await window.__ns_.bootEngine();
    hasBooted = true;
  })().catch((error) => {
    bootPromise = null;
    hasBooted = false;
    throw error;
  });
  return bootPromise;
}
const App = () => {
  const [bootError, setBootError] = reactExports.useState(null);
  const [bootAttempt, setBootAttempt] = reactExports.useState(0);
  reactExports.useEffect(() => {
    let active = true;
    setBootError(null);
    initializeTuTienGameEngine().catch((error) => {
      console.error("[TuTienGameEngine] Không khởi động được:", error);
      if (active) setBootError(error instanceof Error ? error.message : "Không tải được trò chơi. Hãy kiểm tra kết nối rồi thử lại.");
    });
    return () => {
      active = false;
    };
  }, [bootAttempt]);
  return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { id: "app", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsx("canvas", { id: "game-canvas" }),
    /* @__PURE__ */ jsxRuntimeExports.jsx(LoadingOverlay, { bootError, onRetry: () => setBootAttempt((attempt) => attempt + 1) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx(AuthGateOverlay, {}),
    /* @__PURE__ */ jsxRuntimeExports.jsx(HudOverlay, {}),
    /* @__PURE__ */ jsxRuntimeExports.jsx(TouchControlsOverlay, {}),
    /* @__PURE__ */ jsxRuntimeExports.jsx(BagAndCharacterModal, {}),
    /* @__PURE__ */ jsxRuntimeExports.jsx(WorldAndArenaOverlays, {}),
    /* @__PURE__ */ jsxRuntimeExports.jsx(CharacterCreatorOverlay, {})
  ] });
};
const rootElement = document.getElementById("root");
if (rootElement) {
  ReactDOM.createRoot(rootElement).render(/* @__PURE__ */ jsxRuntimeExports.jsx(App, {}));
}
