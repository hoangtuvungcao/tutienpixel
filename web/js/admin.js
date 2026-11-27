var __defProp = Object.defineProperty;
var __defNormalProp = (obj, key, value) => key in obj ? __defProp(obj, key, { enumerable: true, configurable: true, writable: true, value }) : obj[key] = value;
var __publicField = (obj, key, value) => __defNormalProp(obj, typeof key !== "symbol" ? key + "" : key, value);
import "./modulepreload-polyfill.js";
import { r as reactExports, j as jsxRuntimeExports, F as Flag, S as Search, C as CheckCheck, X, U as Undo2, P as PackagePlus, A as ArrowUpRight, a as Users, G as Gift, b as Activity, c as ShieldCheck, L as LoaderCircle, d as ArrowRight, e as LockKeyhole, E as Earth, f as LayoutDashboard, B as Boxes, g as Settings2, H as History, R as React, h as ExternalLink, i as LogOut, M as Menu, k as ChevronRight, l as ArrowDownToLine, m as RefreshCw, n as CircleHelp, W as Wifi, o as Swords, p as Sparkles, q as CircleCheck, s as Coins, t as Package, u as Megaphone, v as Check, w as ShieldOff, D as Database, x as ArrowLeft, y as clientExports } from "./react-vendor.js";
class AdminApiError extends Error {
  constructor(message2, status = 0) {
    super(message2);
    this.status = status;
  }
}
function createAdminApi(getToken, onUnauthorized) {
  return async function request(endpoint, payload, method) {
    if (!/^[a-z][a-z0-9/_-]*(?:\?[^#]*)?$/i.test(endpoint) || endpoint.includes("..")) {
      throw new AdminApiError("Đường dẫn quản trị không hợp lệ.");
    }
    const token = getToken();
    if (!token) throw new AdminApiError("Vui lòng xác thực quản trị.", 401);
    const response = await fetch(`/api/admin/${endpoint}`, {
      method: method || (payload === void 0 ? "GET" : "POST"),
      credentials: "omit",
      cache: "no-store",
      redirect: "error",
      headers: {
        Accept: "application/json",
        Authorization: `Bearer ${token}`,
        ...payload !== void 0 ? { "Content-Type": "application/json" } : {}
      },
      body: payload === void 0 ? void 0 : JSON.stringify(payload),
      signal: AbortSignal.timeout(2e4)
    });
    if (getToken() !== token) throw new DOMException("Phiên đã thay đổi.", "AbortError");
    const data = await response.json().catch(() => null);
    if (getToken() !== token) throw new DOMException("Phiên đã thay đổi.", "AbortError");
    if (response.status === 401 || response.status === 403) onUnauthorized();
    if (!response.ok || (data == null ? void 0 : data.ok) === false || (data == null ? void 0 : data.error)) {
      throw new AdminApiError((data == null ? void 0 : data.error) || (data == null ? void 0 : data.message) || `Yêu cầu thất bại (HTTP ${response.status}).`, response.status);
    }
    if (data === null) throw new AdminApiError("Máy chủ trả về dữ liệu không hợp lệ.");
    return data;
  };
}
function csvContent(rows) {
  return "\uFEFF" + rows.map((row) => row.map((value) => {
    let text = String(value ?? "");
    if (/^[\s]*[=+@-]/.test(text)) text = "'" + text;
    return `"${text.replace(/"/g, '""')}"`;
  }).join(",")).join("\r\n");
}
function downloadCsv(name, rows) {
  const url = URL.createObjectURL(new Blob([csvContent(rows)], { type: "text/csv;charset=utf-8" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = `${name.replace(/[^a-z0-9_-]/gi, "-")}-${(/* @__PURE__ */ new Date()).toISOString().slice(0, 10)}.csv`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1e3);
}
function ReportsPanel({ reports, ask, busy }) {
  const [query, setQuery] = reactExports.useState("");
  const [status, setStatus] = reactExports.useState("open");
  const [page, setPage] = reactExports.useState(1);
  const names = { open: "Chờ xử lý", resolved: "Đã xử lý", dismissed: "Đã bỏ qua" };
  const filtered = reports.filter((r) => (status === "all" || r.status === status) && `${r.targetId} ${r.reporterId} ${r.reason} ${r.message}`.toLocaleLowerCase("vi").includes(query.toLocaleLowerCase("vi")));
  const pages = Math.max(1, Math.ceil(filtered.length / 12));
  const actualPage = Math.min(page, pages);
  return /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "panel-heading", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("h2", { children: [
          "Báo cáo từ cộng đồng ",
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "count-pill", children: reports.length })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Xem nội dung, đối chiếu tài khoản và ghi nhận kết quả xử lý" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx(Flag, { size: 21 })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "filters", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "search-box", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx(Search, { size: 17 }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("input", { "aria-label": "Tìm báo cáo", placeholder: "Tìm người gửi, đối tượng, nội dung…", value: query, onChange: (e) => {
          setQuery(e.target.value);
          setPage(1);
        } })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { "aria-label": "Lọc báo cáo", value: status, onChange: (e) => {
        setStatus(e.target.value);
        setPage(1);
      }, children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "all", children: "Tất cả trạng thái" }),
        Object.entries(names).map(([id, name]) => /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: id, children: name }, id))
      ] })
    ] }),
    filtered.length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "table-scroll", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("table", { children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("thead", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Thời gian & người gửi" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Nội dung báo cáo" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Trạng thái" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Xử lý" })
      ] }) }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("tbody", { children: filtered.slice((actualPage - 1) * 12, actualPage * 12).map((r) => /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("td", { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: new Date(r.at).toLocaleString("vi-VN") }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("small", { className: "table-sub", children: [
            "Người gửi: ",
            /* @__PURE__ */ jsxRuntimeExports.jsx("code", { children: r.reporterId })
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("td", { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: r.reason }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: r.message || "Không có nội dung bổ sung." }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("small", { className: "table-sub", children: [
            "Đối tượng: ",
            /* @__PURE__ */ jsxRuntimeExports.jsx("code", { children: r.targetId })
          ] }),
          r.resolution && /* @__PURE__ */ jsxRuntimeExports.jsxs("small", { className: "table-sub", children: [
            "Kết quả: ",
            r.resolution
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: `badge ${r.status === "open" ? "red" : "green"}`, children: names[r.status] || r.status }) }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "row-actions", children: r.status === "open" ? /* @__PURE__ */ jsxRuntimeExports.jsxs(jsxRuntimeExports.Fragment, { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn small", disabled: busy, onClick: () => ask({ title: "Đánh dấu đã xử lý báo cáo?", description: "Ghi nhận rằng báo cáo này đã được xem xét và xử lý.", endpoint: `reports/${r.id}`, payload: { status: "resolved" } }), children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(CheckCheck, { size: 14 }),
            " Đã xử lý"
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn small", disabled: busy, onClick: () => ask({ title: "Bỏ qua báo cáo?", description: "Báo cáo sẽ được đánh dấu đã bỏ qua và vẫn được lưu để đối chiếu.", endpoint: `reports/${r.id}`, payload: { status: "dismissed" } }), children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(X, { size: 14 }),
            " Bỏ qua"
          ] })
        ] }) : /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn small", disabled: busy, onClick: () => ask({ title: "Mở lại báo cáo?", description: "Đưa báo cáo trở lại danh sách chờ xử lý.", endpoint: `reports/${r.id}`, payload: { status: "open" } }), children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx(Undo2, { size: 14 }),
          " Mở lại"
        ] }) }) })
      ] }, r.id)) })
    ] }) }) : /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "empty", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "empty-icon", children: /* @__PURE__ */ jsxRuntimeExports.jsx(Flag, { size: 25 }) }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { children: "Không có báo cáo phù hợp" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Báo cáo của người chơi sẽ được lưu tại đây để quản trị viên xem xét." })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "pager", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
        filtered.length,
        " báo cáo phù hợp"
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn small", disabled: actualPage <= 1, onClick: () => setPage(actualPage - 1), children: "Trước" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
          actualPage,
          " / ",
          pages
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn small", disabled: actualPage >= pages, onClick: () => setPage(actualPage + 1), children: "Sau" })
      ] })
    ] })
  ] });
}
function StarterItemsEditor({ items, value, onChange }) {
  const [selected, setSelected] = reactExports.useState("");
  const [qty, setQty] = reactExports.useState(1);
  return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "full-field starter-editor", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsx("label", { children: "Vật phẩm tân thủ" }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "starter-rows", children: Object.entries(value).map(([id, count]) => {
      var _a;
      return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: ((_a = items.find((i) => i.id === id)) == null ? void 0 : _a.name) || id }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("code", { children: id })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("input", { "aria-label": `Số lượng ${id}`, type: "number", min: 1, max: 1e6, required: true, value: count, onChange: (e) => onChange({ ...value, [id]: Number(e.target.value) }) }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "icon-btn", "aria-label": `Bỏ vật phẩm tân thủ ${id}`, type: "button", onClick: () => {
          const next = { ...value };
          delete next[id];
          onChange(next);
        }, children: /* @__PURE__ */ jsxRuntimeExports.jsx(X, { size: 15 }) })
      ] }, id);
    }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "action-form", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
        "Thêm vật phẩm",
        /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { value: selected, onChange: (e) => setSelected(e.target.value), children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "", children: "Chọn vật phẩm…" }),
          items.map((i) => /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: i.id, children: i.name || i.id }, i.id))
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
        "Số lượng",
        /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "number", min: 1, max: 1e6, value: qty, onChange: (e) => setQty(Number(e.target.value)) })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn", type: "button", disabled: !selected || !Number.isInteger(qty) || qty < 1 || qty > 1e6, onClick: () => {
        onChange({ ...value, [selected]: qty });
        setSelected("");
      }, children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx(PackagePlus, { size: 15 }),
        " Thêm"
      ] })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("small", { className: "muted", children: "Vật phẩm được cấp khi tạo nhân vật mới. Lưu cấu hình để áp dụng." })
  ] });
}
const NAV = [
  { id: "overview", label: "Tổng quan", icon: LayoutDashboard, group: "ĐIỀU HÀNH" },
  { id: "players", label: "Người chơi", icon: Users },
  { id: "items", label: "Vật phẩm", icon: Boxes },
  { id: "giftcodes", label: "Giftcode", icon: Gift },
  { id: "reports", label: "Báo cáo vi phạm", icon: Flag },
  { id: "world", label: "Thế giới", icon: Earth, group: "HỆ THỐNG" },
  { id: "config", label: "Cấu hình server", icon: Settings2 },
  { id: "history", label: "Nhật ký quản trị", icon: History }
];
const num = (v) => new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 2 }).format(Number(v) || 0);
const when = (v) => {
  if (!v)
    return "—";
  const d = new Date(typeof v === "number" && v < 1e12 ? v * 1e3 : v);
  return Number.isNaN(d.getTime()) ? "—" : d.toLocaleString("vi-VN");
};
const arr = (v) => Array.isArray(v) ? v : v && typeof v === "object" ? Object.entries(v).map(([id, value]) => ({ id, ...typeof value === "object" ? value : { name: value } })) : [];
const playerId = (p) => String(p.accountId ?? p.account_id ?? p.userId ?? p.id);
const message = (error) => error instanceof Error ? error.message : "Không thể hoàn tất yêu cầu. Hãy thử lại.";
function GameSeal() {
  return /* @__PURE__ */ jsxRuntimeExports.jsx("img", { className: "game-seal", src: "/assets/logos/auth-seal.svg", width: "120", height: "120", alt: "", "aria-hidden": "true", decoding: "async" });
}
function Empty({ text = "Chưa có dữ liệu", detail = "Dữ liệu sẽ xuất hiện khi có hoạt động trong game." }) {
  return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "empty", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "empty-icon", children: /* @__PURE__ */ jsxRuntimeExports.jsx(Database, { size: 25 }) }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { children: text }),
    /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: detail })
  ] });
}
function Badge({ children, tone = "" }) {
  return /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: `badge ${tone}`, children });
}
function Pager({ page, count, onChange }) {
  const pages = Math.max(1, Math.ceil(count / 12));
  reactExports.useEffect(() => {
    if (page > pages) onChange(pages);
  }, [page, pages, onChange]);
  return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "pager", children: [
    /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
      count ? `${(page - 1) * 12 + 1}–${Math.min(page * 12, count)}` : "0",
      " trên ",
      num(count),
      " kết quả"
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "icon-btn", "aria-label": "Trang trước", disabled: page <= 1, onClick: () => onChange(page - 1), children: /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowLeft, { size: 16 }) }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
        "Trang ",
        page,
        " / ",
        pages
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "icon-btn", "aria-label": "Trang sau", disabled: page >= pages, onClick: () => onChange(page + 1), children: /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowRight, { size: 16 }) })
    ] })
  ] });
}
function Modal({ title, subtitle, children, onClose }) {
  const ref = reactExports.useRef(null);
  const closeRef = reactExports.useRef(onClose);
  closeRef.current = onClose;
  reactExports.useEffect(() => {
    var _a;
    const previous = document.activeElement;
    const focusable = () => {
      var _a2;
      return Array.from(((_a2 = ref.current) == null ? void 0 : _a2.querySelectorAll('button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex="0"]')) || []);
    };
    (_a = focusable()[0]) == null ? void 0 : _a.focus();
    const onKey = (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        closeRef.current();
      }
      if (e.key === "Tab") {
        const list = focusable(), first = list[0], last = list[list.length - 1];
        if (e.shiftKey && document.activeElement === first) {
          e.preventDefault();
          last == null ? void 0 : last.focus();
        } else if (!e.shiftKey && document.activeElement === last) {
          e.preventDefault();
          first == null ? void 0 : first.focus();
        }
      }
    };
    document.addEventListener("keydown", onKey);
    const old = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.removeEventListener("keydown", onKey);
      document.body.style.overflow = old;
      previous == null ? void 0 : previous.focus();
    };
  }, []);
  return /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "modal-backdrop", onMouseDown: (e) => {
    if (e.target === e.currentTarget)
      onClose();
  }, children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "modal", ref, role: "dialog", "aria-modal": "true", "aria-label": title, children: [
    /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "modal-heading", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "eyebrow", children: "TU TIÊN PIXEL / QUẢN TRỊ" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: title }),
        subtitle && /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: subtitle })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "icon-btn", "aria-label": "Đóng cửa sổ", onClick: onClose, children: /* @__PURE__ */ jsxRuntimeExports.jsx(X, { size: 19 }) })
    ] }),
    children
  ] }) });
}
function AdminApp() {
  var _a, _b;
  const token = reactExports.useRef("");
  const revision = reactExports.useRef(0);
  const [authenticated, setAuthenticated] = reactExports.useState(false);
  const [key, setKey] = reactExports.useState("");
  const [loginError, setLoginError] = reactExports.useState("");
  const [tab, setTab] = reactExports.useState("overview");
  const [mobileMenu, setMobileMenu] = reactExports.useState(false);
  const [loading, setLoading] = reactExports.useState(false);
  const [busy, setBusy] = reactExports.useState(false);
  const [error, setError] = reactExports.useState("");
  const [toast, setToast] = reactExports.useState("");
  const [updated, setUpdated] = reactExports.useState(null);
  const [autoRefresh, setAutoRefresh] = reactExports.useState(false);
  const [overview, setOverview] = reactExports.useState({});
  const [catalog, setCatalog] = reactExports.useState({});
  const [players, setPlayers] = reactExports.useState([]);
  const [gifts, setGifts] = reactExports.useState([]);
  const [history, setHistory] = reactExports.useState([]);
  const [world, setWorld] = reactExports.useState({});
  const [reports, setReports] = reactExports.useState([]);
  const [announcement, setAnnouncement] = reactExports.useState("");
  const [config, setConfig] = reactExports.useState(null);
  const [configOriginal, setConfigOriginal] = reactExports.useState("");
  const [query, setQuery] = reactExports.useState("");
  const [filter, setFilter] = reactExports.useState("all");
  const [page, setPage] = reactExports.useState(1);
  const [detail, setDetail] = reactExports.useState(null);
  const [playerTab, setPlayerTab] = reactExports.useState("actions");
  const [confirm, setConfirm] = reactExports.useState(null);
  const [reason, setReason] = reactExports.useState("");
  const [giftEditor, setGiftEditor] = reactExports.useState(null);
  const [editingGiftCode, setEditingGiftCode] = reactExports.useState(null);
  const [giftItem, setGiftItem] = reactExports.useState("");
  const [giftQty, setGiftQty] = reactExports.useState(1);
  const [grant, setGrant] = reactExports.useState({ currency: "stones", currencyMode: "grant", itemMode: "grant", amount: 100, itemId: "", qty: 1, mapId: "", realm: "" });
  const logout = reactExports.useCallback(() => {
    token.current = "";
    revision.current++;
    setAuthenticated(false);
    setKey("");
    setDetail(null);
    setConfirm(null);
    setGiftEditor(null);
    setPlayers([]);
    setCatalog({});
    setHistory([]);
    setWorld({});
    setReports([]);
    setGifts([]);
    setConfig(null);
    setOverview({});
    setBusy(false);
    setLoading(false);
    setError("");
    setUpdated(null);
  }, []);
  const api = reactExports.useCallback(createAdminApi(() => token.current, logout), [logout]);
  const refresh = reactExports.useCallback(async (quiet = false) => {
    var _a2, _b2, _c;
    const current = ++revision.current;
    if (!quiet)
      setLoading(true);
    setError("");
    try {
      const requests = [api("overview"), api("catalog")];
      if (["overview", "players", "items"].includes(tab))
        requests.push(api("characters"));
      if (tab === "overview" || tab === "history")
        requests.push(api("history"));
      if (tab === "giftcodes")
        requests.push(api("giftcodes"));
      if (tab === "world")
        requests.push(api("world"));
      if (tab === "reports")
        requests.push(api("reports"));
      if (tab === "config")
        requests.push(api("server-config"));
      const results = await Promise.all(requests);
      if (current !== revision.current)
        return;
      setOverview(results.shift());
      setCatalog(results.shift());
      if (["overview", "players", "items"].includes(tab))
        setPlayers(arr((_a2 = results.shift()) == null ? void 0 : _a2.characters));
      if (tab === "overview" || tab === "history") {
        const v = results.shift();
        setHistory(arr((v == null ? void 0 : v.history) ?? (v == null ? void 0 : v.entries)));
      }
      if (tab === "giftcodes")
        setGifts(arr((_b2 = results.shift()) == null ? void 0 : _b2.giftcodes));
      if (tab === "world")
        setWorld(results.shift());
      if (tab === "reports")
        setReports(arr((_c = results.shift()) == null ? void 0 : _c.reports));
      if (tab === "config") {
        const r = results.shift();
        const cfg = r.config || r;
        setConfig(cfg);
        setConfigOriginal(JSON.stringify(cfg));
      }
      setUpdated(/* @__PURE__ */ new Date());
    } catch (e) {
      if (current === revision.current && e.name !== "AbortError")
        setError(message(e));
    } finally {
      if (current === revision.current)
        setLoading(false);
    }
  }, [api, tab]);
  reactExports.useEffect(() => {
    if (authenticated)
      void refresh();
  }, [authenticated, refresh]);
  reactExports.useEffect(() => {
    if (!autoRefresh || !authenticated || tab === "config" || detail || giftEditor || confirm)
      return;
    const id = setInterval(() => void refresh(true), 3e4);
    return () => clearInterval(id);
  }, [autoRefresh, authenticated, refresh, tab, detail, giftEditor, confirm]);
  reactExports.useEffect(() => {
    if (toast) {
      const id = setTimeout(() => setToast(""), 5e3);
      return () => clearTimeout(id);
    }
  }, [toast]);
  reactExports.useEffect(() => {
    setPage(1);
  }, [query, filter, tab]);
  function navigate(next) {
    if (next === tab) {
      setMobileMenu(false);
      return;
    }
    if (tab === "config" && config && JSON.stringify(config) !== configOriginal && !window.confirm("Cấu hình chưa lưu. Bạn muốn rời trang và bỏ các thay đổi này?"))
      return;
    revision.current++;
    setTab(next);
    setQuery("");
    setFilter("all");
    setMobileMenu(false);
    setError("");
  }
  async function login(e) {
    e.preventDefault();
    setBusy(true);
    setLoginError("");
    token.current = key.trim();
    try {
      const data = await api("overview");
      setOverview(data);
      setAuthenticated(true);
      setKey("");
    } catch (e2) {
      token.current = "";
      setLoginError(message(e2));
    } finally {
      setBusy(false);
    }
  }
  async function openPlayer(p) {
    setBusy(true);
    setError("");
    try {
      const d = await api(`characters/${encodeURIComponent(playerId(p))}`);
      setDetail(d);
      setPlayerTab("actions");
    } catch (e) {
      if (e.name !== "AbortError")
        setError(message(e));
    } finally {
      setBusy(false);
    }
  }
  function ask(value) {
    setReason("");
    setConfirm(value);
  }
  async function execute(e) {
    e.preventDefault();
    if (!confirm || busy)
      return;
    setBusy(true);
    setError("");
    try {
      const result = await api(confirm.endpoint, confirm.payload === void 0 ? void 0 : { ...confirm.payload, reason: reason.trim() }, confirm.method);
      setToast(result.auditRecorded === false ? "Thay đổi đã lưu, nhưng máy chủ chưa ghi được nhật ký. Vui lòng kiểm tra kho dữ liệu." : "Đã lưu thay đổi thành công.");
      setConfirm(null);
      setGiftEditor(null);
      if (confirm.endpoint === "announcement")
        setAnnouncement("");
      await refresh(true);
      if (detail && confirm.endpoint.startsWith("characters/")) {
        setDetail(await api(`characters/${encodeURIComponent(playerId(detail.character))}`));
      }
    } catch (e2) {
      if (e2.name !== "AbortError")
        setError(message(e2));
    } finally {
      setBusy(false);
    }
  }
  function updateConfig(section, field, value) {
    setConfig((previous) => previous ? { ...previous, [section]: { ...previous[section], [field]: ["realm", "map_id"].includes(field) ? value : Number(value) } } : previous);
  }
  const items = arr(catalog.items);
  const maps = arr(catalog.maps);
  const realms = arr(catalog.realms);
  const findName = (data, id) => {
    var _a2;
    return ((_a2 = data.find((v) => String(v.id) === String(id))) == null ? void 0 : _a2.name) || id || "—";
  };
  const player = detail == null ? void 0 : detail.character;
  const save = (player == null ? void 0 : player.data) || {};
  const endpoint = player ? `characters/${encodeURIComponent(playerId(player))}` : "";
  const search = (row) => Object.values(row).filter((v) => typeof v !== "object").join(" ").toLocaleLowerCase("vi").includes(query.toLocaleLowerCase("vi"));
  const filteredPlayers = players.filter(search).filter((p) => filter === "all" || (filter === "online" ? p.online : filter === "banned" ? p.banned : !p.online));
  const filteredItems = items.filter(search).filter((i) => filter === "all" || (i.kind || i.type || "other") === filter);
  const filteredGifts = gifts.filter(search).filter((g) => filter === "all" || (filter === "active" ? g.active !== false && (!g.expiresAt || Number(g.expiresAt) > Date.now()) : g.active === false || g.expiresAt && Number(g.expiresAt) <= Date.now()));
  const filteredHistory = history.filter((h) => `${h.action} ${h.target} ${h.reason} ${JSON.stringify(h.details || {})}`.toLocaleLowerCase("vi").includes(query.toLocaleLowerCase("vi")));
  const rows = (values) => values.slice((page - 1) * 12, page * 12);
  const recent = history.slice(0, 5);
  const currencies = { stones: "Linh thạch", exp: "Kinh nghiệm" };
  if (!authenticated)
    return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "login-page", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "login-ornament", "aria-hidden": "true" }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "login-top", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("a", { href: "/", className: "brand", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "brand-mark", children: /* @__PURE__ */ jsxRuntimeExports.jsx(GameSeal, {}) }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
            "Tu Tiên ",
            /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Pixel" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "TRUNG TÂM QUẢN TRỊ" })
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("a", { className: "text-link", href: "/", children: [
          "Về trò chơi ",
          /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowUpRight, { size: 15 })
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("main", { className: "login-layout", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "login-story", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "section-tag", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "status-dot" }),
            " KHÔNG GIAN ĐIỀU HÀNH"
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("h1", { children: [
            "Tu Tiên Pixel",
            /* @__PURE__ */ jsxRuntimeExports.jsx("br", {}),
            /* @__PURE__ */ jsxRuntimeExports.jsx("em", { children: "Trung tâm quản trị" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Chăm sóc cộng đồng, quản lý tài nguyên và vận hành thế giới Tu Tiên Pixel từ một nơi duy nhất." }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "login-benefits", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Users, { size: 18 }),
              " Quản lý người chơi"
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Gift, { size: 18 }),
              " Phần thưởng & giftcode"
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Activity, { size: 18 }),
              " Theo dõi vận hành"
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "login-footnote", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldCheck, { size: 19 }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
              "Truy cập riêng cho người vận hành.",
              /* @__PURE__ */ jsxRuntimeExports.jsx("br", {}),
              /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "Mọi thay đổi quản trị được ghi nhận trong nhật ký." })
            ] })
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "login-card", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "login-symbol", children: /* @__PURE__ */ jsxRuntimeExports.jsx(GameSeal, {}) }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "eyebrow", children: "CHÀO MỪNG TRỞ LẠI" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Đăng nhập quản trị" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Nhập khóa quản trị của máy chủ để bắt đầu phiên làm việc." }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { onSubmit: login, children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { htmlFor: "admin-token", children: [
              "Khóa quản trị ",
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "ADMIN_TOKEN" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("input", { id: "admin-token", "aria-label": "ADMIN_TOKEN", type: "password", autoComplete: "off", placeholder: "Nhập khóa quản trị của bạn", minLength: 32, maxLength: 512, required: true, value: key, onChange: (e) => setKey(e.target.value) }),
            loginError && /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "inline-error", role: "alert", children: loginError }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn primary login-submit", disabled: busy, children: [
              busy ? /* @__PURE__ */ jsxRuntimeExports.jsx(LoaderCircle, { size: 17, className: "spin" }) : /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldCheck, { size: 17 }),
              " ",
              busy ? "Đang xác thực…" : "Mở bảng điều khiển",
              /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowRight, { size: 17 })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "login-security", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(LockKeyhole, { size: 14 }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Khóa chỉ được giữ trong bộ nhớ của trang và xóa khi tải lại hoặc đăng xuất." })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "login-server", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "status-dot" }),
            " Máy chủ hiện tại ",
            /* @__PURE__ */ jsxRuntimeExports.jsx("code", { children: location.host })
          ] })
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("footer", { className: "login-bottom", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "TU TIÊN PIXEL · QUẢN TRỊ TIÊN GIỚI" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Vận hành chỉn chu. Trải nghiệm trọn vẹn." })
      ] })
    ] });
  return /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "admin-layout", children: [
    mobileMenu && /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "sidebar-scrim", "aria-label": "Đóng menu", onClick: () => setMobileMenu(false) }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("aside", { className: `sidebar ${mobileMenu ? "open" : ""}`, children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("a", { href: "/admin", className: "brand", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "brand-mark", children: /* @__PURE__ */ jsxRuntimeExports.jsx(GameSeal, {}) }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
          "Tu Tiên ",
          /* @__PURE__ */ jsxRuntimeExports.jsx("b", { children: "Pixel" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "QUẢN TRỊ TIÊN GIỚI" })
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "workspace-chip", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "workspace-icon", children: /* @__PURE__ */ jsxRuntimeExports.jsx(Earth, { size: 17 }) }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: "Thế giới tu tiên" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Máy chủ hiện tại" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "status-dot" })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("nav", { "aria-label": "Điều hướng quản trị", children: NAV.map((item) => /* @__PURE__ */ jsxRuntimeExports.jsxs(React.Fragment, { children: [
        "group" in item && item.group && /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "nav-group", children: item.group }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { "data-admin-nav": item.id, className: `nav-item ${tab === item.id ? "active" : ""}`, "aria-current": tab === item.id ? "page" : void 0, onClick: () => navigate(item.id), children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx(item.icon, { size: 19 }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: item.label }),
          item.id === "players" && /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "nav-count", children: num(overview.characters) }),
          tab === item.id && /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "nav-indicator" })
        ] })
      ] }, item.id)) }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "sidebar-bottom", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "secure-note", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldCheck, { size: 20 }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: "Phiên quản trị bảo mật" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Khóa chỉ lưu trong bộ nhớ" })
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("a", { href: "/", target: "_blank", rel: "noopener noreferrer", className: "nav-item", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx(ExternalLink, { size: 18 }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Mở trò chơi" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowUpRight, { size: 15 })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "nav-item logout", onClick: logout, children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx(LogOut, { size: 18 }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Đăng xuất" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "sidebar-version", children: [
          "TU TIÊN PIXEL ",
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "QUẢN TRỊ" })
        ] })
      ] })
    ] }),
    /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "main-shell", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "topbar", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "breadcrumb", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "icon-btn mobile-only", "aria-label": "Mở menu", onClick: () => setMobileMenu(true), children: /* @__PURE__ */ jsxRuntimeExports.jsx(Menu, { size: 20 }) }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Quản trị" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(ChevronRight, { size: 14 }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: (_a = NAV.find((n) => n.id === tab)) == null ? void 0 : _a.label })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "topbar-right", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "live-badge", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "status-dot" }),
            " Đã xác thực"
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "topbar-divider" }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "admin-avatar", children: /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldCheck, { size: 17 }) }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "admin-role", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: "Quản trị viên" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "Quyền vận hành" })
          ] })
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("main", { className: "main-content", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "page-heading", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "eyebrow", children: "TRUNG TÂM QUẢN TRỊ" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("h1", { children: (_b = NAV.find((n) => n.id === tab)) == null ? void 0 : _b.label }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: { overview: "Nắm bắt thế giới của bạn, từ những điều quan trọng nhất.", players: "Chăm sóc người chơi và quản lý tiến trình nhân vật.", items: "Tra cứu danh mục và cấp vật phẩm trực tiếp cho người chơi.", giftcodes: "Tạo những phần quà ý nghĩa cho cộng đồng của bạn.", world: "Theo dõi bản đồ, tông môn và các giao dịch trong thế giới.", reports: "Lắng nghe cộng đồng và xử lý báo cáo vi phạm.", config: "Điều chỉnh thông số vận hành và trải nghiệm khởi đầu.", history: "Theo dấu những thay đổi trong không gian quản trị." }[tab] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "heading-actions", children: [
            tab === "players" && /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn", disabled: !filteredPlayers.length, onClick: () => downloadCsv("nguoi-choi", [["ID", "Tài khoản", "Nhân vật", "Cảnh giới", "Bản đồ", "Trực tuyến", "Khóa"], ...filteredPlayers.map((p) => [playerId(p), p.username, p.name, p.realm, p.map, p.online ? "Có" : "Không", p.banned ? "Có" : "Không"])]), children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowDownToLine, { size: 16 }),
              " Xuất CSV"
            ] }),
            tab === "history" && /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn", disabled: !filteredHistory.length, onClick: () => downloadCsv("nhat-ky", [["Thời gian", "Thao tác", "Đối tượng", "Lý do"], ...filteredHistory.map((h) => [when(h.at), h.action, h.target, h.reason])]), children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowDownToLine, { size: 16 }),
              " Xuất CSV"
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn", disabled: loading || busy, onClick: () => {
              if (tab !== "config" || !config || JSON.stringify(config) === configOriginal || window.confirm("Tải lại sẽ bỏ cấu hình chưa lưu. Tiếp tục?"))
                void refresh();
            }, children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(RefreshCw, { size: 16, className: loading ? "spin" : "" }),
              " Làm mới"
            ] }),
            tab === "giftcodes" && /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn primary", onClick: () => {
              setEditingGiftCode(null);
              setGiftEditor({ code: "", stones: 500, exp: 0, items: {}, active: true, expiresAt: 0 });
            }, children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Gift, { size: 16 }),
              " Tạo giftcode"
            ] })
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "data-toolbar", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: `status-dot ${error ? "warning" : ""}` }),
            updated ? `Cập nhật lúc ${updated.toLocaleTimeString("vi-VN")}` : "Đang kết nối máy chủ…"
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { className: "refresh-toggle", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "checkbox", checked: autoRefresh, onChange: (e) => setAutoRefresh(e.target.checked) }),
            " Tự làm mới 30 giây",
            tab === "config" && /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: " · tạm dừng khi chỉnh sửa" })
          ] })
        ] }),
        error && /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "error-banner", role: "alert", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx(CircleHelp, { size: 19 }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: error }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { "aria-label": "Đóng thông báo lỗi", onClick: () => setError(""), children: /* @__PURE__ */ jsxRuntimeExports.jsx(X, { size: 16 }) })
        ] }),
        loading && /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "loading-bar", "aria-label": "Đang tải dữ liệu" }),
        tab === "overview" && /* @__PURE__ */ jsxRuntimeExports.jsxs(jsxRuntimeExports.Fragment, { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "overview-hero", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "section-tag", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "status-dot" }),
                " GÓC NHÌN ĐIỀU HÀNH"
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Quản trị Tu Tiên Pixel" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Mọi dữ liệu bên dưới được lấy trực tiếp từ máy chủ của bạn." }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "hero-link", onClick: () => navigate("players"), children: [
                "Đến quản lý người chơi ",
                /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowUpRight, { size: 17 })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "hero-emblem", "aria-hidden": "true", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(GameSeal, {}),
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: "TU TIÊN PIXEL" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "stat-grid", children: [{ label: "Tổng tài khoản", value: overview.accounts, icon: Users, note: "Tài khoản đã đăng ký", tone: "green" }, { label: "Đang trực tuyến", value: overview.online, icon: Wifi, note: "Kết nối đang hoạt động", tone: "blue" }, { label: "Nhân vật", value: overview.characters, icon: Swords, note: "Đã tạo trong thế giới", tone: "gold" }, { label: "Tông môn", value: typeof overview.sects === "number" ? overview.sects : arr(overview.sects).length, icon: ShieldCheck, note: "Cộng đồng được thành lập", tone: "purple" }].map((card) => /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "stat-card", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "stat-top", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: card.label }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: `stat-icon ${card.tone}`, children: /* @__PURE__ */ jsxRuntimeExports.jsx(card.icon, { size: 19 }) })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: overview.accounts === void 0 ? "—" : num(card.value) }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("small", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "tiny-dot" }),
              " ",
              card.note
            ] })
          ] }, card.label)) }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "overview-grid", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "panel-heading", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Hoạt động quản trị" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Những thay đổi mới nhất trên máy chủ" })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "text-link", onClick: () => navigate("history"), children: [
                  "Xem tất cả ",
                  /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowRight, { size: 15 })
                ] })
              ] }),
              recent.length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "timeline", children: recent.map((h, i) => /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "timeline-row", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "timeline-icon", children: /* @__PURE__ */ jsxRuntimeExports.jsx(History, { size: 16 }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: h.action }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: h.reason || h.target || "Thao tác quản trị" })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("time", { children: when(h.at) })
              ] }, h.id || i)) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Chưa có thao tác quản trị", detail: "Nhật ký sẽ tự cập nhật khi bạn thực hiện thay đổi." })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel quick-panel", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "panel-heading", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Truy cập nhanh" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Các công cụ bạn thường cần" })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(Sparkles, { size: 18 })
              ] }),
              [{ id: "players", title: "Hỗ trợ người chơi", sub: "Tra cứu, cấp tài nguyên, kiểm duyệt", icon: Users }, { id: "giftcodes", title: "Quà tặng cộng đồng", sub: "Tạo và quản lý mã nhận thưởng", icon: Gift }, { id: "config", title: "Điều chỉnh thế giới", sub: "Tỷ lệ thưởng và cấu hình tân thủ", icon: Settings2 }].map((v) => /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "quick-action", onClick: () => navigate(v.id), children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: /* @__PURE__ */ jsxRuntimeExports.jsx(v.icon, { size: 20 }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: v.title }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: v.sub })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(ChevronRight, { size: 17 })
              ] }, v.id)),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "quick-foot", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx(CircleCheck, { size: 15 }),
                " Kết nối trực tiếp · Không dùng dữ liệu mẫu"
              ] })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "panel-heading", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Người chơi trong thế giới" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Danh sách nhân vật hiện có trên máy chủ" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "text-link", onClick: () => navigate("players"), children: [
                "Quản lý người chơi ",
                /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowRight, { size: 15 })
              ] })
            ] }),
            players.length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "table-scroll", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("table", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("thead", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Người chơi" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Cảnh giới" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Bản đồ" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Trạng thái" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", {})
              ] }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("tbody", { children: players.slice(0, 5).map((p) => /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "person-cell", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "person-avatar", children: (p.name || p.username || "P").slice(0, 1).toUpperCase() }),
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                    /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: p.name || "Chưa tạo nhân vật" }),
                    /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: p.username })
                  ] })
                ] }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: findName(realms, p.realm) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: findName(maps, p.map || p.mapId) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs(Badge, { tone: p.online ? "green" : "", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "tiny-dot" }),
                  p.online ? "Trực tuyến" : "Ngoại tuyến"
                ] }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "icon-btn", "aria-label": `Quản lý ${p.name || p.username}`, disabled: busy, onClick: () => void openPlayer(p), children: /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowUpRight, { size: 17 }) }) })
              ] }, playerId(p))) })
            ] }) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Thế giới đang chờ đạo hữu", detail: "Nhân vật mới sẽ xuất hiện tại đây sau khi được tạo trong game." })
          ] })
        ] }),
        tab === "players" && /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("header", { className: "panel-heading", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("h2", { children: [
              "Tất cả người chơi ",
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "count-pill", children: num(players.length) })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Tra cứu theo tên nhân vật, tài khoản hoặc ID" })
          ] }) }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "filters", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "search-box", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Search, { size: 17 }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("input", { "aria-label": "Tìm người chơi", placeholder: "Tìm tên, tài khoản, ID…", value: query, onChange: (e) => setQuery(e.target.value) })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { "aria-label": "Lọc trạng thái người chơi", value: filter, onChange: (e) => setFilter(e.target.value), children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "all", children: "Tất cả trạng thái" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "online", children: "Đang trực tuyến" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "offline", children: "Ngoại tuyến" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "banned", children: "Đang bị khóa" })
            ] })
          ] }),
          filteredPlayers.length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "table-scroll", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("table", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("thead", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Người chơi" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Cảnh giới" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Linh thạch" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Bản đồ" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Trạng thái" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", {})
            ] }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("tbody", { children: rows(filteredPlayers).map((p) => /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "person-cell", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "person-avatar", children: (p.name || p.username || "P").slice(0, 1).toUpperCase() }),
                /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: p.name || "Chưa tạo nhân vật" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: p.username })
                ] })
              ] }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: findName(realms, p.realm) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "coin-value", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx(Coins, { size: 13 }),
                " ",
                num(p.stones)
              ] }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: findName(maps, p.map || p.mapId) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx(Badge, { tone: p.banned ? "red" : p.online ? "green" : "", children: p.banned ? "Đã khóa" : p.online ? "Trực tuyến" : "Ngoại tuyến" }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn small", disabled: busy, onClick: () => void openPlayer(p), children: [
                "Quản lý ",
                /* @__PURE__ */ jsxRuntimeExports.jsx(ArrowUpRight, { size: 14 })
              ] }) })
            ] }, playerId(p))) })
          ] }) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: query || filter !== "all" ? "Không tìm thấy người chơi" : "Chưa có nhân vật", detail: query || filter !== "all" ? "Thử đổi từ khóa hoặc bộ lọc." : "Danh sách sẽ cập nhật khi người chơi tạo nhân vật." }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(Pager, { page, count: filteredPlayers.length, onChange: setPage })
        ] }),
        tab === "items" && /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "panel-heading", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("h2", { children: [
                "Kho dữ liệu vật phẩm ",
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "count-pill", children: num(items.length) })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Danh mục thực tế từ game · Giá hiển thị là giá bán NPC" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx(Package, { size: 23 })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "filters", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "search-box", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Search, { size: 17 }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("input", { "aria-label": "Tìm vật phẩm", placeholder: "Tìm tên hoặc mã vật phẩm…", value: query, onChange: (e) => setQuery(e.target.value) })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { "aria-label": "Lọc loại vật phẩm", value: filter, onChange: (e) => setFilter(e.target.value), children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "all", children: "Tất cả loại" }),
              [...new Set(items.map((i) => i.kind || i.type || "other"))].sort().map((kind) => /* @__PURE__ */ jsxRuntimeExports.jsx("option", { children: kind }, kind))
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "info-strip", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(CircleHelp, { size: 16 }),
            " Chọn người chơi trong mục Người chơi để cấp vật phẩm vào hành trang."
          ] }),
          filteredItems.length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "table-scroll", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("table", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("thead", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Vật phẩm" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Mã định danh" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Loại" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Giá bán NPC" })
            ] }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("tbody", { children: rows(filteredItems).map((i) => /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "item-cell", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "item-icon", children: /* @__PURE__ */ jsxRuntimeExports.jsx(Package, { size: 18 }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: i.name || i.id })
              ] }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx("code", { children: i.id }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx(Badge, { children: i.kind || i.type || "—" }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: i.sellPrice > 0 ? /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "coin-value", children: [
                num(i.sellPrice),
                " LT"
              ] }) : "Không bán NPC" })
            ] }, i.id)) })
          ] }) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Không tìm thấy vật phẩm", detail: "Thử thay đổi từ khóa hoặc loại vật phẩm." }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(Pager, { page, count: filteredItems.length, onChange: setPage })
        ] }),
        tab === "giftcodes" && /* @__PURE__ */ jsxRuntimeExports.jsxs(jsxRuntimeExports.Fragment, { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "mini-stats", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Gift, { size: 18 }),
              " Tổng số mã ",
              /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: num(gifts.length) })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(CircleCheck, { size: 18 }),
              " Đang hoạt động ",
              /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: num(gifts.filter((g) => g.active !== false && (!g.expiresAt || g.expiresAt > Date.now())).length) })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Users, { size: 18 }),
              " Lượt đã nhận ",
              /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: num(gifts.reduce((n, g) => n + Number(g.usedCount || 0), 0)) })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("header", { className: "panel-heading", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Giftcode & phần thưởng" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Mỗi tài khoản nhận một lần cho mỗi mã" })
            ] }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "filters", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "search-box", children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx(Search, { size: 17 }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("input", { "aria-label": "Tìm giftcode", placeholder: "Tìm mã quà tặng…", value: query, onChange: (e) => setQuery(e.target.value) })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { "aria-label": "Lọc giftcode", value: filter, onChange: (e) => setFilter(e.target.value), children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "all", children: "Tất cả mã" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "active", children: "Đang hoạt động" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "inactive", children: "Tắt / hết hạn" })
              ] })
            ] }),
            filteredGifts.length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "table-scroll", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("table", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("thead", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Mã quà tặng" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Phần thưởng" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Lượt nhận" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Hạn sử dụng" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Trạng thái" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("th", {})
              ] }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("tbody", { children: rows(filteredGifts).map((g) => /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx("code", { className: "gift-code", children: g.code }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsxs("td", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "coin-value", children: [
                    num(g.stones),
                    " LT"
                  ] }),
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("small", { className: "table-sub", children: [
                    num(g.exp),
                    " EXP · ",
                    Object.keys(g.items || {}).length,
                    " loại vật phẩm"
                  ] })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: num(g.usedCount) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: g.expiresAt ? when(g.expiresAt) : "Không giới hạn" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx(Badge, { tone: g.active !== false && (!g.expiresAt || g.expiresAt > Date.now()) ? "green" : "", children: g.active !== false && (!g.expiresAt || g.expiresAt > Date.now()) ? "Hoạt động" : "Tắt / hết hạn" }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "row-actions", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn small", onClick: () => {
                    setEditingGiftCode(g.code);
                    setGiftEditor({ ...g, items: { ...g.items || {} } });
                  }, children: "Chỉnh sửa" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "icon-btn danger-text", "aria-label": `Xóa mã ${g.code}`, onClick: () => ask({ title: `Xóa giftcode ${g.code}?`, description: "Mã sẽ ngừng được sử dụng. Phần quà đã nhận không bị thu hồi.", endpoint: `giftcodes/${encodeURIComponent(g.code)}`, method: "DELETE", danger: true }), children: /* @__PURE__ */ jsxRuntimeExports.jsx(X, { size: 16 }) })
                ] }) })
              ] }, g.code)) })
            ] }) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Chưa có giftcode phù hợp", detail: "Tạo một mã mới hoặc thay đổi bộ lọc để xem kết quả." }),
            /* @__PURE__ */ jsxRuntimeExports.jsx(Pager, { page, count: filteredGifts.length, onChange: setPage })
          ] })
        ] }),
        tab === "world" && /* @__PURE__ */ jsxRuntimeExports.jsxs(jsxRuntimeExports.Fragment, { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "panel-heading", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Thông báo toàn máy chủ" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Gửi nội dung tới những người chơi đang kết nối" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx(Megaphone, { size: 21 })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { className: "announcement-form", onSubmit: (e) => {
              e.preventDefault();
              ask({ title: "Gửi thông báo toàn máy chủ?", description: announcement, endpoint: "announcement", payload: { text: announcement.trim() } });
            }, children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                "Nội dung thông báo",
                /* @__PURE__ */ jsxRuntimeExports.jsx("textarea", { "aria-label": "Nội dung thông báo", maxLength: 500, rows: 3, required: true, value: announcement, onChange: (e) => setAnnouncement(e.target.value), placeholder: "Nhập nội dung muốn gửi tới cộng đồng…" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn primary", disabled: busy || !announcement.trim(), children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx(Megaphone, { size: 15 }),
                " Gửi thông báo"
              ] })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "stat-grid three", children: [{ name: "Bản đồ", count: arr(world.maps).length, icon: Earth }, { name: "Tông môn", count: arr(world.sects).length, icon: ShieldCheck }, { name: "Tin rao chợ", count: arr(world.marketListings).filter((m) => !m.sold && !m.claimed).length, icon: Coins }].map((v) => /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "stat-card", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "stat-top", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: v.name }),
              /* @__PURE__ */ jsxRuntimeExports.jsx(v.icon, { size: 20 })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: num(v.count) }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "Dữ liệu hiện tại trên máy chủ" })
          ] }, v.name)) }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "panel-heading", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Bản đồ & người chơi" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Phân bố kết nối theo thế giới" })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx(Earth, { size: 21 })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "world-grid", children: arr(world.maps).map((m) => /* @__PURE__ */ jsxRuntimeExports.jsxs("article", { className: "world-card", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "world-card-icon", children: /* @__PURE__ */ jsxRuntimeExports.jsx(Earth, { size: 22 }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: m.name || m.id }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("code", { children: m.id }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "status-dot" }),
                /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
                  num(m.online ?? m.players),
                  " người trực tuyến"
                ] })
              ] })
            ] }, m.id)) }),
            !arr(world.maps).length && /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Chưa có dữ liệu bản đồ" })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "overview-grid", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("header", { className: "panel-heading", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Tông môn" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Cộng đồng trong thế giới" })
              ] }) }),
              arr(world.sects).length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "table-scroll", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("table", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("thead", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Tông môn" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Thành viên" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Cấp độ" })
                ] }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("tbody", { children: arr(world.sects).map((s, i) => /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: s.name || s.ten || s.id }) }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: num(Array.isArray(s.members) ? s.members.length : s.memberCount ?? s.members) }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: s.level ?? s.cap ?? "—" })
                ] }, s.id || i)) })
              ] }) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Chưa có tông môn" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("header", { className: "panel-heading", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: "Chợ giao dịch" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Các tin rao đang có trên máy chủ" })
              ] }) }),
              arr(world.marketListings).filter((m) => !m.sold && !m.claimed).length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "table-scroll", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("table", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("thead", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Vật phẩm" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Số lượng" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Giá" })
                ] }) }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("tbody", { children: arr(world.marketListings).filter((m) => !m.sold && !m.claimed).slice(0, 30).map((m, i) => /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: findName(items, m.itemId ?? m.item_id ?? m.item) }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: num(m.qty ?? m.quantity) }),
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("td", { className: "coin-value", children: [
                    num(m.price),
                    " LT"
                  ] })
                ] }, m.id || i)) })
              ] }) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Chưa có tin rao" }),
              arr(world.marketListings).filter((m) => !m.sold && !m.claimed).length > 30 && /* @__PURE__ */ jsxRuntimeExports.jsxs("p", { className: "panel-foot", children: [
                "Hiển thị 30 / ",
                num(arr(world.marketListings).filter((m) => !m.sold && !m.claimed).length),
                " tin rao."
              ] })
            ] })
          ] })
        ] }),
        tab === "reports" && /* @__PURE__ */ jsxRuntimeExports.jsx(ReportsPanel, { reports, ask, busy }),
        tab === "config" && config && /* @__PURE__ */ jsxRuntimeExports.jsx("form", { onSubmit: (e) => {
          e.preventDefault();
          ask({ title: "Lưu cấu hình máy chủ?", description: "Các tỷ lệ được áp dụng cho hành động tiếp theo. Cổng và thông số tiến trình chỉ thay đổi sau khi khởi động lại server.", endpoint: "server-config", payload: config });
        }, children: /* @__PURE__ */ jsxRuntimeExports.jsxs("fieldset", { className: "config-fieldset", disabled: loading || busy, children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "info-strip", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(CircleHelp, { size: 17 }),
            " Cấu hình tân thủ áp dụng cho nhân vật mới. Đổi cổng cần khởi động lại máy chủ. Nhịp mô phỏng cố định 10 Hz. Giới hạn người chơi/khu và số khu hiện chưa được runtime thực thi nên chỉ hiển thị, không cho chỉnh sửa."
          ] }),
          [{ id: "rates", title: "Tỷ lệ nhận thưởng", sub: "Điều chỉnh tốc độ phát triển và tài nguyên", icon: Sparkles, fields: [["exp_kill_multiplier", "Kinh nghiệm hạ quái", "×", 0, 1e3, 0.1], ["exp_meditate_multiplier", "Kinh nghiệm tu luyện", "×", 0, 1e3, 0.1], ["stones_drop_multiplier", "Linh thạch rơi", "×", 0, 1e3, 0.1], ["item_drop_chance_multiplier", "Hệ số rơi vật phẩm", "×", 0, 1e3, 0.1]] }, { id: "server", title: "Thông số máy chủ", sub: "Cổng kết nối; các thông số khu vực chỉ hiển thị vì chưa được runtime thực thi", icon: Settings2, fields: [["port", "Cổng máy chủ", "", 1, 65535, 1], ["max_players_per_khu", "Người chơi tối đa / khu", "người", 1, 1e4, 1], ["default_khu_count", "Số khu mặc định", "khu", 1, 100, 1]] }, { id: "starter", title: "Khởi đầu của tân thủ", sub: "Phần thưởng và vị trí cho nhân vật mới", icon: Swords, fields: [["stones", "Linh thạch khởi đầu", "LT", 0, 1e9, 1], ["exp", "Kinh nghiệm khởi đầu", "EXP", 0, 1e9, 1], ["spawn_tx", "Tọa độ ô X", "", 0, 1e4, 1], ["spawn_ty", "Tọa độ ô Y", "", 0, 1e4, 1]] }].map((section) => /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel config-panel", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("header", { className: "panel-heading", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "config-section-title", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "stat-icon green", children: /* @__PURE__ */ jsxRuntimeExports.jsx(section.icon, { size: 21 }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("h2", { children: section.title }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: section.sub })
              ] })
            ] }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "form-grid", children: [
              section.fields.map(([field, label, unit, min, max, step]) => {
                var _a2;
                return /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                  String(label),
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "input-unit", children: [
                    /* @__PURE__ */ jsxRuntimeExports.jsx("input", { "aria-label": String(label), type: "number", required: true, min: Number(min), max: Number(max), step: Number(step), disabled: section.id === "server" && field !== "port", value: ((_a2 = config[section.id]) == null ? void 0 : _a2[field]) ?? "", onChange: (e) => updateConfig(section.id, String(field), e.target.value) }),
                    unit && /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: String(unit) })
                  ] })
                ] }, String(field));
              }),
              section.id === "starter" && /* @__PURE__ */ jsxRuntimeExports.jsxs(jsxRuntimeExports.Fragment, { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                  "Cảnh giới khởi đầu",
                  /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { value: config.starter.realm, onChange: (e) => updateConfig("starter", "realm", e.target.value), children: [
                    realms.some((r) => r.id === config.starter.realm) ? null : /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: config.starter.realm, children: config.starter.realm }),
                    realms.map((r) => /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: r.id, children: r.name || r.id }, r.id))
                  ] })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                  "Bản đồ khởi đầu",
                  /* @__PURE__ */ jsxRuntimeExports.jsx("select", { value: config.starter.map_id, onChange: (e) => updateConfig("starter", "map_id", e.target.value), children: maps.filter((m) => m.teleportable !== false).map((m) => /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: m.id, children: m.name || m.id }, m.id)) })
                ] }),
                /* @__PURE__ */ jsxRuntimeExports.jsx(StarterItemsEditor, { items, value: config.starter.items || {}, onChange: (value) => setConfig({ ...config, starter: { ...config.starter, items: value } }) })
              ] })
            ] })
          ] }, section.id)),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "save-bar", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldCheck, { size: 19 }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: JSON.stringify(config) !== configOriginal ? "Bạn có thay đổi chưa lưu" : "Cấu hình đã đồng bộ với máy chủ" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn primary", disabled: busy || JSON.stringify(config) === configOriginal, children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Check, { size: 17 }),
              " Lưu cấu hình"
            ] })
          ] })
        ] }) }),
        tab === "history" && /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "panel", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("header", { className: "panel-heading", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("h2", { children: [
                "Nhật ký thao tác ",
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "count-pill", children: num(history.length) })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Những thay đổi được ghi nhận bởi máy chủ" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsx(History, { size: 22 })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "filters", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "search-box", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(Search, { size: 17 }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("input", { "aria-label": "Tìm nhật ký", placeholder: "Tìm thao tác, đối tượng, lý do…", value: query, onChange: (e) => setQuery(e.target.value) })
          ] }) }),
          filteredHistory.length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "table-scroll", children: /* @__PURE__ */ jsxRuntimeExports.jsxs("table", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("thead", { children: /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Thời gian" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Thao tác" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Đối tượng" }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("th", { children: "Lý do / chi tiết" })
            ] }) }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("tbody", { children: rows(filteredHistory).map((h, i) => /* @__PURE__ */ jsxRuntimeExports.jsxs("tr", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { className: "nowrap", children: when(h.at) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx(Badge, { tone: "green", children: h.action }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("td", { children: /* @__PURE__ */ jsxRuntimeExports.jsx("code", { children: h.target || "Máy chủ" }) }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("td", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: h.reason || "—" }),
                h.details && /* @__PURE__ */ jsxRuntimeExports.jsxs("details", { className: "json-details", children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("summary", { children: "Chi tiết" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("pre", { children: JSON.stringify(h.details, null, 2) })
                ] })
              ] })
            ] }, h.id || i)) })
          ] }) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Chưa có nhật ký phù hợp", detail: "Các thao tác được ghi sau khi thực hiện thành công." }),
          /* @__PURE__ */ jsxRuntimeExports.jsx(Pager, { page, count: filteredHistory.length, onChange: setPage })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("footer", { className: "main-footer", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
            "TU TIÊN PIXEL ",
            /* @__PURE__ */ jsxRuntimeExports.jsx("i", { children: "/" }),
            " QUẢN TRỊ TIÊN GIỚI"
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldCheck, { size: 13 }),
            " Dữ liệu trực tiếp từ máy chủ"
          ] })
        ] })
      ] })
    ] }),
    toast && /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "toast", role: "status", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx(CircleCheck, { size: 20 }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("span", { children: toast }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { "aria-label": "Đóng thông báo", onClick: () => setToast(""), children: /* @__PURE__ */ jsxRuntimeExports.jsx(X, { size: 16 }) })
    ] }),
    detail && player && !confirm && /* @__PURE__ */ jsxRuntimeExports.jsxs(Modal, { title: player.name || player.username || "Chi tiết người chơi", subtitle: `Tài khoản ${player.username} · ${playerId(player)}`, onClose: () => {
      if (!busy)
        setDetail(null);
    }, children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "player-summary", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "person-avatar large", children: (player.name || player.username || "P").slice(0, 1).toUpperCase() }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: findName(realms, save.realm || player.realm) }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
            findName(maps, player.map || player.mapId),
            " · ",
            /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { className: "coin-value", children: [
              num(save.stones),
              " LT"
            ] }),
            " · ",
            num(save.exp),
            " EXP"
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx(Badge, { tone: detail.banned ? "red" : detail.online ? "green" : "", children: detail.banned ? "Đã khóa" : detail.online ? "Trực tuyến" : "Ngoại tuyến" })
      ] }),
      detail.banReason && /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "info-strip", children: [
        "Lý do khóa: ",
        detail.banReason
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "subtabs", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: playerTab === "actions" ? "active" : "", onClick: () => setPlayerTab("actions"), children: "Công cụ GM" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: playerTab === "inventory" ? "active" : "", onClick: () => setPlayerTab("inventory"), children: "Hành trang" }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: playerTab === "data" ? "active" : "", onClick: () => setPlayerTab("data"), children: "Dữ liệu nhân vật" })
      ] }),
      playerTab === "actions" && /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "player-actions", children: [
        player.hasCharacter === false ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "info-strip", children: "Tài khoản chưa tạo nhân vật. Hiện chỉ có thể dùng công cụ kiểm duyệt bên dưới." }) : /* @__PURE__ */ jsxRuntimeExports.jsxs(jsxRuntimeExports.Fragment, { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "action-mode", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("h3", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx(Coins, { size: 17 }),
                " Điều chỉnh tài nguyên"
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { "aria-label": "Chế độ tài nguyên", value: grant.currencyMode, onChange: (e) => setGrant({ ...grant, currencyMode: e.target.value }), children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "grant", children: "Cộng thêm" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "revoke", children: "Thu hồi" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "setCurrency", children: "Đặt số dư" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { className: "action-form", onSubmit: (e) => {
              e.preventDefault();
              ask({ title: grant.currencyMode === "setCurrency" ? "Đặt số dư tài nguyên?" : grant.currencyMode === "revoke" ? "Thu hồi tài nguyên?" : "Cấp tài nguyên cho người chơi?", description: `${grant.currencyMode === "setCurrency" ? "Đặt số dư" : grant.currencyMode === "revoke" ? "Thu hồi" : "Cộng"} ${num(grant.amount)} ${currencies[grant.currency]} cho ${player.name || player.username}.`, endpoint, payload: { action: grant.currencyMode === "setCurrency" ? "setCurrency" : "grant", currency: grant.currency, amount: grant.currencyMode === "revoke" ? -grant.amount : grant.amount }, danger: grant.currencyMode !== "grant" });
            }, children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                "Loại tài nguyên",
                /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { value: grant.currency, onChange: (e) => setGrant({ ...grant, currency: e.target.value }), children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "stones", children: "Linh thạch" }),
                  /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "exp", children: "Kinh nghiệm" })
                ] })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                "Số lượng",
                /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "number", min: grant.currencyMode === "setCurrency" ? 0 : 1, max: "1000000000", required: true, value: grant.amount, onChange: (e) => setGrant({ ...grant, amount: Number(e.target.value) }) })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn primary", disabled: busy, children: grant.currencyMode === "setCurrency" ? "Đặt số dư" : grant.currencyMode === "revoke" ? "Thu hồi tài nguyên" : "Cấp tài nguyên" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "action-mode", children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("h3", { children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx(Package, { size: 17 }),
                " Điều chỉnh vật phẩm"
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { "aria-label": "Chế độ vật phẩm", value: grant.itemMode, onChange: (e) => setGrant({ ...grant, itemMode: e.target.value }), children: [
                /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "grant", children: "Cấp vật phẩm" }),
                /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "revoke", children: "Thu hồi" })
              ] })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { className: "action-form", onSubmit: (e) => {
              e.preventDefault();
              ask({ title: grant.itemMode === "revoke" ? "Thu hồi vật phẩm?" : "Cấp vật phẩm cho người chơi?", description: `${findName(items, grant.itemId)} × ${num(grant.qty)} ${grant.itemMode === "revoke" ? "sẽ được thu hồi khỏi" : "sẽ được thêm vào"} hành trang.`, endpoint, payload: { action: "item", itemId: grant.itemId, qty: grant.itemMode === "revoke" ? -grant.qty : grant.qty }, danger: grant.itemMode === "revoke" });
            }, children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                "Vật phẩm",
                /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { required: true, value: grant.itemId, onChange: (e) => setGrant({ ...grant, itemId: e.target.value }), children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "", children: "Chọn vật phẩm…" }),
                  items.map((i) => /* @__PURE__ */ jsxRuntimeExports.jsxs("option", { value: i.id, children: [
                    i.name || i.id,
                    " · ",
                    i.id
                  ] }, i.id))
                ] })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                "Số lượng",
                /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "number", min: "1", max: "1000000", required: true, value: grant.qty, onChange: (e) => setGrant({ ...grant, qty: Number(e.target.value) }) })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn primary", disabled: busy, children: grant.itemMode === "revoke" ? "Thu hồi vật phẩm" : "Cấp vật phẩm" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("h3", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Earth, { size: 17 }),
              " Dịch chuyển"
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { className: "action-form two-fields", onSubmit: (e) => {
              e.preventDefault();
              ask({ title: "Dịch chuyển người chơi?", description: `Chuyển ${player.name || player.username} tới ${findName(maps, grant.mapId)}.`, endpoint, payload: { action: "teleport", mapId: grant.mapId } });
            }, children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                "Bản đồ đích",
                /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { value: grant.mapId, required: true, onChange: (e) => setGrant({ ...grant, mapId: e.target.value }), children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "", children: "Chọn bản đồ…" }),
                  maps.map((m) => /* @__PURE__ */ jsxRuntimeExports.jsxs("option", { value: m.id, disabled: m.teleportable === false, children: [
                    m.name || m.id,
                    m.teleportable === false ? " · bản đồ sự kiện" : ""
                  ] }, m.id))
                ] })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn", disabled: busy, children: "Dịch chuyển" })
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsxs("h3", { children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Swords, { size: 17 }),
              " Cảnh giới & hồi phục"
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { className: "action-form two-fields", onSubmit: (e) => {
              e.preventDefault();
              ask({ title: "Thay đổi cảnh giới?", description: `Đặt cảnh giới ${findName(realms, grant.realm)} cho người chơi.`, endpoint, payload: { action: "realm", realm: grant.realm } });
            }, children: [
              /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
                "Cảnh giới",
                /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { value: grant.realm, required: true, onChange: (e) => setGrant({ ...grant, realm: e.target.value }), children: [
                  /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "", children: "Chọn cảnh giới…" }),
                  realms.map((r) => /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: r.id, children: r.name || r.id }, r.id))
                ] })
              ] }),
              /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn", disabled: busy, children: "Đặt cảnh giới" })
            ] }),
            /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn small", disabled: busy, onClick: () => ask({ title: "Hồi phục nhân vật?", description: "Khôi phục sinh lực và tài nguyên chiến đấu của người chơi.", endpoint, payload: { action: "heal" } }), children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx(Activity, { size: 15 }),
              " Hồi phục nhân vật"
            ] })
          ] })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("section", { className: "moderation", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("h3", { children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldOff, { size: 17 }),
            " Kiểm duyệt tài khoản"
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Những thao tác này có thể gián đoạn phiên chơi hiện tại." }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "row-actions", children: [
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn", disabled: busy || !detail.online, onClick: () => ask({ title: "Ngắt kết nối người chơi?", description: "Người chơi sẽ bị ngắt khỏi phiên hiện tại và có thể đăng nhập lại.", endpoint: `${endpoint}/moderation`, payload: { action: "kick" }, danger: true }), children: "Ngắt kết nối" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn", disabled: busy, onClick: () => ask({ title: "Cấm chat người chơi?", description: "Người chơi sẽ không thể gửi tin nhắn trong thời gian cấm.", endpoint: `${endpoint}/moderation`, payload: { action: "mute", durationMinutes: 60 }, danger: true }), children: "Cấm chat 60 phút" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn", disabled: busy, onClick: () => ask({ title: "Gỡ cấm chat?", description: "Cho phép người chơi gửi tin nhắn trở lại.", endpoint: `${endpoint}/moderation`, payload: { action: "unmute" } }), children: "Gỡ cấm chat" }),
            /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: `btn ${detail.banned ? "" : "danger"}`, disabled: busy, onClick: () => ask({ title: detail.banned ? "Mở khóa tài khoản?" : "Khóa tài khoản người chơi?", description: detail.banned ? "Người chơi có thể đăng nhập trở lại." : "Tài khoản sẽ bị chặn đăng nhập cho tới khi được mở khóa.", endpoint: `${endpoint}/moderation`, payload: { action: detail.banned ? "unban" : "ban" }, danger: !detail.banned }), children: detail.banned ? "Mở khóa tài khoản" : "Khóa tài khoản" })
          ] })
        ] })
      ] }),
      playerTab === "inventory" && (Object.keys(save.bag || {}).length ? /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "inventory-list", children: Object.entries(save.bag).map(([id, qty]) => /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("span", { className: "item-icon", children: /* @__PURE__ */ jsxRuntimeExports.jsx(Package, { size: 17 }) }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx("strong", { children: findName(items, id) }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("code", { children: id })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs(Badge, { children: [
          "× ",
          num(qty)
        ] })
      ] }, id)) }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Empty, { text: "Hành trang trống" })),
      playerTab === "data" && /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "data-preview", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "info-strip", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx(LockKeyhole, { size: 16 }),
          " Chỉ xem dữ liệu. Dùng công cụ GM để thay đổi có kiểm soát."
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("pre", { children: JSON.stringify(save, null, 2) })
      ] })
    ] }),
    giftEditor && !confirm && /* @__PURE__ */ jsxRuntimeExports.jsx(Modal, { title: editingGiftCode ? "Chỉnh sửa giftcode" : "Tạo giftcode mới", subtitle: "Thiết lập mã và phần thưởng cho người chơi.", onClose: () => setGiftEditor(null), children: /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { className: "gift-form", onSubmit: (e) => {
      e.preventDefault();
      ask({ title: "Lưu giftcode?", description: `Mã ${giftEditor.code.toUpperCase()} sẽ nhận các phần thưởng đã thiết lập.`, endpoint: "giftcodes", payload: { ...giftEditor, code: giftEditor.code.toUpperCase() } });
    }, children: [
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "form-grid", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
          "Mã quà tặng",
          /* @__PURE__ */ jsxRuntimeExports.jsx("input", { required: true, pattern: "[A-Za-z0-9_-]{3,40}", maxLength: 40, placeholder: "VD: TANTHU2026", value: giftEditor.code, onChange: (e) => setGiftEditor({ ...giftEditor, code: e.target.value.toUpperCase() }), disabled: !!editingGiftCode }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "3–40 ký tự: chữ, số, dấu gạch ngang hoặc gạch dưới." }),
          !editingGiftCode && gifts.some((g) => g.code === giftEditor.code) && /* @__PURE__ */ jsxRuntimeExports.jsx("small", { className: "danger-text", children: "Mã đã tồn tại. Chọn Chỉnh sửa tại danh sách để cập nhật." })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
          "Hạn sử dụng",
          /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "datetime-local", value: giftEditor.expiresAt ? new Date(giftEditor.expiresAt - new Date(giftEditor.expiresAt).getTimezoneOffset() * 6e4).toISOString().slice(0, 16) : "", onChange: (e) => setGiftEditor({ ...giftEditor, expiresAt: e.target.value ? new Date(e.target.value).getTime() : 0 }) }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("small", { children: "Để trống nếu không giới hạn thời gian." })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
          "Linh thạch",
          /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "number", min: "0", max: "1000000000", required: true, value: giftEditor.stones, onChange: (e) => setGiftEditor({ ...giftEditor, stones: Number(e.target.value) }) })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
          "Kinh nghiệm",
          /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "number", min: "0", max: "1000000000", required: true, value: giftEditor.exp, onChange: (e) => setGiftEditor({ ...giftEditor, exp: Number(e.target.value) }) })
        ] })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { className: "checkbox-label", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "checkbox", checked: giftEditor.active !== false, onChange: (e) => setGiftEditor({ ...giftEditor, active: e.target.checked }) }),
        " Kích hoạt mã quà tặng"
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "gift-item-editor", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("h3", { children: "Vật phẩm đi kèm" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "action-form", children: [
          /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
            "Vật phẩm",
            /* @__PURE__ */ jsxRuntimeExports.jsxs("select", { value: giftItem, onChange: (e) => setGiftItem(e.target.value), children: [
              /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: "", children: "Chọn vật phẩm…" }),
              items.map((i) => /* @__PURE__ */ jsxRuntimeExports.jsx("option", { value: i.id, children: i.name || i.id }, i.id))
            ] })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
            "Số lượng",
            /* @__PURE__ */ jsxRuntimeExports.jsx("input", { type: "number", min: "1", max: "1000000", value: giftQty, onChange: (e) => setGiftQty(Number(e.target.value)) })
          ] }),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn", type: "button", disabled: !giftItem || !Number.isInteger(giftQty) || giftQty < 1 || giftQty > 1e6, onClick: () => {
            setGiftEditor({ ...giftEditor, items: { ...giftEditor.items, [giftItem]: giftQty } });
            setGiftItem("");
          }, children: "Thêm" })
        ] }),
        /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "reward-chips", children: Object.entries(giftEditor.items || {}).map(([id, qty]) => /* @__PURE__ */ jsxRuntimeExports.jsxs("span", { children: [
          findName(items, id),
          " × ",
          num(qty),
          /* @__PURE__ */ jsxRuntimeExports.jsx("button", { type: "button", "aria-label": `Bỏ ${id}`, onClick: () => {
            const next = { ...giftEditor.items };
            delete next[id];
            setGiftEditor({ ...giftEditor, items: next });
          }, children: /* @__PURE__ */ jsxRuntimeExports.jsx(X, { size: 13 }) })
        ] }, id)) })
      ] }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "modal-footer", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn", type: "button", onClick: () => setGiftEditor(null), children: "Hủy" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: "btn primary", disabled: busy || !editingGiftCode && gifts.some((g) => g.code === giftEditor.code), children: [
          /* @__PURE__ */ jsxRuntimeExports.jsx(Check, { size: 16 }),
          " Lưu giftcode"
        ] })
      ] })
    ] }) }),
    confirm && /* @__PURE__ */ jsxRuntimeExports.jsx(Modal, { title: confirm.title, onClose: () => {
      if (!busy)
        setConfirm(null);
    }, children: /* @__PURE__ */ jsxRuntimeExports.jsxs("form", { className: "confirm-form", onSubmit: execute, children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: `confirm-symbol ${confirm.danger ? "danger-tone" : ""}`, children: confirm.danger ? /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldOff, { size: 27 }) : /* @__PURE__ */ jsxRuntimeExports.jsx(ShieldCheck, { size: 27 }) }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: confirm.description }),
      confirm.payload && /* @__PURE__ */ jsxRuntimeExports.jsxs("label", { children: [
        "Lý do / ghi chú",
        /* @__PURE__ */ jsxRuntimeExports.jsx("textarea", { placeholder: "Mô tả lý do để lưu vào nhật ký…", required: confirm.danger, maxLength: 500, rows: 3, value: reason, onChange: (e) => setReason(e.target.value) })
      ] }),
      error && /* @__PURE__ */ jsxRuntimeExports.jsx("div", { className: "inline-error", role: "alert", children: error }),
      /* @__PURE__ */ jsxRuntimeExports.jsxs("div", { className: "modal-footer", children: [
        /* @__PURE__ */ jsxRuntimeExports.jsx("button", { className: "btn", type: "button", disabled: busy, onClick: () => setConfirm(null), children: "Quay lại" }),
        /* @__PURE__ */ jsxRuntimeExports.jsxs("button", { className: `btn ${confirm.danger ? "danger" : "primary"}`, disabled: busy, children: [
          busy ? /* @__PURE__ */ jsxRuntimeExports.jsx(LoaderCircle, { size: 16, className: "spin" }) : /* @__PURE__ */ jsxRuntimeExports.jsx(Check, { size: 16 }),
          " ",
          busy ? "Đang xử lý…" : "Xác nhận"
        ] })
      ] })
    ] }) })
  ] });
}
class AdminBoundary extends React.Component {
  constructor() {
    super(...arguments);
    __publicField(this, "state", { failed: false });
  }
  static getDerivedStateFromError() {
    return { failed: true };
  }
  render() {
    if (this.state.failed) return /* @__PURE__ */ jsxRuntimeExports.jsxs("main", { className: "admin-fatal", children: [
      /* @__PURE__ */ jsxRuntimeExports.jsx("h1", { children: "Không tải được bảng quản trị" }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("p", { children: "Hãy tải lại trang để mở một phiên mới." }),
      /* @__PURE__ */ jsxRuntimeExports.jsx("button", { onClick: () => location.reload(), children: "Tải lại trang" })
    ] });
    return this.props.children;
  }
}
clientExports.createRoot(document.getElementById("admin-root")).render(/* @__PURE__ */ jsxRuntimeExports.jsx(AdminBoundary, { children: /* @__PURE__ */ jsxRuntimeExports.jsx(AdminApp, {}) }));
