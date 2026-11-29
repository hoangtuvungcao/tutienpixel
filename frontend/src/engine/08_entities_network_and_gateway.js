/**
 * Tu Tiên Pixel Online — Clean Modular Game Engine
 * File: 08_entities_network_and_gateway.js
 * Description: Player, Enemy, BossTactics, RemotePlayer, Auth, CloudSave & WebSocket Gateway v28
 */

window.__ns_ = window.__ns_ || {};
var __ns_ = window.__ns_;
var __loi_ = window.__loi_ || function (err) { console.error("[TuTienEngine Error]", err); };
window.__loi_ = __loi_;

try {
// ============================================================================
// Module #469: DauGiaUI, className, textContent, type
// ============================================================================
!function (t) {
    "use strict";
    var n = t.DauGiaUI = {}, i = function () { return t.DauGia; };
    function a(t, n, i) { var a = document.createElement(t); return n && (a.className = n), null != i && (a.textContent = i), a; }
    function e(n, i) { var a = document.createElement("canvas"); return a.width = a.height = i, n && t.drawItemIcon && t.drawItemIcon(a.getContext("2d"), n, 0, 0, i), n && t.sharpenItemIcon && t.sharpenItemIcon(a, n), a; }
    function o(n) { return "grade-" + (t.Loot ? t.Loot.gradeKey(n && n.grade) : "common") + (t.Loot && t.Loot.tierClass ? t.Loot.tierClass(n) : ""); }
    function d(n) { return t.ITEMS && t.ITEMS[n] || { name: n }; }
    function r(t) { return i().fmt(t); }
    function c() { var n = Number(t.Progress && t.Progress.stones); return Number.isFinite(n) ? Math.min(Number.MAX_SAFE_INTEGER, Math.max(0, Math.floor(n))) : 0; }
    function u(t) { return d(t.itemId).name + (t.n > 1 ? " x" + t.n : ""); }
    var l = 0;
    function h(t, n, i) { var e = a("button", "equip-action" + (n ? " " + n : ""), t); return e.type = "button", i && e.addEventListener("click", i), e; }
    function p(t) { return Date.now() + (t.lech || 0); }
    function m(i) { return i.wrap && i.wrap.isConnected && t.HUD.dialogOpen && n._ctx === i; }
    var s = "pntt_daugia_da_xem";
    function f() { try {
        var t = JSON.parse(localStorage.getItem(s) || "[]");
        return Array.isArray(t) ? t : [];
    }
    catch (t) {
        return [];
    } }
    function g() { t.TayTrai && t.TayTrai.cham && t.TayTrai.cham("daugia", n.coMoi()); }
    function v(t) { var i = f(), a = !1; (t || []).concat(n._mo).forEach(function (t) { i.indexOf(t) < 0 && (i.push(t), a = !0); }), a && function (t) { try {
        localStorage.setItem(s, JSON.stringify(t.slice(-60)));
    }
    catch (t) { } }(i), g(); }
    function C(t) { t.dangHoi || (t.dangHoi = !0, t.cmd("daugia.xem", {}, function (n) { if (t.dangHoi = !1, m(t)) {
        if (!(n = n || { ok: !1, why: "máy chủ không trả lời" }).ok)
            return clearInterval(t.timer), void (t.data || (t.list.textContent = "", t.list.appendChild(a("div", "market-empty", n.why || "Không mở được."))));
        n.bayGio && (t.lech = n.bayGio - Date.now()), t.data = n, v((n.phien || []).filter(function (t) { return "mo" === t.trangThai; }).map(function (t) { return t.ma; })), b(t);
    } })); }
    function b(n) { var p = n.data || {}; n.head.textContent = "", n.head.appendChild(a("span", "daugia-tui", "Hầu bao " + r(c()) + " LT")), n.cho.textContent = "", p.cho && (p.cho.stones || (p.cho.items || []).length) && n.cho.appendChild(function (n, i) { var e = a("div", "market-cho"), o = []; i.stones && o.push(r(i.stones) + " Linh Thạch"), (i.items || []).forEach(function (t) { o.push(d(t[0]).name + (t[1] > 1 ? " x" + t[1] : "")); }), e.appendChild(a("span", null, "Chờ nhận: " + o.join(", "))); var c = h("Nhận", null, function () { c.disabled = !0, n.cmd("daugia.nhan", {}, function (i) { if (m(n)) {
        if (!i || !i.ok)
            return c.disabled = !1, void (t.Audio && t.Audio.play("deny"));
        t.Audio && t.Audio.play("coin"), C(n);
    } }); }); return e.appendChild(c), e; }(n, p.cho)), n.list.textContent = "", n.rows = []; var s = p.phien || []; s.length || n.list.appendChild(a("div", "market-empty", "Chưa có phiên nào. Phiên mới sẽ báo ở kênh Thế Giới.")), s.forEach(function (c) { n.list.appendChild(function (n, c) { var p = d(c.itemId), s = a("button", "market-row daugia-row" + (c.cuaToi ? " mine" : "") + ("sap" === c.trangThai ? " sap" : "")); s.type = "button", s.setAttribute("role", "listitem"); var f = a("span", "market-icon bag-slot " + o(p)); f.appendChild(e(p.icon, 32)), c.n > 1 && f.appendChild(a("span", "bag-qty", "x" + c.n)), s.appendChild(f); var g = a("span", "market-mid"); g.appendChild(a("span", "market-name", p.name)); var v = a("span", "market-meta"), C = a("span", "daugia-gio"); v.appendChild(C), v.appendChild(a("span", "market-meta-t", c.cuaToi ? "· Ngươi dẫn" : c.dan ? "· " + c.dan.ten : "· Chưa ai trả")), g.appendChild(v), s.appendChild(g); var T = a("span", "market-cost"); return T.appendChild(a("span", "market-price", r(c.dan ? c.dan.gia : c.giaKhoi))), T.appendChild(a("span", "market-unit", c.dan ? c.soLan + " lượt" : "khởi điểm")), s.appendChild(T), s.setAttribute("aria-label", u(c) + ", " + (c.dan ? "giá cao nhất " + r(c.dan.gia) : "khởi điểm " + r(c.giaKhoi)) + " Linh Thạch"), s.addEventListener("click", function () { !function (n, r, c) { var u = x(n, r); if (u) {
        k(n);
        var p = d(u.itemId), s = a("div", "bag-detail forge-detail market-detail daugia-detail");
        s.setAttribute("role", "dialog"), s.setAttribute("aria-label", "Đấu giá " + p.name), s.addEventListener("click", function (t) { t.target === s && k(n, c); });
        var f = a("div", "bag-detail-card"), g = a("button", "panel-x", "✕");
        g.type = "button", g.setAttribute("aria-label", "Đóng"), g.addEventListener("click", function () { k(n, c); }), f.appendChild(g);
        var v = a("div", "bag-detail-head"), C = a("div", "bag-detail-icon " + o(p));
        C.appendChild(e(p.icon, 32)), v.appendChild(C);
        var T = a("div");
        T.appendChild(a("h3", null, p.name)), T.appendChild(a("div", "bag-detail-meta", [p.grade, "x" + u.n, u.khoa ? "Khoá Thần Niệm" : ""].filter(Boolean).join(" · "))), v.appendChild(T), f.appendChild(v);
        var y = t.HUD.itemStatLabels ? t.HUD.itemStatLabels(p) : [];
        if (y.length && f.appendChild(a("div", "item-bonuses", y.join(" · "))), (t.Inventory && t.Inventory.effectLines ? t.Inventory.effectLines(p) : []).forEach(function (t) { f.appendChild(a("div", "item-effect", t)); }), p.requireRealm && t.Inventory && t.Inventory.realmOk) {
            var A = t.Inventory.realmOk(p);
            f.appendChild(a("div", "item-require" + (A ? " met" : ""), (A ? "✓ " : "✕ ") + "Cần " + t.Inventory.realmNeedName(p)));
        }
        var E = a("ul", "market-facts");
        f.appendChild(E);
        var H = a("ul", "market-facts daugia-luot");
        f.appendChild(H);
        var S = a("div", "market-form"), D = a("label", "market-field");
        D.appendChild(a("span", null, "Trả"));
        var N = a("input");
        N.type = "number", N.inputMode = "numeric", N.min = String(u.toiThieu), N.step = "1", N.value = String(u.toiThieu), D.appendChild(N);
        var G = h("+ bước", "secondary daugia-them", function () { var t = n.chiTiet.p, a = i().buocHienTai ? i().buocHienTai(t) : Math.max(1, t.buoc), e = Math.max(Number(N.value) || 0, t.toiThieu - a); N.value = String(Math.min(i().MAX_GIA, e + a)), L(n); });
        D.appendChild(G), S.appendChild(D);
        var M = a("div", "bag-detail-note"), _ = a("div", "bag-detail-actions"), U = h("Trả giá");
        _.appendChild(U), S.appendChild(_), S.appendChild(M), f.appendChild(S), N.addEventListener("input", function () { L(n); }), N.addEventListener("keydown", function (t) { "Enter" === t.key && (t.preventDefault(), U.click()); }), U.addEventListener("click", function () { if (!U.disabled) {
            var i = n.chiTiet.p, a = Math.floor(Number(N.value) || 0);
            U.disabled = !0, n.cmd("daugia.tra", { ma: i.ma, gia: a, requestId: "dg" + ++l + "-" + (1e9 * Math.random() | 0).toString(36) }, function (i) { if (m(n) && n.chiTiet) {
                if ((i = i || { ok: !1, why: "máy chủ không trả lời" }).phien && w(n, i.phien), !i.ok)
                    return M.textContent = i.why || "Không trả được.", t.Audio && t.Audio.play("deny"), void b(n);
                M.textContent = i.toast || "Đã trả giá.", t.Audio && t.Audio.play("coin"), b(n);
            } });
        } }), s.appendChild(f), n.root.appendChild(s), n.chiTiet = { p: u, facts: E, luot: H, input: N, tra: U, them: G, bao: M, gio: null }, I(n), setTimeout(function () { try {
            N.focus({ preventScroll: !0 });
        }
        catch (t) { } }, 0);
    } }(n, c.ma, s); }), n.rows.push({ p: c, gio: C }), s; }(n, c)); }), n.chot.textContent = ""; var f = p.daChot || []; f.length && (n.chot.appendChild(a("div", "daugia-chot-tit", "Vừa chốt")), f.forEach(function (t) { var i = "huy" === t.xong ? "huỷ" : t.dan ? t.dan.ten + " · " + r(t.dan.gia) + " LT" : "không ai trả"; n.chot.appendChild(a("div", "daugia-chot-dong", u(t) + " — " + i)); })), y(n), n.chiTiet && I(n); }
    function T(t, n) { var a = p(t); return a < n.batDau ? "Mở sau " + i().dongHo(n.batDau - a) : a < n.ketThuc ? "Còn " + i().dongHo(n.ketThuc - a) : "Đang chốt…"; }
    function y(t) { (t.rows || []).forEach(function (n) { n.gio.textContent = T(t, n.p); }), t.chiTiet && t.chiTiet.gio && (t.chiTiet.gio.textContent = T(t, t.chiTiet.p), L(t)), t.head.firstChild && (t.head.firstChild.textContent = "Hầu bao " + r(c()) + " LT"); }
    function k(t, n) { var i = t.root && t.root.querySelector(".daugia-detail"); i && i.remove(), t.chiTiet = null, n && document.contains(n) && n.focus({ preventScroll: !0 }); }
    function x(t, n) { for (var i = t.data && t.data.phien || [], a = 0; a < i.length; a++)
        if (i[a].ma === n)
            return i[a]; return null; }
    function w(t, n) { for (var i = t.data && t.data.phien || [], a = 0; a < i.length; a++)
        if (i[a].ma === n.ma)
            return i[a] = n, !0; return !1; }
    function I(t) { var n = t.chiTiet, e = x(t, n.p.ma); if (!e)
        return n.facts.textContent = "", n.facts.appendChild(a("li", null, "Phiên đã chốt.")), n.luot.textContent = "", n.tra.disabled = !0, n.them.disabled = !0, void (n.input.disabled = !0); n.p = e, n.facts.textContent = ""; var o = a("li", "daugia-gio-ct"); n.facts.appendChild(o), n.gio = o, n.facts.appendChild(a("li", null, e.dan ? "Cao nhất: " + r(e.dan.gia) + " LT · " + (e.cuaToi ? "ngươi" : e.dan.ten) : "Khởi điểm: " + r(e.giaKhoi) + " LT")); var d = i().buocHienTai ? i().buocHienTai(e) : e.buoc; n.facts.appendChild(a("li", null, i().chamTran && i().chamTran(e) ? "Đã chạm giá trần — phiên thôi nhận giá" : "Bước giá: " + r(d) + " · tối thiểu " + r(e.toiThieu))), e.canhGioi && n.facts.appendChild(a("li", null, "Cần " + i().tenCanhGioi(e.canhGioi))), n.luot.textContent = "", (e.luotGan || []).slice(0, 4).forEach(function (t) { n.luot.appendChild(a("li", null, r(t.gia) + " · " + t.ten)); }), (Number(n.input.value) || 0) < e.toiThieu && (n.input.value = String(e.toiThieu)), n.input.min = String(e.toiThieu), o.textContent = T(t, e), L(t); }
    function L(n) { var a = n.chiTiet; if (a) {
        var e = a.p, o = Math.floor(Number(a.input.value) || 0), d = i().xetTra(t, e, o, null, p(n));
        a.input.disabled = "mo" !== i().trangThai(e, p(n)), a.them.disabled = a.input.disabled, a.tra.disabled = !d.ok, a.tra.textContent = d.ok ? "Trả · " + r(o) : e.cuaToi ? "Ngươi đang dẫn" : d.why.charAt(0).toUpperCase() + d.why.slice(1);
    } }
    n._mo = [], n.coMoi = function () { var t = f(); return n._mo.some(function (n) { return t.indexOf(n) < 0; }); }, n.coPhien = function (t, i) { n._mo = Array.isArray(t) ? t.filter(function (t) { return "string" == typeof t; }).slice(0, 50) : []; var a = n._ctx; if (i && a && m(a)) {
        var e = i.phien;
        e && "object" == typeof e && "string" == typeof e.ma && a.data && w(a, e) ? ("mo" === e.trangThai && v([e.ma]), b(a)) : C(a);
    } g(); }, n.moTuNut = function () { var i = t.Gateway; i && i.connected && i.ready ? n.open({ name: "Đấu Giá Các" }, { cmd: function (t, n, a) { i.cmd(t, n, a); } }) : t.HUD && t.HUD.setCaption && t.HUD.setCaption("Đấu giá cần nối được máy chủ."); }, n.open = function (i, e) { e = e || {}, t.HUD.openDialog(i && i.name || "Đấu Giá Các", "", { content: function (t, i) { t.classList.add("forge-box"); var o = { box: t, root: i, cmd: e.cmd, data: null, lech: 0, chiTiet: null }; n._ctx = o, o.wrap = a("div", "daugia"), o.head = a("div", "daugia-head"), o.cho = a("div", "daugia-cho"), o.list = a("div", "market-list daugia-list"), o.list.setAttribute("role", "list"), o.chot = a("div", "daugia-chot"), o.wrap.appendChild(o.head), o.wrap.appendChild(o.cho), o.wrap.appendChild(o.list), o.wrap.appendChild(o.chot), t.appendChild(o.wrap), o.list.appendChild(a("div", "market-empty", "Đang tải…")), C(o), o.dem = 0, o.timer = setInterval(function () { if (!m(o))
            return clearInterval(o.timer), void (n._ctx === o && (n._ctx = null)); o.dem += 1e3, o.dem >= 15e3 ? (o.dem = 0, C(o)) : y(o); }, 1e3); } }); };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #470: Chat, Thu, Authorization, textContent
// ============================================================================
!function (t) {
    "use strict";
    var e = t.Utils, n = t.Chat = { open: !1, quickOpen: !1, cur: "map", quickChannel: "map", lastFrom: "" };
    t.Thu = n;
    var i, a, o = {}, c = Object.create(null), r = [], u = Object.create(null), l = Object.create(null), s = [], d = !1, h = Object.create(null);
    try {
        var p = JSON.parse(window.localStorage.getItem("pntt.blocked-users.v1") || "{}");
        p && "object" == typeof p && (h = p);
    }
    catch (t) { }
    function m(t, e) { return String(t || e || "").toLowerCase(); }
    function v(t, e) { return "thien_dao" === String(t || "") || "thiên đạo" === String(e || "").trim().toLowerCase(); }
    function f(t, e) { if (v(t, e))
        return !1; var n = m(t, e); return !(!n || !h[n]); }
    function g() { try {
        window.localStorage.setItem("pntt.blocked-users.v1", JSON.stringify(h));
    }
    catch (t) { } }
    function y(e, n) { var i, a, o = (i = window.PNTT_RUNTIME_CONFIG || {}, "auto" === (a = String(i.serverUrl || "").trim()) && "undefined" != typeof location && "file:" !== location.protocol ? location.origin : /^wss?:\/\//i.test(a) ? a.replace(/^ws/i, "http").replace(/\/+$/, "") : /^https?:\/\//i.test(a) ? a.replace(/\/+$/, "") : ""); if (!o || !window.fetch)
        return Promise.reject(new Error("moderation_offline")); var c = Object.assign({ action: e }, n || {}), r = { "Content-Type": "application/json", Accept: "application/json" }, u = t.Net && t.Net.client && t.Net.client.auth; return (u && u.getSession ? u.getSession() : Promise.resolve(null)).then(function (t) { var e = t && t.data && t.data.session && t.data.session.access_token; return e && (r.Authorization = "Bearer " + e), fetch(o + "/api/moderation/report", { method: "POST", headers: r, body: JSON.stringify(c) }).then(function (t) { return t.json().catch(function () { return {}; }).then(function (e) { if (!t.ok || !e.ok)
        throw new Error(e.error || "moderation_failed"); return e; }); }); }); }
    function k(e) { n.line(e, "sys", { muc: n.cur }), q() && t.HUD && t.HUD.setCaption && t.HUD.setCaption(e); }
    function w() { if (o.chanBtn) {
        var t = Object.keys(h).length;
        o.chanBtn.classList.toggle("hidden", !t), o.chanBtn.textContent = "⊘ " + t, o.chanBtn.title = "Đã chặn " + t + " người — bấm để bỏ chặn", !t && o.chanList && o.chanList.classList.add("hidden");
    } }
    function b() { if (o.chanList) {
        o.chanList.textContent = "";
        var t = Object.keys(h);
        t.length ? t.forEach(function (t) { var e = h[t] || {}, n = document.createElement("div"); n.className = "thu-chan-row"; var i = document.createElement("span"); i.textContent = e.name || e.id || t; var a = document.createElement("button"); a.type = "button", a.className = "chat-line-action", a.textContent = "Bỏ chặn", a.dataset.boChan = t, n.appendChild(i), n.appendChild(a), o.chanList.appendChild(n); }) : o.chanList.classList.add("hidden");
    } }
    function C(t, e, n, i) { return c[t] || (c[t] = { key: t, kind: e, ten: n, note: i || "", dong: [], chuaDoc: 0, moiNhat: 0, viec: null }, r.push(t)), c[t]; }
    function L(t) { return "w:" + String(t || "").toLowerCase(); }
    function x() { return !!a; }
    function q() { return !!(t.SectUI && t.SectUI.dangDocHopThu && t.SectUI.dangDocHopThu()); }
    function N(t) { return "world" === t ? "world" : "party" === t && x() ? "party" : "map"; }
    function S() { var t = n.quickChannel = N(n.quickChannel); o.quickMap && (o.quickMap.classList.toggle("on", "map" === t), o.quickMap.setAttribute("aria-selected", "map" === t ? "true" : "false")), o.quickWorld && (o.quickWorld.classList.toggle("on", "world" === t), o.quickWorld.setAttribute("aria-selected", "world" === t ? "true" : "false")), o.quickParty && (o.quickParty.classList.toggle("hidden", !x()), o.quickParty.classList.toggle("on", "party" === t), o.quickParty.setAttribute("aria-selected", "party" === t ? "true" : "false")), o.quickInput && (o.quickInput.placeholder = "world" === t ? "Nói với toàn thế giới…" : "party" === t ? "Nói với tổ đội…" : "Nói với đồng đạo trong bản đồ…"); }
    !function () { var t = !1; for (var e in h) {
        var n = h[e] || {};
        v(n.id || e, n.name) && (delete h[e], t = !0);
    } t && g(); }(), n.blockUser = function (t, e) { var n = m(t, e); !n || v(t, e) || f(t, e) || (h[n] = { id: String(t || ""), name: String(e || ""), at: Date.now() }, g(), function (t, e) { var n = m(t, e); for (var i in c)
        c[i].dong = c[i].dong.filter(function (t) { return !t.authorId || m(t.authorId, t.whoPlain) !== n; }); s = s.filter(function (t) { return m("", t.who) !== n; }), o.worldLine && o.worldLine.textContent && m("", o.worldLine.textContent.split(":")[0]) === n && (d = !1, o.worldLine.textContent = "", o.worldBanner && o.worldBanner.classList.add("hidden")), j(), Q(), R(), c.clan.chuaDoc = Math.min(c.clan.chuaDoc, c.clan.dong.length), K(), W(); }(t, e), w(), k("Đã chặn " + (e || "người chơi") + ". Bỏ chặn ở nút ⊘ trên đầu khung Thư."), y("block", { targetId: t || "", targetName: e || "" }).catch(function () { k("Không đồng bộ được lệnh chặn với máy chủ. Vui lòng thử lại khi đã nối mạng."); })); }, n.unblockUser = function (t) { var e = h[t]; e && (delete h[t], g(), w(), b(), n.line("Đã bỏ chặn " + (e.name || "người chơi") + ".", "sys", { muc: n.cur }), e.id && y("unblock", { targetId: e.id, targetName: e.name || "" }).catch(function () { })); }, n.reportLine = function (t) { if (t && t.authorId && !t.mine) {
        var e = window.prompt("Lý do báo cáo nội dung phản cảm/lạm dụng (tuỳ chọn):", "Nội dung phản cảm hoặc quấy rối");
        null !== e && y("report", { targetId: t.authorId, targetName: t.whoPlain || t.who, channel: t.muc || "", message: t.text, reason: e.slice(0, 300) }).then(function () { k("Đã gửi báo cáo. Nhà phát triển sẽ xem xét và xử lý trong vòng 24 giờ."); }).catch(function () { k("Chưa gửi được báo cáo. Hãy kiểm tra kết nối và thử lại."); });
    } }, C("map", "map", "Bản Đồ"), C("world", "world", "Thế Giới"), C("party", "party", "Tổ Đội"), C("clan", "clan", "Tông Môn"), C("sys", "sys", "Tin Đến"), n.init = function () { o.root = e.$("#thu"), o.root && (o.rail = e.$("#thu-rail"), o.log = e.$("#thu-log"), o.title = e.$("#thu-title"), o.note = e.$("#thu-note"), o.act = e.$("#thu-act"), o.input = e.$("#thu-input"), o.send = e.$("#thu-send"), o.close = e.$("#thu-close"), o.opener = e.$("#btn-chat"), o.quick = e.$("#quick-chat"), o.quickInput = e.$("#quick-chat-input"), o.quickSend = e.$("#quick-chat-send"), o.quickClose = e.$("#quick-chat-close"), o.quickMap = e.$("#quick-chat-map"), o.quickWorld = e.$("#quick-chat-world"), o.quickParty = e.$("#quick-chat-party"), o.quickOpener = e.$("#btn-chat-compose"), o.partyBtn = e.$("#party-chat"), o.worldBanner = e.$("#world-chat-banner"), o.worldLine = e.$("#world-chat-line"), o.chanBtn = e.$("#thu-chan"), o.chanList = e.$("#thu-chan-list"), o.sectBtn = e.$("#btn-sect"), o.chanBtn && o.chanList && (o.chanBtn.addEventListener("click", function () { var t = o.chanList.classList.contains("hidden"); t && b(), o.chanList.classList.toggle("hidden", !t); }), o.chanList.addEventListener("click", function (t) { var e = t.target && t.target.closest && t.target.closest("[data-bo-chan]"); e && n.unblockUser(e.dataset.boChan); }), w()), o.send.addEventListener("click", function () { P(); }), o.close.addEventListener("click", function () { n.close(); }), o.opener && o.opener.addEventListener("click", function () { n.toggle(); }), o.quickSend && o.quickSend.addEventListener("click", O), o.quickClose && o.quickClose.addEventListener("click", n.quickClose), o.quickMap && o.quickMap.addEventListener("click", function () { n.setQuickChannel("map"); }), o.quickWorld && o.quickWorld.addEventListener("click", function () { n.setQuickChannel("world"); }), o.quickParty && o.quickParty.addEventListener("click", function () { n.setQuickChannel("party"); }), o.partyBtn && o.partyBtn.addEventListener("click", function () { n.open && "party" === n.cur ? n.close() : n.show("party"); }), o.partySay = e.$("#party-say"), o.worldLine && o.worldLine.addEventListener("animationend", H), o.quickOpener && o.quickOpener.addEventListener("click", function () { n.quickToggle(); }), o.rail.addEventListener("click", function (t) { var e = t.target && t.target.closest && t.target.closest("[data-muc]"); e && n.doc(e.dataset.muc); }), o.log.addEventListener("click", function (e) { var i = e.target && e.target.closest && e.target.closest("[data-khao-sat]"); if (i)
        t.KhaoSatUI && t.KhaoSatUI.mo && t.KhaoSatUI.mo(i.dataset.khaoSat);
    else {
        var a = e.target && e.target.closest && e.target.closest("[data-phim]");
        if (a) {
            var o = a._chatLine && a._chatLine.phim, c = t.HoatDongUI;
            o && c && c.xemVideo ? c.xemVideo(o) : o && window.open(o.src, "_blank", "noopener");
        }
        else {
            var r = e.target && e.target.closest && e.target.closest("[data-tuyen]");
            if (r) {
                var l = r._chatLine && r._chatLine.tuyen;
                !l || Date.now() >= (l.het || 0) ? (t.HUD && t.HUD.setCaption && t.HUD.setCaption("Lời mời đã hết hạn."), Q()) : t.Gateway && t.Gateway.partyVaoTuyen && t.Gateway.partyVaoTuyen(l.id) || t.HUD && t.HUD.setCaption && t.HUD.setCaption("Chưa nối được máy chủ.");
            }
            else {
                var s = e.target && e.target.closest && e.target.closest("[data-chat-action]");
                if (s) {
                    var d = s._chatLine;
                    d && ("block" === s.dataset.chatAction ? n.blockUser(d.authorId, d.whoPlain || d.who) : n.reportLine(d));
                }
                else {
                    var h = e.target && e.target.closest && e.target.closest("[data-invite-key][data-viec]");
                    if (h) {
                        var p = u[h.dataset.inviteKey];
                        if (p && p.active && p.expiresAt && Date.now() >= p.expiresAt)
                            return void n.setInvite(p.inviteKind, null, p.id, "expired");
                        var m = p && p.active && p.viec && p.viec[0 | h.dataset.viec];
                        m && m.onChoose && (n.setInvite(p.inviteKind, null, p.id, "answered"), m.onChoose());
                    }
                    else {
                        var v = e.target && e.target.closest && e.target.closest("[data-who]");
                        v && n.whisperTo(v.dataset.who);
                    }
                }
            }
        }
    } }), o.act.addEventListener("click", function (t) { var e = t.target && t.target.closest && t.target.closest("[data-viec]"); if (e) {
        var i = c[n.cur], a = i && i.viec && i.viec[0 | e.dataset.viec];
        a && a.onChoose && a.onChoose();
    } }), o.input.addEventListener("keydown", function (t) { "Enter" === t.key && (t.preventDefault(), P()), "Escape" === t.key && (t.preventDefault(), n.close()), t.stopPropagation(); }), o.quickInput && o.quickInput.addEventListener("keydown", function (t) { "Enter" === t.key && (t.preventDefault(), O()), "Escape" === t.key && (t.preventDefault(), n.quickClose()), t.stopPropagation(); }), window.addEventListener("keydown", function (t) { if (!function (t) { if (!t || !t.tagName)
        return !1; var e = t.tagName.toLowerCase(); return "input" === e || "textarea" === e || t.isContentEditable; }(t.target) && !o.root.classList.contains("hidden"))
        return "Escape" === t.key && n.open ? (t.preventDefault(), t.stopPropagation(), void n.close()) : void (n.open || n.quickOpen || "Enter" !== t.key || t.repeat || (t.preventDefault(), t.stopPropagation(), n.quickShow())); }, !0), j(), Q(), S()); }, n.showPanel = function () { o.root && o.root.classList.remove("hidden"); }, n.hidePanel = function () { o.root && (n.close(), n.quickClose(), o.root.classList.add("hidden")); }, n.toggle = function () { n.open ? n.close() : n.show(); }, n.show = function (t) { o.root && (o.root.classList.remove("hidden"), n.quickClose(), n.open = !0, o.root.classList.add("mo"), document.body.classList.add("chat-open"), o.opener && o.opener.setAttribute && o.opener.setAttribute("aria-expanded", "true"), n.doc(t || n.cur || "map"), T() || o.input.focus()); }, n.close = function () { o.root && (n.open = !1, o.root.classList.remove("mo"), n.quickOpen || document.body.classList.remove("chat-open"), o.opener && o.opener.setAttribute && o.opener.setAttribute("aria-expanded", "false"), o.input.blur()); }, n.quickToggle = function () { n.quickOpen ? n.quickClose() : n.quickShow(); }, n.quickShow = function () { o.quick && (n.close(), n.quickOpen = !0, n.quickChannel = "map", S(), o.quick.classList.remove("hidden"), document.body.classList.add("chat-open"), o.quickOpener && o.quickOpener.setAttribute && o.quickOpener.setAttribute("aria-expanded", "true"), o.quickInput.focus()); }, n.quickClose = function () { n.quickOpen = !1, o.quick && o.quick.classList.add("hidden"), n.open || document.body.classList.remove("chat-open"), o.quickOpener && o.quickOpener.setAttribute && o.quickOpener.setAttribute("aria-expanded", "false"), o.quickInput && o.quickInput.blur(); }, n.setQuickChannel = function (t) { n.quickChannel = N(t), S(), o.quickInput && o.quickInput.focus(); }, n.doc = function (t) { c[t] && "clan" !== c[t].kind && ("party" !== c[t].kind || x()) || (t = "map"), n.cur = t, c[t].chuaDoc = 0, j(), Q(), R(); }, n.whisperTo = function (t) { if (t) {
        var e = C(L(t), "whisper", t);
        e.moiNhat = Date.now(), n.show(e.key);
    } };
    var I = { duel: "Lời Mời Tỉ Thí", trade: "Lời Mời Giao Dịch", party: "Lời Mời Vào Đội", sect: "Lời Mời Vào Tông", lamlang: "Bí Cảnh Tông Môn" };
    function D(t, e, n) { var i = e || n && (n.inviteId || n.id) || "default"; return String(t || "") + ":" + String(i); }
    function E(t, e) { var n = u[t]; n && n.active && (n.active = !1, n.status = function (t) { return "accepted" === t || "declined" === t || "answered" === t ? "Đã trả lời" : "expired" === t ? "Đã hết hạn" : "offline" === t ? "Người mời đã rời mạng" : "duel" === t ? "Không còn khả dụng khi đang tỉ thí" : "full" === t ? "Tổ đội đã đủ người" : "in_dungeon" === t ? "Tổ đội đã vào bí cảnh" : "Lời mời không còn hiệu lực"; }(e), n.viec = []), l[t] && (clearTimeout(l[t]), delete l[t]); }
    function T() { var t = c[n.cur]; return !t || "invite" === t.kind || "sys" === t.kind; }
    function O() { var t = (o.quickInput && o.quickInput.value || "").trim(); t && (o.quickInput.value = "", G(t, n.quickChannel), n.quickClose()); }
    function P() { var t = (o.input.value || "").trim(); if (t) {
        o.input.value = "";
        var e = t.match(/^\/(\S+)\s*([\s\S]*)$/);
        if (e) {
            var i = e[1].toLowerCase(), a = e[2];
            return "n" === i || "w" === i || "nr" === i ? function (t) { var e = (t || "").match(/^(\S+)\s+([\s\S]+)$/); e ? B(e[1], e[2].trim()) : n.line("Cách dùng: /n <đạo hiệu> <lời nhắn>", "sys", { muc: n.cur }); }(a) : "r" === i ? function (t) { var e = (t || "").trim(); n.lastFrom ? e ? B(n.lastFrom, e) : n.whisperTo(n.lastFrom) : n.line("Chưa ai nhắn riêng cho đạo hữu.", "sys", { muc: n.cur }); }(a) : "m" === i || "s" === i ? (n.doc("map"), void ((a = (a || "").trim()) && G(a))) : "d" === i || "p" === i ? void ((a = (a || "").trim()) ? G(a, "party") : x() && n.doc("party")) : void n.line("Không có lệnh /" + i + ". Chỉ có /n, /r, /m, /d.", "sys", { muc: n.cur });
        }
        var r = c[n.cur];
        return r && "map" !== r.kind ? "world" === r.kind ? G(t, "world") : "party" === r.kind ? G(t, "party") : "whisper" === r.kind ? B(r.ten, t) : void 0 : G(t, "map");
    } }
    function G(e, i) { "party" !== i || x() ? ("world" === i || "party" === i ? t.Gateway && t.Gateway.chat && t.Gateway.chat(e, i) : t.Gateway && t.Gateway.chat && t.Gateway.chat(e)) || n.line("Chưa nối được máy chủ — lời chưa gửi đi.", "sys", { muc: "party" === i ? "party" : "map" }) : n.line("Chưa vào tổ đội nào.", "sys", { muc: n.cur }); }
    function B(e, i) { if (e) {
        var a = C(L(e), "whisper", e);
        a.moiNhat = Date.now(), t.Gateway && t.Gateway.whisper && t.Gateway.whisper(e, i) || n.line("Chưa nối được máy chủ — lời chưa gửi đi.", "sys", { muc: a.key });
    }
    else
        n.line("Chưa chọn người nhận.", "sys", { muc: n.cur }); }
    n.setInvite = function (e, i, a, o) { if (e = String(e || "")) {
        if (!i) {
            for (var r = a ? [D(e, a)] : Object.keys(u).filter(function (t) { return 0 === t.indexOf(e + ":") && u[t].active; }), s = 0; s < r.length; s++)
                E(r[s], o);
            return t.HUD && t.HUD.setInvite && t.HUD.setInvite(e, null, a), "sys" === n.cur && Q(), j(), void R();
        }
        var d = D(e, a, i), h = u[d];
        if (h ? c.sys.dong.indexOf(h) < 0 && c.sys.dong.push(h) : (h = { invite: !0, inviteKey: d, inviteKind: e, id: a || i.inviteId || i.id || "default", text: "", who: "", viec: [], active: !0, status: "" }, u[d] = h, c.sys.dong.push(h), n.open && "sys" === n.cur || c.sys.chuaDoc++), h.text = i.text || "", h.who = i.name || "", h.viec = i.viec || [], h.active = !0, h.status = "", h.expiresAt = Number(i.expiresAt) || 0, h.expiresAt && h.expiresAt <= Date.now() && (h.active = !1, h.status = "Đã hết hạn", h.viec = []), l[d] && (clearTimeout(l[d]), delete l[d]), h.active && h.expiresAt) {
            var p = Math.max(0, h.expiresAt - Date.now());
            l[d] = setTimeout(function () { n.setInvite(e, null, a || i.inviteId || i.id, "expired"); }, p), l[d] && l[d].unref && l[d].unref();
        }
        t.HUD && t.HUD.setInvite && t.HUD.setInvite(e, h.active ? i : null, a || h.id), "sys" === n.cur && Q(), j(), R();
    } }, n.enterMap = function (t) { var e = c.map; e.dong = [], e.chuaDoc = 0, e.note = t || "", t && e.dong.push({ text: "Đã vào " + t + ".", kind: "sys" }), j(), Q(), R(); }, n.guiTong = function (e) { (e = String(e || "").trim()) && function (e) { t.Gateway && t.Gateway.sect ? t.Gateway.sectChat && t.Gateway.sectChat(e) || n.line("Chưa nối được máy chủ — lời chưa gửi đi.", "sys", { muc: "clan" }) : n.line("Chưa gia nhập tông môn nào.", "sys", { muc: "clan" }); }(e); }, n.pushSay = function (e, i, a) { if (!f(e, i)) {
        var o = !(!t.Gateway || !e || e !== t.Gateway.selfId);
        n.line(a, "say", { who: i, mine: o, muc: "map", authorId: e }), n.bubble(e, a, o);
    } };
    var A = "pntt.chat-the-gioi.v1";
    n.locTG = { thienDao: !0, nguoi: !0, moiDoi: !0 };
    try {
        var U = JSON.parse(window.localStorage.getItem(A) || "{}");
        U && "object" == typeof U && Object.keys(n.locTG).forEach(function (t) { !1 === U[t] && (n.locTG[t] = !1); });
    }
    catch (t) { }
    n.setLocTG = function (t, e) { if (t in n.locTG) {
        n.locTG[t] = !!e;
        try {
            window.localStorage.setItem(A, JSON.stringify(n.locTG));
        }
        catch (t) { }
        e || (s = s.filter(function (e) { return e.loai !== t; }), d && M && M.loai === t && H());
    } }, n.locTGLabel = function () { var t = n.locTG, e = (t.thienDao ? 1 : 0) + (t.nguoi ? 1 : 0) + (t.moiDoi ? 1 : 0); return 3 === e ? "Bật" : 0 === e ? "Tắt" : "Một phần"; };
    var M = null;
    function $() { if (!d && s.length && o.worldBanner && o.worldLine) {
        var t = s.shift();
        d = !0, M = t, o.worldLine.textContent = t.who + ": " + t.text;
        var e = Math.max(7, Math.min(15, 5 + .05 * t.text.length));
        o.worldLine.style && o.worldLine.style.setProperty && o.worldLine.style.setProperty("--world-chat-duration", e + "s"), o.worldBanner.classList.remove("hidden"), o.worldLine.classList.remove("run"), o.worldLine.offsetWidth, o.worldLine.classList.add("run");
    } }
    function H() { d = !1, M = null, s.length ? $() : (o.worldBanner && o.worldBanner.classList.add("hidden"), o.worldLine && o.worldLine.classList.remove("run")); }
    n.pushWorldSay = function (e, i, a, o) { if (!f(e, i)) {
        var c = !(!t.Gateway || !e || e !== t.Gateway.selfId), r = function (t, e, n) { return v(t, e) ? "thienDao" : n ? "moiDoi" : "nguoi"; }(e, i, o);
        if (c || !1 !== n.locTG[r]) {
            for (n.line(a, "world", { who: i, mine: c, muc: "world", authorId: e, tuyen: o || null }), s.push({ who: String(i || "Ẩn danh"), loai: r, text: String(a || "") + (o && !c ? " · Vào nhóm ở khung Thư" : "") }); s.length > 20;)
                s.shift();
            $();
        }
    } };
    var _ = null;
    function W() { t.SectUI && t.SectUI.hopThuDoi && t.SectUI.hopThuDoi(); }
    function K() { if (o.sectBtn) {
        var t = c.clan.chuaDoc;
        o.sectBtn.dataset.chuaDoc = t > 9 ? "9+" : t > 0 ? String(t) : "", o.sectBtn.classList.toggle("co-tin", t > 0);
    } }
    function j() { if (o.rail) {
        var t, e = (t = { invite: 0, map: 1, world: 2, party: 3, whisper: 4, sys: 5 }, r.map(function (t) { return c[t]; }).filter(function (t) { return "clan" !== t.kind && ("party" !== t.kind || x()); }).sort(function (e, n) { return t[e.kind] !== t[n.kind] ? t[e.kind] - t[n.kind] : "whisper" === e.kind ? n.moiNhat - e.moiNhat : r.indexOf(e.key) - r.indexOf(n.key); }));
        o.rail.textContent = "";
        for (var i = 0; i < e.length; i++) {
            var a = e[i], u = document.createElement("button");
            u.type = "button", u.className = "thu-muc" + (a.key === n.cur ? " on" : "") + " k-" + a.kind, u.dataset.muc = a.key;
            var l = document.createElement("span");
            l.className = "thu-muc-ten", l.textContent = a.ten, u.appendChild(l);
            var s = a.note || V(a);
            if (s) {
                var d = document.createElement("span");
                d.className = "thu-muc-phu", d.textContent = s, u.appendChild(d);
            }
            if (a.chuaDoc > 0) {
                var h = document.createElement("span");
                h.className = "thu-cham", h.textContent = a.chuaDoc > 9 ? "9+" : String(a.chuaDoc), u.appendChild(h);
            }
            o.rail.appendChild(u);
        }
    } }
    function V(t) { var e = t.dong[t.dong.length - 1]; return e ? (e.who ? e.who + ": " : "") + e.text : ""; }
    function F(e) { if (e.khaoSat) {
        var n = t.KhaoSatUI, i = n && n.phieu ? n.phieu(e.khaoSat) : null, a = document.createElement("section");
        a.className = "thu-invite chat-khao-sat" + (i && i.daLam ? " da-dong" : " dang-cho");
        var o = document.createElement("div");
        if (o.className = "thu-invite-tieu-de", o.textContent = e.text, a.appendChild(o), i && i.moTa) {
            var c = document.createElement("div");
            c.className = "thu-invite-noi-dung", c.textContent = i.moTa, a.appendChild(c);
        }
        if (i && i.daLam) {
            var r = document.createElement("div");
            r.className = "thu-invite-trang-thai", r.textContent = n.chuTrangThai ? n.chuTrangThai(i) : "Đã gửi phiếu", a.appendChild(r);
        }
        else {
            var u = document.createElement("div");
            u.className = "thu-invite-actions";
            var l = document.createElement("button");
            l.type = "button", l.className = "thu-viec chinh", l.dataset.khaoSat = e.khaoSat, l.textContent = "Làm khảo sát", u.appendChild(l), a.appendChild(u);
        }
        return a;
    } if (e.phim) {
        var s = document.createElement("button");
        if (s.type = "button", s.className = "chat-line chat-phim", s.dataset.phim = "1", s._chatLine = e, e.phim.bia) {
            var d = document.createElement("img");
            d.className = "chat-phim-bia" + (e.phim.doc ? " doc" : ""), d.src = e.phim.bia, d.alt = "", d.loading = "lazy", s.appendChild(d);
        }
        var h = document.createElement("span");
        return h.className = "chat-phim-nhan", h.textContent = "▶ Xem phim" + (e.phim.dai ? " · " + e.phim.dai : ""), s.appendChild(h), s;
    } var p = document.createElement("div"); if (p.className = "chat-line " + e.kind + (e.mine ? " mine" : "") + (e.vai ? " r-" + e.vai : "") + (e.phe ? " phe-" + e.phe : ""), e.who) {
        var m = document.createElement("b");
        m.className = "chat-who", e.mine || (m.dataset.who = e.whoPlain || e.who, m.title = "Nhắn riêng " + (e.whoPlain || e.who)), m.textContent = e.who, p.appendChild(m), p.appendChild(document.createTextNode(": "));
    } var f = document.createElement("span"); if (f.className = "chat-text", f.textContent = e.text, p.appendChild(f), e.tuyen && !e.mine && Date.now() < (e.tuyen.het || 0)) {
        var g = document.createElement("button");
        g.type = "button", g.className = "chat-tuyen", g.dataset.tuyen = e.tuyen.id, g.textContent = "Vào nhóm", g.title = "Vào tổ đội của " + (e.whoPlain || e.who || "người mời"), g._chatLine = e, p.appendChild(g);
    } if (e.authorId && !e.mine && "sys" !== e.kind && "clan-sys" !== e.kind && !v(e.authorId, e.whoPlain || e.who)) {
        var y = document.createElement("span");
        y.className = "chat-line-actions";
        var k = document.createElement("button");
        k.type = "button", k.className = "chat-line-action", k.dataset.chatAction = "report", k.textContent = "Báo cáo", k.title = "Báo cáo nội dung phản cảm", k._chatLine = e;
        var w = document.createElement("button");
        w.type = "button", w.className = "chat-line-action", w.dataset.chatAction = "block", w.textContent = "Chặn", w.title = "Chặn người chơi và xoá khỏi feed", w._chatLine = e, y.appendChild(k), y.appendChild(w), p.appendChild(y);
    } return p; }
    function Q() { if (o.log) {
        var t = c[n.cur] || c.map;
        o.title.textContent = t.ten, o.note.textContent = t.note || "", o.log.textContent = "";
        for (var e = 0; e < t.dong.length; e++) {
            var i = t.dong[e];
            if (i.invite) {
                var a = document.createElement("section");
                a.className = "thu-invite" + (i.active ? " dang-cho" : " da-dong"), a.setAttribute("aria-label", (I[i.inviteKind] || "Lời mời") + (i.who ? " từ " + i.who : ""));
                var r = document.createElement("div");
                r.className = "thu-invite-tieu-de", r.textContent = (I[i.inviteKind] || "Lời mời") + (i.who ? " · " + i.who : ""), a.appendChild(r);
                var u = document.createElement("div");
                if (u.className = "thu-invite-noi-dung", u.textContent = i.text, a.appendChild(u), i.active && i.viec && i.viec.length) {
                    var l = document.createElement("div");
                    l.className = "thu-invite-actions";
                    for (var s = 0; s < i.viec.length; s++) {
                        var d = document.createElement("button");
                        d.type = "button", d.className = "thu-viec" + (0 === s ? " chinh" : ""), d.dataset.inviteKey = i.inviteKey, d.dataset.viec = String(s), d.textContent = i.viec[s].label, i.viec[s].note && (d.title = i.viec[s].note), l.appendChild(d);
                    }
                    a.appendChild(l);
                }
                else {
                    var h = document.createElement("div");
                    h.className = "thu-invite-trang-thai", h.textContent = i.status || "Đã đóng", a.appendChild(h);
                }
                o.log.appendChild(a);
            }
            else
                o.log.appendChild(F(i));
        }
        o.log.scrollTop = o.log.scrollHeight;
        var p = o.log.lastElementChild, m = p && p.classList.contains("ban-tin") ? p.previousElementSibling : null;
        m && m.classList.contains("chat-phim") && (m = m.previousElementSibling), m && m.classList.contains("ban-tin-tieu") && (o.log.scrollTop += m.getBoundingClientRect().top - o.log.getBoundingClientRect().top), function (t) { o.act.textContent = ""; var e = "invite" === t.kind && t.viec && t.viec.length; if (o.act.classList.toggle("hidden", !e), e)
            for (var n = 0; n < t.viec.length; n++) {
                var i = t.viec[n], a = document.createElement("button");
                a.type = "button", a.className = "thu-viec" + (0 === n ? " chinh" : ""), a.dataset.viec = String(n), a.textContent = i.label, i.note && (a.title = i.note), o.act.appendChild(a);
            } }(t), function (t) { var e = T(); o.input.disabled = e, o.send.disabled = e, "map" === t.kind ? o.input.placeholder = "Nói với đồng đạo quanh đây…" : "world" === t.kind ? o.input.placeholder = "Nói với toàn thế giới…" : "party" === t.kind ? o.input.placeholder = "Nói với tổ đội…" : "whisper" === t.kind ? o.input.placeholder = "Nhắn riêng " + t.ten + "…" : o.input.placeholder = "Mục này chỉ để đọc"; }(t);
    } }
    function R() { if (o.opener) {
        var t = 0;
        for (var e in c)
            "clan" !== c[e].kind && (t += c[e].chuaDoc);
        if (o.opener.dataset.chuaDoc = t > 9 ? "9+" : t > 0 ? String(t) : "", o.opener.classList.toggle("co-tin", t > 0), o.partyBtn) {
            var n = c.party.chuaDoc;
            o.partyBtn.dataset.chuaDoc = n > 9 ? "9+" : n > 0 ? String(n) : "", o.partyBtn.classList.toggle("co-tin", n > 0);
        }
    } }
    function J(t) { return Math.min(9, 3.5 + .06 * t.length); }
    function z() { return "500 8px " + t.Pixel.MAP_FONT; }
    function Y(e, n, i) { for (var a = n || 108, o = i || 3, c = z(), r = [], u = "", l = String(e).split(/\s+/), s = 0; s < l.length; s++) {
        var d = l[s];
        if (d) {
            for (; t.Pixel.textWidth(d, c) > a;) {
                for (var h = d.length - 1; h > 1 && t.Pixel.textWidth(d.slice(0, h), c) > a;)
                    h--;
                u && (r.push(u), u = ""), r.push(d.slice(0, h)), d = d.slice(h);
            }
            var p = u ? u + " " + d : d;
            u && t.Pixel.textWidth(p, c) > a ? (r.push(u), u = d) : u = p;
        }
    } return u && r.push(u), r.length > o && ((r = r.slice(0, o))[o - 1] = r[o - 1].replace(/.{0,2}$/, "…")), r; }
    function X(e, n, i, a) { for (var o = z(), c = t.Pixel, r = 0, u = 0; u < n.dong.length; u++)
        r = Math.max(r, c.textWidth(n.dong[u], o)); var l = r + 8, s = 10 * n.dong.length + 6 - 2, d = i - Math.round(l / 2), h = a - s, p = n.doi ? "#dff5e6" : "#ffffff", m = n.doi ? "#1d5a3a" : "#20242c"; c.blk(e, d, h, l, s, p, m); for (var v = 0; v < 3; v++) {
        var f = 3 - v;
        c.r(e, i - f, h + s + v, 2 * f, 1, p), c.r(e, i - f - 1, h + s + v, 1, 1, m), c.r(e, i + f, h + s + v, 1, 1, m);
    } c.r(e, i - 1, h + s + 3, 2, 1, m); for (var g = 0; g < n.dong.length; g++)
        c.text(e, i, h + 3 + 10 * g + 7, n.dong[g], n.doi ? "#0f2b1b" : "#14181f", null, o, "center"); }
    n.pushParty = function (e) { if (e && !f(e.id, e.name)) {
        var i = !(!t.Gateway || !e.id || e.id !== t.Gateway.selfId);
        n.line(e.text, "party", { who: e.name, mine: i, muc: "party", authorId: e.id }), n.bubble(e.id, e.text, i, !0), i || n.open && "party" === n.cur || function (t, e) { var n = o.partySay; if (n) {
            n.textContent = "";
            var i = document.createElement("b");
            i.textContent = String(t || "Đạo hữu") + ": ", n.appendChild(i), n.appendChild(document.createTextNode(String(e || ""))), n.classList.remove("hidden"), clearTimeout(_), _ = setTimeout(function () { n.classList.add("hidden"); }, 1e3 * Math.min(9, 4 + .06 * String(e || "").length));
        } }(e.name, e.text);
    } }, n.setParty = function (t) { var e = t && t.partyId || null; if (e !== a) {
        var i = c.party;
        void 0 !== a && (i.dong = [], i.chuaDoc = 0), a = e, e || ("party" === n.cur && (n.cur = "map"), clearTimeout(_), o.partySay && o.partySay.classList.add("hidden")), S(), j(), "map" !== n.cur && "party" !== n.cur || Q(), R();
    } }, n.pushWhisper = function (e) { if (!f(e.from, e.fromName)) {
        if (e.mine) {
            var i = C(L(e.toName), "whisper", e.toName);
            return i.moiNhat = Date.now(), void n.line(e.text, "whisper", { who: e.fromName || (a = t.SceneWorld && t.SceneWorld.player, o = a && a.cfg && a.cfg.name, o ? String(o) : t.Auth && t.Auth.username ? String(t.Auth.username) : "Ta"), mine: !0, muc: i.key, authorId: e.from });
        }
        var a, o;
        n.lastFrom = e.fromName;
        var c = C(L(e.fromName), "whisper", e.fromName);
        c.moiNhat = Date.now(), t.Audio.play("whisper"), n.line(e.text, "whisper", { who: e.fromName, muc: c.key, authorId: e.from });
    } }, n.pushWhisperError = function (t, e) { var i = { offline: (e || "Người ấy") + " không có trên máy chủ lúc này.", self: "Không nhắn riêng cho chính mình được.", blocked: (e || "Người ấy") + " đã bị chặn hoặc đã chặn đạo hữu.", empty: "Lời nhắn trống." }; n.line(i[t] || "Lời nhắn chưa gửi được.", "sys", { muc: e ? L(e) : n.cur }); }, n.pushSect = function (e) { var i = function (e) { return !e || f(e.id, e.ten) ? null : e.he ? { text: e.text, kind: "clan-sys", opts: { muc: "clan" } } : { text: e.text, kind: "clan", opts: { who: "[" + (e.chucTen || "") + "] " + (e.ten || ""), whoPlain: e.ten || "", authorId: e.id, mine: !(!t.Gateway || !e.id || e.id !== t.Gateway.selfId), muc: "clan", vai: e.chuc || "", phe: e.phe || "" } }; }(e); i && n.line(i.text, i.kind, i.opts); }, n.pushClan = function (t, e) { n.line(e, "clan", { who: t, muc: "clan" }); }, n.setSect = function (t) { var e = c.clan; if (e) {
        e.note = t ? t.ten + " · " + (t.capTen || "") : "";
        var n = t ? t.id : null, a = void 0 !== i && i !== n;
        i = n, a && (e.dong = [], e.chuaDoc = 0, K(), W());
    } }, n.tongDong = function () { return c.clan.dong; }, n.tongChuaDoc = function () { return c.clan.chuaDoc; }, n.docTong = function () { c.clan.chuaDoc = 0, K(); }, n.line = function (t, e, i) { var a = (i = i || {}).muc || ("say" === e ? "map" : "sys"), o = c[a] || c.sys; if (!i.authorId || !f(i.authorId, i.whoPlain || i.who)) {
        if (function (t, e, n, i) { for (t.dong.push({ text: e, kind: n || "sys", who: i.who || "", whoPlain: i.whoPlain || i.who || "", authorId: i.authorId || "", muc: t.key, vai: i.vai || "", phe: i.phe || "", tuyen: i.tuyen || null, phim: i.phim || null, khaoSat: i.khaoSat || "", mine: !!i.mine }); t.dong.length > 200;) {
            var a = t.dong.findIndex(function (t) { return !t.invite || !t.active; });
            if (a < 0)
                break;
            t.dong.splice(a, 1);
        } }(o, t, e, i), "clan" === o.key)
            return i.mine || q() || o.chuaDoc++, K(), void W();
        n.open && n.cur === o.key || i.mine && "party" === o.kind || o.chuaDoc++, n.cur === o.key && Q(), j(), R();
    } }, n.veDong = F, n.veLai = function () { o.log && Q(); }, n.bubbles = Object.create(null), n.bubble = function (e, i, a, o) { e && i && t.Pixel && t.Pixel.textWidth && (n.bubbles[e] = { dong: Y(i), con: J(i), mine: !!a, doi: !!o }); }, n.bubbleAt = function (e, i, a, o) { e && i && t.Pixel && t.Pixel.textWidth && (n.bubbles[e] = { dong: Y(i, 150, 6), con: Math.min(12, J(i) + 2), at: { x: a, y: o } }); }, n.updateBubbles = function (t) { for (var e in n.bubbles)
        (n.bubbles[e].con -= t) <= 0 && delete n.bubbles[e]; }, n.drawBubbles = function (e, i, a, o) { var c = t.CONFIG, r = t.Gateway && t.Gateway.remotes || {}, u = t.Gateway && t.Gateway.selfId; for (var l in n.bubbles) {
        var s = n.bubbles[l].at;
        if (s)
            X(e, n.bubbles[l], Math.round(s.x - i), Math.round(s.y - a) - c.CHAR_ANCHOR_Y - 3 - 36);
        else {
            var d = u && l === u ? o : r[l];
            if (d && (d === o || d.seen) && !(d !== o && t.Quality && t.Quality.anNguoi && t.Quality.anNguoi(d))) {
                var h = d.x + (d.viewOff ? d.viewOff.x : 0), p = d.y + (d.viewOff ? d.viewOff.y : 0);
                X(e, n.bubbles[l], Math.round(h - i), Math.round(p - a) - c.CHAR_ANCHOR_Y - 3 - 36);
            }
        }
    } };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #471: KhaoSatUI, daLam, tt, className
// ============================================================================
!function (t) {
    "use strict";
    var i = t.KhaoSatUI = {}, e = Object.create(null), a = Object.create(null), n = Object.create(null);
    function o() { return !!(t.Gateway && t.Gateway.connected && t.Gateway.ready && t.Gateway.cmd); }
    function fitsSurveyTransport(id, answers) {
        // Gateway.cmd adds these fields; reserve all 16 digits of its increasing rid counter.
        var wire = JSON.stringify({ id: id, tl: answers, op: "cmd", cmd: "khaosat.gui", rid: Number.MAX_SAFE_INTEGER });
        return new TextEncoder().encode(wire).length <= 32768;
    }
    function r(t, i) { try {
        window.localStorage.setItem("pntt.khao-sat." + t, i);
    }
    catch (t) { } }
    function d(i) { i.daLam = !0, i.tt || (i.tt = "cho"), delete n[i.id], t.Chat && t.Chat.veLai && t.Chat.veLai(); }
    function u(t, i, e) { var a = document.createElement(t); return i && (a.className = i), null != e && (a.textContent = e), a; }
    i.phieu = function (t) { return e[String(t || "")] || null; }, i.nhan = function (i) { var n = String(i && i.id || ""); if (n && Array.isArray(i.cau)) {
        var o = e[n], d = String(i.tt || ""), u = e[n] = { id: n, tieuDe: String(i.tieuDe || "Khảo Sát"), moTa: String(i.moTa || ""), den: Number(i.den) || 0, cau: i.cau, daLam: !!i.daLam || !(!o || !o.daLam), tt: d || o && o.tt || "" };
        u.daLam && !u.tt && (u.tt = "cho");
        var c = u.daLam && ("duyet" === u.tt || "bo" === u.tt) && !function (t, i) { try {
            return window.localStorage.getItem("pntt.khao-sat." + t) === i;
        }
        catch (t) {
            return !1;
        } }(n, u.tt);
        if (a[n] || u.daLam && !c)
            return a[n] && c && r(n, u.tt), void (t.Chat && t.Chat.veLai && t.Chat.veLai());
        a[n] = !0, c && r(n, u.tt), t.Chat && t.Chat.line && t.Chat.line(u.tieuDe, "khao-sat", { muc: "sys", khaoSat: n }), !u.daLam && t.HUD && t.HUD.setCaption && t.HUD.setCaption("Có phiếu khảo sát mới ở Tin Đến.");
    } }, i.chuTrangThai = function (t) { return t && t.daLam ? "duyet" === t.tt ? "Đã duyệt" : "bo" === t.tt ? "Phiếu không được duyệt" : "Đã gửi · Chờ ban quản trị duyệt" : ""; }, i.mo = function (e) { var a = i.phieu(e), r = t.HUD; if (a && r && r.openDialog)
        if (a.daLam)
            r.openDialog(a.tieuDe, i.chuTrangThai(a) + ".", { onTop: !0 });
        else if (a.den && Date.now() >= a.den)
            r.openDialog(a.tieuDe, "Phiếu này đã đóng.", { onTop: !0 });
        else if (o()) {
            var c = n[a.id] || (n[a.id] = {});
            t.Chat && t.Chat.open && t.Chat.close && t.Chat.close(), r.openDialog(a.tieuDe, a.moTa, { onTop: !0, content: function (i) { i.classList.add("ks-box"); var e, n, h, l = [], s = function () { for (var t = 0, i = 0; i < a.cau.length; i++) {
                    var n = a.cau[i], o = c[n.id];
                    "chu" !== n.loai && (("nhieu" === n.loai ? Array.isArray(o) && o.length : Number.isInteger(o)) || t++);
                } h.textContent = t ? "Còn " + t + " câu chọn" : "Đủ rồi, gửi được", e.classList.add("hidden"); }; h = u("span", "ks-tien-do"), e = u("p", "gopy-loi hidden"), a.cau.forEach(function (t, e) { var a = function (t, i, e, a) { var n = u("fieldset", "ks-cau"); n.dataset.cau = t.id, n.appendChild(u("legend", "ks-hoi", i + 1 + ". " + t.hoi)); var o = u("p", "ks-nhac hidden"); if ("mot" === t.loai || "nhieu" === t.loai) {
                    var r = u("div", "ks-chon-hang"), d = [], c = null, h = function () { var i = e[t.id]; d.forEach(function (e, a) { var n = "mot" === t.loai ? i === a : Array.isArray(i) && i.indexOf(a) >= 0; e.classList.toggle("chon", n), e.setAttribute("aria-pressed", n ? "true" : "false"); }), c && c.classList.toggle("hidden", e[t.id] !== t.khac); };
                    t.chon.forEach(function (i, c) { var l = u("button", "ks-chon", i); l.type = "button", l.addEventListener("click", function () { if (o.classList.add("hidden"), "mot" === t.loai)
                        e[t.id] = c;
                    else {
                        var i = Array.isArray(e[t.id]) ? e[t.id].slice() : [], r = i.indexOf(c);
                        if (r >= 0)
                            i.splice(r, 1);
                        else {
                            if (t.toiDa && i.length >= t.toiDa)
                                return o.textContent = "Chỉ chọn tối đa " + t.toiDa + ". Bỏ bớt một ô rồi chọn.", void o.classList.remove("hidden");
                            i.push(c);
                        }
                        e[t.id] = i;
                    } n.classList.remove("ks-thieu"), h(), a(); }), d.push(l), r.appendChild(l); }), n.appendChild(r), "mot" === t.loai && Number.isInteger(t.khac) && ((c = u("input", "tm-input ks-khac hidden")).type = "text", c.maxLength = t.khacToiDa || 60, c.placeholder = "Ghi rõ (không bắt buộc)", c.value = e[t.id + ".khac"] || "", c.addEventListener("input", function () { e[t.id + ".khac"] = c.value; }), n.appendChild(c)), h();
                }
                else if ("diem" === t.loai) {
                    var l = u("div", "ks-diem");
                    l.style.gridTemplateColumns = "repeat(" + Math.max(1, t.den - t.tu + 1) + ", minmax(0, 1fr))";
                    for (var s = [], p = function () { s.forEach(function (i, a) { var n = e[t.id] === t.tu + a; i.classList.toggle("chon", n), i.setAttribute("aria-pressed", n ? "true" : "false"); }); }, v = t.tu; v <= t.den; v++)
                        (function (i) { var o = u("button", "ks-chon", String(i)); o.type = "button", o.addEventListener("click", function () { e[t.id] = i, n.classList.remove("ks-thieu"), p(), a(); }), s.push(o), l.appendChild(o); })(v);
                    n.appendChild(l), p();
                }
                else if ("chu" === t.loai) {
                    var g = t.toiDa || 200, f = u("textarea", "tm-input ks-chu");
                    f.rows = 2, f.maxLength = g, f.placeholder = "Không bắt buộc", f.value = e[t.id] || "";
                    var m = u("span", "ks-dem"), C = function () { var t = f.value.length; m.textContent = t + " / " + g, m.classList.toggle("gopy-dem-day", t >= g); };
                    f.addEventListener("input", function () { f.value.length > g && (f.value = f.value.slice(0, g)), e[t.id] = f.value, C(); }), n.appendChild(f), n.appendChild(m), C();
                } return n.appendChild(o), n; }(t, e, c, function () { s(); }); l.push(a), i.appendChild(a); }), i.appendChild(e); var p = u("div", "gopy-hang"); p.appendChild(h), (n = u("button", "btn-choice gopy-gui", "Gửi phiếu")).type = "button", n.addEventListener("click", function () { var i = function (t, i) { for (var e = 0; e < t.cau.length; e++) {
                    var a = t.cau[e], n = i[a.id];
                    if (("mot" === a.loai || "diem" === a.loai) && !Number.isInteger(n))
                        return e;
                    if (!("nhieu" !== a.loai || Array.isArray(n) && n.length))
                        return e;
                } return -1; }(a, c); if (i >= 0)
                    return l[i].classList.add("ks-thieu"), l[i].scrollIntoView && l[i].scrollIntoView({ block: "center", behavior: "smooth" }), e.textContent = "Còn câu " + (i + 1) + " chưa trả lời.", void e.classList.remove("hidden"); if (!o())
                    return e.textContent = "Mất nối máy chủ. Bài làm vẫn giữ, lát nữa gửi lại.", void e.classList.remove("hidden"); var u = {}; a.cau.forEach(function (t) { var i = c[t.id]; "chu" === t.loai ? "string" == typeof i && i.trim() && (u[t.id] = i.trim()) : null != i && (u[t.id] = i); var e = c[t.id + ".khac"]; "mot" === t.loai && i === t.khac && "string" == typeof e && e.trim() && (u[t.id + ".khac"] = e.trim()); }); var answers = JSON.stringify(u); if (!fitsSurveyTransport(a.id, answers))
                    return e.textContent = "Bài làm quá dài để gửi. Hãy rút ngắn câu trả lời rồi gửi lại; bài làm vẫn được giữ.", void e.classList.remove("hidden"); n.disabled = !0, n.textContent = "Đang gửi…", t.Gateway.cmd("khaosat.gui", { id: a.id, tl: answers }, function (t) { if (t && t.ok)
                    return d(a), void r.openDialog(a.tieuDe, "Đã gửi phiếu. Ban quản trị sẽ xem xét câu trả lời. Đa tạ đạo hữu!", { onTop: !0 }); if (t && t.daLam)
                    return d(a), void r.openDialog(a.tieuDe, t.why || "Đạo hữu đã gửi phiếu này rồi.", { onTop: !0 }); n.disabled = !1, n.textContent = "Gửi phiếu", e.textContent = t && t.why || "Chưa gửi được, thử lại sau.", e.classList.remove("hidden"); for (var i = -1, o = 0; t && t.cau && o < a.cau.length; o++)
                    a.cau[o].id === t.cau && (i = o); i >= 0 && (l[i].classList.add("ks-thieu"), l[i].scrollIntoView && l[i].scrollIntoView({ block: "center" })); }); }), p.appendChild(n), i.appendChild(p), s(); } });
        }
        else
            r.openDialog(a.tieuDe, "Cần nối được máy chủ mới gửi phiếu được. Thử lại sau nhé.", { onTop: !0 }); };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #472: NpcChatter, say, update
// ============================================================================
!function (n) {
    "use strict";
    var t = n.NpcChatter = {}, r = 8 + 10 * Math.random(), a = null, e = Object.create(null), i = null;
    function u(t) { var r = n.NPC_DAO_LY && n.NPC_DAO_LY[t]; return r && r.length ? r : null; }
    t.say = function (t) { if (!t || !n.Chat || !n.Chat.bubbleAt)
        return !1; var i = function (n) { var t = u(n); if (!t)
        return null; var r = Math.floor(Math.random() * t.length); return t.length > 1 && r === e[n] && (r = (r + 1) % t.length), e[n] = r, t[r]; }(t.id); return !!i && (n.Chat.bubbleAt("npc:" + t.id, i, t.x, t.y), a = t.id, r = 25 + 20 * Math.random(), !0); }, t.update = function (e, l) { var h = n.SceneWorld, o = h && h.map; if (o && l) {
        var f = o.data && o.data.id;
        if (f !== i && (i = f, r = 8 + 10 * Math.random(), a = null), !(h.transitioning || function () { var t = n.Chat && n.Chat.bubbles; if (!t)
            return !1; for (var r in t)
            if (0 === r.indexOf("npc:"))
                return !0; return !1; }() || (r -= e) > 0)) {
            for (var d = o.props || [], c = [], v = 0; v < d.length; v++) {
                var b = d[v];
                if ("npc" === b.type && u(b.id) && b.id !== a) {
                    var p = b.x - l.x, g = b.y - l.y;
                    p * p + g * g <= 176400 && c.push(b);
                }
            }
            c.length ? t.say(c[Math.floor(Math.random() * c.length)]) : r = 4;
        }
    } };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #473: DaiHoiUI, init, root, phase
// ============================================================================
!function (t) {
    "use strict";
    var n = t.Utils, a = t.DaiHoiUI = { open: !1, state: null, moiXem: null }, e = {}, i = 0, o = !1, d = 4e3, h = 0, r = 0, c = { CHUA_MO: "Chưa mở sổ", DANG_KY: "Đang nhận ghi danh", PHONG_CHO: "Sắp khai hội", DANG_DAU: "Đang thi đấu" }, l = { GHI_DANH: "Đã ghi danh", CHO: "Đang ở phòng chờ", DANG_DAU: "Đang thi đấu", BI_LOAI: "Đã bị loại", VO_DICH: "VÔ ĐỊCH" };
    a.init = function () { e.root = n.$("#daihoi"), e.root && (e.phase = n.$("#dh-phase"), e.clock = n.$("#dh-clock"), e.info = n.$("#dh-info"), e.msg = n.$("#dh-msg"), e.act = n.$("#dh-act"), e.close = n.$("#dh-close"), e.tabs = n.$("#dh-tabs"), e.sec = { ky: n.$("#dh-tab-ky"), kq: n.$("#dh-tab-kq"), diem: n.$("#dh-tab-diem") }, e.kq = n.$("#dh-kq"), e.diem = n.$("#dh-diem"), e.tabs && e.tabs.querySelectorAll && Array.prototype.forEach.call(e.tabs.querySelectorAll("button"), function (t) { t.addEventListener("click", function () { a.chonTab(t.dataset.tab); }); }), e.toast = n.$("#dh-toast"), e.toast && (e.toastCard = n.$("#dh-toast-card"), e.toastPill = n.$("#dh-toast-pill"), e.toastPillClock = n.$("#dh-toast-pill-clock"), e.toastSub = n.$("#dh-toast-sub"), e.toastLabel = n.$("#dh-toast-label"), e.toastClock = n.$("#dh-toast-clock"), e.toastMsg = n.$("#dh-toast-msg"), e.toastAct = n.$("#dh-toast-act"), n.$("#dh-toast-min").addEventListener("click", function () { _(!0); }), e.toastPill.addEventListener("click", function () { _(!1); }), n.$("#dh-toast-more").addEventListener("click", function () { a.show(); }), e.toastAct.addEventListener("click", function () { var n = e.toastAct.dataset.act; if ("nhanh" !== n)
        if ("dsXem" !== n)
            n && t.Gateway && t.Gateway.daiHoi(n);
        else {
            var i = a.moiXem && a.moiXem.tran || [];
            1 === i.length ? a.xemTran(i[0].id) : a.moDsXem();
        }
    else
        t.BangNhanhUI && t.BangNhanhUI.show(a.state && a.state.bang); }), window.addEventListener("resize", function () { x.key = "", a.updateToast(); })), e.close.addEventListener("click", function () { a.hide(); }), e.hd = n.$("#dh-hd"), e.hd && (t.DaiHoiHuongDan && t.DaiHoiHuongDan.TEN || e.hd.classList.add("hidden"), e.hd.addEventListener("click", function () { a.xemHuongDan(); })), e.act.addEventListener("click", function () { var n = e.act.dataset.act; if (n && t.Gateway && !(Date.now() - h < 1200)) {
        if ("huy" === n && !(r && Date.now() - r < d))
            return r = Date.now(), e.act.textContent = "Bấm lần nữa để rút tên", void setTimeout(function () { r && Date.now() - r >= d && "huy" === e.act.dataset.act && (r = 0, e.act.textContent = "Rút tên khỏi sổ"); }, 4050);
        r = 0, t.Gateway.daiHoi(n);
    } }), e.root.addEventListener("click", function (t) { t.target === e.root && a.hide(); })); }, a.show = function (n) { e.root && (a.open = !0, a.chapSu = !(!n || !n.chapSu), e.root.classList.remove("hidden"), e.toast && e.toast.classList.add("hidden"), t.Gateway && t.Gateway.daiHoi("xem"), O = null, X = "", a.chonTab(n && n.tab)); }, a.hide = function () { e.root && (a.open = !1, e.root.classList.add("hidden"), x.key = "", a.updateToast()); }, a.toggle = function () { a.open ? a.hide() : a.show(); }, a.xemHuongDan = function () { var n = t.DaiHoiHuongDan, e = t.HoatCanh; if (!n || !n.chieu || !e)
        return !1; if (a.dangXem() || H(A()))
        return t.HUD && t.HUD.toast && t.HUD.toast("Đang trong trận — xong trận rồi hãy xem hướng dẫn.", "info"), !1; var i = a.open, o = I, d = a.chapSu; return i && a.hide(), n.chieu() ? (e.sauKhi(function () { !i || "xong" !== n.lyDo && "thoat" !== n.lyDo || H(A()) || a.show({ tab: o, chapSu: d }); }), !0) : (i && a.show({ tab: o, chapSu: d }), !1); }, a.apply = function (t) { if (t && t.chiXem)
        return a.state && (a.state.xem = t.xem || null), void (T.key = ""); a.state = t, t && t.lich && !o && (i = t.lich.bayGio - Date.now(), o = !0), E(), x.key = "", a.updateToast(); };
    var u = { el: null, text: "" };
    a.demNguocText = function () { return u.text; };
    var s = { el: null, key: "" }, g = { el: null, key: "" };
    function m(t) { return 0 === t ? 1 : 0; }
    var v = [{ mau: "#4aa8ff", thanh: "#2f8cff", thanhSang: "#a9d8ff", khung: "#081a36", coVien: "#0d2c66" }, { mau: "#ff5a4a", thanh: "#ff3a2c", thanhSang: "#ffb0a6", khung: "#380a06", coVien: "#6a0f08" }];
    function p(n) { var a = t.TamLo && t.TamLo.DOI, e = m(n); return a && a[e] || v[e]; }
    function f(t) { var n, e = a.state, i = e && e.doi; if (!i || 0 !== i.ben && 1 !== i.ben || "dai_hoi_doi" !== A() || !i.minh)
        return -1; for (n = 0; n < i.minh.length; n++)
        if (i.minh[n].id === t)
            return i.ben; if (i.dich)
        for (n = 0; n < i.dich.length; n++)
            if (i.dich[n].id === t)
                return 1 - i.ben; return -1; }
    a.benCua = f;
    var b = [0, 1].map(function (t) { var n = p(t); return { mau: n.thanh, vien: n.coVien, sang: n.thanhSang, to: !0 }; });
    function y(t, n, a) { var e = p(t); return { doiThu: !n, doSat: !1, coDich: !n, bar: !0, barW: 24, barH: 3, frame: e.khung, barNen: "#1d1719", barMau: e.thanh, barSang: e.thanhSang, nameColor: a ? "#9aa3ad" : e.mau, co: b[t] }; }
    a.tagStyle = function (t) { var n = t ? f(t.id) : -1; return n < 0 ? null : y(n, n === a.state.doi.ben, t.downed); }, a.tagCuaMinh = function (t) { var n = a.state, e = n && n.doi; return !e || 0 !== e.ben && 1 !== e.ben || "dai_hoi_doi" !== A() ? null : y(e.ben, !0, t && t.downed); }, a.drawGround = function (n, e, i) { var o = a.state, d = o && o.doi; if (d && (0 === d.ben || 1 === d.ben) && "dai_hoi_doi" === A() && t.TamLoVe) {
        var h, r = t.Gateway, c = t.SceneWorld && t.SceneWorld.player;
        if (r && r.remotes)
            for (h in r.remotes) {
                var l = r.remotes[h], u = l && !l.downed ? f(h) : -1;
                u >= 0 && s(l.x, l.y, u, !1);
            }
        c && !c.downed && s(c.x, c.y, d.ben, !0);
    } function s(a, o, d, h) { var r = t.TamLoVe.pal(m(d)), c = Math.round(a - e), l = Math.round(o - i - 1); n.save(), n.lineWidth = h ? 2 : 1.5, n.strokeStyle = r.glow + (h ? "0.95)" : "0.8)"), n.fillStyle = r.glow + (h ? "0.22)" : "0.14)"), n.beginPath(), n.ellipse(c, l, h ? 14 : 12, h ? 5.5 : 4.8, 0, 0, 2 * Math.PI), n.fill(), n.stroke(), n.restore(); } }, a.dangXem = function () { var t = a.state; return !(!t || !t.xem) && H(A()); }, a.xemTran = function (n) { n && t.Gateway && t.Gateway.daiHoi && t.Gateway.daiHoi("xem_tran", n); }, a.onMoiXem = function (t) { a.moiXem = t && t.tran ? t : null, a.moiXem && (a.moiXem.luc = Date.now()), x.key = "", a.updateToast(), C.el && !C.el.classList.contains("hidden") && D(); };
    var C = { el: null, than: null };
    function D() { var t = C.than; if (t) {
        t.innerHTML = "";
        var n = function (t, n, a) { var e = document.createElement(t); return n && (e.className = n), void 0 !== a && (e.textContent = a), e; }, e = n("header", "tmc-dau"), i = n("div", "tmc-dau-trai");
        i.appendChild(n("h2", null, "Đại Hội Tu Tiên")), i.appendChild(n("small", null, "Xem trận")), e.appendChild(i), t.appendChild(e);
        var o = n("div", "tmc-than");
        t.appendChild(o);
        var d = a.moiXem && a.moiXem.tran || [];
        if (d.length) {
            var h = n("div", "tmc-ds");
            d.forEach(function (t) { var e = n("div", "tmc-dong hai ba"); e.appendChild(n("span", "tmc-dong-ten", (t.a || "?") + " — " + (t.b || "?"))), e.appendChild(n("span", "tmc-dong-so", t.vong + " · " + t.bang)); var i = n("button", "tmc-xem", "Xem"); i.type = "button", i.addEventListener("click", function () { a.dongDsXem(), a.xemTran(t.id); }), e.appendChild(i), h.appendChild(e); }), o.appendChild(h);
        }
        else
            o.appendChild(n("p", "tm-trong", "Không còn trận nào đang đấu."));
        var r = n("button", "tmc-nut dong", "Lui Bước");
        r.type = "button", r.addEventListener("click", function () { a.dongDsXem(); }), t.appendChild(r);
    } }
    a.moDsXem = function () { if (!C.el) {
        var t = C.el = document.createElement("div");
        t.className = "overlay hidden", t.id = "dh-ds-xem", t.setAttribute("role", "dialog"), t.setAttribute("aria-modal", "true"), t.setAttribute("aria-label", "Đại Hội — Xem Trận"), C.than = document.createElement("div"), C.than.className = "scroll-panel narrow tmc-panel", t.appendChild(C.than), t.addEventListener("click", function (n) { n.target === t && a.dongDsXem(); }), document.body.appendChild(t);
    } C.el.classList.remove("hidden"), D(); }, a.dongDsXem = function () { C.el && C.el.classList.add("hidden"); };
    var k = { "Chung kết": 3, "Bán kết": 2, "Tứ kết": 1 }, T = { el: null, key: "" };
    a.update = function () { !function () { var t = a.state, n = t && t.tranDemNguoc > 0 ? t.tranDemNguoc : 0; !n && a.dangXem() && t.xem.demNguoc > 0 && (n = t.xem.demNguoc), n && (u.moc = n); var e = ""; if (u.moc) {
        var i = u.moc - w();
        i > 0 ? e = String(Math.ceil(i / 1e3)) : i > -900 ? e = "Khai Chiến!" : u.moc = 0;
    } e !== u.text && (u.text = e, u.el || (u.el = document.createElement("div"), u.el.id = "dh-dem-nguoc", u.el.setAttribute("aria-live", "assertive"), document.body.appendChild(u.el)), u.el.textContent = e, u.el.classList.toggle("hidden", !e), u.el.classList.toggle("go", e.length > 1), u.el.classList.remove("pop"), u.el.offsetWidth, e && u.el.classList.add("pop")); }(), function () { var n = a.state, e = !!(n && n.tranHet > 0 && H(A())), i = t.Gateway && t.Gateway.duel, o = !(!(i && i.endsAt > 0) || i.tournament), d = e || o; if (!s.el) {
        if (!d)
            return;
        s.el = document.createElement("div"), s.el.id = "dh-sat", s.el.innerHTML = '<span class="dh-sat-so me"></span><div class="dh-sat-thanh"><i></i></div><span class="dh-sat-so foe"></span><span class="dh-sat-gio"></span>', document.body.appendChild(s.el), s.me = s.el.querySelector(".me"), s.foe = s.el.querySelector(".foe"), s.fill = s.el.querySelector("i"), s.gio = s.el.querySelector(".dh-sat-gio");
    } if (s.el.classList.toggle("hidden", !d), d) {
        var h = e ? n.satMinh || 0 : i.damage || 0, r = e ? n.satDoiThu || 0 : i.foeDamage || 0, c = e ? n.tranHet : i.endsAt, l = Math.max(0, Math.ceil((c - w()) / 1e3)), u = h + "|" + r + "|" + l;
        if (u !== s.key) {
            s.key = u;
            var g = h + r;
            s.fill.style.width = (g ? h / g * 100 : 50).toFixed(1) + "%", s.me.textContent = h, s.foe.textContent = r, s.gio.textContent = Math.floor(l / 60) + ":" + String(l % 60).padStart(2, "0"), s.el.classList.toggle("urgent", l <= 15);
        }
    }
    else
        s.key = ""; }(), function () { var n = a.state, e = n && n.doi, i = n && ("BI_LOAI" === n.trangThai || "VO_DICH" === n.trangThai), o = !(!(e && e.minh && G[A()]) || i && !e.tc); if (!g.el) {
        if (!o)
            return;
        g.el = document.createElement("div"), g.el.id = "dh-doi", document.body.appendChild(g.el), g.el.addEventListener("click", function (n) { var a = n.target.closest && n.target.closest("button[data-tc]"); a && !a.disabled && t.Gateway && t.Gateway.daiHoi && (a.disabled = !0, t.Gateway.daiHoi("to_cao", a.getAttribute("data-tc"))); });
    } if (g.el.classList.toggle("hidden", !o), o) {
        var d = JSON.stringify([e.ten, e.minh, e.dichTen, e.dich, e.tc, e.ben]);
        if (d !== g.key) {
            g.key = d, g.el.textContent = "";
            var h = function (n, a, i) { var o = document.createElement("div"); o.className = "dh-doi-hang " + n; var d = document.createElement("b"); d.textContent = a, o.appendChild(d); var h = t.Gateway && t.Gateway.selfId; i.forEach(function (t) { var a = document.createElement("span"); if (a.textContent = t.ten, t.guc && (a.className = "guc"), o.appendChild(a), "me" === n.split(" ")[0] && e.tc && t.id !== h) {
                var i = (e.tc.da || []).indexOf(t.id) >= 0, d = document.createElement("button");
                d.type = "button", d.className = "dh-tc", d.textContent = i ? "đã tố" : "Tố AFK", d.title = i ? "Đã gửi tố cáo người này ở trận này" : "Tố cáo " + t.ten + " đứng im không đánh", d.disabled = i, d.setAttribute("data-tc", t.id), o.appendChild(d);
            } }), g.el.appendChild(o); }, r = 0 === e.ben || 1 === e.ben ? e.ben : -1;
            h("me" + (r >= 0 ? " ben" + r : ""), (r >= 0 ? "● " : "") + e.ten, e.minh), e.dich && h("foe" + (r >= 0 ? " ben" + (1 - r) : ""), (r >= 0 ? "● " : "") + (e.dichTen || "?"), e.dich);
        }
    }
    else
        g.key = ""; }(), function () { var n = a.dangXem(); if (!T.el) {
        if (!n)
            return;
        var e = T.el = document.createElement("div");
        e.id = "dh-xem", e.innerHTML = '<div class="dh-xem-hd"><span class="dh-xem-tag">ĐANG XEM</span><span class="dh-xem-vong"></span><span class="dh-xem-gio"></span><button type="button" class="dh-xem-roi">Thôi Xem</button></div><div class="dh-xem-doi"><div class="dh-xem-ben a"><span class="dh-xem-ten"></span><div class="dh-xem-mau"><i></i></div></div><div class="dh-xem-vs"></div><div class="dh-xem-ben b"><span class="dh-xem-ten"></span><div class="dh-xem-mau"><i></i></div></div></div>', document.body.appendChild(e), T.vong = e.querySelector(".dh-xem-vong"), T.gio = e.querySelector(".dh-xem-gio"), T.vs = e.querySelector(".dh-xem-vs"), T.a = e.querySelector(".dh-xem-ben.a"), T.b = e.querySelector(".dh-xem-ben.b"), e.querySelector(".dh-xem-roi").addEventListener("click", function () { t.Gateway && t.Gateway.daiHoi("roi"); }), ["pointerdown", "mousedown", "touchstart"].forEach(function (t) { e.addEventListener(t, function (t) { t.stopPropagation(); }, { passive: !0 }); });
    } if (T.el.classList.toggle("hidden", !n), n) {
        var i = a.state.xem, o = w(), d = "", h = !1;
        if (i.veLuc > 0)
            d = "Về sau " + Math.max(0, Math.ceil((i.veLuc - o) / 1e3)) + "s";
        else if ("DANG_DAU" === i.tt && i.het > 0) {
            var r = Math.max(0, Math.ceil((i.het - o) / 1e3));
            d = Math.floor(r / 60) + ":" + String(r % 60).padStart(2, "0"), h = r <= 15;
        }
        else
            "DEM_NGUOC" === i.tt ? d = "Sắp khai chiến" : "CHO_VAO" === i.tt && (d = "Chờ vào đài");
        var c = [i.tran, i.tt, i.thang, d, i.a.hp, i.b.hp, i.a.sat, i.b.sat].join("|");
        c !== T.key && (T.key = c, T.el.classList.toggle("urgent", h), T.vong.textContent = i.vong + " · " + i.bang, T.gio.textContent = d, T.vs.textContent = i.a.sat + " – " + i.b.sat, T.vs.title = "Sát thương đã gây", [[T.a, i.a], [T.b, i.b]].forEach(function (t) { var n = t[0], a = t[1]; n.querySelector(".dh-xem-ten").textContent = a.ten || "?", n.querySelector("i").style.width = (null == a.hp ? 100 : a.hp) + "%", n.classList.toggle("thang", !!i.thang && i.thang === a.id), n.classList.toggle("thua", !!i.thang && i.thang !== a.id); }));
    }
    else
        T.key = ""; }(), a.open && E(); var n = Date.now(); n - x.ve >= 250 && (x.ve = n, a.updateToast()); };
    var x = { suat: null, thuGon: !1, ve: 0, key: "" }, L = "pntt.daiHoiToastMin";
    function w() { return t.Gateway && t.Gateway.gioMayChu && t.Gateway.gioMayChu() || N(); }
    function _(t) { x.thuGon = !!t; try {
        t && x.suat ? window.localStorage.setItem(L, x.suat) : window.localStorage.removeItem(L);
    }
    catch (t) { } x.key = "", a.updateToast(); }
    var G = { dai_hoi_cho: 1, dai_hoi_dau: 1, dai_hoi_doi: 1 };
    function H(t) { return "dai_hoi_dau" === t || "dai_hoi_doi" === t; }
    function A() { var n = t.SceneWorld && t.SceneWorld.map; return n && n.data && n.data.id || ""; }
    function N() { return Date.now() + i; }
    function S(n) { var a = t.Tournament, e = t.Quest && t.Quest.flags; return a && a.TREO_PHAT && a.camTreo && e ? a.camTreo(e, null == n ? N() : n) : null; }
    function M(t) { t > 0 || (t = 0); var n = Math.ceil(t / 1e3), a = Math.floor(n / 3600), e = Math.floor(n / 60) % 60, i = n % 60, o = function (t) { return (t < 10 ? "0" : "") + t; }; return a > 0 ? a + ":" + o(e) + ":" + o(i) : e + ":" + o(i); }
    function E() { if (e.root && !e.root.classList.contains("hidden")) {
        "kq" === I && e.kq ? function () { var n = a.state, i = t.Tournament, o = (i && i.THU_TU_BANG ? i.THU_TU_BANG : ["luyen_khi", "truc_co"]).map(function (t) { var a, e = function (t, n) { var a = t && t.nhanhDau && t.nhanhDau[n]; if (a && a.soNguoi)
            return { b: a, truoc: !1 }; var e = t && t.nhanhDauTruoc && t.nhanhDauTruoc[n]; return e && e.soNguoi ? { b: e, truoc: !0 } : { b: a || null, truoc: !1 }; }(n, t), o = e.b, d = i && i.BANG && i.BANG[t] && i.BANG[t].ten || t, h = !1; return n ? o && o.voDich ? (a = "Vô địch: " + o.voDich, h = !0) : a = o && o.vong && !o.xong ? "Đang đấu · vòng " + o.vong + " · " + o.soNguoi + " đạo hữu" : o && o.soNguoi ? o.soNguoi + " đạo hữu ghi danh" : "Chưa có ai ghi danh." : a = "Chưa nối được máy chủ.", { id: t, ten: d, truoc: e.truoc, dong: a, vd: h }; }), d = ""; n && n.daGhiDanh && (d = "Đạo hữu: " + (l[n.trangThai] || n.trangThai) + " · đã thắng " + (n.thangMayVong || 0) + " vòng."); var h = JSON.stringify([d, o]); h !== B.kq && (B.kq = h, e.kq.innerHTML = "", d && e.kq.appendChild(q("p", "dh-tom", d)), o.forEach(function (n) { var i = q("div", "dh-kq-the"); i.appendChild(q("h3", null, "Bảng " + n.ten)), i.appendChild(q("span", "dh-kq-ky" + (n.truoc ? " truoc" : ""), n.truoc ? "Kỳ trước" : "Kỳ này")), i.appendChild(q("div", "dh-kq-dong" + (n.vd ? " vd" : ""), n.dong)); var o = q("button", "btn-sub dh-kq-xem", "Xem bảng nhánh"); o.type = "button", o.disabled = !t.BangNhanhUI, o.addEventListener("click", function () { a.hide(), t.BangNhanhUI && t.BangNhanhUI.show(n.id); }), i.appendChild(o), e.kq.appendChild(i); })); }() : "diem" === I && e.diem && function () { var n = t.Tournament; if (n && n.QUAY_DOI) {
            var i = function () { var n = t.Tournament, a = n && n.diemCua ? n.diemCua(t) : 0; return O && O.goc === a ? O.val : (O = null, a); }(), o = function (a) { return n.lyDoChanDoi ? n.lyDoChanDoi(t, a) : ""; }, d = [i, a.chapSu ? 1 : 0, X, n.QUAY_DOI.map(function (t) { return o(t.id); }).join(",")].join("|");
            if (d !== B.diem) {
                B.diem = d, e.diem.innerHTML = "";
                var h = q("p", "dh-tom");
                h.appendChild(document.createTextNode("Đang có ")), h.appendChild(q("b", null, i + " " + n.DIEM_TEN)), h.appendChild(document.createTextNode(" · thắng 1 trận = " + (n.DIEM_MOI_TRAN || 1) + " điểm.")), e.diem.appendChild(h);
                var r = q("div", "dh-quay");
                n.QUAY_DOI.forEach(function (n) { var e = t.ITEMS && t.ITEMS[n.id] || { name: n.id }, d = !!e.slot, h = o(n.id), c = Math.min(d ? 1 : 99, Math.floor(i / n.gia)), l = q("div", "dh-mon"), u = q("canvas"); if (u.width = u.height = 16, t.drawItemIcon) {
                    var s = e.icon || n.id;
                    t.drawItemIcon(u.getContext("2d"), s, 0, 0, 16), t.sharpenItemIcon && t.sharpenItemIcon(u, s);
                } l.appendChild(u); var g = q("div", "dh-mon-ten"); g.appendChild(q("b", null, e.name + (n.khoa ? " (khoá)" : ""))), g.appendChild(q("small", null, n.gia + " điểm" + (n.khoa ? " · không giao dịch" + (d ? "" : ", " + (0 === n.id.indexOf("manh_") ? "vẫn ghép chung mảnh thường" : "vẫn dùng chung món thường")) : "") + (h ? " · " + h : ""))), l.appendChild(g); var m = q("button", "btn-sub", "Đổi"); if (m.type = "button", m.disabled = c < 1 || !a.chapSu || !!h, m.addEventListener("click", function () { V(n.id, 1); }), l.appendChild(m), c > 1) {
                    var v = q("button", "btn-sub", "x" + c);
                    v.type = "button", v.title = "Đổi hết: " + c * n.gia + " điểm", v.disabled = !a.chapSu, v.addEventListener("click", function () { V(n.id, c); }), l.appendChild(v);
                } r.appendChild(l); }), e.diem.appendChild(r), X && e.diem.appendChild(q("p", "dh-msg dh-tab-loi", X)), a.chapSu || e.diem.appendChild(q("p", "dh-ghi", "Chỉ đổi được khi đứng cạnh Chấp Sự Đại Hội."));
            }
        } }();
        var n = a.state;
        if (!n || !n.lich)
            return e.phase.textContent = "Chưa nối được máy chủ", e.clock.textContent = "--:--", e.info.textContent = "", e.msg.textContent = "", void U(null, "Đóng", !0);
        var i, o, h = n.lich, u = N();
        e.phase.textContent = c[h.giaiDoan] || h.giaiDoan, "CHUA_MO" === h.giaiDoan ? (i = h.moDangKyLuc, o = "nữa mở sổ ghi danh") : "DANG_KY" === h.giaiDoan ? (i = h.moPhongChoLuc, o = "nữa chốt sổ và tự vào phòng chờ") : "PHONG_CHO" === h.giaiDoan ? (i = h.batDauLuc, o = "nữa khai hội") : (i = h.ketThucLuc, o = "nữa tan hội"), e.clock.textContent = M(i - u), e.clock.title = o;
        var s = t.Tournament, g = !!(s && s.coBangTrucCo && s.coBangTrucCo(h)), m = ["Còn " + M(i - u) + " " + o + "."];
        if (g && n.soNguoiBang ? m.push("Đã ghi danh: bảng Luyện Khí " + (n.soNguoiBang.luyen_khi || 0) + " / " + n.toiDa + " · bảng Trúc Cơ " + (n.soNguoiBang.truc_co || 0) + " / " + n.toiDa + ".") : m.push("Đã ghi danh: " + n.soNguoi + " / " + n.toiDa + " người."), n.daGhiDanh)
            m.push("Đạo hữu" + (g && n.tenBang ? " (bảng " + n.tenBang + ")" : "") + ": " + (l[n.trangThai] || n.trangThai) + " · đã thắng " + n.thangMayVong + " vòng."), n.doi && n.doi.minh && m.push(n.doi.ten + ": " + n.doi.minh.map(function (t) { return t.ten; }).join(", ") + "."), n.duBi && m.push("Lẻ đội — kỳ này đạo hữu làm dự bị."), n.dangDau && n.doiThu && m.push("Đối thủ vòng này: " + n.doiThu + ".");
        else if (g)
            m.push("Luyện Khí tầng " + n.tangToiThieu + " đến " + (n.tangToiDa || 13) + " đấu bảng Luyện Khí; Trúc Cơ đấu bảng riêng — thắng mỗi trận có Linh Thạch, vô địch nhận thêm quà (mỗi ngày một lần).");
        else {
            var v = s && s.gioTrucCoDoc ? s.gioTrucCoDoc() : "";
            m.push("Kỳ này chỉ có bảng Luyện Khí tầng " + n.tangToiThieu + " đến " + (n.tangToiDa || 13) + "." + (v ? " Bảng Trúc Cơ mở kỳ " + v + "." : ""));
        }
        !(s && s.laBangDoi && s.laBangDoi("truc_co", h)) || n.doi && n.doi.minh || m.push("Bảng Trúc Cơ kỳ này đấu 3 vs 3: khai hội ghép đội ngẫu nhiên, cân theo chiến lực.");
        var p = n.daGhiDanh ? null : S(u);
        p ? m.push(s.lyDoCamTreo(p)) : s && s.TREO_PHAT && s.TREO_MS && !n.daGhiDanh && m.push("Vào đài mà đứng im " + Math.round(s.TREO_MS / 1e3) + " giây (không đi, không đánh) là bị xử thua, trận ấy không tính là đã dự; treo lần thứ hai bị cấm ghi danh.");
        var f = n.voDichBang || {};
        g && (f.luyen_khi || f.truc_co) ? (f.luyen_khi && m.push("Vô địch bảng Luyện Khí: " + f.luyen_khi + "."), f.truc_co && m.push("Vô địch bảng Trúc Cơ: " + f.truc_co + ".")) : n.voDich && m.push("Vô địch kỳ này: " + n.voDich + "."), e.info.innerHTML = "";
        for (var b = 0; b < m.length; b++) {
            var y = document.createElement("div");
            y.textContent = m[b], e.info.appendChild(y);
        }
        e.msg.textContent = n.why || "", e.msg.classList.toggle("hidden", !n.why), function (t, n) { if (a.dangXem())
            return U("roi", "Thôi Xem", !1); var e = t.trongDai || !!G[A()], i = t.daGhiDanh && ("BI_LOAI" === t.trangThai || "VO_DICH" === t.trangThai || t.kyXong); !e || t.daGhiDanh && !i ? t.daGhiDanh ? "BI_LOAI" === t.trangThai || "VO_DICH" === t.trangThai ? U(null, "Đã xong kỳ này", !0) : "PHONG_CHO" === n.giaiDoan || "DANG_DAU" === n.giaiDoan ? U(null, t.dangDau ? "Đang thi đấu" : "Chờ trọng tài gọi", !0) : r && Date.now() - r < d ? U("huy", "Bấm lần nữa để rút tên", !1) : U("huy", "Rút tên khỏi sổ", !1) : "DANG_KY" === n.giaiDoan ? S() ? U(null, "Đang bị cấm ghi danh", !0) : U("ghi_danh", "Ghi Danh Dự Hội", !1) : "PHONG_CHO" === n.giaiDoan || "DANG_DAU" === n.giaiDoan ? U(null, "Đã chốt sổ kỳ này", !0) : U(null, "Chưa tới giờ ghi danh", !0) : U("roi", "Về Làng", !1); }(n, h);
    } }
    a.toastModel = function (n, a, e, i, o) { var d = n, h = a && a.lich && a.lich.id === d.id ? a : null, r = !(!h || !h.daGhiDanh), c = !!G[i || ""] || !(!h || !h.trongDai), l = r && ("BI_LOAI" === h.trangThai || "VO_DICH" === h.trangThai || !!h.kyXong), u = "Kỳ " + t.Tournament.gioDoc(d.batDauLuc), s = { id: d.id, sub: u, label: "", clock: "", fill: 0, urgent: !1, act: null, btn: "", why: h && h.why ? h.why : "" }; function g(t, n, a) { var i = Math.max(0, t - e); s.clock = M(i), s.fill = n ? Math.max(0, Math.min(1, i / Math.max(1, t - n))) : 0, s.urgent = i <= a; } if (h && h.xem && H(i))
        return s.label = "Đang xem " + String(h.xem.vong || "").toLowerCase(), s.sub = u, s.act = "roi", s.btn = "Thôi Xem", s; if (c && (!r || l))
        return s.label = r ? "VO_DICH" === h.trangThai ? "Vô địch kỳ này!" : h.duBi ? "Dự bị kỳ này" : "Đã xong kỳ này" : "Đài Luận Võ", s.sub = u + (r ? " · thắng " + (h.thangMayVong || 0) + " vòng" : ""), s.act = "roi", s.btn = "Về Làng", s; var m = o && o.tran && o.tran.length ? o.tran : null; if (m && !c && (!r || l))
        return s.label = function (t) { for (var n = t[0].vong, a = 1; a < t.length; a++)
            (k[t[a].vong] || 0) > (k[n] || 0) && (n = t[a].vong); return n; }(m), s.sub = m.length > 1 ? m.length + " trận" : (m[0].a || "?") + " – " + (m[0].b || "?"), s.act = "dsXem", s.btn = "Xem Trận", s.khanGia = !0, s; if (l)
        return null; if (h && h.tenBang && t.Tournament.coBangTrucCo(d) && (u += " · bảng " + h.tenBang), "DANG_KY" === d.giaiDoan) {
        g(d.moPhongChoLuc, d.moDangKyLuc, 6e4);
        var v = r ? null : S(e);
        return s.label = "Chốt sổ sau", s.sub = u + " · " + (r ? "đã ghi danh" : v ? "cấm ghi danh tới " + t.Tournament.mocDoc(v.den) : "mở ghi danh"), s.act = r || v ? null : "ghi_danh", s.btn = r ? "✓ Đã ghi danh" : v ? "Bị cấm (treo máy)" : "Ghi Danh", s;
    } if (!r)
        return null; if ("PHONG_CHO" === d.giaiDoan)
        return g(d.batDauLuc, d.moPhongChoLuc, 15e3), s.label = "Vào trận sau", s.sub = u + " · phòng chờ", s.btn = "Chờ khai hội", s; if ("DANG_DAU" === d.giaiDoan) {
        var p = "Vòng " + (h.vong || 1);
        return h.tranDemNguoc > 0 ? (g(h.tranDemNguoc, h.tranDemNguoc - t.Tournament.DEM_NGUOC_MS, 3e3), s.label = p + " · khai chiến sau", s.sub = h.doiThu ? "Đối thủ: " + h.doiThu : u, s.btn = "Chuẩn bị") : h.tranHet > 0 ? (g(h.tranHet, h.tranHet - t.Tournament.TRAN_KEO_DAI, 15e3), s.label = p + " · hết giờ sau", s.sub = h.doiThu ? "Đối thủ: " + h.doiThu : u, s.btn = "Đang thi đấu") : h.tranVaoHan > 0 ? (g(h.tranVaoHan, h.tranVaoHan - t.Tournament.HAN_VAO_DAU, 15e3), s.label = p + " · vào đài sau", s.sub = h.doiThu ? "Đối thủ: " + h.doiThu : u, s.btn = "Đang vào đài") : h.vongSauLuc > e ? (g(h.vongSauLuc, h.vongSauLuc - (t.Tournament.NGHI_GIUA_VONG || 12e3), 5e3), s.label = "Vòng " + ((h.vong || 1) + 1) + " bắt đầu sau", s.sub = u + " · thắng " + (h.thangMayVong || 0) + " vòng", s.btn = "Xem bảng nhánh", s.act = "nhanh") : (g(d.ketThucLuc, d.batDauLuc, 0), s.label = "Chờ vòng kế", s.sub = u + " · thắng " + (h.thangMayVong || 0) + " vòng", s.btn = "Chờ trọng tài"), s;
    } return null; }, a.updateToast = function () { if (e.toast && t.Tournament) {
        var n, i, o = !(!t.Gateway || !t.Gateway.ready), d = w(), h = t.Tournament.lich(d), r = A(), c = a.moiXem && Date.now() - (a.moiXem.luc || 0) < 24e5 ? a.moiXem : null, l = !(!c || !c.tran.length), u = o && (n = h, (i = t.SceneWorld && t.SceneWorld.player) && i.realmId && t.Tournament.bangCua(i.realmId, n).bang || G[r] || l) ? a.toastModel(h, a.state, d, r, c) : null;
        u && x.suat !== u.id && (x.suat = u.id, x.thuGon = function (t) { try {
            return window.localStorage.getItem(L) === t;
        }
        catch (t) {
            return !1;
        } }(u.id), x.key = "", t.Gateway && !u.khanGia && t.Gateway.daiHoi("xem"));
        var s = !!u && !a.open;
        if (e.toast.classList.toggle("hidden", !s), s) {
            var g = [u.sub, u.label, u.clock, u.btn, u.act, u.why, x.thuGon, u.urgent].join("|");
            g !== x.key && (x.key = g, e.toast.classList.toggle("min", x.thuGon), e.toast.classList.toggle("urgent", u.urgent), e.toastCard.classList.toggle("hidden", x.thuGon), e.toastPill.classList.toggle("hidden", !x.thuGon), e.toastPillClock.textContent = u.clock || "Đại Hội", e.toastSub.textContent = u.sub, e.toastLabel.textContent = u.label, e.toastClock.textContent = u.clock, e.toastMsg.textContent = u.why, e.toastMsg.classList.toggle("hidden", !u.why), e.toastAct.dataset.act = u.act || "", e.toastAct.textContent = u.btn, e.toastAct.disabled = !u.act, e.toastAct.classList.toggle("main", !!u.act), e.toastAct.classList.toggle("done", !u.act), function () { var t = e.toast, n = document.getElementById("hud-right"), a = n && n.getBoundingClientRect(), i = window.innerWidth; if (!a || !a.width)
                return t.style.top = "12px", void (t.style.right = "12px"); var o = document.getElementById("party-hud"), d = o && !o.classList.contains("hidden") && o.getBoundingClientRect(); d && d.width && d.top < a.bottom && d.right <= a.left + 1 && (a = { left: d.left, top: a.top, right: a.right, bottom: a.bottom, width: a.width }); var h = t.getBoundingClientRect().width || 196; a.left - 8 - h >= 8 ? (t.style.top = Math.round(a.top) + "px", t.style.right = Math.round(i - a.left + 8) + "px") : (t.style.top = Math.round(a.bottom + 6) + "px", t.style.right = Math.round(i - a.right) + "px"); }());
        }
    } }, a.dem = M;
    var I = "ky", B = { kq: "", diem: "" }, O = null, X = "";
    function q(t, n, a) { var e = document.createElement(t); return n && (e.className = n), void 0 !== a && (e.textContent = a), e; }
    function V(n, a) { var e = t.Gateway; if (e && e.cmd) {
        var i = t.Tournament, o = i && i.diemCua ? i.diemCua(t) : 0;
        e.cmd("daihoi.doi", { id: n, n: a }, function (n) { if (!n || !n.ok)
            return t.Audio && t.Audio.play("deny"), X = "Không đổi được: " + (n && n.why || "lỗi không rõ"), void (B.diem = ""); t.Audio && t.Audio.play("coin"), t.HUD && t.HUD.renderBag && t.HUD.renderBag(), O = { goc: o, val: 0 | n.diem }, X = "", B.diem = ""; });
    } }
    function U(t, n, a) { e.act.dataset.act && e.act.dataset.act !== (t || "") && (h = Date.now()), "huy" !== t && (r = 0), e.act.dataset.act = t || "", e.act.textContent = n, e.act.disabled = !!a; }
    a.chonTab = function (t) { I = "kq" === t || "diem" === t ? t : "ky", e.sec && ["ky", "kq", "diem"].forEach(function (t) { e.sec[t] && e.sec[t].classList.toggle("hidden", t !== I); }), e.tabs && e.tabs.querySelectorAll && Array.prototype.forEach.call(e.tabs.querySelectorAll("button"), function (t) { t.classList.toggle("on", t.dataset.tab === I), t.setAttribute("aria-pressed", t.dataset.tab === I ? "true" : "false"); }), B.kq = B.diem = "", E(); };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #474: CheDaiUI, className, innerHTML, choThe
// ============================================================================
!function (e) {
    "use strict";
    var a = e.CheDaiUI = {}, t = 2 * Math.PI, i = { viem_long: { chu: "#ffb25a", sang: "rgba(255, 120, 40, 0.75)" }, moc_long: { chu: "#a6f0b4", sang: "rgba(90, 220, 130, 0.7)" }, canh_kim: { chu: "#d8f6ff", sang: "rgba(120, 220, 255, 0.8)" } }, r = { loai: null, vung: null, diem: null, kenh: {}, buff: {}, fx: [], chay: [], choThe: null }, o = null, n = 0;
    function l() { return Date.now(); }
    function f() { return e.Quality ? e.Quality.tier : 2; }
    function s(e) { var a = 43758.5453 * Math.sin(12.9898 * e + 78.233); return a - Math.floor(a); }
    function d(a) { var t = e.Gateway; if (!t)
        return null; var i = a === t.selfId ? e.SceneWorld && e.SceneWorld.player : t.remotes && t.remotes[a]; return i && isFinite(i.x) && isFinite(i.y) ? i : null; }
    function h(a, t) { e.Audio && e.Audio.play && e.Audio.play(a, t ? { gain: t } : void 0); }
    function c() { clearTimeout(n), o && (o.className = "hidden"); }
    function g() { var a = e.SceneWorld; !r.choThe || a && a.transitioning || (function (e, a, t) { o || ((o = document.createElement("div")).id = "che-dai-banner", o.className = "hidden", o.innerHTML = "<strong></strong><small></small>", document.body.appendChild(o)); var r = i[e] || i.canh_kim; o.style.setProperty("--che-mau", r.chu), o.style.setProperty("--che-sang", r.sang), o.querySelector("strong").textContent = a, o.querySelector("small").textContent = t, o.className = "", o.offsetWidth, o.className = "pop", clearTimeout(n), n = setTimeout(c, 3800); }(r.choThe.loai, r.choThe.ten, r.choThe.goiY), r.choThe = null); }
    function u(e, a, t, i) { r.vung = { v: e, r: a, den: l() + t, tong: i || t }; }
    function b(e) { r.diem = { x: e.x, y: e.y, r: e.r, bat: l(), den: l() + e.ms }; }
    function v(e) { r.loai = e.loai, r.vung = null, r.diem = null, r.kenh = {}, r.buff = {}, e.vung && u(e.vung.v, e.vung.r, e.vung.ms, e.vung.tong), e.diem && b(e.diem); var a, t = l(); if (e.kenh)
        for (a = 0; a < e.kenh.length; a++)
            r.kenh[e.kenh[a][0]] = { den: t + e.kenh[a][1], ms: 2e3 }; if (e.buff)
        for (a = 0; a < e.buff.length; a++)
            r.buff[e.buff[a][0]] = { den: t + e.buff[a][1], ms: 1e4 }; }
    function m(e, a, i, r, o, n) { var l, f; for (l = 0; l < 7; l++) {
        var d = l / 7 * t + .7 * s(n + l), h = r * (.28 + .68 * o) * (.7 + .3 * s(n + 3 * l)), c = a, g = i;
        for (e.beginPath(), e.moveTo(c, g), f = 1; f <= 3; f++) {
            var u = d + .8 * (s(n + 11 * l + f) - .5);
            c = a + Math.cos(u) * h * (f / 3), g = i + Math.sin(u) * h * (f / 3), e.lineTo(c, g);
        }
        e.stroke();
    } }
    function y(e, a, i, r, o, n, l) { e.fillStyle = "rgba(40, 6, 0, 0.3)", e.beginPath(), e.arc(a, i, r, 0, t), e.fill(), e.save(), e.globalCompositeOperation = "lighter"; var f = e.createRadialGradient(a, i, .15 * r, a, i, r); f.addColorStop(0, "rgba(255, 70, 15, 0.1)"), f.addColorStop(.7, "rgba(255, 50, 10, 0.2)"), f.addColorStop(1, "rgba(255, 60, 10, 0.5)"), e.fillStyle = f, e.beginPath(), e.arc(a, i, r, 0, t), e.fill(); var s = Math.max(1, r * o), d = e.createRadialGradient(a, i, 0, a, i, s); d.addColorStop(0, "rgba(255, 170, 60, " + (.28 + .3 * o).toFixed(3) + ")"), d.addColorStop(.85, "rgba(255, 90, 20, " + (.26 + .3 * o).toFixed(3) + ")"), d.addColorStop(1, "rgba(255, 210, 110, " + (.5 + .4 * o).toFixed(3) + ")"), e.fillStyle = d, e.beginPath(), e.arc(a, i, s, 0, t), e.fill(), e.restore(), e.lineCap = "round", e.lineWidth = 2.4, e.strokeStyle = "rgba(30, 5, 0, " + (.55 + .3 * o).toFixed(3) + ")", m(e, a, i, r, o, l), e.lineWidth = 1.1, e.strokeStyle = "rgba(255, 225, 140, " + (.55 + .45 * o).toFixed(3) + ")", m(e, a, i, r, o, l); var h = o > .7 ? .5 * Math.sin(32 * n) + .5 : 0; e.lineWidth = 3.4, e.strokeStyle = "rgba(30, 5, 0, 0.75)", e.beginPath(), e.arc(a, i, r, 0, t), e.stroke(), e.lineWidth = 1.8 + h, e.strokeStyle = h > .5 ? "#fff4b8" : "#ff7a2a", e.beginPath(), e.arc(a, i, r, 0, t), e.stroke(), e.lineWidth = 1, e.strokeStyle = "rgba(255, 225, 160, 0.85)", e.setLineDash([3, 7]), e.lineDashOffset = 40 * -n, e.beginPath(), e.arc(a, i, r - 4.5, 0, t), e.stroke(), e.setLineDash([]), e.lineDashOffset = 0; }
    function k(e, a, i, r, o) { var n = (i - a.bat) / a.ms; if (!(n >= 1)) {
        var l = a.x - r, f = a.y - o, s = 1 - n;
        e.fillStyle = "rgba(25, 10, 6, " + (.42 * s).toFixed(3) + ")", e.beginPath(), e.arc(l, f, .82 * a.r, 0, t), e.fill(), e.strokeStyle = "rgba(255, 120, 40, " + (.8 * s * s).toFixed(3) + ")", e.lineWidth = 1, m(e, l, f, .86 * a.r, 1, a.seed);
    } }
    function S(e, a, t, i, r, o, n) { e.fillStyle = n, e.beginPath(), e.moveTo(a - i, t), e.bezierCurveTo(a - 1.15 * i, t - .42 * r, a - .15 * i + .5 * o, t - .62 * r, a + o, t - r), e.bezierCurveTo(a + .55 * i + .5 * o, t - .6 * r, a + 1.15 * i, t - .34 * r, a + i, t), e.quadraticCurveTo(a, t + .5 * i, a - i, t), e.closePath(), e.fill(); }
    function x(e, a, i, r, o, n) { var l = (i - a.bat) / a.ms; if (!(l >= 1)) {
        var f, d = a.x - r, h = a.y - o, c = a.r, g = Math.sin(Math.min(1, 1.5 * l) * Math.PI);
        e.save(), e.globalCompositeOperation = "lighter";
        var u = (1 - l) * (1 - l), b = e.createRadialGradient(d, h, 0, d, h, 1.05 * c);
        b.addColorStop(0, "rgba(255, 240, 170, " + (.8 * u).toFixed(3) + ")"), b.addColorStop(.55, "rgba(255, 120, 35, " + (.5 * u).toFixed(3) + ")"), b.addColorStop(1, "rgba(255, 60, 10, 0)"), e.fillStyle = b, e.beginPath(), e.arc(d, h, 1.05 * c, 0, t), e.fill(), e.lineWidth = 3 * (1 - l) + .5, e.strokeStyle = "rgba(255, 190, 90, " + (.8 * (1 - l)).toFixed(3) + ")", e.beginPath(), e.arc(d, h, c * (.55 + .7 * l), 0, t), e.stroke(), e.restore();
        var v = n >= 2 ? 8 : 1 === n ? 5 : 3;
        if (g > .02) {
            e.save(), e.globalCompositeOperation = "lighter";
            var m = 1 - .75 * l;
            for (f = 0; f < v; f++) {
                var y = s(a.seed + 13 * f) * t, k = .7 * c * Math.sqrt(s(a.seed + 5 * f)), x = d + Math.cos(y) * k, p = h + Math.sin(y) * k * .72, M = c * (.75 + .95 * s(a.seed + 17 * f)) * g, C = c * (.13 + .1 * s(a.seed + 19 * f)) * (1 - .35 * l), P = Math.sin(i / 55 + 2.1 * f) * C * .7;
                S(e, x, p, C, M, P, "rgba(255, 70, 20, " + (.55 * m).toFixed(3) + ")"), S(e, x, p, .68 * C, .74 * M, .8 * P, "rgba(255, 150, 50, " + (.65 * m).toFixed(3) + ")"), S(e, x, p, .36 * C, .46 * M, .6 * P, "rgba(255, 240, 170, " + (.8 * m).toFixed(3) + ")");
            }
            e.restore();
        }
        var T = n >= 2 ? 8 : 0;
        for (f = 0; f < T && l > .3; f++) {
            var F = (l - .3) / .7, W = s(a.seed + 23 * f) * t, _ = .55 * c * s(a.seed + 29 * f);
            e.fillStyle = "rgba(30, 22, 18, " + (.42 * (1 - F)).toFixed(3) + ")", e.beginPath(), e.arc(d + Math.cos(W) * _, h + Math.sin(W) * _ * .6 - c * (.5 + .9 * s(a.seed + 31 * f)) * F - 10, 3 + 9 * F * (.6 + .4 * s(a.seed + 37 * f)), 0, t), e.fill();
        }
        var R = n >= 2 ? 24 : 1 === n ? 10 : 0;
        for (e.save(), e.globalCompositeOperation = "lighter", f = 0; f < R; f++) {
            var D = s(a.seed + f) * t, O = c * (.15 + .85 * s(a.seed + 2 * f)), w = c * (.6 + 1.3 * s(a.seed + 5 * f)), G = d + Math.cos(D) * O * (.35 + .65 * l), L = h + Math.sin(D) * O * .8 * (.35 + .65 * l) - w * l + 30 * l * l, I = 1 + Math.round(2.6 * (1 - l) * s(a.seed + 7 * f));
            e.fillStyle = l < .35 ? "#fff0a8" : l < .7 ? "#ff9a3a" : "#c8401a", e.fillRect(Math.round(G), Math.round(L), I, I);
        }
        e.restore();
    } }
    function p(e, a, i, r, o, n, l) { for (var f = 0; f < a; f++)
        e.save(), e.rotate(f / a * t + o), e.beginPath(), e.moveTo(0, 0), e.quadraticCurveTo(r, .55 * -i, 0, -i), e.quadraticCurveTo(-r, .55 * -i, 0, 0), e.closePath(), e.fillStyle = n, e.fill(), e.lineWidth = .7, e.strokeStyle = l, e.stroke(), e.restore(); }
    function M(e, a, t, i, r) { i = Math.max(0, Math.min(1, i)), e.fillStyle = "rgba(0, 0, 0, 0.72)", e.fillRect(Math.round(a - 17 - 1), Math.round(t - 1), 36, 6), e.fillStyle = r, e.fillRect(Math.round(a - 17), Math.round(t), Math.round(34 * i), 4); }
    function C(e, a, t, i, r) { e.save(), e.translate(a, t), e.rotate(i), e.fillStyle = "rgba(6, 26, 48, 0.85)", e.beginPath(), e.moveTo(0, -r - 1.2), e.lineTo(2.3, -.6), e.lineTo(-2.3, -.6), e.closePath(), e.fill(), e.fillStyle = "#f2fcff", e.beginPath(), e.moveTo(0, -r), e.lineTo(1.4, -1), e.lineTo(-1.4, -1), e.closePath(), e.fill(), e.fillStyle = "#3f8fd0", e.fillRect(-2.4, -1, 4.8, 1.5), e.fillStyle = "#123a5e", e.fillRect(-.8, .5, 1.6, 2.6), e.restore(); }
    function P(e, a, i, r) { e.lineWidth = 3, e.strokeStyle = "rgba(6, 22, 40, 0.6)", e.beginPath(), e.ellipse(a, i, 21, 10, 0, 0, t), e.stroke(), e.lineWidth = 1.6, e.strokeStyle = "rgba(150, 232, 255, " + (.7 + .25 * Math.sin(6 * r)).toFixed(3) + ")", e.beginPath(), e.ellipse(a, i, 21, 10, 0, 0, t), e.stroke(); }
    function T(e, a, i, r, o, n) { var l; for (l = 0; l < 5; l++) {
        var f = l / 5 * t + 2.4 * n;
        C(e, a + 22 * Math.cos(f), i - 22 + 10 * Math.sin(f), .5 * Math.cos(f), 10);
    } M(e, a, i + 8, (r.den - o) / Math.max(1, r.ms), "#8fe6ff"); }
    function F(e, a, i, r, o, n) { var l = (i - a.bat) / a.ms; if (!(l >= 1)) {
        var f = a.x - r, d = a.y - o, h = "kim" === a.k ? "150, 232, 255" : "hoi" === a.k ? "150, 255, 170" : "255, 190, 210";
        e.save(), e.globalCompositeOperation = "lighter", e.lineWidth = 2.5 * (1 - l) + .5, e.strokeStyle = "rgba(" + h + ", " + (.85 * (1 - l)).toFixed(3) + ")", e.beginPath(), e.arc(f, d - 6, a.r * (.3 + .9 * l), 0, t), e.stroke();
        var c = n >= 2 ? 18 : 1 === n ? 8 : 0;
        e.fillStyle = "rgba(" + h + ", " + (.95 * (1 - l)).toFixed(3) + ")";
        for (var g = 0; g < c; g++) {
            var u = s(a.seed + g) * t, b = a.r * (.2 + .9 * s(a.seed + 3 * g)) * l;
            e.fillRect(Math.round(f + Math.cos(u) * b), Math.round(d - 6 + Math.sin(u) * b * .8 - 26 * l), 2, 2);
        }
        e.restore();
    } }
    a.nhan = function (t) { var i, o, n = l(); switch (t.act) {
        case "mo":
            v(t), r.choThe = { loai: t.loai, ten: t.ten, goiY: t.goiY }, g();
            break;
        case "tt":
            v(t);
            break;
        case "vung":
            u(t.v, t.r, t.ms, t.tong), h("dungeon_warning", .6);
            break;
        case "no":
            for (r.vung = null, i = 0; i < t.v.length; i++)
                r.fx.push({ k: "no", x: t.v[i][0], y: t.v[i][1], r: t.r, bat: n, ms: 720, seed: 7 * t.v[i][0] + t.v[i][1] }), r.chay.push({ x: t.v[i][0], y: t.v[i][1], r: t.r, bat: n, ms: 1800, seed: t.v[i][0] + 3 * t.v[i][1] });
            h("weapon_impact_heavy"), e.Camera && e.Camera.shake && f() > 0 && e.Camera.shake(1.4, .16);
            break;
        case "diem":
            b(t), h("canh_kim" === r.loai ? "formation_ready" : "aura_activate", .7);
            break;
        case "tan":
            r.diem && r.fx.push({ k: "tan", x: r.diem.x, y: r.diem.y, r: r.diem.r, bat: n, ms: 500, seed: 3 }), r.diem = null, r.kenh = {};
            break;
        case "kenh":
            t.ms > 0 ? r.kenh[t.id] = { den: n + t.ms, ms: t.ms } : delete r.kenh[t.id];
            break;
        case "xong":
            o = d(t.id), r.diem && r.fx.push({ k: "moc_long" === r.loai ? "hoi" : "kim", x: r.diem.x, y: r.diem.y, r: r.diem.r, bat: n, ms: 800, seed: 5, id: t.id }), r.diem = null, r.kenh = {}, "moc_long" === r.loai ? (h("heal"), o && t.hoi > 0 && e.VFX && e.VFX.spawnText && e.VFX.spawnText(o.x, o.y - 56, "+" + t.hoi, "#8ff0a0")) : (r.buff[t.id] = { den: n + t.ms, ms: t.ms }, h("aura_activate"));
            break;
        case "ket": a.reset();
    } }, a.reset = function () { r.loai = null, r.vung = null, r.diem = null, r.kenh = {}, r.buff = {}, r.fx = [], r.chay = [], r.choThe = null, c(); }, a.update = function () { if (r.loai || r.fx.length || r.chay.length) {
        g();
        var e, a = l();
        for (e in r.vung && a > r.vung.den + 800 && (r.vung = null), r.diem && a > r.diem.den + 800 && (r.diem = null, r.kenh = {}), r.buff)
            a >= r.buff[e].den && delete r.buff[e];
        for (e in r.kenh)
            a >= r.kenh[e].den + 400 && delete r.kenh[e];
        for (; r.fx.length && a - r.fx[0].bat >= r.fx[0].ms;)
            r.fx.shift();
        for (; r.chay.length && a - r.chay[0].bat >= r.chay[0].ms;)
            r.chay.shift();
    } }, a.drawGround = function (e, a, i, o) { if (r.loai || r.chay.length) {
        var n, h = l(), c = f();
        for (e.save(), n = 0; n < r.chay.length; n++)
            k(e, r.chay[n], h, a, i);
        if (r.vung) {
            var g = 1 - Math.max(0, (r.vung.den - h) / Math.max(1, r.vung.tong));
            for (n = 0; n < r.vung.v.length; n++) {
                var u = r.vung.v[n];
                y(e, u[0] - a, u[1] - i, r.vung.r, g, o, 3 * u[0] + 5 * u[1]);
            }
        }
        if (r.diem) {
            var b = r.diem, v = b.x - a, m = b.y - i, S = b.den - h < 3e3;
            if ("moc_long" === r.loai) {
                var x = Math.min(1, (h - b.bat) / 450);
                !function (e, a, i, r, o, n, l) { var f = e.createRadialGradient(a, i, 2, a, i, r); f.addColorStop(0, "rgba(150, 255, 170, " + (.26 * o).toFixed(3) + ")"), f.addColorStop(.8, "rgba(80, 210, 120, " + (.12 * o).toFixed(3) + ")"), f.addColorStop(1, "rgba(90, 230, 130, " + (.28 * o).toFixed(3) + ")"), e.fillStyle = f, e.beginPath(), e.arc(a, i, r, 0, t), e.fill(), e.lineWidth = 1.6, e.strokeStyle = l ? "rgba(255, 230, 150, 0.9)" : "rgba(170, 255, 190, 0.9)", e.setLineDash([7, 5]), e.lineDashOffset = 14 * -n, e.beginPath(), e.arc(a, i, r, 0, t), e.stroke(), e.setLineDash([]), e.lineDashOffset = 0; }(e, v, m, b.r, x, o, S), S && Math.sin(14 * o) < -.2 || function (e, a, i, r, o) { var n = 1.3 * r * (1 + .04 * Math.sin(2.4 * o)); e.save(), e.fillStyle = "rgba(10, 40, 20, 0.3)", e.beginPath(), e.ellipse(a, i + 3, 15 * n, 6 * n, 0, 0, t), e.fill(), e.translate(a, i), e.scale(n, .78 * n), p(e, 8, 19, 8, .05 * o, "#3f9c55", "#215f33"), p(e, 8, 15, 7, .39 + .05 * o, "#f39ac0", "#b84b80"), p(e, 6, 10.5, 5, .2 - .08 * o, "#ffd2e4", "#e07aa8"); var l = e.createRadialGradient(0, 0, 0, 0, 0, 5); l.addColorStop(0, "#fff7c0"), l.addColorStop(1, "#f2b53a"), e.fillStyle = l, e.beginPath(), e.arc(0, 0, 4, 0, t), e.fill(), e.restore(); }(e, v, m, x, o), c > 0 && function (e, a, i, r, o, n) { e.save(), e.globalCompositeOperation = "lighter"; for (var l = 0; l < n; l++) {
                    var f = (.35 * o + s(9 + l)) % 1, d = s(9 + 3 * l) * t, h = r * (.2 + .7 * s(9 + 7 * l)), c = a + Math.cos(d) * h + 2 * Math.sin(o + l), g = i + Math.sin(d) * h * .7 - 34 * f;
                    e.fillStyle = "rgba(190, 255, 190, " + (.85 * (1 - f)).toFixed(3) + ")", e.fillRect(Math.round(c), Math.round(g), 2, 2);
                } e.restore(); }(e, v, m, b.r, o, c >= 2 ? 14 : 6);
            }
            else
                "canh_kim" === r.loai && function (e, a, i, r, o, n) { e.fillStyle = "rgba(6, 22, 40, 0.42)", e.beginPath(), e.arc(a, i, r, 0, t), e.fill(), e.lineWidth = 3, e.strokeStyle = "rgba(6, 22, 40, 0.75)", e.beginPath(), e.arc(a, i, r, 0, t), e.stroke(), e.lineWidth = 1.6, e.strokeStyle = n ? "rgba(255, 170, 110, 0.95)" : "rgba(170, 238, 255, 0.95)", e.setLineDash([5, 5]), e.lineDashOffset = 16 * -o, e.beginPath(), e.arc(a, i, r, 0, t), e.stroke(), e.setLineDash([]), e.lineDashOffset = 0; }(e, v, m, b.r, o, S);
        }
        for (var M in r.buff) {
            var C = d(M);
            C && P(e, C.x - a, C.y - i, o);
        }
        e.restore();
    } }, a.drawFront = function (a, i, o, n) { if (r.loai || r.fx.length) {
        var s, h = l(), c = f(), g = e.Gateway;
        for (var u in a.save(), r.diem && "canh_kim" === r.loai && function (e, a, i, r, o, n, l) { if (!(l && Math.sin(14 * o) < -.2)) {
            var f, s = i - 18 + 2.2 * Math.sin(3 * o);
            e.save(), e.globalCompositeOperation = "lighter";
            var d = e.createLinearGradient(a, i, a, s - 26);
            d.addColorStop(0, "rgba(120, 225, 255, 0.5)"), d.addColorStop(1, "rgba(120, 225, 255, 0)"), e.fillStyle = d, e.fillRect(a - 7, s - 26, 14, i - s + 26);
            var h = e.createRadialGradient(a, s, 1, a, s, 26);
            h.addColorStop(0, "rgba(225, 250, 255, 0.95)"), h.addColorStop(.4, "rgba(110, 215, 255, 0.5)"), h.addColorStop(1, "rgba(80, 180, 255, 0)"), e.fillStyle = h, e.beginPath(), e.arc(a, s, 26, 0, t), e.fill(), e.restore();
            var c = n >= 1 ? 6 : 4, g = [];
            for (f = 0; f < c; f++) {
                var u = f / c * t + 1.5 * o;
                g.push({ goc: u, x: a + 17 * Math.cos(u), y: s + 7 * Math.sin(u), sau: Math.sin(u) < 0 });
            }
            for (f = 0; f < c; f++)
                g[f].sau && C(e, g[f].x, g[f].y, g[f].goc + Math.PI / 2, 9);
            var b = e.createRadialGradient(a - 2, s - 2.5, .5, a, s, 9);
            for (b.addColorStop(0, "#ffffff"), b.addColorStop(.5, "#a8ecff"), b.addColorStop(1, "#2f83c8"), e.fillStyle = b, e.beginPath(), e.arc(a, s, 8.5, 0, t), e.fill(), e.lineWidth = 1.4, e.strokeStyle = "#0d2c4a", e.stroke(), f = 0; f < c; f++)
                g[f].sau || C(e, g[f].x, g[f].y, g[f].goc + Math.PI / 2, 9);
        } }(a, r.diem.x - i, r.diem.y - o, r.diem.r, n, c, r.diem.den - h < 3e3), r.kenh) {
            var b = r.kenh[u], v = d(u);
            if (v) {
                var m = 1 - (b.den - h) / Math.max(1, b.ms);
                M(a, v.x - i, v.y - o + 8, m, g && u === g.selfId ? "#7df09a" : "#ff9a6a");
            }
        }
        for (var y in r.buff) {
            var k = d(y);
            k && T(a, k.x - i, k.y - o, r.buff[y], h, n);
        }
        for (s = 0; s < r.fx.length; s++) {
            var S = r.fx[s];
            "no" === S.k ? x(a, S, h, i, o, c) : F(a, S, h, i, o, c);
        }
        a.restore();
    } }, a._S = r;
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #475: t, A, w, xien
// ============================================================================
!function (a) {
    "use strict";
    var l = 2 * Math.PI, t = "#04090f", e = "#25507a", r = "#2a5a86", o = "#3f78a8", n = "#0f2236", i = "#5ff0ff", f = "#6e5420", h = "#ffcf3a", u = "#22307a", v = "#3f6fd0", s = "#ffd36a", g = "#c98a1e", c = "#070b2a";
    function b(a, l) { if ("undefined" == typeof document)
        return null; var t = document.createElement("canvas"); return t.width = a, t.height = l, t; }
    var d = null, M = null;
    function p(a, l, t, e, r) { a.beginPath(), a.moveTo(l[0], l[1]); for (var o = 2; o < l.length; o += 2)
        a.lineTo(l[o], l[o + 1]); a.closePath(), t && (a.fillStyle = t, a.fill()), e && (a.strokeStyle = e, a.lineWidth = r || 1, a.stroke()); }
    var y = [-104, 0, -96, -8, -88, -14, -76, -20, -62, -26, -42, -30, -18, -30, 8, -27, 34, -22, 58, -16, 80, -10, 98, -6, 104, -4];
    function m(a) { var l, t = [], e = []; for (l = 0; l < y.length; l += 2)
        t.push(y[l], y[l + 1] * a); for (l = y.length - 2; l >= 0; l -= 2)
        e.push(y[l], -y[l + 1] * a); return t.concat(e); }
    function S(a) { for (var l = 2; l < y.length; l += 2)
        if (a <= y[l])
            return -(y[l - 1] + (a - y[l - 2]) / (y[l] - y[l - 2]) * (y[l + 1] - y[l - 1])); return 4; }
    var A = m(1), k = m(1.18), P = m(.5);
    function T(a, u, v) { var s = v.quay || 0, g = v.kiet || 0, c = null == v.tier ? 2 : v.tier, b = Math.sin(u * (2 + 14 * s)) * (.12 + .6 * s); a.save(), a.translate(150, 90), a.globalAlpha = .42, a.save(), a.scale(1.12, 1), p(a, k, "#03101c"), a.restore(), a.save(), a.translate(100, 0), a.rotate(.9 * b), a.globalAlpha = .85, p(a, [0, -5, 36, -31, 28, -12, 22, 0, 28, 12, 36, 31, 0, 5], n, t), p(a, [2, -3, 32, -27, 24, -10, 4, -1], r), p(a, [2, 3, 32, 27, 24, 10, 4, 1], r), a.strokeStyle = o, a.lineWidth = 1, a.beginPath(), a.moveTo(6, -2), a.lineTo(30, -24), a.moveTo(6, 2), a.lineTo(30, 24), a.moveTo(4, 0), a.lineTo(20, -6), a.moveTo(4, 0), a.lineTo(20, 6), a.stroke(), a.restore(); for (var d = Math.sin(u * (1.6 + 6 * s)) * (1 - .7 * g), M = -1; M <= 1; M += 2) {
        var m = 30 + 6 * d, T = [-62, 22 * M, -40, 26 * M, -24 - 3 * d, M * (26 + m), -36, M * (24 + .9 * m), -50, M * (20 + .55 * m)];
        a.globalAlpha = M > 0 ? .62 : .9, p(a, T, r, t), a.strokeStyle = o, a.beginPath();
        for (var R = 0; R < 4; R++) {
            var x = R / 3;
            a.moveTo(14 * x - 58, M * (23 + 2 * x)), a.lineTo(16 * x - 48 - 2 * d, M * (22 + m * (.6 + .35 * x)));
        }
        a.stroke();
    } if (a.globalAlpha = .7, p(a, [20, -26, 34, -24, 30, -36], r, t), p(a, [20, 26, 34, 24, 30, 36], r, t), a.globalAlpha = .45 + .55 * (null == v.vis ? 1 : v.vis), p(a, A, "#0c1a2a", t, 2), p(a, P, "#163150"), g > 0) {
        a.save(), a.globalAlpha *= g;
        for (var C = [], I = 2; I < y.length - 2; I += 2)
            C.push(y[I], .95 * -y[I + 1]);
        for (I = y.length - 4; I >= 2; I -= 2)
            C.push(y[I], .35 * -y[I + 1]);
        p(a, C, "#c8d8e0"), a.restore();
    } a.strokeStyle = e, a.lineWidth = 1, a.beginPath(); for (var W = -46; W <= 92; W += 8)
        for (var w = .82 * S(W), E = -2; E <= 2; E++) {
            var N = E * w / 2.6 + (W / 8 % 2 ? w / 5.2 : 0);
            Math.abs(N) > w - 3 || (a.moveTo(W - 3, N - 3), a.lineTo(W, N), a.lineTo(W - 3, N + 3));
        } a.stroke(), a.fillStyle = e, a.fillRect(-60, -1, 156, 2); for (var q = 0; q < 12; q++) {
        var B = 12 * q - 54, _ = .35 + .65 * Math.max(0, Math.sin(3 * u - .6 * q));
        a.globalAlpha = _ * (1 - .7 * g) * (null == v.vis ? 1 : v.vis), a.fillStyle = i, a.fillRect(B, -1, 5, 2), q % 3 == 0 && (a.fillRect(B + 2, -4, 1, 2), a.fillRect(B + 2, 2, 1, 2));
    } a.globalAlpha = .45 + .55 * (null == v.vis ? 1 : v.vis); for (var O = 2 * Math.sin(2.2 * u) + 4 * s, Y = 0; Y < 9; Y++) {
        var L = 14 * Y - 48, D = [L + 10 + O, -(13 - 1.2 * Math.abs(Y - 3)) - 4];
        p(a, [L - 4, 0, D[0], D[1], L + 9, -1], Y % 2 ? r : n, t), a.strokeStyle = o, a.beginPath(), a.moveTo(L, -1), a.lineTo(D[0], D[1]), a.stroke();
    } a.globalAlpha = (.25 + .2 * Math.sin(2 * u)) * (1 - .7 * g), a.fillStyle = i; for (var G = -58; G <= 88; G += 4) {
        var X = .62 * S(G) + (G / 4 % 3 == 0 ? 2 : 0);
        a.fillRect(G, -Math.round(X), 2, 1), a.fillRect(G, Math.round(X), 2, 1);
    } for (a.globalAlpha = 1, M = -1; M <= 1; M += 2) {
        p(a, [-74, 5 * M, -64, 10 * M, -30, 42 * M, -38, 30 * M, -54, 12 * M], "#c9a24a", f, 1), p(a, [-72, 6 * M, -58, 11 * M, -36, 36 * M], "#ffe08a"), p(a, [-50, 18 * M, -44, 22 * M, -42, 28 * M], f);
        var H = g > .5 ? "#9aa4a8" : h;
        c >= 1 && g < .5 && (a.globalAlpha = .3 + .2 * Math.sin(4 * u), p(a, [-98, 8 * M, -84, 10 * M, -70, 21 * M, -86, 18 * M], h), a.globalAlpha = 1), p(a, [-95, 9 * M, -85, 11.5 * M, -74, 19 * M, -86, 16 * M], H, "#2a0a04"), a.fillStyle = g > .5 ? "#4a5054" : "#8a1010", a.fillRect(-85, M > 0 ? 12 : -15, 2, 3), a.fillStyle = "#fff4c0", a.fillRect(-91, M > 0 ? 10 : -11, 2, 1), p(a, [-100, 5 * M, -88, 8 * M, -70, 15 * M, -64, 12 * M, -80, 6 * M, -94, 3 * M], "#0a1522", t);
    } if (a.fillStyle = "#02060a", a.fillRect(-100, -3, 2, 1), a.fillRect(-100, 2, 2, 1), a.fillStyle = f, a.fillRect(-104, -1, 3, 2), c >= 2)
        for (a.strokeStyle = "#7fb8d8", a.lineWidth = 1, a.globalAlpha = .9, M = -1; M <= 1; M += 2) {
            a.beginPath(), a.moveTo(-100, 4 * M);
            for (var K = 1; K <= 8; K++) {
                var U = 9 * K - 100, V = M * (4 + 3.4 * K) + Math.sin(2.4 * u - .7 * K + M) * (1 + .8 * K);
                a.lineTo(U, V);
            }
            a.stroke();
        } if (c >= 1) {
        for (a.globalAlpha = .85, a.fillStyle = "#eaf8ff", I = 0; I < A.length; I += 2) {
            var j = Math.sin(u * (3 + 8 * s) + .9 * I);
            if (!(j < .15)) {
                var z = 1.04 * A[I], F = 1.16 * A[I + 1];
                a.fillRect(Math.round(z), Math.round(F), 2 + (j > .7 ? 1 : 0), 1);
            }
        }
        if (s > .2)
            for (I = 0; I < 18; I++) {
                var J = I / 18 * l + 2 * u, Q = 40 + (60 * u + 13 * I) % 50;
                a.globalAlpha = s * (1 - (Q - 40) / 50), a.fillRect(Math.round(Math.cos(J) * Q * 2.2), Math.round(Math.sin(J) * Q * .9), 2, 2);
            }
    } a.restore(); }
    function R(a, t, e, r, o) { var n = null == (o = o || {}).tier ? 2 : o.tier, i = Math.max(0, Math.min(1, o.lan || 0)); if (n <= 0 || "undefined" == typeof document)
        return a.save(), a.globalAlpha = .45 * (1 - i), a.fillStyle = "#03101c", a.beginPath(), a.ellipse(t, e, 200, 60, 0, 0, l), a.fill(), void a.restore(); d || (d = b(320, 180)); var f = d.getContext("2d"); f.setTransform(1, 0, 0, 1, 0, 0), f.clearRect(0, 0, 320, 180), f.imageSmoothingEnabled = !1, T(f, r, o); var h = o.quay || 0, u = 3 * Math.sin(1.3 * r) + Math.sin(23 * r) * h * 3 + 10 * i, v = .03 * Math.sin(.5 * r) + Math.sin(17 * r) * h * .035 + .08 * (o.kiet || 0); a.save(), a.imageSmoothingEnabled = !1, a.translate(Math.round(t), Math.round(e + u)), a.rotate(v); var s = 1 - .12 * i; a.globalAlpha = (null == o.a ? 1 : o.a) * (1 - .75 * i), a.drawImage(d, Math.round(-320 * s), Math.round(-180 * s), Math.round(640 * s), Math.round(360 * s)), a.restore(); }
    var x = "assets/sprites/fx/van_can_con.png", C = { than: [0, 315, 879, 232, 467, 116, 0, 0, 1], sang: [135, 549, 759, 166, 403, 83, 0, 0, 1], bung: [0, 896, 812, 115, 400, -1, 0, 0, 1], bong: [151, 0, 547, 269, 250, 134, 0, 0, 2], sungB: [0, 756, 210, 138, 13, 125, -166, -17, 1], sungN: [212, 756, 210, 138, 13, 13, -166, 17, 1], vayB: [881, 315, 133, 205, 8, 196, -128, -46, 1], vayN: [0, 549, 133, 205, 8, 8, -128, 46, 1], bungB: [123, 1013, 53, 37, 0, 32, 46, -40, 1], bungN: [178, 1013, 53, 37, 0, 4, 46, 40, 1], duoi: [0, 0, 149, 313, 0, 156, 200, 0, 1], gai1: [0, 1013, 65, 49, 2, 42, 0, 0, 1], gai2: [67, 1013, 54, 41, 2, 35, 0, 0, 1], gai3: [233, 1013, 43, 34, 2, 27, 0, 0, 1], mangB: [913, 896, 27, 57, 4, 80, -146, 0, 1], mangN: [942, 896, 27, 57, 4, -24, -146, 0, 1], ham: [814, 896, 97, 105, 96, 52, -186, 0, 1] }, I = -234, W = [-234, -226, -214, -198, -182, -164, -150, -144, -118, -78, -36, 6, 48, 90, 130, 160, 184, 200, 206], w = [0, 9, 17, 25, 33, 40, 43, 47, 54, 58, 57, 52, 44, 35, 25, 17, 11, 9, 8], E = [-112, -86, -60, -34, -8, 18, 44, 70, 96], N = null, q = !1, B = null, _ = { A: 0, w: 0, k: l / 380, t: 0, xien: 0, bob: 0, co: 1, kY: 1 };
    function O(a) { return a > 0 ? a < 1 ? a : 1 : 0; }
    function Y(a) { return (2654435761 * a >>> 0) / 4294967296; }
    function L(a) { if (a <= W[0] || a >= W[W.length - 1])
        return 0; for (var l = 1; l < W.length; l++)
        if (a <= W[l])
            return w[l - 1] + (w[l] - w[l - 1]) * (a - W[l - 1]) / (W[l] - W[l - 1]); return 0; }
    function D(a) { return _.A * function (a) { var l = (a - I) / 440; return .1 + .9 * Math.pow(l > 0 ? l : 0, 1.7); }(a) * Math.sin(_.t * _.w - (a - I) * _.k) + a * _.xien; }
    function G(a) { return (D(a + 2) - D(a - 2)) / 4; }
    function X() { if (N)
        return N; var l = a.Assets; if (!l || !l.get)
        return null; var t = l.get(x); return t && (t.naturalWidth || t.width) ? (N = t, t) : (!q && l.loadImage && a.USE_EXTERNAL_ASSETS && (q = !0, l.loadImage(x)), null); }
    function H(a, l, t, e, r, o, n) { var i = C[l]; if (i) {
        var f = (i[8] || 1) / 2;
        r || null != o || null != n ? (a.save(), a.translate(t, e), r && a.rotate(r), null == o && null == n || a.scale(null == o ? 1 : o, null == n ? 1 : n), a.drawImage(N, i[0], i[1], i[2], i[3], -i[4] * f, -i[5] * f, i[2] * f, i[3] * f), a.restore()) : a.drawImage(N, i[0], i[1], i[2], i[3], Math.round(2 * (t - i[4] * f)) / 2, Math.round(2 * (e - i[5] * f)) / 2, i[2] * f, i[3] * f);
    } }
    function K(a, l, t, e, r, o, n, i) { for (var f = _.kY, h = l[3] / 2 * f, u = -l[5] / 2 * f, v = 0; v < l[2]; v += o) {
        var s = l[2] - v < o ? l[2] - v : o, g = (v - l[4]) / 2;
        if (i) {
            var c = i(g + s / 4) * n;
            if (c <= .02)
                continue;
            a.globalAlpha = c > 1 ? 1 : c;
        }
        var b = Math.round(2 * D(g + s / 4)) / 2;
        a.drawImage(t, e + v, r, s, l[3], g, b + u, s / 2, h);
    } }
    function U(a, t, e, r, o) { var n = X(); if (!n || !C.than)
        return !1; var i = null == o.tier ? 2 : o.tier, f = o.quay || 0, h = o.kiet || 0, u = O(o.lan || 0), v = null == o.vis ? 1 : O(o.vis), s = null == o.troi ? 1 : O(o.troi), g = O(o.ha || 0), c = O(o.tu || 0), d = null == o.a ? 1 : o.a; _.t = r, _.A = (3 + 10 * f) * (1 - .75 * h) + 4 * (1 - s), _.w = l * (.32 + 1.5 * f) * (1 - .5 * h), _.xien = .025 * Math.sin(.45 * r) + Math.sin(9 * r) * f * .012 + .03 * h, _.bob = 2 * Math.sin(1.3 * r) + Math.sin(21 * r) * f * 1.5 + 8 * u, _.co = 1 - .1 * u, _.kY = 1 - .1 * h; var M = _.kY, p = d * (1 - .55 * u); a.save(), a.translate(Math.round(t), Math.round(e + _.bob)), 1 !== _.co && a.scale(_.co, _.co), a.imageSmoothingEnabled = !1, a.globalAlpha = p * (.45 + .25 * v), H(a, "bong", 10 + Math.round(D(0)), 16), i >= 1 && function (a, l, t, e, r, o) { var n = o >= 2 ? 4 : 2, i = D(206); a.fillStyle = "#dff6ff"; for (var f = 0; f < n; f++) {
        var h = (l * (.45 + .9 * t) + f / n) % 1, u = 252 + 170 * h, v = 10 + 86 * h, s = i * (1 - h);
        a.globalAlpha = r * (1 - h) * (.22 + .4 * t) * (1 - .7 * e);
        for (var g = 0; g < 7; g++) {
            var c = g / 6, b = Math.round(u + 34 * c), d = v * c;
            a.fillRect(b, Math.round(s - d), 4, 1), a.fillRect(b, Math.round(s + d), 4, 1);
        }
    } }(a, r, f, h, p, i), a.globalAlpha = p, a.imageSmoothingEnabled = !0; var y = r * _.w - 440 * _.k; H(a, "duoi", 200, D(200), 2.4 * Math.atan(G(206)) + .06 * Math.sin(y - .9) * (1 - h), 1, .9 + .1 * Math.cos(y)); var m = Math.sin(r * (1.5 + 5 * f)) * (.15 + .12 * f) * (1 - .7 * h) + .28 * h, S = G(-128); H(a, "vayB", -128, -46 * M + D(-128), S - m), H(a, "vayN", -128, 46 * M + D(-128), S + m); var A = .12 * Math.sin(2.1 * r + 1), k = G(46); H(a, "bungB", 46, -40 * M + D(46), k - A), H(a, "bungN", 46, 40 * M + D(46), k + A), g > .01 && H(a, "ham", -186 - 13 * g, D(-186), G(-186), 1, 1 + .16 * g), a.imageSmoothingEnabled = !1; var P = _.A * _.k + Math.abs(_.xien) + .001, T = Math.max(i >= 2 ? 4 : 8, Math.min(24, 2 * Math.floor(.5 / P))); K(a, C.than, n, C.than[0], C.than[1], T, p); var R = Math.max(.35 * (1 - v), 1 - s); if (u > .01 || R > .02) {
        var x = function () { if (B)
            return B; var a = C.than, l = a && b(a[2], a[3]); if (!l)
            return null; var t = l.getContext("2d"); t.drawImage(N, a[0], a[1], a[2], a[3], 0, 0, a[2], a[3]), t.globalCompositeOperation = "source-atop", t.fillStyle = "rgba(9,50,72,0.86)", t.fillRect(0, 0, a[2], a[3]), t.fillStyle = "rgba(130,210,236,0.2)"; for (var e = 0; e < a[2]; e += 14)
            for (var r = 7 * e % 11; r < a[3]; r += 11)
                t.fillRect(e, r, 6, 1); return B = l, l; }();
        x && K(a, C.than, x, 0, 0, 2 * T, p, function (a) { return Math.max(R, O(1.7 * u - (a - I) / 440 * .7)); });
    } h > .01 && C.bung && (a.globalAlpha = p * h * .72, K(a, C.bung, n, C.bung[0], C.bung[1], 2 * T, p * h * .72)), a.globalAlpha = p * (1 - .6 * R), a.imageSmoothingEnabled = !0; var W = Math.max(0, Math.sin(r * (2.2 + 3 * f))) * (1 - .6 * h) + .8 * c, w = G(-146), q = D(-146); H(a, "mangB", -146, q - 2.5 * W, w - .07 * W, 1, M), H(a, "mangN", -146, q + 2.5 * W, w + .07 * W, 1, M); for (var U = 0; U < E.length; U++) {
        var V = E[U], j = U >= 2 && U <= 5 ? "gai1" : 1 === U || 6 === U ? "gai2" : "gai3", z = .05 * Math.sin(2 * r + .5 * U) + f * Math.sin(11 * r + U) * .16 - .12 * h;
        H(a, j, V, D(V), Math.atan(G(V)) + z, 1 - .25 * h - .08 * f, M);
    } var F = G(-166), J = D(-166); return H(a, "sungB", -166, J - 17 * M, F, 1, M), H(a, "sungN", -166, J + 17 * M, F, 1, M), a.imageSmoothingEnabled = !1, i >= 1 && (a.globalCompositeOperation = "lighter", function (a, l, t, e, r, o) { var n = C.sang; if (n)
        for (var i = .32 + .9 * t, f = _.kY, h = n[3] / 2 * f, u = -n[5] / 2 * f, v = 0; v < n[2]; v += 16) {
            for (var s = n[2] - v < 16 ? n[2] - v : 16, g = (v - n[4]) / 2, c = g + s / 4, b = 0, d = 0; d < 2; d++) {
                var M = (c - ((l * i + .5 * d) % 1 * 520 - 274)) / 46, p = Math.exp(-M * M);
                p > b && (b = p);
            }
            var y = c < -150 ? .9 + .1 * Math.sin(4 * l) : .5 + .6 * b + .2 * t;
            e > 0 && (y *= 1 - .85 * e * (.5 + .5 * Math.sin(13 * l + .7 * v))), (y = y * o + .35 * r) <= .02 || (a.globalAlpha = y > 1 ? 1 : y, a.drawImage(N, n[0] + v, n[1], s, n[3], g, Math.round(2 * D(c)) / 2 + u, s / 2, h));
        } }(a, r, f, h, c, p * (.75 + .25 * v) * (1 - .5 * R)), a.globalCompositeOperation = "source-over"), i >= 1 && function (a, t, e, r, o) { var n, i, f, h, u, v = e.quay || 0, s = e.kiet || 0, g = O(e.lan || 0), c = null == e.troi ? 1 : O(e.troi), b = _.kY, d = r >= 2 ? 30 : 16; for (a.fillStyle = "#eefaff", n = 0; n < 2 * d; n++) {
        u = 1 & n ? 1 : -1, i = (n >> 1) / d * 426 - 224;
        var M = Math.sin(t * (2.6 + 7 * v) + 1.7 * n);
        M < .1 || (a.globalAlpha = o * (.35 + .5 * M) * (1 - .6 * g), h = L(i) * b + 1 + 1.5 * M, a.fillRect(Math.round(i), Math.round(D(i) + u * h), M > .65 ? 3 : 2, 1));
    } if (r >= 2 && s < .9)
        for (a.strokeStyle = "#cfefff", a.lineWidth = .5, n = 0; n < 6; n++)
            u = 1 & n ? 1 : -1, i = 40 * (f = (.55 * t + Y(n + 3)) % 1) - 136 + 10 * Y(n), a.globalAlpha = o * (1 - f) * .7, a.beginPath(), a.arc(i, D(i) + u * (L(i) * b + 3 + 8 * f), .8 + 2.6 * f, 0, l), a.stroke(); if (v > .05) {
        var p = r >= 2 ? 56 : 24;
        for (n = 0; n < p; n++) {
            f = (1.5 * t + Y(n)) % 1;
            var y, m, S, A, k = Y(n + 101);
            n % 3 ? (y = 236 + 40 * k, m = D(236) + 90 * (k - .5), S = 30 + 50 * k, A = 160 * (k - .5) + 260 * G(206)) : (u = 1 & n ? 1 : -1, m = D(y = 260 * k - 100) + u * L(y) * b, S = 30 * (k - .5), A = u * (30 + 50 * k)), a.globalAlpha = o * v * (1 - f), a.fillStyle = n % 4 ? "#f2fcff" : "#8fe6ff";
            var P = f < .25 ? 3 : f < .6 ? 2 : 1;
            a.fillRect(Math.round(y + S * f * 1.3), Math.round(m + A * f * 1.3 - 30 * Math.sin(f * Math.PI)), P + 1, P);
        }
    } if (c < 1) {
        var T = r >= 2 ? 48 : 22;
        for (n = 0; n < T; n++) {
            var R = Y(n + 7);
            (f = O(1.5 * c - .5 * R)) <= 0 || f >= 1 || (u = 1 & n ? 1 : -1, i = 410 * Y(n + 31) - 214, a.globalAlpha = o * (1 - f), a.fillStyle = n % 3 ? "#f4fdff" : "#9fe8ff", a.fillRect(Math.round(i + 20 * (R - .5) * f), Math.round(D(i) + u * (L(i) + 4 + 42 * f) - 30 * Math.sin(f * Math.PI)), f < .4 ? 3 : 2, 2));
        }
        a.globalAlpha = o * (1 - c) * .8, a.strokeStyle = "#f4fdff", a.lineWidth = 1.5, a.beginPath(), a.ellipse(0, 0, 250 + 170 * c, 70 + 60 * c, 0, 0, l), a.stroke(), a.globalAlpha = o * (1 - c) * .45, a.beginPath(), a.ellipse(0, 0, 210 + 120 * c, 56 + 40 * c, 0, 0, l), a.stroke();
    } if (g > .05) {
        a.strokeStyle = "#d8f4ff", a.lineWidth = .75;
        var x = r >= 2 ? 16 : 8;
        for (n = 0; n < x; n++) {
            f = (1.1 * t + Y(n + 50)) % 1;
            var C = D(i = 400 * Y(n + 77) - 214) + (Y(n + 13) - .5) * L(i) * 1.6;
            a.globalAlpha = o * g * (1 - f), a.beginPath(), a.arc(i, C, 1 + 4 * f, 0, l), a.stroke();
        }
    } }(a, r, o, i, p), c > .01 && function (a, t, e, r) { var o, n = -240, i = D(I); a.fillStyle = "#cff6ff"; var f = r >= 2 ? 14 : 7; for (o = 0; o < f; o++) {
        var h = (1.8 * t + Y(o + 9)) % 1, u = Y(o + 21) * l + 1.5 * t, v = 70 * (1 - h) + 6;
        a.globalAlpha = e * h * .9, a.fillRect(Math.round(n + Math.cos(u) * v * 1.3), Math.round(i + Math.sin(u) * v * .7), h > .6 ? 3 : 2, 1);
    } a.globalCompositeOperation = "lighter", a.globalAlpha = e; var s = a.createRadialGradient(n, i, 0, n, i, 10 + 18 * e); s.addColorStop(0, "rgba(240,252,255,0.95)"), s.addColorStop(.35, "rgba(120,220,255,0.6)"), s.addColorStop(1, "rgba(40,140,255,0)"), a.fillStyle = s, a.fillRect(-270, i - 30, 60, 60), a.globalCompositeOperation = "source-over"; }(a, r, c, i), o.moc && i >= 1 && function (a, t, e) { var r = e.c || 0; if (!(r < .45)) {
        var o = e.x / _.co, n = (e.y - _.bob) / _.co, i = Math.floor(20 * t), f = 2 + Math.round(5 * r);
        a.globalCompositeOperation = "lighter";
        for (var h = 0; h < f; h++) {
            var u = Y(13 * i + h) * l, v = 3 + Y(7 * i + h) * (6 + 10 * r);
            a.globalAlpha = .5 + .5 * r, a.fillStyle = h % 2 ? "#fff2b0" : "#ffd36a", a.fillRect(Math.round(o + Math.cos(u) * v), Math.round(n + Math.sin(u) * v * .6), 2, 1);
        }
        a.globalAlpha = .35 + .35 * r, a.fillStyle = "#fff6d0", a.fillRect(Math.round(o) - 1, Math.round(n) - 1, 3, 3), a.globalCompositeOperation = "source-over";
    } }(a, r, o.moc), a.restore(), !0; }
    var V = 1300;
    function j(a) { return { x: a.x + -238 * _.co, y: a.y + Z(-238) }; }
    function z(a, l) { var t = l ? l(a.id) : null; return t ? { x: t.x, y: t.y } : { x: a.x, y: a.y }; }
    function F(a, l, t) { var e = l.x - a.x, r = l.y - 26 - a.y, o = 50 + .22 * Math.sqrt(e * e + r * r); return { x: a.x + e * t, y: a.y + r * t - Math.sin(t * Math.PI) * o, vx: e, vy: r - Math.cos(t * Math.PI) * Math.PI * o }; }
    function J(a, t, e, r, o, n, i, f) { a.save(), a.translate(t, e), a.rotate(Math.atan2(o, r)), a.globalAlpha = f; var h = 3.4 * i; a.fillStyle = "#082a46", a.beginPath(), a.moveTo(.3 * i, -i - 1.5), a.quadraticCurveTo(.5 * -h, .7 * -i, -h - 2, 0), a.quadraticCurveTo(.5 * -h, .7 * i, .3 * i, i + 1.5), a.closePath(), a.fill(), a.fillStyle = "#2a8fd6", a.beginPath(), a.moveTo(.2 * i, .82 * -i), a.quadraticCurveTo(.45 * -h, .5 * -i, .92 * -h, 0), a.quadraticCurveTo(.45 * -h, .5 * i, .2 * i, .82 * i), a.closePath(), a.fill(), a.fillStyle = "#9fe2ff", a.beginPath(), a.moveTo(0, .3 * -i), a.quadraticCurveTo(.4 * -h, .12 * -i, .7 * -h, 0), a.quadraticCurveTo(.4 * -h, .12 * i, 0, .3 * i), a.closePath(), a.fill(), a.fillStyle = "#082a46", a.beginPath(), a.ellipse(0, 0, 1.18 * i + 1.5, i + 1.5, 0, 0, l), a.fill(), a.fillStyle = "#2f9be2", a.beginPath(), a.ellipse(0, 0, 1.18 * i, i, 0, 0, l), a.fill(), a.fillStyle = "#86d6ff", a.beginPath(), a.ellipse(.28 * i, .08 * -i, .78 * i, .66 * i, 0, 0, l), a.fill(), a.fillStyle = "#f2fdff", a.beginPath(), a.ellipse(.42 * i, .12 * -i, .36 * i, .3 * i, 0, 0, l), a.fill(), a.strokeStyle = "rgba(226,250,255,0.85)", a.lineWidth = 1; for (var u = 0; u < 2; u++) {
        var v = 14 * n + u * Math.PI;
        a.beginPath(), a.ellipse(0, 0, .82 * i, .62 * i, 0, v, v + 1.9), a.stroke();
    } a.strokeStyle = "rgba(255,255,255,0.9)", a.lineWidth = 1.5, a.beginPath(), a.arc(.6 * i, 0, 1.25 * i, -1.05, 1.05), a.stroke(), a.restore(); }
    function Q(a, t, e, r, o, n) { var i, f, h; a.save(), a.globalAlpha = .55 * (1 - r); var u = a.createRadialGradient(t, e - 10, 0, t, e - 10, 26 + 22 * r); u.addColorStop(0, "rgba(225,248,255,0.95)"), u.addColorStop(1, "rgba(120,200,240,0)"), a.fillStyle = u, a.fillRect(t - 50, e - 60, 100, 100), a.strokeStyle = "#effbff", a.lineWidth = 2, a.globalAlpha = .9 * (1 - r), a.beginPath(), a.ellipse(t, e, 12 + 58 * r, .42 * (12 + 58 * r), 0, 0, l), a.stroke(), a.lineWidth = 1, a.globalAlpha = .55 * (1 - r), a.beginPath(), a.ellipse(t, e, 6 + 30 * r, .42 * (6 + 30 * r), 0, 0, l), a.stroke(); var v = 40 * Math.sin(Math.min(1, 1.5 * r) * Math.PI), s = n >= 2 ? 14 : 9; for (i = 0; i < s; i++) {
        h = i / s * l + .2, f = v * (.6 + .4 * Y(o + i));
        var g = t + Math.cos(h) * (10 + 12 * r), c = e + Math.sin(h) * (5 + 6 * r), b = t + Math.cos(h) * (16 + 22 * r), d = c - f;
        a.globalAlpha = 1 - .8 * r, a.fillStyle = "#0f4a74", a.beginPath(), a.moveTo(g - 4, c), a.lineTo(b, d - 1.5), a.lineTo(g + 4, c), a.closePath(), a.fill(), a.fillStyle = i % 3 ? "#bff0ff" : "#f4fdff", a.beginPath(), a.moveTo(g - 2.5, c), a.lineTo(b, d), a.lineTo(g + 2.5, c), a.closePath(), a.fill();
    } var M = n >= 2 ? 18 : 10; for (i = 0; i < M; i++) {
        h = Y(o + 40 + i) * l;
        var p = 20 + 34 * Y(o + 80 + i), y = t + Math.cos(h) * p * r, m = e + Math.sin(h) * p * .45 * r - Math.sin(r * Math.PI) * (22 + 20 * Y(o + i));
        a.globalAlpha = 1 - r, a.fillStyle = i % 4 ? "#dff7ff" : "#7fd0ff", a.fillRect(Math.round(y), Math.round(m), r < .4 ? 3 : 2, 2);
    } r < .18 && (a.globalAlpha = 1 - r / .18, a.fillStyle = "#ffffff", a.beginPath(), a.ellipse(t, e - 8, 14, 10, 0, 0, l), a.fill()), a.restore(); }
    function Z(a) { return D(a) * _.co + _.bob; }
    var $ = [-12, -10, -46, -34, -92, -44, -150, -38, -178, -22], aa = [-172, -6, -158, 10, -140, 24, -120, 34, -100, 40, -80, 44, -60, 40, -42, 32, -26, 22, -14, 12];
    function la(a, l, t) { function e(a, e) { var r = Math.min(1, Math.abs(a) / 178); return [l * a * (.9 + .1 * Math.cos(1.4 * t)), e - 46 * t * r * r]; } var r, o, n = []; for (r = 0; r < $.length; r += 2)
        o = e($[r], $[r + 1]), n.push(o[0], o[1]); var i = []; for (r = 0; r < aa.length; r += 2) {
        if (o = e(aa[r], aa[r + 1]), r > 0) {
            var f = e((aa[r] + aa[r - 2]) / 2, (aa[r + 1] + aa[r - 1]) / 2 - 7);
            n.push(f[0], f[1]);
        }
        n.push(o[0], o[1]), i.push(o);
    } p(a, n, u, c, 2); var h = [], b = e(-12, -10); for (h.push(b[0], b[1]), r = 2; r < $.length - 2; r += 2)
        o = e(.85 * $[r], .7 * $[r + 1] + 4), h.push(o[0], o[1]); for (r = aa.length - 2; r >= 6; r -= 2)
        o = e(.8 * aa[r], .55 * aa[r + 1] - 6), h.push(o[0], o[1]); for (p(a, h, v), a.strokeStyle = c, a.lineWidth = 1, a.beginPath(), r = 0; r < i.length; r++) {
        var d = r / (i.length - 1), M = e(134 * d - 150, 26 * d - 36);
        a.moveTo(M[0], M[1]), a.lineTo(i[r][0], i[r][1]);
    } for (a.stroke(), a.strokeStyle = c, a.lineWidth = 2, a.beginPath(), r = 0; r < 3; r++) {
        var y = e(12 * r - 176, 13 * r - 20), m = e(10 * r - 146, 10 * r - 18);
        a.moveTo(y[0], y[1]), a.lineTo(m[0], m[1]);
    } for (a.stroke(), r = 0; r < i.length - 2; r++) {
        var S = i[r], A = e(.93 * aa[2 * r] + 2, aa[2 * r + 1] - 9);
        p(a, [S[0], S[1], A[0] - 4 * l, A[1], A[0] + 4 * l, A[1] + 3], r % 2 ? s : g);
    } for (a.strokeStyle = "#7fa8ff", a.lineWidth = 2, a.beginPath(), o = e($[0], $[1]), a.moveTo(o[0], o[1]), r = 2; r < $.length; r += 2)
        o = e($[r], $[r + 1] + 2), a.lineTo(o[0], o[1]); a.stroke(); }
    function ta(a, l, t) { var e = Math.sin(5.2 * (t.dap || 0)); a.save(), a.translate(190, 140); for (var r = -2; r <= 2; r++) {
        var o = 9 * r, n = 26 * r + 5 * Math.sin(3 * l + r), i = 150 - 14 * Math.abs(r);
        p(a, [o - 4, 26, o + 4, 26, n + 6, i - 14, n, i, n - 6, i - 14], r % 2 ? v : u, c), p(a, [n - 5, i - 16, n, i - 24, n + 5, i - 16, n, i - 6], s, g), a.fillStyle = c, a.fillRect(n - 1, i - 17, 2, 3);
    } la(a, 1, e), la(a, -1, e), p(a, [0, -38, 13, -16, 11, 18, 0, 34, -11, 18, -13, -16], "#1c2766", c, 2); for (var f = 0; f < 4; f++) {
        var h = 9 * f - 14, b = 9 - 1.5 * f;
        p(a, [-b, h, 0, h + 6, b, h, 0, h + 3], f % 2 ? s : g);
    } p(a, [-7, -36, -11, -46, -6, -56, 0, -60, 6, -56, 11, -46, 7, -36], u, c, 2), p(a, [-5, -56, 0, -60, 5, -56, 3, -50, -3, -50], v), p(a, [-4, -58, 0, -78, 4, -58, 1, -62], s, g, 1); for (var d = -1; d <= 1; d += 2)
        p(a, [4 * d, -56, 24 * d, 2 * Math.sin(4 * l + d) - 72, 12 * d, -60, 30 * d, -62, 8 * d, -52], s, g), p(a, [2 * d, -50, 7 * d, -53, 8 * d, -48], "#fffbe8"), a.fillStyle = "#ff6a2e", a.fillRect(d > 0 ? 5 : -6, -51, 1, 1); a.restore(); }
    a.VanCanCon = { ve: function (a, l, t, e, r) { (null == (r = r || {}).tier ? 2 : r.tier) > 0 && "undefined" != typeof document && U(a, l, t, e, r) || R(a, l, t, e, r); }, veBang: function (a, l, t, e, r) { if (r = r || {}, "undefined" != typeof document) {
            M || (M = b(380, 320));
            var o = M.getContext("2d");
            o.setTransform(1, 0, 0, 1, 0, 0), o.clearRect(0, 0, 380, 320), o.imageSmoothingEnabled = !1, ta(o, e, r);
            var n = null == r.co ? 1 : r.co;
            a.save(), a.imageSmoothingEnabled = !1, a.globalAlpha = null == r.a ? 1 : r.a;
            var i = a.createRadialGradient(l, t - 20 * n, 0, l, t - 20 * n, 260 * n);
            i.addColorStop(0, "rgba(255,224,138,0.55)"), i.addColorStop(1, "rgba(255,224,138,0)"), a.fillStyle = i, a.fillRect(l - 260 * n, t - 280 * n, 520 * n, 520 * n), a.drawImage(M, Math.round(l - 380 * n), Math.round(t - 320 * n), Math.round(760 * n), Math.round(640 * n)), a.restore();
        } }, veXoay: function (a, t, e, r, o, n) { if (n > 0) {
            a.save(), a.globalAlpha = n;
            for (var i = 0; i < 4; i++)
                for (var f = 0; f < 26; f++) {
                    var h = f / 26, u = i * l / 4 + 5.2 * h - 1.8 * r, v = o * (1 - .85 * h);
                    a.fillStyle = f % 3 ? "rgba(220,244,252,0.55)" : "rgba(255,255,255,0.85)", a.fillRect(Math.round(t + Math.cos(u) * v), Math.round(e + Math.sin(u) * v * .45), 3, 2);
                }
            a.globalAlpha = .35 * n, a.fillStyle = "#02101c", a.beginPath(), a.ellipse(t, e, .35 * o, .16 * o, 0, 0, l), a.fill(), a.restore();
        } }, veSong: function (a, t, e, r, o) { if (r > 0 && r < 1) {
            var n = o * r;
            a.save(), a.globalAlpha = .8 * (1 - r), a.strokeStyle = "#f4fdff", a.lineWidth = 2, a.beginPath(), a.ellipse(t, e, n, .45 * n, 0, 0, l), a.stroke(), a.globalAlpha = .45 * (1 - r), a.beginPath(), a.ellipse(t, e, .86 * n, .39 * n, 0, 0, l), a.stroke(), a.restore();
        } }, nap: function () { X(); }, lechLung: Z, PATH: x, trangThaiDon: function (a, l) { for (var t = 0, e = 0, r = 0; r < a.length; r++) {
            var o = a[r], n = l - o.t0;
            if (!(n < 0))
                if (n < o.tu) {
                    var i = n / o.tu, f = o.muc.length > 1 ? 1 : .8;
                    e = Math.max(e, i), t = Math.max(t, Math.min(1, 2.2 * i) * f);
                }
                else
                    n < o.tu + 320 && (t = Math.max(t, 1 - (n - o.tu) / 320));
        } return { ha: t, tu: e }; }, veDonNen: function (a, t, e, r, o, n, i) { for (var f = 0; f < o.length; f++) {
            var h = o[f];
            if (!(n >= h.t0 + h.tu + h.bay || n < h.t0))
                for (var u = (n - h.t0) / (h.tu + h.bay), v = 0; v < h.muc.length; v++) {
                    var s = z(h.muc[v], i), g = s.x - t, c = s.y - e, b = 24 - 12 * u;
                    a.save(), a.globalAlpha = .25 + .35 * u, a.fillStyle = "#2a8fd6", a.beginPath(), a.ellipse(g, c, b, .42 * b, 0, 0, l), a.fill(), a.globalAlpha = .6 + .4 * u, a.strokeStyle = "#cff4ff", a.lineWidth = 1.5;
                    for (var d = 0; d < 4; d++) {
                        var M = 3 * r + d * l / 4;
                        a.beginPath(), a.ellipse(g, c, b, .42 * b, 0, M, M + 1.1), a.stroke();
                    }
                    a.restore();
                }
        } }, veDonTren: function (a, l, t, e, r, o, n, i) { for (var f = 0; f < r.length; f++) {
            var h = r[f], u = h.t0 + h.tu, v = u + h.bay;
            if (!(o < u || o > v + V))
                for (var s = j(h), g = 0; g < h.muc.length; g++) {
                    var c = z(h.muc[g], n), b = h.t0 % 997 + 131 * g;
                    if (o < v) {
                        var d, M = (o - u) / h.bay;
                        for (d = 1; d <= (i >= 2 ? 7 : 4); d++) {
                            var p = M - .04 * d;
                            if (p <= 0)
                                break;
                            var y = F(s, c, p);
                            a.globalAlpha = .9 * (1 - d / 8), a.fillStyle = d % 2 ? "#cfefff" : "#6fc4f2", a.fillRect(Math.round(y.x - l + 6 * (Y(b + d) - .5)), Math.round(y.y - t + 6 * (Y(b + d + 9) - .5)), 2, 2);
                        }
                        var m = F(s, c, M);
                        J(a, m.x - l, m.y - t, m.vx, m.vy, e, h.muc.length > 1 ? 10 : 12, 1);
                    }
                    else {
                        var S = (o - v) / 650;
                        S < 1 && Q(a, c.x - l, c.y - t, S, b, i);
                        var A = (o - v) / V;
                        for (a.save(), a.fillStyle = "#7fd0ff", d = 0; d < 5; d++) {
                            var k = (2.4 * A + Y(b + d + 20)) % 1;
                            a.globalAlpha = (1 - A) * (1 - k), a.fillRect(Math.round(c.x - l - 10 + 5 * d), Math.round(c.y - t - 40 + 34 * k), 1, 2);
                        }
                        a.restore();
                    }
                }
        } a.globalAlpha = 1; }, donCon: function (a, l) { return a.filter(function (a) { return l < a.t0 + a.tu + a.bay + V; }); }, _veKhoi: J, _veNo: Q, _veConLop: T, _veBangLop: ta, _ve2: U, _veCu: R };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #476: VanCanVFX, w, h, d
// ============================================================================
!function (a) {
    "use strict";
    var t = a.VanCanVFX = {}, l = 2 * Math.PI, f = [0, 0, 0], i = [255, 255, 255];
    function r(a) { return a < 0 ? 0 : a > 1 ? 1 : a; }
    function n(a) { if (Array.isArray(a))
        return a; 3 === (a = String(a || "#888888").replace("#", "")).length && (a = a.charAt(0) + a.charAt(0) + a.charAt(1) + a.charAt(1) + a.charAt(2) + a.charAt(2)); var t = parseInt(a, 16) || 0; return [t >> 16 & 255, t >> 8 & 255, 255 & t]; }
    function e(a, t, l) { return l = r(l), [a[0] + (t[0] - a[0]) * l, a[1] + (t[1] - a[1]) * l, a[2] + (t[2] - a[2]) * l]; }
    function o(a, t) { return e(a, f, t); }
    function h(a, t) { return e(a, i, t); }
    function u(a, t) { return "rgba(" + (0 | a[0]) + "," + (0 | a[1]) + "," + (0 | a[2]) + "," + (null == t ? 1 : t) + ")"; }
    function c(a, t, l) { var f = 374761393 * a + 668265263 * t + 2246822519 * (0 | l) | 0; return (((f = Math.imul(f ^ f >>> 13, 1274126177)) ^ f >>> 16) >>> 0) / 4294967296; }
    function M() { return a.Quality ? a.Quality.tier : 2; }
    function d() { return a.VanCan; }
    function v(a, t, l, f, i) { t = Math.round(t), l = Math.round(l), f = Math.round(f), i = Math.round(i); for (var r = Math.abs(f - t), n = -Math.abs(i - l), e = t < f ? 1 : -1, o = l < i ? 1 : -1, h = r + n, u = 0; a.fillRect(t, l, 1, 1), !(t === f && l === i || ++u > 900);) {
        var c = 2 * h;
        c >= n && (h += n, t += e), c <= r && (h += r, l += o);
    } }
    function s(a, t, l, f, i, r) { var n, e, o = t.length, h = t[0].length, u = Math.round(l - h / 2), c = Math.round(f - o / 2); if (r)
        for (a.fillStyle = r, e = 0; e < o; e++)
            for (n = 0; n < h; n++)
                "#" === t[e].charAt(n) && (a.fillRect(u + n - 1, c + e, 1, 1), a.fillRect(u + n + 1, c + e, 1, 1), a.fillRect(u + n, c + e - 1, 1, 1), a.fillRect(u + n, c + e + 1, 1, 1)); for (a.fillStyle = i, e = 0; e < o; e++)
        for (n = 0; n < h; n++)
            "#" === t[e].charAt(n) && a.fillRect(u + n, c + e, 1, 1); }
    function g(a, t) { this.w = a, this.h = t, this.d = new Uint8ClampedArray(a * t * 4), this.m = new Uint8Array(a * t); }
    function y(a, t) { for (var l = 0; l < a.m.length; l++) {
        var f = 4 * l;
        a.m[l] && (8 !== a.m[l] ? (a.d[f] = t[0], a.d[f + 1] = t[1], a.d[f + 2] = t[2]) : a.d[f + 3] = 0);
    } }
    g.prototype.dat = function (a, t, l, f, i) { if (a = Math.floor(a), t = Math.floor(t), !(a < 0 || t < 0 || a >= this.w || t >= this.h)) {
        var r = t * this.w + a, n = 4 * r;
        this.d[n] = l[0], this.d[n + 1] = l[1], this.d[n + 2] = l[2], this.d[n + 3] = null == f ? 255 : f, this.m[r] = i || 1;
    } }, g.prototype.xoa = function (a, t) { if (a = Math.floor(a), t = Math.floor(t), !(a < 0 || t < 0 || a >= this.w || t >= this.h)) {
        var l = t * this.w + a;
        this.d[4 * l + 3] = 0, this.m[l] = 0;
    } }, g.prototype.xoaEll = function (a, t, l, f) { for (var i = Math.floor(t - f); i <= Math.ceil(t + f); i++)
        for (var r = Math.floor(a - l); r <= Math.ceil(a + l); r++) {
            var n = (r + .5 - a) / l, e = (i + .5 - t) / f;
            n * n + e * e <= 1 && this.xoa(r, i);
        } }, g.prototype.co = function (a, t) { return a >= 0 && t >= 0 && a < this.w && t < this.h && this.m[t * this.w + a] > 0 && 8 !== this.m[t * this.w + a]; }, g.prototype.ell = function (a, t, l, f, i, r, n) { if (!(l <= 0 || f <= 0))
        for (var e = Math.floor(t - f); e <= Math.ceil(t + f); e++)
            for (var o = Math.floor(a - l); o <= Math.ceil(a + l); o++) {
                var h = (o + .5 - a) / l, u = (e + .5 - t) / f;
                h * h + u * u <= 1 && this.dat(o, e, i, r, n);
            } }, g.prototype.chu = function (a, t, l, f, i, r, n) { for (var e = 0; e < f; e++)
        for (var o = 0; o < l; o++)
            this.dat(a + o, t + e, i, r, n); }, g.prototype.net = function (a, t, l, f, i, r, n) { for (var e = Math.max(1, Math.ceil(2 * Math.max(Math.abs(l - a), Math.abs(f - t)))), o = 0; o <= e; o++) {
        var h = a + (l - a) * o / e, u = t + (f - t) * o / e;
        r > 1 ? this.chu(h - (r - 1) / 2, u - (r - 1) / 2, r, r, i, 255, n || 3) : this.dat(h, u, i, 255, n || 3);
    } }, g.prototype.vien = function (a) { var t, l, f = this.w, i = this.h, r = []; for (l = 0; l < i; l++)
        for (t = 0; t < f; t++)
            this.m[l * f + t] || (this.co(t - 1, l) || this.co(t + 1, l) || this.co(t, l - 1) || this.co(t, l + 1)) && r.push(t, l); for (var n = 0; n < r.length; n += 2)
        this.dat(r[n], r[n + 1], a, 255, 9); }, g.prototype.quang = function (a, t, l) { var f, i, r, n, e = this.w, o = this.h, h = []; for (i = 0; i < o; i++)
        for (f = 0; f < e; f++)
            if (!this.m[i * e + f]) {
                var u = 99;
                for (n = -t; n <= t; n++)
                    for (r = -t; r <= t; r++)
                        if (this.co(f + r, i + n)) {
                            var c = Math.sqrt(r * r + n * n);
                            c < u && (u = c);
                        }
                u <= t && h.push(f, i, u);
            } for (var M = 0; M < h.length; M += 3)
        this.dat(h[M], h[M + 1], a, Math.round(l * (1 - (h[M + 2] - 1) / (t + .5))), 8); };
    var b = { thanh_lan_ngu: { h: .21, dau: "nhon", duoi: "re", lung: "thap", van: "vay", vn: .16 }, bach_dieu: { h: .15, dau: "nhon", duoi: "re", lung: "thap", van: "bac", vn: .12, dai: 1.06 }, hoang_thich: { h: .25, dau: "tu", duoi: "quat", lung: "gai", van: "soc", vn: .2 }, hac_ly: { h: .24, dau: "tu", duoi: "re", lung: "thap", van: "vay", vn: .18, rau: 2, dRau: .16, rauKieu: "truoc" }, ngan_tuyen: { h: .18, dau: "nhon", duoi: "re", lung: "thap", van: "tuyen", vn: .15 }, hong_vi_ly: { h: .23, dau: "tu", duoi: "dai", lung: "buom", van: "vay", vn: .2, rau: 1, dRau: .12, rauKieu: "truoc" }, thanh_phong_ngu: { h: .17, dau: "nhon", duoi: "luoi", lung: "thap", van: "gio", vn: .5, canh: !0 }, thiet_tu_niem: { h: .2, dau: "det", duoi: "quat", lung: "thap", van: "tron", vn: .16, rau: 4, dRau: .48, rauKieu: "truoc", matNho: !0, tren: .82, duoiB: .9, duoiDai: !0, mauRau: "#a8b2bc" }, huyet_nha_ngu: { h: .31, dau: "tu", duoi: "re", lung: "gai", van: "dom", vn: .18, nanh: !0, mat: "xech", duoiB: 1.22 }, hac_giap_yeu_ngu: { h: .2, dau: "nhon", duoi: "luoi", lung: "giap", van: "giap", vn: .2, mat: "xech" }, xich_giao_ngu: { h: .15, dau: "giao", duoi: "giao", lung: "bom", van: "lan", vn: .22, sung: !0, rau: 2, dRau: .45, rauKieu: "sau", mat: "xech", dai: 1.1, mauRau: "#ffd27a", nanh: !0 }, bich_lan_giao: { h: .15, dau: "giao", duoi: "giao", lung: "bom", van: "lan", vn: .22, sung: !0, rau: 2, dRau: .45, rauKieu: "sau", mat: "xech", dai: 1.1, mauRau: "#e8fff0", nanh: !0 } }, R = { h: .2, dau: "nhon", duoi: "re", lung: "thap", van: "vay", vn: .16 };
    function m(a, t, f, u) { var M = n(a.than), d = n(a.vay), v = n(a.bung), s = a.sang ? n(a.sang) : null, y = .74 * f * (t.dai || 1), b = f * ("dai" === t.duoi ? .44 : "giao" === t.duoi ? .4 : .28), R = Math.max(2, t.h * y), m = t.tren || 1, S = t.duoiB || 1, p = t.rau ? (t.dRau || .2) * y : 0, x = Math.ceil("truoc" === t.rauKieu ? .9 * p : 1) + 2, A = .08 * y, k = ({ thap: .45, gai: .8, buom: 1, giap: .4, bom: .6 }[t.lung] || .45) * R + (t.sung ? 1.7 * R : 0), w = (t.canh ? 1.2 * R : 0) + ("sau" === t.rauKieu ? .35 * p : 0) + .35 * R * S, P = Math.ceil(x + y + b + 4), _ = Math.ceil(R * (m + S) + k + w + 2 * A + 8), I = new g(P, _), C = P - x - 1, q = Math.round(3 + k + A + R * m), G = u >= 0 ? u / 6 * l : 0, N = u >= 0 ? A : 0; function D(a) { return q + N * (Math.sin(G + 3.2 * a) * a * a - .15 * Math.sin(G) * (1 - a)); } var W = "det" === t.dau ? .38 : "tu" === t.dau ? .6 : "giao" === t.dau ? 1 : .85, T = "giao" === t.dau ? .42 : .22; function E(a) { if (a <= 0)
        return 0; if ("giao" === t.dau && a < .3)
        return a < .17 ? .42 + a / .17 * .22 : .64 + .36 * Math.sin((a - .17) / .13 * Math.PI / 2); if (a < .3)
        return Math.pow(Math.sin(a / .3 * Math.PI / 2), W); if (a >= 1)
        return T; var l = (a - .3) / .7; return 1 - (1 - T) * l * l; } var B, Y, K, U, O, V = Math.max(2, .075 * y); function F(a, l, f, i) { var r; r = l < -.4 ? e(M, o(d, .1), (-l - .4) / .6 * .85) : l > .3 ? e(M, v, (l - .3) / .4) : M, l > -.62 && l < -.34 && (r = h(r, .16)), l > .86 && (r = o(r, .18)); var n, u, g = t.van; if (a > .2 && a < .97)
        if ("vay" === g || "bac" === g || "lan" === g)
            n = Math.floor((i - D(a) + 3 * R) / (.8 * V)), u = ((C - f) / V + .5 * (1 & n)) % 1, l > -.85 && l < .72 && (u < .2 ? r = "lan" === g && s ? e(r, s, .6) : o(r, "bac" === g ? .1 : .22) : u > .72 && (r = h(r, "bac" === g ? .2 : .08))), "bac" === g && Math.abs(l + .05) < .1 && (r = h(r, .35));
        else if ("soc" === g)
            (5.5 * a + .15) % 1 < .3 && l < .4 && (r = e(r, o(d, .2), .65));
        else if ("tuyen" === g)
            s && Math.abs(l - .02) < .13 ? r = e(h(s, .4), s, Math.abs(l - .02) / .13) : (n = Math.floor((i - D(a) + 3 * R) / (.8 * V)), ((C - f) / V + .5 * (1 & n)) % 1 < .18 && l > -.8 && l < .6 && (r = o(r, .12)));
        else if ("gio" === g)
            Math.sin(22 * a - 5 * l) > .8 && l < .4 && (r = h(s || r, .3));
        else if ("tron" === g)
            c(f >> 1, i >> 1, 77) < .12 && l < .3 && (r = o(r, .16));
        else if ("dom" === g)
            c(f >> 1, i >> 1, 41) < .14 && l < .2 && (r = o(r, .35)), l > .22 && (r = e(r, [214, 44, 38], .55));
        else if ("giap" === g) {
            var b = (8 * a + .3) % 1;
            b < .1 ? r = s ? e(r, s, .5) : h(r, .3) : b > .86 && (r = o(r, .28)), Math.abs(l + .15) < .12 && 16 * a % 1 < .5 && (r = h(r, .35));
        } return Math.abs(a - (.2 + l * l * .05)) * y < .7 && l > -.65 && l < .6 && (r = o(r, .32)), a < .035 && Math.abs(l - .12) < .18 && (r = o(r, .55)), "giao" === t.dau && (a < .15 && Math.abs(l - .22) < .12 && (r = o(r, .6)), Math.abs(a - .035) * y < 1 && Math.abs(l + .35) < .15 && (r = o(r, .5)), a > .17 && a < .3 && l > -.2 && l < .5 && a * y % 3 < 1 && (r = o(r, .12))), r; } function H(a, l, f, i) { var n = d; return "bom" === t.lung && !i || "giao" === t.duoi && i ? n = e(d, s || h(d, .4), .85 * r(a)) : s && a > .55 ? n = e(n, s, (a - .55) / .45 * .7) : a > .7 && (n = h(n, .15)), (i ? f : l) % 3 == 0 && (n = o(n, .18)), n; } function X(a) { var l = t.lung || "thap"; return "thap" === l ? a < .34 || a > .62 ? 0 : .42 * Math.sin((a - .34) / .28 * Math.PI) * R : "gai" === l ? a < .26 || a > .66 ? 0 : Math.sin((a - .26) / .4 * Math.PI) * (.45 + .55 * Math.abs(Math.sin((a - .26) * y * .55))) * .8 * R : "buom" === l ? a < .22 || a > .78 ? 0 : .95 * Math.pow(Math.sin((a - .22) / .56 * Math.PI), .55) * R : "giap" === l ? a < .14 || a > .92 ? 0 : .38 * Math.max(0, 1 - 13 * (a - .14) % 1 * 1.6) * R : a < .3 || a > .97 ? 0 : .52 * (.35 + .65 * Math.abs(Math.sin(26 * a + .5 * G))) * R * (1 - .35 * a); } function L(a) { return t.duoiDai ? a < .5 || a > .95 ? 0 : .26 * Math.sin((a - .5) / .45 * Math.PI) * R : a > .42 && a < .54 ? .3 * Math.sin((a - .42) / .12 * Math.PI) * R : a > .68 && a < .84 ? .28 * Math.sin((a - .68) / .16 * Math.PI) * R : 0; } function Q(a) { var l, f = t.duoi, i = 0; return "re" === f ? (l = (.25 + .95 * a) * R * .9, a > .42 && (i = (a - .42) / .58 * l * .8)) : "quat" === f ? (l = (.28 + .72 * a) * R * .85, a > .82 && (l *= Math.sqrt(Math.max(0, 1 - (a - .82) / .18 * .6)))) : "luoi" === f ? (l = (.2 + 1.15 * Math.pow(a, .75)) * R, a > .25 && (i = Math.pow((a - .25) / .75, .8) * l * .9)) : "dai" === f ? (l = (.3 + .95 * a) * R * (1 + .18 * Math.sin(10 * a + G)), a > .55 && (i = (a - .55) / .45 * l * .55)) : (l = (.3 + .8 * a) * R * (.72 + .28 * Math.abs(Math.sin(11 * a + G))), a > .6 && (i = (a - .6) / .4 * l * .5)), [l, i]; } for (Y = 0; Y < _; Y++)
        for (B = 0; B < P; B++)
            if (!((K = (C - B + .5) / y) < 0 || K > 1 + b / y))
                if (K <= 1) {
                    var j = E(K), z = j * R * m, J = j * R * S;
                    if (O = Y + .5 - D(K), j > 0 && O >= -z && O <= J) {
                        I.dat(B, Y, F(K, O < 0 ? O / z : O / J, B, Y), 255, 1);
                        continue;
                    }
                    if (O < -z) {
                        var Z = X(K);
                        Z > 0 && O >= -z - Z && I.dat(B, Y, H((-z - O) / Z, B, Y, !1), 232, 2);
                        continue;
                    }
                    var $ = L(K);
                    $ > 0 && O > J && O <= J + $ && I.dat(B, Y, H((O - J) / $, B, Y, !1), 220, 2);
                }
                else {
                    U = (K - 1) * y / b;
                    var aa = D(1) + .7 * N * Math.sin(G + 3.4) * U, ta = Q(U), la = Math.abs(Y + .5 - aa);
                    la <= ta[0] && la >= ta[1] && I.dat(B, Y, H(U, B, Y, !0), "dai" === t.duoi ? Math.round(240 - 90 * U) : 236, 2);
                } var fa = .24, ia = t.vn || .16, ra = u >= 0 ? .15 * Math.sin(2 * G) : 0; for (B = Math.floor(C - (fa + ia) * y); B <= Math.ceil(C - fa * y); B++) {
        var na = ((K = (C - B + .5) / y) - fa) / ia;
        if (!(na < 0 || na > 1)) {
            var ea = D(K) + E(K) * R * S * (.15 + ra) + na * R * (t.canh ? 1.2 : .65), oa = (1 - na) * R * (t.canh ? .45 : .24) + .5;
            for (Y = Math.floor(ea - oa); Y <= Math.ceil(ea + oa); Y++)
                Math.abs(Y + .5 - ea) <= oa && I.dat(B, Y, H(na, B, Y, !0), t.canh ? 225 : 210, 2);
        }
    } var ha, ua, ca = "det" === t.dau ? .09 : "giao" === t.dau ? .2 : .12, Ma = C - ca * y, da = D(ca) - E(ca) * R * m * ("det" === t.dau ? .55 : .32), va = Math.max(1, y * (t.matNho ? .028 : .042)); if ("xech" === t.mat) {
        var sa = s ? h(s, .25) : [255, 214, 106], ga = Math.ceil(1.8 * va);
        for (ha = -ga; ha <= ga; ha++) {
            var ya = .62 * va * (1 - Math.pow(ha / (1.9 * va), 2));
            for (ua = -Math.ceil(ya); ua <= Math.ceil(ya); ua++)
                Math.abs(ua) <= ya + .2 && I.dat(Ma + ha, da + .38 * ha + ua, sa, 255, 3);
            I.dat(Ma + ha, da + .55 * ha - .95 * va - 1, o(d, .55), 255, 3);
        }
        I.dat(Ma, da, [150, 12, 18], 255, 3), va >= 2 && I.dat(Ma, da + 1, [150, 12, 18], 255, 3);
    }
    else
        va >= 2 && I.ell(Ma, da, va + .6, va + .6, [214, 196, 120], 255, 3), I.ell(Ma, da, Math.max(.8, .7 * va), Math.max(.8, .7 * va), [12, 14, 16], 255, 3), va >= 2 && I.dat(Ma - .35 * va, da - .35 * va, i, 255, 3); if (t.rau)
        for (var ba = t.mauRau ? n(t.mauRau) : h(d, .35), Ra = 0; Ra < t.rau; Ra++)
            for (var ma = C - .01 * y, Sa = D(.02) + R * (.1 + .12 * Ra), pa = p * (1 - .18 * Ra), xa = 0; xa <= 1.0001; xa += 1 / Math.max(4, 1.5 * pa)) {
                var Aa, ka;
                "sau" === t.rauKieu ? (Aa = ma + pa * (.3 * xa - 1 * xa * xa), ka = Sa + pa * (.5 * xa + .12 * Math.sin(6 * xa + G + Ra)) + 2 * Ra) : (Aa = ma + .85 * pa * xa, ka = Sa + pa * (.18 + .12 * Ra) * xa + .1 * pa * Math.sin(4 * xa + G + Ra) * xa), I.dat(Aa, ka, ba, 255, 3);
            } if (t.sung)
        for (var wa = s ? e([255, 214, 120], s, .25) : [255, 214, 120], Pa = 0; Pa < 2; Pa++)
            for (var _a = .21 + .06 * Pa, Ia = C - _a * y, Ca = D(_a) - E(_a) * R * m + 1, qa = y * (.26 - .07 * Pa), Ga = 0; Ga <= qa; Ga += .5) {
                var Na = Ga / qa, Da = Ia - .5 * Ga - Na * Na * qa * .35, Wa = Ca - .86 * Ga + Na * Na * qa * .18;
                I.dat(Da, Wa, e(wa, [255, 250, 225], Na), 255, 3), Na < .6 && I.dat(Da + 1, Wa, o(wa, .15), 255, 3), Na < .25 && I.dat(Da - 1, Wa, h(wa, .2), 255, 3);
            } if (t.nanh)
        for (var Ta = D(.03) + .12 * R, Ea = Math.max(2, .05 * y), Ba = 0; Ba < 3; Ba++) {
            var Ya = C - .02 * y - Ba * Ea;
            I.dat(Ya, Ta, [244, 239, 226], 255, 3), I.dat(Ya, Ta + 1, [244, 239, 226], 255, 3), y > 40 && I.dat(Ya, Ta + 2, [244, 239, 226], 255, 3);
        } return I.vien(e(d, [6, 8, 12], .62)), { buf: I, ax: C - .45 * (y + b), ay: q }; }
    function S(a, t, f) { var i, r, u = n(a.than), c = n(a.vay), M = n(a.bung), d = .82 * t, v = Math.ceil(1.15 * t + 8), s = Math.ceil(.7 * t + 8), y = new g(v, s), b = .45 * v, R = .55 * s, m = .42 * d, S = .3 * d, p = f >= 0 ? f / 6 * l : 0, x = o(u, .08); y.ell(b + .62 * m, R + .35 * S + Math.sin(p) * d * .03, .17 * d, .06 * d, x, 255, 2), y.ell(b - .72 * m, R + .3 * S - Math.sin(p) * d * .025, .12 * d, .05 * d, x, 255, 2), y.ell(b - m - .04 * d, R + .12 * S, .05 * d, .025 * d, x, 255, 2); var A = b + m + .07 * d, k = R - .02 * d + .8 * Math.sin(p); for (y.ell(A, k, .12 * d, .085 * d, h(u, .12), 255, 1), r = Math.floor(R - S); r <= Math.ceil(R + .3 * S); r++)
        for (i = Math.floor(b - m); i <= Math.ceil(b + m); i++) {
            var w = (i + .5 - b) / m, P = (r + .5 - R) / S;
            if (!(P > .3 || w * w + P * P > 1)) {
                var _ = 2.4 * P, I = 2.6 * w + .5 * (1 & Math.floor(_ + 3)), C = I - Math.floor(I), q = _ - Math.floor(_), G = C < .13 || q < .13 ? o(c, .35) : e(c, u, .35 + .25 * (1 - q));
                P < -.55 && C >= .13 && (G = h(G, .22)), w * w + P * P > .8 && (G = e(G, M, .45)), y.dat(i, r, G, 255, 1);
            }
        } return y.chu(b - .92 * m, R + .3 * S, 1.84 * m, Math.max(1, .04 * d), M, 255, 1), y.dat(A + .05 * d, k - .02 * d, [12, 14, 16], 255, 3), y.net(A + .06 * d, k + .03 * d, A + .11 * d, k + .02 * d, o(u, .45), 1, 3), y.vien(e(c, [6, 8, 12], .62)), { buf: y, ax: b, ay: R }; }
    function p(a, t, l) { var f, i = n(a.than), r = n(a.vay), u = n(a.bung), M = Math.ceil(1.3 * t + 8), d = Math.ceil(1.1 * t + 8), v = new g(M, d), s = M / 2, y = d / 2, b = t / 16, R = l >= 0 ? l : 0; switch (a.vat) {
        case "ung":
            for (v.chu(s - 3 * b, y - 7 * b, 5 * b, 10 * b, i, 255, 1), v.chu(s - 3 * b, y + 1 * b, 9 * b, 4 * b, i, 255, 1), v.ell(s + 6 * b, y + 3 * b, 2 * b, 2 * b, i, 255, 1), v.chu(s - 3 * b, y + 4.6 * b, 11 * b, 1.4 * b, r, 255, 1), v.chu(s - 3.4 * b, y - 7.6 * b, 5.8 * b, 1.6 * b, u, 255, 1), v.ell(s - .5 * b, y - 2 * b, 1 * b, 1.5 * b, [30, 22, 16], 255, 3), f = 0; f < 4; f++)
                v.dat(s + 1.6 * f * b - b, y + 1.6 * b, h(i, .3), 255, 3);
            v.dat(s + 7 * b, y + 6.2 * b + R % 3 * b, [150, 205, 225], 255, 3);
            break;
        case "kiem":
            for (v.net(s - 3 * b, y + 1.6 * b, s + 6 * b, y - 3.6 * b, i, Math.max(2, Math.round(1.8 * b)), 1), v.net(s - 3 * b, y + .9 * b, s + 6 * b, y - 4.3 * b, h(i, .35), 1, 1), v.xoaEll(s + 6.4 * b, y - 3.2 * b, 1.2 * b, 1.6 * b), f = 0; f < 3; f++)
                v.xoa(s + (6 - f) * b, y - (4.5 - .4 * f) * b + (1 & f) * b);
            for (v.net(s - 4.8 * b, y - .6 * b, s - 2.2 * b, y + 3.4 * b, [214, 170, 70], Math.max(2, Math.round(1.2 * b)), 1), v.net(s - 3.8 * b, y + 2 * b, s - 7.6 * b, y + 4.3 * b, [110, 56, 34], Math.max(2, Math.round(1.6 * b)), 1), f = 0; f < 3; f++)
                v.dat(s - (4.6 + 1.1 * f) * b, y + (2.5 + .6 * f) * b, [180, 120, 70], 255, 3);
            for (v.ell(s - 8.2 * b, y + 4.6 * b, 1.1 * b, 1.1 * b, [214, 170, 70], 255, 1), f = 0; f < 4; f++)
                v.dat(s + (8 * c(f, 3, 5) - 2) * b, y + (2 * c(f, 4, 5) - 2) * b, [140, 82, 40], 255, 3);
            break;
        case "tui":
            for (v.ell(s, y + 1.5 * b, 5.5 * b, 5 * b, i, 255, 1), v.ell(s - 1.5 * b, y - .5 * b, 2.6 * b, 2 * b, h(i, .18), 255, 1), v.chu(s - 2 * b, y - 5.2 * b, 4 * b, 2.2 * b, o(i, .15), 255, 1), v.ell(s - 2.2 * b, y - 6 * b, 1.4 * b, 1 * b, o(i, .1), 255, 1), v.ell(s + 2.2 * b, y - 6 * b, 1.4 * b, 1 * b, o(i, .1), 255, 1), v.net(s - 2.4 * b, y - 3.4 * b, s + 2.4 * b, y - 3.4 * b, [190, 60, 50], Math.max(1, Math.round(.8 * b)), 3), v.net(s + 2.4 * b, y - 3.4 * b, s + 3.6 * b, y - 1.2 * b, [190, 60, 50], 1, 3), v.ell(s + 2 * b, y + 4.6 * b, 1.3 * b, .9 * b, [24, 16, 10], 255, 3), f = 0; f < 2; f++)
                v.ell(s + 2 * b + f * b, y + 6.6 * b + (R + 2 * f) % 3 * 1.3 * b, .9 * b, .7 * b, [244, 200, 80], 255, 3);
            break;
        case "ruou":
            for (v.ell(s, y + 2.6 * b, 5 * b, 4.6 * b, i, 255, 1), v.ell(s, y - 3 * b, 3.3 * b, 2.9 * b, h(i, .06), 255, 1), v.chu(s - 1.8 * b, y - 1 * b, 3.6 * b, 1.6 * b, o(i, .2), 255, 1), v.chu(s - 1.2 * b, y - 7.4 * b, 2.4 * b, 1.9 * b, [216, 176, 122], 255, 1), v.net(s - 2.2 * b, y - .6 * b, s + 2.2 * b, y - .6 * b, [200, 70, 60], Math.max(1, Math.round(.7 * b)), 3), v.net(s + 2.2 * b, y - .6 * b, s + 3.6 * b, y + 1.6 * b, [200, 70, 60], 1, 3), v.ell(s - 2 * b, y + 1.4 * b, .8 * b, 1.6 * b, u, 255, 3), v.ell(s - 1.2 * b, y - 3.8 * b, .6 * b, .9 * b, u, 255, 3), f = 0; f < 4; f++)
                v.dat(s + 1.6 * (f - 2) * b, y + 7 * b - (1 & f) * b * .6, [80, 140, 72], 255, 3);
            break;
        default:
            for (var m = -4.5 * b; m <= 4.5 * b; m += 1)
                for (var S = -6.5 * b; S <= 6.5 * b; S += 1) {
                    var p = s + S + .15 * m, x = y + m, A = Math.abs(m) > 3.6 * b || Math.abs(S) > 5.6 * b, k = Math.abs(.68 * Math.abs(S) - (m + 4.5 * b)) < .9;
                    v.dat(p, x, k ? o(i, .18) : A ? u : i, 255, 1);
                }
            for (v.ell(s - .8 * b, y + .2 * b, 1.1 * b, 1.1 * b, n(a.vay), 255, 3), v.ell(s + .8 * b, y + .2 * b, 1.1 * b, 1.1 * b, n(a.vay), 255, 3), v.ell(s, y + 1.3 * b, 1.2 * b, 1.2 * b, n(a.vay), 255, 3), f = 0; f < 5; f++)
                v.dat(s + (9 * c(f, 8, 2) - 5) * b, y + (5 * c(f, 9, 2) - 3) * b, [70, 90, 150], 200, 3);
    } return v.vien(e(r, [6, 8, 12], .6)), { buf: v, ax: s, ay: y }; }
    t.HINH = b;
    var x = new Map;
    function A(a) { if ("undefined" == typeof document || !document.createElement)
        return null; try {
        var t = document.createElement("canvas");
        t.width = a.w, t.height = a.h;
        var l = t.getContext && t.getContext("2d"), f = l && l.createImageData ? l.createImageData(a.w, a.h) : null;
        return f && f.data && "function" == typeof f.data.set ? (f.data.set(a.d), l.putImageData(f, 0, 0), t) : null;
    }
    catch (a) {
        return null;
    } }
    t._nuong = function (a, t, l, f) { var i = a.rua ? S(a, t, l) : a.vat ? p(a, t, l) : m(a, b[a.id] || R, t, l); return a.rua || a.vat || !a.sang || f || i.buf.quang(n(a.sang), Math.max(1, Math.min(3, Math.round(t / 26))), 120), f && y(i.buf, n(f)), i.buf; }, t.veCa = function (a, t, l, f, i, r, e, o) { if (!(a && t && t.id && (b[t.id] || t.rua || t.vat)))
        return !1; var h = function (a) { if (!a.getTransform)
        return 1; try {
        var t = a.getTransform();
        return Math.max(1, Math.min(4, Math.sqrt(t.a * t.a + t.b * t.b) || 1));
    }
    catch (a) {
        return 1;
    } }(a), u = function (a, t, l, f) { var i, r = a.id + "|" + l + "|" + t + "|" + (f || ""), e = x.get(r); return e || (a.rua ? i = S(a, t, l) : a.vat ? i = p(a, t, l) : (i = m(a, b[a.id] || R, t, l), a.sang && !f && i.buf.quang(n(a.sang), Math.max(1, Math.min(3, Math.round(t / 26))), 120)), f && y(i.buf, n(f)), (e = { w: i.buf.w, h: i.buf.h, ax: i.ax, ay: i.ay, buf: i.buf, cv: A(i.buf) }).cv && (e.buf = null), x.size >= 240 && x.delete(x.keys().next().value), x.set(r, e), e); }(t, Math.max(6, Math.round((t.dai || 22) * (i || 1) * h)), o && null != o.khung ? o.khung : e ? Math.floor(9 * e) % 6 : -1, o && o.bong || t.bong || ""); return a.save(), a.translate(l, f), r && a.rotate(r), u.cv ? (a.imageSmoothingEnabled = !!r, a.drawImage(u.cv, -u.ax / h, -u.ay / h, u.w / h, u.h / h)) : function (a, t, l, f, i) { for (var r = t.w, n = t.d, e = 1 / i, o = 0; o < t.h; o++)
        for (var h = 0; h < r;) {
            var u = 4 * (o * r + h);
            if (n[u + 3]) {
                for (var c = n[u], M = n[u + 1], d = n[u + 2], v = n[u + 3], s = h + 1; s < r;) {
                    var g = 4 * (o * r + s);
                    if (n[g] !== c || n[g + 1] !== M || n[g + 2] !== d || n[g + 3] !== v)
                        break;
                    s++;
                }
                a.fillStyle = "rgba(" + c + "," + M + "," + d + "," + (v / 255).toFixed(3) + ")", a.fillRect(l + h * e, f + o * e, (s - h) * e, e), h = s;
            }
            else
                h++;
        } }(a, u.buf, -u.ax / h, -u.ay / h, h), a.restore(), !0; }, t.tay = function (t) { var l = a.Player, f = l && l.viewX ? l.viewX(t) : t.x, i = l && l.viewY ? l.viewY(t) : t.y, r = t.dir; return { x: f + (1 === r ? -5 : 2 === r ? 5 : 0 === r ? 4 : -4), y: i - 22 + (3 === r ? -1 : 0) }; }, t.huong = function (a) { var t = a && a.dir; return 1 === t ? { x: -1, y: 0 } : 2 === t ? { x: 1, y: 0 } : 3 === t ? { x: 0, y: -1 } : { x: 0, y: 1 }; }, t.ngon = function (a, t, l, f) { var i = t.x - a.x, r = .45 * (t.y - a.y), n = Math.sqrt(i * i + r * r) || 1, e = i / n, o = r / n; l = l || 0; var h = a.x + 24 * e * (1 - .78 * l), u = a.y + 12 * o - 13 - 13 * l; return f && (h += e * f * 4, u += 6 * f), { x: h, y: u }; }, t.veCan = function (a, t, l, f, i) { var r = (t.x + l.x) / 2, n = (t.y + l.y) / 2, e = l.x - t.x, o = l.y - t.y, h = Math.sqrt(e * e + o * o) || 1, u = -o / h, c = e / h; c < 0 && (u = -u, c = -c); var M, d = r + u * (i || 0), s = n + c * (i || 0), g = null, y = f && f[0] || "#6a4322", b = f && f[1] || "#b07a42"; for (M = 0; M <= 12; M++) {
        var R = M / 12, m = (1 - R) * (1 - R), S = 2 * (1 - R) * R, p = R * R, x = m * t.x + S * d + p * l.x, A = m * t.y + S * s + p * l.y;
        g && (a.fillStyle = y, v(a, g[0], g[1] + 1, x, A + 1), R <= .5 && v(a, g[0] + 1, g[1] + 1, x + 1, A + 1), a.fillStyle = b, v(a, g[0], g[1], x, A)), g = [x, A];
    } a.fillStyle = b, a.fillRect(Math.round(t.x + .25 * (d - t.x)) - 1, Math.round(t.y + .25 * (s - t.y)), 2, 2), a.fillStyle = "#f4efe2", a.fillRect(Math.round(l.x), Math.round(l.y), 1, 1); }, t.veDay = function (a, t, l, f, i, r, n) { var e = l.x - t.x, o = l.y - t.y, h = Math.sqrt(e * e + o * o) || 1, u = (t.x + l.x) / 2 + (r ? Math.sin(61 * n) * r * (-o / h) : 0), c = (t.y + l.y) / 2 + (i || 0) + (r ? Math.sin(61 * n) * r * (e / h) : 0), M = Math.max(4, Math.ceil(h / 9)), d = null; a.fillStyle = f; for (var s = 0; s <= M; s++) {
        var g = s / M, y = (1 - g) * (1 - g) * t.x + 2 * (1 - g) * g * u + g * g * l.x, b = (1 - g) * (1 - g) * t.y + 2 * (1 - g) * g * c + g * g * l.y;
        d && v(a, d[0], d[1], y, b), d = [y, b];
    } }, t.vePhao = function (a, t, l, f, i) { if (t = Math.round(t), l = Math.round(l), "chim" === i)
        return a.fillStyle = "#3c3025", a.fillRect(t - 1, l - 3, 3, 4), a.fillStyle = "#c94f3f", a.fillRect(t, l - 2, 1, 2), a.fillStyle = "#f2f0df", a.fillRect(t, l - 3, 1, 1), a.fillStyle = "rgba(214,243,252,0.9)", void a.fillRect(t - 2, l + 1, 5, 1); var r = "bay" === i; r || (a.fillStyle = "rgba(201,79,63,0.22)", a.fillRect(t - 1, l + 2, 3, 2), a.fillStyle = "rgba(242,240,223,0.18)", a.fillRect(t, l + 4, 1, 2)), a.fillStyle = "#3c3025", a.fillRect(t - 1, l - 9, 3, 7), a.fillRect(t - 3, l - 3, 7, 4), a.fillRect(t - 2, l - 4, 5, 6), a.fillStyle = "#f2f0df", a.fillRect(t, l - 8, 1, 5), a.fillStyle = "#c94f3f", a.fillRect(t, l - 8, 1, 1), a.fillRect(t, l - 6, 1, 1), a.fillStyle = "#e0503a", a.fillRect(t - 2, l - 3, 5, 2), a.fillStyle = "#ff9a7a", a.fillRect(t - 1, l - 3, 2, 1), a.fillStyle = "#f2f0df", a.fillRect(t - 2, l - 1, 5, 1), r ? a.fillRect(t - 1, l, 3, 1) : (a.fillStyle = "rgba(214,243,252,0.85)", a.fillRect(t - 3, l + 1, 7, 1)); };
    var k = [], w = {};
    function P(a) { return k.length > 140 && k.shift(), k.push(a), a; }
    function _(a, t, f, i, n) { var e = t.t, o = e / t.dur, h = M(), u = r(e / .35), d = 1 - r((o - .7) / .3), s = Math.round(96 * u), g = Math.round(f), y = Math.round(i); if (s > 0 && d > 0) {
        for (var b = h >= 1 ? 9 : 5, R = 0; R < s; R++) {
            var m = R / 96, S = Math.max(1, Math.round(b * (1 - .55 * m) + .8 * Math.sin(9 * n + .35 * R))), p = d * (1 - .8 * m);
            a.globalAlpha = .55 * p, a.fillStyle = "#f2c14e", a.fillRect(g - S, y - R, 2 * S + 1, 1), a.globalAlpha = .9 * p, a.fillStyle = "#fff0b8", a.fillRect(g - Math.max(1, S >> 1), y - R, 2 * Math.max(1, S >> 1) + 1, 1), c(R, Math.floor(12 * n), 7) < .08 && (a.globalAlpha = p, a.fillStyle = "#ffffff", a.fillRect(g - S - 1, y - R, 1, 1));
        }
        if (h >= 1) {
            a.globalAlpha = .7 * d * (1 - r((e - .2) / 1.6)), a.fillStyle = "#ffd36a";
            for (var x = 0; x < 8; x++) {
                var A = x / 8 * l + .8 * n, k = 14 + 10 * u;
                v(a, g + Math.round(6 * Math.cos(A)), y + Math.round(6 * Math.sin(A) * .45), g + Math.round(Math.cos(A) * k), y + Math.round(Math.sin(A) * k * .45));
            }
        }
    } for (var w = 0; w < t.hat.length; w++) {
        var P = t.hat[w], _ = e - P.tre;
        if (!(_ <= 0)) {
            var I = y - _ * P.v, C = g + P.dx + Math.sin(P.pha + 4 * _) * P.lac;
            a.globalAlpha = r(1 - _ / 1.6) * d, a.fillStyle = w % 3 ? "#ffe08a" : "#ffffff", a.fillRect(Math.round(C), Math.round(I), P.to, P.to);
        }
    } a.globalAlpha = 1; }
    function I(a, t, l, f) { var i = t.t; a.fillStyle = "#eefcff"; for (var r = 0; r < t.giot.length; r++) {
        var n = t.giot[r], e = l + n.vx * i, o = f + n.vy * i + 110 * i * i;
        o > f + 2 || (a.globalAlpha = 1 - t.t / t.dur, a.fillStyle = n.c ? "#bfe6f0" : "#eefcff", a.fillRect(Math.round(e), Math.round(o), 1, n.c ? 1 : 2));
    } if (t.to > .45 && i < .4) {
        var h = Math.sin(i / .4 * Math.PI) * (6 + 10 * t.to), u = 2 + Math.round(3 * t.to);
        a.globalAlpha = .85, a.fillStyle = "#d6f3fc", a.fillRect(Math.round(l - u / 2), Math.round(f - h), u, Math.round(h)), a.fillStyle = "#ffffff", a.fillRect(Math.round(l - 1), Math.round(f - h), 2, 2);
    } }
    function C(a, t, l, f) { var i = t.t / t.dur, r = 9 * Math.sin(Math.min(1, i / .6) * Math.PI); if (!(i > .6)) {
        var n = Math.cos(t.goc) >= 0 ? 1 : -1, e = Math.round(l - 9 * n), o = Math.round(f - r);
        a.globalAlpha = .95, a.fillStyle = "#0c2a32", a.fillRect(e - 1, o, 3, Math.max(1, Math.round(r))), a.fillRect(e - 4, o - 3, 3, 3), a.fillRect(e + 2, o - 3, 3, 3), a.fillRect(e - 5, o - 5, 2, 2), a.fillRect(e + 4, o - 5, 2, 2), a.fillStyle = "#5f9fb0", a.fillRect(e - 4, o - 3, 1, 2), a.fillRect(e + 4, o - 3, 1, 2), a.fillStyle = "#f2fbff";
        for (var h = 0; h < 4; h++)
            a.fillRect(e - 6 + 4 * h, Math.round(o - 2 - 2 * Math.sin(9 * i + h)), 1, 1);
    } }
    function q(a, t, l, f, i, r) { a.globalAlpha = r, a.fillStyle = i, a.fillRect(Math.round(t), Math.round(l - f), 1, 2 * f + 1), a.fillRect(Math.round(t - f), Math.round(l), 2 * f + 1, 1), a.fillStyle = "#ffffff", a.fillRect(Math.round(t), Math.round(l), 1, 1); }
    t.gon = function (a, t, l, f, i) { P({ loai: "gon", x: a, y: t, r1: l || 12, mau: n(f || "#d6f3fc"), t: 0, dur: i || .8 }); }, t.tom = function (a, l, f) { f = r(null == f ? .5 : f); for (var i = M(), n = i <= 0 ? 0 : Math.round((i >= 2 ? 6 : 3) + f * (i >= 2 ? 10 : 4)), e = [], o = 0; o < n; o++) {
        var h = Math.PI * (.12 + .76 * Math.random()), u = 22 + 30 * Math.random() * (.6 + f);
        e.push({ vx: Math.cos(h) * u * (Math.random() < .5 ? -1 : 1) * .8, vy: -Math.sin(h) * u, c: Math.random() < .3 ? 1 : 0 });
    } P({ loai: "tom", x: a, y: l, to: f, giot: e, t: 0, dur: .75 }), t.gon(a, l, 8 + 14 * f, "#e8fbff", .7 + .4 * f), f > .35 && t.gon(a, l, 14 + 20 * f, "#bfe6f0", 1 + .4 * f); }, t.quay = function (a, t, l) { P({ loai: "quay", x: a, y: t, goc: l || 0, t: 0, dur: .55, tom: !1 }); }, t.giotDay = function (a, t) { if (!(M() <= 0)) {
        var l = .25 + .6 * Math.random();
        P({ loai: "giot", x: a.x + (t.x - a.x) * l, y: a.y + (t.y - a.y) * l, vx: 30 * (Math.random() - .5), vy: -18 - 16 * Math.random(), t: 0, dur: .5 });
    } }, t.bot = function (a, t) { P({ loai: "bot", x: a, y: t, t: 0, dur: .9, r: 1 + (Math.random() < .4 ? 1 : 0) }); }, t.coVat = function (a, f) { for (var i = M(), r = [], n = i <= 0 ? 0 : i >= 2 ? 22 : 10, e = 0; e < n; e++)
        r.push({ dx: 18 * (Math.random() - .5), v: 26 + 34 * Math.random(), tre: 1.4 * Math.random(), lac: 2 + 4 * Math.random(), pha: Math.random() * l, to: Math.random() < .3 ? 2 : 1 }); P({ loai: "covat", x: a, y: f, t: 0, dur: 2.8, hat: r }), t.tom(a, f, .9), t.gon(a, f, 26, "#ffd36a", 1.3), t.gon(a, f, 40, "#f2c14e", 1.8), i >= 1 && t.gon(a, f, 56, "#fff0b8", 2.3); }, t.update = function (a) { for (var l = k.length - 1; l >= 0; l--) {
        var f = k[l];
        f.t += a, "quay" === f.loai && !f.tom && f.t > .32 && (f.tom = !0, t.tom(f.x, f.y, .35)), f.t >= f.dur && k.splice(l, 1);
    } for (var i in w)
        w[i].t += a, w[i].t >= w[i].dur && delete w[i]; }, t.reset = function () { k.length = 0, w = {}; }, t.dem = function () { return k.length; }, t.veNen = function (a, t, f, i) { if (k.length) {
        a.save();
        for (var r = 0; r < k.length; r++) {
            var n = k[r], e = n.x - t, o = n.y - f, h = n.t / n.dur;
            if ("gon" === n.loai) {
                var c = 1.5 + h * n.r1;
                a.globalAlpha = (1 - h) * (1 - h) * .75, a.strokeStyle = u(n.mau), a.lineWidth = 1, a.beginPath(), a.ellipse(Math.round(e) + .5, Math.round(o) + .5, c, .45 * c, 0, 0, l), a.stroke();
            }
            else
                "bot" === n.loai ? (a.globalAlpha = .85 * (1 - h), a.strokeStyle = "#eafcff", a.lineWidth = 1, a.beginPath(), a.arc(Math.round(e) + .5, Math.round(o - 10 * h) + .5, n.r, 0, l), a.stroke()) : "quyet" === n.loai && n.t > .5 && E(a, n, t, f, i);
        }
        a.restore();
    } }, t.veTren = function (a, t, l, f) { var i, r, n, e; for (a.save(), i = 0; i < k.length; i++)
        n = (r = k[i]).x - t, e = r.y - l, "tom" === r.loai ? I(a, r, n, e) : "giot" === r.loai ? (a.globalAlpha = 1 - r.t / r.dur, a.fillStyle = "#e8fbff", a.fillRect(Math.round(n + r.vx * r.t), Math.round(e + r.vy * r.t + 60 * r.t * r.t), 1, 1)) : "quay" === r.loai ? C(a, r, n, e) : "quyet" === r.loai ? T(a, r, t, l, f) : "covat" === r.loai && _(a, r, n, e, f); for (var o in a.restore(), w)
        Y(a, w[o], t, l, f); }, t.veCaKeo = function (a, t, f, i, r, n) { var e, o = 0 | r.n, h = 0 | r.b, u = 2 === o, c = 3 === o, d = 1 === o, v = c ? 13 : 11, s = c ? 5 : 4, g = Math.cos(i), y = Math.sin(i), b = Math.sin(n * (d ? 24 : c ? 3 : 8)), R = b * (d ? 3 : 1); a.save(), a.globalAlpha = u ? .24 : .44, a.fillStyle = "#0b2a33"; var m = t - y * R, S = f + g * R * .5; if (a.beginPath(), a.ellipse(m, S, u ? .8 * v : v, u ? .8 * s : s, i, 0, l), a.fill(), a.beginPath(), a.ellipse(m - g * v * 1.15, S - y * v * .6, 1.25 * s, .55 * s, i + 1.2 + .6 * b, 0, l), a.fill(), a.fillRect(Math.round(m - y * (s + 1)), Math.round(S + g * (s + 1) * .5), 2, 1), a.fillRect(Math.round(m + y * (s + 1)), Math.round(S - g * (s + 1) * .5), 2, 1), !u && M() >= 1)
        for (a.fillStyle = "#d6f3fc", e = 1; e <= 4; e++) {
            var p = v + 4 * e, x = 2.2 * e, A = m - g * p, k = S - y * p * .5;
            a.globalAlpha = .42 * (1 - e / 5) * (.6 + .4 * Math.sin(8 * n - e)), a.fillRect(Math.round(A - y * x), Math.round(k + g * x * .5), 2, 1), a.fillRect(Math.round(A + y * x), Math.round(k - g * x * .5), 2, 1);
        } if (1 === h || d)
        for (a.globalAlpha = .85, a.fillStyle = "#f2fbff", e = 0; e < 9; e++) {
            var w = 9 * n + .7 * e, P = 9 + e % 3 * 4 + 2 * Math.sin(13 * n + e);
            a.fillRect(Math.round(t + Math.cos(w) * P), Math.round(f + Math.sin(w) * P * .5), 2, 2);
        } if (c && (a.globalAlpha = .6, a.fillStyle = "#e8f0f2", a.fillRect(Math.round(t - 6), Math.round(f - 1), 12, 2)), u || 2 === h)
        for (a.strokeStyle = "#e8fbff", a.lineWidth = 1, e = 0; e < 3; e++) {
            var _ = (.8 * n + .33 * e) % 1;
            a.globalAlpha = .8 * (1 - _), a.beginPath(), a.arc(Math.round(t + 6 * Math.sin(2.1 * e)) + .5, Math.round(f - 10 * _) + .5, 1 + e % 2, 0, l), a.stroke();
        } a.restore(); }, t.BAY_GIAY = .55, t.SONG_GIAY = 2.4, t.veCaBay = function (a, f, i, r, e, o) { var c = d(), v = c && c.CA_THEO_ID[f.ca]; if (v) {
        var s, g, y, b, R = (i ? i.x : f.x) - r, m = (i ? i.y : f.y) - e - 80, S = f.t, p = t.BAY_GIAY;
        if (S < p && null != f.x0) {
            var x = S / p, A = f.x0 - r, k = f.y0 - e;
            b = R >= A ? 1 : -1, s = A + (R - A) * x, g = k + (m - k) * x - 46 * Math.sin(x * Math.PI), y = (x - 1) * l * .75 * b, M() >= 1 && Math.random() < .5 && P({ loai: "giot", x: s + r, y: g + e, vx: 20 * (Math.random() - .5), vy: 0, t: 0, dur: .45 });
        }
        else {
            var w = Math.max(0, S - p);
            s = R, g = m + 1.5 * Math.sin(3 * w), y = .14 * Math.sin(7 * w) * Math.max(0, 1 - .8 * w);
        }
        var _ = S > 2 ? Math.max(0, 1 - (S - 2) / .4) : 1;
        S >= .8 * p && M() >= 1 && function (a, t, f, i, r, e, o) { var c, M = i.bac; if (a.save(), "pham" === M || "la" === M)
            for (c = 0; c < 3; c++) {
                var d = (1.4 * o + c / 3) % 1, v = Math.sin(d * Math.PI);
                q(a, t + 16 * Math.cos(2.1 * c + .5), f + 9 * Math.sin(2.1 * c + .5), 1 + (v > .7 ? 1 : 0), "#f4fcff", e * v);
            }
        else if ("linh" === M)
            for (a.strokeStyle = "#8ff5df", a.lineWidth = 1, a.globalAlpha = .6 * e, a.beginPath(), a.ellipse(t, f + 2, 20, 8, 0, 0, l), a.stroke(), c = 0; c < 6; c++) {
                var s = 2 * o + c / 6 * l;
                q(a, t + 20 * Math.cos(s), f + 2 + 8 * Math.sin(s), 1, "#c8fff0", e * (.5 + .5 * Math.sin(s)));
            }
        else if ("yeu" === M) {
            var g = a.createRadialGradient(t, f, 0, t, f, 30);
            for (g.addColorStop(0, "rgba(255,176,106," + (.55 * e).toFixed(3) + ")"), g.addColorStop(1, "rgba(255,120,60,0)"), a.globalAlpha = 1, a.fillStyle = g, a.fillRect(t - 30, f - 30, 60, 60), c = 0; c < 8; c++) {
                var y = 1.6 * o + c / 8 * l, b = 18 + 4 * Math.sin(3 * o + c);
                a.globalAlpha = .9 * e, a.fillStyle = c % 2 ? "#ffd27a" : "#ff8a4a", a.fillRect(Math.round(t + Math.cos(y) * b), Math.round(f + Math.sin(y) * b * .6), 2, 1);
            }
        }
        else {
            var R = i.sang ? n(i.sang) : [255, 138, 90], m = a.createLinearGradient(t, f - 70, t, f + 50);
            m.addColorStop(0, u(R, 0)), m.addColorStop(.45, u(h(R, .4), .45 * e)), m.addColorStop(1, u(R, 0)), a.globalAlpha = 1, a.fillStyle = m, a.fillRect(Math.round(t - 9), Math.round(f - 70), 18, 120);
            var S = a.createRadialGradient(t, f, 0, t, f, 40);
            for (S.addColorStop(0, u(h(R, .5), .6 * e)), S.addColorStop(1, u(R, 0)), a.fillStyle = S, a.fillRect(t - 40, f - 40, 80, 80), a.strokeStyle = u(R, .85 * e), a.lineWidth = 1, c = 0; c < 2; c++)
                a.beginPath(), a.ellipse(t, f + 4, 24 + 8 * c, 9 + 3 * c, 0, o * (c ? -2 : 2), o * (c ? -2 : 2) + 1.4 * Math.PI), a.stroke();
            for (r < .25 && (a.globalAlpha = .8 * (1 - r / .25), a.fillStyle = "#fffbe8", a.beginPath(), a.arc(t, f, 10 + 60 * r, 0, l), a.fill()), c = 0; c < 10; c++) {
                var p = 2.4 * o + c / 10 * l;
                q(a, t + 28 * Math.cos(p), f + 12 * Math.sin(p), 1, "#fff4c8", e * (.4 + .6 * Math.abs(Math.sin(2 * p))));
            }
        } a.restore(); }(a, s, g, v, Math.max(0, S - p), _, o), a.save(), a.globalAlpha = _, t.veCa(a, v, Math.round(s), Math.round(g), 1, y, o, { khung: Math.floor(o * (S < 1.2 ? 14 : 7)) % 6 }), a.restore();
    } };
    var G = { chinh: ["...#...", "...#...", "...#...", "...#...", ".#####.", "...#...", "...#..."], ma: [".#####.", "#######", "##.#.##", "#######", ".#.#.#.", ".#####.", "......."], the: [".####..", "#######", "#######", "#######", ".######", "..####.", "..###.."], hop: ["#.....#", "##...##", "###.###", ".#####.", "###.###", "##...##", "#.....#"], nho: ["...#...", "#######", ".#...#.", "..#.#..", "...#...", "..#.#..", "##...##"], huyet: ["...#...", "..###..", ".#####.", "#######", "#######", ".#####.", "..###.."], doc: ["#.#.#.#", ".#####.", "#######", ".#####.", "#######", ".#####.", "#.#.#.#"], thien: ["..###..", ".#...#.", "#.....#", "#..#..#", "#.....#", ".#...#.", "..###.."], tan: [".#####.", ".#...#.", ".#.#.#.", ".#...#.", ".#.#.#.", ".#...#.", ".#####."] }, N = { tan: "#f4d27a" };
    function D(t) { var l = a.ChinhDao; return l && l.MAU_TEN && l.MAU_TEN[t] || N[t] || N.tan; }
    function W(a, t, f, i, r, n, e, o) { var h, c = Math.round(f), M = Math.round(i), d = r.x >= 0 ? 1 : -1, v = u(o), g = "#16121c"; switch (a.globalAlpha = 1, t) {
        case "chinh":
            for (a.fillStyle = "rgba(255,240,190,0.45)", h = 1; h <= 3; h++)
                a.fillRect(c - d * (5 + 2 * h), M - Math.round(r.y * h * 2), 2, 1);
            a.fillStyle = g, a.fillRect(c - 5, M - 1, 11, 3), a.fillStyle = "#fff4c8", a.fillRect(c - (d > 0 ? 1 : 4), M, 6, 1), a.fillStyle = v, a.fillRect(c - 3 * d, M - 1, 1, 3), a.fillStyle = "#5a3a1a", a.fillRect(c - 5 * d + (d > 0 ? 0 : -1), M, 2, 1);
            break;
        case "ma":
            for (a.fillStyle = "rgba(200,140,255,0.4)", h = 1; h <= 3; h++)
                a.fillRect(c - d * (2 + 2 * h), M + Math.round(1.5 * Math.sin(9 * n + h)), 2, 2);
            a.fillStyle = g, a.fillRect(c - 3, M - 3, 6, 6), a.fillStyle = v, a.fillRect(c - 2, M - 2, 4, 4), a.fillStyle = "#ffffff", a.fillRect(c - 1, M - 1, 1, 1), a.fillRect(c + 1, M - 1, 1, 1);
            break;
        case "the":
            for (a.fillStyle = "rgba(224,138,74,0.4)", h = 1; h <= 3; h++)
                a.fillRect(c - d * (4 + 2 * h), M - 2 + h, 3, 1);
            a.fillStyle = g, a.fillRect(c - 3, M - 3, 7, 6), a.fillStyle = v, a.fillRect(c - 2, M - 2, 5, 4), a.fillStyle = "#ffe0c0", a.fillRect(c + (d > 0 ? 1 : -2), M - 2, 2, 1), a.fillRect(c + (d > 0 ? 1 : -2), M, 2, 1);
            break;
        case "hop":
            var y = Math.sin(26 * n + e) > 0;
            a.fillStyle = v, y ? (a.fillRect(c - 4, M - 3, 3, 3), a.fillRect(c + 2, M - 3, 3, 3), a.fillRect(c - 3, M, 2, 2), a.fillRect(c + 2, M, 2, 2)) : (a.fillRect(c - 2, M - 3, 2, 4), a.fillRect(c + 1, M - 3, 2, 4)), a.fillStyle = g, a.fillRect(c, M - 3, 1, 5), a.fillStyle = "#ffd6ea", a.fillRect(c - 3, M - 2, 1, 1), a.fillRect(c + 3, M - 2, 1, 1);
            break;
        case "nho":
            s(a, ["#####", "#...#", "#####", "#...#", "#####"], c, M, "#1a2420", u(o, .85));
            break;
        case "huyet":
            for (a.fillStyle = "rgba(240,96,122,0.5)", h = 1; h <= 3; h++)
                a.fillRect(c - d * (2 + 2 * h), M + h, 1, 2);
            a.fillStyle = g, a.beginPath(), a.arc(c + .5, M + .5, 3, 0, l), a.fill(), a.fillStyle = v, a.beginPath(), a.arc(c + .5, M + .5, 2, 0, l), a.fill(), a.fillStyle = "#ffe0e6", a.fillRect(c - 1, M - 1, 1, 1);
            break;
        case "doc":
            var b = Math.sin(30 * n + e) > 0 ? 1 : 0;
            a.fillStyle = g, a.fillRect(c - 3, M - 2, 7, 4), a.fillStyle = v, a.fillRect(c - 2, M - 1, 5, 2), a.fillStyle = "#1e3a14", a.fillRect(c - 2, M - 3 + b, 1, 1), a.fillRect(c, M - 3 + (1 - b), 1, 1), a.fillRect(c + 2, M - 3 + b, 1, 1), a.fillRect(c - 2, M + 2 - b, 1, 1), a.fillRect(c, M + 2 - (1 - b), 1, 1), a.fillRect(c + 2, M + 2 - b, 1, 1), a.fillStyle = "#e8ffd0", a.fillRect(c + 2 * d, M - 1, 1, 1);
            break;
        case "thien":
            for (h = -1; h <= 1; h++) {
                var R = c + Math.round(r.x * h * 4), m = M + Math.round(r.y * h * 4);
                a.fillStyle = g, a.fillRect(R - 2, m - 2, 4, 4), a.fillStyle = v, a.fillRect(R - 1, m - 1, 2, 2), a.fillStyle = "#fff0d0", a.fillRect(R - 1, m - 1, 1, 1);
            }
            break;
        default:
            var S = Math.sin(14 * n + e) > 0;
            a.fillStyle = g, a.fillRect(c - 2, M - 4, S ? 5 : 4, 9), a.fillStyle = v, a.fillRect(c - 1, M - 3, S ? 3 : 2, 7), a.fillStyle = "#c0392b", a.fillRect(c, M - 2, 1, 1), a.fillRect(c, M, 1, 2);
    } }
    function T(a, t, f, i, r) { var n = t.tay(), e = t.dich(); if (n && e) {
        var o, d = n.x - f, g = n.y - i, y = e.x - f, b = e.y - i, R = t.t, m = M(), S = y - d, p = b - g, x = Math.sqrt(S * S + p * p) || 1, A = { x: S / x, y: p / x };
        if (R < .5) {
            var k = R / .5, w = 3 + 10 * k;
            a.globalAlpha = .9 * (1 - k), a.strokeStyle = u(t.mauDao), a.lineWidth = 1, a.beginPath(), a.arc(Math.round(d) + .5, Math.round(g - 8) + .5, w, 0, l), a.stroke(), a.globalAlpha = k < .75 ? 1 : 4 * (1 - k), s(a, G[t.dao] || G.tan, d, g - 8 - 3 * k, u(h(t.mauDao, .2)), "#1a1420");
        }
        if (m >= 1 && R > .12 && R < .8)
            for (o = 0; o < 3; o++) {
                var P = (R - .12 - .08 * o) / .45;
                if (!(P < 0 || P > 1)) {
                    var _ = P * P * (3 - 2 * P);
                    W(a, t.dao, d + S * _, g + p * _ - 6 * Math.sin(_ * Math.PI), A, r, o, t.mauDao);
                }
            }
        if (!(R <= .5)) {
            var I = R - .5, C = I / (t.dur - .5);
            if (a.globalAlpha = 1, "loi_dan" === t.id) {
                if (I < .6 && (I < .22 || I > .3)) {
                    var q = t.hat + Math.floor(24 * r), N = [[d, g]];
                    for (o = 1; o <= 9; o++) {
                        var D = o / 9, T = o < 9 ? 12 * (c(q, o, 3) - .5) : 0;
                        N.push([d + S * D - A.y * T, g + p * D + A.x * T]);
                    }
                    for (var E = [[u(t.mau, .45), 1], [u(h(t.mau, .3)), 0], ["#ffffff", -1]], B = 0; B < 3; B++) {
                        a.fillStyle = E[B][0];
                        var Y = E[B][1];
                        for (o = 1; o < N.length; o++) {
                            for (var K = -Math.max(0, Y); K <= Math.max(0, Y); K++)
                                v(a, N[o - 1][0] + K, N[o - 1][1], N[o][0] + K, N[o][1]);
                            Y > 0 && v(a, N[o - 1][0], N[o - 1][1] - 1, N[o][0], N[o][1] - 1);
                        }
                        if (1 === B && m >= 1) {
                            var U = 2 + q % 4;
                            N[U] && v(a, N[U][0], N[U][1], N[U][0] + 14 * (c(q, 7, 1) - .5), N[U][1] + 6);
                        }
                    }
                    a.globalAlpha = .75 * Math.max(0, 1 - I / .6), a.fillStyle = "#fffbe0", a.beginPath(), a.arc(y, b, 6 + 22 * I, 0, l), a.fill(), a.globalAlpha = 1;
                }
                if (m >= 1)
                    for (a.fillStyle = u(t.mau), o = 0; o < 8; o++) {
                        var O = o / 8 * l + t.hat;
                        a.globalAlpha = 1 - C, a.fillRect(Math.round(y + Math.cos(O) * (4 + 22 * C)), Math.round(b + Math.sin(O) * (4 + 22 * C) * .6 - 6 * C), 1, 1);
                    }
            }
            else if ("nhu_tuyen" === t.id) {
                for (var V = Math.min(1, I / .3), F = 0; F < 2; F++)
                    for (a.fillStyle = u(F ? t.mauDao : t.mau), o = 0; o <= 40 * V; o++) {
                        var H = o / 40, X = 3 * Math.sin(14 * H + 7 * r + F * Math.PI) * (1 - .5 * C);
                        a.globalAlpha = (1 - C) * (.5 + .5 * Math.abs(Math.sin(14 * H + 7 * r + F * Math.PI))), a.fillRect(Math.round(d + S * H - A.y * X), Math.round(g + p * H + A.x * X), 1, 1);
                    }
                if (m >= 1)
                    for (o = 0; o < 5; o++) {
                        var L = (C + .2 * o) % 1;
                        a.globalAlpha = (1 - C) * Math.sin(L * Math.PI), a.fillStyle = o % 2 ? "#d8ffd0" : u(t.mau), a.fillRect(Math.round(y + 10 * Math.cos(1.7 * o)), Math.round(b - 16 * L), 2, 1);
                    }
            }
            else if (m >= 1)
                for (o = 0; o < 7; o++) {
                    var Q = o / 7 * l + .3, j = 14 + 3 * Math.sin(3.1 * o), z = Math.min(1, I / .2), J = Math.round(y + Math.cos(Q) * j), Z = Math.round(b + Math.sin(Q) * j * .45), $ = Math.round((3 + o % 3) * z);
                    a.globalAlpha = .9 * (1 - Math.max(0, C - .6) / .4), a.fillStyle = "#2a6a8a", a.fillRect(J - 1, Z - $, 3, $ + 1), a.fillStyle = "#d8f4ff", a.fillRect(J, Z - $, 1, $), (6 * r + o) % 3 < .4 && (a.fillStyle = "#ffffff", a.fillRect(J, Z - $ - 1, 1, 1));
                }
        }
    } }
    function E(a, t, f, i, r) { var n = t.dich(); if (n) {
        var e, o = Math.round(n.x - f), M = Math.round(n.y - i), d = t.t - .5, v = d / (t.dur - .5), s = v < .15 ? v / .15 : v > .7 ? (1 - v) / .3 : 1;
        if (a.lineWidth = 1, "dinh_thuy" === t.id) {
            var g = 12 + 10 * Math.min(1, d / .25);
            for (a.globalAlpha = .22 * s, a.fillStyle = "#cfefff", a.beginPath(), a.ellipse(o, M, g, .45 * g, 0, 0, l), a.fill(), a.globalAlpha = .85 * s, a.strokeStyle = u(t.mau), a.beginPath(), a.ellipse(o + .5, M + .5, g, .45 * g, 0, 0, l), a.stroke(), a.strokeStyle = u(t.mauDao, .9), a.beginPath(), a.ellipse(o + .5, M + .5, .62 * g, .62 * g * .45, 0, 0, l), a.stroke(), a.fillStyle = u(h(t.mau, .4)), e = 0; e < 8; e++) {
                var y = e / 8 * l + 1.2 * r;
                a.fillRect(Math.round(o + Math.cos(y) * g * .82), Math.round(M + Math.sin(y) * g * .82 * .45), 2, 1);
            }
        }
        else if ("nhu_tuyen" === t.id)
            for (e = 0; e < 3; e++) {
                var b = (1.4 * v + .3 * e) % 1;
                a.globalAlpha = .6 * (1 - b) * s, a.strokeStyle = u(1 === e ? t.mauDao : t.mau), a.beginPath(), a.ellipse(o + .5, M + .5, 4 + 18 * b, .45 * (4 + 18 * b), 0, 0, l), a.stroke();
            }
        else {
            a.fillStyle = u(t.mau);
            var R = t.hat + Math.floor(20 * r);
            for (e = 0; e < 18; e++) {
                var m = e / 18 * l, S = 13 + 5 * (c(R, e, 9) - .5);
                a.globalAlpha = .85 * s, a.fillRect(Math.round(o + Math.cos(m) * S), Math.round(M + Math.sin(m) * S * .45), 1, 1);
            }
            a.globalAlpha = .5 * s, a.strokeStyle = u(t.mauDao), a.beginPath(), a.ellipse(o + .5, M + .5, 8, 3.6, 0, 0, l), a.stroke();
        }
    } }
    t.AN = G, t.quyet = function (t, l, f, i) { var r, e = d(), o = e && e.QUYET[t]; o && "function" == typeof f && "function" == typeof i && (l = G[l] ? l : "tan", P({ loai: "quyet", id: o.id, mau: n(o.mau), mauDao: n(D(l)), dao: l, tay: f, dich: i, t: 0, dur: 1.3, hat: 1e6 * Math.random() | 0 }), r = "dinh_thuy" === o.id ? "vc_quyet_dinh" : "nhu_tuyen" === o.id ? "vc_quyet_nhu" : "vc_quyet_loi", a.Audio && a.Audio.play && a.Audio.play(r, void 0)); };
    var B = { "!": { m: ["...#...", "..###..", "..###..", "..###..", "...#...", ".......", "...#..."], c: "#e0503a" }, "?": { m: ["..###..", ".#...#.", ".....#.", "...##..", "...#...", ".......", "...#..."], c: "#3a7fd8" }, soc: { m: [".#...#.", ".#...#.", ".#...#.", ".#...#.", ".......", ".#...#.", "......."], c: "#e0503a" }, cuoi: { m: [".......", ".#...#.", "#.#.#.#", ".......", "#.....#", ".#...#.", "..###.."], c: "#e08a2c" } };
    function Y(t, f, i, r, n) { var e = f.ai, o = a.Player, h = a.SceneWorld && e === a.SceneWorld.player, u = h && o && o.viewX ? o.viewX(e) : e.x, c = h && o && o.viewY ? o.viewY(e) : e.y; if (null != u && null != c && !isNaN(u) && !isNaN(c)) {
        var M, d = Math.round(u - i + 13), v = Math.round(c - r - 70 - 4 * f.t), g = f.t, y = g > f.dur - .25 ? Math.max(0, (f.dur - g) / .25) : 1;
        if (t.save(), t.globalAlpha = y, "mo" !== f.kieu) {
            if ("sao" === f.kieu) {
                for (M = 0; M < 5; M++) {
                    var b = 3 * n + M / 5 * l;
                    q(t, u - i + 15 * Math.cos(b), c - r - 58 + 6 * Math.sin(b), 1 + M % 2, "#ffd76a", y * (.5 + .5 * Math.sin(2 * b + 9 * g)));
                }
                return t.globalAlpha = y, s(t, ["...#...", "..###..", "#######", ".#####.", "..###..", ".##.##.", ".#...#."], d, v + 2, "#ffd76a", "#5a3a10"), void t.restore();
            }
            if ("huc" !== f.kieu) {
                var R = B[f.kieu] || B["!"], m = g < .12 ? g / .12 * 1.15 : g < .2 ? 1.15 - (g - .12) / .08 * .15 : 1, S = "soc" === f.kieu && g < .5 ? Math.round(Math.sin(60 * g)) : 0;
                t.translate(d + S, v), t.scale(m, m), t.fillStyle = "#2a2018", t.fillRect(-7, -6, 15, 12), t.fillRect(-6, -7, 13, 14), t.fillRect(-5, 6, 3, 2), t.fillRect(-6, 8, 1, 1), t.fillStyle = "soc" === f.kieu ? "#fff2e6" : "#fbf7ec", t.fillRect(-6, -5, 13, 10), t.fillRect(-5, -6, 11, 12), t.fillRect(-4, 6, 1, 1), s(t, R.m, .5, 0, R.c, null), t.restore();
            }
            else {
                for (M = 0; M < 3; M++) {
                    var p = Math.min(1, 1.6 * g - .2 * M);
                    p <= 0 || (t.globalAlpha = y * (1 - .5 * p), t.strokeStyle = "#ffb8c8", t.lineWidth = 1, t.beginPath(), t.arc(d - 6 + 3 * M + .5, Math.round(c - r - 56 - 12 * p - 4 * M) + .5, 1 + M, 0, l), t.stroke());
                }
                t.restore();
            }
        }
        else {
            for (M = 0; M < 2; M++) {
                var x = Math.round(c - r - 52 + (18 * g + 6 * M) % 12), A = Math.round(u - i + 8 + 3 * M);
                t.fillStyle = "#1f4f8a", t.fillRect(A - 1, x - 1, 3, 4), t.fillStyle = "#8fd0ff", t.fillRect(A, x, 1, 2), t.fillStyle = "#ffffff", t.fillRect(A, x, 1, 1);
            }
            t.restore();
        }
    } }
    t.bieuCam = function (a, t, l) { a && (l = l || a.id || "minh", w[l] = { ai: a, kieu: t, t: 0, dur: "cuoi" === t || "sao" === t ? 1.6 : "huc" === t ? 1 : 1.25 }); }, t.dangBieu = function (a) { return w[a] ? w[a].kieu : ""; };
    var K = { pham: "#cfe3ea", linh: "#8ff5df", yeu: "#ffb06a", giao: "#ff6f8f" }, U = { pham: -66, linh: -30, yeu: -40, giao: -38 }, O = {}, V = 0;
    function F(a) { var t = d(), l = t && t.BAC && t.BAC[a]; return l && l.mau || K[a] || "#d6f3fc"; }
    function H(a, t, l) { return { r: a, w: a[0].length, h: a.length, pal: t, vien: l }; }
    function X(a, t, l, f, i, r) { r |= 0; var n, e, o, h, u = t.w, c = t.h - r, M = Math.round(l) - (u >> 1), d = Math.round(f) - (t.h >> 1) + r, v = ""; if (t.vien)
        for (a.fillStyle = t.vien, e = 0; e < c; e++)
            for (n = 0; n < u; n++)
                "." !== t.r[e].charAt(n) && (h = i ? u - 1 - n : n, a.fillRect(M + h - 1, d + e, 3, 1), a.fillRect(M + h, d + e - 1, 1, 3)); for (e = 0; e < c; e++)
        for (n = 0; n < u; n++)
            "." !== (o = t.r[e].charAt(n)) && (o !== v && (a.fillStyle = t.pal[o], v = o), h = i ? u - 1 - n : n, a.fillRect(M + h, d + e, 1, 1)); }
    function L(a, t, l) { var f, i, r, n = []; for (i = 0; i < t; i++) {
        var e = [];
        for (f = 0; f < a; f++)
            e.push(".");
        n.push(e);
    } for (r = 0; r < l.length; r++) {
        var o = l[r][0], h = l[r][1], u = l[r][2];
        for (i = 0; i < o.length; i++)
            for (f = 0; f < o[i].length; f++) {
                var c = o[i].charAt(f), M = i + u, d = f + h;
                "." !== c && M >= 0 && M < t && d >= 0 && d < a && (n[M][d] = c);
            }
    } return n.map(function (a) { return a.join(""); }); }
    function Q(a, t, l, f, i, r, n) { for (var e = 0; e < i; e++)
        for (var o = 0, h = n(0, e); o < f;)
            if (h) {
                for (var u = o + 1, c = 0; u < f && (c = n(u, e)) === h;)
                    u++;
                a.fillStyle = r[h], a.fillRect(t + o, l + e, u - o, 1), h = (o = u) < f ? c : 0;
            }
            else
                h = ++o < f ? n(o, e) : 0; }
    function j(a, t, f, i, r, n, e, o, h) { if (!(e <= .01 || i < .5)) {
        var u, c = Math.max(10, Math.round(2.6 * (i + r)));
        for (a.globalAlpha = Math.min(1, e), a.fillStyle = n, u = 0; u < c; u++)
            if (!(o && (u + (0 | h)) % (2 * o) >= o)) {
                var M = u / c * l;
                a.fillRect(Math.round(t + Math.cos(M) * i), Math.round(f + Math.sin(M) * r), 1, 1);
            }
    } }
    var z = {};
    function J(a, t, l, f, i) { if ("undefined" == typeof document || !document.createElement)
        return null; var r = z[a]; if (!r) {
        try {
            var n = document.createElement("canvas");
            n.width = t, n.height = l, r = z[a] = { cv: n, c: n.getContext("2d"), q: null };
        }
        catch (a) {
            return null;
        }
        if (!r.c)
            return null;
    } return r.q !== f && (r.c.clearRect(0, 0, t, l), i(r.c), r.q = f), r.cv; }
    function Z(a, t, l, f, i) { a.globalAlpha = i; var r = a.imageSmoothingEnabled; a.imageSmoothingEnabled = !1, a.drawImage(t, l, f), a.imageSmoothingEnabled = r; }
    var $ = {};
    function aa(a, t, l, f, i, r, e, o) { var h = $[r]; if (void 0 === h) {
        h = null;
        try {
            var c = document.createElement("canvas");
            c.width = c.height = 64;
            var M = c.getContext("2d"), d = n(r), v = M.createRadialGradient(32, 32, 0, 32, 32, 32);
            v.addColorStop(0, u(d, e)), v.addColorStop(.55, u(d, .4 * e)), v.addColorStop(1, u(d, 0)), M.fillStyle = v, M.fillRect(0, 0, 64, 64), h = c;
        }
        catch (a) {
            h = null;
        }
        $[r] = h;
    } h && (a.globalAlpha = o, a.drawImage(h, t - f, l - i, 2 * f, 2 * i)); }
    var ta = { b: "#1d6fb0", c: "#45c4f0", n: "#134e86", o: "#ee7d2a", O: "#ffb45e", w: "#f6f1e1", d: "#1a1a20", e: "#050505", s: "#d6e6ee", W: "#ffffff", t: "#8fa4ae" }, la = ["..........bcb.......", "........bbcccb......", "nn....bbbbbbbooedddd", ".nnnbbbbbbbbwwodd...", "...bbbOoooooww......", "....ooooooo........."], fa = { len: [["...cc", "...bcc", "....bbcc", ".....bbbc", "......bbbb"], 0, 0], giua: [["....nnnnnnc", "...nnnnnnc"], 0, 6], xuong: [[".....nnb", "....nnb", "...nnc", "...nc"], 0, 10] }, ia = ["...............sWsst", "................ss.."], ra = {};
    function na(a, t) { var l = .55 * a + t; return { x: 30 * Math.cos(l), y: 9 * Math.sin(2 * l), h: 38 + 3 * Math.sin(3 * l), vx: -Math.sin(l) }; }
    function ea(a, t) { var l = ((a + t) % 8.5 + 8.5) % 8.5, f = na(a - l + 5, t), i = ["len", "giua", "xuong", "giua"], r = Math.floor(10 * a) % 4, n = { gx: f.x, gy: f.y, h: 0, lat: f.vx < 0, khung: "giua", xoay: !1, ngam: !1, an: !1, uot: 0, tom: -1 }; if (l < 5) {
        var e = na(a, t);
        n.gx = e.x, n.gy = e.y, n.h = e.h, n.lat = e.vx < 0, n.khung = Math.sin(.7 * a + t) > .55 ? "giua" : i[r];
    }
    else if (l < 5.8)
        n.h = f.h + (l - 5) / .8 * 8 + Math.sin(9 * a), n.khung = Math.floor(22 * a) % 2 ? "len" : "xuong";
    else if (l < 6.15) {
        var o = (l - 5.8) / .35;
        n.h = (f.h + 8) * (1 - o * o), n.khung = "xep", n.xoay = !0;
    }
    else if (l < 6.6)
        n.an = !0;
    else if (l < 7.3) {
        var h = (l - 6.6) / .7;
        n.h = 30 * (1 - (1 - h) * (1 - h)), n.khung = Math.floor(18 * a) % 2 ? "len" : "xuong", n.ngam = !0, n.uot = 1 - h;
    }
    else {
        var u = (l - 7.3) / 1.2, c = u * u * (3 - 2 * u), M = na(a, t);
        n.gx = f.x + (M.x - f.x) * c, n.gy = f.y + (M.y - f.y) * c, n.h = 30 + (M.h - 30) * c, n.lat = c < .6 ? M.x < f.x : M.vx < 0, n.khung = i[r], n.ngam = u < .5;
    } return l >= 6.15 && (n.tom = l - 6.15), n; }
    function oa(a, t, l, f, i, r, n) { var e, o = ea(f, i), h = Math.round(t + o.gx), u = Math.round(l + o.gy); for (a.fillStyle = "#05202a", e = 0; e < (n >= 1 ? 3 : 2); e++) {
        var c = f * (.22 + .07 * e) + 2.1 * e + i, M = 10 + 7 * e, d = t + Math.cos(c) * M, v = l + Math.sin(c) * M * .55, s = -Math.sin(c), g = .55 * Math.cos(c), y = Math.sqrt(s * s + g * g) || 1;
        s /= y, g /= y, a.globalAlpha = .34 * r;
        for (var b = -2; b <= 2; b++)
            a.fillRect(Math.round(d + s * b), Math.round(v + g * b), b > -2 && b < 2 ? 2 : 1, 1);
        a.fillRect(Math.round(d - 3 * s - g), Math.round(v - 3 * g + s), 1, 1), a.fillRect(Math.round(d - 3 * s + g), Math.round(v - 3 * g - s), 1, 1);
    } if (!o.an) {
        var R = Math.max(5, Math.round(10 - .08 * o.h));
        a.globalAlpha = Math.max(.1, .34 - .004 * o.h) * r, a.fillStyle = "#04161d", a.fillRect(h - (R >> 1), u, R, 2), a.fillRect(h - (R >> 1) + 2, u - 1, Math.max(1, R - 4), 1);
    } var m = o.tom; if (m >= 0 && m < 1.1) {
        var S = Math.round(t + o.gx), p = Math.round(l + o.gy);
        for (m < .28 && (a.globalAlpha = .9 * r * (1 - m / .28), a.fillStyle = "#f2fcff", a.fillRect(S - 3, p - 1, 7, 3), a.fillRect(S - 1, p - 2, 3, 1)), e = 0; e < 2; e++) {
            var x = (m - .2 * e) / .9;
            x > 0 && x < 1 && j(a, S, p, 2 + 16 * x, .45 * (2 + 16 * x), "#e2f8ff", .8 * (1 - x) * r, 0, 0);
        }
    } }
    function ha(a, t, l, f, i, r, n) { var e, o = ea(f, i), h = Math.round(t + o.gx), u = Math.round(l + o.gy - o.h); if (a.globalAlpha = r, !o.an && (o.xoay ? (a.save(), a.translate(h, u), a.rotate(o.lat ? -Math.PI / 2 : Math.PI / 2), X(a, ra.xep, 0, 0, o.lat), a.restore()) : X(a, ra[o.khung + (o.ngam ? "_ca" : "")], h, u, o.lat), o.uot > 0 && n >= 1))
        for (a.fillStyle = "#d6f3fc", e = 0; e < 3; e++) {
            var c = (40 * f + 7 * e) % 14;
            a.globalAlpha = o.uot * (1 - c / 14) * r, a.fillRect(h - 3 + 3 * e, u + 5 + Math.round(c), 1, 2);
        } var M = o.tom; if (M >= 0 && M < .65 && n >= 1) {
        var d = Math.round(t + o.gx), v = Math.round(l + o.gy);
        for (a.fillStyle = "#eefcff", e = 0; e < 8; e++) {
            var s = d + 8 * (e - 3.5) * M, g = v + -(34 + e % 3 * 10) * M + 130 * M * M;
            g > v + 1 || (a.globalAlpha = (1 - M / .65) * r, a.fillRect(Math.round(s), Math.round(g), 1, e % 2 ? 1 : 2));
        }
        if (M < .32) {
            var y = Math.round(10 * Math.sin(M / .32 * Math.PI));
            a.globalAlpha = .85 * r, a.fillStyle = "#d6f3fc", a.fillRect(d - 1, v - y, 3, y), a.fillStyle = "#ffffff", a.fillRect(d, v - y - 1, 1, 2);
        }
    } }
    ["len", "giua", "xuong"].forEach(function (a) { var t = fa[a]; ra[a] = H(L(20, 15, [[la, 0, 5], [t[0], t[1], t[2]]]), ta, "#0b2236"), ra[a + "_ca"] = H(L(20, 15, [[la, 0, 5], [t[0], t[1], t[2]], [ia, 0, 9]]), ta, "#0b2236"); }), ra.xep = ra.giua;
    var ua = { s: "#b9e4f2", W: "#f2fbff", t: "#5fb6d6", g: "#8ff5df" }, ca = { ngang: H(["..g..", "tsWWs", "..ss."], ua, "#123a48"), len: H(["....W", "..sWs", "tss.."], ua, "#123a48"), xuong: H(["tss..", "..sWs", "....W"], ua, "#123a48") };
    function Ma(a, t, l, f, i, r, n) { var e, o = n >= 2 ? 12 : n >= 1 ? 8 : 5; if (n >= 1) {
        var h = 24 + 2 * Math.sin(1.7 * f + i);
        aa(a, t, l, h, .55 * h, "#8ff5df", .22, r);
    } for (e = 0; e < o; e++) {
        var u = 5 + 7 * e % 15, c = f * (.9 + e % 3 * .18) + 2.4 * e + i, M = t + Math.cos(c) * u, d = l + Math.sin(c) * u * .55, v = -Math.sin(c), s = .55 * Math.cos(c), g = Math.sqrt(v * v + s * s) || 1;
        v /= g, s /= g, a.globalAlpha = .5 * r, a.fillStyle = "#0a3340", a.fillRect(Math.round(M + v), Math.round(d + s), 1, 1), a.fillRect(Math.round(M), Math.round(d), 1, 1), a.fillRect(Math.round(M - v), Math.round(d - s), 1, 1), a.fillRect(Math.round(M - 2 * v - s), Math.round(d - 2 * s + v), 1, 1), a.fillRect(Math.round(M - 2 * v + s), Math.round(d - 2 * s - v), 1, 1), Math.sin(2.3 * f + 1.9 * e) > .9 && (a.globalAlpha = .95 * r, a.fillStyle = "#eaf8ff", a.fillRect(Math.round(M), Math.round(d), 1, 1));
    } var y = n >= 2 ? 4 : n >= 1 ? 3 : 2; for (e = 0; e < y; e++) {
        var b = 1.7 + e % 3 * .35, R = (f + .61 * e + i) % b / b, m = .42, S = Math.round(Math.cos(2.3 * e + i) * (6 + 5 * e % 12)), p = Math.round(7 * Math.sin(1.7 * e + i)), x = e % 2 ? 1 : -1;
        if (R < m) {
            var A = R / m, k = t + S + x * (12 * A - 6), w = l + p - 11 * Math.sin(A * Math.PI);
            if (a.globalAlpha = r, X(a, A < .33 ? ca.len : A > .67 ? ca.xuong : ca.ngang, k, w, x < 0), A < .18 || A > .82) {
                var P = Math.round(t + S + x * (A < .5 ? -6 : 6)), _ = l + p;
                a.globalAlpha = .9 * r, a.fillStyle = "#f2fcff", a.fillRect(P - 2, _ - 1, 1, 1), a.fillRect(P + 2, _ - 2, 1, 1), a.fillRect(P - 1, _, 3, 1);
            }
        }
        else {
            var I = (R - m) / (1 - m), C = 1.5 + 10 * I;
            j(a, t + S + 6 * x, l + p, C, .45 * C, "#d6f3fc", .8 * (1 - I) * r, 0, 0);
        }
    } if (n >= 1)
        for (e = 0; e < 6; e++) {
            var G = (.35 * f + .17 * e + i) % 1, N = t + 15 * Math.sin(2.7 * e + i) + 2 * Math.sin(1.3 * f + e), D = l - 3 - 28 * G, W = .9 * Math.sin(G * Math.PI) * r;
            G > .42 && G < .56 ? q(a, N, D, 2, "#b8ffe8", W) : (a.globalAlpha = W, a.fillStyle = "#8ff5df", a.fillRect(Math.round(N), Math.round(D), 1, 2));
        } }
    var da = [null, "#06202a", "#0c3240", "#020d12"], va = H(["b.....", "bb....", "bbb...", "bBbb..", "bBbbb."], { b: "#1a2f38", B: "#3e5a66" }, "#050f14");
    function sa(a, t, l, f, i, r) { var n = Math.cos(i), e = Math.sin(i), o = Math.sin(r), h = Math.sin(r - .8), u = .6 + .4 * Math.sin(.5 * r); Q(a, t, l, 2 * f, 2 * f, da, function (a, t) { var l = a + .5 - f, i = t + .5 - f; if (l * l + i * i > 992.25)
        return 0; var r = l * n + i * e, c = -l * e + i * n; if (r > 23 || r < -31 || c > 16 || c < -16)
        return 0; var M, d = c - (r < 0 ? o * (r / 18) * (r / 18) * 3 : 0); if (r >= -18) {
        if (M = r >= 0 ? 8 * Math.sqrt(Math.max(0, 1 - r / 23 * (r / 23))) : 8 * (1 - .75 * Math.pow(-r / 18, 1.6)), Math.abs(d) < M)
            return Math.abs(d) < .4 * M && r > -10 && r < 16 ? 3 : 1;
        if (r > 5 && r < 13) {
            var v = (13 - r) / 8 * 6 * u;
            if (Math.abs(c) >= M && Math.abs(c) < M + v)
                return 2;
        }
    } if (r < -16) {
        var s = (-16 - r) / 15, g = c - (3 * o + h * s * 5), y = 1.5 + 7.5 * s;
        if (Math.abs(g) < y && !(s > .68 && Math.abs(g) < 14 * (s - .68)))
            return 2;
    } return 0; }); }
    function ga(a, t, f, i, r, n, e, o) { var h, u = .42 * i + r, c = t + 24 * Math.cos(u), M = f + 11 * Math.sin(u), d = Math.atan2(11 * Math.cos(u), 24 * -Math.sin(u)), v = Math.cos(d), s = Math.sin(d), g = (i + 3 * r) % 11, y = g < 1.8 ? g < .3 ? g / .3 : g > 1.5 ? (1.8 - g) / .3 : 1 : 0; if (e >= 1)
        for (a.fillStyle = "#c9ecf6", h = 1; h <= 5; h++) {
            var b = u - .13 * h, R = t + 24 * Math.cos(b), m = f + 11 * Math.sin(b), S = Math.atan2(11 * Math.cos(b), 24 * -Math.sin(b)), p = Math.cos(S), x = Math.sin(S), A = R - 24 * p, k = m - 24 * x, w = 3 + 2.2 * h;
            a.globalAlpha = .36 * (1 - h / 6) * n, a.fillRect(Math.round(A - x * w), Math.round(k + p * w), 2, 1), a.fillRect(Math.round(A + x * w), Math.round(k - p * w), 2, 1);
        } for (function (a, t, f, i, r, n, e) { var o = 32, h = Math.round(i / l * 64), u = Math.floor(r / l * 8), c = J("yeu|" + e, 64, 64, h + "|" + u, function (a) { sa(a, 0, 0, o, h / 64 * l, u / 8 * l); }); c ? Z(a, c, Math.round(t) - o, Math.round(f) - o, n) : (a.globalAlpha = n, sa(a, Math.round(t) - o, Math.round(f) - o, o, i, r)); }(a, c, M, d, 5 * i + r, (.42 + .16 * y) * n, o), a.fillStyle = "#c9ecf6", h = 0; h < 3; h++)
        a.globalAlpha = .34 * n, a.fillRect(Math.round(c + v * (22 - 8 * h) - s * (9 + h)), Math.round(M + s * (22 - 8 * h) + v * (9 + h)), 3 - h, 1), a.fillRect(Math.round(c + v * (22 - 8 * h) + s * (9 + h)), Math.round(M + s * (22 - 8 * h) - v * (9 + h)), 3 - h, 1); var P = (.5 * i + r) % 3 < .18, _ = .65 + .35 * Math.sin(3 * i + r); if (!P)
        for (h = -1; h <= 1; h += 2) {
            var I = Math.round(c + 15 * v - 4 * s * h), C = Math.round(M + 15 * s + 4 * v * h);
            e >= 1 && (a.globalAlpha = .3 * _ * n, a.fillStyle = "#ffb06a", a.fillRect(I - 1, C - 1, 4, 3)), a.globalAlpha = _ * n, a.fillStyle = "#ffd08a", a.fillRect(I, C, 2, 1), a.fillStyle = "#fff4d8", a.fillRect(I, C, 1, 1);
        } if (y > 0) {
        var q = Math.round(c + 2 * v), G = Math.round(M + 2 * s);
        g < .6 && j(a, q, G + 2, 4 + 26 * g, .45 * (4 + 26 * g), "#0a2630", .5 * (1 - g / .6) * n, 0, 0), a.globalAlpha = n, X(a, va, q, G - 2, v < 0, Math.round((1 - y) * va.h)), a.globalAlpha = .85 * n * y, a.fillStyle = "#e8fbff";
        var N = Math.floor(12 * i) % 3;
        a.fillRect(q - 5 + N, G + 1, 3, 1), a.fillRect(q + 2 - N, G + 1, 3, 1), a.fillRect(q - 1, G + 2, 2, 1);
    } }
    var ya = [null, "#0a1e28", "#06141c", "#1c0a16"];
    function ba(a, t) { var l = .55 * a + t, f = 18 + 5 * Math.sin(3 * l); return [Math.cos(l) * f, Math.sin(l) * f * .62]; }
    function Ra(a, t, l, f, i, r, n, e) { var o, h = [], u = Math.floor(15 * f), c = u / 15; if (n >= 1) {
        var M = 30 + 3 * Math.sin(1.4 * f + i);
        aa(a, t, l, M, .7 * M, "#ff6f8f", .2, r);
    } for (o = 0; o < 20; o++) {
        var d = ba(c - .17 * o, i);
        h.push(t + d[0], l + d[1], o < 2 ? 3.4 : Math.max(1.1, 3.1 - .1 * o));
    } var v = Math.round(t) - 27, s = Math.round(l) - 20; function g(a, t, l) { Q(a, t, l, 54, 40, ya, function (a, t) { for (var l = v + a + .5, f = s + t + .5, i = 0, r = 0; r < h.length; r += 3) {
        var n = l - h[r], e = f - h[r + 1], o = n * n + e * e, u = h[r + 2];
        if (o < u * u) {
            if (o < u * u * .16 && r > 3)
                return 3;
            i = 1;
        }
        else
            r % 9 == 6 && o < (u + 1.6) * (u + 1.6) && e < .5 * -u && (i = i || 2);
    } return i; }); } var y = J("giao|" + e, 54, 40, u, function (a) { g(a, 0, 0); }); y ? Z(a, y, v, s, .44 * r) : (a.globalAlpha = .44 * r, g(a, v, s)); var b = h[0] - h[3], R = h[1] - h[4], m = Math.sqrt(b * b + R * R) || 1; for (b /= m, R /= m, a.globalAlpha = .5 * r, a.fillStyle = "#0a1e28", o = 1; o <= 7; o++) {
        var S = h[0] + b * (3 + o), p = h[1] + R * (3 + o), x = 1 + .55 * o + .8 * Math.sin(4 * f + .8 * o);
        a.fillRect(Math.round(S - R * x), Math.round(p + b * x), 1, 1), a.fillRect(Math.round(S + R * x), Math.round(p - b * x), 1, 1);
    } if (a.globalAlpha = .9 * r, a.fillStyle = "#ff8aa4", a.fillRect(Math.round(h[0] + 2 * b - 2 * R), Math.round(h[1] + 2 * R + 2 * b), 1, 1), a.fillRect(Math.round(h[0] + 2 * b + 2 * R), Math.round(h[1] + 2 * R - 2 * b), 1, 1), n >= 1) {
        var A = 3 * Math.floor(7 * f % 20);
        a.globalAlpha = .8 * r, a.fillStyle = "#ffd27a", a.fillRect(Math.round(h[A]), Math.round(h[A + 1]), 1, 1);
    } var k = n >= 1 ? 5 : 3; for (o = 0; o < k; o++) {
        var w = 2.4 + .7 * o, P = (f + 1.37 * o + i) % w / w;
        if (!(P > .62)) {
            var _ = P / .62, I = t + 13 * Math.sin(2.1 * o + i) + 1.2 * Math.sin(3 * f + o), C = l + 7 * Math.cos(1.3 * o + i) - 14 * _, G = (o % 2 ? 2 : 3) * (.6 + .5 * _);
            if (_ < .88)
                j(a, I, C, G, G, "#f4fdff", .9 * r, 0, 0), a.fillStyle = "#ffffff", a.fillRect(Math.round(I - .45 * G), Math.round(C - .45 * G), 1, 1);
            else {
                var N = (_ - .88) / .12;
                a.globalAlpha = (1 - N) * r, a.fillStyle = "#f4fdff", a.fillRect(Math.round(I - G - 1 - 2 * N), Math.round(C), 1, 1), a.fillRect(Math.round(I + G + 1 + 2 * N), Math.round(C), 1, 1), a.fillRect(Math.round(I), Math.round(C - G - 1 - 2 * N), 1, 1), j(a, I, C + G, G + 1 + 5 * N, .45 * (G + 1 + 5 * N), "#d6f3fc", .6 * (1 - N) * r, 0, 0);
            }
        }
    } var D = (f + 2 * i) % 7; if (D < 1.4 && n >= 1) {
        for (D < 1 && j(a, t, l, 4 + 24 * D, .5 * (4 + 24 * D), "#ffd27a", .42 * (1 - D) * r, 3, 0), a.fillStyle = "#f4fdff", o = 0; o < 10; o++) {
            var W = (1.6 * D + .13 * o) % 1;
            a.globalAlpha = .9 * (1 - W) * r, a.fillRect(Math.round(t + Math.cos(2.39 * o) * (4 + o % 4 * 3)), Math.round(l + 4 * Math.sin(2.39 * o) - 11 * W), 1, 1);
        }
        for (o = 0; o < 3; o++) {
            var T = (D / 1.4 + o / 3) % 1;
            q(a, t + 12 * Math.cos(2.1 * o + D), l - 6 - 10 * T, 2, "#ffd27a", .9 * Math.sin(T * Math.PI) * r);
        }
    } }
    function ma(a, t, l, f, i, r, n, e, o) { var h = 58 * (o < 1 ? 1 - Math.pow(1 - o, 3) : 1); if (j(a, t, l, h, h, f, .46 * n, e >= 1 ? 5 : 3, Math.floor(6 * i)), e >= 1) {
        var u = (.32 * i + r) % 1, c = 6 + u * (h - 6);
        j(a, t, l, c, c, f, .24 * n * (1 - u), 2, 0);
    } o < 1 && j(a, t, l, h + 3, h + 3, "#ffffff", .7 * (1 - o), 0, 0); }
    var Sa = {};
    function pa(t, l, f, i, r, n, e, o) { var h = a.Pixel, u = function (a) { var t = d(), l = t && t.BAC && t.BAC[a]; return l ? l.ten : ""; }(l); if (u) {
        var c = F(l), M = e * (o < 1 ? Math.min(1, o / .6) : 1), v = Math.round(i + (U[l] || -30) + Math.sin(2 * r + n) + (o < 1 ? -6 * (1 - o) : 0));
        t.globalAlpha = M, h && h.text && h.text(t, f, v, "Luồng " + u, c, "#000000", "600 7px " + h.MAP_FONT, "center");
        var s = Sa[c] || (Sa[c] = H(["mmmmm", ".mmm.", "..m.."], { m: c }, "#0a1a20"));
        t.globalAlpha = M, X(t, s, f, v + 5 + Math.round(2 * Math.abs(Math.sin(3 * r + n))), !1);
    } }
    t._dauHinh = { chim: ra, caCon: ca, vayLung: va, ve: X }, t.veDau = function (a, t, l, f, i, r, n) { if (a && t && t.length) {
        var e, o = M(), h = a.canvas ? a.canvas.width : 4e3, u = a.canvas ? a.canvas.height : 4e3, d = {};
        for (null == n && (n = 1), a.save(), e = 0; e < t.length; e++) {
            var v = t[e];
            if (v && K[v.t]) {
                var s = Math.round(v.x - l), g = Math.round(v.y - f);
                if (!(s < -90 || g < -100 || s > h + 90 || g > u + 90)) {
                    var y = v.t + "|" + Math.round(v.x) + "|" + Math.round(v.y);
                    d[y] = 1, (null == O[y] || O[y] > i) && (O[y] = i, V++);
                    var b = Math.min(1, (i - O[y]) / .9), R = 37 * c(Math.round(v.x), Math.round(v.y), 3), m = n * (.2 + .8 * b);
                    r ? ("pham" === v.t && ha(a, s, g, i, R, m, o), pa(a, v.t, s, g, i, R, n, b)) : (ma(a, s, g, F(v.t), i, R, m, o, b), "pham" === v.t ? oa(a, s, g, i, R, m, o) : "linh" === v.t ? Ma(a, s, g, i, R, m, o) : "yeu" === v.t ? ga(a, s, g, i, R, m, o, y) : Ra(a, s, g, i, R, m, o, y));
                }
            }
        }
        if (a.restore(), V > 24) {
            var S = {}, p = 0;
            for (var x in d)
                null != O[x] && (S[x] = O[x], p++);
            for (var A in O = S, V = p, z)
                d[A.slice(A.indexOf("|") + 1)] || delete z[A];
        }
    } }, t.DAU_R = 58;
    var xa = "#14100a", Aa = "#f1cf7a", ka = "#a8782c", wa = ["#7fd6ee", "#3fc4a8", "#3a7fe0"], Pa = ["#d4f6ff", "#a8f5e2", "#a9cdff"], _a = { tha: "#ff7a5c", nhip: "#ffd27a", keo: "#8ff59a" }, Ia = H(["..kkk..", ".kgggk.", "kgGGGgk", "kgGwGgk", "kgGGGgk", ".kgggk.", "..kkk.."], { k: xa, g: Aa, G: ka, w: "#ffffff" }, null), Ca = H([".ww.w", "wwwww", ".ww.w"], { w: "#f4fbff" }, xa), qa = H([".s.", ".s.", "s.s", ".s."], { s: "#cfdde6" }, xa);
    function Ga(a, t, l, f, i, r) { a.fillStyle = xa, a.fillRect(t + 1, l, f - 2, i), a.fillRect(t, l + 1, f, i - 2), a.fillStyle = ka, a.fillRect(t + 1, l + 1, f - 2, i - 2), a.fillStyle = Aa, a.fillRect(t + 1, l + 1, f - 2, 1), a.fillRect(t + 1, l + 1, 1, i - 2), a.fillStyle = r || "#0a1a1f", a.fillRect(t + 2, l + 2, f - 4, i - 4); }
    function Na(a, t, l, f, i) { a.fillStyle = "rgba(0,0,0,0.32)", a.fillRect(t + 1, l + 2, f, i); }
    function Da(a, t, l, f) { for (var i = [1, 3, 5, 7, 7], r = [0, 1, 3, 5, 0], n = 0; n < 5; n++) {
        var e = l - n;
        a.fillStyle = xa, a.fillRect(t - (i[n] >> 1), e, i[n], 1), r[n] && (a.fillStyle = f, a.fillRect(t - (r[n] >> 1), e, r[n], 1));
    } }
    function Wa(a) { var t = a.getTransform ? a.getTransform() : null, l = t && t.a ? t.a : 1, f = t && t.d ? t.d : 1, i = a.canvas ? a.canvas.width : 4e3, r = a.canvas ? a.canvas.height : 4e3, n = t ? -t.e / l : 0, e = t ? -t.f / f : 0; return { x0: n, y0: e, x1: n + i / l, y1: e + r / f }; }
    function Ta(a, t, l, f) { return Math.max(a.x0 + f + l, Math.min(a.x1 - f - l, t)); }
    function Ea(a, t, l, f, i) { return Math.max(a.y0 + i + l, Math.min(a.y1 - i - f, t)); }
    function Ba(t, l, f, i, r, n, e, o) { var h = a.Pixel; h && h.text && h.text(t, l, f, i, r, o || "#000000", "600 " + n + "px " + h.MAP_FONT, e || "center"); }
    function Ya(a) { var t = d(), l = t && t.VUNG; if (!l)
        return a < .34 ? 0 : a < .68 ? 1 : 2; for (var f = 0; f < l.length; f++)
        if (a < l[f].den)
            return f; return l.length - 1; }
    t.vungCua = Ya, t.veThanhQuang = function (a, t, f, i) { var e, c = d(), v = r(i.luc), s = Ya(v), g = i.t || 0, y = r(i.ra || 0), b = M(), R = 42, m = i.ben < 0 ? -1 : 1, S = Wa(a), p = (t = Math.round(Ta(S, t, 26, 3))) - 4, x = (f = Math.round(Ea(S, f, 52, 0, 3)) - Math.round(7 * y)) - 46, A = p + 2, k = x + 2; a.save(), a.globalAlpha = 1 - y * y, Na(a, p, x, 9, 46), Ga(a, p, x, 9, 46); var w = c && c.VUNG ? c.VUNG : [{ tu: 0, den: .34 }, { tu: .34, den: .68 }, { tu: .68, den: 1 }]; for (e = 0; e < 3; e++) {
        var P = w[e], _ = k + R - Math.round(Math.min(1, P.den) * R), I = k + R - Math.round(P.tu * R);
        a.fillStyle = u(n(wa[e]), e === s ? .3 : .12), a.fillRect(A, _, 5, I - _);
    } var C = Math.round(v * R), q = n(wa[s]); if (C > 0) {
        var G = k + R - C;
        if (a.fillStyle = wa[s], a.fillRect(A, G, 5, C), a.fillStyle = u(h(q, .4)), a.fillRect(A, G, 1, C), a.fillStyle = u(o(q, .32)), a.fillRect(A + 5 - 1, G, 1, C), a.fillStyle = Pa[s], a.fillRect(A, G, 5, 1), b >= 1 && C > 2 && (a.fillStyle = "#ffffff", a.fillRect(A + Math.floor(9 * g) % 5, G, 1, 1)), b >= 1 && C > 5)
            for (e = 0; e < 3; e++) {
                var N = (.85 * g + .37 * e) % 1, D = k + R - 2 - Math.floor(N * (C - 3));
                a.fillStyle = "rgba(255,255,255," + (.75 * (1 - N)).toFixed(2) + ")", a.fillRect(A + 1 + 2 * e % 4, D, 1, 1);
            }
        y > 0 && y < .3 && (a.globalAlpha = .85 * (1 - y / .3), a.fillStyle = "#ffffff", a.fillRect(A, G, 5, C), a.globalAlpha = 1 - y * y);
    } for (e = 1; e < 3; e++) {
        var W = k + R - Math.round(w[e].tu * R);
        a.fillStyle = "rgba(20,16,10,0.7)", a.fillRect(A, W, 5, 1), a.fillStyle = xa, a.fillRect(p - 2, W - 1, 2, 3), a.fillRect(p + 9, W - 1, 2, 3), a.fillStyle = Aa, a.fillRect(p - 1, W, 1, 1), a.fillRect(p + 9, W, 1, 1);
    } if (a.fillStyle = xa, a.fillRect(t - 2, x - 3, 5, 3), a.fillRect(t - 1, x - 4, 3, 1), a.fillRect(t - 2, x + 46, 5, 2), a.fillStyle = v > .97 ? "#ffffff" : Aa, a.fillRect(t - 1, x - 3, 3, 2), a.fillStyle = "#fbe7a6", a.fillRect(t - 1, x - 3, 1, 1), a.fillStyle = ka, a.fillRect(t - 1, x + 46, 3, 1), v > .94 && b >= 1)
        for (a.fillStyle = "#fff6c8", e = 0; e < 4; e++) {
            var T = 5 * g + e * l / 4;
            a.fillRect(Math.round(t + 5 * Math.cos(T)), Math.round(x - 2 + 3 * Math.sin(T)), 1, 1);
        } var E = Math.max(k, k + R - C), B = m > 0 ? p + 9 + 1 : p - 2; !function (a, t, l, f, i) { for (var r = [1, 3, 5, 7, 5], n = [0, 1, 3, 5, 0], e = 0; e < 5; e++) {
        var o = t + e * f;
        a.fillStyle = xa, a.fillRect(o, l - (r[e] >> 1), 1, r[e]), n[e] && (a.fillStyle = i, a.fillRect(o, l - (n[e] >> 1), 1, n[e]));
    } }(a, B, E, m, Pa[s]); var Y = null == i.doi ? 1 : i.doi; Ba(a, B + 7 * m, E + 3 - (Y < .16 ? Math.round(3 * (1 - Y / .16)) : 0), w[s] && w[s].ten ? w[s].ten : ["Nông", "Giữa", "Sâu"][s], Pa[s], 8, m > 0 ? "left" : "right"), a.restore(); }, t.veNgam = function (a, t, f, i) { var n, e = i.t || 0, o = M(), h = Ya(r(i.luc)), u = i.trung ? "#ffe17a" : Pa[h], c = i.trung ? "#ffb84a" : wa[h]; if (i.gio && (t += 3 * Math.sin(3.1 * e) + 1.5 * Math.sin(7.3 * e), f += 1.2 * Math.sin(2.3 * e)), t = Math.round(t), f = Math.round(f), a.save(), i.tu && o >= 1) {
        var d = t - i.tu.x, v = f - i.tu.y, s = Math.sqrt(d * d + v * v) || 1, g = Math.min(70, 24 + .3 * s) * (.3 + .7 * Math.abs(d) / s), y = Math.max(5, Math.round(s / 13)), b = 1.5 * e % 1;
        for (n = 0; n < y; n++) {
            var R = (n + b) / y;
            if (!(R > .93)) {
                var m = Math.round(i.tu.x + d * R), S = Math.round(i.tu.y + v * R - Math.sin(R * Math.PI) * g);
                a.globalAlpha = .35 + .65 * R, a.fillStyle = xa, a.fillRect(m, S + 1, 1, 1), a.fillStyle = u, a.fillRect(m, S, 1, 1);
            }
        }
    } var p = i.gio ? 11 : 9, x = Math.max(3, Math.round(.42 * p)); j(a, t, f + 1, p, x, "#000000", .5, 0, 0), j(a, t, f, p, x, c, .6, 0, 0), j(a, t, f, p, x, u, 1, 3, Math.floor(10 * e)), i.trung && j(a, t, f, p + 3, x + 1, u, .45 + .3 * Math.sin(8 * e), 0, 0); var A = 1.8 * e % 1, k = 2 + A * (p - 2); if (j(a, t, f, k, .42 * k, c, .75 * (1 - A), 0, 0), a.globalAlpha = 1, a.fillStyle = u, a.fillRect(t - 3, f, 2, 1), a.fillRect(t + 2, f, 2, 1), a.fillStyle = "#ffffff", a.fillRect(t, f, 1, 1), Da(a, t, f - 6 - Math.round(2 * Math.abs(Math.sin(4 * e))), u), i.trung && o >= 1)
        for (a.fillStyle = "#fff6c8", n = 0; n < 3; n++) {
            var w = 3 * -e + n * l / 3;
            a.fillRect(Math.round(t + Math.cos(w) * (p + 4)), Math.round(f + Math.sin(w) * (x + 2)), 1, 1);
        } a.restore(); }, t.veGiat = function (a, t, l, f) { var i, n = f.t || 0, e = f.tuoi || 0, o = M(); for (t = Math.round(t), l = Math.round(l), a.save(), i = 0; i < (o >= 1 ? 2 : 1); i++) {
        var h = (2.2 * e + .5 * i) % 1, u = 4 + 16 * h;
        j(a, t, l + 1, u, .42 * u, i ? "#ffe17a" : "#ffffff", .9 * (1 - h), 0, 0);
    } var c = Wa(a), d = r(e / .16), v = Math.round(Math.sin(46 * n)), s = Math.round(Ta(c, t, 15, 3)), g = Math.round(Ea(c, l - 31, 0, 40, 3)) - Math.round(6 * (1 - d)), y = s - 15 + v; a.globalAlpha = d, o >= 1 && (a.globalAlpha = d * (.3 + .25 * Math.sin(18 * e)), a.fillStyle = "#ffd36a", a.fillRect(y - 2, g + 1, 34, 11), a.fillRect(y - 1, g - 1, 32, 15), a.globalAlpha = d), Na(a, y, g, 30, 13), Ga(a, y, g, 30, 13, "#b8701a"), a.fillStyle = "#e8a43a", a.fillRect(y + 2, g + 2, 26, 4), a.fillStyle = "#f6c862", a.fillRect(y + 2, g + 2, 26, 1), Ba(a, s + v, g + 10, "Giật!", "#fffbe8", 8, "center", "#3a1e04"), Da(a, s, g + 13 + 4 + Math.round(2 * Math.abs(Math.sin(9 * n))), "#ffe17a"), a.restore(); }, t.veNo = function (a, t, f, i, r) { if (i < 1) {
        t = Math.round(t), f = Math.round(f), a.save(), a.globalAlpha = 1 - i * i;
        for (var n = 0; n < 8; n++) {
            var e = n / 8 * l + .2, o = 3 + 11 * i, h = o + (n % 2 ? 4 : 7) * (1 - .5 * i);
            a.fillStyle = n % 2 ? r || "#ffe17a" : "#ffffff", v(a, t + Math.cos(e) * o, f + Math.sin(e) * o * .7, t + Math.cos(e) * h, f + Math.sin(e) * h * .7);
        }
        var u = Math.round(3 * (1 - i));
        u > 0 && (a.fillStyle = "#ffffff", a.fillRect(t - u, f, 2 * u + 1, 1), a.fillRect(t, f - u, 1, 2 * u + 1)), a.restore();
    } }, t.veChuNoi = function (a, t, l, f, i, r) { r < 1 && (a.save(), a.globalAlpha = 1 - r * r, Ba(a, Math.round(t), Math.round(l - 9 * r), f, i || "#e8eef0", 8), a.restore()); }, t.veThanhCang = function (a, t, l, f) { var i = f.t || 0, e = M(), c = Math.max(0, Math.min(100, +f.cang || 0)), d = null != f.d, s = d ? 6 : 0, g = Wa(a); t = Math.round(Ta(g, t, 37, 3)), l = Math.round(Ea(g, l, 8 + s + 16, 0, 3)); var y = 1 === f.n, b = c >= 90, R = b || y ? Math.round(Math.sin(57 * i)) : 0, m = t - 28 + R, S = l - s - 8, p = m + 2, x = S + 2; if (a.save(), d) {
        var A = l - 2, k = Math.max(0, Math.min(100, +f.d || 0)), w = p + Math.round(k / 100 * 51), P = p + Math.round(.85 * 52), _ = k >= 85;
        if (a.fillStyle = "rgba(6,12,14,0.55)", a.fillRect(p - 2, A - 2, 56, 5), a.fillStyle = "rgba(214,243,252,0.45)", a.fillRect(p, A, P - p, 1), a.fillStyle = _ && Math.sin(22 * i) > 0 ? "#ff8a7a" : "rgba(255,96,80,0.85)", a.fillRect(P, A, p + 52 - P, 1), a.fillRect(P, A - 1, 1, 3), f.giu && e >= 1) {
            a.fillStyle = "rgba(143,245,154,0.9)";
            for (var I = w - 5 - 20 * i % 7; I > p + 3; I -= 7)
                a.fillRect(Math.round(I), A - 1, 1, 1), a.fillRect(Math.round(I) - 1, A, 1, 1), a.fillRect(Math.round(I), A + 1, 1, 1);
        }
        X(a, qa, p - 3, A, !1), X(a, Ca, w + (y ? Math.round(Math.sin(70 * i)) : 0), A, !1);
    } Na(a, m, S, 56, 8), Ga(a, m, S, 56, 8); var C = p + Math.round(36.4), q = p + Math.round(.9 * 52); a.fillStyle = "rgba(123,227,138,0.13)", a.fillRect(p, x, C - p, 4), a.fillStyle = "rgba(255,192,74,0.26)", a.fillRect(C, x, q - C, 4), a.fillStyle = "rgba(255,90,74," + (b && Math.sin(20 * i) > 0 ? .75 : .36) + ")", a.fillRect(q, x, p + 52 - q, 4); var G = Math.round(c / 100 * 52), N = b ? "#ff5a4a" : c >= 70 ? "#ffc04a" : "#7be38a", D = n(N); if (G > 0 && (a.fillStyle = N, a.fillRect(p, x, G, 4), a.fillStyle = u(h(D, .5)), a.fillRect(p, x, G, 1), a.fillStyle = u(o(D, .32)), a.fillRect(p, x + 4 - 1, G, 1), f.giu && e >= 1 && G > 3)) {
        a.fillStyle = "rgba(255,255,255,0.28)";
        for (var W = p - 6 + Math.floor(26 * i) % 6; W < p + G; W += 6)
            for (var T = 0; T < 4; T++) {
                var E = W + T;
                E >= p && E < p + G && a.fillRect(E, x + 4 - 1 - T, 1, 1);
            }
    } a.fillStyle = "rgba(20,16,10,0.75)", a.fillRect(C, x, 1, 4), a.fillRect(q, x, 1, 4), a.fillStyle = Aa, a.fillRect(C, S + 8, 1, 1), a.fillRect(q, S + 8, 1, 1); var B = p + Math.min(51, G); if (a.fillStyle = xa, a.fillRect(B - 1, S - 2, 3, 12), a.fillStyle = b ? "#ffe0d8" : "#ffffff", a.fillRect(B, S - 1, 1, 10), b && e >= 1 && (a.globalAlpha = .35 + .35 * Math.sin(18 * i), a.fillStyle = "#ff3a2a", a.fillRect(m, S - 1, 56, 1), a.fillRect(m, S + 8, 56, 1), a.fillRect(m - 1, S, 1, 8), a.fillRect(m + 56, S, 1, 8), a.globalAlpha = 1), function (a, t, l, f, i) { X(a, Ia, t, l, !1); var r = f ? 11 * i : .75 * -Math.PI, n = Math.round(t + 4 * Math.cos(r)), e = Math.round(l + 4 * Math.sin(r)); a.fillStyle = xa, v(a, t, l, n, e), a.fillRect(n - 1, e - 1, 3, 3), a.fillStyle = "#ffffff", a.fillRect(n, e, 1, 1); }(a, m - 6, S + 4, !!f.giu, i), f.goi) {
        var Y = null == f.goiTuoi ? 1 : f.goiTuoi, K = r(Y / .18), U = K * ("tha" === f.loai && Y > .34 && Math.floor(Y / .15) % 2 ? .5 : 1);
        a.globalAlpha = U, Ba(a, t + R, S - 3 - Math.round(5 * (1 - K)), f.goi, _a[f.loai] || "#ffffff", "nhip" === f.loai ? 8 : 9);
    } a.restore(); }, t.veHoLo = function (a, t, l, f) { var i = Math.round(t + -3 * f), r = Math.round(l - 9 * f); a.save(), a.fillStyle = "#2a1a0a", f > .5 ? (a.fillRect(i - 2, r - 3, 7, 4), a.fillRect(i + 3, r - 4, 3, 3)) : (a.fillRect(i - 2, r - 2, 5, 6), a.fillRect(i - 1, r - 5, 3, 3)), a.fillStyle = "#b8823a", f > .5 ? (a.fillRect(i - 1, r - 2, 5, 2), a.fillRect(i + 4, r - 3, 1, 1)) : (a.fillRect(i - 1, r - 1, 3, 4), a.fillRect(i, r - 4, 1, 2)), a.fillStyle = "#c94f3f", a.fillRect(f > .5 ? i + 2 : i - 1, r - 2, f > .5 ? 1 : 3, 1), a.restore(); };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #477: LinhNguVFX, THOI, TONG, CAO_DAU
// ============================================================================
!function (a) {
    "use strict";
    var t = a.LinhNguVFX = {}, r = 2 * Math.PI;
    t.THOI = { TRIEU: .5, BAY: .75, HIEN: 1.5, THU: .45 };
    var e = t.THOI.TRIEU, n = e + t.THOI.BAY, l = n + t.THOI.HIEN, o = l + t.THOI.THU, h = e + .5 * t.THOI.BAY;
    t.TONG = o, t.CAO_DAU = 104, t.LUC_MON = h;
    var i = { h: .24, dau: "tu", duoi: "dai", lung: "buom", van: "vay", vn: .2, rau: 1, dRau: .14, rauKieu: "truoc" }, f = { id: "linh_ngu", ten: "Linh Ngư", bac: "linh", than: "#7fdcc2", vay: "#2a8f7c", bung: "#effff7", dai: 24, sang: "#9ff8e4" }, u = { id: "linh_ngu_hoa", ten: "Linh Ngư", bac: "linh", than: "#93ecd2", vay: "#e0a83a", bung: "#fffbe6", dai: 24, sang: "#ffe49a" };
    t.CA = f, t.CA_HOA = u;
    var d = "#ffd67a", c = { linh: { c: "#8ff5df", n: "#d8fff4", v: d, mon: "long", vh: "#e0a83a", sh: "#ffe49a", rung: 1.2, tia: 10, dai: 32, chu: "#9ff8e4" }, yeu: { c: "#ffb06a", n: "#ffe6cc", v: "#d58bff", mon: "yeu", vh: "#9b3fd0", sh: "#ffb06a", rung: 2.2, tia: 12, dai: 40, chu: "#ffc48a" }, giao: { c: "#ff6f8f", n: "#ffe0e8", v: d, mon: "long", vh: "#f2c14e", sh: "#ffe49a", rung: 3.5, tia: 14, dai: 48, chu: "#ff9db2" } };
    t.SAC = c;
    var v = {};
    function g(a) { return a < 0 ? 0 : a > 1 ? 1 : a; }
    function M(a) { return 1 - (1 - (a = g(a))) * (1 - a) * (1 - a); }
    function s() { return a.Quality ? a.Quality.tier : 2; }
    function y(t, r) { a.Audio && a.Audio.play && a.Audio.play(t, r); }
    function b(a, t) { var r = parseInt(String(a).replace("#", ""), 16) || 0; return "rgba(" + (r >> 16 & 255) + "," + (r >> 8 & 255) + "," + (255 & r) + "," + g(t).toFixed(3) + ")"; }
    function p() { return a.VanCanVFX; }
    function x() { return a.SceneWorld || null; }
    function m(a) { var t = a && a.map; return t && (t.data && t.data.id || t.id) || null; }
    function S(r) { var e = x(), n = e && e.player, l = a.Player; return n && (r.px = l && l.viewX ? l.viewX(n) : n.x, r.py = l && l.viewY ? l.viewY(n) : n.y), { x: r.px, y: r.py - t.CAO_DAU, nguc: r.py - 30 }; }
    var k = null, I = { k: "#2a1712", r: "#c8392b", R: "#8e2219", l: "#e8604c", g: "#f2c14e", G: "#b07f22", w: "#fff3c4", t: "#2f8f83", T: "#1d5e57", n: "#1e3150", s: "#8d969c", S: "#b9c1c6", m: "#e4f8ff", M: "#a9dceb" };
    function R() { var a, t, r = []; for (t = 0; t < 42; t++)
        for (r.push([]), a = 0; a < 46; a++)
            r[t].push(""); function e(a, t, e, n, l) { for (var o = t; o <= n; o++)
        for (var h = a; h <= e; h++) {
            var i = h + 1, f = o + 1;
            f >= 0 && f < 42 && i >= 0 && i < 46 && (r[f][i] = l);
        } } for (e(3, 37, 16, 37, "m"), e(5, 36, 8, 36, "m"), e(11, 36, 14, 36, "m"), e(4, 38, 14, 38, "M"), e(27, 37, 40, 37, "m"), e(29, 36, 32, 36, "m"), e(35, 36, 38, 36, "m"), e(29, 38, 39, 38, "M"), e(9, 4, 34, 4, "g"), e(8, 5, 35, 5, "t"), e(6, 6, 37, 6, "t"), e(4, 7, 39, 7, "t"), e(3, 8, 40, 8, "t"), a = 5; a <= 38; a += 3)
        for (t = 6; t <= 8; t++)
            "t" === r[t + 1][a + 1] && (r[t + 1][a + 1] = "T"); for (e(3, 9, 40, 9, "G"), e(1, 7, 2, 7, "g"), e(0, 6, 0, 6, "g"), e(2, 8, 2, 8, "g"), e(41, 7, 42, 7, "g"), e(43, 6, 43, 6, "g"), e(41, 8, 41, 8, "g"), e(8, 3, 8, 3, "g"), e(7, 2, 7, 2, "g"), e(35, 3, 35, 3, "g"), e(36, 2, 36, 2, "g"), e(21, 1, 22, 2, "w"), e(20, 2, 20, 2, "g"), e(23, 2, 23, 2, "g"), e(21, 0, 22, 0, "g"), e(21, 3, 22, 3, "g"), e(5, 10, 38, 11, "r"), e(5, 12, 38, 12, "R"), e(5, 10, 38, 10, "l"), e(9, 13, 12, 36, "r"), e(9, 13, 9, 36, "l"), e(12, 13, 12, 36, "R"), e(31, 13, 34, 36, "r"), e(31, 13, 31, 36, "l"), e(34, 13, 34, 36, "R"), e(9, 23, 12, 23, "g"), e(31, 23, 34, 23, "g"), e(9, 33, 12, 33, "g"), e(31, 33, 34, 33, "g"), e(8, 35, 13, 37, "s"), e(8, 35, 13, 35, "S"), e(30, 35, 35, 37, "s"), e(30, 35, 35, 35, "S"), e(7, 19, 36, 20, "r"), e(7, 21, 36, 21, "R"), a = 9; a <= 34; a += 5)
        e(a, 20, a, 20, "g"); e(16, 13, 27, 18, "g"), e(17, 14, 26, 17, "n"), e(18, 14, 18, 16, "g"), e(20, 14, 20, 16, "g"), e(19, 15, 19, 15, "g"), e(23, 14, 25, 14, "g"), e(23, 15, 23, 16, "g"), e(25, 15, 25, 16, "g"); var n = []; for (t = 0; t < 42; t++)
        for (a = 0; a < 46; a++)
            r[t][a] || (t > 0 && r[t - 1][a] && "k" !== r[t - 1][a] || t < 41 && r[t + 1][a] && "k" !== r[t + 1][a] || a > 0 && r[t][a - 1] && "k" !== r[t][a - 1] || a < 45 && r[t][a + 1] && "k" !== r[t][a + 1]) && n.push([a, t]); for (var l = 0; l < n.length; l++)
        r[n[l][1]][n[l][0]] = "k"; return { o: r, w: 46, h: 42, ax: 22.5, ay: 29 }; }
    function A() { if (k)
        return k; var a = R(); if (k = { w: a.w, h: a.h, ax: a.ax, ay: a.ay, o: a.o, cv: null, trang: null }, "undefined" == typeof document || !document.createElement)
        return k; var t = document.createElement("canvas"); t.width = a.w, t.height = a.h; var r = t.getContext && t.getContext("2d"); if (!r)
        return k; for (var e = 0; e < a.h; e++)
        for (var n = 0; n < a.w; n++) {
            var l = a.o[e][n];
            l && (r.fillStyle = I[l], r.fillRect(n, e, 1, 1));
        } var o = document.createElement("canvas"); o.width = a.w, o.height = a.h; var h = o.getContext("2d"); return h.drawImage(t, 0, 0), h.globalCompositeOperation = "source-in", h.fillStyle = "#fffbe8", h.fillRect(0, 0, a.w, a.h), k.cv = t, k.trang = o, k; }
    t._luoiMon = R;
    var P = [];
    function H(a, t) { a.hat.length < 140 && a.hat.push(t); }
    function C(a, t, r, e, n, l, o, h) { a.vong.push({ x: t, y: r, r0: e, r1: n, mau: l, t: 0, dur: o, nuoc: !!h }); }
    function w(a, t, r) { return a < r && t >= r; }
    function T(t, l, i) { var f, u, d, v = s(), g = t.th || c.linh; if (w(l, i, e)) {
        y("ln_vuot", "giao" === t.bac ? { rate: .8 } : "yeu" === t.bac ? { rate: .9 } : void 0), v >= 1 && a.Camera && a.Camera.shake && a.Camera.shake(g.rung, "giao" === t.bac ? .3 : .12);
        var M = v >= 2 ? 16 : v >= 1 ? 9 : 0;
        for (f = 0; f < M; f++)
            u = Math.PI * (.15 + .7 * Math.random()), d = 40 + 50 * Math.random(), H(t, { k: "giot", x: t.bx, y: t.by, vx: Math.cos(u) * d * (Math.random() < .5 ? -.7 : .7), vy: -Math.sin(u) * d, g: 170, t: 0, dur: .7, mau: Math.random() < .3 ? "#bfe6f0" : "#eefcff", s: Math.random() < .3 ? 2 : 1 });
        C(t, t.bx, t.by, 3, 22, "#e8fbff", .8, !0), C(t, t.bx, t.by, 5, 34, g.c, 1.15, !0), "giao" === t.bac && C(t, t.bx, t.by, 8, 50, g.v, 1.4, !0);
    } if (w(l, i, h)) {
        y("ln_mon", "yeu" === t.bac ? { rate: .85 } : void 0), C(t, t.gx, t.gy, 3, 34, g.v, .45, !1), C(t, t.gx, t.gy, 2, 22, "#ffffff", .3, !1);
        var b = v >= 2 ? 22 : v >= 1 ? 10 : 0, p = [g.v, "yeu" === g.mon ? "#ff7a3a" : "#e8604c", g.c, "#fff3c4"];
        for (f = 0; f < b; f++)
            H(t, { k: "sang", x: t.gx + 40 * (Math.random() - .5), y: t.gy - 24 + 34 * Math.random(), vx: 18 * (Math.random() - .5), vy: -22 - 34 * Math.random(), g: -10, t: 0, dur: .7 + .4 * Math.random(), mau: p[f % p.length], s: Math.random() < .35 ? 2 : 1 });
    } if (w(l, i, n)) {
        var x = S(t);
        y("ln_hien"), C(t, x.x, x.y, 4, 30, "#ffffff", .35, !1), C(t, x.x, x.y + 4, 6, 26, g.c, .6, !1), "giao" === t.bac && C(t, x.x, x.y + 4, 8, 44, g.v, .9, !1), a.VFX && a.VFX.spawnText && a.VFX.spawnText(t.px, x.y - 22 - Math.round(10 * (t.k - 1)), t.chu, g.chu);
    } if (w(l, i, o)) {
        var m = S(t);
        for (C(t, m.x, m.nguc, 2, 18, g.c, .4, !1), f = 0; f < (v >= 1 ? 8 : 0); f++)
            u = f / 8 * r, H(t, { k: "sang", x: m.x, y: m.nguc, vx: 34 * Math.cos(u), vy: 20 * Math.sin(u) - 8, g: 30, t: 0, dur: .5, mau: f % 2 ? g.v : g.c, s: 1 });
    } }
    function N(a, t) { var r, o = s(), h = a.th || c.linh; if (a.t < e && o >= 1 && (Math.random() < (o >= 2 ? .7 : .35) && H(a, { k: "sang", x: a.bx + 22 * (Math.random() - .5), y: a.by + 6 * (Math.random() - .5), vx: 0, vy: -18 - 22 * Math.random(), g: 0, t: 0, dur: .6, mau: Math.random() < .5 ? h.c : h.n, s: 1 }), Math.random() < .3 && H(a, { k: "bot", x: a.bx + 12 * (Math.random() - .5), y: a.by + 2, vx: 0, vy: -10, g: 0, t: 0, dur: .5, s: 1 })), a.t >= n && a.t < l && o >= 1 && (a.hen -= t, a.hen <= 0)) {
        a.hen = o >= 2 ? .09 : .18;
        var i = S(a);
        H(a, { k: "vay", x: i.x + 18 * (Math.random() - .5), y: i.y + 4, vx: 12 * (Math.random() - .5), vy: 8 + 12 * Math.random(), g: 26, t: 0, dur: .9, mau: Math.random() < .5 ? h.c : h.v, s: 2 });
    } for (r = a.hat.length - 1; r >= 0; r--) {
        var f = a.hat[r];
        f.t += t, f.vy += (f.g || 0) * t, f.x += f.vx * t, f.y += f.vy * t, f.t >= f.dur && a.hat.splice(r, 1);
    } for (r = a.vong.length - 1; r >= 0; r--)
        a.vong[r].t += t, a.vong[r].t >= a.vong[r].dur && a.vong.splice(r, 1); }
    function O(a) { var r, i = a.t; if (i < e || i >= o)
        return null; if (i < n) {
        r = S(a);
        var f, u, d, c, v = (i - e) / t.THOI.BAY;
        if (v < .5) {
            var M = v / .5;
            f = a.bx + (a.gx - a.bx) * M, u = a.by + (a.gy - a.by) * Math.sin(M * Math.PI / 2), d = a.gx - a.bx, c = (a.gy - a.by) * Math.cos(M * Math.PI / 2) * Math.PI / 2;
        }
        else {
            var s = (v - .5) / .5;
            f = a.gx + (r.x - a.gx) * s, u = a.gy + (r.y - a.gy) * (1 - Math.cos(s * Math.PI / 2)), d = r.x - a.gx, c = (r.y - a.gy) * Math.sin(s * Math.PI / 2) * Math.PI / 2;
        }
        return { x: f, y: u, goc: Math.atan2(c, Math.abs(d) || 1), chieu: d < 0 ? -1 : d > 0 ? 1 : a.dir, s: 1, hoa: i >= h };
    } if (r = S(a), i < l) {
        var y = i - n;
        return { x: r.x, y: r.y + 1.5 * Math.sin(3 * y), goc: .12 * Math.sin(6 * y) * Math.max(.3, 1 - .6 * y), chieu: a.dir, s: y < .1 ? 1.12 : 1.25, hoa: !0, v: y };
    } var b = function (a) { return (a = g(a)) * a * a; }((i - l) / t.THOI.THU), p = b < .2 ? 1.25 : b < .4 ? 1 : b < .6 ? .7 : b < .85 ? .45 : .25; return { x: r.x, y: r.y + (r.nguc - r.y) * b, goc: 1.1 * b, chieu: a.dir, s: p, hoa: !0, thu: b }; }
    function _(a, t, r, e, n, l) { l <= .02 || (a.globalAlpha = g(l), a.fillStyle = n, a.fillRect(Math.round(t), Math.round(r - e), 1, 2 * e + 1), a.fillRect(Math.round(t - e), Math.round(r), 2 * e + 1, 1), a.fillStyle = "#ffffff", a.fillRect(Math.round(t), Math.round(r), 1, 1)); }
    function G(a, t, r, e, n) { a.globalAlpha = g(n), a.fillStyle = "#5a3a10", a.fillRect(t - 2, r, 5, 1), a.fillRect(t, r - 2, 1, 5), a.fillStyle = e, a.fillRect(t - 1, r, 3, 1), a.fillRect(t, r - 1, 1, 3), a.fillStyle = "#fffbe8", a.fillRect(t, r, 1, 1); }
    function E(a, t, r, n) { var l = (n - e) / .36; if (!(l < 0 || l > 1)) {
        var o, h = Math.round(26 * Math.sin(l * Math.PI));
        if (!(h < 2)) {
            for (a.globalAlpha = .9 * (1 - .5 * l), o = 0; o < h; o++) {
                var i = Math.max(1, Math.round(6 - o / h * 4));
                a.fillStyle = o > h - 3 ? "#ffffff" : o % 3 == 0 ? "#bfe6f0" : "#eafcff", a.fillRect(t - Math.floor(i / 2), r - o, i, 1);
            }
            a.fillStyle = "#ffffff", a.fillRect(t - 3, r - h - 1, 1, 1), a.fillRect(t + 3, r - h, 1, 1), a.fillRect(t, r - h - 3, 1, 2);
        }
    } }
    function F(a, t, n, l, o) { var i = t.t, f = A(), u = t.th || c.linh; if (!(i < e + .04 || i > h + .55)) {
        var d, v, g = t.gx - n, y = t.gy - l, p = 0;
        if (i < h) {
            var x = (i - e - .04) / (h - e - .04);
            d = M(x), v = (v = .7 + .3 * M(x)) < .8 ? .75 : v < .93 ? .875 : 1;
        }
        else {
            var m = (i - h) / .55;
            d = 1 - m, v = 1, p = -Math.round(10 * m);
        }
        if (!(d <= .02)) {
            if (a.save(), a.imageSmoothingEnabled = !1, "yeu" === u.mon)
                return function (a, t, e, n, l, o, i, f) { var u, d = t.th, c = t.t, v = s(), g = Math.round(e), M = Math.round(n + i), y = Math.round(15 * o), p = Math.round(23 * o); if (v >= 1 && a.createRadialGradient) {
                    a.save(), a.translate(g, M), a.scale(y / p, 1);
                    var x = a.createRadialGradient(0, 0, 0, 0, 0, p + 10);
                    x.addColorStop(0, b("#1e0a2e", .75 * l)), x.addColorStop(.62, b("#3a1250", .5 * l)), x.addColorStop(.8, b(d.c, .32 * l)), x.addColorStop(1, b(d.c, 0)), a.globalAlpha = 1, a.fillStyle = x, a.fillRect(-p - 10, -p - 10, 2 * (p + 10), 2 * (p + 10)), a.restore();
                } a.lineWidth = 3, a.globalAlpha = .85 * l, a.strokeStyle = "#c4481e", a.beginPath(), a.ellipse(g + .5, M + .5, y, p, 0, 0, r), a.stroke(), a.lineWidth = 1, a.strokeStyle = d.c, a.beginPath(), a.ellipse(g + .5, M + .5, y, p, 0, 0, r), a.stroke(), a.strokeStyle = "#fff0d8", a.globalAlpha = .6 * l, a.beginPath(), a.ellipse(g + .5, M + .5, y - 2, p - 2, 0, 3 * f, 3 * f + .7 * Math.PI), a.stroke(); var m = v >= 2 ? 16 : v >= 1 ? 9 : 0; for (u = 0; u < m; u++) {
                    var S = u / m * r + .6 * f, k = g + Math.cos(S) * y, I = M + Math.sin(S) * p, R = 2 + Math.round(4 * Math.abs(Math.sin(9 * f + 2.3 * u)) * o);
                    a.globalAlpha = .9 * l, a.fillStyle = u % 3 ? d.c : "#ffe08a", a.fillRect(Math.round(k), Math.round(I - R), 1, R), a.fillStyle = "#fff6d8", a.fillRect(Math.round(k), Math.round(I - R), 1, 1);
                } if (v >= 1)
                    for (a.strokeStyle = d.v, a.globalAlpha = .7 * l, u = 0; u < 6; u++) {
                        var A = 1.8 * -f + u / 6 * r;
                        a.beginPath(), a.ellipse(g + .5, M + .5, y + 6, p + 6, 0, A, A + .45), a.stroke();
                    } for (u = 0; u < 6; u++) {
                    var P = 1.1 * f + u / 6 * r;
                    G(a, Math.round(g + Math.cos(P) * (y + 9)), Math.round(M + Math.sin(P) * (p + 8)), d.v, .9 * l);
                } c >= h && c < h + .22 && (a.globalAlpha = .9 * (1 - (c - h) / .22), a.fillStyle = "#fff6e8", a.beginPath(), a.ellipse(g + .5, M + .5, y - 1, p - 1, 0, 0, r), a.fill()); }(a, t, g, y, d, v, p, o), void a.restore();
            if (f.cv) {
                if (s() >= 1 && a.createRadialGradient) {
                    a.save(), a.translate(Math.round(g), Math.round(y - 6 + p)), a.scale(1, .8);
                    var S = "giao" === t.bac ? 44 : 34, k = a.createRadialGradient(0, 0, 0, 0, 0, S);
                    k.addColorStop(0, b("#fff6d8", .55 * d)), k.addColorStop(.55, b(u.c, .22 * d)), k.addColorStop(1, b(u.c, 0)), a.globalAlpha = 1, a.fillStyle = k, a.fillRect(-S, -S, 2 * S, 2 * S), a.restore();
                }
                var R = Math.round(g - f.ax * v), P = Math.round(y - f.ay * v + p);
                a.globalAlpha = d, a.drawImage(f.cv, R, P, Math.round(f.w * v), Math.round(f.h * v)), i >= h && i < h + .22 && (a.globalAlpha = .95 * (1 - (i - h) / .22), a.drawImage(f.trang, R, P, Math.round(f.w * v), Math.round(f.h * v)));
            }
            else
                a.globalAlpha = d, a.fillStyle = I.r, a.fillRect(Math.round(g - 13), Math.round(y - 16 + p), 4, 24), a.fillRect(Math.round(g + 9), Math.round(y - 16 + p), 4, 24), a.fillStyle = I.t, a.fillRect(Math.round(g - 20), Math.round(y - 22 + p), 40, 4);
            if (s() >= 1 && i < h + .2) {
                a.globalAlpha = .7 * d, a.strokeStyle = u.v, a.lineWidth = 1;
                var H = 4 * o;
                a.beginPath(), a.ellipse(Math.round(g) + .5, Math.round(y) + .5, 20, 9, 0, H, H + .9 * Math.PI), a.stroke(), a.strokeStyle = u.c, a.beginPath(), a.ellipse(Math.round(g) + .5, Math.round(y) + .5, 24, 11, 0, -H + Math.PI, -H + 1.8 * Math.PI), a.stroke(), "giao" === t.bac && (a.strokeStyle = u.n, a.beginPath(), a.ellipse(Math.round(g) + .5, Math.round(y - 4) + .5, 30, 15, 0, .7 * -H, .7 * -H + 1.1 * Math.PI), a.stroke());
            }
            a.restore();
        }
    } }
    function U(a, t, r, e) { var n = t.vet.length, l = t.th || c.linh; if (!(n < 2))
        for (var o = s() >= 1 ? n : Math.min(n, 4), h = n - o + 1; h < n; h++) {
            var i = t.vet[h - 1], f = t.vet[h], u = (h - (n - o) + 1) / o, d = 1 + Math.floor(3 * u) + ("giao" === t.bac ? 1 : 0);
            a.globalAlpha = .15 + .6 * u, a.fillStyle = f.hoa ? u > .7 ? "#fff3c4" : l.v : u > .7 ? l.n : l.c;
            for (var v = f.x - i.x, g = f.y - i.y, M = Math.max(1, Math.ceil(Math.sqrt(v * v + g * g) / 2)), y = 1; y <= M; y++) {
                var b = y / M;
                a.fillRect(Math.round(i.x + v * b - r - d / 2), Math.round(i.y + g * b - e - d / 2), d, d);
            }
        } }
    function W(a, t, e, n, l, o, h) { var i, f = s(), u = h && h.th || c.linh, d = h && h.k > 1 ? h.k : 1; if (f >= 1 && a.createLinearGradient) {
        var v = .28 + .08 * Math.sin(4 * o), g = Math.round(8 * d), M = a.createLinearGradient(t, e - 66, t, e + 44);
        M.addColorStop(0, b(u.c, 0)), M.addColorStop(.45, b("#fff6d8", v * l)), M.addColorStop(1, b(u.c, 0)), a.globalAlpha = 1, a.fillStyle = M, a.fillRect(Math.round(t - g), Math.round(e - 66), 2 * g, 110);
    } if (f >= 2) {
        a.save(), a.translate(t, e), a.scale(1, .78);
        var y = u.tia || 10;
        for (i = 0; i < y; i++) {
            var p = .7 * o + i / y * r, x = (30 + 5 * Math.sin(3 * o + i)) * d;
            a.globalAlpha = .2 * l, a.fillStyle = i % 2 ? u.v : u.c, a.beginPath(), a.moveTo(0, 0), a.lineTo(Math.cos(p - .07) * x, Math.sin(p - .07) * x), a.lineTo(Math.cos(p + .07) * x, Math.sin(p + .07) * x), a.closePath(), a.fill();
        }
        a.restore();
    } if (f >= 1 && a.createRadialGradient) {
        var m = Math.round(26 * d), S = a.createRadialGradient(t, e, 0, t, e, m);
        S.addColorStop(0, b("#fffbe8", .5 * l)), S.addColorStop(.5, b(u.c, .22 * l)), S.addColorStop(1, b(u.c, 0)), a.globalAlpha = 1, a.fillStyle = S, a.fillRect(t - m, e - m, 2 * m, 2 * m);
    } var k = Math.round(23 * d), I = Math.round(7 * d); for (a.globalAlpha = .65 * l, a.strokeStyle = u.c, a.lineWidth = 1, a.beginPath(), a.ellipse(Math.round(t) + .5, Math.round(e + I) + .5, k, 8, 0, 0, r), a.stroke(), i = 0; i < 8; i++) {
        var R = 1.3 * o + i / 8 * r, A = Math.sin(R) < 0;
        G(a, Math.round(t + Math.cos(R) * k), Math.round(e + I + 8 * Math.sin(R)), u.v, l * (A ? .45 : 1));
    } if (h && "giao" === h.bac && (a.globalAlpha = .5 * l, a.strokeStyle = u.v, a.beginPath(), a.ellipse(Math.round(t) + .5, Math.round(e + I - 3) + .5, k + 8, 11, -.18, 1.6 * -o, 1.6 * -o + 1.4 * Math.PI), a.stroke()), f >= 1)
        for (i = 0; i < 6; i++) {
            var P = 2.2 * o + i / 6 * r, H = Math.abs(Math.sin(3 * o + 1.7 * i));
            _(a, t + 30 * Math.cos(P) * d, e - 4 + 14 * Math.sin(P), H > .75 ? 2 : 1, i % 2 ? "#fff4c8" : u.n, l * H);
        } }
    function L(a, t, r, e, n, l) { var o = p(); if (o && o.veCa) {
        var h = r.hoa ? t.caHoa || u : t.ca || f, i = Math.round(r.x - e), d = Math.round(r.y - n), c = null != r.v ? Math.floor(7 * l) % 6 : null != r.thu ? 2 : Math.floor(15 * l) % 6;
        a.save(), a.globalAlpha = null != r.thu ? 1 - 4 * Math.max(0, r.thu - .75) : 1, a.translate(i, d), r.chieu < 0 && a.scale(-1, 1), o.veCa(a, h, 0, 0, r.s * (t.k || 1), r.goc, l, { khung: c }), a.restore();
    } }
    t.batDau = function (a, t, r) { if (!((e = p()) && e.HINH && (e.HINH[f.id] || (e.HINH[f.id] = i), e.HINH[u.id] || (e.HINH[u.id] = i), 1) && isFinite(a) && isFinite(t)))
        return !1; var e, n = x(), o = c[r && r.bac] || c.linh, h = f, d = u, g = 1; r && r.ca && r.ca.id && (d = function (a, t) { var r = a.id + "_hoa"; if (!v[r]) {
        var e = {};
        for (var n in a)
            Object.prototype.hasOwnProperty.call(a, n) && (e[n] = a[n]);
        e.id = r, e.vay = t.vh, e.sang = t.sh, v[r] = e;
    } var l = p(); return l && l.HINH && l.HINH[a.id] && !l.HINH[r] && (l.HINH[r] = l.HINH[a.id]), v[r]; }(h = r.ca, o), g = Math.max(.6, Math.min(1.6, Math.round(o.dai / (1.25 * (h.dai || 24)) * 20) / 20))); for (var M = 0; M < P.length; M++)
        P[M].t < l && (P[M].t = l); P.length >= 3 && P.shift(); var s = { t: 0, bx: a, by: t, px: a, py: t + 40, mapId: m(n), hat: [], vong: [], vet: [], hen: 0, th: o, ca: h, caHoa: d, k: g, bac: r && r.bac || "linh", chu: r && r.chu || "+1 Linh Ngư" }, b = S(s); return s.gx = (a + b.x) / 2, Math.abs(b.x - a) < 36 && (s.gx = b.x + 42 * (a > b.x ? 1 : -1)), s.gy = Math.min(t, b.y) - 26, s.dir = b.x >= s.gx ? 1 : -1, P.push(s), y("ln_trieu"), A(), !0; }, t.update = function (a) { if (P.length) {
        a = Math.max(0, Math.min(.1, Number(a) || 0));
        for (var t = m(x()), r = P.length - 1; r >= 0; r--) {
            var l = P[r];
            if (l.mapId && t && l.mapId !== t)
                P.splice(r, 1);
            else {
                var i = l.t;
                l.t += a, T(l, i, l.t), N(l, a);
                var f = O(l);
                f && l.t > e && l.t < n + .05 ? (l.vet.push({ x: f.x, y: f.y, hoa: l.t >= h }), l.vet.length > 14 && l.vet.shift()) : l.vet.length && l.vet.shift(), l.t >= o + 1 && !l.hat.length && !l.vong.length && P.splice(r, 1);
            }
        }
    } }, t.reset = function () { P.length = 0; }, t.dem = function () { return P.length; }, t._ds = function () { return P; }, t._viTriCa = O, t.veNen = function (a, t, n, l) { if (P.length && a) {
        var o = s();
        a.save();
        for (var h = 0; h < P.length; h++) {
            var i = P[h], f = Math.round(i.bx - t), u = Math.round(i.by - n), d = i.t, v = i.th || c.linh;
            if (d < e + .3) {
                var g = d < e ? M(d / e) : 1 - (d - e) / .3, y = "giao" === i.bac ? 36 : "yeu" === i.bac ? 30 : 26;
                if (o >= 1 && a.createRadialGradient) {
                    a.save(), a.translate(f, u), a.scale(1, .42);
                    var p = a.createRadialGradient(0, 0, 0, 0, 0, y);
                    p.addColorStop(0, b(v.n, .7 * g)), p.addColorStop(.45, b(v.c, .38 * g)), p.addColorStop(1, b(v.c, 0)), a.globalAlpha = 1, a.fillStyle = p, a.fillRect(-y, -y, 2 * y, 2 * y), a.restore();
                }
                a.globalAlpha = .85 * g, a.strokeStyle = v.c, a.lineWidth = 1;
                var x = 5 * l;
                a.beginPath(), a.ellipse(f + .5, u + .5, 8 + 5 * g, 3.4 + 2 * g, 0, x, x + 1.25 * Math.PI), a.stroke(), a.strokeStyle = v.n, a.beginPath(), a.ellipse(f + .5, u + .5, 14 + 6 * g, 6 + 2.5 * g, 0, .8 * -x, .8 * -x + Math.PI), a.stroke();
            }
            for (var m = 0; m < i.vong.length; m++) {
                var S = i.vong[m];
                if (S.nuoc) {
                    var k = S.t / S.dur, I = S.r0 + (S.r1 - S.r0) * M(k);
                    a.globalAlpha = (1 - k) * (1 - k) * .8, a.strokeStyle = S.mau, a.lineWidth = 1, a.beginPath(), a.ellipse(Math.round(S.x - t) + .5, Math.round(S.y - n) + .5, I, .42 * I, 0, 0, r), a.stroke();
                }
            }
            for (var R = 0; R < i.hat.length; R++) {
                var A = i.hat[R];
                "bot" === A.k && (a.globalAlpha = .85 * (1 - A.t / A.dur), a.strokeStyle = "#eafcff", a.beginPath(), a.arc(Math.round(A.x - t) + .5, Math.round(A.y - n) + .5, 1, 0, r), a.stroke());
            }
        }
        a.restore();
    } }, t.veTren = function (a, t, e, n) { if (P.length && a) {
        a.save();
        for (var o = 0; o < P.length; o++) {
            var h, i = P[o], f = i.t;
            E(a, Math.round(i.bx - t), Math.round(i.by - e), f), F(a, i, t, e, n), U(a, i, t, e);
            var u = O(i);
            if (u && null != u.v) {
                var d = Math.min(1, u.v / .2) * (f > l - .25 ? Math.max(0, (l - f) / .25) : 1);
                W(a, Math.round(u.x - t), Math.round(u.y - e), u.v, d, n, i);
            }
            for (u && L(a, i, u, t, e, n), h = 0; h < i.vong.length; h++) {
                var c = i.vong[h];
                if (!c.nuoc) {
                    var v = c.t / c.dur, g = c.r0 + (c.r1 - c.r0) * M(v);
                    a.globalAlpha = .9 * (1 - v), a.strokeStyle = c.mau, a.lineWidth = v < .3 ? 2 : 1, a.beginPath(), a.ellipse(Math.round(c.x - t) + .5, Math.round(c.y - e) + .5, g, .7 * g, 0, 0, r), a.stroke();
                }
            }
            for (h = 0; h < i.hat.length; h++) {
                var s = i.hat[h];
                if ("bot" !== s.k) {
                    var y = s.t / s.dur, b = Math.round(s.x - t), p = Math.round(s.y - e);
                    if ("vay" === s.k) {
                        var x = Math.sin(18 * s.t + h) > .4;
                        a.globalAlpha = (1 - y) * (x ? 1 : .55), a.fillStyle = x ? "#ffffff" : s.mau, a.fillRect(b, p, x ? 1 : 2, 1), x || (a.fillStyle = s.mau, a.fillRect(b, p + 1, 1, 1));
                    }
                    else
                        a.globalAlpha = 1 - y, a.fillStyle = s.mau || "#eefcff", a.fillRect(b, p, s.s || 1, s.s || 1);
                }
            }
        }
        a.restore();
    } };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #478: VanCanUI, mapId, className, textContent
// ============================================================================
!function (n) {
    "use strict";
    var a = n.VanCanUI = {}, t = function () { return n.VanCan; }, e = 2 * Math.PI, o = { ky: null, trong: !1, moi: "giun", oHo: null, danh: !1, san: !1, vcHo: !1, xaBoLuc: 0, hoLuon: !1, pha: "ranh", con: null, conBao: null, conKet: null, lucTu: 0, phao: null, phaoGoc: null, keo: null, keoLuc: 0, d0: 0, giu: !1, riaLuc: 0, canLuc: 0, nhoLuc: 0, nl: 0, tran: 0, ca: 0, bay: [], ketThe: null, ketDen: 0, tan: null, choLenh: !1, vung: 0, giatLuc: 0, cuonLuc: 0, cangTu: 0, moLuc: 0, quayLuc: 0, gonLuc: 0, theCa: null, theVe: 0, laoHen: 0, laoUong: 0, don: [], donBao: !1, quangKet: null, vungCu: -1, vungDoi: 0, trungLuc: 0, trungO: null, soLuc: 0, cangM: null, dayM: null, nangM: null, goiLuc: 0, veT: 0 }, c = {};
    function i() { return n.Gateway; }
    function h() { var n = i(); return n && n.gioMayChu && n.gioMayChu() || Date.now(); }
    function l() { var n = i(); return !(!n || !n.connected); }
    function u() { return n.SceneWorld && n.SceneWorld.player; }
    function r() { var a = n.SceneWorld; return a && a.map && a.map.data; }
    function d() { var n = r(); return !(!n || !t() || n.id !== t().MAP); }
    function v() { var a = t(), e = n.KhuUI; return !(!(a && a.laKhuCau && d() && e && e.mapId === a.MAP) || a.laKhuCau(e.khu)); }
    function p(a, t) { n.Audio && n.Audio.play && n.Audio.play(a, t); }
    function g() { return n.VanCanVFX; }
    function s(n, a, t) { var e = g(); e && n && e.bieuCam(n, a, t); }
    function k() { var a = n.ChinhDao; try {
        return a && a.dao && a.dao() || "tan";
    }
    catch (n) {
        return "tan";
    } }
    function f(n) { return (n < 10 ? "0" : "") + n; }
    function y(n) { var a = Math.max(0, Math.ceil(n / 1e3)); return a >= 3600 ? Math.floor(a / 3600) + ":" + f(Math.floor(a / 60) % 60) + ":" + f(a % 60) : Math.floor(a / 60) + ":" + f(a % 60); }
    function C(n) { return String(Math.round(n)).replace(/\B(?=(\d{3})+(?!\d))/g, "."); }
    function b(n, a, t) { var e = document.createElement(n); return a && (e.className = a), null != t && (e.textContent = t), e; }
    function m(n, a) { n && n.__vcChu !== a && (n.__vcChu = a, n.textContent = a); }
    function M(n, a, t) { if (n) {
        var e = "__vc_" + a;
        n[e] !== t && (n[e] = t, n.style[a] = t);
    } }
    function x(n, a, t) { var e = i(); e && e.cmd && e.cmd(n, a || null, t); }
    var _ = { k: "#14100a", g: "#f1cf7a", G: "#a8782c", w: "#ffffff", s: "#cfdde6", S: "#7f95a3", r: "#ff5a4a", R: "#b8281c", b: "#8a5a26", B: "#4a2a10", c: "#bfeaff", C: "#5fb8e8", l: "#c8f7b0", L: "#5cbf52", y: "#ffe98a", p: "#f6a8a0", P: "#c0626a", j: "#9ff3df", J: "#2fa58e", m: "#e7b0f0", M: "#9a56b8", n: "#5f8fe8", N: "#22448f", a: "#9fd8ea" }, L = { quang: ["................", "............kkk.", "...........kggk.", "..........kggk.a", ".........kggk..a", "........kggk...a", ".......kggk....a", "......kggk....kk", ".....kGGk....krk", "....kbbk.....kwk", "...kbbk.......k.", "..kbBk..........", ".kbBk...........", ".kBk............", "..k.............", "................"], giat: ["......kkkk......", ".....kswwsk.....", ".....ks..sk.....", "......kssk......", ".......ksk......", ".......ksk......", ".......ksk......", ".......ksk......", "..k....ksk......", ".ksk...ksk......", ".kssk..ksk......", "..kssk.kssk.....", "...kssssssk.....", "....kSSSSk......", ".....kkkk.......", "................"], phao: ["................", ".......kk.......", ".......kk.......", "......kwrk......", ".....krrrrk.....", ".....krrrRk.....", ".....kkkkkk.....", ".....kwwwsk.....", ".....kwwssk.....", "......kwsk......", ".......kk.......", "................", "..aaa......aaa..", "....aaaaaaaa....", "................", "................"], guong: ["................", ".....kkkkkk.....", "...kkggggggkk...", "..kgGkkkkkkGgk..", "..kgk..kk..kgk..", ".kgk...kk...kgk.", ".kgk...kk...kgk.", ".kgkkkkggkkkkgk.", ".kgkkkkggkkkkgk.", ".kgk...kk...kgk.", ".kgk...kk...kgk.", "..kgk..kk..kgk..", "..kgGkkkkkkGgk..", "...kkggggggkk...", ".....kkkkkk.....", "................"], con: ["................", ".kk..........kk.", "knnk........knnk", "knnnk......knnnk", ".knnnk....knnnk.", "..knnnkkkknnnk..", "...knnnnnnnnk...", "....kknnnnkk....", "......knnk......", "......knnk......", "......kNNk......", ".....kNNNNk.....", "..aa.kNNNNk.aa..", ".aaaaaaaaaaaaaa.", "..a..a....a..a..", "................"], dinh: ["................", "........c.......", "......c.c.c.....", ".......ccc......", "..c.....c.....c.", "...c....c....c..", "..c.c...c...c.c.", ".....c..c..c....", ".ccccccCwCcccccc", ".....c..c..c....", "..c.c...c...c.c.", "...c....c....c..", "..c.....c.....c.", ".......ccc......", "......c.c.c.....", "........c......."], nhu: ["................", "................", "..lll......lll..", ".lLLLl....lLLLl.", "lL...Ll..lL...Ll", "l.....LllL.....l", ".......LL.......", "................", "..lll......lll..", ".lLLLl....lLLLl.", "lL...Ll..lL...Ll", "l.....LllL.....l", ".......LL.......", "................", "................", "................"], loi: ["..........kkkk..", ".........kyyyk..", "........kyyyk...", ".......kyyyk....", "......kyyyk.....", ".....kyyyykkkk..", "....kyyyyyyyyk..", "....kkkkkyyyk...", "........kyyk....", ".......kyyk.....", "......kyyk......", ".....kyyk.......", "....kyk.........", "....kk..........", "................", "................"], giun: ["................", "................", "................", "................", "...kkkk....kkk..", "..kppppk..kpppk.", ".kppPPppkkppPppk", "kppk..kppppk.kPk", "kpPk...kPPk...k.", ".kk.....kk......", "................", "................", "................", "................", "................", "................"], ngoc_ha: ["................", "jj..............", "..jj..kkkk......", "....jkjjjjkk....", "...kkjwjjjjjk...", "..kjjjjjJJjjjk..", "...kkkkjjJJjjk..", ".......kkjJJjjk.", ".........kjJjjk.", ".........kjJjk..", "........kjJjjk..", "...kk.kjJjjk....", "..kjjkjJjjk.....", "..kjJjjjkk......", "...kkkkk........", "................"], linh_nhi: ["................", "..w.............", ".....kkkkkk.....", "...kkmmmmmmkk...", "..kmmwmmmmmmmk..", ".kmmwmmMmmwmmmk.", ".kmmmmmmmmmmMmk.", ".kMmmMmmmmMmmMk.", "..kkkkkkkkkkkk..", ".....kssssk.....", ".....ksswsk..w..", ".....kssssk.....", "....ksssssSk....", "....kkkkkkkk....", "................", "................"], van_khau: ["................", "...aa...........", ".aaaaa..aaa.....", "aaaaaaaaaaaaa...", ".aaaaaaaaaaa..c.", ".............ccc", "...kkk........c.", "..kwwwk..kkk....", ".kwsswk.kwwwk...", ".kwk.kwkwsswk...", "..k...kwssk.kwk.", ".......kkk...kwk", "..............k.", "...c............", "..ccc...........", "...c............"], huyet_tinh: ["................", ".......kk.......", "......kRrk......", "......krrk......", ".....krrrrk.....", "....krrwrrrk....", "...krrwrrrrRk...", "...krrrrrrrRk...", "..krrrrrrrRRRk..", "..kRrrrrrRRRRk..", "..kRRrrrRRRRRk..", "...kRRRRRRRRk...", "....kkRRRRkk....", "......kkkk......", "..P..........P..", ".P.............P"], long_huong: [".........s......", "........s.......", ".........s......", "..........s.....", ".........s......", "................", ".....kkkkkk.....", "...kkgyyggGkk...", "..kgyywgggGGGk..", ".kgyggggGGGbGk..", ".kGggGGGGbGGbk..", ".kbGGbGGGGbBBk..", "..kBbbBBbbBBk...", "...kkkkkkkkk....", "................", "................"], vay: ["....kkkk....", "..kkjjjjkk..", ".kjjwwjjJjk.", ".kjwwjjjJjk.", "kjjwjjjjjJjk", "kjjjjjjjjJjk", "kJjjjjjjJJjk", ".kJjjjjJJjk.", ".kJJjjJJJjk.", "..kJJJJJjk..", "...kkJJkk...", ".....kk....."], ca: ["k...kkkk..", "kk.kssssk.", "kskssskssk", "kk.kssssk.", "k...kkkk.."] };
    L.bv = L.vay.map(function (n) { return n.replace(/j/g, "n").replace(/J/g, "N").replace(/w/g, "c"); });
    var T = { dinh_thuy: "dinh", nhu_tuyen: "nhu", loi_dan: "loi" }, N = { ranh: "quang", luc: "quang", cho: "phao", can: "giat", keo: "guong", conRanh: "con", conKeo: "guong" }, H = "Cự Côn", D = {};
    function w(n) { if (D[n])
        return D[n]; for (var a = L[n] || L.quang, t = a.length, e = a[0].length, o = "", c = 0; c < t; c++)
        for (var i = 0; i < e;) {
            var h = a[c][i];
            if (_[h]) {
                for (var l = i; i < e && a[c][i] === h;)
                    i++;
                o += '<rect x="' + l + '" y="' + c + '" width="' + (i - l) + '" height="1" fill="' + _[h] + '"/>';
            }
            else
                i++;
        } return D[n] = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ' + e + " " + t + '" shape-rendering="crispEdges" aria-hidden="true">' + o + "</svg>"; }
    function A(n) { return 'url("data:image/svg+xml,' + encodeURIComponent(w(n)) + '")'; }
    function O(n) { var a = b("i", "vc-ic vc-ic-" + n); return a.innerHTML = w(n), a; }
    function S(n, a) { var t = parseInt(String(n).slice(1), 16) || 0; return "rgba(" + (t >> 16 & 255) + "," + (t >> 8 & 255) + "," + (255 & t) + "," + a + ")"; }
    function B() { return !(!n.Quality || 0 !== n.Quality.tier); }
    function q(n, a) { n && n.classList && (n.classList.remove(a), n.offsetWidth, n.classList.add(a)); }
    function R() { o.voDen = Date.now() + 500, q(c.nut, "vc-vo"); }
    function U(n) { c.loe && !B() && (c.loe.className = "vc-loe", c.loe.offsetWidth, c.loe.className = "vc-loe vc-loe-" + n); }
    function P() { var n = t(); if (o.ky && h() < o.ky.het + 6e4)
        return o.ky; if (!n)
        return null; var a = n.kyKeTiep(h()); return { mo: a.moLuc, vaoToi: a.vaoToiLuc, het: a.hetLuc, conBao: a.conBaoLuc, con: a.conLuc, conHet: a.conHetLuc, dsCon: a.dsCon }; }
    function I(n, a) { var e = t(); if (!e || !n)
        return null; var o = n.dsCon && n.dsCon.length ? n.dsCon : n.con ? [n.con] : null; return e.conTai ? e.conTai(o, a) : null; }
    function j() { var a = t(); return !!(a && n.Progress && a.duTuCach(n.Progress.realmId)); }
    function E() { if (!c.goc) {
        var n = t();
        c.vao = b("button", "vc-vao hidden"), c.vao.type = "button", c.vao.style.setProperty("--vc-ic", A("quang")), c.vao.addEventListener("click", function () { c.vao.classList.contains("vc-bao") || a.vao(); }), document.body.appendChild(c.vao), c.goc = b("div", "vc-hud hidden"), c.goc.setAttribute("aria-label", n.TEN), g() && g().veThanhCang && c.goc.classList.add("vc-tai-ca"), c.goc.style.setProperty("--vc-vay", A("vay")), c.loe = b("div", "vc-loe"), c.goc.appendChild(c.loe);
        var e = b("div", "vc-dau");
        c.luat = b("span", "vc-luat"), c.nlO = b("span", "vc-nl-o"), c.nlO.title = "Ngư Lân hôm nay", c.nlO.appendChild(O("vay")), c.nl = b("span", "vc-nl"), c.nlO.appendChild(c.nl), c.gioO = b("span", "vc-gio-o"), c.gioO.innerHTML = '<svg viewBox="0 0 20 20" aria-hidden="true"><circle class="vc-gio-nen" cx="10" cy="10" r="7"/><circle class="vc-gio-vong" cx="10" cy="10" r="7"/></svg>', c.gioVong = c.gioO.querySelector(".vc-gio-vong"), c.gio = b("span", "vc-gio"), c.gioO.appendChild(c.gio), c.ra = b("button", "vc-ra", "Rời hồ"), c.ra.type = "button", c.ra.addEventListener("click", function () { x("vc.ra"); }), e.appendChild(c.luat), e.appendChild(c.nlO), e.appendChild(c.gioO), e.appendChild(c.ra), c.goc.appendChild(e), c.cum = b("div", "vc-cum"), c.day = b("div", "vc-day hidden"), c.day.appendChild(O("giat")), c.day.appendChild(b("b", "vc-day-do")), c.dayCa = b("i", "vc-day-ca"), c.dayCa.innerHTML = w("ca"), c.day.appendChild(c.dayCa), c.cum.appendChild(c.day), c.goi = b("div", "vc-goi"), c.cum.appendChild(c.goi), c.moiTen = b("div", "vc-moi-ten"), c.cum.appendChild(c.moiTen), c.moi = b("div", "vc-moi"), c.moiNut = {}, n.THU_TU_MOI.forEach(function (a, t) { var e = b("button", "vc-moi-nut vc-o" + t + (n.MOI[a].xin ? " vc-moi-xin" : "")); e.type = "button", e.dataset.moi = a, e.title = n.MOI[a].ten, e.appendChild(O(a)), e.appendChild(b("small", "vc-moi-so")), e.addEventListener("click", function () { var n = o.moi !== a; o.moi = a, rn(n); }), c.moi.appendChild(e), c.moiNut[a] = e; }), c.cum.appendChild(c.moi);
        var i = 2 * Math.PI * 44, h = function (n, a) { return "0 " + (n * i).toFixed(1) + " " + ((a - n) * i).toFixed(1) + " " + i.toFixed(1); };
        c.nut = b("button", "vc-nut"), c.nut.type = "button", c.nut.innerHTML = '<span class="vc-nut-mat"><span class="vc-nut-nuoc"></span></span><svg class="vc-nut-vong" viewBox="0 0 100 100" aria-hidden="true"><circle class="vc-vong-nen" cx="50" cy="50" r="44"/><circle class="vc-vung vc-vung-vang" cx="50" cy="50" r="44" stroke-dasharray="' + h(.7, .9) + '"/><circle class="vc-vung vc-vung-do" cx="50" cy="50" r="44" stroke-dasharray="' + h(.9, 1) + '"/><circle class="vc-vach" cx="50" cy="50" r="44" stroke-dasharray="0 ' + (.34 * i - 1).toFixed(1) + " 2 " + (.34 * i - 2).toFixed(1) + " 2 " + i.toFixed(1) + '"/><circle class="vc-vong-sang" cx="50" cy="50" r="44"/><circle class="vc-vong" cx="50" cy="50" r="44"/></svg><span class="vc-nut-hinh"></span><span class="vc-nut-chu"></span><span class="vc-nut-phim" aria-hidden="true">Space</span>', c.vongSang = c.nut.querySelector(".vc-vong-sang"), c.mat = c.nut.querySelector(".vc-nut-mat"), c.nuoc = c.nut.querySelector(".vc-nut-nuoc"), c.nutHinh = c.nut.querySelector(".vc-nut-hinh"), c.vong = c.nut.querySelector(".vc-vong"), c.nutChu = c.nut.querySelector(".vc-nut-chu"), c.nut.addEventListener("pointerdown", function (n) { n.preventDefault(); try {
            c.nut.setPointerCapture(n.pointerId);
        }
        catch (n) { } G(); }), ["pointerup", "pointercancel", "lostpointercapture"].forEach(function (n) { c.nut.addEventListener(n, function (n) { n.preventDefault(), V(); }); }), c.nut.addEventListener("contextmenu", function (n) { n.preventDefault(); }), c.cum.appendChild(c.nut), c.thu = b("button", "vc-thu hidden", "Thu cần"), c.thu.type = "button", c.thu.addEventListener("click", function () { x("vc.thu"), $(); }), c.cum.appendChild(c.thu), c.goc.appendChild(c.cum), c.conBar = b("div", "vc-con hidden"), c.conBar.title = n.CON_TEN, c.conBar.appendChild(O("con")), c.conTen = b("span", "vc-con-ten", H), c.conK = b("div", "vc-con-k"), c.conKFill = b("b"), c.conK.appendChild(c.conKFill), c.conChu = b("span", "vc-con-chu"), c.conPt = b("span", "vc-con-pt", "0%"), c.conBar.appendChild(c.conTen), c.conBar.appendChild(c.conK), c.conBar.appendChild(c.conPt), c.conBar.appendChild(c.conChu), c.bv = b("div", "vc-con-bv"), c.bv.title = n.CON_BAO_VAT_TEN + ": cuốn dây càng nhiều càng nhiều thăm — kéo Côn lên bờ thì mỗi chiếc bốc thăm riêng", c.bv.appendChild(O("bv")), c.bv.appendChild(b("span", "vc-bv-ten", "Bảo Vật")), c.bvK = b("div", "vc-bv-k"), c.bvKFill = b("b"), c.bvK.appendChild(c.bvKFill), c.bvSo = b("span", "vc-bv-so", "0 thăm"), c.bv.appendChild(c.bvK), c.bv.appendChild(c.bvSo), c.conBar.appendChild(c.bv), c.goc.appendChild(c.conBar), c.the = b("div", "vc-the hidden"), c.theCv = b("canvas", "vc-the-ca"), c.theCv.width = 120, c.theCv.height = 60, c.theTen = b("b", "vc-the-ten"), c.theCan = b("div", "vc-the-can"), c.theSo = b("span", "vc-the-so"), c.theDv = b("small", "vc-the-dv"), c.theSao = b("span", "vc-the-sao"), c.theCan.appendChild(c.theSo), c.theCan.appendChild(c.theDv), c.theCan.appendChild(c.theSao), c.theChip = b("div", "vc-the-chip"), c.theChu = b("i", "vc-the-chu hidden"), c.the.appendChild(c.theCv), c.the.appendChild(c.theTen), c.the.appendChild(c.theCan), c.the.appendChild(c.theChip), c.the.appendChild(c.theChu), c.goc.appendChild(c.the), document.body.appendChild(c.goc), window.addEventListener("keydown", function (n) { !o.trong || o.danh || "Space" !== n.code || K(n.target) || (n.preventDefault(), n.stopPropagation(), n.repeat || G()); }, !0), window.addEventListener("keyup", function (n) { !o.trong || o.danh || "Space" !== n.code || K(n.target) || (n.preventDefault(), n.stopPropagation(), V()); }, !0);
    } }
    function K(n) { return !(!n || "INPUT" !== n.tagName && "TEXTAREA" !== n.tagName && !n.isContentEditable); }
    function G() { if (o.trong)
        if (o.dangNhan = !0, q(c.mat, "vc-an"), "conRanh" !== o.pha) {
            if ("conKeo" !== o.pha)
                return "ranh" === o.pha ? (o.pha = "luc", void (o.lucTu = Date.now())) : "cho" === o.pha || "can" === o.pha ? (o.giatLuc = Date.now(), void x("vc.giat")) : void ("keo" !== o.pha || o.giu || (o.giu = !0, x("vc.giu", { g: 1 }), un()));
            o.giu || (o.giu = !0, x("vc.giu", { g: 1 }), un());
        }
        else
            n = o.con, !F() || o.choLenh || n.noi > 0 && Date.now() - o.conLuc < n.noi || (o.choLenh = !0, x("vc.con", null, function (n) { if (o.choLenh = !1, n && n.ok) {
                o.pha = "conKeo", o.giu = !1;
                var a = u();
                if (a) {
                    var t = n.x - a.x, e = n.y - a.y;
                    Math.abs(t) > Math.abs(e) ? a.dir = t > 0 ? 2 : 1 : a.dir = e > 0 ? 0 : 3, a.stop && a.stop(), a.state = "idle";
                }
                p("fishing_cast", { rate: .8 }), o.dangNhan && (o.giu = !0, x("vc.giu", { g: 1 })), un();
            }
            else
                p("deny"); })); var n; }
    function V() { o.dangNhan = !1, "luc" !== o.pha ? "keo" !== o.pha && "conKeo" !== o.pha || !o.giu || (o.giu = !1, x("vc.giu", { g: 0 }), un()) : function (a) { var e = t(), c = u(); if (o.pha = "ranh", o.quangKet = { luc: a, t0: Date.now() }, c && !o.choLenh) {
        var i = o.moi, h = e.MOI[i];
        h && h.item && n.Inventory && n.Inventory.count(h.item) < 1 && (i = "giun", o.moi = "giun", rn()), o.choLenh = !0, o.vung = Date.now(), p("vc_vut", { rate: .85 + .3 * a }), x("vc.quang", { luc: Math.round(1e3 * a) / 1e3, moi: i }, function (a) { if (o.choLenh = !1, a && a.ok) {
            if (o.pha = "cho", o.keo = null, c) {
                var t = a.px - c.x, e = a.py - c.y;
                Math.abs(t) > Math.abs(e) ? c.dir = t > 0 ? 2 : 1 : c.dir = e > 0 ? 0 : 3, c.stop && c.stop(), c.state = "idle";
            }
            var i = g(), h = c && i ? i.tay(c) : null;
            o.phao = { x: a.px, y: a.py, t: 0, bay0: Date.now(), bayMs: i ? 450 : 0, tom: !i, tu: h ? i.ngon(h, { x: a.px, y: a.py }, .6, 0) : null }, o.phaoGoc = { x: a.px, y: a.py }, p("fishing_cast", { rate: .94 + .12 * Math.random() }), !i && n.VFX && n.VFX.spawnRipple(a.px, a.py, "#9fd8ea"), un();
        }
        else
            p("deny"); });
    } }(X()); }
    function F() { return !(!o.con || o.con.kq); }
    function Q() { var a = o.con, t = u(); if (!a || !t)
        return null; var e = t.x - a.x, c = t.y - a.y, i = Math.atan2(c / 50, e / 190), h = n.VanCanCon, l = 150 * Math.cos(i); return { x: a.x + l, y: a.y + 34 * Math.sin(i) + (h && h.lechLung ? h.lechLung(l) : 0) }; }
    function X() { var n = t().CHU_KY_LUC_MS, a = (Date.now() - o.lucTu) % n / n; return a < .5 ? 2 * a : 2 - 2 * a; }
    function J(a, e) { if (a && a.q && e && e.q)
        for (var o = t(), i = 0; i < e.q.length; i++)
            if (e.q[i] < a.q[i]) {
                var h = o.QUYET[i];
                if (h) {
                    var l = b("div", "vc-tu-quyet");
                    l.style.setProperty("--q-mau", h.mau), l.style.setProperty("--q-quang", S(h.mau, .45)), l.appendChild(O(T[h.id] || "loi")), l.appendChild(b("span", "", h.ten)), c.cum.appendChild(l), setTimeout(function (n) { return function () { n.parentNode && n.parentNode.removeChild(n); }; }(l), 1400);
                    var r = u(), d = g();
                    r && d ? d.quyet(i, k(), function () { var n = W(); return n && n.ngon; }, function () { var n = W(); return n && n.dau; }) : r && n.VFX && n.VFX.spawnRing(r.x, r.y - 14, h.mau, 26, .5);
                }
            } }
    function Y() { var n = o.phao; if (!n)
        return null; if (n.tom || !n.tu || !n.bayMs)
        return { x: n.x, y: n.y, bay: !1 }; var a = Math.min(1, (Date.now() - n.bay0) / n.bayMs), t = n.x - n.tu.x, e = n.y - n.tu.y, c = Math.min(70, 24 + .3 * Math.sqrt(t * t + e * e)); return { x: n.tu.x + t * a, y: n.tu.y + e * a - Math.sin(a * Math.PI) * c, bay: a < 1 }; }
    function W() { var n = u(), a = g(); if (!n || !a)
        return null; var t = null, e = 0; if ("conKeo" === o.pha && o.con ? (t = Q(), e = (0 | o.con.c) / 100) : "keo" === o.pha && o.keo && o.phaoGoc ? (t = Cn(), e = (0 | o.keo.c) / 100) : o.phao && (t = Y()), !t)
        return null; var c, i, h, l = a.tay(n); return { tay: l, ngon: a.ngon(l, t, (c = Date.now(), i = (c - o.vung) / 380, h = 0, o.vung && i < 1 && (h = i < .45 ? 1 - i / .45 * 1.35 : (i - .45) / .55 * .35 - .35), c - o.giatLuc < 280 && (h += .75 * (1 - (c - o.giatLuc) / 280)), h), e), dau: t, keo: e }; }
    function $() { o.pha = F() ? "conRanh" : "ranh", o.phao = null, o.keo = null, o.giu = !1, un(), o.trong && c.moiNut && rn(); }
    a.nhan = function (a) { if (a && t()) {
        E();
        var e = u(), h = Date.now();
        switch (a.act) {
            case "mo":
                o.ky = a.ky, "hoLuon" in a && (o.hoLuon = !!a.hoLuon);
                break;
            case "dong":
                nn();
                break;
            case "tt":
                if (a.ky && (o.ky = a.ky), "hoLuon" in a && (o.hoLuon = !!a.hoLuon), o.nl = 0 | a.nl, o.tran = 0 | a.tran, o.ca = 0 | a.ca, a.nuoc && (Z(a.nuoc), o.nuoc = a.nuoc), a.luat && a.luat !== o.luat && (o.luat = a.luat, N = o.trong, D = t().LUAT_THEO_ID[o.luat], c.luat && (c.luat.innerHTML = "", D && (c.luat.appendChild(b("i", "vc-luat-ic", D.icon)), c.luat.appendChild(b("span", "vc-luat-ten", D.ten))), c.luat.title = D ? D.ten + " — " + D.cau : "", D && N && n.HUD && n.HUD.setCaption && n.HUD.setCaption(D.icon + " " + D.ten + " — " + D.cau))), !a.con || "bao" !== a.pha && "con" !== a.pha || (o.conBao || (o.conBao = { x: a.con.x, y: a.con.y, t0: h - 3e4 }), "con" !== a.pha || o.con || (o.con = { x: a.con.x, y: a.con.y, K: 100, n: 0, b: 0, so: 0, kq: a.con.kq || "" }), "ranh" === o.pha && $()), "cau" === a.pha && o.conBao) {
                    var l = o.conKet;
                    setTimeout(function () { o.conKet !== l || o.con && !o.con.kq || (o.con = null, o.conBao = null, o.conKet = null, "conRanh" === o.pha || "conKeo" === o.pha ? $() : un()); }, l ? 8e3 : 0);
                }
                break;
            case "conBao":
                o.con && o.con.kq && (o.con = null, o.conKet = null), o.conBao = { x: a.x, y: a.y, t0: h }, o.don = [], o.donBao = !1, n.HUD && n.HUD.setCaption && n.HUD.setCaption("🌀 " + H + " sắp trồi!"), p("fishing_bite", { rate: .5, gain: .8 });
                break;
            case "conDon":
                var r = t();
                o.don = (n.VanCanCon && n.VanCanCon.donCon ? n.VanCanCon.donCon(o.don, h) : o.don).slice(-5), o.don.push({ t0: h, tu: a.tu || r.CON_DON_TU_MS, bay: a.bay || r.CON_DON_BAY_MS, x: a.x, y: a.y, n: 0 | a.n, muc: Array.isArray(a.muc) ? a.muc : [] });
                var d = n.Gateway && n.Gateway.selfId, v = !!d && o.don[o.don.length - 1].muc.some(function (n) { return n.id === d; });
                o.donBao && !v || (o.donBao = !0, n.HUD && n.HUD.setCaption && n.HUD.setCaption(v ? H + " phun " + r.CON_DON_TEN + " về phía bạn!" : H + " phun " + r.CON_DON_TEN + "!")), p("ln_trieu", { rate: 1.3, gain: .5 });
                break;
            case "con":
                var k = !o.con || !!o.con.kq;
                o.con && a.b && a.b !== o.con.b && p("fishing_bite", { rate: 1 === a.b ? .6 : .8, gain: .7 }), o.con && 1 === a.n && 1 !== o.con.n && n.Camera && n.Camera.shakeAt && n.Camera.shakeAt(a.x, a.y, 3, .35), a.gan && o.con && o.con.gan && J(o.con, a), o.con = a, o.conLuc = h, o.conBao || (o.conBao = { x: a.x, y: a.y, t0: h - 3e4 }), k && (o.conTroi = h, g() && (g().tom(a.x, a.y, 1), g().gon(a.x, a.y, 120, "#d6f3fc", 1.6)), n.HUD && n.HUD.setCaption && n.HUD.setCaption("🐋 " + H + " trồi! Bấm Côn để gắn dây."), U("vang")), a.gan ? "conKeo" !== o.pha && (o.pha = "conKeo", o.giu = !1) : "conKeo" !== o.pha && "ranh" !== o.pha || (o.pha = "conRanh"), un();
                break;
            case "conDut":
                e && n.VFX && n.VFX.spawnText(e.x, e.y - 54, "Đứt dây!", "#ff8f7a"), p("vc_dut"), s(e, "soc"), U("do"), R(), "conKeo" === o.pha && (o.pha = "conRanh", o.giu = !1), o.con && (o.con.gan = 0, o.con.noi = a.noi, o.conLuc = h), un();
                break;
            case "conKet":
                if (o.con ? o.con.kq = a.kq : o.con = { x: a.x, y: a.y, K: "len" === a.kq ? 0 : 100, kq: a.kq }, o.conKet = { kq: a.kq, t0: h, x: a.x, y: a.y, bac: 0 | a.bac, bv: a.bv || null }, "conKeo" !== o.pha && "conRanh" !== o.pha || $(), function (n) { if (c.the) {
                    var a = t(), e = "len" === n.kq;
                    c.the.dataset.bac = e ? "con" : "lan", c.the.style.setProperty("--bac", e ? "#ffd36a" : "#9fc0d0"), c.theCv.classList.add("hidden"), c.theTen.textContent = e ? "Côn hoá Bằng!" : H + " lặn mất", c.theTen.style.color = e ? "#ffd36a" : "#9fc0d0", c.theSo.textContent = "", c.theDv.textContent = "", tn(0), o.theDem = null;
                    var i = [[n.bac ? "vang" : "xam", n.bac ? "Góp sức " + a.CON_BAC[n.bac] : "Chưa góp sức"]];
                    n.bv && i.push([n.bv.la ? "vang" : "ngoc", n.bv.la ? n.bv.n ? "Trúng " + n.bv.n + " chiếc Bảo Vật" : "Trúng " + a.CON_BAO_VAT_TEN + "!" : "Bảo Vật về " + n.bv.ten]), (n.qua || []).forEach(function (n) { i.push(["qua", n]); }), e && n.lan && i.push(["ngoc", "Lần " + n.lan]), an(i), c.theChu.textContent = "", c.theChu.classList.add("hidden"), o.theCa = null, en(n.bv && n.bv.la ? 6800 : 5200);
                } }(a), p("len" === a.kq ? "fishing_catch" : "deny", { rate: .7 }), "len" === a.kq && (s(e, a.bac ? "cuoi" : "sao"), p("vc_len", { rate: .7 }), U("vang")), a.bv && n.HUD && n.HUD.setCaption) {
                    var f = t();
                    n.HUD.setCaption(a.bv.la ? f.CON_BAO_VAT_TEN + (a.bv.n ? ": bạn được " + a.bv.n + " chiếc!" : " về tay bạn!") : f.CON_BAO_VAT_TEN + " về tay " + a.bv.ten + "."), a.bv.la && (s(e, "sao"), setTimeout(function () { p("vc_len", { rate: .9 }), U("vang"); }, 900));
                }
                break;
            case "nuoc":
                Z(a), o.nuoc = a;
                break;
            case "ria":
                o.riaLuc = h, o.phao && g() ? g().gon(o.phao.x, o.phao.y + 1, 7, "#bfe6f0", .6) : o.phao && n.VFX && n.VFX.spawnRipple(o.phao.x, o.phao.y, "#bfe6f0");
                break;
            case "can":
                if (a.nho) {
                    o.nhoLuc = h, o.phao && g() ? g().gon(o.phao.x + 3, o.phao.y + 1, 5, "#bfe6f0", .5) : o.phao && n.VFX && n.VFX.spawnRipple(o.phao.x + 3, o.phao.y + 1, "#bfe6f0");
                    break;
                }
                o.pha = "can", o.canLuc = h, p("fishing_bite", { rate: 1.05 }), U("vang"), o.phao && g() ? (g().tom(o.phao.x, o.phao.y, .3), s(e, "!")) : o.phao && n.VFX && n.VFX.spawnRing(o.phao.x, o.phao.y, "#e8fbff", 16, .45), un();
                break;
            case "so":
                o.soLuc = h, o.phao && g() ? g().gon(o.phao.x, o.phao.y + 1, 10, "#7fc0d3", .7) : o.phao && n.VFX && n.VFX.spawnRipple(o.phao.x, o.phao.y, "#7fc0d3");
                break;
            case "nha":
                e && n.VFX && n.VFX.spawnText(e.x, e.y - 54, "Nhả mồi", "#c9a45c"), s(e, "?"), $();
                break;
            case "huy":
                a.why && e && n.VFX && n.VFX.spawnText(e.x, e.y - 54, a.why, "#c9a45c"), $();
                break;
            case "keo":
                "keo" !== o.pha && (o.pha = "keo", o.d0 = a.d || 50, o.giu = !1, o.trungLuc = h, o.trungO = o.phaoGoc, o.cangM = null, o.dayM = null, o.phaoGoc && g() && (g().tom(o.phaoGoc.x, o.phaoGoc.y, .6), p("vc_quay", { rate: 1.1 })), o.dangNhan && (o.giu = !0, x("vc.giu", { g: 1 }))), J(o.keo, a), o.keo = a, o.keoLuc = h, 1 !== a.b || o.keoBao && 1 === o.keoBao || p("fishing_bite", { rate: 1.3, gain: .7 }), o.keoBao = a.b, un();
                break;
            case "ket":
                !function (a) { var e = t(), i = u(), h = g(), l = "keo" === o.pha && o.keo && o.phaoGoc ? Cn() : o.phaoGoc || o.phao; if ($(), "len" !== a.kq) {
                    var r = "dut" === a.kq ? "Đứt dây!" : "Sổng mất!";
                    return i && n.VFX && n.VFX.spawnText(i.x, i.y - 54, r, "#ff8f7a"), p("dut" === a.kq ? "vc_dut" : "deny"), s(i, "soc"), U("do"), R(), void (l && h && h.tom(l.x, l.y, "giao" === a.bac || "yeu" === a.bac ? .8 : .4));
                } "number" == typeof a.nlNgay && (o.nl = a.nlNgay), "number" == typeof a.tran && (o.tran = a.tran), o.ca++, o.bangHen = Date.now() + 1500; var d = e.CA_THEO_ID[a.ca]; if (a.pho && n.Quest && n.Quest.flags) {
                    var v = n.Quest.flags;
                    v.nguPho && "object" == typeof v.nguPho && !Array.isArray(v.nguPho) || (v.nguPho = {}), v.nguPho[a.ca] >= a.can || (v.nguPho[a.ca] = a.can), a.pho.qua && a.pho.qua.length && n.HUD && n.HUD.toast && n.HUD.toast("Ngư Phổ: " + a.pho.qua.join(", "), "good");
                } p("fishing_catch", { rate: "giao" === a.bac ? .9 : "yeu" === a.bac ? .96 : 1.04 }); var k = n.LinhNguVFX, f = !1; d && l && k && k.batDau && ("linh" === a.bac || "yeu" === a.bac || "giao" === a.bac) && (f = k.batDau(l.x, l.y, { ca: d, bac: a.bac, chu: d.ten + " · " + C(a.can) + " cân" })), f || (p("vc_len", { rate: "giao" === a.bac ? .75 : "yeu" === a.bac ? .85 : 1.05 }), i && o.bay.push({ ca: a.ca, can: a.can, x: i.x, y: i.y, t: 0, minh: !0, x0: l ? l.x : null, y0: l ? l.y : null }), l && h ? h.tom(l.x, l.y, "giao" === a.bac ? 1 : "yeu" === a.bac ? .8 : .55) : l && n.VFX && n.VFX.spawnRipple(l.x, l.y, "#bff3d8"), "giao" === a.bac && n.Camera && n.Camera.shake && (!n.Quality || n.Quality.tier >= 1) && n.Camera.shake(4, .35)), s(i, a.kyLuc || a.pho && a.pho.moi ? "sao" : "la" === a.bac ? "?" : "pham" === a.bac ? "" : "cuoi"); var y = function () { if (U("giao" === a.bac || "yeu" === a.bac ? "vang" : "xanh"), function (n, a) { if (n) {
                    var e = t(), i = e.BAC[n.bac] || e.BAC.pham;
                    c.the.dataset.bac = n.bac, c.the.style.setProperty("--bac", i.mau), c.theCv.classList.remove("hidden"), c.theTen.textContent = n.ten, c.theTen.style.color = i.mau, c.theSo.textContent = C(a.can), c.theDv.textContent = "cân", tn(i.sao), o.theDem = { den: a.can, t0: Date.now() };
                    var h = [];
                    a.nl && h.push(["nl", "+" + a.nl]), a.kyLuc && h.push(["vang", "Kỷ lục hôm nay"]), a.pho && a.pho.moi ? h.push(["ngoc", "Ngư Phổ mới"]) : a.pho && a.pho.kyLuc && h.push(["ngoc", "Kỷ lục Ngư Phổ"]), (a.qua || []).forEach(function (n) { h.push([a.coVat && n === a.coVat.ten ? "vang" : "qua", n]); }), an(h);
                    var l = "";
                    "thu_tinh" === n.id && e.THU_TINH && e.THU_TINH.length ? l = "“" + e.THU_TINH[Math.floor(Math.random() * e.THU_TINH.length)] + "”" : "binh_ruou" === n.id && (l = "Đem trả Lão Ngư Ông."), c.theChu.textContent = l, c.theChu.classList.toggle("hidden", !l), o.theCa = n, o.theVe = 0;
                    var u = c.theCv.getContext("2d");
                    u.clearRect(0, 0, 120, 60), bn(u, n, 60, 32, on(n), 0, Date.now() / 1e3), en(l ? 4200 : 2800);
                } }(d, a), a.nl > 0 && function (n) { if (B() || !c.theCv.getBoundingClientRect || !c.nlO.getBoundingClientRect)
                    return !1; var a = c.theCv.getBoundingClientRect(), t = c.nlO.getBoundingClientRect(); if (!a.width || !t.width)
                    return !1; for (var e = Math.min(8, Math.max(3, n)), o = 0; o < e; o++) {
                    var i = b("i", "vc-bay-vay");
                    i.innerHTML = w("vay");
                    var h = a.left + a.width / 2 + 80 * (Math.random() - .5), l = a.top + a.height / 2 + 24 * (Math.random() - .5);
                    i.style.left = Math.round(h) + "px", i.style.top = Math.round(l) + "px", i.style.setProperty("--dx", Math.round(t.left + 14 - h) + "px"), i.style.setProperty("--dy", Math.round(t.top + t.height / 2 - l) + "px"), i.style.setProperty("--vx", Math.round(70 * (Math.random() - .5)) + "px"), i.style.animationDelay = (.3 + .06 * o).toFixed(2) + "s", c.goc.appendChild(i), setTimeout(i.remove.bind(i), 1500 + 60 * o);
                } return !0; }(a.nl) && (o.nlCho = Date.now() + 1e3), a.coVat) {
                    var e = l;
                    setTimeout(function () { !function (a, e) { if (c.the && a) {
                        var i = t(), h = u(), l = g();
                        c.the.dataset.bac = "covat", c.the.style.setProperty("--bac", "#ffd36a"), c.theCv.classList.remove("hidden"), c.theTen.textContent = a.ten, c.theTen.style.color = "#ffd36a", c.theSo.textContent = "", c.theDv.textContent = "", tn(0), o.theDem = null, o.theCa = null, an([["vang", i.CO_VAT_TEN || "Cổ Vật Đáy Hồ"]]), c.theChu.textContent = "Cả hồ hôm nay chỉ có một.", c.theChu.classList.remove("hidden");
                        var r = c.theCv.getContext("2d");
                        r.clearRect(0, 0, 120, 60);
                        var d = r.createRadialGradient(60, 30, 2, 60, 30, 30);
                        d.addColorStop(0, "rgba(255,224,138,0.85)"), d.addColorStop(.5, "rgba(242,193,78,0.3)"), d.addColorStop(1, "rgba(242,193,78,0)"), r.fillStyle = d, r.fillRect(30, 0, 60, 60), n.drawItemIcon && n.drawItemIcon(r, a.icon || a.id, 40, 10, 40), en(4800), U("vang"), p("vc_len", { rate: .7 }), s(h, "sao");
                        var v = e || h;
                        v && l && l.coVat && l.coVat(v.x, v.y), n.Camera && n.Camera.shake && (!n.Quality || n.Quality.tier >= 1) && n.Camera.shake(3, .3), n.HUD && n.HUD.setCaption && n.HUD.setCaption("Đáy hồ lộ cổ vật: " + a.ten + "!");
                    } }(a.coVat, e); }, 2200);
                } }; if (f) {
                    o.nlCho = Date.now() + 6e4;
                    var m = k.THOI, M = m ? m.TRIEU + m.BAY + m.HIEN : 2.75;
                    setTimeout(function () { o.nlCho = 0, y(); }, Math.round(1e3 * M));
                }
                else
                    y(); }(a);
                break;
            case "nguoi":
                var y = o.bang && o.bang.ngay;
                !o.bangHen && (!y || y.length < zn || a.can > y[y.length - 1].can) && (o.bangHen = Date.now() + 2e3);
                var m = i(), M = m && m.remotes && m.remotes[a.id];
                if (M) {
                    var _ = M.fishing && null != M.fishX ? M.fishX : M.x + (1 === M.dir ? -50 : 50), L = M.fishing && null != M.fishY ? M.fishY : M.y + 10;
                    o.bay.push({ ca: a.ca, can: a.can, x: M.x, y: M.y, t: 0, ai: M, x0: _, y0: L });
                    var T = t().CA_THEO_ID[a.ca];
                    g() && (g().tom(_, L, !T || "giao" !== T.bac && "yeu" !== T.bac ? .5 : .8), T && "pham" !== T.bac && s(M, "la" === T.bac ? "?" : "cuoi", "r" + a.id));
                }
                break;
            case "tan":
                nn(), o.tan = a, o.tanLuc = h, Yn(a), $();
                break;
            case "ve": o.con = null, o.conBao = null, o.conKet = null, $(), wn(), o.tan && h - (o.tanLuc || 0) < 5e3 && (o.tanLuc = 0, Yn(o.tan));
        }
    } var N, D; };
    var z = ["Đông", "Đông Nam", "Nam", "Tây Nam", "Tây", "Tây Bắc", "Bắc", "Đông Bắc"];
    function Z(a) { var e = a && a.l || [], c = t(), i = {}, h = [], l = Date.now(), r = o.luongBiet && l - (o.luongLuc || 0) < 18e4 ? o.luongBiet : null; if (e.forEach(function (n) { var a = n.t + "@" + n.x + "," + n.y; i[a] = 1, !r || r[a] || "yeu" !== n.t && "giao" !== n.t || h.push(n); }), o.luongBiet = i, o.luongLuc = l, h.length && c && d() && !v()) {
        h.sort(function (n, a) { return ("giao" === a.t) - ("giao" === n.t); });
        var s = u(), k = g(), f = h.map(function (n) { return "Luồng " + (c.BAC[n.t] && c.BAC[n.t].ten || n.t) + (s ? " " + function (n, a, t) { var e = a - n.x, o = t - n.y; if (e * e + o * o < 25600)
            return "ngay gần đây"; var c = Math.round(Math.atan2(o, e) / (Math.PI / 4)); return "phía " + z[(c + 8) % 8]; }(s, n.x, n.y) : ""); });
        n.HUD && n.HUD.setCaption && n.HUD.setCaption(f.join(" · ") + " vừa trồi lên!"), n.Chat && n.Chat.line && n.Chat.line(f.join(", ") + " vừa trồi lên.", "sys", { muc: "map" }), p("ln_trieu", { rate: "giao" === h[0].t ? .75 : .9 }), h.forEach(function (a) { k && k.tom ? k.tom(a.x, a.y, "giao" === a.t ? 1 : .8) : n.VFX && n.VFX.spawnRipple && n.VFX.spawnRipple(a.x, a.y, c.BAC[a.t] && c.BAC[a.t].mau || "#ffb06a"); });
    } }
    function nn() { if (o.ky) {
        var n = h();
        o.ky = { mo: o.ky.mo, vaoToi: Math.min(o.ky.vaoToi, n), het: Math.min(o.ky.het, n) };
    } }
    function an(n) { c.theChip.innerHTML = "", n.forEach(function (n, a) { var t = b("span", "vc-chip vc-chip-" + n[0], n[1]); t.style.animationDelay = (.32 + .09 * a).toFixed(2) + "s", c.theChip.appendChild(t); }); }
    function tn(n) { c.theSao.innerHTML = ""; for (var a = 0; a < n; a++) {
        var t = b("i", "", "★");
        t.style.animationDelay = (.25 + .12 * a).toFixed(2) + "s", c.theSao.appendChild(t);
    } }
    function en(n) { c.the.classList.remove("hidden"), q(c.the, "vc-the-vao"), o.ketDen = Date.now() + n; }
    function on(n) { return Math.min(2.2, 104 / (1.2 * (n.dai || 22))); }
    function cn(n, a) { var t = 2 * Math.PI * 44, e = (Math.max(0, Math.min(1, n)) * t).toFixed(1) + " " + t.toFixed(1); c.vong.style.strokeDasharray = e, c.vong.style.stroke = a, c.vong.style.opacity = n > .01 ? "" : "0", c.vongSang && (c.vongSang.style.strokeDasharray = e, c.vongSang.style.stroke = a, c.vongSang.style.opacity = n > .01 ? "" : "0"); }
    a.update = function (e) { if (t() && document.body) {
        E();
        var k = d();
        k !== o.oHo && (o.oHo = k, k ? x("vc.xem", null, function (n) { n && n.ok && n.tt && a.nhan(Object.assign({ act: "tt" }, n.tt)); }) : wn());
        var f = k && function () { var n = P(), a = h(); return !!(n && a >= n.mo && a < n.het); }();
        f !== o.trong && (o.trong = f, c.goc.classList.toggle("hidden", !f), $());
        var _ = k && v();
        _ !== o.san && (o.san = _, o.con = null, o.conBao = null, o.conKet = null, _ ? o.nuoc = null : k && x("vc.xem", null, function (n) { n && n.ok && n.tt && a.nhan(Object.assign({ act: "tt" }, n.tt)); }), $());
        var L = f && (_ || function () { if (o.choLenh || "ranh" !== o.pha && "conRanh" !== o.pha)
            return o.xaBoLuc = 0, !1; var n = u(), a = r(); if (!(n && a && a.vc && a.vc.ganNuoc))
            return !1; if (a.vc.ganNuoc(n.x, n.y))
            return o.xaBoLuc = 0, !1; if (o.danh)
            return !0; var t = Date.now(); return o.xaBoLuc || (o.xaBoLuc = t), t - o.xaBoLuc >= 450; }());
        L !== o.danh && (o.danh = L, c.goc.classList.toggle("vc-danh", L));
        var T = f && !L;
        T !== o.vcHo && (o.vcHo = T, document.body.classList.toggle("vc-ho", T));
        var N = i();
        if (N && N.connected && N.ready ? !o.daXinKy && j() && (o.daXinKy = !0, x("vc.xem", null, function (n) { n && n.ok && n.tt && n.tt.ky && (o.ky = n.tt.ky), n && n.ok && n.tt && (o.hoLuon = !!n.tt.hoLuon); })) : o.daXinKy = !1, k && l()) {
            var H = Date.now();
            !o.bangDang && (H - (o.bangLuc || 0) > $n || o.bangHen && H >= o.bangHen) && (o.bangDang = !0, o.bangLuc = H, o.bangHen = 0, x("vc.bang", null, function (n) { o.bangDang = !1, n && n.ok && (o.bang = { ngay: n.ngay || [], tuan: n.tuan || [] }); }));
        }
        var D = h(), w = P(), A = I(w, D), O = (!k || _) && l() && w && D >= w.mo && D < w.vaoToi && j() && A && D >= A.luc - t().NUT_VAO_TRUOC_MS && D < A.hetLuc, S = !O && _ && l() && w && D >= w.mo && D < w.het && j();
        if (c.vao.classList.toggle("hidden", !(O || S)), c.vao.classList.toggle("vc-bao", !!O), c.vao.disabled = !!O, O ? m(c.vao, t().CON_TEN + " · " + (D < A.luc ? y(A.luc - D) : "đang trồi")) : S && m(c.vao, "Về khu câu"), o.trong) {
            c.goc.classList.toggle("vc-nhe", B());
            var R = n.Inventory, U = t(), K = Date.now();
            if (R && K - (o.tuiLuc || 0) > 250) {
                o.tuiLuc = K;
                var G = R.count(U.NGU_LAN), V = G + "|" + U.THU_TU_MOI.map(function (n) { var a = U.MOI[n].item; return a ? R.count(a) : -1; }).join("|");
                V !== o.tuiKy && (o.tuiKy = V, rn(), c.quayNL && c.quayNL(G));
            }
            !function () { if (c.conBar) {
                var n = o.con, a = !!n && (!n.kq || o.conKet && Date.now() - o.conKet.t0 < 7e3);
                if (c.conBar.classList.toggle("hidden", !a), c.goc.classList.toggle("vc-co-con", a), a) {
                    var e = "len" === n.kq ? 0 : Math.max(0, Math.min(100, null == n.K ? 100 : n.K));
                    M(c.conKFill, "width", (100 - e).toFixed(1) + "%"), m(c.conPt, "len" === n.kq ? "100%" : Math.min(99, Math.floor(100 - e)) + "%"), M(c.conPt, "display", "lan" === n.kq ? "none" : ""), c.conBar.classList.toggle("vc-con-quay", !n.kq && (1 === n.n || 1 === n.b));
                    var i = t(), h = "len" === n.kq ? "Hoá Bằng!" : "lan" === n.kq ? "Đã lặn" : (0 | n.so) + " dây";
                    n.kq || null == n.bac || !n.gan && !n.bac || (h += " · " + (n.bac ? i.CON_BAC[n.bac] : "chưa góp")), m(c.conChu, h), function (n) { if (c.bv) {
                        var a = n.kq && o.conKet ? o.conKet.bv : null;
                        if (M(c.bv, "display", "lan" === n.kq || n.kq && !a ? "none" : ""), a)
                            return M(c.bvKFill, "width", a.la ? "100%" : "0%"), m(c.bvSo, a.la ? a.n ? "Bạn +" + a.n : "Về tay bạn!" : a.so > 1 ? "Chia " + a.so + " người" : "Về " + a.ten), c.bv.classList.toggle("vc-bv-trung", !!a.la), void c.bv.classList.toggle("vc-bv-co", !!a.la);
                        if (c.bv.classList.remove("vc-bv-trung"), null == n.th) {
                            var t = Math.max(0, Math.min(100, +n.tl || 0));
                            return M(c.bvKFill, "width", t.toFixed(1) + "%"), m(c.bvSo, t <= 0 ? "0%" : t < 1 ? "<1%" : (t < 10 ? t.toFixed(1).replace(".", ",") : String(Math.round(t))) + "%"), void c.bv.classList.toggle("vc-bv-co", t > 0);
                        }
                        var e = Math.max(0, +n.th || 0);
                        M(c.bvKFill, "width", (100 * (1 - Math.exp(-e / hn))).toFixed(1) + "%"), m(c.bvSo, C(e) + " thăm"), c.bv.classList.toggle("vc-bv-co", e > 0 && n.bac > 0);
                        var i = Math.floor(e / ln);
                        null != o.bvMoc && i > o.bvMoc && e > 0 && (c.bv.classList.remove("vc-bv-len"), c.bv.offsetWidth, c.bv.classList.add("vc-bv-len")), o.bvMoc = i;
                    } }(n);
                }
            } }(), "conRanh" === o.pha && o.con && o.con.noi > 0 && un(), function () { if (!(o.nlCho && Date.now() < o.nlCho)) {
                o.nlCho = 0;
                var n = o.nl + (o.tran ? "/" + o.tran : "");
                if (c.nl.textContent !== n) {
                    var a = null != o.nlHien ? o.nl - o.nlHien : 0;
                    if (o.nlHien = o.nl, c.nl.textContent = n, a > 0 && (q(c.nlO, "vc-nay"), !B())) {
                        var t = b("b", "vc-cong", "+" + a);
                        c.nlO.appendChild(t), setTimeout(t.remove.bind(t), 1100);
                    }
                }
            } }();
            var F = I(w, D), Q = !(!t() || !t().MO_CA_NGAY), J = Q && w && w.dsCon && w.dsCon.length ? w.dsCon[0] + 864e5 : 0;
            if (m(c.gio, w ? D >= w.het && !Q ? "Đã đóng" : F && D < F.hetLuc ? "🐋 " + y((D < F.luc ? F.luc : F.hetLuc) - D) : J ? "🐋 " + y(J - D) : y(w.het - D) : ""), w && c.gioVong) {
                var Y = Q ? 1 : Math.max(0, Math.min(1, (w.het - D) / Math.max(1, w.het - w.mo)));
                M(c.gioVong, "strokeDasharray", (44 * Y).toFixed(1) + " 44"), c.gioO.classList.toggle("vc-gap", !Q && D < w.het && w.het - D < 6e4);
            }
            if ("luc" === o.pha) {
                var z = (K = X()) < .34 ? 0 : K < .68 ? 1 : 2;
                cn(K, ["#bff0ff", "#6fe8cf", "#5fa8ff"][z]), c.nuoc.style.height = Math.round(100 * K) + "%", c.nuoc.style.background = ["#7fd6ee", "#3fc4a8", "#3a7fe0"][z];
                var Z = t().VUNG[z].ten;
                c.nutChu.textContent !== Z && (c.nutChu.textContent = Z, q(c.nutChu, "vc-nay"));
            }
            if (o.theDem) {
                var nn = Math.min(1, (Date.now() - o.theDem.t0) / 700);
                nn > 0 && (c.theSo.textContent = C(o.theDem.den * (1 - Math.pow(1 - nn, 3)))), nn >= 1 && (o.theDem = null);
            }
            o.ketDen && Date.now() > o.ketDen && (o.ketDen = 0, c.the.classList.add("hidden")), o.phao && (o.phao.t += e);
            for (var an = g(), tn = an ? an.SONG_GIAY : 1.6, en = o.bay.length - 1; en >= 0; en--)
                o.bay[en].t += e, o.bay[en].t > tn && o.bay.splice(en, 1);
            an && (an.update(e), function (a, e) { var i = Date.now(), h = u(), l = o.phao; l && !l.tom && i - l.bay0 >= l.bayMs && (l.tom = !0, a.tom(l.x, l.y, .42), p("vc_tom", { rate: .92 + .16 * Math.random() }), o.gonLuc = i), l && l.tom && "cho" === o.pha && i - o.gonLuc > 2300 && (o.gonLuc = i, a.gon(l.x, l.y + 1, 7, "#d6f3fc", 1)); var r = "keo" === o.pha && o.keo, d = "conKeo" === o.pha && o.con; o.giu && (r || d) && i - o.cuonLuc > 230 && (o.cuonLuc = i, p("vc_cuon", { rate: .9 + .2 * Math.random() })); var v = r ? 0 | o.keo.c : d ? 0 | o.con.c : 0; if (v >= 85) {
                p("vc_cang", { rate: .9 + (v - 85) / 60 }), o.cangTu || (o.cangTu = i), i - o.cangTu > 1e3 && i - o.moLuc > 3200 && (o.moLuc = i, s(h, "mo"));
                var g = W();
                g && Math.random() < 9 * e && a.giotDay(g.ngon, g.dau);
            }
            else
                o.cangTu = 0; if (r) {
                var k = Cn();
                1 === o.keo.n && i - o.quayLuc > 650 && (o.quayLuc = i, a.quay(k.x, k.y, k.goc), p("vc_quay", { rate: .9 + .2 * Math.random() })), (2 === o.keo.n || 2 === o.keo.b) && Math.random() < 3 * e && a.bot(k.x + 10 * (Math.random() - .5), k.y);
            } if (o.theCa && o.ketDen && i - o.theVe > 90 && (!n.Quality || n.Quality.tier >= 1)) {
                o.theVe = i;
                var f = c.theCv.getContext("2d");
                f.clearRect(0, 0, 120, 60), bn(f, o.theCa, 60, 32, on(o.theCa), 0, i / 1e3);
            } var y = Dn(); y && h && Math.hypot(h.x - y.x, h.y - y.y) < 170 && i > o.laoHen && (o.laoHen && (o.laoUong = i, a.bieuCam(y, "huc", "laoNgu"), n.Audio && n.Audio.atPoint && n.Audio.atPoint("vc_huc", y.x, y.y), Math.random() < .4 && n.Chat && n.Chat.bubbleAt && n.Chat.bubbleAt("npc:" + t().NPC, mn[Math.floor(Math.random() * mn.length)], y.x, y.y)), o.laoHen = i + 18e3 + 12e3 * Math.random()); }(an, e));
        }
    } };
    var hn = 1e3, ln = 100;
    function un() { if (c.nut) {
        var n = t(), a = o.keo, e = "conKeo" === o.pha, i = "keo" === o.pha && a ? a : e && o.con ? o.con : null, h = i ? 0 | i.c : 0, l = !!i && (1 === i.n || 1 === i.b);
        c.nut.className = "vc-nut vc-pha-" + o.pha + (o.giu ? " vc-giu" : "") + (i ? (h >= 90 ? " vc-do" : h >= 70 ? " vc-vang" : "") + (l ? " vc-giay" : "") : "") + (o.voDen > Date.now() ? " vc-vo" : "");
        var u = N[o.pha] || "quang";
        u !== o.hinhNut && (o.hinhNut = u, c.nutHinh.innerHTML = w(u)), "luc" !== o.pha && (c.nuoc.style.height = "0%");
        var r = "ranh" === o.pha || "luc" === o.pha;
        c.day.classList.toggle("hidden", "keo" !== o.pha), c.moi.classList.toggle("hidden", !r), c.moiTen.classList.toggle("hidden", !r), c.thu.classList.toggle("hidden", "cho" !== o.pha && "can" !== o.pha && !e), c.cum.classList.toggle("vc-cum-con", e), c.goc.classList.toggle("vc-cang-do", h >= 90);
        var d = "", v = "";
        if ("conRanh" === o.pha) {
            var p = o.con && o.con.noi > 0 ? o.con.noi - (Date.now() - o.conLuc) : 0;
            c.nutChu.textContent = p > 0 ? "Nối " + Math.ceil(p / 1e3) : "Côn", cn(p > 0 ? 1 - p / n.CON_NOI_LAI_MS : 1, p > 0 ? "#ff8f7a" : "#ffd36a");
        }
        else if (i) {
            var g = e ? n.NHIP_CON : n.NHIP;
            c.nutChu.textContent = o.giu ? "Cuốn" : "Giữ", cn(h / 100, h >= 90 ? "#ff5a4a" : h >= 70 ? "#ffc04a" : "#7be38a"), l ? (d = g[1].goiY, v = "tha") : 3 === i.n || e && 3 === i.b ? (d = g[3].goiY, v = "keo") : 2 === i.n && (d = g[2].goiY, v = "nhip"), e || (c.dayCa.style.left = Math.max(0, Math.min(100, a.d)) + "%", c.day.classList.toggle("vc-day-giay", l), c.day.classList.toggle("vc-day-xa", a.d >= 85));
        }
        else
            "ranh" === o.pha ? (c.nutChu.textContent = "Quăng", cn(0, "#9fe0ff")) : "cho" === o.pha ? (c.nutChu.textContent = "Giật", cn(0, "#9fe0ff")) : "can" === o.pha && (c.nutChu.textContent = "Giật!", cn(1, "#ffe17a"));
        !function (n, a) { n === o.goiChu && a === o.goiLoai || (o.goiChu = n, o.goiLoai = a, o.goiLuc = Date.now(), c.goi.textContent = n, c.goi.className = "vc-goi" + (n ? " vc-goi-" + a : ""), n && q(c.goi, "vc-goi-vao")); }(d, v);
    } }
    function rn(a) { var e = t(), i = {}; e.THU_TU_MOI.forEach(function (a) { var t = e.MOI[a].item; i[a] = t ? n.Inventory ? n.Inventory.count(t) : 0 : -1; }), "giun" !== o.moi && 0 === i[o.moi] && (o.moi = "giun"), e.THU_TU_MOI.forEach(function (n) { var a = c.moiNut[n]; a.querySelector(".vc-moi-so").textContent = i[n] < 0 ? "∞" : String(i[n]), a.classList.toggle("chon", o.moi === n), e.MOI[n].xin && a.classList.toggle("hidden", !(i[n] > 0)), a.disabled = 0 === i[n]; }); var h = o.moi + "|" + i[o.moi]; if (h !== o.moiKy || a) {
        var l = o.moiKy && o.moiKy.split("|")[0];
        o.moiKy = h, c.moiTen.innerHTML = w(o.moi) + "<b>" + e.MOI[o.moi].ten + "</b><small>" + (i[o.moi] < 0 ? "∞" : "×" + i[o.moi]) + "</small>", (l !== o.moi || a) && (q(c.moiTen, "vc-nay"), a && q(c.moiNut[o.moi], "vc-nay"));
    } }
    function dn() { return n.Quality ? n.Quality.tier : 2; }
    function vn(n) { var a = i(); if (a && n === a.selfId)
        return u(); var t = a && a.remotes && a.remotes[n]; return t && null != t.x ? t : null; }
    function pn(n, a, t) { return { x: n.x - a, y: n.y - t }; }
    a.lamMoiMoi = function () { o.trong && rn(); }, a.dauCau = function () { if (!o.trong)
        return null; if ("conKeo" === o.pha) {
        var n = Q();
        return n ? { bobX: Math.round(n.x), bobY: Math.round(n.y) } : null;
    } return o.phao ? { bobX: o.phao.x, bobY: o.phao.y } : null; }, a.drawGround = function (a, t, c, i) { if (o.trong && !o.san) {
        !function (a, t, e, c) { var i = n.VanCanCon; if (i && o.conBao) {
            var h = Date.now(), l = o.conBao, u = Math.round(l.x - t), r = Math.round(l.y - e), d = o.con;
            if (!d) {
                var v = Math.min(1, (h - l.t0) / 3e4);
                return i.veXoay(a, u, r, c, 120 + 120 * v, .35 + .5 * v), void (i.nap && i.nap());
            }
            var p = dn();
            if (d.kq) {
                if ("lan" === d.kq && o.conKet) {
                    var g = (h - o.conKet.t0) / 3e3;
                    g < 1 && (i.veXoay(a, u, r, c, 220, 1 - .6 * g), i.ve(a, u, r, c, { vis: .5, lan: Math.min(1, 1.4 * g), tier: p, a: 1 - g }));
                }
            }
            else {
                var s = function (n, a) { return { vis: .55 + .45 * (1 - (null == n.K ? 100 : n.K) / 100), tier: a, quay: 1 === n.n ? 1 : 1 === n.b ? .45 : 0, kiet: 3 === n.n ? 1 : 3 === n.b ? .35 : 0, lan: 2 === n.n ? .55 : 2 === n.b ? .25 : 0 }; }(d, p);
                if (o.conTroi && h - o.conTroi < 1500 && (s.troi = (h - o.conTroi) / 1500, s.vis *= s.troi), "conKeo" === o.pha && d.gan) {
                    var k = Q();
                    k && (s.moc = { x: k.x - l.x, y: k.y - l.y, c: (0 | d.c) / 100 });
                }
                if (o.don.length && i.trangThaiDon) {
                    var f = i.trangThaiDon(o.don, h);
                    s.ha = f.ha, s.tu = f.tu;
                }
                if (s.lan > 0 && i.veXoay(a, u, r, c, 210, s.lan), i.ve(a, u, r, c, s), s.quay >= 1 && p >= 1)
                    for (var y = 0; y < 3; y++)
                        i.veSong(a, u, r, (.7 * c + y / 3) % 1, 620);
            }
        } }(a, t, c, i), o.don.length && n.VanCanCon && n.VanCanCon.veDonNen && n.VanCanCon.veDonNen(a, t, c, i, o.don, Date.now(), vn), yn(a, t, c, i, !1);
        var h = g();
        h && h.veNen(a, t, c, i);
        var l = o.keo;
        if ("keo" === o.pha && l && o.phaoGoc) {
            var u = Cn(), r = Math.round(u.x - t), d = Math.round(u.y - c);
            if (h)
                return void h.veCaKeo(a, r, d, u.goc, l, i);
            a.save();
            var v = Math.sin(i * (1 === l.n ? 22 : 6)) * (1 === l.n ? 4 : 1.5);
            a.globalAlpha = 2 === l.n ? .28 : .45, a.fillStyle = "#0b2a33", a.beginPath(), a.ellipse(r + v, d, 3 === l.n ? 14 : 12, 3 === l.n ? 7 : 5, u.goc, 0, e), a.fill(), a.restore();
        }
    } }, a.drawFront = function (a, e, c, i) { if (o.oHo || o.bay.length) {
        if (o.trong && !o.san && function (a, t, e, c) { var i = n.VanCanCon; if (i && o.conBao) {
            var h = Date.now(), l = a.canvas.width, r = a.canvas.height, d = o.conKet, v = o.con, p = 0;
            if (v ? v.kq ? d && (p = .28 * Math.max(0, 1 - (h - d.t0) / 2500)) : p = .28 : p = .28 * Math.min(1, (h - o.conBao.t0) / 3e4), p > .005 && (a.save(), a.setTransform(1, 0, 0, 1, 0, 0), a.globalAlpha = p, a.fillStyle = "#060e1e", a.fillRect(0, 0, l, r), a.restore()), d && "len" === d.kq) {
                var g = (h - d.t0) / 1e3;
                if (!(g > 7)) {
                    var s = Math.round(d.x - t), k = Math.round(d.y - e), f = dn(), y = function (n) { return (n = Math.max(0, Math.min(1, n))) * n * (3 - 2 * n); };
                    if (g < 1.5 && (i.veSong(a, s, k, Math.min(.99, g / 1.2), 500), i.ve(a, s, k - 70 * y(g / .9), c, { vis: 1, quay: .6, tier: f, a: 1 - y((g - .9) / .6) })), g > .8 && g < 2) {
                        var C = 1 - Math.abs(g - 1.25) / .6;
                        a.save();
                        var b = a.createRadialGradient(s, k - 60, 0, s, k - 60, 420);
                        b.addColorStop(0, "rgba(255,250,220," + (.9 * Math.max(0, C)).toFixed(3) + ")"), b.addColorStop(1, "rgba(255,250,220,0)"), a.fillStyle = b, a.fillRect(s - 420, k - 480, 840, 840), a.restore();
                    }
                    if (g > .9 && g < 5) {
                        var m = Math.max(0, g - 1.5);
                        i.veBang(a, s, k - 70 - 150 * Math.pow(m, 1.7), c, { a: y((g - .9) / .6) * (1 - y((g - 4.2) / .8)), co: .34 + .3 * y((g - .9) / 1.2) + .06 * m, dap: g });
                    }
                    if (g > 1.2 && f >= 1) {
                        a.save(), a.setTransform(1, 0, 0, 1, 0, 0);
                        for (var M = f >= 2 ? 70 : 30, x = Math.max(0, 1 - Math.max(0, g - 5.5) / 1.5), _ = 0; _ < M; _++) {
                            var L = (40503 * _ + 7) % 997 / 997, T = 90 + 110 * L, N = ((2654435761 * _ >>> 0) / 4294967296 * l + 14 * Math.sin(2 * g + _)) % l, H = ((g - 1.2) * T + L * r * .6) % (r + 20) - 10;
                            a.globalAlpha = x * (.55 + .45 * Math.sin(9 * g + _)), a.fillStyle = _ % 3 ? "#ffe08a" : "#9ff0ff", a.fillRect(Math.round(N), Math.round(H), 2, 3), a.fillRect(Math.round(N) - 1, Math.round(H) + 1, 4, 1);
                        }
                        a.restore();
                    }
                    var D = u();
                    if (D && d.bac > 0 && g > 2.2 && g < 3.6) {
                        var w = y((g - 2.2) / 1.2), A = s + (D.x - t - s) * w, O = k - 260 + (D.y - e - 30 - (k - 260)) * w - 80 * Math.sin(w * Math.PI);
                        a.save(), a.fillStyle = "#7a4a1c", a.fillRect(Math.round(A) - 7, Math.round(O) - 4, 14, 9), a.fillStyle = "#ffd36a", a.fillRect(Math.round(A) - 7, Math.round(O) - 5, 14, 2), a.fillRect(Math.round(A) - 1, Math.round(O) - 2, 2, 3), a.restore();
                    }
                }
            }
        } }(a, e, c, i), o.trong && !o.san && o.don.length && n.VanCanCon && n.VanCanCon.veDonTren) {
            var h = Date.now();
            !function (n) { for (var a = u(), t = 0; t < o.don.length; t++) {
                var e = o.don[t], c = e.t0 + e.tu, i = c + e.bay;
                !e.amRa && n >= c && (e.amRa = !0, p("vc_quay", { rate: 1.35, gain: .45 })), !e.amNo && n >= i && (e.amNo = !0, a && e.muc.some(function (n) { var t = vn(n.id) || n; return Math.hypot(t.x - a.x, t.y - a.y) < 420; }) && p("vc_tom", { rate: .75, gain: .9 }));
            } }(h), n.VanCanCon.veDonTren(a, e, c, i, o.don, h, vn, dn()), o.don = n.VanCanCon.donCon(o.don, h);
        }
        o.trong && !o.san && yn(a, e, c, i, !0);
        var l, d, v = u(), s = g();
        if (o.oHo && s) {
            var k = Dn();
            if (k) {
                var f = (Date.now() - o.laoUong) / 1400, y = f >= 0 && f < 1 ? Math.sin(f * Math.PI) : 0;
                s.veHoLo(a, k.x - e + 9, k.y - c - 16, y);
            }
        }
        if (o.trong && v && s) {
            var C = (d = n.Inventory, t().canTot(function (n) { return d && n ? d.count(n) : 0; })).mau;
            if ("luc" === o.pha) {
                var b = s.tay(v), m = s.huong(v), M = s.ngon(b, { x: b.x + 100 * m.x, y: b.y + 100 * m.y }, .3 + .7 * X(), 0);
                s.veCan(a, pn(b, e, c), pn(M, e, c), C, -2);
            }
            else {
                var x = W();
                if (x) {
                    var _ = x.keo, L = _ >= .9 ? 1 : 0, T = pn(x.tay, e, c), N = pn(x.ngon, e, c), H = pn(x.dau, e, c);
                    L && (N.x += Math.round(Math.sin(60 * i)));
                    var D = "keo" === o.pha || "conKeo" === o.pha, w = D ? _ >= .9 ? "#ff6a5a" : _ >= .7 ? "#ffd27a" : "rgba(233,243,236,0.92)" : "rgba(233,243,236,0.8)";
                    if (s.veCan(a, T, N, C, D ? 2 + 7 * _ : 1), !D && o.phao) {
                        var A = Y(), O = A.x - e, S = A.y - c, B = A.bay ? "bay" : "can" === o.pha ? "chim" : "noi";
                        A.bay || (S += 1.2 * Math.sin(5 * i), Date.now() - o.riaLuc < 400 && (S += Math.round(1.5 * Math.sin(40 * i))), "can" === o.pha && (S += 2)), s.veDay(a, N, { x: O, y: S - ("chim" === B ? 3 : 8) }, w, A.bay ? 0 : 7, 0, i), s.vePhao(a, O, S, i, B);
                    }
                    else
                        s.veDay(a, N, H, w, Math.max(0, 9 * (1 - _)), L ? 1.2 : 0, i);
                }
            }
            s.veThanhCang && function (a, t, e, c, i, h) { var l = Date.now(), u = r(), d = u && u.vc, v = n.Player, p = o.veT ? Math.max(0, Math.min(.1, c - o.veT)) : 0; o.veT = c; var g = (v && v.viewX ? v.viewX(i) : i.x) - t, s = (v && v.viewY ? v.viewY(i) : i.y) - e, k = "luc" === o.pha, f = o.quangKet, y = !k && !!f && l - f.t0 < gn; if (k || y) {
                var C = k ? X() : f.luc, b = h.vungCua(C);
                k && b !== o.vungCu && (o.vungCu = b, o.vungDoi = l);
                var m = d && d.huongRa ? d.huongRa(i.x, i.y) : null, M = m && m.x > .35 ? -1 : 1;
                if (h.veThanhQuang(a, g + 17 * M, s - 8, { luc: C, ben: M, t: c, ra: y ? (l - f.t0) / gn : 0, doi: (l - o.vungDoi) / 1e3 }), k && d && d.diemPhao) {
                    var x = d.diemPhao(i.x, i.y, C);
                    if (x) {
                        var _ = h.tay(i), L = h.huong(i), T = h.ngon(_, { x: _.x + 100 * L.x, y: _.y + 100 * L.y }, .3 + .7 * C, 0);
                        h.veNgam(a, x.x - t, x.y - e, { luc: C, t: c, gio: "gio_nom" === o.luat, trung: fn(x), tu: { x: T.x - t, y: T.y - e } });
                    }
                }
            }
            else
                o.vungCu = -1; if ("can" === o.pha && o.phao) {
                var N = Y();
                N && h.veGiat(a, N.x - t, N.y - e, { t: c, tuoi: (l - o.canLuc) / 1e3 });
            } o.trungO && l - o.trungLuc < sn && h.veNo(a, o.trungO.x - t, o.trungO.y - e - 2, (l - o.trungLuc) / sn), o.soLuc && l - o.soLuc < kn && o.phao && ("cho" === o.pha || "can" === o.pha) && h.veChuNoi(a, o.phao.x - t, o.phao.y - e - 14, "Sớm!", "#cfdde6", (l - o.soLuc) / kn); var H = null, D = null, w = !1; if ("keo" === o.pha && o.keo && o.phaoGoc ? (H = o.keo, D = Cn()) : "conKeo" === o.pha && o.con && o.con.gan && (H = o.con, D = Q(), w = !0), !H || !D)
                return o.cangM = null, o.dayM = null, void (o.nangM = null); var A = 1 - Math.exp(14 * -p), O = 0 | H.c, S = null; if (o.cangM = null == o.cangM ? O : o.cangM + (O - o.cangM) * A, !w) {
                var B = Math.max(0, Math.min(100, +H.d || 0));
                o.dayM = null == o.dayM ? B : o.dayM + (B - o.dayM) * A, S = o.dayM;
            } var q = D.x - t, R = D.y - e - (w ? 18 : 12), U = Math.abs(q - g) < 72 && R > s - 100 && R - 34 < s - 56 ? s - 100 - R : 0; o.nangM = null == o.nangM ? U : o.nangM + (U - o.nangM) * A, h.veThanhCang(a, q, R + o.nangM, { cang: o.cangM, d: S, n: H.n, b: H.b, giu: o.giu, goi: o.goiChu || "", loai: o.goiLoai || "", goiTuoi: (l - o.goiLuc) / 1e3, t: c }); }(a, e, c, i, v, s);
        }
        for (l = 0; l < o.bay.length; l++) {
            var q = o.bay[l];
            if (s)
                s.veCaBay(a, q, q.minh ? v : q.ai, e, c, i);
            else {
                var R = t() && t().CA_THEO_ID[q.ca], U = q.minh ? v : q.ai;
                if (R) {
                    var P = Math.min(1, q.t / .5);
                    a.save(), a.globalAlpha = q.t > 1.2 ? Math.max(0, 1 - (q.t - 1.2) / .4) : 1, bn(a, R, Math.round((U ? U.x : q.x) - e), Math.round((U ? U.y : q.y) - c - 40 - 20 * P), 1, 0, i), a.restore();
                }
            }
        }
        s && (o.trong || o.bay.length) && s.veTren(a, e, c, i);
    } };
    var gn = 420, sn = 380, kn = 850;
    function fn(n) { var a = o.nuoc && o.nuoc.l, t = g() && g().DAU_R || 58; if (!a)
        return !1; for (var e = 0; e < a.length; e++)
        if (Math.hypot(a[e].x - n.x, a[e].y - n.y) <= t)
            return !0; return !1; }
    function yn(n, a, t, c, i) { var h = o.nuoc && o.nuoc.l; if (h && h.length) {
        var l = o.nuoc.mo ? .55 : 1, u = g();
        if (u && u.veDau)
            u.veDau(n, h, a, t, c, i, l);
        else {
            n.save();
            for (var r = 0; r < h.length; r++) {
                var d = h[r], v = Math.round(d.x - a), p = Math.round(d.y - t), s = 1.7 * r;
                if (!(v < -80 || p < -80 || v > n.canvas.width + 80 || p > n.canvas.height + 80 || "pham" !== d.t && i))
                    if ("linh" === d.t)
                        for (var k = 0; k < 8; k++) {
                            var f = 1.2 + k % 3 * .35, y = (c + .47 * k + s) % f / f, C = Math.round(Math.cos(2.3 * k + s) * (5 + 7 * k % 16)), b = Math.round(8 * Math.sin(1.7 * k));
                            if (y < .32) {
                                var m = Math.round(6 * Math.sin(y / .32 * Math.PI));
                                n.globalAlpha = .95 * l, n.fillStyle = "#eaf8ff", n.fillRect(v + C - 1, p + b - m, 3, 2), n.fillStyle = "#9fc9da", n.fillRect(v + C + 2, p + b - m, 1, 1);
                            }
                            else {
                                var M = Math.round(2 + 14 * (y - .32));
                                n.globalAlpha = .85 * (1 - y) * l, n.fillStyle = "#d6f3fc", n.fillRect(v + C - M, p + b, 2 * M, 1), n.fillRect(v + C - Math.round(.7 * M), p + b - 1, Math.round(1.4 * M), 1), n.fillRect(v + C - Math.round(.7 * M), p + b + 1, Math.round(1.4 * M), 1);
                            }
                        }
                    else if ("yeu" === d.t) {
                        var x = .42 * c + s, _ = v + Math.round(24 * Math.cos(x)), L = p + Math.round(11 * Math.sin(x)), T = Math.atan2(11 * Math.cos(x), 24 * -Math.sin(x));
                        n.globalAlpha = .34 * l, n.fillStyle = "#04161d", n.beginPath(), n.ellipse(_, L, 26, 9, T, 0, e), n.fill(), n.beginPath(), n.ellipse(_ - 27 * Math.cos(T), L - 27 * Math.sin(T), 7, 4, T + .6, 0, e), n.fill(), n.globalAlpha = .32 * l, n.fillStyle = "#c9ecf6";
                        for (var N = Math.cos(T), H = Math.sin(T), D = 0; D < 3; D++)
                            n.fillRect(Math.round(_ + N * (22 - 9 * D) - 10 * H), Math.round(L + H * (22 - 9 * D) + 10 * N), 4 - D, 1), n.fillRect(Math.round(_ + N * (22 - 9 * D) + 10 * H), Math.round(L + H * (22 - 9 * D) - 10 * N), 4 - D, 1);
                    }
                    else if ("giao" === d.t)
                        for (var w = 0; w < 4; w++) {
                            var A = 2.2 + .8 * w, O = (c + 1.3 * w + s) % A / A;
                            if (!(O > .5)) {
                                var S = v + Math.round(11 * Math.sin(2.1 * w + s)), B = p + Math.round(6 * Math.cos(1.3 * w)) - Math.round(12 * O), q = w % 2 ? 2 : 3;
                                n.globalAlpha = .95 * (1 - O / .5) * l, n.strokeStyle = "#f4fdff", n.lineWidth = 1, n.beginPath(), n.arc(S + .5, B + .5, q, 0, e), n.stroke(), n.fillStyle = "#ffffff", n.fillRect(S - 1, B - 1, 1, 1), O > .4 && (n.globalAlpha = .6 * l, n.fillRect(S - 5, B + 3, 10, 1));
                            }
                        }
                    else if ("pham" === d.t) {
                        var R = (c + s) % 9, U = R < 1, P = 1 * c + s, I = v + Math.round(30 * Math.cos(P)), j = I, E = p - 44 + Math.round(10 * Math.sin(P)) + (U ? Math.round(40 * Math.sin(R * Math.PI)) : 0);
                        if (!i) {
                            n.globalAlpha = .25 * l, n.fillStyle = "#04161d", n.fillRect(j - 5, p + Math.round(4 * Math.sin(P)), 10, 2), U && R > .45 && R < .6 && (n.globalAlpha = .9 * l, n.fillStyle = "#eaf8ff", n.fillRect(j - 4, p - 2, 2, 2), n.fillRect(j + 3, p - 3, 2, 2), n.fillRect(j, p - 5, 1, 2));
                            continue;
                        }
                        var K = Math.sin(13 * c + s) > 0, G = -Math.sin(P) >= 0 ? 1 : -1;
                        n.globalAlpha = l, n.fillStyle = "#123c5c", n.fillRect(I - 5, E - 1, 10, 4), n.fillStyle = "#1f78b4", n.fillRect(I - 4, E, 8, 2), n.fillStyle = "#e6832e", n.fillRect(I - 3, E + 2, 6, 1), n.fillStyle = "#2f9be0", K ? (n.fillRect(I - 9, E - 3, 5, 2), n.fillRect(I + 4, E - 3, 5, 2)) : (n.fillRect(I - 9, E + 1, 5, 2), n.fillRect(I + 4, E + 1, 5, 2)), n.fillStyle = "#1a1a1a", n.fillRect(I + 5 * G + (G < 0 ? -2 : 0), E, 3, 1), n.fillStyle = "#ffffff", n.fillRect(I + 3 * G, E - 1, 1, 1);
                    }
            }
            n.restore();
        }
    } }
    function Cn() { var n = u(), a = o.phaoGoc, t = o.keo; if (!n || !a || !t)
        return a || { x: 0, y: 0, goc: 0 }; var e = a.x - n.x, c = a.y - n.y, i = Math.max(.12, Math.min(1.45, (t.d || 0) / Math.max(10, o.d0 || 50))), h = 6 * Math.sin(Date.now() / 260), l = Math.sqrt(e * e + c * c) || 1; return { x: n.x + e * i + -c / l * h, y: n.y + c * i + e / l * h, goc: Math.atan2(c, e) }; }
    function bn(n, a, t, o, c, i, h, l) { var u = g(); u && u.veCa(n, a, t, o, c, i, h, l) || function (n, a, t, o, c, i, h) { var l = (a.dai || 22) * c, u = l * (a.rua ? .62 : .38); if (n.save(), n.translate(t, o), n.rotate(i || 0), a.sang && (n.shadowColor = a.sang, n.shadowBlur = 8 * c), "ung" === a.vat)
        n.fillStyle = a.than, n.fillRect(.25 * -l, .5 * -l, .35 * l, .7 * l), n.fillRect(.25 * -l, .1 * l, .65 * l, .25 * l), n.fillStyle = a.vay, n.fillRect(.25 * -l, .5 * -l, .35 * l, .08 * l);
    else if ("kiem" === a.vat)
        n.fillStyle = a.than, n.fillRect(.5 * -l, -1.5 * c, .7 * l, 3 * c), n.fillStyle = a.vay, n.fillRect(.2 * l, -4 * c, 2.5 * c, 8 * c), n.fillStyle = "#7a5a36", n.fillRect(.25 * l, -1.5 * c, .25 * l, 3 * c);
    else if (a.rua) {
        n.fillStyle = a.vay, n.beginPath(), n.ellipse(.42 * l, 0, .14 * l, .12 * l, 0, 0, e), n.fill();
        for (var r = -1; r <= 1; r += 2)
            n.fillRect(.25 * -l, r * u * .5 - c, .14 * l, 2.5 * c), n.fillRect(.15 * l, r * u * .5 - c, .14 * l, 2.5 * c);
        n.fillStyle = a.than, n.beginPath(), n.ellipse(0, 0, .36 * l, .5 * u, 0, 0, e), n.fill(), n.strokeStyle = a.bung, n.lineWidth = Math.max(1, .8 * c), n.beginPath(), n.moveTo(.2 * -l, 0), n.lineTo(.2 * l, 0), n.moveTo(0, .4 * -u), n.lineTo(0, .4 * u), n.stroke();
    }
    else {
        var d = .25 * Math.sin(16 * (h || 0));
        n.fillStyle = a.vay, n.beginPath(), n.moveTo(.38 * -l, 0), n.lineTo(.62 * -l, -u * (.55 + d)), n.lineTo(.56 * -l, 0), n.lineTo(.62 * -l, u * (.55 - d)), n.closePath(), n.fill(), n.beginPath(), n.moveTo(.12 * -l, .4 * -u), n.lineTo(.05 * l, .85 * -u), n.lineTo(.16 * l, .38 * -u), n.closePath(), n.fill(), n.fillStyle = a.than, n.beginPath(), n.ellipse(0, 0, .45 * l, .5 * u, 0, 0, e), n.fill(), n.fillStyle = a.bung, n.beginPath(), n.ellipse(.04 * l, .18 * u, .32 * l, .22 * u, 0, 0, e), n.fill(), n.shadowBlur = 0, n.fillStyle = "#10181c", n.fillRect(Math.round(.28 * l), Math.round(.14 * -u), Math.max(1, Math.round(1.4 * c)), Math.max(1, Math.round(1.4 * c))), a.rau && (n.strokeStyle = a.vay, n.lineWidth = Math.max(1, .6 * c), n.beginPath(), n.moveTo(.42 * l, 0), n.lineTo(.62 * l, .5 * u), n.moveTo(.42 * l, .1 * u), n.lineTo(.6 * l, .75 * u), n.stroke()), a.nanh && (n.fillStyle = "#f4efe2", n.fillRect(.38 * l, .05 * u, 1.5 * c, 2.5 * c)), a.giao && (n.strokeStyle = "#ffd27a", n.lineWidth = Math.max(1, .6 * c), n.beginPath(), n.moveTo(.3 * l, .4 * -u), n.lineTo(.42 * l, .85 * -u), n.stroke());
    } n.restore(); }(n, a, t, o, c, i, h); }
    a.veCa = bn;
    var mn = ["Hức… rượu đâu rồi…", "Cá ơi… cắn câu lão đi…", "Hồi lão còn trẻ, cá to bằng cái thuyền…", "Hức."], Mn = ["Hức… giờ Ngọ mới mở hồ. Giờ này cá còn ngủ.", "Chưa tới giờ. Ngồi uống với lão một chén đã."], xn = ["Phao chìm hẳn mới giật. Nó rỉa là nó trêu ngươi đấy.", "Dây đỏ thì buông! Lão đứt chín chín sợi mới hiểu.", "Cá to ăn chỗ sâu… như rượu ngon nằm đáy hũ. Hức.", "Đổi mồi đi. Cá Hồ Tây kén ăn lắm.", "Thấy bóng lớn lướt dưới nước thì quăng tới đó."], _n = ["Côn… Côn tới rồi! Ném dây vào lưng nó mau!", "Cả hồ cùng kéo! Một mình lão thì chịu."], Ln = ["Tan hồ rồi. Mai lại tới, nhớ mang rượu."], Tn = ["Ơ! Bình rượu của lão! Đưa đây, lão đổi cho."], Nn = ["Hức… đúng vị. Cầm lấy, đừng kể ai.", "Rượu ngâm nước hồ mới ngon. Đa tạ!"];
    function Hn(n) { return n[Math.floor(Math.random() * n.length)]; }
    function Dn() { var n = r(), a = t(); if (!n || !a || n.id !== a.MAP || !n.props)
        return null; for (var e = 0; e < n.props.length; e++) {
        var o = n.props[e];
        if (o.id === a.NPC)
            return { x: 32 * o.tx + 16, y: 32 * (o.ty + 1), id: a.NPC };
    } return null; }
    function wn() { c.hop && (c.hop.remove(), c.hop = null), c.quayNL = null; }
    function An(n) { wn(); var a = b("div", "vc-hop"); a.style.setProperty("--vc-vay", A("vay")); var t = b("div", "vc-hop-khung"), e = b("div", "vc-hop-dau"); e.appendChild(b("b", "", n)); var o = b("button", "vc-hop-x", "×"); return o.type = "button", o.addEventListener("click", wn), e.appendChild(o), t.appendChild(e), a.appendChild(t), a.addEventListener("click", function (n) { n.target === a && wn(); }), document.body.appendChild(a), c.hop = a, t; }
    var On = { dan: "Đan dược", vk: "Binh khí" };
    function Sn(a, t) { var e = document.createElement("canvas"); if (e.width = e.height = t, a && a.icon && n.drawItemIcon)
        try {
            n.drawItemIcon(e.getContext("2d"), a.icon, 0, 0, t), n.sharpenItemIcon && n.sharpenItemIcon(e, a.icon);
        }
        catch (n) { } return e; }
    function Bn() { var a = t(), e = An("Lão Ngư Ông"); e.classList.add("vc-quay"); var i = n.Inventory, l = i ? i.count(a.NGU_LAN) : 0, u = e.querySelector(".vc-hop-dau"), r = b("span", "vc-quay-nl vc-gia"), d = r.appendChild(b("span", "", String(l))); r.title = "Ngư Lân đang có", u && u.insertBefore(r, u.querySelector(".vc-hop-x")); var v, g, k = o.laoLoi || function () { var a = t(), e = n.Inventory, c = h(), i = P(); return e && a.BINH_RUOU && e.count(a.BINH_RUOU) > 0 ? Hn(Tn) : o.tan && (!i || c >= i.het) ? Hn(Ln) : !i || c < i.mo || c >= i.het ? Hn(Mn) : o.conBao || o.con ? Hn(_n) : Hn(xn); }(); o.laoLoi = null, e.appendChild(b("p", "vc-lao", k)), v = k, (g = Dn()) && n.Chat && n.Chat.bubbleAt && n.Chat.bubbleAt("npc:" + t().NPC, v, g.x, g.y); var f = i && a.BINH_RUOU ? i.count(a.BINH_RUOU) : 0; if (f > 0) {
        var y = b("div", "vc-hang vc-hang-ruou"), C = n.ITEMS && n.ITEMS[a.BINH_RUOU];
        y.appendChild(Sn(C, 28)), y.appendChild(b("span", "vc-hang-ten", (C ? C.name : "Bình Rượu") + " ×" + f));
        var m = b("button", "vc-hang-tra", "Trả Lão");
        m.type = "button", m.addEventListener("click", function () { m.disabled = !0, x("vc.doi", { ma: "tra_ruou" }, function (n) { if (n && n.ok) {
            p("coin");
            var a = Dn();
            a && (s(a, "huc", "laoNgu"), o.laoUong = Date.now()), o.laoLoi = Hn(Nn), setTimeout(function () { c.hop && Bn(); }, 400);
        }
        else
            m.disabled = !1; }); }), y.appendChild(m), e.appendChild(y);
    } var M = n.Quest && n.Quest.flags || {}, _ = Date.now(), L = (a.QUAY_MUC || [{ id: "", ten: "Hàng" }]).map(function (n) { return { id: n.id, ten: n.ten, hang: a.QUAY.filter(function (t) { return !a.QUAY_MUC || t.muc === n.id; }) }; }).filter(function (n) { return n.hang.length; }); L.some(function (n) { return n.id === o.quayThe; }) || (o.quayThe = L[0] && L[0].id); var T = e.appendChild(b("div", "vc-quay-the")), N = e.appendChild(b("p", "vc-quay-ghi")), H = e.appendChild(b("div", "vc-quay-luoi")), D = []; function w(n) { d.textContent = String(n), D.forEach(function (a) { a.b.classList.toggle("vc-thieu", n < a.gia); }); } function A() { var t = L.filter(function (n) { return n.id === o.quayThe; })[0] || L[0]; if (t) {
        Array.prototype.forEach.call(T.children, function (n) { n.classList.toggle("vc-on", n.dataset.id === t.id); });
        var e = "";
        if ("phu" === t.id && a.QUAY_NHOM && a.QUAY_NHOM.phu_chien) {
            var h = t.hang.filter(function (n) { return "phu_chien" === n.nhom; }), u = h[0];
            u && (e = "Phù chiến (" + h.length + " loại) dùng chung: còn " + a.conTuan(M.vcDoi, u, _) + "/" + a.QUAY_NHOM.phu_chien.tuan + " lần tuần này");
        }
        N.textContent = e, N.classList.toggle("hidden", !e), D = [], H.textContent = "", t.hang.forEach(function (t) { H.appendChild(function (t) { var e = n.ITEMS && n.ITEMS[t.id], h = b("div", "vc-o"), l = h.appendChild(b("div", "vc-o-tren")), u = l.appendChild(b("span", "vc-o-ic")); u.appendChild(Sn(e, 32)), t.n > 1 && u.appendChild(b("i", "vc-o-n", "×" + t.n)), l.appendChild(b("span", "vc-o-ten", e ? e.name : t.id)); var r = a.CAN.filter(function (n) { return n.item === t.id; })[0], d = r && a.tenQuyetCan ? a.tenQuyetCan(r.id) : "", v = a.conTuan ? a.conTuan(M.vcDoi, t, _) : 1 / 0, g = t.mot && i && (i.count(t.id) > 0 || i.owns && i.owns(t.id, 1)), s = !g && v <= 0, f = ""; d ? f = "Tự phát: " + d : t.tuan > 0 ? f = "Còn " + v + "/" + t.tuan + " tuần" : t.nhom && a.QUAY_NHOM && a.QUAY_NHOM[t.nhom] ? f = "Chung trần " + a.QUAY_NHOM[t.nhom].ten : t.mot && (f = "Giữ một cái"), h.appendChild(b("small", "vc-o-phu" + (d ? " vc-o-quyet" : ""), f || " ")); var y = b("button", "vc-o-gia" + (g || s ? "" : " vc-gia"), g ? "Đã có" : s ? "Hết tuần" : String(t.gia)); return y.title = g || s ? "" : t.gia + " Ngư Lân", y.type = "button", y.disabled = !(!g && !s), g || s ? h.classList.add("vc-o-xong") : D.push({ b: y, gia: t.gia }), y.addEventListener("click", function () { x("vc.doi", { ma: t.ma }, function (e) { e && e.ok && (p("coin"), h.classList.remove("vc-o-mua"), h.offsetWidth, h.classList.add("vc-o-mua"), e.vcDoi && n.Quest && n.Quest.flags && (n.Quest.flags.vcDoi = e.vcDoi), (t.mot || a.tranTuan(t)) && setTimeout(function () { if (c.hop && c.quayNL) {
            var n = H.scrollTop;
            o.laoLoi = k, Bn();
            var a = c.hop && c.hop.querySelector(".vc-quay-luoi");
            a && (a.scrollTop = n);
        } }, 400)); }); }), h.appendChild(y), h; }(t)); }), H.scrollTop = 0, w(i ? i.count(a.NGU_LAN) : l);
    } } c.quayNL = w, L.forEach(function (n) { var a = b("button", "vc-quay-tab", On[n.id] || n.ten); a.type = "button", a.dataset.id = n.id, a.addEventListener("click", function () { o.quayThe !== n.id && (o.quayThe = n.id, p("ui", { gain: .5 }), A()); }), T.appendChild(a); }), A(), e.appendChild(b("p", "vc-hop-phu vc-quay-chan", "Mọi món đều khoá · trần tuần chốt Chủ Nhật 23:00")); var O = b("div", "vc-hop-nut"), S = b("button", "vc-hang-doi", "Cách câu"); S.type = "button", S.addEventListener("click", qn), O.appendChild(S); var B = b("button", "vc-hang-doi", "Bảng cân"); B.type = "button", B.addEventListener("click", Qn); var q = b("button", "vc-hang-doi", "Ngư Phổ"); q.type = "button", q.addEventListener("click", Jn), O.appendChild(B), O.appendChild(q), e.appendChild(O); }
    function qn() { var n = t(), a = An("Cách câu"); a.classList.add("vc-hd"); var e = b("ol", "vc-hd-ds"); [["Quăng", "Đứng sát mép nước. Giữ nút (Space), thả tay đúng vùng Nông · Giữa · Sâu."], ["Giật", "Phao chìm hẳn mới giật. Phao rung là cá đang rỉa."], ["Kéo", "Giữ nút để cuốn dây. Thả! thì buông · Nhả nhịp thì giữ rồi buông · Kéo! thì giữ chặt."], ["Đứt · Sổng", "Vòng đỏ là dây sắp đứt. Cá chạy hết sang vùng đỏ là sổng."], ["Cá to", "Quăng gần dấu nước. Chỗ sâu và mồi quý dễ ra cá lớn. Xem luật hồ hôm nay trên thanh đầu."], [n.CON_TEN, n.CON_GIO_CHU + " trồi ở khu " + n.KHU_CAU + ". Bấm Côn để gắn dây, cả hồ cùng kéo."], ["Cổ vật", "Từ " + n.CO_VAT_GIO[0] + "h đến " + n.CO_VAT_GIO[1] + "h, đáy hồ có thể lộ một cổ vật quý. Cả hồ mỗi ngày chỉ một món."], ["Ngư Lân", "Cá lên bờ cho Ngư Lân. Đem tới lão đổi đồ."]].forEach(function (n) { var a = b("li"); a.appendChild(b("b", "", n[0])), a.appendChild(b("span", "", n[1])), e.appendChild(a); }), a.appendChild(e), a.appendChild(b("p", "vc-hop-phu", n.TEN_HO + " mở " + (n.GIO_HO_DAI || n.GIO_HO_CHU + " mỗi ngày") + ".")); var o = b("div", "vc-hop-nut"), c = b("button", "vc-hang-doi", "Về quầy"); c.type = "button", c.addEventListener("click", Bn), o.appendChild(c), a.appendChild(o); }
    var Rn = [["hang", "Xếp hạng"], ["qua", "Quà thưởng"], ["hd", "Cẩm nang"]], Un = [["ngay", "Hôm nay"], ["tuan", "Tuần này"], ["truoc", "Tuần trước"]], Pn = [[1, 1, "Hạng 1"], [2, 2, "Hạng 2"], [3, 3, "Hạng 3"], [4, 6, "Hạng 4–6"], [7, 10, "Hạng 7–10"]], In = { giun: { nguon: "Có sẵn, dùng mãi", hop: ["pham"] }, ngoc_ha: { nguon: "Quầy Lão Ngư · quà ngày · bãi săn", hop: ["linh"] }, linh_nhi: { nguon: "Quầy Lão Ngư · quà ngày · Côn Bằng", hop: ["linh", "yeu"] }, van_khau: { nguon: "Rương Tế Đàn Yên Lãng Sơn", hop: ["linh", "yeu"], them: "ít vớt rác" }, huyet_tinh: { nguon: "Boss Huyết Xích", hop: ["yeu"], them: "Yêu Ngư mê mùi máu" }, long_huong: { nguon: "Giao xe Vận Tiêu Đỏ · Vàng", hop: ["yeu", "giao"], them: "dụ Giao Ngư" } }, jn = { nhu_tuyen: "dây sắp đứt tự hạ căng", dinh_thuy: "cá giãy tự ghìm lại" }, En = { linh_thach: "Linh Thạch" };
    function Kn(a) { return n.ITEMS && n.ITEMS[a] || null; }
    function Gn(n) { var a = Kn(n); return a ? a.name : En[n] || n; }
    function Vn(n) { var a = t(); return a.LUAT_THEO_ID[o.luat] || (a.luatKy && a.kyTai ? a.luatKy(a.kyTai(n).id) : null); }
    function Fn(a) { var t = n.DanhHieu, e = t && t.def ? t.def(a) : null, o = b("span", "vc-bc-dh", e ? e.ten : a); return e && (o.style.setProperty("--dh-sang", e.sang), o.style.setProperty("--dh-nen", e.nen), o.style.setProperty("--dh-toi", e.toi), o.style.setProperty("--dh-chu", e.mauChu && e.mauChu[0] || "#fff"), o.style.setProperty("--dh-quang", e.quang || e.sang)), o; }
    function Qn(a) { var e = t(); if (e) {
        var i = An("Bảng Cân"), l = c.hop;
        i.classList.add("vc-bc"), "string" == typeof a && (o.bcThe = a), o.bcThe || (o.bcThe = "hang");
        var u = h(), r = i.appendChild(b("div", "vc-bc-hero")), d = Vn(u), v = H("vc-bc-o-luat", d ? d.icon : "🌊", "Luật hôm nay");
        v.b.textContent = d ? d.ten : "—", v.i.textContent = d ? d.cau : "";
        var g = H("vc-bc-o-con", O("con"), e.CON_TEN), s = H("vc-bc-o-chot", O("vay"), "Chốt tuần"), k = o.bang && o.bang.chot || e.chotTuanKeTiep(u);
        D();
        var f = setInterval(function () { D() || clearInterval(f); }, 1e3), M = i.appendChild(b("div", "vc-quay-the vc-bc-the")), _ = i.appendChild(b("div", "vc-bc-than")), L = i.appendChild(b("div", "vc-bc-tip hidden")), T = o.bang || null, N = !1;
        Rn.forEach(function (n) { var a = b("button", "vc-quay-tab", n[1]); a.type = "button", a.dataset.id = n[0], a.addEventListener("click", function () { o.bcThe !== n[0] && (p("ui", { gain: .5 }), w(n[0])); }), M.appendChild(a); }), _.addEventListener("scroll", A, { passive: !0 }), i.addEventListener("click", function (n) { L.contains(n.target) || A(); }), w(o.bcThe), x("vc.bang", null, function (n) { N = !0, n && n.ok && (T = n, o.bang = n, n.chot && (k = n.chot)), c.hop === l && "hang" === o.bcThe && _.__veHang && _.__veHang(); });
    } function H(n, a, t) { var e = r.appendChild(b("div", "vc-bc-o " + n)), o = e.appendChild(b("span", "vc-bc-o-ic")); "string" == typeof a ? o.textContent = a : o.appendChild(a); var c = e.appendChild(b("span", "vc-bc-o-chu")); return c.appendChild(b("small", "", t)), { o: e, b: c.appendChild(b("b")), i: c.appendChild(b("i")) }; } function D() { if (c.hop !== l)
        return !1; var n = h(), a = function (n) { var a = t(), e = I(P(), n); if ((!e || n >= e.hetLuc) && a.kyTai) {
        var o = a.kyTai(a.nuaDemVN(n) + 864e5 + 1e3);
        e = a.conTai(o.dsCon, n);
    } return e; }(n); if (a) {
        var o = n >= a.luc && n < a.hetLuc;
        m(g.b, o ? "Đang trồi!" : e.gioDoc(a.luc)), m(g.i, o ? "còn " + y(a.hetLuc - n) + " · khu " + e.KHU_CAU : "còn " + y(a.luc - n)), g.o.classList.toggle("vc-bc-o-gap", o || a.luc - n < 6e5);
    } return n >= k && (k = e.chotTuanKeTiep(n)), m(s.b, "CN " + e.gioDoc(k)), m(s.i, "còn " + function (n) { var a = Math.max(0, Math.ceil(n / 6e4)), t = Math.floor(a / 60), e = Math.floor(t / 24); return e >= 1 ? e + " ngày " + t % 24 + " giờ" : t >= 1 ? t + " giờ " + a % 60 + " phút" : a + " phút"; }(k - n)), !0; } function w(t) { o.bcThe = t, Array.prototype.forEach.call(M.children, function (n) { n.classList.toggle("vc-on", n.dataset.id === t); }), A(), _.textContent = "", _.scrollTop = 0, "qua" === t ? function () { var t = a("vc-bc-k-top", O("vay"), "Top tuần", "chốt CN " + e.gioDoc(k)); if (Pn.forEach(function (a) { var c = e.THUONG_TUAN && e.THUONG_TUAN[a[0]] || [], i = t.appendChild(b("div", "vc-bc-bac")); i.dataset.h = String(a[0]), o.bcHang && o.bcHang >= a[0] && o.bcHang <= a[1] && i.classList.add("vc-bc-bac-minh"); var h = i.appendChild(b("div", "vc-bc-bac-ten")); h.appendChild(b("span", "vc-bc-huy", a[0] <= 3 ? String(a[0]) : "★")), h.appendChild(b("b", "", a[2])); var l = e.DANH_HIEU_TUAN && n.DanhHieu && n.DanhHieu.maVat ? n.DanhHieu.maVat(e.DANH_HIEU_TUAN) : ""; c.some(function (n) { return n.id === l; }) && h.appendChild(Fn(e.DANH_HIEU_TUAN)), B(i, c.map(function (n) { return { id: n.id, n: n.n, opt: n.mo ? { lop: "vc-bc-mon-mo", ghi: "Không khoá — bán được." } : null }; })); }), q(t, "Con nặng nhất tuần của mỗi người. Quà khoá, trừ Giáp Côn Bằng."), o.bcHang) {
        var c = t.querySelector(".vc-bc-bac-minh");
        o.bcHang = 0, c && setTimeout(function () { var n = _.getBoundingClientRect(), a = c.getBoundingClientRect(), t = _.scrollTop + (a.top - n.top) - Math.max(0, (n.height - a.height) / 2); _.scrollTo ? _.scrollTo({ top: t, behavior: "smooth" }) : _.scrollTop = t; }, 60);
    } var i = a("vc-bc-k-con", O("con"), e.CON_TEN, e.CON_GIO_CHU.replace(" và ", " · ") + " · khu " + e.KHU_CAU), h = function (n, a) { return n.appendChild(b("div", "vc-bc-tieu", a)); }; h(i, "Quà góp sức"); var l = i.appendChild(b("div", "vc-bc-gop")); [["Hạ", "vc_moi_ngoc_ha"], ["Trung", "vc_moi_linh_nhi"], ["Thượng", "vc_moi_linh_nhi"]].forEach(function (n, a) { var t = l.appendChild(b("div", "vc-bc-gop-o")); t.dataset.b = String(a + 1); for (var e = t.appendChild(b("span", "vc-bc-gop-sao")), o = 0; o <= a; o++)
        e.appendChild(b("i")); t.appendChild(b("b", "", n[0])); var c = t.appendChild(b("div", "vc-bc-mon-ds vc-bc-mon-nho")); c.appendChild(S("ngu_lan", 1, { khongTen: !0 })), c.appendChild(S(n[1], 1, { khongTen: !0 })); }), q(i, "Kéo bền tay, bậc càng cao quà càng nhiều. Côn lặn: người gắn dây vẫn có ít Ngư Lân."), h(i, e.CON_BAO_VAT_TEN), B(i, [{ id: "vc_vay_con_bang", n: 1 }, { id: "vc_rau_con_bang", n: 1 }, { id: "yeu_dan_cap_5", n: 1 }], { lop: "vc-bc-mon-bv", ghi: "Kéo Côn lên bờ thì rơi cho người góp sức." }).classList.add("vc-bc-bv"), q(i, "Côn lên bờ: từng chiếc bốc thăm riêng theo góp sức — một người có thể trúng nhiều chiếc. Không khoá."), h(i, "Rèn giáp"); var u = i.appendChild(b("div", "vc-bc-ren")); u.appendChild(S("vc_vay_con_bang", 10, { khongTen: !0, n: "×10" })), u.appendChild(b("span", "vc-bc-ren-dau", "+")), u.appendChild(S("vc_rau_con_bang", 2, { khongTen: !0, n: "×2" })), u.appendChild(b("span", "vc-bc-ren-dau vc-bc-ren-mui", "→")), u.appendChild(S("con_bang_giap", 1, { lop: "vc-bc-mon-mo", ghi: "Rèn ở Thợ Rèn. Không khoá." })), u.appendChild(b("small", "vc-bc-ren-ghi", "Thợ Rèn")), q(i, "Côn phun " + e.CON_DON_TEN + " lên bờ — đứng xem cũng trúng.", "vc-bc-canh"); var r = a("vc-bc-k-covat", "🏺", e.CO_VAT_TEN, e.CO_VAT_GIO[0] + "h–" + e.CO_VAT_GIO[1] + "h"); B(r, ["truc_co_dan", "tay_linh_can_dan", "dong_hoang_chung", "bich_linh_ho", "huyen_bang_kinh"].map(function (n) { return { id: n, n: 1 }; }), { lop: "vc-bc-mon-cv", ghi: "Một trong năm cổ vật đáy hồ." }), q(r, "Cả hồ mỗi ngày chỉ một món. Cá kéo lên ở khu câu có thể lôi theo. Vào túi khoá."); var d = n.Quest && n.Quest.flags || {}, v = e.CA.filter(function (n) { return e.phoCo(d, n.id); }).length, p = a("vc-bc-k-pho", O("ca"), "Ngư Phổ", v + "/" + e.CA.length), g = p.appendChild(b("div", "vc-bc-pho")); ["pham", "linh", "yeu", "giao", "la"].forEach(function (n) { var a = e.CA.filter(function (a) { return a.bac === n; }), t = a.filter(function (n) { return e.phoCo(d, n.id); }).length, o = g.appendChild(b("div", "vc-bc-pho-o" + (t >= a.length ? " vc-xong" : ""))); o.style.setProperty("--mau", e.BAC[n].mau), o.appendChild(b("span", "vc-bc-pho-ten", e.BAC[n].ten)).style.color = e.BAC[n].mau, o.appendChild(b("span", "vc-bc-pho-vach")).appendChild(b("i")).style.width = Math.round(100 * t / Math.max(1, a.length)) + "%", o.appendChild(b("span", "vc-bc-pho-so", t + "/" + a.length)), o.appendChild(b("span", "vc-bc-pho-qua vc-gia", String(e.PHO_QUA && e.PHO_QUA[n] || 0))).title = "Đủ bậc: Ngư Lân"; }); var s = p.appendChild(b("div", "vc-bc-dh-dong")); s.appendChild(Fn(e.PHO_DANH_HIEU)), s.appendChild(b("span", "", "Câu đủ mọi loài trong phổ.")); var f = p.appendChild(b("div", "vc-bc-dh-dong")); f.appendChild(Fn(e.CON_BANG_DANH_HIEU)), f.appendChild(b("span", "", e.CON_BANG_LOI)); var y = a("vc-bc-k-ngay", O("ngoc_ha"), "Mỗi ngày"); B(y, (e.QUA_NGAY || []).map(function (n) { return { id: n.id, n: n.n }; }), { ghi: "Quà lần đầu vào hồ mỗi ngày." }).appendChild(S(e.BINH_RUOU, 1, { ghi: "Vớt được thì trả Lão Ngư lấy Ngư Lân." })), q(y, "Lần đầu vào hồ mỗi ngày nhận mồi. Bình Rượu vớt được: trả Lão Ngư lấy Ngư Lân."); }() : "hd" === t ? function () { var t = a("vc-bc-k-buoc", O("quang"), "Câu thế nào").appendChild(b("ol", "vc-bc-buoc")); [["quang", "Quăng", "Đứng sát mép nước, giữ nút (Space), thả đúng vùng Nông · Giữa · Sâu."], ["giat", "Giật", "Phao chìm hẳn mới giật. Phao rung là cá đang rỉa."], ["guong", "Kéo", "Thả! thì buông · Nhả nhịp thì giữ rồi buông · Kéo! thì giữ chặt."], ["phao", "Giữ dây", "Thanh Căng đỏ là sắp đứt. Cá chạy hết sang vùng đỏ là sổng."]].forEach(function (n) { var a = t.appendChild(b("li")); a.appendChild(O(n[0])); var e = a.appendChild(b("div")); e.appendChild(b("b", "", n[1])), e.appendChild(b("span", "", n[2])); }); var o = a("vc-bc-k-bac", O("ca"), "Bậc cá · dấu nước"), c = o.appendChild(b("div", "vc-bc-bacca")); ["pham", "linh", "yeu", "giao", "la"].forEach(function (n) { var a = e.BAC[n], t = c.appendChild(b("div", "vc-bc-bacca-o")); t.style.setProperty("--mau", a.mau), t.appendChild(b("span", "vc-bc-sao")).textContent = a.sao ? new Array(a.sao + 1).join("★") : "◆", t.appendChild(b("b", "", a.ten)), t.appendChild(b("span", "", e.DAU[n] ? e.DAU[n].ten : "Vớt được đồ lạ")); }), q(o, "Quăng gần dấu nước dễ gặp bậc ấy. Chỗ sâu, mồi quý ra cá lớn. Bậc càng cao càng nhiều Ngư Lân."); var i = a("vc-bc-k-moi", O("linh_nhi"), "Mồi").appendChild(b("div", "vc-bc-moi")), l = n.Inventory; e.THU_TU_MOI.forEach(function (n) { var a = e.MOI[n], t = In[n] || { nguon: "", hop: [] }; if (a) {
        var o = i.appendChild(b("div", "vc-bc-moi-o" + (a.xin ? " vc-bc-xin" : "")));
        o.appendChild(b("span", "vc-bc-moi-ic")).appendChild(O(n));
        var c = o.appendChild(b("div", "vc-bc-moi-chu")), h = c.appendChild(b("div", "vc-bc-moi-dau"));
        h.appendChild(b("b", "", a.ten)), t.hop.forEach(function (n) { h.appendChild(b("span", "vc-bc-hop", e.BAC[n].ten.replace(" Ngư", ""))).style.setProperty("--mau", e.BAC[n].mau); }), c.appendChild(b("small", "", t.nguon + (t.them ? " · " + t.them : "")));
        var u = a.item ? l ? l.count(a.item) : 0 : -1;
        o.appendChild(b("span", "vc-bc-moi-co" + (0 === u ? " vc-het" : ""), u < 0 ? "∞" : String(u)));
    } }); var u = a("vc-bc-k-can", O("quang"), "Cần câu"), r = u.appendChild(b("div", "vc-bc-cans")), d = e.canTot ? e.canTot(function (n) { return n && l ? l.count(n) : 0; }) : null; e.CAN.forEach(function (n) { var a = e.QUAY.filter(function (a) { return a.id === n.item; })[0], t = r.appendChild(b("div", "vc-bc-can-o" + (d && d.id === n.id ? " vc-on" : ""))); t.appendChild(b("span", "vc-bc-can-hinh")).style.background = "linear-gradient(90deg," + n.mau[0] + "," + n.mau[1] + ")"; var o = t.appendChild(b("div", "vc-bc-can-chu")), c = o.appendChild(b("div", "vc-bc-moi-dau")); c.appendChild(b("b", "", n.ten)), d && d.id === n.id && c.appendChild(b("span", "vc-bc-hop vc-bc-dang", "Đang dùng")), o.appendChild(b("small", "", n.quyet.length ? n.quyet.map(function (n) { var a = e.QUYET_THEO_ID[n]; return (a ? a.ten.replace(/ Quyết$/, "") : n) + ": " + (jn[n] || ""); }).join(" · ") : "Ai cũng có. Không pháp quyết.")), t.appendChild(b("span", "vc-bc-can-gia" + (a ? " vc-gia" : ""), a ? String(a.gia) : "Sẵn")); }), q(u, "Cần tốt dây dài, chịu căng hơn. Pháp quyết tự phát khi đang giữ nút."); var v = Vn(h()), p = a("vc-bc-k-luat", v ? v.icon : "🌊", "Luật hồ", "đổi mỗi ngày").appendChild(b("div", "vc-bc-luat")); e.LUAT.forEach(function (n) { var a = p.appendChild(b("div", "vc-bc-luat-o" + (v && v.id === n.id ? " vc-on" : ""))); a.appendChild(b("span", "vc-bc-luat-ic", n.icon)); var t = a.appendChild(b("div")); t.appendChild(b("b", "", n.ten)), t.appendChild(b("small", "", n.cau)), v && v.id === n.id && a.appendChild(b("span", "vc-bc-nay", "Hôm nay")); }); var g = a("vc-bc-k-khu", O("phao"), "Khu · giờ").appendChild(b("ul", "vc-bc-khu")); [e.TEN_HO + " mở " + (e.GIO_HO_DAI || e.GIO_HO_CHU) + " · từ Luyện Khí Tầng 7.", "Khu " + e.KHU_CAU + ": hồ câu, không quái, không giới hạn người. " + e.CON_TEN + " chỉ trồi ở đây.", "Khu " + (e.KHU_CAU + 1) + "–" + (e.KHU_CAU + e.SO_KHU_SAN) + ": bãi săn thủy quái, rơi mồi. Không câu được.", "Mỗi ngày câu có giới hạn số cá — đủ thì mai quay lại.", "Vật lạ cũng ghi vào Ngư Phổ. Túi Thủng mở ra mồi."].forEach(function (n) { g.appendChild(b("li", "", n)); }); }() : function () { o.bcXem || (o.bcXem = "tuan"); var n = _.appendChild(b("div", "vc-bc-xem")), a = _.appendChild(b("div", "vc-bc-hang")); function t() { n.textContent = "", "truoc" !== o.bcXem || T && T.truoc && T.truoc.length || (o.bcXem = "tuan"), Un.forEach(function (a) { if ("truoc" !== a[0] || T && T.truoc && T.truoc.length) {
        var e = n.appendChild(b("button", a[0] === o.bcXem ? "vc-on" : "", a[1]));
        e.type = "button", e.addEventListener("click", function () { o.bcXem !== a[0] && (o.bcXem = a[0], p("ui", { gain: .4 }), t(), c()); });
    } }); } function c() { if (a.textContent = "", T) {
        var n = T[o.bcXem] || [];
        if (!n.length) {
            var t = a.appendChild(b("div", "vc-bc-rong"));
            return t.appendChild(O("phao")), void t.appendChild(b("span", "", "ngay" === o.bcXem ? "Hôm nay chưa ai lên bảng. Con đầu tiên là của bạn!" : "Chưa có ai."));
        }
        var c = a.appendChild(b("div", "vc-bc-buc"));
        if ([1, 0, 2].forEach(function (a) { var t = n[a], o = c.appendChild(b("div", "vc-bc-cot" + (t && t.la ? " vc-la-minh" : ""))); if (o.dataset.h = String(a + 1), !t)
            return o.classList.add("vc-bc-cot-trong"), void o.appendChild(b("div", "vc-bc-de", String(a + 1))); o.appendChild(b("div", "vc-bc-cot-ca")).appendChild(function (n) { var a = b("canvas", "vc-bc-ca"); a.width = 84, a.height = 40; var t = e.CA_THEO_ID[n]; if (t)
            try {
                bn(a.getContext("2d"), t, 42, 22, Math.min(1.5, 72 / (1.2 * (t.dai || 22))), 0, 0);
            }
            catch (n) { } return a; }(t.ca)), o.appendChild(b("b", "vc-bc-cot-ten", t.ten)), o.appendChild(b("small", "vc-bc-cot-loai", R(t.ca))).style.color = U(t.ca); var i = o.appendChild(b("span", "vc-bc-cot-can")); i.appendChild(b("b", "", C(t.can))), i.appendChild(document.createTextNode(" cân")), o.appendChild(b("div", "vc-bc-de", String(a + 1))); }), n.length > 3) {
            var i = a.appendChild(b("ol", "vc-bc-ds"));
            n.slice(3).forEach(function (n, a) { var t = i.appendChild(b("li", n.la ? "vc-la-minh" : "")); t.appendChild(b("span", "vc-bc-so", String(a + 4))), t.appendChild(b("span", "vc-bc-ten", n.ten)), t.appendChild(b("span", "vc-bc-loai", R(n.ca))).style.color = U(n.ca), t.appendChild(b("span", "vc-bc-can", C(n.can))); });
        }
        if ("tuan" === o.bcXem && "hang" in T) {
            var h = a.appendChild(b("div", "vc-bc-minh")), l = 0 | T.hang;
            h.appendChild(b("span", "vc-bc-minh-chu", l ? "Bạn hạng " + l + " · " + C(T.can) + " cân" : "Bạn chưa có tên tuần này"));
            var u = h.appendChild(b("button", "vc-bc-lk", l && l <= e.TUAN_TOP ? "Quà của bạn ›" : "Top " + e.TUAN_TOP + " nhận quà ›"));
            u.type = "button", u.addEventListener("click", function () { o.bcHang = l && l <= e.TUAN_TOP ? l : 0, w("qua"); });
        }
    }
    else
        a.appendChild(b("p", "vc-bc-rong", N ? "Chưa tải được bảng — thử lại sau." : "Đang mở sổ…")); } t(), c(), _.__veHang = function () { t(), c(); }; }(); } function A() { L.classList.add("hidden"), L.__o = null; } function S(a, t, e) { e = e || {}; var o = Kn(a), c = b("button", "vc-bc-mon" + (e.lop ? " " + e.lop : "")); c.type = "button"; var h = o && n.Loot && n.Loot.gradeOf ? n.Loot.gradeOf(o) : null; h && c.style.setProperty("--mau", h.color); var l = c.appendChild(b("span", "vc-bc-mon-ic")); return l.appendChild(Sn(o, 32)), (t > 1 || e.n) && l.appendChild(b("i", "vc-bc-mon-n", e.n || function (n) { if ((n = Math.round(n)) < 1e3)
        return String(n); var a = n / 1e3; return (a % 1 ? a.toFixed(1).replace(".", ",") : String(a)) + "k"; }(t))), e.khongTen || c.appendChild(b("span", "vc-bc-mon-ten", e.ten || Gn(a))), c.title = Gn(a) + (t > 1 ? " ×" + C(t) : ""), c.addEventListener("click", function (o) { o.stopPropagation(), p("ui", { gain: .35 }), function (a, t, e, o) { if (L.__o !== a || L.classList.contains("hidden")) {
        var c = Kn(t);
        L.textContent = "";
        var h = L.appendChild(b("div", "vc-bc-tip-dau"));
        h.appendChild(Sn(c, 32));
        var l = h.appendChild(b("div")), u = l.appendChild(b("b", "", Gn(t) + (e > 1 ? " ×" + C(e) : ""))), r = c && n.Loot && n.Loot.gradeOf ? n.Loot.gradeOf(c) : null;
        r && (u.style.color = r.name), c && c.grade && l.appendChild(b("small", "", c.grade));
        var d = c && c.desc ? (String(c.desc).match(/^[\s\S]*?[.!?](?=\s|$)/) || [String(c.desc)])[0] : "";
        d && L.appendChild(b("p", "", d.length > 120 ? d.slice(0, 118) + "…" : d)), o && L.appendChild(b("p", "vc-bc-tip-ghi", o)), L.classList.remove("hidden"), L.__o = a;
        var v = i.getBoundingClientRect(), p = a.getBoundingClientRect(), g = L.offsetWidth, s = L.offsetHeight, k = Math.max(8, Math.min(v.width - g - 8, p.left - v.left + p.width / 2 - g / 2)), f = p.top - v.top - s - 6;
        f < 40 && (f = p.bottom - v.top + 6), L.style.left = k + "px", L.style.top = f + "px";
    }
    else
        A(); }(c, a, t, e.ghi); }), c; } function a(n, a, t, e) { var o = _.appendChild(b("section", "vc-bc-k " + (n || ""))), c = o.appendChild(b("div", "vc-bc-k-dau")); if (a) {
        var i = c.appendChild(b("span", "vc-bc-k-ic"));
        "string" == typeof a ? i.textContent = a : i.appendChild(a);
    } return c.appendChild(b("b", "", t)), e && c.appendChild(b("span", "vc-bc-tag", e)), o; } function B(n, a, t) { var e = n.appendChild(b("div", "vc-bc-mon-ds")); return a.forEach(function (n) { e.appendChild(S(n.id, n.n, Object.assign({}, t || {}, n.opt || {}))); }), e; } function q(n, a, t) { return n.appendChild(b("p", "vc-bc-ghi" + (t ? " " + t : ""), a)); } function R(n) { var a = e.CA_THEO_ID[n]; return a ? a.ten : n; } function U(n) { var a = e.CA_THEO_ID[n]; return (a && e.BAC[a.bac] || e.BAC.pham).mau; } }
    function Xn(n) { return Math.min(1.6, 84 / (1.2 * (n.dai || 22))); }
    function Jn() { var a = t(), e = n.Quest && n.Quest.flags || {}, o = An("Ngư Phổ · " + a.CA.filter(function (n) { return a.phoCo(e, n.id); }).length + "/" + a.CA.length), c = b("div", "vc-pho"); a.CA.forEach(function (n) { var t = b("div", "vc-pho-o"), o = b("canvas"); o.width = 96, o.height = 48; var i = o.getContext("2d"), h = a.phoCo(e, n.id); h ? bn(i, n, 48, 26, Xn(n), 0, 0) : (i.globalAlpha = .5, bn(i, { id: n.id, dai: n.dai, rua: n.rua, vat: n.vat, than: "#0b1a1f", vay: "#0b1a1f", bung: "#0b1a1f", bong: "#0b1a1f" }, 48, 26, Xn(n), 0, 0)), t.appendChild(o); var l = a.BAC[n.bac] || a.BAC.pham, u = b("b", "", h ? n.ten : "???"); u.style.color = l.mau, t.appendChild(u), t.appendChild(b("small", "", h ? C(a.pho(e)[n.id]) + " cân" : l.ten)), c.appendChild(t); }), o.appendChild(c), o.appendChild(b("p", "vc-hop-phu", "Đủ một bậc: Ngư Lân · Đủ phổ: Thẻ Ngư Tiên")); }
    function Yn(n) { var a = t(), e = An("Tan hồ"); e.appendChild(b("p", "vc-hop-phu", (0 | n.ca) + " con · Ngư Lân " + (0 | n.nl) + "/" + (0 | n.tran))); var o = b("ol", "vc-top"); (n.top || []).forEach(function (n) { var t = a.CA_THEO_ID[n.ca]; o.appendChild(b("li", "", n.ten + " — " + (t ? t.ten : n.ca) + " " + C(n.can) + " cân")); }), e.appendChild(o), e.appendChild(b("p", "vc-hop-phu", a.TEN_HO + " mở " + (a.GIO_HO_DAI || a.GIO_HO_CHU + " mỗi ngày") + " · " + a.CON_TEN + " " + a.CON_GIO_CHU + ".")); }
    a.interact = function (n) { return !(!n || !t() || (n.id === Wn ? (Qn(), 0) : n.id !== t().NPC || (Bn(), 0))); };
    var Wn = "vc_bang_top", $n = 45e3, zn = 5;
    function Zn(n, a) { return (n = String(n || "")).length > a ? n.slice(0, a - 1) + "…" : n; }
    a.BANG_ID = Wn, a.veBangTop = function (a, t, e, c) { var i = n.Pixel; if (!i)
        return e - 80; var h = "#2b1a12", l = i.MAP_FONT, u = t - 48, r = e - 74; i.ellipse(a, t, e - 1, 50, 5, "rgba(0,0,0,0.32)", null); for (var d = -1; d <= 1; d += 2) {
        var v = t + 42 * d - 3;
        i.blk(a, v, e - 74, 6, 74, "#6e4527", h), i.r(a, v + 1, e - 72, 2, 70, "#a46a3c"), i.blk(a, v - 2, e - 6, 10, 6, "#8d969c", h), i.r(a, v - 1, e - 5, 8, 1, "#b9c1c6");
    } i.blk(a, u, r, 96, 60, "#7d4e2b", h), i.r(a, u + 1, r + 1, 94, 1, "#a46a3c"), i.r(a, u + 3, r + 3, 90, 54, "#ecdcb2"), i.r(a, u + 3, r + 3, 90, 1, "#f8eccb"), i.r(a, u + 3, r + 60 - 4, 90, 1, "#c4a873"), i.blk(a, t - 54, r - 7, 108, 7, "#2f6f68", h), i.r(a, t - 52, r - 6, 104, 1, "#4f958a"); for (var p = t - 50; p < t + 50; p += 6)
        i.r(a, p, r - 4, 1, 3, "#24564f"); i.r(a, t - 56, r - 2, 4, 2, "#f2c14e"), i.r(a, t + 52, r - 2, 4, 2, "#f2c14e"); var g = t - 32, s = r - 21; i.blk(a, g, s, 64, 14, "#7a2a1c", h), i.r(a, g + 2, s + 2, 60, 10, "#a8392a"), i.r(a, g + 2, s + 2, 60, 1, "#c95a44"), i.text(a, t, s + 10, "TOP CÂU CÁ", "#ffe08a", i.MAP_OUTLINE, "600 8px " + l, "center"); var k = o.bang, f = Math.floor((c || 0) / 7) % 2, y = !(!k || 1 !== f), b = k ? y ? k.tuan : k.ngay : null; i.text(a, t, r + 11, y ? "Tuần này" : "Hôm nay", "#7a2a1c", null, "600 7px " + l, "center"), i.r(a, t - 4, r + 13, 2, 1, y ? "#c4a873" : "#a8392a"), i.r(a, t + 2, r + 13, 2, 1, y ? "#a8392a" : "#c4a873"); var m = ["#f2c14e", "#d9dde3", "#d08a4a"]; if (b && b.length)
        for (var M = 0; M < Math.min(zn, b.length); M++) {
            var x = b[M], _ = r + 16 + 8 * M;
            M < 3 ? (i.blk(a, u + 6, _ + 1, 5, 5, m[M], "#5a3a14"), Math.sin(2.4 * (c || 0) - M) > .7 && i.r(a, u + 7, _ + 2, 1, 1, "#ffffff")) : i.text(a, u + 9, _ + 6, String(M + 1), "#8a6a44", null, "400 7px " + l, "center");
            var L = x.la ? "#1f6a5c" : 0 === M ? "#7a2a1c" : "#3a2616";
            i.text(a, u + 15, _ + 6, Zn(x.ten, 11), L, null, (0 === M || x.la ? "600 " : "400 ") + "7px " + l, "left"), i.text(a, u + 96 - 6, _ + 6, C(x.can), "#5a3a14", null, "400 7px " + l, "right"), M < zn - 1 && M < b.length - 1 && i.r(a, u + 13, _ + 8, 77, 1, "rgba(160,128,80,0.35)");
        }
    else
        i.text(a, t, r + 34, k ? "Chưa có ai câu được" : "Đang xem sổ…", "#8a6a44", null, "400 7px " + l, "center"); return s - 4; }, a.vao = function () { x("vc.vao", null, function (n) { n && n.ok && $(); }); }, a.chanCua = function (n) { var a = t(); return a && a.chanCua ? a.chanCua(n, h(), !!o.hoLuon) : null; }, a.ky = function () { return P(); }, a.moPho = function () { E(), Jn(); }, a.reset = function () { o.oHo = null, o.con = null, o.conBao = null, o.conKet = null, g() && g().reset(), o.theCa = null, o.theDem = null, o.nlCho = 0, $(), o.bay.length = 0, o.choLenh = !1, o.dangNhan = !1, o.nuoc = null; };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #479: ChienTruongUI, now, dangTrongTran, dangTrongCho
// ============================================================================
!function (t) {
    "use strict";
    var n = t.ChienTruong;
    if (n) {
        var a = t.ChienTruongUI = { open: !1, st: null }, e = {}, o = 0, i = !1, c = y(), r = "pntt.chienTruongToastMin", h = { suat: null, thuGon: !1, ve: 0, key: "", xinLuc: 0 };
        a.now = C, a.dangTrongTran = function () { return G(); }, a.dangTrongCho = function () { return M() === n.MAP_CHO; }, a.dangXem = function () { return G() && c.bong; }, a.an = function () { return G() && c.an && !c.bong; }, a.trangThai = function () { return c; }, a.chanLenh = function (n) { return !!G() && (n && t.VFX && t.VFX.spawnText && t.VFX.spawnText(n.x, n.y - 52, "Chiến Trường chỉ đánh thường", "#c9a45c"), !0); }, a.init = function () { if (!e.root && document.body) {
            var t, n, o = e.root = (t = "ct-root", n = document.createElement("div"), t && (n.id = t), n);
            o.innerHTML = '<aside id="ct-toast" class="dh-toast ct-toast hidden" aria-live="polite" aria-label="Vạn Hoang Chiến Trường"><button id="ct-toast-pill" class="dh-toast-pill hidden" type="button" aria-label="Mở thông báo Chiến Trường"><span class="dh-toast-icon" aria-hidden="true">⚔</span><b id="ct-toast-pill-clock">--:--</b></button><div id="ct-toast-card" class="dh-toast-card"><header class="dh-toast-head"><span class="dh-toast-icon" aria-hidden="true">⚔</span><div class="dh-toast-title"><strong id="ct-toast-label">Chốt sổ sau</strong><small id="ct-toast-sub">Vạn Hoang Chiến Trường</small></div><b id="ct-toast-clock">--:--</b><button id="ct-toast-min" class="dh-toast-min" type="button" aria-label="Thu gọn" title="Thu gọn">–</button></header><p id="ct-toast-msg" class="dh-toast-msg hidden"></p><div class="dh-toast-actions"><button id="ct-toast-act" class="dh-toast-btn main" type="button">Ghi Danh</button><button id="ct-toast-more" class="dh-toast-btn" type="button">Chi tiết</button></div></div></aside><div id="chientruong" class="overlay hidden" role="dialog" aria-modal="true" aria-labelledby="ct-title"><div class="scroll-panel narrow daihoi-panel"><header class="dh-head"><div><span class="sheet-kicker">SINH TỒN · BO THU DẦN</span><h2 id="ct-title">Vạn Hoang Chiến Trường</h2></div><strong id="ct-clock" class="dh-clock">--:--</strong></header><div id="ct-phase" class="dh-phase">Chưa mở sổ</div><div id="ct-info" class="dh-info"></div><button id="ct-act" class="btn-main" type="button">Ghi Danh</button><div class="ct-nut-doi"><button id="ct-hd-mo" class="btn-sub" type="button">Hướng Dẫn</button><button id="ct-bxh-mo" class="btn-sub" type="button">Xếp Hạng Kỳ Trước</button></div><button id="ct-close" class="btn-sub" type="button">Lui Bước</button></div></div><div id="ct-hud" class="hidden" aria-live="off"><div class="ct-hud-hang"><span id="ct-con" class="ct-chip"></span><span id="ct-mang" class="ct-chip"></span><span id="ct-hasat" class="ct-chip"></span></div><div id="ct-bo" class="ct-hud-bo"></div><div id="ct-buff" class="ct-buff"></div></div><div id="ct-xem" class="hidden"><div class="ct-xem-hd"><span class="ct-xem-tag">ĐANG XEM</span><span id="ct-xem-ten" class="ct-xem-ten"></span></div><div class="ct-xem-nut"><button id="ct-xem-truoc" type="button" aria-label="Người trước">◀</button><button id="ct-xem-sau" type="button" aria-label="Người sau">▶</button><button id="ct-xem-roi" type="button">Về Phòng Chờ</button></div></div><div id="ct-dem" class="hidden"></div><div id="ct-banner" class="hidden"><strong></strong><small></small></div><div id="ct-guc" class="hidden"><strong></strong><small></small></div><div id="ct-bao"></div><button id="ct-mo" class="hidden" type="button">Mở Rương</button><div id="ct-ketqua" class="overlay hidden" role="dialog" aria-modal="true" aria-labelledby="ct-kq-hang"><div class="scroll-panel narrow daihoi-panel"><header class="dh-head"><div><span class="sheet-kicker">KẾT QUẢ</span><h2 id="ct-kq-hang">Hạng 1</h2></div></header><div id="ct-kq-top" class="dh-info"></div><button id="ct-kq-dong" class="btn-main" type="button">Đóng</button></div></div><div id="ct-bxh" class="overlay hidden" role="dialog" aria-modal="true" aria-labelledby="ct-bxh-title"><div class="scroll-panel narrow daihoi-panel"><header class="dh-head"><div><span id="ct-bxh-ky" class="sheet-kicker">KỲ GẦN NHẤT</span><h2 id="ct-bxh-title">Bảng Xếp Hạng</h2></div></header><div id="ct-bxh-ds" class="ct-bxh-ds"></div><button id="ct-bxh-dong" class="btn-main" type="button">Đóng</button></div></div>', document.body.appendChild(o), e.toast = T("#ct-toast"), e.toastCard = T("#ct-toast-card"), e.toastPill = T("#ct-toast-pill"), e.toastPillClock = T("#ct-toast-pill-clock"), e.toastSub = T("#ct-toast-sub"), e.toastLabel = T("#ct-toast-label"), e.toastClock = T("#ct-toast-clock"), e.toastMsg = T("#ct-toast-msg"), e.toastAct = T("#ct-toast-act"), e.panel = T("#chientruong"), e.phase = T("#ct-phase"), e.clock = T("#ct-clock"), e.info = T("#ct-info"), e.act = T("#ct-act"), e.hud = T("#ct-hud"), e.con = T("#ct-con"), e.mang = T("#ct-mang"), e.hasat = T("#ct-hasat"), e.bo = T("#ct-bo"), e.buff = T("#ct-buff"), e.xem = T("#ct-xem"), e.xemTen = T("#ct-xem-ten"), e.dem = T("#ct-dem"), e.banner = T("#ct-banner"), e.guc = T("#ct-guc"), e.bao = T("#ct-bao"), e.mo = T("#ct-mo"), e.kq = T("#ct-ketqua"), e.bxh = T("#ct-bxh"), e.bxhKy = T("#ct-bxh-ky"), e.bxhDs = T("#ct-bxh-ds"), T("#ct-toast-min").addEventListener("click", function () { K(!0); }), e.toastPill.addEventListener("click", function () { K(!1); }), T("#ct-toast-more").addEventListener("click", function () { a.show(); }), e.toastAct.addEventListener("click", function () { R(e.toastAct.dataset.act); }), e.act.addEventListener("click", function () { R(e.act.dataset.act); }), T("#ct-close").addEventListener("click", function () { a.hide(); }), e.panel.addEventListener("click", function (t) { t.target === e.panel && a.hide(); }), T("#ct-kq-dong").addEventListener("click", function () { e.kq.classList.add("hidden"); }), e.hdMo = T("#ct-hd-mo"), e.hdMo.addEventListener("click", function () { a.moHuongDan(); }), T("#ct-bxh-mo").addEventListener("click", function () { a.moBxh(); }), T("#ct-bxh-dong").addEventListener("click", function () { a.dongBxh(); }), e.bxh.addEventListener("click", function (t) { t.target === e.bxh && a.dongBxh(); }), T("#ct-xem-truoc").addEventListener("click", function () { w("theoDoi", { huong: -1 }); }), T("#ct-xem-sau").addEventListener("click", function () { w("theoDoi", { huong: 1 }); }), T("#ct-xem-roi").addEventListener("click", function () { w("roi"); }), e.mo.addEventListener("click", function () { a.moRuongGan(); }), ["pointerdown", "mousedown", "touchstart"].forEach(function (t) { [e.xem, e.mo].forEach(function (n) { n.addEventListener(t, function (t) { t.stopPropagation(); }, { passive: !0 }); }); }), window.addEventListener("resize", function () { h.key = "", a.updateToast(); });
        } }, a.moHuongDan = function () { var n = t.ChienTruongHuongDan; return !(!n || G()) && n.chieu(M()); }, a.show = function () { e.panel && (a.open = !0, e.panel.classList.remove("hidden"), e.toast && e.toast.classList.add("hidden"), w("xem"), V()); }, a.hide = function () { e.panel && (a.open = !1, e.panel.classList.add("hidden"), h.key = "", a.updateToast()); }, a.toggle = function () { a.open ? a.hide() : a.show(); }, a.nhan = function (r) { var d, s, u, g, b; if (r && e.root)
            switch (r.serverNow && function (t) { if (t > 0) {
                var n = t - Date.now();
                if (!i || Math.abs(n - o) > 4e3)
                    return o = n, void (i = !0);
                o += .2 * (n - o);
            } }(r.serverNow), r.act) {
                case "st":
                    a.st = r, h.key = "", r.lich && r.lich.id === h.suat && (h.xinLuc = 0), V(), a.updateToast();
                    break;
                case "tha":
                    !function (n) { var a = S(), e = c.mapTruoc; if ((c = y()).mapTruoc = e, c.tha = n, c.khoaDen = n.khoaMs > 0 ? (n.serverNow || C()) + n.khoaMs : 0, a && (c.hpMaxGoc = a.hpMax), O(), n.khoaMs > 0) {
                        var o = function () { if (G()) {
                            A("Xuống Vạn Hoang!", "Bảng " + (n.tenBang || "") + " · " + n.n + " người"), H("ct_drop");
                            var a = t.ChienTruongArt, e = S();
                            e && a && a.ct && a.ct.hieuUng && a.ct.hieuUng("roi", e.x, e.y);
                        } };
                        t.HoatCanh && t.HoatCanh.sauKhi ? t.HoatCanh.sauKhi(o) : o();
                    } }(r);
                    break;
                case "bo":
                    c.bo = { t0: r.t0, r0: r.r0, tam: r.tam, ds: r.ds || [] };
                    break;
                case "nhip":
                    !function (t) { !t.ngoai || c.nhip && c.nhip.ngoai ? t.ngoai && "LOAI" !== t.trangThai && H("ct_zone_out") : H("ct_zone_warn", .7), c.nhip = t, _(t.hpMax), "LOAI" !== t.trangThai || c.bong || c.loai || (c.loai = { hang: 0 }); }(r);
                    break;
                case "vat":
                    !function (t) { var n, a, e = t.them || {}, o = t.bo || {}; for (n = 0; e.b && n < e.b.length; n++)
                        a = e.b[n], c.bui[a[0]] = { id: a[0], x: a[1], y: a[2], bien: a[0] % 3 }; for (n = 0; e.r && n < e.r.length; n++)
                        a = e.r[n], c.ruong[a[0]] = { id: a[0], x: a[1], y: a[2], vang: 1 === a[3], thao: 2 === a[3] }; for (n = 0; o.b && n < o.b.length; n++)
                        delete c.bui[o.b[n]]; for (n = 0; o.r && n < o.r.length; n++)
                        delete c.ruong[o.r[n]]; for (c.lay = Object.create(null), n = 0; t.lay && n < t.lay.length; n++)
                        c.lay[t.lay[n]] = 1; }(r);
                    break;
                case "an":
                    !!r.on != !!c.an && H(r.on ? "bush_in" : "bush_out"), c.an = !!r.on, r.on || "danh" !== r.ly || A("Lộ thân!", "");
                    break;
                case "mo":
                    c.mo = { id: r.id, bd: Date.now(), ms: r.ms }, H("chest_open");
                    break;
                case "moXong":
                    c.mo = null, r.thao && (H("buff_get"), A("+1 " + (r.thao.ten || "Vạn Hoang Huyết Lan"), "Nguyên liệu Định Cơ Đan · đã vào túi")), r.buff && H(r.buff.vang ? "buff_gold" : "buff_get"), r.buff && A("Nhận buff " + (r.buff.ten || "") + (r.buff.vang ? " (vàng)" : ""), (g = r.buff, b = Math.round(100 * (g.pct || 0)), "hoi" === g.k ? "+" + b + "% Khí Huyết mỗi giây · " + g.giay + " giây" : "giap" === g.k ? "Hộ thuẫn " + b + "% Khí Huyết · " + g.giay + " giây" : "+" + b + "% · " + g.giay + " giây"));
                    break;
                case "moHuy":
                    c.mo = null, r.why && (N(r.why, "warn"), H("deny"));
                    break;
                case "buff":
                    !function (t) { c.buff = (t.ds || []).map(function (t) { return { k: t.k, tang: t.tang, pct: t.pct, den: Date.now() + 1e3 * t.con }; }), _(t.hpMax); }(r);
                    break;
                case "guc":
                    c.guc = { den: r.den || C() + (r.cho || 0), mang: r.mang };
                    break;
                case "hoiSinh":
                    c.guc = null, H("revive"), A("Hồi sinh!", "Còn " + r.mang + " mạng · khiên 3 giây"), s = S(), u = t.ChienTruongArt, s && u && u.ct && u.ct.hieuUng && u.ct.hieuUng("hoi", s.x, s.y);
                    break;
                case "loai":
                    c.guc = null, c.loai = r, H("ct_elim"), A("BỊ LOẠI · hạng " + r.hang + "/" + r.soNguoi, r.haSat + " hạ sát");
                    break;
                case "bong":
                    c.bong = !0, c.an = !1, c.guc = null, O();
                    break;
                case "xem":
                    !function (n) { c.xem = { id: n.id, ten: n.ten, x: n.x, y: n.y }; var a = S(); if (a && "number" == typeof n.x && "number" == typeof n.y) {
                        a.x = n.x, a.y = n.y;
                        var e = t.SceneWorld && t.SceneWorld.map;
                        t.Camera && t.Camera.snapTo && t.Renderer && e && t.Camera.snapTo(a.x, a.y, t.Renderer.w, t.Renderer.h, e.pxWidth, e.pxHeight);
                    } }(r);
                    break;
                case "haSat":
                    !function (n) { if (t.Progress && Number.isSafeInteger(n.stones) && n.stones >= 0 && (t.Progress.stones = n.stones, t.HUD && t.HUD.refreshBag && t.HUD.refreshBag()), n.lt > 0) {
                        var a = S();
                        a && t.VFX && t.VFX.spawnText && t.VFX.spawnText(a.x, a.y - 66, "+" + n.lt + " Linh Thạch", "#ffd36a"), N("Hạ " + (n.ten || "đối thủ") + " · +" + n.lt + " Linh Thạch", "good"), H("kill_me");
                    } }(r);
                    break;
                case "ketqua":
                    c.ketqua = r, function () { var t = c.ketqua; if (t && e.kq) {
                        D(T("#ct-kq-hang"), "Hạng " + t.hang + " / " + t.soNguoi + " · " + (t.tenBang || ""));
                        var a = T("#ct-kq-top");
                        a.innerHTML = "";
                        var o = document.createElement("div");
                        o.textContent = "Đạo hữu hạ " + t.haSat + " người" + (t.ltHaSat > 0 ? " · thưởng hạ sát " + t.ltHaSat + " Linh Thạch" : "") + ". Top " + n.HANG_CO_QUA + ":", a.appendChild(o), (t.top || []).forEach(function (t) { var n = document.createElement("div"); n.textContent = "#" + t.hang + " " + t.ten + " · " + t.haSat + " hạ sát", a.appendChild(n); }), e.kq.classList.remove("hidden");
                    } }(), H(r.hang >= 1 && r.hang <= n.HANG_CO_QUA ? "pvp_win" : "pvp_lose");
                    break;
                case "veCho":
                    c.bong = !1, c.guc = null, O();
                    break;
                case "bxh":
                    !function (t) { t && t.bang && (a.bxh = t, l.han = Date.now() + n.BXH_THE_MS, h.key = "", B() && P(), a.updateToast()); }(r);
                    break;
                case "banner":
                    G() && (A(r.text, r.phu), d = r.text, /^Vòng bo thứ/.test(d) ? H("ct_zone") : /^Vòng bo thu hẹp/.test(d) ? H("ct_zone_warn") : /rương vàng/.test(d) && H("buff_gold", .6));
                    break;
                case "bao": G() && (N(r.text, r.kieu), "warn" === r.kieu && H("ct_cannon", .8));
            } };
        var l = { han: 0 };
        a.bxh = null, a.moBxh = function () { e.bxh && (e.bxh.classList.remove("hidden"), P(), w("bxh", null, function (t) { t && !1 !== t.ok && t.bxh && t.bxh.bang && (a.bxh = t.bxh, B() && P()); })); }, a.dongBxh = function () { e.bxh && e.bxh.classList.add("hidden"); }, a.bxhModel = function (t, a) { return t && t.bang && a ? { id: "bxh:" + t.id, bxh: !0, sub: "Kỳ " + n.gioDoc(t.batDauLuc), label: "Có Xếp Hạng Mới", clock: "", fill: 0, urgent: !1, act: "bxh", btn: "Xem Xếp Hạng", why: "" } : null; };
        var d = { dang: "đang diễn ra", xong: "đã phân thắng bại", huy: "đã huỷ" }, s = 0;
        a.update = function (o) { if (e.root) {
            var i, r = M();
            r !== c.mapTruoc && (c.mapTruoc === n.MAP && r !== n.MAP && ((i = S()) && c.hpMaxGoc && i.hpMax !== c.hpMaxGoc && (i.hpMax = c.hpMaxGoc, i.hp > i.hpMax && (i.hp = i.hpMax)), c = y(), O(), [e.hud, e.xem, e.mo, e.guc, e.dem, e.banner].forEach(function (t) { t && t.classList.add("hidden"); }), e.bao && (e.bao.innerHTML = "")), c.mapTruoc = r, O(), h.key = "", r === n.MAP_CHO && w("xem"));
            var l, d = Date.now();
            d - s >= 100 && (s = d, function () { var t = G() && !!c.tha; if (e.hud.classList.toggle("hidden", !t), t) {
                var a = c.nhip, o = c.bong;
                D(e.con, "⚔ " + (a ? a.con : c.tha.n) + " / " + c.tha.n), e.mang.classList.toggle("hidden", o), e.hasat.classList.toggle("hidden", o);
                var i = a ? a.mang : c.tha.mang;
                D(e.mang, new Array(Math.max(0, i) + 1).join("♥") + new Array(Math.max(0, n.MANG - i) + 1).join("♡")), D(e.hasat, "Hạ " + (a ? a.haSat : 0));
                var r = I(), h = "";
                a && a.ngoai && !o ? h = "⚠ NGOÀI VÒNG BO · -" + Math.round(100 * (r ? r.sat : .01)) + "%/giây" : r && (h = "cho" === r.pha ? "Vòng bo đầu hiện sau " + L(r.toiGd) : "dung" === r.pha ? "Bo thu hẹp sau " + L(r.toiCo) : "co" === r.pha ? "Bo đang thu hẹp · còn " + L(r.toiHet) : null != r.toiGd ? "Vòng kế sau " + L(r.toiGd) : "Vòng cuối cùng", c.an && (h = "🌿 Đang ẩn · " + h)), D(e.bo, h), e.bo.classList.toggle("ngoai", !(!a || !a.ngoai || o));
                for (var l = "", d = 0; !o && d < c.buff.length; d++) {
                    var s = c.buff[d], u = Math.ceil((s.den - Date.now()) / 1e3);
                    if (!(u <= 0)) {
                        var g = n.BUFF[s.k];
                        l += '<span class="ct-bf ' + s.k + '">' + (g ? g.ten : s.k) + (s.tang > 1 ? " ×" + s.tang : "") + " " + s.pct + "% · " + u + "s</span>";
                    }
                }
                e.buff._h !== l && (e.buff._h = l, e.buff.innerHTML = l);
            } }(), u = c.khoaDen - C(), g = "", G() && !c.bong && c.khoaDen && u > -800 && (g = u > 0 ? String(Math.ceil(u / 1e3)) : "Chiến!"), e.dem.textContent !== g && (e.dem.textContent = g, e.dem.classList.toggle("hidden", !g), e.dem.classList.toggle("go", "Chiến!" === g), e.dem.classList.remove("pop"), e.dem.offsetWidth, g && e.dem.classList.add("pop"), "Chiến!" === g ? H("ct_go") : g && H("count_tick")), function () { var t = S(), n = "", a = ""; G() && !c.bong && t && t.downed && (c.guc ? (n = "TRỌNG THƯƠNG", a = "Hồi sinh sau " + Math.max(0, Math.ceil((c.guc.den - C()) / 1e3)) + " giây · còn " + c.guc.mang + " mạng") : c.loai && (n = "BỊ LOẠI", a = c.loai.hang ? "Hạng " + c.loai.hang + "/" + c.loai.soNguoi : "")); var o = n + "|" + a; e.guc._k !== o && (e.guc._k = o, e.guc.classList.toggle("hidden", !n), e.guc.querySelector("strong").textContent = n, e.guc.querySelector("small").textContent = a); }(), l = a.dangXem(), e.xem.classList.toggle("hidden", !l), l && D(e.xemTen, c.xem ? c.xem.ten : "…"), function () { var t = a.ruongGan(), n = !!t && !c.mo; e.mo.classList.toggle("hidden", !n), n && D(e.mo, t.thao ? "Hái Huyết Lan" : t.vang ? "Mở Rương Vàng" : "Mở Rương"); }(), a.open && V()), d - h.ve >= 250 && (h.ve = d, a.updateToast()), c.banner && d > c.banner.han && (c.banner = null, e.banner.classList.add("hidden")), a.dangXem() && function () { var n = S(); if (n && c.xem) {
                var a = t.Gateway && t.Gateway.remotes && t.Gateway.remotes[c.xem.id];
                a && "number" == typeof a.x && "number" == typeof a.y && (n.x = a.x, n.y = a.y);
            } }();
        } var u, g; }, a.ruongGan = function () { var t = S(); if (!t || !G() || c.bong || t.downed)
            return null; var a = null, e = n.RUONG_TAM_PX + 24, o = e * e; for (var i in c.ruong) {
            var r = c.ruong[i], h = r.x - t.x, l = r.y - t.y, d = h * h + l * l;
            d <= o && (a = r, o = d);
        } return a; }, a.moRuongGan = function () { var t = a.ruongGan(); return !(!t || c.mo || (w("moRuong", { id: t.id }), 0)); }, a.toastModel = function (t, a, e, o) { var i = t, c = a && a.lich && a.lich.id === i.id ? a : null, r = !(!c || !c.daGhi), h = "Kỳ " + n.gioDoc(i.batDauLuc), l = { id: i.id, sub: h, label: "", clock: "", fill: 0, urgent: !1, act: null, btn: "", why: "" }; function d(t, n, a) { var o = Math.max(0, t - e); l.clock = L(o), l.fill = n ? Math.max(0, Math.min(1, o / Math.max(1, t - n))) : 0, l.urgent = o <= a; } if (o === n.MAP)
            return null; var s = c && c.tenBang ? " · " + c.tenBang : ""; if (o === n.MAP_CHO) {
            l.act = "roi";
            var u = c && c.trangThai;
            return "LOAI" === u || "XONG" === u ? (l.label = "LOAI" === u ? "Đã bị loại" : "Đã xong kỳ này", l.sub = h + (c.hang ? " · hạng " + c.hang : ""), l.btn = "Về Làng") : "DANG_DAU" === i.giaiDoan && c && c.daTha ? (l.label = "Đang thả xuống", l.sub = h + s, l.btn = "Về Làng") : (d(i.batDauLuc, i.moPhongChoLuc, 15e3), l.label = "Vào đảo sau", l.sub = h + s, l.btn = "Rút Tên"), l;
        } if ("DANG_KY" === i.giaiDoan) {
            if (d(i.moPhongChoLuc, i.moDangKyLuc, 6e4), l.label = "Chốt sổ sau", l.sub = h + s, c && c.bang && c.huy && c.huy[c.bang])
                l.why = "Bảng này thiếu người nên huỷ.";
            else if (r && c.soNguoiBang && c.bang) {
                var g = c.soNguoiBang[c.bang] || 0;
                g < c.nguong && (l.why = "Bảng có " + g + "/" + c.nguong + " người cần để mở.");
            }
            return l.act = r ? null : "ghi_danh", l.btn = r ? "✓ Đã ghi danh" : "Ghi Danh", l;
        } return r && "PHONG_CHO" === i.giaiDoan ? (d(i.batDauLuc, i.moPhongChoLuc, 15e3), l.label = "Vào đảo sau", l.sub = h + s, l.btn = "Chờ thả xuống", l) : null; }, a.treXin = function (t, n, a) { var e = n - t.moDangKyLuc; return e >= 0 && e < 3e3 ? Math.floor(6e3 * a) : 0; }, a.updateToast = function () { if (e.toast) {
            var t, o = C(), i = n.lich(o), c = M(), d = c === n.MAP_CHO || c === n.MAP, s = k() && ((t = S()) && t.realmId && n.bangCua(t.realmId).bang || d) ? a.toastModel(i, a.st, o, c) : null;
            !s && k() && c !== n.MAP && (s = a.bxhModel(a.bxh, Date.now() < l.han)), s && h.suat !== s.id && (h.suat = s.id, h.thuGon = function (t) { try {
                return window.localStorage.getItem(r) === t;
            }
            catch (t) {
                return !1;
            } }(s.id), h.key = "", h.xinLuc = s.bxh ? 0 : Date.now() + a.treXin(i, o, Math.random())), !h.xinLuc || Date.now() < h.xinLuc || (h.xinLuc = 0, w("xem"));
            var u = !!s && !a.open;
            if (e.toast.classList.toggle("hidden", !u), u) {
                var g = [s.sub, s.label, s.clock, s.btn, s.act, s.why, h.thuGon, s.urgent].join("|");
                g !== h.key && (h.key = g, e.toast.classList.toggle("min", h.thuGon), e.toast.classList.toggle("urgent", s.urgent), e.toastCard.classList.toggle("hidden", h.thuGon), e.toastPill.classList.toggle("hidden", !h.thuGon), D(e.toastPillClock, s.clock || "Chiến Trường"), D(e.toastSub, s.sub), D(e.toastLabel, s.label), D(e.toastClock, s.clock), D(e.toastMsg, s.why), e.toastMsg.classList.toggle("hidden", !s.why), e.toastAct.dataset.act = s.act || "", e.toastAct.textContent = s.btn, e.toastAct.disabled = !s.act, e.toastAct.classList.toggle("main", !!s.act), e.toastAct.classList.toggle("done", !s.act), function () { var t = e.toast, n = document.getElementById("hud-right"), a = n && n.getBoundingClientRect(), o = window.innerWidth; if (!a || !a.width)
                    return t.style.top = "12px", void (t.style.right = "12px"); var i = document.getElementById("party-hud"), c = i && !i.classList.contains("hidden") && i.getBoundingClientRect(); c && c.width && c.top < a.bottom && c.right <= a.left + 1 && (a = { left: c.left, top: a.top, right: a.right, bottom: a.bottom, width: a.width }); var r, h, l = t.getBoundingClientRect().width || 196; a.left - 8 - l >= 8 ? (r = Math.round(a.top), h = Math.round(o - a.left + 8)) : (r = Math.round(a.bottom + 6), h = Math.round(o - a.right)); var d = 0; ["dh-toast", "tmc-toast"].forEach(function (t) { var n = document.getElementById(t); if (n && !n.classList.contains("hidden")) {
                    var a = n.getBoundingClientRect();
                    a.width && (d = Math.max(d, a.bottom + 6));
                } }), d && (r = Math.max(r, Math.round(d))), t.style.top = r + "px", t.style.right = h + "px"; }());
            }
        } };
        var u = { GHI_DANH: "Đã ghi danh", CHO: "Đang ở Phòng Chờ", DANG_DAU: "Đang trong trận", LOAI: "Đã bị loại", XONG: "Đã xong kỳ này", HUY: "Bảng đã huỷ" }, g = { CHUA_MO: "Chưa mở sổ", DANG_KY: "Đang nhận ghi danh", PHONG_CHO: "Sắp thả xuống", DANG_DAU: "Đang diễn ra" };
        a.drawGround = function (n, a, e, o) { if (G() && c.tha && t.Renderer && t.Renderer.w) {
            var i = I();
            if (i) {
                var r = t.Renderer.w, h = t.Renderer.h, l = t.ChienTruongArt;
                if (!(l && l.ct && l.ct.veBo && l.ct.veBo(n, a, e, r, h, o, i, t.Quality ? t.Quality.tier : 2))) {
                    var d = i.x - a, s = i.y - e;
                    n.save(), n.beginPath(), n.rect(0, 0, r, h), i.r > 0 && n.arc(d, s, i.r, 0, 2 * Math.PI, !0);
                    var u = .5 + .5 * Math.sin(3.2 * o);
                    n.fillStyle = "rgba(190, 36, 36, " + (.26 + .08 * u).toFixed(3) + ")", n.fill("evenodd"), i.r > 0 && (n.lineWidth = 8, n.strokeStyle = "rgba(255,255,255,0.12)", n.beginPath(), n.arc(d, s, i.r + 4, 0, 2 * Math.PI), n.stroke(), n.lineWidth = 3, n.strokeStyle = "rgba(255,255,255,0.88)", n.beginPath(), n.arc(d, s, i.r, 0, 2 * Math.PI), n.stroke()), i.dich && i.dich.r > 0 && "xong" !== i.pha && (n.lineWidth = 2.5, n.setLineDash([14, 10]), n.lineDashOffset = 16 * -o, n.strokeStyle = "rgba(120, 205, 255, 0.95)", n.beginPath(), n.arc(i.dich.x - a, i.dich.y - e, i.dich.r, 0, 2 * Math.PI), n.stroke(), n.setLineDash([])), n.restore();
                }
            }
        } }, a.veMini = function (n, a) { if (G() && c.tha) {
            var e = t.CONFIG.TILE, o = I();
            o && (n.save(), n.lineWidth = 1, n.strokeStyle = "rgba(255,255,255,0.95)", n.beginPath(), n.arc(o.x / e * a, o.y / e * a, Math.max(.5, o.r / e * a), 0, 2 * Math.PI), n.stroke(), o.dich && o.dich.r > 0 && "xong" !== o.pha && (n.strokeStyle = "rgba(120,205,255,0.95)", n.setLineDash([2, 2]), n.beginPath(), n.arc(o.dich.x / e * a, o.dich.y / e * a, Math.max(.5, o.dich.r / e * a), 0, 2 * Math.PI), n.stroke()), n.restore());
        } };
        var b = [], f = null, m = null, v = null, p = null;
        a.khoiSprite = Y, a.hinhDao = function () { return Y(), { bui: b, ruong: f, ruongVang: m, la: v }; }, a.depthItems = function (n) { if (G() && c.tha && t.Camera && t.Renderer) {
            Y();
            var a, e = t.Camera.renderX(), o = t.Camera.renderY(), i = t.Renderer.w, r = t.Renderer.h;
            for (a in c.bui)
                (function (t) { t.x < e - 70 || t.x > e + i + 70 || t.y < o - 60 || t.y > o + r + 70 || n.push({ y: t.y + 14, fn: function (n, a, e, o) { var i = c.lay[t.id] ? Math.round(2 * Math.sin(22 * o + t.id)) : 0; n.drawImage(b[t.bien % b.length], Math.round(t.x - 56 + i - a), Math.round(t.y - 74 - e)); } }); })(c.bui[a]);
            for (a in c.ruong)
                (function (t) { t.x < e - 40 || t.x > e + i + 40 || t.y < o - 40 || t.y > o + r + 40 || n.push({ y: t.y + 12, fn: function (n, a, e, o) { var i = Math.round(t.x - 24 - a), r = Math.round(t.y - 32 - e); if (t.thao) {
                        var h = .5 + .5 * Math.sin(2.4 * o + t.id), l = n.createRadialGradient(i + 24, r + 22, 3, i + 24, r + 22, 34);
                        l.addColorStop(0, "rgba(255,90,110," + (.3 + .2 * h).toFixed(2) + ")"), l.addColorStop(1, "rgba(255,90,110,0)"), n.fillStyle = l, n.fillRect(i - 12, r - 12, 72, 68);
                    }
                    else if (t.vang) {
                        var d = .5 + .5 * Math.sin(4 * o + t.id), s = n.createRadialGradient(i + 24, r + 24, 4, i + 24, r + 24, 42);
                        s.addColorStop(0, "rgba(255,224,120," + (.45 + .25 * d).toFixed(2) + ")"), s.addColorStop(1, "rgba(255,224,120,0)"), n.fillStyle = s, n.fillRect(i - 22, r - 16, 92, 84);
                    } if (n.drawImage(t.thao ? p : t.vang ? m : f, i, r), c.mo && c.mo.id === t.id) {
                        var u = Math.min(1, (Date.now() - c.mo.bd) / c.mo.ms);
                        n.fillStyle = "rgba(0,0,0,0.65)", n.fillRect(i + 2, r - 8, 44, 7), n.fillStyle = "#ffd36a", n.fillRect(i + 3, r - 7, Math.round(42 * u), 5);
                    } } }); })(c.ruong[a]);
        } };
        var x = null;
        a.drawSuong = function (a, e, o) { var i = S(); if (G() && c.tha && i && t.Renderer && t.Renderer.w) {
            var r, h, l, d;
            x || ((d = (l = (h = X(r = Math.max(8, Math.round(n.TAM_NHIN)), r)).getContext("2d")).createRadialGradient(r / 2, r / 2, 0, r / 2, r / 2, r / 2)).addColorStop(0, "rgba(5,7,18,0)"), d.addColorStop(.55, "rgba(5,7,18,0)"), d.addColorStop(.8, "rgba(5,7,18,0.40)"), d.addColorStop(1, "rgba(5,7,18,0.84)"), l.fillStyle = d, l.fillRect(0, 0, r, r), x = h);
            var s = t.Renderer.w, u = t.Renderer.h, g = n.TAM_NHIN, b = Math.round(i.x - e), f = Math.round(i.y - 20 - o), m = b - g, v = f - g, p = b + g, y = f + g;
            a.save(), a.fillStyle = "rgba(5,7,18,0.84)", v > 0 && a.fillRect(0, 0, s, Math.min(u, v)), y < u && a.fillRect(0, Math.max(0, y), s, u - Math.max(0, y));
            var M = Math.max(0, v), k = Math.min(u, y);
            k > M && (m > 0 && a.fillRect(0, M, Math.min(s, m), k - M), p < s && a.fillRect(Math.max(0, p), M, s - Math.max(0, p), k - M)), p > 0 && m < s && y > 0 && v < u && (a.imageSmoothingEnabled = !0, a.drawImage(x, m, v, 2 * g, 2 * g)), a.restore();
        } }, a.drawFront = function (n, a, e, o) { var i = t.ChienTruongArt; i && i.ct && i.ct.veBoVien && G() && c.tha && !c.bong && c.nhip && c.nhip.ngoai && t.Renderer && i.ct.veBoVien(n, t.Renderer.w, t.Renderer.h, o, !0); var r = S(); G() && r && !c.bong && c.tha && c.an && (Y(), n.save(), n.globalAlpha = .62, n.drawImage(v, Math.round(r.x - 30 - a), Math.round(r.y - 54 - e)), n.globalAlpha = 1, n.font = "700 11px sans-serif", n.textAlign = "center", n.fillStyle = "rgba(0,0,0,0.6)", n.fillText("ẨN", Math.round(r.x - a) + 1, Math.round(r.y - 76 - e) + 1), n.fillStyle = "#b6f09a", n.fillText("ẨN", Math.round(r.x - a), Math.round(r.y - 76 - e)), n.restore()); };
    }
    function y() { return { tha: null, bo: null, nhip: null, an: !1, bui: Object.create(null), ruong: Object.create(null), lay: Object.create(null), mo: null, buff: [], guc: null, loai: null, bong: !1, xem: null, hpMaxGoc: 0, ketqua: null, khoaDen: 0, banner: null, mapTruoc: "" }; }
    function M() { var n = t.SceneWorld && t.SceneWorld.map; return n && n.data && n.data.id || ""; }
    function k() { return !(!t.Gateway || !t.Gateway.ready); }
    function C() { return Date.now() + o; }
    function L(t) { return n.dem(t); }
    function w(n, a, e) { t.Gateway && t.Gateway.chienTruong && t.Gateway.chienTruong(n, a, e); }
    function T(t) { return document.querySelector(t); }
    function D(t, n) { t && t.textContent !== n && (t.textContent = n); }
    function S() { return t.SceneWorld && t.SceneWorld.player; }
    function H(n, a) { t.Audio && t.Audio.play && t.Audio.play(n, a ? { gain: a } : void 0); }
    function G() { return M() === n.MAP; }
    function R(t) { "ghi_danh" === t ? w("ghiDanh") : "huy" === t ? w("huy") : "roi" === t ? w("roi") : "bxh" === t && a.moBxh(); }
    function _(t) { var n = S(); n && t > 0 && G() && n.hpMax !== t && (c.hpMaxGoc || (c.hpMaxGoc = n.hpMax), n.hpMax = t, n.hp > n.hpMax && (n.hp = n.hpMax)); }
    function A(t, n) { e.banner && t && (c.banner = { han: Date.now() + 3600 }, e.banner.querySelector("strong").textContent = t, e.banner.querySelector("small").textContent = n || "", e.banner.classList.remove("hidden"), e.banner.classList.remove("pop"), e.banner.offsetWidth, e.banner.classList.add("pop")); }
    function N(t, n) { if (e.bao && t) {
        var a = document.createElement("div");
        for (a.className = "ct-tin " + (n || "info"), a.textContent = t, e.bao.appendChild(a); e.bao.children.length > 4;)
            e.bao.removeChild(e.bao.firstChild);
        setTimeout(function () { a.parentNode && a.parentNode.removeChild(a); }, 7e3);
    } }
    function B() { return !(!e.bxh || e.bxh.classList.contains("hidden")); }
    function E(t, n) { var a = document.createElement("div"); return a.className = t, a.textContent = n, a; }
    function P() { if (e.bxhDs) {
        var t = a.bxh;
        if (e.bxhDs.innerHTML = "", !t || !t.bang)
            return D(e.bxhKy, "CHƯA CÓ KỲ NÀO"), void e.bxhDs.appendChild(E("ct-bxh-trong", "Chưa có kỳ nào kết thúc kể từ lúc máy chủ khởi động. Xong một kỳ, hai bảng sẽ hiện ở đây."));
        D(e.bxhKy, "KỲ " + n.gioDoc(t.batDauLuc)), n.khoaDao(t.bang).forEach(function (a) { var o = t.bang[a]; if (o) {
            var i = document.createElement("section");
            i.className = "ct-bxh-bang " + (o.tt || "");
            var c = document.createElement("header");
            c.className = "ct-bxh-dau";
            var r = document.createElement("strong");
            r.textContent = o.ten || (n.BANG[a] ? n.BANG[a].ten : a);
            var h = document.createElement("small");
            h.textContent = (d[o.tt] || "") + ("xong" === o.tt && o.n ? " · " + o.n + " người" : "") + ("huy" === o.tt && o.lyDo ? " · " + o.lyDo : ""), c.appendChild(r), c.appendChild(h), i.appendChild(c);
            var l = o.hang || [];
            l.length || i.appendChild(E("ct-bxh-trong", "dang" === o.tt ? "Trận đang diễn ra — kết thúc sẽ có hạng." : "huy" === o.tt ? "Bảng này thiếu người nên không mở." : "Không có ai xuống đảo.")), l.forEach(function (t) { var a = document.createElement("div"); a.className = "ct-bxh-dong" + (t.hang >= 1 && t.hang <= n.HANG_CO_QUA ? " top" : ""); var e = document.createElement("b"); e.textContent = "#" + t.hang; var o = document.createElement("span"); o.textContent = t.ten; var c = document.createElement("em"); c.textContent = (0 | t.haSat) + " hạ" + (t.song ? " · sống sót" : ""), a.appendChild(e), a.appendChild(o), a.appendChild(c), i.appendChild(a); }), e.bxhDs.appendChild(i);
        } });
    } }
    function O() { document.body && (document.body.classList.toggle("ct-tran", G() && !c.bong), document.body.classList.toggle("ct-bong", G() && c.bong)); }
    function I() { return c.bo ? n.boTai({ r0: c.bo.r0, tam0: c.bo.tam, gd: c.bo.ds }, C() - c.bo.t0) : null; }
    function K(t) { h.thuGon = !!t; try {
        t && h.suat ? window.localStorage.setItem(r, h.suat) : window.localStorage.removeItem(r);
    }
    catch (t) { } h.key = "", a.updateToast(); }
    function V() { if (e.panel && !e.panel.classList.contains("hidden")) {
        var t, o, i = a.st, c = C(), r = n.lich(c);
        D(e.phase, g[r.giaiDoan] || r.giaiDoan), e.hdMo && e.hdMo.classList.toggle("hidden", G()), "CHUA_MO" === r.giaiDoan ? (t = r.moDangKyLuc, o = "mở sổ ghi danh") : "DANG_KY" === r.giaiDoan ? (t = r.moPhongChoLuc, o = "chốt sổ, vào Phòng Chờ") : "PHONG_CHO" === r.giaiDoan ? (t = r.batDauLuc, o = "thả xuống chiến trường") : (t = r.ketThucLuc, o = "hết trận"), D(e.clock, L(t - c));
        var h = ["Còn " + L(t - c) + " nữa " + o + ".", "Sống sót cuối cùng thắng · 3 mạng · chỉ đánh thường · ai tham gia cũng có thưởng, top " + n.HANG_CO_QUA + " thưởng lớn.", "Mở tối Thứ Hai và Thứ Sáu, " + n.GIO_KHAI[0] + ":00.", "Bo thu dần · ẩn trong bụi · rương cho buff · đảo mờ tối, chỉ thấy người ở gần · hạ một đối thủ có thưởng Linh Thạch."];
        if (i && i.soNguoiBang) {
            var l = function (t) { return i.toiDaBang && i.toiDaBang[t] || (n.toiDa ? n.toiDa(t) : i.toiDa); };
            h.push("Đã ghi danh: Luyện Khí " + (i.soNguoiBang.luyen_khi || 0) + "/" + l("luyen_khi") + " · Trúc Cơ " + (i.soNguoiBang.truc_co || 0) + "/" + l("truc_co") + " (mỗi bảng cần " + i.nguong + ")."), i.daGhi ? h.push("Đạo hữu: " + (u[i.trangThai] || i.trangThai) + " · bảng " + (i.tenBang || "") + " · lượt hôm nay " + i.luot.da + "/" + i.luot.toiDa + ".") : i.tuCachWhy ? h.push(i.tuCachWhy) : h.push("Bảng của đạo hữu: " + (i.tenBang || "—") + " · lượt hôm nay " + i.luot.da + "/" + i.luot.toiDa + ".");
            var d = i.ketQuaTruoc;
            d && d.bang && n.khoaDao(d.bang).forEach(function (t) { var n = d.bang[t]; n && (n.huy ? h.push("Kỳ trước · " + n.ten + ": huỷ (thiếu người).") : n.top && n.top.length && h.push("Kỳ trước · " + n.ten + ": " + n.top.map(function (t) { return "#" + t.hang + " " + t.ten; }).join(" · "))); });
        }
        else
            h.push("Đang chờ máy chủ…");
        var s = h.join("");
        if (e.info._h !== s) {
            e.info._h = s, e.info.innerHTML = "";
            for (var b = 0; b < h.length; b++) {
                var f = document.createElement("div");
                f.textContent = h[b], e.info.appendChild(f);
            }
        }
        var m, v = null, p = !0, x = M();
        i && x === n.MAP_CHO ? (v = "roi", p = !1, m = "LOAI" === i.trangThai || "XONG" === i.trangThai ? "Về Làng" : "Rút Tên · Về Làng") : i && i.daGhi ? "DANG_KY" === r.giaiDoan ? (v = "huy", m = "Rút tên khỏi sổ", p = !1) : m = u[i.trangThai] || "Đã ghi danh" : i && "DANG_KY" === r.giaiDoan && i.bang ? (v = "ghi_danh", m = "Ghi Danh", p = !1) : m = "DANG_KY" === r.giaiDoan ? "Chưa đủ tư cách" : "Chưa tới giờ ghi danh", e.act.dataset.act = v || "", D(e.act, m), e.act.disabled = p;
    } }
    function X(t, n) { var a = document.createElement("canvas"); return a.width = t, a.height = n, a; }
    function q(t) { var n = X(2 * t.width, 2 * t.height), a = n.getContext("2d"); return a.imageSmoothingEnabled = !1, a.drawImage(t, 0, 0, n.width, n.height), n; }
    function U(t, n, a, e, o) { t.fillStyle = o; for (var i = -e; i <= e; i++) {
        var c = Math.floor(Math.sqrt(e * e - i * i) + .5);
        t.fillRect(n - c, a + i, 2 * c + 1, 1);
    } }
    function W(t, n, a, e, o, i) { t.fillStyle = i; for (var c = -o; c <= o; c++) {
        var r = Math.floor(e * Math.sqrt(1 - c * c / (o * o)) + .5);
        t.fillRect(n - r, a + c, 2 * r + 1, 1);
    } }
    function F(t) { var n = t >>> 0 || 1; return function () { return (n = 1664525 * n + 1013904223 >>> 0) / 4294967296; }; }
    function j(t) { var n = X(56, 46), a = n.getContext("2d"), e = F(9173 + 77 * t); W(a, 28, 39, 25, 5, "rgba(0,0,0,0.30)"); for (var o = ["#1d4025", "#285a2e", "#37773a", "#4d9645", "#78bd58"], i = [{ y: 31, du: 22, so: 7, r: 9 }, { y: 27, du: 19, so: 6, r: 9 }, { y: 22, du: 15, so: 5, r: 8 }, { y: 17, du: 11, so: 4, r: 7 }, { y: 12, du: 7, so: 3, r: 5 }], c = 0; c < i.length; c++)
        for (var r = i[c], h = 0; h < r.so; h++)
            U(a, Math.round(28 + 2 * (h / Math.max(1, r.so - 1) - .5) * r.du + 4 * (e() - .5)), Math.round(r.y + 5 * (e() - .5)), r.r - (e() < .35 ? 1 : 0), o[c]); for (var l = ["#a6dc72", "#c9ef8c"], d = 0; d < 16; d++)
        U(a, Math.round(14 + 28 * e()), Math.round(9 + 22 * e()), 1, l[1 & d]); if (1 === t)
        for (var s = 0; s < 7; s++)
            U(a, Math.round(12 + 32 * e()), Math.round(14 + 20 * e()), 1, "#e8605a"); if (2 === t)
        for (var u = 0; u < 6; u++) {
            var g = Math.round(12 + 32 * e()), b = Math.round(12 + 20 * e());
            a.fillStyle = "#fff3c4", a.fillRect(g, b, 2, 2), a.fillStyle = "#ffd55a", a.fillRect(g, b, 1, 1);
        } return q(n); }
    function Q(t) { var n = X(24, 21), a = n.getContext("2d"); W(a, 12, 18, 10, 2, "rgba(0,0,0,0.32)"); var e = t ? "#d9a62a" : "#8a5a2b", o = t ? "#7d540c" : "#4a2d12", i = t ? "#ffe28a" : "#b27a40", c = t ? "#fff3b8" : "#3a3a42", r = t ? "#5a3c08" : "#e0c870"; return a.fillStyle = o, a.fillRect(3, 9, 18, 8), a.fillStyle = e, a.fillRect(4, 10, 16, 6), a.fillStyle = o, a.fillRect(3, 6, 18, 4), a.fillRect(4, 4, 16, 2), a.fillRect(6, 3, 12, 1), a.fillStyle = e, a.fillRect(4, 6, 16, 3), a.fillRect(5, 5, 14, 1), a.fillStyle = i, a.fillRect(5, 6, 14, 1), a.fillRect(5, 10, 14, 1), a.fillStyle = c, a.fillRect(3, 8, 18, 1), a.fillRect(10, 4, 4, 13), a.fillStyle = r, a.fillRect(11, 10, 2, 3), q(n); }
    function Y() { if (!b.length) {
        for (var t = 0; t < 3; t++)
            b.push(j(t));
        f = Q(!1), m = Q(!0), v = function () { for (var t = X(30, 24), n = t.getContext("2d"), a = F(4421), e = ["#285a2e", "#37773a", "#4d9645", "#78bd58"], o = 0; o < 4; o++)
            for (var i = 0; i < 5 - o; i++)
                U(n, Math.round(15 + (a() - .5) * (22 - 4 * o)), Math.round(16 - 3 * o + 4 * (a() - .5)), 5 - (o > 2 ? 1 : 0), e[o]); return q(t); }(), p = function () { var t = X(24, 21), n = t.getContext("2d"); W(n, 12, 18, 9, 2, "rgba(0,0,0,0.32)"), n.fillStyle = "#3a2216", n.fillRect(6, 17, 12, 2), n.fillStyle = "#5a3420", n.fillRect(8, 17, 8, 1); for (var a = [[4, 16, 9, 9], [19, 16, 14, 9], [7, 16, 10, 6], [16, 16, 13, 6], [11, 16, 12, 4]], e = 0; e < a.length; e++)
            for (var o = a[e], i = Math.max(Math.abs(o[2] - o[0]), Math.abs(o[3] - o[1])), c = 0; c <= i; c++) {
                var r = Math.round(o[0] + (o[2] - o[0]) * c / i), h = Math.round(o[1] + (o[3] - o[1]) * c / i);
                n.fillStyle = c > .6 * i ? "#6e9a3e" : "#3f6a2a", n.fillRect(r, h, 1, 1);
            } for (var l = [[8, 7], [16, 6], [12, 3]], d = 0; d < l.length; d++) {
            var s = l[d][0], u = l[d][1];
            n.fillStyle = "#4a0610", n.fillRect(s - 2, u - 1, 5, 3), n.fillRect(s - 1, u - 2, 3, 5), n.fillStyle = "#b3142a", n.fillRect(s - 1, u - 1, 3, 3), n.fillStyle = "#e8384e", n.fillRect(s - 1, u - 1, 2, 1), n.fillRect(s - 2, u, 1, 1), n.fillRect(s + 2, u, 1, 1), n.fillStyle = "#ffd36a", n.fillRect(s, u, 1, 1);
        } return q(t); }();
    } }
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #480: BaoYeuThu, model, capNhat, className
// ============================================================================
!function (t) {
    "use strict";
    var e = t.BaoYeuThu = {}, n = 6e4, a = [], o = {}, l = !1, i = null, r = 0, s = "";
    function c(t) { return t.ten + "@" + Math.round(t.at / 6e4); }
    e.model = function (t, e) { for (var a = null, l = 0, i = 0; i < t.length; i++) {
        var r = t[i];
        r.at + n > e && !o[c(r)] && (a ? r.at > e && l++ : a = r);
    } if (!a)
        return null; var s, u, d, h = a.at - e; return { label: h > 0 ? "Yêu thú sắp ra" : "Yêu thú đã ra", sub: a.ten, msg: "Cấp " + a.cap + (a.noi ? " · " + a.noi : "") + (l ? " · +" + l + " con" : ""), clock: h > 0 ? (s = h, u = Math.max(0, Math.ceil(s / 1e3)), d = u % 60, Math.floor(u / 60) + ":" + (d < 10 ? "0" : "") + d) : "", urgent: h <= 6e4 }; }, e.capNhat = function () { var u = Date.now(), d = t.Gateway && t.Gateway.ready ? e.model(a, u) : null; if (!d)
        return i && i.box.classList.add("hidden"), void (a.some(function (t) { return t.at + n > u; }) || r && (clearInterval(r), r = 0)); !function () { if (i)
        return i; var t = document.createElement("aside"); t.id = "yt-toast", t.className = "dh-toast yt-toast hidden", t.setAttribute("aria-live", "polite"), t.setAttribute("aria-label", "Yêu Thú sắp xuất hiện"), t.innerHTML = '<button class="dh-toast-pill hidden" type="button" aria-label="Mở thông báo Yêu Thú"><span class="dh-toast-icon" aria-hidden="true">☠</span><b class="yt-pill-clock">--:--</b></button><div class="dh-toast-card"><header class="dh-toast-head"><span class="dh-toast-icon" aria-hidden="true">☠</span><div class="dh-toast-title"><strong class="yt-label"></strong><small class="yt-sub"></small></div><b class="yt-clock">--:--</b><button class="dh-toast-min" type="button" aria-label="Thu gọn" title="Thu gọn">–</button></header><p class="dh-toast-msg yt-msg"></p><div class="dh-toast-actions"><button class="dh-toast-btn main yt-ok" type="button">Đã biết</button></div></div>', document.body.appendChild(t), i = { box: t, pill: t.querySelector(".dh-toast-pill"), pillClock: t.querySelector(".yt-pill-clock"), card: t.querySelector(".dh-toast-card"), label: t.querySelector(".yt-label"), sub: t.querySelector(".yt-sub"), clock: t.querySelector(".yt-clock"), msg: t.querySelector(".yt-msg"), ok: t.querySelector(".yt-ok") }, t.querySelector(".dh-toast-min").addEventListener("click", function () { l = !0, s = "", e.capNhat(); }), i.pill.addEventListener("click", function () { l = !1, s = "", e.capNhat(); }), i.ok.addEventListener("click", function () { var t = function (t) { for (var e = 0; e < a.length; e++) {
        var l = a[e];
        if (l.at + n > t && !o[c(l)])
            return l;
    } return null; }(Date.now()); t && (o[c(t)] = !0), s = "", e.capNhat(); }), ["pointerdown", "mousedown", "touchstart"].forEach(function (e) { t.addEventListener(e, function (t) { t.stopPropagation(); }, { passive: !0 }); }); }(); var h = !function () { for (var t = document.querySelectorAll(".dh-toast"), e = 0; e < t.length; e++)
        if ("yt-toast" !== t[e].id && !t[e].classList.contains("hidden"))
            return !0; return !1; }(); if (i.box.classList.toggle("hidden", !h), h) {
        var p = [d.label, d.sub, d.msg, d.clock, d.urgent, l].join("|");
        p !== s && (s = p, i.box.classList.toggle("min", l), i.box.classList.toggle("urgent", d.urgent), i.card.classList.toggle("hidden", l), i.pill.classList.toggle("hidden", !l), i.pillClock.textContent = d.clock || "Yêu Thú", i.label.textContent = d.label, i.sub.textContent = d.sub, i.msg.textContent = d.msg, i.clock.textContent = d.clock, i.clock.classList.toggle("hidden", !d.clock), function () { var t = i.box, e = document.getElementById("hud-right"), n = e && e.getBoundingClientRect(), a = window.innerWidth; if (!n || !n.width)
            return t.style.top = "12px", void (t.style.right = "12px"); var o = document.getElementById("party-hud"), l = o && !o.classList.contains("hidden") && o.getBoundingClientRect(); l && l.width && l.top < n.bottom && l.right <= n.left + 1 && (n = { left: l.left, top: n.top, right: n.right, bottom: n.bottom, width: n.width }); var r = t.getBoundingClientRect().width || 196; n.left - 8 - r >= 8 ? (t.style.top = Math.round(n.top) + "px", t.style.right = Math.round(a - n.left + 8) + "px") : (t.style.top = Math.round(n.bottom + 6) + "px", t.style.right = Math.round(a - n.right) + "px"); }());
    } }, e.nhan = function (t) { for (var o = Date.now(), l = (Array.isArray(t) ? t : []).map(function (t) { return { ten: String(t.ten || "Yêu Thú"), cap: 0 | t.cap, noi: t.noi ? String(t.noi) : "", at: o + 1e3 * Math.max(0, Number(t.con) || 0) }; }), i = 0; i < a.length; i++) {
        var c = a[i];
        !l.some(function (t) { return t.ten === c.ten; }) && c.at <= o + 2e3 && c.at + n > o && l.push(c);
    } a = l.sort(function (t, e) { return t.at - e.at; }), s = "", a.length ? (r || (r = setInterval(e.capNhat, 500)), e.capNhat()) : e.capNhat(); }, e._ds = function () { return a; };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #481: TamLoCho, dung, cn, innerHTML
// ============================================================================
!function (t) {
    "use strict";
    var n = t.TamLo;
    if (n) {
        var e = t.TamLoCho = {}, a = (Math.PI, { now: function () { return Date.now(); }, gui: function () { }, tenCanh: function (t) { return t || ""; }, daKhoi: function () { return !1; }, hetMan: function () { } }), i = {}, o = 250 / 3, c = null, l = null;
        e.dung = function (t, n) { if (!i.cn && t) {
            var o;
            for (o in n)
                Object.prototype.hasOwnProperty.call(n, o) && (a[o] = n[o]);
            var c = i.cn = f("div", "tl-cn hidden");
            c.id = "tl-cn", c.setAttribute("role", "alertdialog"), c.setAttribute("aria-modal", "true"), c.setAttribute("aria-labelledby", "tl-cn-tieude"), c.innerHTML = '<div class="tl-cn-hop"><svg class="tl-cn-vong" viewBox="0 0 440 440" aria-hidden="true"><defs><clipPath id="tlcnCat"><circle cx="220" cy="220" r="188"/></clipPath><linearGradient id="tlcnCung" x1="0" y1="1" x2="1" y2="0"><stop offset="0" stop-color="#1b78d4"/><stop offset=".55" stop-color="#3db4f0"/><stop offset="1" stop-color="#a6f3ff"/></linearGradient><radialGradient id="tlcnToi" cx=".5" cy=".42" r=".64"><stop offset="0" stop-color="#02080d" stop-opacity=".06"/><stop offset=".72" stop-color="#030b11" stop-opacity=".55"/><stop offset="1" stop-color="#02070b" stop-opacity=".92"/></radialGradient></defs><circle cx="220" cy="220" r="215" fill="none" stroke="#a88d4f" stroke-width="2"/><circle cx="220" cy="220" r="192" fill="#06121b"/><g clip-path="url(#tlcnCat)">' + v("tlcn", 440, 440, 0) + '<rect width="440" height="440" fill="url(#tlcnToi)"/></g><circle cx="220" cy="220" r="192" fill="none" stroke="#ffffff" stroke-opacity=".12" stroke-width="1.5"/><g transform="rotate(120 220 220)"><circle cx="220" cy="220" r="205" pathLength="100" fill="none" stroke="#0b2f4b" stroke-opacity=".9" stroke-width="13" stroke-dasharray="83.33 100" stroke-linecap="round"/><circle id="tl-cn-cung" class="tl-cn-cung" cx="220" cy="220" r="205" pathLength="100" fill="none" stroke="url(#tlcnCung)" stroke-width="10" stroke-dasharray="83.33 100" stroke-linecap="round"/></g></svg><div class="tl-cn-giua"><div class="tl-cn-bieu"><svg viewBox="0 0 96 96" aria-hidden="true"><defs><linearGradient id="tlcnAu" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fbe9ae"/><stop offset=".5" stop-color="#cfa84d"/><stop offset="1" stop-color="#7c5c20"/></linearGradient><linearGradient id="tlcnNgoc" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3bd6f2"/><stop offset=".6" stop-color="#0f86b0"/><stop offset="1" stop-color="#094a6c"/></linearGradient><linearGradient id="tlcnKiem" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#b6e8f6"/></linearGradient></defs><path d="M18 5h60l13 13v60L78 91H18L5 78V18z" fill="url(#tlcnAu)" stroke="#4a3610" stroke-width="2"/><path d="M23 12h50l11 11v50L73 84H23L12 73V23z" fill="#0a2c3f" stroke="#e9cf86" stroke-width="1.5"/><path d="M27 18h42l9 9v42l-9 9H27l-9-9V27z" fill="url(#tlcnNgoc)"/><path d="M27 18h42l9 9-30 21z" fill="#ffffff" opacity=".16"/><path d="M18 69l30-21 30 30-9 0z" fill="#031a28" opacity=".28"/><path d="M67 21l8 8-30 33-6-2-2-6z" fill="url(#tlcnKiem)" stroke="#24566f" stroke-width="1.5" stroke-linejoin="round"/><path d="M32 58l8 8-10 5-3-3z" fill="url(#tlcnAu)" stroke="#4a3610" stroke-width="1.5"/><path d="M37 55l10 10" stroke="#e9cf86" stroke-width="3.5" stroke-linecap="round"/></svg></div><h2 id="tl-cn-tieude" class="tl-cn-tieude">CHẤP NHẬN TRẬN ĐẤU</h2><p id="tl-cn-phu" class="tl-cn-phu"></p><div id="tl-cn-chip" class="tl-cn-chip" aria-hidden="true"></div><p id="tl-cn-dem" class="tl-cn-dem"></p></div><button id="tl-cn-ok" class="tl-cn-nut" type="button" tabindex="-1"><span>CHƠI LUÔN!</span></button><button id="tl-cn-tu" class="tl-cn-tu" type="button" tabindex="-1">TỪ CHỐI</button></div>', t.appendChild(c);
            var d = i.man = f("div", "tl-man hidden");
            d.id = "tl-man", d.setAttribute("role", "dialog"), d.setAttribute("aria-label", "Đang vào trận"), d.innerHTML = '<div class="tl-man-nen"></div><div class="tl-man-suong"></div><header class="tl-man-dau"><strong>TAM LỘ TRANH PHONG</strong><small id="tl-man-phu"></small></header><div class="tl-man-san"><div id="tl-man-ta" class="tl-man-doi"></div><div class="tl-man-vs"><i></i><b>VS</b><i></i></div><div id="tl-man-dich" class="tl-man-doi"></div></div><footer class="tl-man-chan"><div class="tl-man-thanh"><i id="tl-man-tien"></i></div><span id="tl-man-chu">Đang vào trận…</span></footer>', t.appendChild(d), d.querySelector(".tl-man-nen").innerHTML = '<svg viewBox="0 0 800 450" preserveAspectRatio="xMidYMid slice" aria-hidden="true">' + v("tlman", 800, 450, .38) + "</svg>", i.cung = u("#tl-cn-cung"), i.tieude = u("#tl-cn-tieude"), i.phu = u("#tl-cn-phu"), i.chip = u("#tl-cn-chip"), i.dem = u("#tl-cn-dem"), i.ok = u("#tl-cn-ok"), i.tu = u("#tl-cn-tu"), i.manPhu = u("#tl-man-phu"), i.manTa = u("#tl-man-ta"), i.manDich = u("#tl-man-dich"), i.manTien = u("#tl-man-tien"), i.manChu = u("#tl-man-chu"), i.ok.addEventListener("click", function () { e.chapNhan(); }), i.tu.addEventListener("click", function () { e.tuChoi(); }), ["pointerdown", "mousedown", "touchstart"].forEach(function (t) { [c, d].forEach(function (n) { n.addEventListener(t, function (t) { t.stopPropagation(); }, { passive: !0 }); }); }), window.addEventListener("resize", function () { l && y(); });
        } }, e.chapNhan = function () { !c || c.ket || c.toi || c.chia || (c.toi = !0, c.da = Math.min(c.tong, c.da + 1), t.Audio && t.Audio.play("ui"), a.gui("chapNhan", {}, function (n) { n && !1 === n.ok && c && !c.ket && (c.toi = !1, c.da = Math.max(0, c.da - 1), m(!0), t.HUD && t.HUD.setCaption && t.HUD.setCaption(n.why || n.msg || "Không chấp nhận được.")); }), m(!0)); }, e.tuChoi = function () { !c || c.ket || c.chia || (t.Audio && t.Audio.play("ui"), a.gui("tuChoi", {})); };
        var d = "", r = 0;
        e.dongMan = function () { if (l && !l.dong) {
            l.dong = Date.now(), i.man.classList.add("dong");
            var t = l;
            setTimeout(function () { l === t && (l = null, i.man.classList.add("hidden"), i.man.classList.remove("dong")); }, 480), a.hetMan();
        } }, e.nhan = function (e) { if (e && i.cn)
            switch (e.act) {
                case "cn":
                    var o = !c || c.ket;
                    c = { den: e.den, tong: 0 | e.tong, da: 0 | e.da, toi: !!e.toi, tenBang: e.tenBang || "", ket: null }, o && t.Audio && t.Audio.play("invite"), m(!0);
                    break;
                case "chia":
                    c = { den: e.den, tong: 0 | e.tong, da: 0 | e.tong, toi: !0, tenBang: e.tenBang || "", ket: null, chia: !0 }, m(!0);
                    break;
                case "cnKet":
                    var d = e.kq;
                    "vao" !== d && "tu_choi" !== d && c ? c.ket = "vang" === d ? { tieude: "ĐÃ BỎ LỠ", phu: "Không chấp nhận kịp · mất suất kỳ này", han: Date.now() + 3200 } : { tieude: "TRẬN BỊ HUỶ", phu: "Không đủ người · không trừ lượt", han: Date.now() + 3200 } : (c = null, "tu_choi" === d && t.HUD && t.HUD.setCaption ? t.HUD.setCaption("Đã từ chối trận đấu.") : "vang" === d && t.HUD && t.HUD.setCaption ? t.HUD.setCaption("Đạo hữu không chấp nhận kịp — mất suất kỳ này.") : "huy" === d && t.HUD && t.HUD.setCaption && t.HUD.setCaption("Trận bị huỷ — không trừ lượt.")), m(!0);
                    break;
                case "man":
                    c = null, m(!0), function (e) { var o = t.Gateway, c = o && o.selfId, d = (e.ds || []).slice(), r = 1 === e.doi ? 1 : 0; l = { den: e.den, t0: e.t0, batDau: e.serverNow || a.now(), ds: d, doi: r, tuId: c, tenBang: e.tenBang || "", soTran: e.soTran || 1, tai: Object.create(null), the: [], daBao: !1, dong: 0, nTa: 0, nDich: 0 }, (e.tai || []).forEach(function (t) { l.tai[t] = !0; }), i.manTa.innerHTML = "", i.manDich.innerHTML = ""; var s = 0, h = 0; d.forEach(function (n) { var e = n.doi === r, o = function (n, e, i) { var o = f("div", "tl-the d" + (1 === n.doi ? 1 : 0) + (e ? " ta" : " dich") + (n.id === i ? " la-minh" : "")), c = f("div", "tl-the-trong"); o.appendChild(c), c.appendChild(f("div", "tl-the-nen")); var l = n.tong && n.tong.dau; if (l && t.SectEmblem && t.SectEmblem.el)
                        try {
                            var d = t.SectEmblem.el(l, 4);
                            d.className = "tl-the-tong", c.appendChild(d);
                        }
                        catch (t) { } var r = f("canvas", "tl-the-hinh"), s = t.CONFIG || {}; r.width = 3 * (s.CHAR_W || 32), r.height = 3 * (s.CHAR_H || 64), c.appendChild(r); var h = f("div", "tl-the-tren"); h.appendChild(f("span", "tl-the-canh", (a.tenCanh(n.canh) || "").toUpperCase())), c.appendChild(h); var u = f("i", "tl-the-tai"); c.appendChild(u), n.hang > 0 ? c.appendChild(f("em", "tl-the-hang", "#" + n.hang)) : c.appendChild(f("em", "tl-the-hang moi", "TÂN")), n.id === i && c.appendChild(f("em", "tl-the-ban", "BẠN")); var p = f("div", "tl-the-duoi"); p.appendChild(f("b", "tl-the-cap", function (n) { var e = /^luyen_khi_(\d+)$/.exec(String(n || "")); if (e)
                        return e[1]; if (/^truc_co/.test(t.realmXetCua ? t.realmXetCua(n) : String(n || "")))
                        return "TC"; var i = a.tenCanh(n) || ""; return i ? i.replace(/[^A-Za-zÀ-ỹ]/g, "").slice(0, 2).toUpperCase() : "•"; }(n.canh))); var g = f("div", "tl-the-ten"); g.appendChild(f("strong", "", n.ten || "—")); var v = (n.hang > 0 ? n.diem + " điểm" : "Chưa có trận") + (n.tong && n.tong.ten ? " · " + n.tong.ten : ""); g.appendChild(f("small", "", v)), p.appendChild(g), c.appendChild(p); var m = { el: o, id: n.id, cv: r, ctx: r.getContext("2d"), cfg: n.cfg || null, key: null, sheet: null, sc: 3, tai: u, cot: -1, xong: !n.cfg }; if (n.cfg && t.SpriteFactory)
                        try {
                            m.key = t.SpriteFactory.keyOf(n.cfg), t.SpriteFactory.enqueue(n.cfg);
                        }
                        catch (t) {
                            m.xong = !0;
                        } return m; }(n, e, c); (e ? i.manTa : i.manDich).appendChild(o.el), l.the.push(o), e ? (l.nTa++, s += 0 | n.cl) : (l.nDich++, h += 0 | n.cl); }), p(i.manPhu, "Bảng " + l.tenBang + " · Trận " + l.soTran + " · Đội " + (n.DOI[r] ? n.DOI[r].ten : "") + (s > 0 && h > 0 ? " · Chiến lực " + s + " / " + h : "")), i.man.classList.remove("dong"), i.man.classList.toggle("thu", !1), i.man.classList.remove("hidden"), y(), t.Audio && t.Audio.play("invite"); }(e);
                    break;
                case "tai": l && e.id && (l.tai[e.id] = !0);
            } }, e.update = function () { m(!1), function () { if (i.man)
            if (l) {
                var o, c = a.now();
                for (o = 0; o < l.the.length; o++)
                    k(l.the[o]);
                var d = function () { var e = t.SceneWorld && t.SceneWorld.map, a = e && e.data; if (!a || a.id !== n.MAP)
                    return 0; var i = t.TamLoArt; if (!i || !i.choXong)
                    return 1; if (i.choXong(a))
                    return 1; var o = i.tl && i.tl.S; if (!o || !o.viec)
                    return .05; var c = o.viecTong || 10; return s(.05 + .85 * (1 - o.viec.length / c), .05, .95); }(), r = 0;
                for (o = 0; o < l.the.length; o++)
                    (l.the[o].sheet || l.the[o].xong) && r++;
                var h = l.the.length ? r / l.the.length : 1, u = .6 * d + .4 * h, f = d >= 1 && h >= 1;
                for (f && !l.daBao && (l.daBao = !0, l.tai[l.tuId] = !0, a.gui("taiXong", {})), o = 0; o < l.the.length; o++) {
                    var v = l.the[o], m = v.id === l.tuId, y = !!l.tai[v.id], C = y ? "tai" : "";
                    if (v.el._tai !== C && (v.el._tai = C, v.el.classList.toggle("tai", y)), m && !y) {
                        var x = Math.round(100 * s(u, 0, .99)) + "%";
                        v.tai._pc !== x && (v.tai._pc = x, v.tai.setAttribute("data-pc", x));
                    }
                }
                var M = Math.max(1, l.den - l.batDau);
                i.manTien.style.width = Math.round(100 * s((c - l.batDau) / M, 0, 1)) + "%";
                var b = c < l.den ? "Đang vào trận… " + g(l.den - c) + "s" : f ? "Sẵn sàng" : "Đang tải bản đồ… " + Math.round(100 * s(u, 0, .99)) + "%";
                p(i.manChu, b), !l.dong && (a.daKhoi() || c >= l.den && (l.daBao || c >= l.den + n.MAN_CHO_THEM_MS)) && e.dongMan();
            }
            else
                i.man.classList.contains("hidden") || i.man.classList.contains("dong") || i.man.classList.add("hidden"); }(); }, e.roi = function () { c = null, l = null, d = "", i.cn && i.cn.classList.add("hidden"), i.man && (i.man.classList.add("hidden"), i.man.classList.remove("dong")); }, e.dangPhu = function () { return !!(c || l && !l.dong); }, e.dangMan = function () { return !(!l || l.dong); }, e.trangThai = function () { return { cn: c, man: l }; }, e._canhNoiDung = v;
    }
    function s(t, n, e) { return t < n ? n : t > e ? e : t; }
    function h(t) { var n = 43758.5453 * Math.sin(127.1 * t + 311.7); return n - Math.floor(n); }
    function u(t) { return document.querySelector(t); }
    function f(t, n, e) { var a = document.createElement(t); return n && (a.className = n), void 0 !== e && (a.textContent = e), a; }
    function p(t, n) { t && t.textContent !== n && (t.textContent = n); }
    function g(t) { return Math.max(0, Math.ceil(t / 1e3)); }
    function v(t, n, e, a) { var i, o, c, l, d = ""; d += '<defs><linearGradient id="' + t + 'T" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#16303b"/><stop offset=".36" stop-color="#2d5b65"/><stop offset=".6" stop-color="#6f9a98"/><stop offset="1" stop-color="#7fa59b"/></linearGradient><linearGradient id="' + t + 'S" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#d4ecec" stop-opacity="0"/><stop offset=".5" stop-color="#d4ecec" stop-opacity=".45"/><stop offset="1" stop-color="#d4ecec" stop-opacity="0"/></linearGradient><radialGradient id="' + t + 'M" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#fff3c8" stop-opacity=".9"/><stop offset="1" stop-color="#fff3c8" stop-opacity="0"/></radialGradient></defs>', d += '<rect width="' + n + '" height="' + e + '" fill="url(#' + t + 'T)"/>', d += '<ellipse cx="' + .64 * n + '" cy="' + .34 * e + '" rx="' + .3 * n + '" ry="' + .17 * e + '" fill="url(#' + t + 'M)" opacity=".5"/>'; var r = ["#6e92a0", "#4b7585", "#2f5660", "#1c3a40"]; for (o = 0; o < 4; o++) {
        var s = e * (.4 + .095 * o), u = e * (.2 - .028 * o), f = 12 + 2 * o, p = "M0 " + e;
        for (i = 0; i <= f; i++)
            c = n / f * i, l = s - u * (.25 + .75 * h(3.1 * i + 17.7 * o)), i % 2 && (l += .3 * u), p += " L" + c.toFixed(1) + " " + l.toFixed(1);
        d += '<path d="' + (p += " L" + n + " " + e + " Z") + '" fill="' + r[o] + '"/>', d += '<rect y="' + (s - .25 * u).toFixed(1) + '" width="' + n + '" height="' + (.13 * e).toFixed(1) + '" fill="url(#' + t + 'S)"/>';
    } for (d += '<path d="M' + .5 * n + " " + .6 * e + " C" + .43 * n + " " + .68 * e + " " + .6 * n + " " + .78 * e + " " + .5 * n + " " + e + '" fill="none" stroke="#72d6ee" stroke-opacity=".8" stroke-width="' + (.012 * n).toFixed(1) + '" stroke-linecap="round"/>', i = 0; i < 30; i++) {
        for (var g = n * (.5 + (i % 2 ? 1 : -1) * (.17 + .35 * h(5.3 * i + 2))), v = e * (.72 + .24 * h(2.9 * i + 8)), m = e * (.1 + .17 * h(7.7 * i + 3)), y = .4 * m, k = h(1.7 * i) > .5 ? "#14302f" : "#0e2525", C = 0; C < 3; C++) {
            var x = v - .3 * m * C, M = y * (1 - .26 * C);
            d += '<path d="M' + g.toFixed(1) + " " + (x - .42 * m).toFixed(1) + " L" + (g + M).toFixed(1) + " " + x.toFixed(1) + " L" + (g - M).toFixed(1) + " " + x.toFixed(1) + ' Z" fill="' + k + '"/>';
        }
        d += '<rect x="' + (g - .08 * y).toFixed(1) + '" y="' + v.toFixed(1) + '" width="' + (.16 * y).toFixed(1) + '" height="' + (.14 * m).toFixed(1) + '" fill="#091616"/>';
    } return d += '<rect y="' + .9 * e + '" width="' + n + '" height="' + .1 * e + '" fill="#08181a" opacity=".65"/>', a > 0 && (d += '<rect width="' + n + '" height="' + e + '" fill="#020a10" opacity="' + a + '"/>'), d; }
    function m(t) { if (i.cn) {
        if (!c)
            return i.cn.classList.contains("hidden") || i.cn.classList.add("hidden"), void (d = "");
        i.cn.classList.contains("hidden") && i.cn.classList.remove("hidden");
        var e = a.now();
        if (c.ket && Date.now() > c.ket.han)
            c = null;
        else {
            var l = Math.max(0, c.den - e), h = c.ket ? 0 : s(l / (c.chia ? n.CHIA_DOI_MS : n.CHAP_NHAN_MS), 0, 1), u = Date.now();
            (t || u - r >= 50) && (r = u, i.cung.setAttribute("stroke-dasharray", (o * h).toFixed(2) + " 100")), i.cn.classList.toggle("khan", !c.ket && !c.chia && l < 6e3);
            var f, v, m, y, k = "";
            if (c.ket)
                f = c.ket.tieude, v = c.ket.phu, m = "";
            else if (c.chia) {
                if (f = "ĐANG CHIA ĐỘI", v = "CÂN THEO CẢNH GIỚI · CHIẾN LỰC", m = c.tong + " người · còn " + g(l) + " giây", c.tong > 0 && c.tong <= 12)
                    for (y = 0; y < c.tong; y++)
                        k += '<span class="on" style="animation-delay:' + (.09 * y).toFixed(2) + 's"></span>';
            }
            else if (f = "CHẤP NHẬN TRẬN ĐẤU", v = c.toi ? "CHỜ NGƯỜI CHƠI KHÁC" : "TAM LỘ TRANH PHONG · " + c.tenBang.toUpperCase(), m = c.toi ? c.da + " / " + c.tong + " đã sẵn sàng · còn " + g(l) + " giây" : "Còn " + g(l) + " giây", c.tong > 0 && c.tong <= 12)
                for (y = 0; y < c.tong; y++)
                    k += '<span class="' + (y < c.da ? "on" : "") + '"></span>';
            var C = [f, v, m, k, c.toi ? 1 : 0, c.ket ? 1 : 0, c.chia ? 1 : 0].join("|");
            (t || C !== d) && (d = C, p(i.tieude, f), p(i.phu, v), p(i.dem, m), i.chip._h !== k && (i.chip._h = k, i.chip.innerHTML = k), i.ok.disabled = !!(c.toi || c.ket || c.chia), i.ok.classList.toggle("da", !!c.toi), i.tu.classList.toggle("hidden", !(!c.ket && !c.chia)), i.ok.classList.toggle("hidden", !(!c.ket && !c.chia)), i.cn.classList.toggle("ket", !!c.ket), i.cn.classList.toggle("chia", !(!c.chia || c.ket)));
        }
    } }
    function y() { if (l && i.man) {
        var t = window.innerWidth || 800, n = window.innerHeight || 450, e = Math.max(l.nTa, l.nDich, 5), a = t < .9 * n, o = a ? Math.ceil(e / 2) : e, c = a ? 2 : 1, d = Math.max(4, Math.min(12, Math.round(.01 * t))), r = Math.floor((t - 24 - d * (o - 1)) / o), s = p(".tl-man-dau") + p(".tl-man-chan") + p(".tl-man-vs") + 22 + 2 * (c - 1) * d, h = Math.floor((n - s) / (2 * c)), u = Math.min(172, r), f = Math.round(u / .72);
        f > h && (f = h, u = Math.min(u, Math.round(.72 * f))), u = Math.max(48, u), f = Math.max(64, f), i.man.style.setProperty("--cw", u + "px"), i.man.style.setProperty("--ch", f + "px"), i.man.style.setProperty("--gap", d + "px"), i.man.style.setProperty("--k", String(o));
    } function p(t) { var n = i.man.querySelector(t); return n ? n.offsetHeight : 0; } }
    function k(n) { if (!n.xong) {
        var e = t.SpriteFactory;
        if (!n.sheet) {
            var a = e && e.peek && e.peek(n.key);
            if (!a)
                return;
            n.sheet = a;
        }
        var i = t.CONFIG && t.CONFIG.ANIM && t.CONFIG.ANIM.idle && t.CONFIG.ANIM.idle.cols || [6, 7], o = i[Math.floor(Date.now() / 550) % i.length];
        if (o !== n.cot) {
            n.cot = o, n.ctx.clearRect(0, 0, n.cv.width, n.cv.height), n.ctx.imageSmoothingEnabled = !1;
            try {
                e.drawFrame(n.ctx, n.sheet, 0, o, 0, 0, n.sc, n.cfg);
            }
            catch (t) {
                n.xong = !0;
            }
            n.el.classList.add("co-hinh");
        }
    } }
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #482: TamLoUI, xemMoi, now, dangTrongTran
// ============================================================================
!function (t) {
    "use strict";
    var n = t.TamLo;
    if (n) {
        var a = t.TamLoUI = { open: !1, st: null }, e = {}, i = 0, o = !1, r = P(), h = "pntt.tamLoToastMin", l = { suat: null, thuGon: !1, ve: 0, key: "", xinLuc: 0 }, d = null, c = 0, u = null;
        a.xemMoi = null, a.now = q, a.dangTrongTran = function () { return j(); }, a.dangXem = function () { return j() && !!r.xem; }, a.trangThai = function () { return r; }, a.doi = function () { return r.doi; }, a.chanLenh = function (n) { return !!j() && (n && t.VFX && t.VFX.spawnText && t.VFX.spawnText(n.x, n.y - 52, "Tam Lộ không cho việc này", "#c9a45c"), !0); }, a.laDichNguoi = function (t) { if (!j() || !t || t.downed)
            return !1; var n = r.doiCua[t.id]; return void 0 !== n && n !== r.doi && r.doi >= 0; }, a.laBanNguoi = function (t) { if (!j() || !t)
            return !1; var n = r.doiCua[t.id]; return void 0 !== n && n === r.doi; }, a.laDichDon = function (t) { return !(t && t.def && t.def.tamLo && (t.dead || t.xa || t.kh || t.tm === r.doi)); }, a.mucTieuTuDong = function (n) { if (!j() || !n)
            return null; var e, i, o = null, r = 1 / 0, h = t.Gateway; if (h && h.remotes)
            for (e in h.remotes) {
                var l = h.remotes[e];
                a.laDichNguoi(l) && (i = Math.hypot(l.x - n.x, l.y - n.y)) < 190 && i < r && (r = i, o = l);
            } if (o)
            return o; var d, c, u = t.SceneWorld && t.SceneWorld.enemies || [], s = null, g = 1 / 0; for (d = 0; d < u.length; d++)
            (c = u[d]) && c.def && c.def.tamLo && a.laDichDon(c) && (i = Math.hypot(c.x - n.x, c.y - n.y) - (c.def.bodyRadius || 0), "tru" === c.def.tamLo.ve || "nha" === c.def.tamLo.ve ? i < 190 && i < g && (g = i, s = c) : i < 190 && i < r && (r = i, o = c)); return o || s; };
        var s = n.DOI.map(function (t) { return { mau: t.thanh, vien: t.coVien, sang: t.thanhSang, to: !0 }; });
        a.tagStyle = function (t) { if (!j() || r.doi < 0 && !r.xem)
            return null; var n = r.doiCua[t.id]; return void 0 === n ? null : J(n, r.xem || n === r.doi, t.downed); }, a.tagCuaMinh = function (t) { return !j() || r.doi < 0 ? null : J(r.doi, !0, t && t.downed); }, a.init = function () { if (!e.root && document.body) {
            var n, i, o = e.root = (n = "tl-root", i = document.createElement("div"), n && (i.id = n), i);
            o.innerHTML = '<aside id="tl-toast" class="dh-toast ct-toast hidden" aria-live="polite" aria-label="Tam Lộ Tranh Phong"><button id="tl-toast-pill" class="dh-toast-pill hidden" type="button" aria-label="Mở thông báo Tam Lộ"><span class="dh-toast-icon" aria-hidden="true">⚔</span><b id="tl-toast-pill-clock">--:--</b></button><div id="tl-toast-card" class="dh-toast-card"><header class="dh-toast-head"><span class="dh-toast-icon" aria-hidden="true">⚔</span><div class="dh-toast-title"><strong id="tl-toast-label">Chốt sổ sau</strong><small id="tl-toast-sub">Tam Lộ Tranh Phong</small></div><b id="tl-toast-clock">--:--</b><button id="tl-toast-min" class="dh-toast-min" type="button" aria-label="Thu gọn" title="Thu gọn">–</button></header><p id="tl-toast-msg" class="dh-toast-msg hidden"></p><div class="dh-toast-actions"><button id="tl-toast-act" class="dh-toast-btn main" type="button">Ghi Danh</button><button id="tl-toast-more" class="dh-toast-btn" type="button">Chi tiết</button></div></div></aside><div id="tamlo" class="overlay hidden" role="dialog" aria-modal="true" aria-labelledby="tl-title"><div class="scroll-panel narrow daihoi-panel"><header class="dh-head"><div><span class="sheet-kicker">5 CHỌI 5 · BA ĐƯỜNG</span><h2 id="tl-title">Tam Lộ Tranh Phong</h2></div><strong id="tl-clock" class="dh-clock">--:--</strong></header><nav id="tl-tabs" class="tl-tabs" aria-label="Mục Tam Lộ"><button type="button" data-tab="ky" class="on">Ghi Danh</button><button type="button" data-tab="bxh">Xếp Hạng</button><button type="button" data-tab="quay">Quầy Đổi</button><button type="button" data-tab="xem">Xem Trận</button></nav><section id="tl-tab-ky"><div class="tl-hang-pha"><div id="tl-phase" class="dh-phase">Chưa mở sổ</div><button id="tl-hd-nut" class="tl-hd-nut" type="button"><i aria-hidden="true"></i>Hướng Dẫn</button></div><div id="tl-info" class="dh-info"></div><button id="tl-act" class="btn-main" type="button">Ghi Danh</button></section><section id="tl-tab-bxh" class="hidden"><div id="tl-bxh" class="tl-bxh"></div></section><section id="tl-tab-quay" class="hidden"><div id="tl-quay" class="tl-quay"></div></section><section id="tl-tab-xem" class="hidden"><div id="tl-xem-ds" class="tl-xem-ds"></div></section><button id="tl-close" class="btn-sub" type="button">Lui Bước</button></div></div><div id="tl-hud" class="hidden" aria-live="off"><div class="tl-diem"><span class="tl-doi d0"><b id="tl-ha0">0</b><small>hạ</small><i id="tl-tru0">0</i><small>trụ</small></span><strong id="tl-dong">0:00</strong><span class="tl-doi d1"><i id="tl-tru1">0</i><small>trụ</small><b id="tl-ha1">0</b><small>hạ</small></span></div><div class="tl-nha"><span class="tl-nhabar d0"><i id="tl-nha0"></i></span><span class="tl-nhabar d1"><i id="tl-nha1"></i></span></div><div class="tl-muctieu"><span id="tl-rong" class="tl-chip rong"></span><span id="tl-baron" class="tl-chip baron"></span><button id="tl-bang-nut" class="tl-chip nut" type="button">Bảng</button><button id="tl-dh-nut" class="tl-chip nut dh hidden" type="button">Đầu hàng</button></div><div id="tl-buff" class="tl-buff"></div></div><div id="tl-bang" class="hidden"></div><div id="tl-dem" class="hidden"></div><div id="tl-ghep" class="hidden"></div><div id="tl-banner" class="hidden"><strong></strong><small></small></div><div id="tl-guc" class="hidden"><strong></strong><small></small></div><div id="tl-bao"></div><div id="tl-xem" class="hidden" role="group" aria-label="Xem trận"><button type="button" data-h="-1" aria-label="Người trước">◀</button><span id="tl-xem-ten"></span><button type="button" data-h="1" aria-label="Người sau">▶</button><button id="tl-xem-roi" type="button">Rời</button></div><button id="tl-ve" class="hidden" type="button"><span>Về Thành</span><i id="tl-ve-bar"></i></button><div id="tl-dh" class="hidden" role="group" aria-label="Phiếu đầu hàng"><strong>Đầu hàng?</strong><span id="tl-dh-so"></span><button type="button" class="co" data-v="1">Đồng ý</button><button type="button" class="khong" data-v="0">Không</button><i id="tl-dh-bar"></i></div><div id="tl-ketqua" class="overlay hidden" role="dialog" aria-modal="true" aria-labelledby="tl-kq-hang"><div class="scroll-panel narrow daihoi-panel"><header class="dh-head"><div><span class="sheet-kicker">KẾT QUẢ</span><h2 id="tl-kq-hang">Thắng</h2></div></header><div id="tl-kq-top" class="dh-info"></div><button id="tl-kq-dong" class="btn-main" type="button">Đóng</button></div></div>', document.body.appendChild(o), e.toast = K("#tl-toast"), e.toastCard = K("#tl-toast-card"), e.toastPill = K("#tl-toast-pill"), e.toastPillClock = K("#tl-toast-pill-clock"), e.toastSub = K("#tl-toast-sub"), e.toastLabel = K("#tl-toast-label"), e.toastClock = K("#tl-toast-clock"), e.toastMsg = K("#tl-toast-msg"), e.toastAct = K("#tl-toast-act"), e.panel = K("#tamlo"), e.phase = K("#tl-phase"), e.clock = K("#tl-clock"), e.info = K("#tl-info"), e.act = K("#tl-act"), e.hud = K("#tl-hud"), e.ha0 = K("#tl-ha0"), e.ha1 = K("#tl-ha1"), e.tru0 = K("#tl-tru0"), e.tru1 = K("#tl-tru1"), e.dong = K("#tl-dong"), e.nha0 = K("#tl-nha0"), e.nha1 = K("#tl-nha1"), e.rong = K("#tl-rong"), e.baron = K("#tl-baron"), e.buff = K("#tl-buff"), e.bang = K("#tl-bang"), e.dem = K("#tl-dem"), e.ghep = K("#tl-ghep"), e.banner = K("#tl-banner"), e.guc = K("#tl-guc"), e.bao = K("#tl-bao"), e.ve = K("#tl-ve"), e.veBar = K("#tl-ve-bar"), e.kq = K("#tl-ketqua"), e.dhNut = K("#tl-dh-nut"), e.dh = K("#tl-dh"), e.dhSo = K("#tl-dh-so"), e.dhBar = K("#tl-dh-bar"), e.xem = K("#tl-xem"), e.xemTen = K("#tl-xem-ten"), t.TamLoCho && t.TamLoCho.dung(o, { now: q, gui: W, tenCanh: z, daKhoi: function () { return !!r.khoi; }, hetMan: rt }), K("#tl-toast-min").addEventListener("click", function () { st(!0); }), e.toastPill.addEventListener("click", function () { st(!1); }), K("#tl-toast-more").addEventListener("click", function () { a.show(); }), e.toastAct.addEventListener("click", function () { Z(e.toastAct.dataset.act); }), e.act.addEventListener("click", function () { Z(e.act.dataset.act); }), e.hdNut = K("#tl-hd-nut"), e.hdNut.addEventListener("click", function () { a.xemHuongDan(); }), K("#tl-close").addEventListener("click", function () { a.hide(); }), Array.prototype.forEach.call(document.querySelectorAll("#tl-tabs button"), function (t) { t.addEventListener("click", function () { a.chonTab(t.dataset.tab); }); }), e.panel.addEventListener("click", function (t) { t.target === e.panel && a.hide(); }), K("#tl-kq-dong").addEventListener("click", function () { e.kq.classList.add("hidden"); }), K("#tl-bang-nut").addEventListener("click", function () { r.bangMo = !r.bangMo, ut(); }), e.ve.addEventListener("click", function () { a.hoiThanh(); }), e.dhNut.addEventListener("click", function () { a.dauHang(); }), Array.prototype.forEach.call(e.dh.querySelectorAll("button"), function (t) { t.addEventListener("click", function () { var n; n = "1" === t.dataset.v, r.dh && !r.dh.toi && (r.dh.toi = n ? 1 : -1, W("dauHang", { dong: n })); }); }), Array.prototype.forEach.call(e.xem.querySelectorAll("button[data-h]"), function (t) { t.addEventListener("click", function () { a.xemDoi(Number(t.dataset.h)); }); }), K("#tl-xem-roi").addEventListener("click", function () { W("thoiXem"); }), K("#tl-xem-ds").addEventListener("click", function (t) { var n = t.target && t.target.closest ? t.target.closest("button[data-xem]") : null; n && !n.disabled && function (t) { if (t)
                a.dangXem() ? (u = t, a.hide(), W("thoiXem")) : W("xemTran", { id: t }, function (t) { t && t.ok ? a.hide() : at(); }); }(n.dataset.xem); }), e.bang.addEventListener("click", function (t) { var n = r.xem && t.target && t.target.closest ? t.target.closest("tr[data-id]") : null; n && et(n.dataset.id); }), ["pointerdown", "mousedown", "touchstart"].forEach(function (t) { [e.ve, K("#tl-bang-nut"), e.bang, e.dhNut, e.dh, e.xem].forEach(function (n) { n.addEventListener(t, function (t) { t.stopPropagation(); }, { passive: !0 }); }); }), window.addEventListener("resize", function () { l.key = "", a.updateToast(); }), window.addEventListener("keydown", function (t) { if (j() && !t.repeat) {
                var n = t.target && t.target.tagName;
                "INPUT" !== n && "TEXTAREA" !== n && (!r.xem || "ArrowLeft" !== t.key && "ArrowRight" !== t.key ? "b" === t.key || "B" === t.key ? a.hoiThanh() : "Tab" === t.key && (t.preventDefault(), r.bangMo = !0, ut()) : a.xemDoi("ArrowLeft" === t.key ? -1 : 1));
            } }), window.addEventListener("keyup", function (t) { j() && "Tab" === t.key && (r.bangMo = !1, ut()); });
        } }, a.show = function (t) { e.panel && (a.open = !0, e.panel.classList.remove("hidden"), e.toast && e.toast.classList.add("hidden"), W("xem"), a.chonTab("bxh" === t || "quay" === t || "xem" === t ? t : "ky"), gt()); };
        var g = "ky", m = null;
        a.chonTab = function (t) { g = "bxh" === t || "quay" === t || "xem" === t ? t : "ky", ["ky", "bxh", "quay", "xem"].forEach(function (t) { var n = K("#tl-tab-" + t); n && n.classList.toggle("hidden", t !== g); }), Array.prototype.forEach.call(document.querySelectorAll("#tl-tabs button"), function (t) { t.classList.toggle("on", t.dataset.tab === g); }), "bxh" === g || "quay" === g ? $() : "xem" === g && at(), gt(); }, a.hide = function () { e.panel && (a.open = !1, e.panel.classList.add("hidden"), l.key = "", a.updateToast()); }, a.toggle = function () { a.open ? a.hide() : a.show(); }, a.xemHuongDan = function () { var n = t.TamLoHuongDan, e = t.HoatCanh, i = g; n && e && !j() && (a.hide(), n.chieu() ? e.sauKhi(function () { "xong" !== n.lyDo && "thoat" !== n.lyDo || j() || a.show(i); }) : a.show(i)); }, a.hoiThanh = function () { var t = F(); j() && t && !r.xem && (r.hoiThanh ? W("huyHoiThanh") : t.downed || W("hoiThanh")); }, a.nhan = function (i) { if (i && e.root)
            switch (i.serverNow && U(i.serverNow), i.act) {
                case "st":
                    a.st = i, syncHumanPrompt(i), "number" == typeof i.soXem && i.lich && (a.xemMoi = { ky: i.lich.id, so: i.soXem }), l.key = "", i.lich && i.lich.id === l.suat && (l.xinLuc = 0), gt(), a.updateToast();
                    break;
                case "cn":
                case "chia":
                case "cnKet":
                case "man":
                case "tai":
                    t.TamLoHuongDan && t.TamLoHuongDan.dung(), t.TamLoCho && t.TamLoCho.nhan(i), "cn" !== i.act && "chia" !== i.act && "cnKet" !== i.act || (l.key = "", a.updateToast());
                    break;
                case "ghep":
                    !function (n) { var a = r.mapTruoc; (r = P()).mapTruoc = a, r.ghep = n, r.doi = n.doi, (n.ds || []).forEach(function (t) { r.doiCua[t.id] = t.doi, r.ten[t.id] = t.ten, r.canh[t.id] = t.canh; }), dt(), "CHUAN_BI" !== n.trangThai || t.TamLoCho && t.TamLoCho.dangMan() || ot(); }(i), Y("gong");
                    break;
                case "xem":
                    !function (t) { var n = r.mapTruoc; (r = P()).mapTruoc = n, r.ghep = t, r.xem = !0, r.doi = -1, r.khoi = !!t.khoi, r.daChieu = !0, (t.ds || []).forEach(function (t) { r.doiCua[t.id] = t.doi, r.ten[t.id] = t.ten, r.canh[t.id] = t.canh; }), r.theo = t.ds && t.ds.length ? t.ds[0].id : null, dt(), a.open && a.hide(), e.kq && e.kq.classList.add("hidden"), ht("Xem " + (t.tenBang || "") + " · trận " + t.soTran, "Chạm tiểu đồ để nhìn chỗ khác"); }(i), Y("gong");
                    break;
                case "xemMoi":
                    a.xemMoi = { ky: i.ky, so: 0 | i.so }, l.key = "", a.updateToast(), a.open && "xem" === g && at();
                    break;
                case "khoi":
                    r.khoi = !0;
                    break;
                case "nhip":
                    r.nhip = i;
                    break;
                case "an":
                    !!i.on != !!r.an && Y(i.on ? "bush_in" : "bush_out"), r.an = !!i.on;
                    break;
                case "bang":
                    r.bang = i.ds || [], r.bangMo && ut();
                    break;
                case "buff":
                    r.buff = (i.ds || []).map(function (t) { return { k: t.k, tang: t.tang, pct: t.pct || 0, den: t.den || 0 }; });
                    break;
                case "guc":
                    r.guc = { den: i.den || q() + (i.cho || 0) };
                    break;
                case "hoiSinh":
                    r.guc = null, ht("Hồi sinh!", ""), Y("revive");
                    break;
                case "hoiThanh":
                    r.hoiThanh = { bat: i.bat || q(), den: i.den }, Y("recall_charge");
                    break;
                case "ht":
                    t.TamLoVe && j() && t.TamLoVe.htNhan(i);
                    break;
                case "hoiThanhXong":
                    r.hoiThanh = null, Y("teleport");
                    break;
                case "hoiThanhHuy":
                    r.hoiThanh = null, i.why && (lt(i.why, "warn"), Y("deny"));
                    break;
                case "dh":
                    !function (t) { if (U(t.serverNow), "qua" !== t.kq) {
                        if ("truot" === t.kq)
                            return r.dh = null, r.dhLai = t.lai || 0, void lt("Đầu hàng không thành (" + (t.thuan || 0) + "/" + (t.can || 0) + ")", "warn");
                        if (!t.den)
                            return r.dh = null, void (r.dhLai = t.lai || 0);
                        var n = !r.dh;
                        r.dh = { mo: t.mo, den: t.den, thuan: t.thuan, chong: t.chong, can: t.can, tong: t.tong, toi: t.toi }, n && lt(t.mo + " muốn đầu hàng", "warn");
                    }
                    else
                        r.dh = null; }(i);
                    break;
                case "ketqua":
                    r.ketqua = i, function () { var a = r.ketqua; if (a && e.kq) {
                        if (a.local) {
                            V(K("#tl-kq-hang"), a.xem ? "LƯỢT XEM KẾT THÚC" : "thang" === a.ketQua ? "HOÀN THÀNH THỬ LUYỆN" : "THỬ LUYỆN KẾT THÚC");
                            var localResult = K("#tl-kq-top");
                            localResult.innerHTML = "";
                            ["Tam Lộ NPC cục bộ · " + X(1e3 * (a.thoi || 0)) + ".", "Đã hạ " + (a.ha ? a.ha[0] : 0) + " đơn vị NPC · phá " + (a.tru ? a.tru[0] : 0) + " / 3 trụ.", a.qua && a.qua.length ? "Phần thưởng: " + a.qua.map(function (row) { var item = t.ITEMS && t.ITEMS[row.id]; return (item ? item.name : row.id === "linh_thach" ? "Linh Thạch" : row.id === n.DIEM_ID ? n.DIEM_TEN : row.id) + " ×" + row.n; }).join(", ") + "." : "Không có phần thưởng cho người xem hoặc rời sớm."].forEach(function (text) { var row = document.createElement("div"); row.textContent = text; localResult.appendChild(row); });
                            e.kq.classList.remove("hidden");
                            return;
                        }
                        var i = a.xem ? a.thang >= 0 ? n.DOI[a.thang].ten.toUpperCase() + " THẮNG" : "HOÀ" : "thang" === a.ketQua ? "THẮNG" : "thua" === a.ketQua ? "THUA" : "HOÀ";
                        V(K("#tl-kq-hang"), i + " · " + (a.tenBang || ""));
                        var o = K("#tl-kq-top");
                        o.innerHTML = "";
                        var h = document.createElement("div"), l = "nha" === a.lyDo ? "phá nhà chính" : "dau_hang" === a.lyDo && a.thang >= 0 ? n.DOI[1 - a.thang].ten + " đầu hàng" : "hết giờ (so trụ đã phá, rồi số hạ)";
                        h.textContent = (a.thang >= 0 ? "Đội " + n.DOI[a.thang].ten + " thắng — " + l : "Hai đội hoà — " + l) + " · " + X(1e3 * (a.thoi || 0)) + ".", o.appendChild(h);
                        var d = document.createElement("div");
                        if (d.textContent = "Hạ " + (a.ha ? a.ha[0] : 0) + " – " + (a.ha ? a.ha[1] : 0) + " · trụ phá " + (a.tru ? a.tru[0] : 0) + " – " + (a.tru ? a.tru[1] : 0), o.appendChild(d), a.xem) {
                            var c = document.createElement("div");
                            c.textContent = "Về chỗ cũ sau " + Q(a.ve || 0) + " giây.", o.appendChild(c);
                        }
                        if ((r.bang || []).forEach(function (t) { var a = document.createElement("div"); a.textContent = "[" + n.DOI[t.doi].ten + "] " + t.ten + " · " + t.ha + "/" + t.chet + "/" + t.tro, a.className = 0 === t.doi ? "tl-kq-d0" : "tl-kq-d1", o.appendChild(a); }), a.qua && a.qua.length) {
                            var u = document.createElement("div");
                            u.textContent = "Phần thưởng: " + a.qua.map(function (a) { if (a.id === n.DIEM_ID)
                                return "+" + a.n + " " + n.DIEM_TEN; var e = t.ITEMS && t.ITEMS[a.id]; return (e ? e.name : a.id) + (a.n > 1 ? " x" + a.n : ""); }).join(", ") + ".", o.appendChild(u);
                        }
                        else if (a.treo) {
                            var s = document.createElement("div");
                            s.textContent = "Treo máy gần hết trận nên không có phần thưởng.", o.appendChild(s);
                        }
                        e.kq.classList.remove("hidden");
                    } }(), Y(i.xem ? "gong" : "thang" === i.ketQua ? "pvp_win" : "thua" === i.ketQua ? "pvp_lose" : "pvp_draw");
                    break;
                case "banner":
                    if ("khoi" === i.kieu && t.TamLoVao && t.TamLoVao.dang())
                        break;
                    j() && (ht(i.text, i.phu), function (t) { var a = n.DOI[r.doi], e = t.text || "", i = !(!a || 0 !== e.indexOf(a.ten)); switch (t.kieu) {
                        case "khoi":
                            Y("war_horn");
                            break;
                        case "tru":
                            Y("tl_tower");
                            break;
                        case "nha":
                            Y("tl_nexus");
                            break;
                        case "rong":
                        case "baron": /hạ /.test(e) ? Y(r.xem || i ? "tl_objective_ally" : "tl_objective_enemy") : Y("rong" === t.kieu ? "tl_dragon" : "tl_baron");
                    } }(i));
                    break;
                case "bao": j() && (lt(i.text, i.kieu), function (n) { var a = t.Gateway && t.Gateway.selfId, e = n.text || ""; if (n.ha)
                    if (a && n.ha[0] === a)
                        Y("kill_me");
                    else {
                        if (a && n.ha[1] === a)
                            return;
                        Y(r.xem || ("xanh" === n.kieu ? 0 : 1) === r.doi ? "kill_ally" : "kill_enemy");
                    }
                else
                    /lính siêu cấp/.test(e) ? Y("tl_minion") : /nhận .+\(/.test(e) && Y("buff"); }(i));
            } }, a.xemDoi = function (t) { if (a.dangXem() && r.ghep) {
            var n = r.ghep.ds || [];
            if (n.length) {
                for (var e = -1, i = 0; i < n.length; i++)
                    n[i].id === r.theo && (e = i);
                r.camTu && e >= 0 || (e = (e + (t < 0 ? -1 : 1) + n.length) % n.length), et(n[e].id);
            }
        } }, a.xemDiem = function (t) { return !(!a.dangXem() || !t || (r.camTu = { x: t.x, y: t.y }, it(!0), 0)); };
        var f = 0;
        a.update = function (i) { if (e.root) {
            var o = R();
            o !== r.mapTruoc && (r.mapTruoc === n.MAP && o !== n.MAP && function () { if (r = P(), dt(), [e.hud, e.bang, e.ve, e.guc, e.dem, e.ghep, e.banner, e.dh, e.xem].forEach(function (t) { t && t.classList.add("hidden"); }), e.bao && (e.bao.innerHTML = ""), t.TamLoVe && (t.TamLoVe.fx.length = 0, t.TamLoVe.ht = Object.create(null)), t.TamLoCho && t.TamLoCho.roi(), a = document.getElementById("minimap"), a && O && (a.width = O.w, a.height = O.h), O = null, u) {
                var n = u;
                u = null, setTimeout(function () { W("xemTran", { id: n }); }, 600);
            } var a; }(), r.mapTruoc = o, dt(), l.key = "", o === n.MAP && W("xem")), t.TamLoCho && t.TamLoCho.update(), a.dangXem() && it(!1), function () { var n = r.ghep, a = t.TamLoVao; if (a && !r.daChieu && j() && n && !r.khoi && "CHUAN_BI" === n.trangThai && (!t.TamLoCho || !t.TamLoCho.dangMan())) {
                var e = n.t0 - q();
                e > a.TRUOC || (r.daChieu = !0, e < 2400 || a.chieu({ doi: r.doi, ds: n.ds, conLai: e, toiId: t.Gateway && t.Gateway.selfId }));
            } }();
            var h = Date.now();
            h - f >= 100 && (f = h, function () { var t = j() && !!r.ghep; if (e.hud.classList.toggle("hidden", !t), t) {
                var a = r.nhip, i = a ? a.t + (q() - (a.serverNow || q())) : 0;
                V(e.dong, a && a.cd ? "Chuẩn bị" : X(Math.max(0, i))), V(e.ha0, String(a ? a.ha[0] : 0)), V(e.ha1, String(a ? a.ha[1] : 0)), V(e.tru0, String(a ? a.tru[0] : 0)), V(e.tru1, String(a ? a.tru[1] : 0)), a && a.nha && (e.nha0.style.width = Math.round(100 * a.nha[0]) + "%", e.nha1.style.width = Math.round(100 * a.nha[1]) + "%");
                var o = a ? q() - a.serverNow : 0, h = "", l = "";
                if (a) {
                    var d = a.rong, c = a.baron;
                    h = d.so >= d.tran ? "Cổ Long · hết" : d.song ? "Cổ Long · đang sống" : "Cổ Long · " + X(Math.max(0, d.luc - o));
                    var u = d.dd || [0, 0];
                    h += " · " + u[0] + "–" + u[1], l = c.song ? "Baron · đang sống" : "Baron · " + X(Math.max(0, c.luc - o));
                    var s = c.den || [0, 0];
                    if (r.xem)
                        for (var g = 0; g < 2; g++)
                            s[g] - o > 0 && (l += " · bùa " + n.DOI[g].ten + " " + X(s[g] - o));
                    else
                        s[r.doi] - o > 0 ? l += " · bùa ta " + X(s[r.doi] - o) : s[1 - r.doi] - o > 0 && (l += " · bùa địch " + X(s[1 - r.doi] - o));
                }
                a && a.local && (h = a.stageName || "Thử luyện NPC cục bộ", l = "Ba mạng · không có Rồng / Baron"), V(e.rong, h), V(e.baron, l), e.rong.classList.toggle("song", !(!a || !a.rong.song)), e.baron.classList.toggle("song", !(!a || !a.baron.song));
                for (var m = "", f = 0; f < r.buff.length; f++) {
                    var v = r.buff[f], b = v.den ? Math.ceil((v.den - q()) / 1e3) : -1;
                    if (!(v.den && b <= 0)) {
                        var p = "satKhi" === v.k ? "Sát Khí" : "lam" === v.k ? "Bùa Xanh" : "xich" === v.k ? "Bùa Đỏ" : "long" === v.k ? "Long Khí" : "Bùa Baron";
                        m += '<span class="tl-bf ' + v.k + '">' + p + (v.tang > 1 ? " ×" + v.tang : "") + (b > 0 ? " " + b + "s" : "") + "</span>";
                    }
                }
                e.buff._h !== m && (e.buff._h = m, e.buff.innerHTML = m);
            } }(), function () { var n = "", a = r.ghep; if (j() && a && !r.khoi) {
                var i = a.t0 - q();
                i > 0 ? n = String(Q(i)) : i > -1e3 && (n = "Chiến!");
            } e.dem.textContent !== n && (e.dem.textContent = n, e.dem.classList.toggle("hidden", !n), e.dem.classList.toggle("go", "Chiến!" === n), e.dem.classList.remove("pop"), e.dem.offsetWidth, n && e.dem.classList.add("pop"), !n || "Chiến!" === n || t.TamLoVao && t.TamLoVao.dang() || Y("count_tick")); }(), function () { var t = r.ghep, a = j() && t && !r.khoi && t.t0 - q() > -300; if (e.ghep.classList.toggle("hidden", !a), a) {
                var i = t.ds.map(function (t) { return t.id; }).join(",") + "|" + r.doi;
                if (e.ghep._k !== i) {
                    e.ghep._k = i;
                    var o = "";
                    (r.xem ? [0, 1] : [r.doi, 1 - r.doi]).forEach(function (a, e) { var i = n.DOI[a]; o += '<div class="tl-gh-doi d' + a + '"><strong>' + (r.xem ? "" : 0 === e ? "Đội ta · " : "Đối thủ · ") + i.ten + "</strong>", t.ds.filter(function (t) { return t.doi === a; }).forEach(function (t) { o += "<span>" + ct(t.ten) + " <small>" + ct(z(t.canh)) + "</small></span>"; }), o += "</div>"; }), e.ghep.innerHTML = o;
                }
            } }(), function () { var t = F(), n = "", a = ""; j() && t && t.downed && r.guc ? (n = "ĐÃ GỤC", a = "Hồi sinh ở suối sau " + Q(r.guc.den - q()) + " giây") : j() && r.hoiThanh && (n = "", a = ""); var i = n + "|" + a; e.guc._k !== i && (e.guc._k = i, e.guc.classList.toggle("hidden", !n), e.guc.querySelector("strong").textContent = n, e.guc.querySelector("small").textContent = a); }(), function () { var t = F(), n = j() && r.ghep && r.khoi && t && !t.downed && !r.ketqua && !r.xem; if (e.ve.classList.toggle("hidden", !n), n) {
                e.veNha || (e.veNha = e.ve.parentNode);
                var a = document.getElementById("touch-ui"), i = document.getElementById("touch-buttons"), o = a && i && !a.classList.contains("hidden") ? i : e.veNha;
                e.ve.parentNode !== o && o.appendChild(e.ve);
                var h = !!r.hoiThanh, l = h ? "Huỷ (" + Q(r.hoiThanh.den - q()) + "s)" : "Về Thành", d = e.ve.querySelector("span");
                d.textContent !== l && (d.textContent = l), e.ve.classList.toggle("dang", h), e.veBar.style.width = h ? Math.round(100 * Math.min(1, (q() - r.hoiThanh.bat) / Math.max(1, r.hoiThanh.den - r.hoiThanh.bat))) + "%" : "0%";
            } }(), function () { var t, a = j() && r.ghep && r.khoi && !r.ketqua && !r.xem, i = a && !r.dh && ((t = r.nhip) && !t.cd ? t.t + (q() - (t.serverNow || q())) : 0) >= n.DAU_HANG.MO_SAU && q() >= r.dhLai; e.dhNut.classList.toggle("hidden", !i); var o = i && r.dhHoi > Date.now(); V(e.dhNut, o ? "Chắc chưa?" : "Đầu hàng"), e.dhNut.classList.toggle("hoi", o); var h = a && r.dh; if (e.dh.classList.toggle("hidden", !h), h) {
                var l = h.den - q();
                V(e.dhSo, h.thuan + "/" + h.can + (h.chong ? " · " + h.chong + " không" : "") + " · " + Q(l) + "s"), e.dh.classList.toggle("da", !!h.toi), e.dhBar.style.width = Math.max(0, Math.min(100, Math.round(100 * l / n.DAU_HANG.PHIEU_MS))) + "%";
            } }(), function () { var t = a.dangXem(); if (e.xem.classList.toggle("hidden", !t), t) {
                var n = r.camTu ? -1 : r.doiCua[r.theo];
                V(e.xemTen, r.camTu ? "Nhìn tự do" : r.ten[r.theo] || "…");
                var i = 0 === n || 1 === n ? "d" + n : "";
                e.xemTen.className !== i && (e.xemTen.className = i);
            } }(), a.open && gt(), a.open && "xem" === g && h - c >= 1e4 && at()), h - l.ve >= 250 && (l.ve = h, a.updateToast()), r.banner && h > r.banner.han && (r.banner = null, e.banner.classList.add("hidden"));
        } }, a.dauHang = function () { if (j() && r.khoi && !r.ketqua && !r.dh)
            return r.dhHoi > Date.now() ? (r.dhHoi = 0, void W("dauHang", {})) : void (r.dhHoi = Date.now() + 3e3); }, a.toastModel = function (t, e, i, o) { var r = t, h = e && e.lich && e.lich.id === r.id ? e : null, l = !(!h || !h.daGhi), d = "Kỳ " + n.gioDoc(r.batDauLuc), c = { id: r.id, sub: d, label: "", clock: "", fill: 0, urgent: !1, act: null, btn: "", why: "" }; function u(t, n, a) { var e = Math.max(0, t - i); c.clock = X(e), c.fill = n ? Math.max(0, Math.min(1, e / Math.max(1, t - n))) : 0, c.urgent = e <= a; } if (o === n.MAP)
            return null; var s = h && h.tenBang ? " · " + h.tenBang : ""; if ("DANG_KY" === r.giaiDoan) {
            if (u(r.batDauLuc, r.moDangKyLuc, 6e4), c.label = "Chốt sổ sau", c.sub = d + s, h && h.bang && h.huy && h.huy[h.bang])
                c.why = "Bảng này thiếu người nên huỷ.";
            else if (l && h.soNguoiBang && h.bang) {
                var g = h.soNguoiBang[h.bang] || 0;
                g < h.nguong && (c.why = "Bảng có " + g + "/" + h.nguong + " người cần để mở.");
            }
            return c.act = l ? null : "ghi_danh", c.btn = l ? "✓ Đã ghi danh" : "Ghi Danh", c;
        } var m = a.xemMoi && a.xemMoi.ky === r.id ? a.xemMoi.so : h && h.soXem || 0, f = m > 0 && "CHUA_MO" !== r.giaiDoan && "DANG_KY" !== r.giaiDoan; function v() { return c.label = "Đang đấu", c.clock = m + " trận", c.act = "xem", c.btn = "Xem Trận", c; } if (!l)
            return f ? v() : null; if (f && h && ("HUY" === h.trangThai || "XONG" === h.trangThai))
            return v(); var b = h && h.chapNhan; if (h && "CHO_CHAP_NHAN" === h.trangThai && b)
            return u(b.den, b.den - n.CHAP_NHAN_MS, 5e3), c.label = "Chấp nhận trận đấu", c.sub = d + s, c.btn = b.toi ? "✓ Chờ người chơi khác" : 'Bấm "Chơi luôn!"', c; if (h && "CHIA_DOI" === h.trangThai && h.chiaDen)
            return u(h.chiaDen, h.chiaDen - n.CHIA_DOI_MS, 5e3), c.label = "Đang chia đội", c.sub = d + s, c.btn = "Cân theo cảnh giới", c; if ("CHAP_NHAN" === r.giaiDoan || "CHIA_DOI" === r.giaiDoan || "MAN_CHO" === r.giaiDoan || "CHUAN_BI" === r.giaiDoan) {
            if (h && "HUY" === h.trangThai)
                return c.label = "Kỳ này nghỉ", c.btn = "Không vào trận", c;
            var p = "CHUAN_BI" === r.giaiDoan;
            return u(p ? r.khoiLuc : r.vaoLuc, r.batDauLuc, 1e4), c.label = p ? "Trận bắt đầu sau" : "Đang vào trận", c.sub = d + s, c.btn = "Đang vào trận", c;
        } return h && "HUY" === h.trangThai ? (c.label = "Kỳ này nghỉ", c.btn = "Không ghép được trận", c) : null; }, a.treXin = function (t, n, a) { var e = n - t.moDangKyLuc; return e >= 0 && e < 3e3 ? Math.floor(6e3 * a) : 0; }, a.updateToast = function () { if (e.toast) {
            var i, o = q(), r = a.st && (a.st.local || nativeHuman(a.st)) ? { id: a.st.lich.id, batDauLuc: o + 15e5, moDangKyLuc: o - 1e4 } : n.lich(o), d = R(), c = a.st && a.st.local ? localToast(a.st, o, d) : nativeHuman(a.st) ? humanToast(a.st, o, d) : t.Gateway && t.Gateway.ready && (i = F()) && i.realmId && n.bangCua(i.realmId).bang ? a.toastModel(r, a.st, o, d) : null;
            c && l.suat !== c.id && (l.suat = c.id, l.thuGon = function (t) { try {
                return window.localStorage.getItem(h) === t;
            }
            catch (t) {
                return !1;
            } }(c.id), l.key = "", l.xinLuc = Date.now() + a.treXin(r, o, Math.random())), !l.xinLuc || Date.now() < l.xinLuc || (l.xinLuc = 0, W("xem"));
            var u = !!c && !a.open;
            if (e.toast.classList.toggle("hidden", !u), u) {
                var s = [c.sub, c.label, c.clock, c.btn, c.act, c.why, l.thuGon, c.urgent].join("|");
                s !== l.key && (l.key = s, e.toast.classList.toggle("min", l.thuGon), e.toast.classList.toggle("urgent", c.urgent), e.toastCard.classList.toggle("hidden", l.thuGon), e.toastPill.classList.toggle("hidden", !l.thuGon), V(e.toastPillClock, c.clock || "Tam Lộ"), V(e.toastSub, c.sub), V(e.toastLabel, c.label), V(e.toastClock, c.clock), V(e.toastMsg, c.why), e.toastMsg.classList.toggle("hidden", !c.why), e.toastAct.dataset.act = c.act || "", e.toastAct.textContent = c.btn, e.toastAct.disabled = !c.act, e.toastAct.classList.toggle("main", !!c.act), e.toastAct.classList.toggle("done", !c.act), function () { var t = e.toast, n = document.getElementById("hud-right"), a = n && n.getBoundingClientRect(), i = window.innerWidth; if (!a || !a.width)
                    return t.style.top = "12px", void (t.style.right = "12px"); var o = document.getElementById("party-hud"), r = o && !o.classList.contains("hidden") && o.getBoundingClientRect(); r && r.width && r.top < a.bottom && r.right <= a.left + 1 && (a = { left: r.left, top: a.top, right: a.right, bottom: a.bottom, width: a.width }); var h, l, d = t.getBoundingClientRect().width || 196; a.left - 8 - d >= 8 ? (h = Math.round(a.top), l = Math.round(i - a.left + 8)) : (h = Math.round(a.bottom + 6), l = Math.round(i - a.right)); var c = 0; ["dh-toast", "tmc-toast", "ct-toast"].forEach(function (t) { var n = document.getElementById(t); if (n && !n.classList.contains("hidden")) {
                    var a = n.getBoundingClientRect();
                    a.width && (c = Math.max(c, a.bottom + 6));
                } }), c && (h = Math.max(h, Math.round(c))), t.style.top = h + "px", t.style.right = l + "px"; }());
            }
        } };
        var v = { GHI_DANH: "Đã ghi danh", CHO_GHEP: "Đang ghép người chơi", CHO_CHAP_NHAN: "Chờ chấp nhận trận", CHIA_DOI: "Đang chia đội", MAN_CHO: "Đang tải vào trận", CHUAN_BI: "Đang chuẩn bị trận", DANG_DAU: "Đang trong trận", XONG: "Đã xong kỳ này", HUY: "Kỳ này nghỉ" }, b = { CHUA_MO: "Chưa mở sổ", DANG_KY: "Đang nhận ghi danh", CHAP_NHAN: "Đang chấp nhận trận đấu", CHIA_DOI: "Đang chia đội", MAN_CHO: "Đang vào trận", CHUAN_BI: "Đang vào trận", DANG_DAU: "Đang diễn ra" };
        a._veTamTru = ft, a.drawGround = function (a, e, i, o) { if (j() && t.TamLoVe && (function (a, e, i, o) { var r = t.TileMap, h = t.CONFIG.TILE, l = r && r.data && r.data.ground; if (l && t.Renderer) {
            var d, c, u, s, g, m, f = t.Renderer.w, v = t.Renderer.h, b = Math.max(0, Math.floor(e / h)), p = Math.max(0, Math.floor(i / h)), y = Math.min(r.width - 1, Math.floor((e + f) / h)), x = Math.min(r.height - 1, Math.floor((i + v) / h)), T = !!(t.TamLoArt && t.TamLoArt.dangDung && t.TamLoArt.dangDung(r) && t.TamLoArt.tl.S && t.TamLoArt.tl.S.xong);
            for (c = p; !T && c <= x; c++)
                for (m = l[c], d = b; d <= y; d++)
                    if (s = d * h - e, g = c * h - i, "f" === (u = m.charAt(d))) {
                        var k = .5 * Math.sin(1.6 * o + .9 * d + .55 * c) + .5;
                        a.fillStyle = "rgba(52,128,196," + (.5 + .1 * k).toFixed(2) + ")", a.fillRect(s, g, h, h), a.fillStyle = "rgba(210,240,255," + (.1 + .18 * k).toFixed(2) + ")", a.fillRect(s + (7 * d + 3 * c + Math.floor(2 * o)) % 24, g + (5 * d + 11 * c) % 26, 7, 1), a.fillRect(s + (13 * d + 5 * c + Math.floor(3 * o)) % 22, g + (3 * d + 7 * c) % 28, 5, 1);
                    }
                    else if ("y" === u)
                        a.fillStyle = "rgba(70,140,190,0.16)", a.fillRect(s, g, h, h);
                    else if ("p" === u) {
                        var C = .3 + .06 * Math.sin(1.2 * o + .7 * d + c);
                        a.fillStyle = "rgba(40,24,70," + C.toFixed(2) + ")", a.fillRect(s, g, h, h);
                    }
                    else if ("s" === u) {
                        var L = d < 56 && c > 56;
                        a.fillStyle = L ? "rgba(60,120,220,0.20)" : "rgba(220,70,50,0.20)", a.fillRect(s, g, h, h);
                    }
            for (var M = 0; M < 2; M++) {
                var w = n.SUOI[M], D = n.SUOI_R * h, N = w.x * h - e, H = w.y * h - i;
                if (!(N + D < 0 || N - D > f || H + D < 0 || H - D > v)) {
                    var A = t.TamLoVe.pal(M), S = .5 + .5 * Math.sin(2 * o + M);
                    if (!T) {
                        var I = a.createRadialGradient(N, H, .15 * D, N, H, D);
                        I.addColorStop(0, A.glow + (.34 + .1 * S).toFixed(2) + ")"), I.addColorStop(1, A.glow + "0.02)"), a.fillStyle = I, a.beginPath(), a.ellipse(N, H, D, .78 * D, 0, 0, 2 * Math.PI), a.fill();
                    }
                    a.strokeStyle = A.glow + (.55 + .25 * S).toFixed(2) + ")", a.lineWidth = 2, a.beginPath(), a.ellipse(N, H, D, .78 * D, 0, 0, 2 * Math.PI), a.stroke(), a.beginPath(), a.ellipse(N, H, .62 * D, .48 * D, 0, 0, 2 * Math.PI), a.stroke();
                }
            }
        } }(a, e, i, o), !(r.doi < 0))) {
            var h, l = t.Gateway, d = F();
            if (ft(a, e, i, o, d, "nen"), l && l.remotes)
                for (h in l.remotes) {
                    var c = l.remotes[h], u = r.doiCua[h];
                    c && void 0 !== u && !c.downed && s(c.x, c.y, u, !1);
                }
            d && !d.downed && s(d.x, d.y, r.doi, !0);
        } function s(n, o, r, h) { var l = t.TamLoVe.pal(r), d = Math.round(n - e), c = Math.round(o - i - 1); a.save(), a.lineWidth = h ? 2 : 1.5, a.strokeStyle = l.glow + (h ? "0.95)" : "0.8)"), a.fillStyle = l.glow + (h ? "0.22)" : "0.14)"), a.beginPath(), a.ellipse(d, c, h ? 14 : 12, h ? 5.5 : 4.8, 0, 0, 2 * Math.PI), a.fill(), a.stroke(), a.restore(); } };
        var p = null, y = ["#0f2a18", "#17401f", "#215828", "#2e7433", "#40923c", "#5cb34c", "#84d466", "#b8f28f"];
        a.veOBui = function (t, a, e, i, o, r) { pt(); var h = n.O, l = (7 * a + 13 * e + a * e % 5 >>> 0) % 8, d = (37 * a + 91 * e) % 100 / 100 * 6.28; t.drawImage(p[l], Math.round(a * h - 8 + Math.round(.8 * Math.sin(1.7 * r + d)) - i), Math.round((e + 1) * h - 42 - o)); };
        var x = null, T = [], k = null;
        a.depthItems = function (a) { if (j() && n.NHIN && t.Camera && t.Renderer) {
            pt(), k || (k = new Array(n.W * n.H)), function () { var a, e, i = n.NHIN, o = t.Gateway, h = F(), l = n.O; for (x || (x = new Uint8Array(n.W * n.H)), e = 0; e < T.length; e++)
                x[T[e]] = 0; function d(t, a) { var e = Math.floor(t / l), o = Math.floor(a / l); if (!(e < 0 || o < 0 || e >= n.W || o >= n.H)) {
                var r = o * n.W + e;
                2 !== i.luoi[r] || x[r] || (x[r] = 1, T.push(r));
            } } if (T.length = 0, !h || h.downed || r.xem || d(h.x, h.y), o && o.remotes)
                for (a in o.remotes) {
                    var c = o.remotes[a];
                    c && c.seen && !c.downed && d(c.x, c.y);
                } }();
            for (var e = n.NHIN, i = n.O, o = t.Camera.renderX(), h = t.Camera.renderY(), l = t.Renderer.w, d = t.Renderer.h, c = Math.max(0, Math.floor(o / i) - 1), u = Math.min(n.W - 1, Math.floor((o + l) / i) + 1), s = Math.max(0, Math.floor(h / i) - 1), g = Math.min(n.H - 1, Math.floor((h + d) / i) + 2), m = s; m <= g; m++)
                for (var f = c; f <= u; f++) {
                    var v = m * n.W + f;
                    2 === e.luoi[v] && a.push(k[v] || (k[v] = yt(v, f, m)));
                }
        } }, a.drawFront = function (n, a, e, i) { if (j() && t.TamLoVe) {
            var o = F();
            r.doi >= 0 && ft(n, a, e, i, o, "tren"), t.TamLoVe.veFx(n, a, e, i), r.an && o && !o.downed && function (n, a, e, i, o) { var r = Math.round(a.x - e), h = Math.round(a.y - 92 - i + 1.2 * Math.sin(2.4 * o)); t.Pixel.text(n, r, h, "ẨN", "#b6f09a", "#000000", "700 8.4px " + t.Pixel.MAP_FONT, "center"); }(n, o, a, e, i);
        } };
        var C = null, L = null, M = 0, w = 0, D = Object.create(null), N = 0, H = 0, A = -1, S = -2, I = new Float32Array(430), _ = new Float32Array(430);
        a.drawSuong = function (a, e, i) { var o = F(); if (!(!j() || r.doi < 0 && !r.xem) && o && t.Renderer && t.Renderer.w && n.NHIN) {
            var h = t.Renderer.w, l = t.Renderer.h, d = n.TAM_NHIN, c = Math.ceil(h / 3) + 1 + 16, u = Math.ceil(l / 3) + 1 + 16, s = t.Game && t.Game.time || 0, g = !1;
            C && M === c && w === u || (C = mt(c, u), L = C.getContext("2d"), M = c, w = u, g = !0), (g || S !== r.doi || !(s - A >= 0 && s - A < 1 / (r.xem ? 20 : 40)) || Math.abs(e - 24 - N) > 21 || Math.abs(i - 24 - H) > 21) && (function (n, a, e, i, o, h) { var l = L; N = a, H = e, l.setTransform(1, 0, 0, 1, 0, 0), l.globalCompositeOperation = "source-over", l.clearRect(0, 0, i, o), l.fillStyle = "rgba(6,9,20,0.66)", l.fillRect(0, 0, i, o), l.globalCompositeOperation = "destination-out", r.xem || n.downed && r.guc || xt(l, n.x, n.y, h.nguoi, a, e, 20); var d, c = t.Gateway; if (c && c.remotes)
                for (d in c.remotes) {
                    var u = c.remotes[d];
                    u && !u.downed && (r.xem ? void 0 !== r.doiCua[d] : r.doiCua[d] === r.doi) && xt(l, u.x, u.y, h.nguoi, a, e, 20);
                } for (var s = t.SceneWorld && t.SceneWorld.enemies || [], g = 0; g < s.length; g++) {
                var m = s[g];
                if (m && !m.dead && !m.xa && m.def && m.def.tamLo && (r.xem ? 0 === m.tm || 1 === m.tm : m.tm === r.doi)) {
                    var f = m.def.tamLo.ve;
                    "linh" === f ? xt(l, m.x, m.y, h.linh, a, e, 14) : "tru" === f ? xt(l, m.x, m.y, h.tru, a, e, 36) : "nha" === f && xt(l, m.x, m.y, h.nha, a, e, 36);
                }
            } l.setTransform(1, 0, 0, 1, 0, 0), l.globalCompositeOperation = "source-over"; }(o, e - 24, i - 24, c, u, d), A = s, S = r.doi);
            var m = a.imageSmoothingEnabled;
            a.imageSmoothingEnabled = !0, a.drawImage(C, 0, 0, c, u, N - e, H - i, 3 * c, 3 * u), a.imageSmoothingEnabled = m;
        } };
        var E = null, G = "", B = { ".": "#2e5a2c", ",": "#336330", '"': "#2a5228", d: "#a48a5c", D: "#8f7850", s: "#6c6a62", f: "#3f86a8", y: "#8c9a86", p: "#4a3d5c", C: "#3a3834", "#": "#4a4a4a", T: "#1c3a1e", U: "#20421f", P: "#17331f", B: "#244a26", R: "#6a665c", F: "#10281a", g: "#2fae4c", X: "#8a7a66", W: "#2a5f9a" }, O = null;
        a.veTieuDo = function (a, e, i, o) { if (!j())
            return !1; var h = t.TileMap; if (!h || !h.width)
            return !1; !function () { var t = document.getElementById("minimap"); if (t) {
            O || (O = { w: t.width, h: t.height });
            var n = Math.max(60, Math.round(1.125 * (t.clientWidth || 160))), a = Math.max(45, Math.round(1.125 * (t.clientHeight || 120)));
            t.width === n && t.height === a || (t.width = n, t.height = a);
        } }(); var l = document.getElementById("minimap"), d = l ? l.width : e, c = l ? l.height : i, u = t.CONFIG.TILE, s = Math.min(d / h.width, c / h.height), g = (d - h.width * s) / 2, m = (c - h.height * s) / 2, f = t.TamLoArt && t.TamLoArt.tl && t.TamLoArt.tl.S && t.TamLoArt.tl.S.lod, v = h.data.id + ":" + h.width + "x" + h.height + (f ? ":tranh" : ""); E && G === v || (E = f || function (t) { var n = t.data && t.data.ground, a = mt(t.width, t.height), e = a.getContext("2d"); if (!n)
            return a; for (var i = 0; i < t.height; i++)
            for (var o = n[i] || "", r = 0; r < t.width; r++)
                e.fillStyle = B[o.charAt(r)] || "#2e5a2c", e.fillRect(r, i, 1, 1); return [[1.5, 85, 27, 110.5, "rgba(70,140,255,0.28)"], [85, 1.5, 110.5, 27, "rgba(255,90,70,0.28)"]].forEach(function (t) { e.fillStyle = t[4], e.fillRect(t[0], t[1], t[2] - t[0], t[3] - t[1]); }), a; }(h), G = v), a.clearRect(0, 0, d, c), a.save(), a.translate(g, m), a.imageSmoothingEnabled = !!f, a.drawImage(E, 0, 0, h.width * s, h.height * s), a.imageSmoothingEnabled = !1; var b = t.TamLoVe ? t.TamLoVe.pal(0) : { chinh: "#3d83e6" }, p = t.TamLoVe ? t.TamLoVe.pal(1) : { chinh: "#e5543d" }, y = s / u; function x(t) { return 0 === t ? b.chinh : 1 === t ? p.chinh : "#e8d08a"; } function T(t, n, e, i) { a.fillStyle = e, a.beginPath(), a.arc(t * y, n * y, i, 0, 2 * Math.PI), a.fill(); } var k, C, L = t.SceneWorld && t.SceneWorld.enemies || []; for (k = 0; k < L.length; k++)
            if ((C = L[k]) && C.def && C.def.tamLo && !C.xa) {
                var M = C.def.tamLo.ve;
                if ("tru" === M || "nha" === M) {
                    var w = "nha" === M;
                    if (C.dead) {
                        a.strokeStyle = "rgba(0,0,0,0.7)", a.lineWidth = 1, a.beginPath(), a.moveTo(C.x * y - 2, C.y * y - 2), a.lineTo(C.x * y + 2, C.y * y + 2), a.moveTo(C.x * y + 2, C.y * y - 2), a.lineTo(C.x * y - 2, C.y * y + 2), a.stroke();
                        continue;
                    }
                    var D = w ? 7 : 4;
                    a.fillStyle = "#10100e", a.fillRect(C.x * y - D / 2 - 1, C.y * y - D / 2 - 1, D + 2, D + 2), a.fillStyle = x(C.tm), a.fillRect(C.x * y - D / 2, C.y * y - D / 2, D, D), !w && C.kh && (a.fillStyle = "rgba(255,255,255,0.45)", a.fillRect(C.x * y - 1, C.y * y - 1, 2, 2));
                }
                else {
                    if (C.dead)
                        continue;
                    "linh" === M ? T(C.x, C.y, x(C.tm), 1.3) : C.def.tamLo.to ? T(C.x, C.y, "baron" === C.def.tamLo.loai ? "#d9a8ff" : "#ffb070", 3.2) : T(C.x, C.y, "#e8d08a", 1.5);
                }
            } var N = r.nhip; if (N) {
            var H = n.HO_BARON, A = n.HO_RONG;
            a.globalAlpha = .9, N.baron.song || (a.fillStyle = "#6a4a80", a.beginPath(), a.arc(H.x * s, H.y * s, 3, 0, 2 * Math.PI), a.fill()), N.rong.song || (a.fillStyle = "#80502a", a.beginPath(), a.arc(A.x * s, A.y * s, 3, 0, 2 * Math.PI), a.fill()), a.globalAlpha = 1;
        } var S, I = t.Gateway; if (I && I.remotes)
            for (S in I.remotes) {
                var _ = I.remotes[S], P = r.doiCua[S];
                _ && void 0 !== P && (a.fillStyle = "#0a0a0a", a.beginPath(), a.arc(_.x * y, _.y * y, 3.4, 0, 2 * Math.PI), a.fill(), a.fillStyle = _.downed ? "#777" : x(P), a.beginPath(), a.arc(_.x * y, _.y * y, 2.5, 0, 2 * Math.PI), a.fill());
            } var R = r.xem && r.theo && !r.camTu && I && I.remotes ? I.remotes[r.theo] : null; return R && (a.strokeStyle = "#ffffff", a.lineWidth = 1.2, a.beginPath(), a.arc(R.x * y, R.y * y, 4.6, 0, 2 * Math.PI), a.stroke()), o && (r.xem || (a.fillStyle = "#080b08", a.beginPath(), a.arc(o.x * y, o.y * y, 4, 0, 2 * Math.PI), a.fill(), a.fillStyle = "#ffffff", a.beginPath(), a.arc(o.x * y, o.y * y, 2.6, 0, 2 * Math.PI), a.fill(), a.fillStyle = r.doi >= 0 ? x(r.doi) : "#fff", a.beginPath(), a.arc(o.x * y, o.y * y, 1.3, 0, 2 * Math.PI), a.fill()), t.Camera && t.Renderer && t.Camera.renderX && (a.strokeStyle = "rgba(255,255,255,0.55)", a.lineWidth = 1, a.strokeRect(t.Camera.renderX() * y, t.Camera.renderY() * y, t.Renderer.w * y, t.Renderer.h * y))), a.restore(), !0; };
    }
    function P() { return { ghep: null, doi: -1, doiCua: Object.create(null), ten: Object.create(null), canh: Object.create(null), nhip: null, bang: [], buff: [], guc: null, an: !1, hoiThanh: null, khoi: !1, ketqua: null, banner: null, mapTruoc: "", bangMo: !1, muiTen: 0, dh: null, dhLai: 0, dhHoi: 0, xem: !1, theo: null, camTu: null, daNhay: !1 }; }
    function R() { var n = t.SceneWorld && t.SceneWorld.map; return n && n.data && n.data.id || ""; }
    function q() { return Date.now() + i; }
    function U(t) { if (t > 0) {
        var n = t - Date.now();
        if (!o || Math.abs(n - i) > 4e3)
            return i = n, void (o = !0);
        i += .2 * (n - i);
    } }
    function X(t) { return n.dem(t); }
    function W(n, a, e) { t.Gateway && t.Gateway.tamLo && t.Gateway.tamLo(n, a, e); }
    function K(t) { return document.querySelector(t); }
    function V(t, n) { t && t.textContent !== n && (t.textContent = n); }
    function F() { return t.SceneWorld && t.SceneWorld.player; }
    function Y(n, a) { t.Audio && t.Audio.play && t.Audio.play(n, a ? { gain: a } : void 0); }
    function j() { return R() === n.MAP; }
    function Q(t) { return Math.max(0, Math.ceil(t / 1e3)); }
    function z(n) { var a = n && t.realmById ? t.realmById(n) : null; return a ? a.name : ""; }
    function J(t, a, e) { var i = n.DOI[t]; return { doiThu: !a, doSat: !1, coDich: !a, bar: !0, barW: 24, barH: 3, frame: i.khung, barNen: "#1d1719", barMau: i.thanh, barSang: i.thanhSang, nameColor: e ? "#9aa3ad" : i.mau, co: s[t] }; }
    function Z(n) { "ghi_danh" === n ? W("ghiDanh") : "huy" === n ? W("huy") : "roi" === n ? W("roi") : "chap_nhan" === n ? t.TamLoCho && t.TamLoCho.chapNhan ? t.TamLoCho.chapNhan() : W("chapNhan", {}) : "xem" === n && a.show("xem"); }
    function $() { W("bxh", {}, function (a) { a && a.ok && (m = a, function () { var t = K("#tl-bxh"); if (t)
        if (t.innerHTML = "", m) {
            var a = m.me || {}, e = document.createElement("div");
            if (e.className = "tl-tom", e.textContent = a.tran ? "Hạng " + (a.hang || "—") + " / " + (m.soNguoi || 0) + " · " + a.tong + " điểm · " + a.thang + " thắng, " + a.thua + " thua" + (a.hoa ? ", " + a.hoa + " hoà" : "") : "Đạo hữu chưa có trận nào. Thắng một trận để lên bảng.", t.appendChild(e), t.appendChild(tt("tl-dau", [["#", "h"], ["Đạo hiệu", "t"], ["Điểm", "n"], ["T–B", "n"], ["Hạ", "n"]])), !m.ds || !m.ds.length) {
                var i = document.createElement("div");
                return i.className = "tl-rong", i.textContent = "Bảng còn trống — chưa ai xong trận nào.", void t.appendChild(i);
            }
            m.ds.forEach(function (n) { t.appendChild(tt("h" + Math.min(n.hang, 4) + (n.la ? " la" : ""), [[String(n.hang), "h"], [n.ten || "—", "t"], [String(n.tong), "n"], [n.thang + "–" + n.thua, "n"], [String(n.ha), "n"]])); }), a.hang > (m.ds || []).length && t.appendChild(tt("la ngoai", [[String(a.hang), "h"], ["Đạo hữu", "t"], [String(a.tong), "n"], [a.thang + "–" + a.thua, "n"], [String(a.ha), "n"]]));
            var o = document.createElement("div");
            o.className = "tl-ghi", o.textContent = "Xếp theo tổng điểm tích luỹ (tiêu điểm ở quầy không làm tụt hạng), rồi số trận thắng, số hạ. Bảng hiện top " + n.BXH_HANG + ".", t.appendChild(o);
        }
        else
            t.textContent = "Đang tải…"; }(), function () { var a = K("#tl-quay"); if (a)
        if (a.innerHTML = "", m) {
            var e = 0 | (m.me || {}).diem, i = document.createElement("div");
            i.className = "tl-tom", i.textContent = "Đang có " + e + " " + n.DIEM_TEN + " · thắng +" + n.THUONG_THANG.diem + ", thua / hoà +" + n.THUONG_THUA.diem + ".", a.appendChild(i), n.QUAY_DOI.forEach(function (n) { var i = t.ITEMS && t.ITEMS[n.id] || { name: n.id }, o = document.createElement("div"); o.className = "tl-mon"; var r = document.createElement("canvas"); r.width = r.height = 16; var h = i.icon || n.id; t.drawItemIcon && (t.drawItemIcon(r.getContext("2d"), h, 0, 0, 16), t.sharpenItemIcon && t.sharpenItemIcon(r, h)), o.appendChild(r); var l = document.createElement("div"); l.className = "tl-mon-ten"; var d = document.createElement("b"); d.textContent = i.name + (n.khoa ? " (khoá)" : ""); var c = document.createElement("small"); c.textContent = n.gia + " điểm" + (n.khoa ? " · không giao dịch, vẫn ghép chung với mảnh thường" : ""), l.appendChild(d), l.appendChild(c), o.appendChild(l); var u = Math.min(99, Math.floor(e / n.gia)), s = document.createElement("button"); if (s.type = "button", s.className = "btn-sub tl-doi-nut", s.textContent = "Đổi", s.disabled = u < 1, s.addEventListener("click", function () { nt(n.id, 1); }), o.appendChild(s), u > 1) {
                var g = document.createElement("button");
                g.type = "button", g.className = "btn-sub tl-doi-nut", g.textContent = "x" + u, g.title = "Đổi hết: " + u * n.gia + " điểm", g.addEventListener("click", function () { nt(n.id, u); }), o.appendChild(g);
            } a.appendChild(o); });
            var o = document.createElement("div");
            o.className = "tl-ghi", o.textContent = "Điểm cất ở máy chủ, không mất khi đổi máy. Đổi ở đâu cũng được.", a.appendChild(o);
        }
        else
            a.textContent = "Đang tải…"; }()); }); }
    function tt(t, n) { var a = document.createElement("div"); return a.className = "tl-hang " + (t || ""), n.forEach(function (t) { var n = document.createElement("span"); n.textContent = t[0], n.className = t[1], a.appendChild(n); }), a; }
    function nt(n, a) { W("doi", { id: n, n: a }, function (n) { if (!n || !n.ok)
        return t.Audio && t.Audio.play("deny"), void (t.HUD && t.HUD.setCaption && t.HUD.setCaption(n && (n.why || n.msg) || "Không đổi được.")); t.Audio && t.Audio.play("coin"), n.toast && t.HUD && t.HUD.setCaption && t.HUD.setCaption(n.toast), t.HUD && t.HUD.renderBag && t.HUD.renderBag(), $(); }); }
    function at() { c = Date.now(), W("dsXem", {}, function (t) { t && t.ok && t.xem && (t.xem.serverNow && U(t.xem.serverNow), d = t.xem, a.xemMoi = { ky: t.xem.ky, so: (t.xem.ds || []).length }, function () { var t = K("#tl-xem-ds"); if (t)
        if (t.innerHTML = "", d) {
            var a = d.ds || [], e = q(), i = document.createElement("div");
            i.className = "tl-tom", i.textContent = d.why || (a.length ? "Ba trận mạnh nhất đang đấu." : "Chưa có trận nào đang đấu."), t.appendChild(i), a.forEach(function (a) { var i = d.dangXem === a.id, o = a.soXem >= a.toiDa, r = document.createElement("div"); r.className = "tl-xem-tran" + (i ? " dang" : ""); var h = '<div class="tl-xem-dau"><b>#' + a.hang + "</b><span>" + ct(a.tenBang || "") + " · trận " + a.soTran + "</span><i>" + ("DANG_DAU" === a.trangThai ? X(Math.max(0, e - a.t0)) : "Chuẩn bị") + "</i></div>"; [0, 1].forEach(function (t) { h += '<div class="tl-xem-doi d' + t + '"><b>' + ct(n.DOI[t].ten) + " " + (a.ha ? a.ha[t] : 0) + "</b><span>" + (a.doi[t] || []).map(ct).join(", ") + "</span></div>"; }), h += '<div class="tl-xem-chan"><small>Trụ ' + (a.tru ? a.tru[0] + "–" + a.tru[1] : "0–0") + " · " + a.soXem + ' người xem</small><button type="button" class="tl-xem-nut" data-xem="' + ct(a.id) + '"' + (i || o || d.why ? " disabled" : "") + ">" + (i ? "Đang xem" : o ? "Đủ người" : "Xem") + "</button></div>", r.innerHTML = h, t.appendChild(r); });
        }
        else
            t.textContent = "Đang tải…"; }()); }); }
    function et(t) { r.doiCua && void 0 !== r.doiCua[t] && (r.theo = t, r.camTu = null, it(!0), r.bangMo && ut()); }
    function it(n) { var a = F(); if (a) {
        var e, i;
        if (r.camTu)
            e = r.camTu.x, i = r.camTu.y;
        else {
            var o = r.theo && t.Gateway && t.Gateway.remotes && t.Gateway.remotes[r.theo];
            if (!o || "number" != typeof o.x || "number" != typeof o.y)
                return;
            e = o.x, i = o.y;
        }
        r.daNhay || (r.daNhay = !0, n = !0), a.x = e, a.y = i;
        var h = t.SceneWorld && t.SceneWorld.map;
        n && t.Camera && t.Camera.snapTo && t.Renderer && h && t.Camera.snapTo(e, i, t.Renderer.w, t.Renderer.h, h.pxWidth, h.pxHeight);
    } }
    function ot() { r.ghep && r.ghep.local ? ht("Thử luyện Tam Lộ cục bộ", "Chín vệ binh → ba trụ → nhà chính · ba mạng") : ht("Đội " + (n.DOI[r.doi] || n.DOI[0]).ten, "Phá nhà chính địch · lính ra sau 15 giây kể từ lúc khởi trận"); }
    function rt() { j() && r.ghep && !r.khoi && ot(); }
    function ht(t, n) { e.banner && t && (r.banner = { han: Date.now() + 3800 }, e.banner.querySelector("strong").textContent = t, e.banner.querySelector("small").textContent = n || "", e.banner.classList.remove("hidden"), e.banner.classList.remove("pop"), e.banner.offsetWidth, e.banner.classList.add("pop")); }
    function lt(t, n) { if (e.bao && t) {
        var a = document.createElement("div");
        for (a.className = "tl-tin " + (n || "info"), a.textContent = t, e.bao.appendChild(a); e.bao.children.length > 5;)
            e.bao.removeChild(e.bao.firstChild);
        setTimeout(function () { a.parentNode && a.parentNode.removeChild(a); }, 8e3);
    } }
    function dt() { document.body && (document.body.classList.toggle("tl-tran", j()), document.body.classList.toggle("tl-xem", j() && !!r.xem)); }
    function ct(t) { return String(t).replace(/[&<>"]/g, function (t) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[t]; }); }
    function ut() { if (e.bang) {
        var t = j() && r.bangMo && r.ghep;
        if (e.bang.classList.toggle("hidden", !t), t) {
            var a = "<table><thead><tr><th>Đạo hữu</th><th>Hạ</th><th>Gục</th><th>Góp</th></tr></thead><tbody>";
            [0, 1].forEach(function (t) { var e = n.DOI[t]; a += '<tr class="tl-bang-doi d' + t + '"><td colspan="4">' + e.ten + (t === r.doi ? " (ta)" : "") + "</td></tr>", r.bang.filter(function (n) { return n.doi === t; }).forEach(function (n) { a += '<tr class="d' + t + (n.song ? "" : " chet") + (r.xem && n.id === r.theo && !r.camTu ? " theo" : "") + '"' + (r.xem ? ' data-id="' + ct(n.id) + '"' : "") + "><td>" + ct(n.ten) + (n.rot ? " <small>(rớt mạng)</small>" : "") + "<small> " + ct(z(n.canh)) + "</small></td><td>" + n.ha + "</td><td>" + n.chet + "</td><td>" + n.tro + "</td></tr>"; }); }), a += "</tbody></table>", e.bang.innerHTML = a;
        }
    } }
    function st(t) { l.thuGon = !!t; try {
        t && l.suat ? window.localStorage.setItem(h, l.suat) : window.localStorage.removeItem(h);
    }
    catch (t) { } l.key = "", a.updateToast(); }
    function localToast(st, now, map) {
        if (map === n.MAP || !t.Gateway || !t.Gateway.ready || st.trongTran) return null;
        return { id: st.lich.id, sub: "Thử luyện NPC cục bộ", label: "Tam Lộ mở cả ngày", clock: String(st.remaining || 0) + " lượt", fill: 0, urgent: false, act: st.duDieuKien ? "ghi_danh" : null, btn: st.duDieuKien ? "Vào thử luyện" : "Chưa đủ điều kiện", why: st.tuCachWhy || "Một người · chín vệ binh, ba trụ, nhà chính" };
    }
    function localPanel(st) {
        e.training && e.training.classList.add("hidden");
        V(e.phase, "THỬ LUYỆN NPC CỤC BỘ"); V(e.clock, "Mở cả ngày");
        var kicker = e.panel.querySelector(".sheet-kicker"); kicker && V(kicker, "MỘT NGƯỜI · BA CHẶNG");
        e.hdNut && e.hdNut.classList.add("hidden");
        var lines = [st.rules || "", "Còn " + (st.remaining || 0) + " lượt hôm nay.", "Xếp Hạng chỉ ghi các lượt thử luyện NPC cục bộ; tiêu Điểm Tam Lộ không làm giảm điểm tích lũy."];
        st.tuCachWhy && !st.trongTran && lines.push(st.tuCachWhy);
        var key = lines.join("\u0001"); if (e.info._h !== key) { e.info._h = key; e.info.innerHTML = ""; lines.forEach(function (text) { var row = document.createElement("div"); row.textContent = text; e.info.appendChild(row); }); }
        var inside = st.trongTran && j(), canEnter = !st.trongTran && st.duDieuKien;
        e.act.dataset.act = inside ? "roi" : canEnter ? "ghi_danh" : "";
        V(e.act, inside ? r.xem ? "Thôi Xem" : "Về Làng (không thưởng)" : st.trongTran ? "Đang chuyển tới lượt chơi…" : canEnter ? "Vào thử luyện" : st.tuCachWhy || "Chưa đủ điều kiện");
        e.act.disabled = !inside && !canEnter;
    }
    function nativeHuman(st) { return !!(st && st.nativeTamLo && st.human && st.localScheduler && !st.local); }
    function syncHumanPrompt(st) {
        if (!nativeHuman(st) || !t.TamLoCho) return;
        if ("CHO_CHAP_NHAN" === st.trangThai && st.chapNhan) {
            var cn = st.chapNhan;
            t.TamLoCho.nhan({ act: "cn", den: cn.den, tong: cn.tong, da: cn.da, toi: cn.toi, tenBang: st.tenBang });
        }
        else if ("CHIA_DOI" === st.trangThai && st.lich)
            t.TamLoCho.nhan({ act: "chia", den: st.lich.chiaDoiDenLuc, tong: st.queue && st.queue.minimum || 10, tenBang: st.tenBang });
        else if (!st.daGhi) t.TamLoCho.roi();
    }
    function humanModel(st, now) {
        var queue = st.queue || {}, minimum = queue.minimum || 10, count = queue.count || 0, phase = st.trangThai, cn = st.chapNhan, prompt = t.TamLoCho && t.TamLoCho.trangThai && t.TamLoCho.trangThai().cn;
        if (cn && prompt && prompt.den === cn.den && !prompt.ket && !prompt.chia) cn = prompt;
        var model = { id: st.lich.id, sub: "Tam Lộ 5 chọi 5" + (st.tenBang ? " · " + st.tenBang : ""), label: "Ghép người chơi cả ngày", clock: String(st.remaining || 0) + " lượt", fill: 0, urgent: false, act: null, btn: st.tuCachWhy || "Chưa đủ điều kiện", why: st.tuCachWhy || "Đủ " + minimum + " người cùng bảng, cùng khu để mở trận; chưa trừ lượt khi chờ." };
        if (st.trongTran && j()) { model.label = v[phase] || "Đang trong trận"; model.act = "roi"; model.btn = r.xem ? "Thôi Xem" : "Về Làng (rời trận)"; return model; }
        if (!st.daGhi) { if (st.duDieuKien) { model.act = "ghi_danh"; model.btn = "Ghép trận 5 chọi 5"; } return model; }
        model.label = v[phase] || "Đang vào trận";
        if ("CHO_GHEP" === phase) {
            model.clock = count + "/" + minimum; model.act = "huy"; model.btn = "Huỷ ghép trận";
            model.why = "Hàng chờ " + count + "/" + minimum + " người; gom " + Math.round((queue.gatherMs || 5000) / 1e3) + " giây, tự huỷ sau " + Math.round((queue.expiresMs || 120000) / 1e3) + " giây. Chưa trừ lượt.";
        }
        else if ("CHO_CHAP_NHAN" === phase && cn) {
            var left = Math.max(0, cn.den - now); model.clock = X(left); model.urgent = left <= 5000; model.act = cn.toi || !left ? null : "chap_nhan"; model.btn = cn.toi ? "✓ Chờ người chơi khác" : left ? "Chơi luôn!" : "Hết hạn chấp nhận";
            model.why = (cn.da || 0) + "/" + (cn.tong || minimum) + " người đã chấp nhận; chỉ trừ lượt khi đủ người đồng ý.";
        }
        else {
            var end = st.lich && ("CHIA_DOI" === phase ? st.lich.chiaDoiDenLuc : "MAN_CHO" === phase ? st.lich.vaoLuc : "CHUAN_BI" === phase ? st.lich.khoiLuc : 0);
            model.clock = end ? X(Math.max(0, end - now)) : ""; model.btn = model.label; model.why = "Hai đội được cân theo cảnh giới và chiến lực. Giữ kết nối để vào trận.";
        }
        return model;
    }
    function humanToast(st, now, map) {
        return map === n.MAP || st.trongTran || !t.Gateway || !t.Gateway.ready ? null : humanModel(st, now);
    }
    function humanPanel(st) {
        var model = humanModel(st, q()), lines = [st.rules || "5 chọi 5 người thật · ba đường, trụ, lính, rừng, Rồng và Baron.", model.why, "Còn " + (st.remaining || 0) + " lượt hôm nay. Xếp Hạng ghi riêng các trận người chơi; thử luyện một người có bảng riêng."];
        V(e.phase, model.label); V(e.clock, "CHO_GHEP" === st.trangThai ? model.clock + " người" : st.daGhi ? model.clock : "Mở cả ngày");
        var kicker = e.panel.querySelector(".sheet-kicker"); kicker && V(kicker, "5 CHỌI 5 · BA ĐƯỜNG");
        e.hdNut && e.hdNut.classList.toggle("hidden", j());
        var key = lines.join("\u0001"); if (e.info._h !== key) { e.info._h = key; e.info.innerHTML = ""; lines.forEach(function (text) { var row = document.createElement("div"); row.textContent = text; e.info.appendChild(row); }); }
        e.act.dataset.act = model.act || ""; V(e.act, model.btn); e.act.disabled = !model.act;
        if (!e.training) { e.training = document.createElement("button"); e.training.type = "button"; e.training.className = "btn-sub"; e.training.textContent = "Thử luyện một người (NPC)"; e.training.addEventListener("click", function () { W("ghiDanh", { training: true }); }); e.act.parentNode.appendChild(e.training); }
        e.training.classList.toggle("hidden", !!st.daGhi || !!st.trongTran); e.training.disabled = !st.duDieuKien || !!st.daGhi || !!st.trongTran;
    }
    function gt() { if (e.panel && !e.panel.classList.contains("hidden")) {
        if (a.st && a.st.local) { localPanel(a.st); return; }
        if (nativeHuman(a.st)) { humanPanel(a.st); return; }
        e.training && e.training.classList.add("hidden");
        var kicker = e.panel.querySelector(".sheet-kicker"); kicker && V(kicker, "5 CHỌI 5 · BA ĐƯỜNG");
        var t, i, o = a.st, h = q(), l = n.lich(h);
        V(e.phase, b[l.giaiDoan] || l.giaiDoan), e.hdNut && e.hdNut.classList.toggle("hidden", j()), "CHUA_MO" === l.giaiDoan ? (t = l.moDangKyLuc, i = "mở sổ ghi danh") : "DANG_KY" === l.giaiDoan ? (t = l.batDauLuc, i = "chốt sổ và hỏi chấp nhận trận đấu") : "CHAP_NHAN" === l.giaiDoan ? (t = l.chapNhanDenLuc, i = "hết hạn chấp nhận") : "CHIA_DOI" === l.giaiDoan ? (t = l.chiaDoiDenLuc, i = "chia đội xong") : "MAN_CHO" === l.giaiDoan ? (t = l.vaoLuc, i = "vào căn cứ") : "CHUAN_BI" === l.giaiDoan ? (t = l.khoiLuc, i = "khởi trận") : (t = l.ketThucLuc, i = "hết trận"), V(e.clock, X(t - h));
        var d = ["Còn " + X(t - h) + " nữa " + i + ".", "5 chọi 5 chia đội CÂN theo cảnh giới + chiến lực · ba đường, trụ, lính, bãi rừng, Rồng, Baron · chỉ thấy kẻ địch trong tầm nhìn của đội · hạ địch được Sát Khí.", "Mở " + n.moTaLich() + " (chốt sổ sau " + n.PHUT_GHEP + " phút). Giữ nguyên trang bị, dùng chiêu như thường, chỉ cấm đả tọa · tối đa 25 phút.", 'Chốt sổ xong hiện bảng "Chấp nhận trận đấu" ' + Math.round(n.CHAP_NHAN_MS / 1e3) + ' giây: bấm "Chơi luôn!" để vào trận — không bấm kịp thì mất suất kỳ này (không trừ lượt). Rồi ' + Math.round(n.CHIA_DOI_MS / 1e3) + " giây chia đội: cùng sức gặp nhau, hai đội ngang cảnh giới và chiến lực.", "Phá nhà chính địch để thắng; hết giờ thì so số trụ đã phá, rồi số hạ. Thắng: " + n.THUONG_THANG.linh_thach + " Linh Thạch + " + n.THUONG_THANG.diem + " " + n.DIEM_TEN + " · thua hoặc hoà: một nửa (" + n.THUONG_THUA.linh_thach + " + " + n.THUONG_THUA.diem + "). Treo máy gần hết trận thì không có thưởng."];
        if (o && o.soNguoiBang) {
            var c = function (t) { return o.toiDaBang && o.toiDaBang[t] || (n.toiDa ? n.toiDa(t) : o.toiDa); };
            d.push("Đã ghi danh: Luyện Khí " + (o.soNguoiBang.luyen_khi || 0) + "/" + c("luyen_khi") + " · Trúc Cơ " + (o.soNguoiBang.truc_co || 0) + "/" + c("truc_co") + " (mỗi bảng cần " + o.nguong + " người)."), o.daGhi ? d.push("Đạo hữu: " + (v[o.trangThai] || o.trangThai) + " · bảng " + (o.tenBang || "") + ".") : o.tuCachWhy ? d.push(o.tuCachWhy) : d.push("Bảng của đạo hữu: " + (o.tenBang || "—") + ".");
            var u = o.ketQuaTruoc;
            u && u.bang && ["luyen_khi", "truc_co"].forEach(function (t) { var a = u.bang[t]; a && (a.huy ? d.push("Kỳ trước · " + a.ten + ": huỷ (thiếu người).") : a.tran && a.tran.length && a.tran.forEach(function (t) { d.push("Kỳ trước · " + a.ten + " #" + t.soTran + ": " + (t.thang >= 0 ? n.DOI[t.thang].ten + " thắng" : "hoà") + " (" + t.doi[0].ha + "–" + t.doi[1].ha + " hạ, " + t.doi[0].tru + "–" + t.doi[1].tru + " trụ)"); })); });
        }
        else
            d.push("Đang chờ máy chủ…");
        var s = d.join("");
        if (e.info._h !== s) {
            e.info._h = s, e.info.innerHTML = "";
            for (var g = 0; g < d.length; g++) {
                var m = document.createElement("div");
                m.textContent = d[g], e.info.appendChild(m);
            }
        }
        var f, p = null, y = !0;
        o && o.trongTran && j() ? (p = "roi", y = !1, f = r.xem ? "Thôi Xem" : "Về Làng") : o && o.daGhi ? "DANG_KY" === l.giaiDoan ? (p = "huy", f = "Rút tên khỏi sổ", y = !1) : f = v[o.trangThai] || "Đã ghi danh" : o && "DANG_KY" === l.giaiDoan && o.bang ? (p = "ghi_danh", f = "Ghi Danh", y = !1) : f = "DANG_KY" === l.giaiDoan ? "Chưa đủ tư cách" : "Chưa tới giờ ghi danh", e.act.dataset.act = p || "", V(e.act, f), e.act.disabled = y;
    } }
    function mt(t, n) { var a = document.createElement("canvas"); return a.width = t, a.height = n, a; }
    function ft(a, e, i, o, h, l) { var d = n.LOAI && n.LOAI.tru; if (d && h)
        for (var c = "tren" !== l, u = "nen" !== l, s = d.tam + 12, g = t.SceneWorld && t.SceneWorld.enemies || [], m = .5 + .5 * Math.sin(5 * o), f = 0; f < g.length; f++) {
            var v = g[f];
            if (v && !v.dead && v.def && v.def.tamLo && "tru" === v.def.tamLo.ve) {
                var b = Math.hypot(h.x - v.x, h.y - v.y), p = Math.min(1, 1 - (b - s) / 260);
                if (!(p <= 0)) {
                    var y = 1 === v.tm ? 1 : 0, x = t.TamLoVe.pal(y), T = y !== r.doi;
                    if (T || u) {
                        var k = v.x - e, C = v.y - i, L = b <= s, M = T && v.tlBanMinh && o - v.tlBanMinh < .6 ? 1 - (o - v.tlBanMinh) / .6 : 0;
                        if (a.save(), a.beginPath(), a.arc(k, C, s, 0, 2 * Math.PI), T && c && (a.fillStyle = x.glow + ((L ? .1 + .05 * m : .05) * p + .08 * M).toFixed(3) + ")", a.fill()), u) {
                            var w = T ? L ? 3 : 2 : 1.5;
                            a.lineWidth = w + 2, a.strokeStyle = "rgba(8,6,4," + ((T ? .45 : .3) * p).toFixed(2) + ")", a.stroke(), a.setLineDash && (a.setLineDash(T ? [14, 9] : [6, 10]), a.lineDashOffset = T ? 26 * -o : 0), a.lineWidth = w, a.strokeStyle = x.glow + ((T ? L ? .8 + .2 * m : .75 : .5) * p).toFixed(2) + ")", a.stroke(), M > 0 && (a.setLineDash && a.setLineDash([]), a.lineWidth = 1 + 2 * M, a.strokeStyle = "rgba(255,255,255," + (.7 * M).toFixed(2) + ")", a.stroke());
                        }
                        a.restore();
                    }
                }
            }
        } }
    function vt(t, n, a, e, i, o, r) { function h(n, a, e) { t.fillStyle = e, t.fillRect(n, a, 1, 1); } for (var l = 0; l < o; l++)
        for (var d = 9 / o * (l - (o - 1) / 2) + 1.2 * (n() - .5), c = Math.max(4, Math.round(i - .7 * Math.abs(d) + 3 * (n() - .5))), u = .55 * d, s = 0; s <= c; s++) {
            var g = s / c, m = Math.round(a + .35 * d * (1 - g) + u * g * g), f = e - s, v = Math.min(7, Math.round(1.2 + 4.4 * g + r));
            h(m, f, y[v]), s < .5 * c && h(m + 1, f, y[Math.max(0, v - 1)]);
        } }
    function bt(t) { var n, a, e = mt(24, 22), i = e.getContext("2d"), o = (a = 9103 + 131 * t >>> 0 || 1, function () { return (a = 1664525 * a + 1013904223 >>> 0) / 4294967296; }); function r(t, n, a) { i.fillStyle = a, i.fillRect(t, n, 1, 1); } if (i.fillStyle = "rgba(4,16,8,0.46)", i.fillRect(2, 19, 20, 2), i.fillRect(4, 18, 16, 1), i.fillRect(0, 20, 24, 1), vt(i, o, 6 + 3 * o(), 17, 11 + 2 * o(), 7, 0), vt(i, o, 17 + 3 * o(), 17, 12 + 2 * o(), 7, 0), vt(i, o, 11 + 3 * o(), 18, 10 + 2 * o(), 7, .5), vt(i, o, 5 + 3 * o(), 20, 8 + 2 * o(), 6, 1), vt(i, o, 17 + 3 * o(), 20, 8 + 2 * o(), 6, 1), t % 4 == 1)
        for (n = 0; n < 4; n++) {
            var h = 4 + Math.round(15 * o()), l = 10 + Math.round(7 * o());
            r(h, l, "#e5584e"), r(h, l - 1, "#ff9a8a");
        } if (t % 4 >= 2) {
        var d = t % 4 == 2 ? ["#fff4cc", "#ffd75e", "#ffe9a0"] : ["#ffd1e4", "#f7a0c6", "#fff0f6"];
        for (n = 0; n < 4; n++) {
            var c = 4 + Math.round(15 * o()), u = 6 + Math.round(8 * o()), s = d[n % 3];
            r(c, u, s), r(c - 1, u, s), r(c + 1, u, s), r(c, u - 1, s), r(c, u + 1, "#c8a23a");
        }
    } return function (t) { var n = mt(2 * t.width, 2 * t.height), a = n.getContext("2d"); return a.imageSmoothingEnabled = !1, a.drawImage(t, 0, 0, n.width, n.height), n; }(e); }
    function pt() { if (!p) {
        p = [];
        for (var t = 0; t < 8; t++)
            p.push(bt(t));
    } }
    function yt(t, a, e) { var i = n.O, o = (7 * a + 13 * e + a * e % 5 >>> 0) % 8, r = (37 * a + 91 * e) % 100 / 100 * 6.28; return { y: (e + 1) * i - 3 + ((5 * a + 3 * e) % 3 - 1), fn: function (n, h, l, d) { var c = x && x[t] ? 2 : 1, u = Math.round(Math.sin(d * (c > 1 ? 11 : 1.7) + r) * (c > 1 ? 1.6 : .8)); n.drawImage(p[o], Math.round(a * i - 8 + u - h), Math.round((e + 1) * i - 42 - l)); } }; }
    function xt(t, a, e, i, o, r, h) { var l = n.NHIN, d = (a - o) / 3, c = (e - h - r) / 3, u = i / 3; if (!(d + u < 0 || d - u > M || c + u < 0 || c - u > w)) {
        var s, g = l.daGiac(a, e, i, I, _, 18, 64);
        for (t.setTransform(1, 0, 0, 1, d, c), t.fillStyle = function (t, n) { var a = Math.round(8 * n); if (D[a])
            return D[a]; var e = t.createRadialGradient(0, 0, 0, 0, 0, n); return e.addColorStop(0, "rgba(0,0,0,1)"), e.addColorStop(.58, "rgba(0,0,0,1)"), e.addColorStop(1, "rgba(0,0,0,0)"), D[a] = e; }(t, u), t.beginPath(), s = 0; s < g; s++) {
            var m = (I[s] - a) / 3, f = (_[s] - e + h) / 3;
            s ? t.lineTo(m, f) : t.moveTo(m, f);
        }
        t.closePath(), t.fill();
    } }
}(__ns_);

} catch (err) { __loi_(err); }
