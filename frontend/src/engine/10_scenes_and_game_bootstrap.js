/**
 * Tu Tiên Pixel Online — Clean Modular Game Engine
 * File: 10_scenes_and_game_bootstrap.js
 * Description: Game Loop & Core Bootstrap
 */

window.__ns_ = window.__ns_ || {};
var __ns_ = window.__ns_;
var __loi_ = window.__loi_ || function (err) { console.error("[TuTienEngine Error]", err); };
window.__loi_ = __loi_;

try {
// ============================================================================
// Module #549: Game, scene, init, changeScene
// ============================================================================
!function (n) {
    "use strict";
    var e = n.Game = { scene: null, running: !1, time: 0, paused: !1, crashed: !1, dem: { raf: 0, ve: 0, msCn: 0, msVe: 0 } }, t = 0, i = null, r = 0, o = !1, sceneChange = 0, sceneTimer = null, a = n.Probe || { on: !1, KIND: {}, now: function () { return 0; }, time: function () { }, sample: function () { }, count: function () { }, warn: function () { } };
    var startupPresented = !1;
    function c(t, i) { e.scene && e.scene.exit && e.scene.exit(), n.Input.resetAll(), e.scene = t, t && t.enter && t.enter(i || {}); }
    function u() { !o && e.running && (o = !0, requestAnimationFrame(p)); }
    e.init = function () { return i = document.getElementById("fade"), e; }, e.changeScene = function (n, e, t) {
        var change = ++sceneChange;
        sceneTimer !== null && (clearTimeout(sceneTimer), sceneTimer = null);
        if (t) return i && i.classList.remove("on"), c(n, e);
        i.classList.add("on");
        sceneTimer = setTimeout(function () {
            if (change !== sceneChange) return;
            sceneTimer = null, c(n, e);
            requestAnimationFrame(function () { requestAnimationFrame(function () {
                change === sceneChange && i.classList.remove("on");
            }); });
        }, 420);
    }, e.start = function () { e.running || (e.running = !0, e.crashed = !1, r = 0, t = performance.now(), u()); };
    var s = 20, l = 12, m = 8, d = 0, f = 0;
    function h(n, i, r) { if (n > 0 && n < s && "function" == typeof setTimeout && !o && e.running) {
        r && (f *= .9);
        var a = 900 / n - (i - t) - l - f;
        if (a > m) {
            var c = i + a;
            return o = !0, void (d = setTimeout(function () { var n = performance.now() - c; n > f && (f = n), d = 0, o = !1, u(); }, a));
        }
    } u(); }
    function p(i) { if (o = !1, e.running) {
        e.dem.raf++;
        var c = n.Quality ? n.Quality.fpsCap(i) : 0;
        if (n.Quality && n.Quality.nghiHoatAnh && n.Quality.nghiHoatAnh(i), c > 0 && i - t < 900 / c && i >= t)
            h(c, i);
        else {
            var u = i - t, s = u / 1e3;
            t = i, n.Quality && n.Quality.quanSat && n.Quality.quanSat(i, u, c);
            var l = 1;
            c > 0 && c <= 20 && u > 50 && u < 1e3 && (s /= l = Math.min(8, Math.ceil(u / 50))), s > .05 && (s = .05), s < 0 && (s = 0);
            var m = c > 0 && c < 20;
            m ? a.count("khung tiết kiệm pin") : u >= 0 && u < 1e3 && a.time("khung hình", u), u >= 1e3 && a.count("trang tỉnh lại sau khi bị treo"), !m && u > 100 && u < 1e3 && (a.count("khung khựng quá 100ms"), a.sample(a.KIND.stall, Math.round(u)), a.warn("stall", "Khung hình khựng " + Math.round(u) + "ms"));
            var d = a.on ? a.now() : 0, f = d, p = d, g = d, v = performance.now(), y = v;
            try {
                if (n.Input.update(), a.on && (f = p = g = a.now()), e.scene) {
                    for (var w = 0; w < l; w++)
                        e.time += s, e.scene.update && e.scene.update(s);
                    y = performance.now(), a.on && (p = g = a.now()), e.scene.draw && e.scene.draw(n.Renderer.ctx), a.on && (g = a.now());
                }
                else
                    e.time += s * l;
                n.Renderer.present(), r = 0;
                if (!startupPresented && e.scene === n.SceneWorld && n.StartupPerformance && (!n.LoadingScreen || !n.LoadingScreen.visible)) {
                    startupPresented = !0;
                    n.StartupPerformance.mark("first-playable");
                }
                var x = performance.now();
                if (e.dem.ve++, e.dem.msCn += y - v, e.dem.msVe += x - y, a.on) {
                    var T = a.now();
                    a.time("· đọc phím", f - d), a.time("· cập nhật", p - f), a.time("· vẽ", g - p), a.time("· đưa lên màn", T - g);
                }
            }
            catch (n) {
                if (!function (n) { return r++, a.count("khung hình ném lỗi"), 1 === r && console.error("[PNTT] Lỗi giữa khung hình:", n), r < 30 || (e.running = !1, e.crashed = !0, console.error("[PNTT] Dừng vòng lặp: " + r + " khung hình liên tiếp ném lỗi.", n), function () { try {
                    if (!document.body || document.getElementById("pntt-crash"))
                        return;
                    var n = document.createElement("div");
                    n.id = "pntt-crash", n.setAttribute("role", "alert"), n.style.cssText = "position:fixed;inset:0;z-index:9999;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:16px;padding:24px;background:rgba(10,12,16,.92);color:#e8e0cc;text-align:center;font:16px/1.6 system-ui,sans-serif";
                    var e = document.createElement("p");
                    e.style.cssText = "margin:0;max-width:32em", e.textContent = "Thế giới vừa gặp lỗi và đã dừng lại. Tiến trình của ngươi nằm ở máy chủ, tải lại là chơi tiếp được.";
                    var t = document.createElement("button");
                    t.type = "button", t.textContent = "Tải lại", t.style.cssText = "padding:10px 22px;font:inherit;cursor:pointer;border-radius:6px;border:1px solid #c9a45c;background:#1b1f27;color:#e8e0cc", t.onclick = function () { t.disabled = !0, t.textContent = "Đang tải lại…", function () { var n = !1; function e() { n || (n = !0, location.reload()); } try {
                        if (!window.fetch || !window.Promise)
                            return void e();
                        var t, i = [], r = document.querySelectorAll('script[src], link[rel="stylesheet"][href]');
                        for (t = 0; t < r.length; t++) {
                            var o = r[t].src || r[t].href;
                            try {
                                new URL(o, location.href).origin === location.origin && i.push(o);
                            }
                            catch (n) { }
                        }
                        setTimeout(e, 8e3), Promise.all(i.map(function (n) { return fetch(n, { cache: "reload", credentials: "same-origin" }).then(function (n) { return n.arrayBuffer(); }).catch(function () { }); })).then(e, e);
                    }
                    catch (n) {
                        e();
                    } }(); }, n.appendChild(e), n.appendChild(t), document.body.appendChild(n);
                }
                catch (n) { } }(), !1); }(n))
                    return;
            }
            h(c, performance.now(), !0);
        }
    } }
    e.wake = function () { d && (clearTimeout(d), d = 0, o = !1, u()); };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #550: DEBUG, applyWorldTheme, __daXemTienTruyen, __PNTT_BROWSER_GUARDS__
// ============================================================================
!function (n) {
    "use strict";
    // Preserve completed setup across retries: several legacy init methods bind
    // listeners or start observers and must not run again after a network error.
    var bootPromise = null, initialized = Object.create(null), coreReady = !1, authPromise = null, entrySelection = null;
    function initializeOnce(key, initialize) {
        if (!initialized[key]) {
            initialize();
            initialized[key] = !0;
        }
    }
    function initializeModule(name, canvas, optional) {
        if (optional && !n[name]) return;
        initializeOnce(name, function () { n[name].init(canvas); });
    }
    function markStartup(stage) { n.StartupPerformance && n.StartupPerformance.mark(stage); }
    function initializeAuth() {
        if (!authPromise) authPromise = Promise.resolve().then(function () { return n.Auth.init(); }).catch(function (error) {
            authPromise = null;
            throw error;
        });
        // The auth listener can change the current account after initialization.
        return authPromise.then(function () { return n.Auth.user; });
    }
    function enterSelected(hasChar, gateway) {
        entrySelection = { hasChar: hasChar, gateway: !!gateway, user: n.Auth && n.Auth.user && n.Auth.user.id };
        return h(hasChar);
    }
    function selectEntry() {
        if (entrySelection && entrySelection.user === (n.Auth && n.Auth.user && n.Auth.user.id) && (!entrySelection.gateway || n.Gateway.connected && n.Gateway.daChao))
            return h(entrySelection.hasChar);
        if (n.Skills && n.Skills.testMode) {
            var creator = "undefined" != typeof location && /(?:^|[?&])creator=1(?:&|$)/.test(location.search || "");
            initializeOnce("test-storage", function () {
                n.CONFIG.STORAGE_KEY += creator ? "_creatorpreview" : "_skilltest";
                n.CONFIG.PROGRESS_KEY += creator ? "_creatorpreview" : "_skilltest";
                !creator && "undefined" != typeof location && /(?:^|[?&])authfixture=1(?:&|$)/.test(location.search || "") && n.Auth && n.Auth.enableLocalFixture && n.Auth.enableLocalFixture();
            });
            return enterSelected(!creator, !1);
        }
        initializeModule("AuthUI");
        var online = n.Net.init(), gateway = n.Gateway.configured();
        if (!online && !gateway) return enterSelected(!1, !1);
        var config = window.PNTT_RUNTIME_CONFIG || {}, localGate = !online && gateway && "production" !== config.environment && "undefined" != typeof location && /(?:^|[?&])cuavao(?:[=&]|$)/.test(location.search || "");
        var authentication = online ? initializeAuth().then(function (user) {
            if (user) return !0;
            n.LoadingScreen.hide();
            return n.AuthUI.show().then(function (authenticated) {
                authenticated && n.LoadingScreen.show("Đang tiếp dẫn…");
                return authenticated;
            });
        }) : localGate ? (n.LoadingScreen.hide(), n.AuthUI.show().then(function () { n.LoadingScreen.show("Đang tiếp dẫn…"); return !0; })) : Promise.resolve(!0);
        return authentication.then(function (authenticated) {
            if (online && !authenticated) return l();
            if (!gateway) return l();
            return u(online ? 0 : t).then(function (entry) {
                if (entry) return enterSelected(entry.hasChar, !0);
                if (online) {
                    var blocked = n.Gateway.biChan && n.Gateway.biChan();
                    throw new Error(blocked && blocked.msg ? blocked.msg : "Không nối được máy chủ game. Kiểm tra mạng rồi thử lại.");
                }
                console.warn("[PNTT] Chưa nối được máy chủ game — tạm chơi ngoại tuyến.");
                return enterSelected(!1, !1);
            });
        });
    }
    function e() {
        if (bootPromise) return bootPromise;
        bootPromise = Promise.resolve().then(function () {
            markStartup("init-start");
            var canvas = document.getElementById("game-canvas");
            initializeModule("LoadingScreen");
            initializeModule("Audio");
            initializeOnce("Audio.bindUI", function () { n.Audio.bindUI(); });
            initializeModule("UIScale");
            initializeModule("Renderer", canvas);
            initializeModule("Input", canvas);
            ["Game", "HUD", "TouchUI", "SkillBook", "GachaUI"].forEach(function (name) { initializeModule(name); });
            ["HopUI", "ThanBinhUI"].forEach(function (name) { initializeModule(name, void 0, !0); });
            ["BiTichLuc", "WorldMap", "Hotbar", "TalismanBar", "FormationUI", "QuickSlots", "DownedUI", "Chat", "DaiHoiUI"].forEach(function (name) { initializeModule(name); });
            ["TongMonChienUI", "ChienTruongUI", "TamLoUI", "InspectUI"].forEach(function (name) { initializeModule(name, void 0, !0); });
            initializeOnce("world-theme", function () { n.Palette.setWorldTheme(n.Utils.store.get(n.CONFIG.THEME_KEY, "moc")); n.Tileset.build(); });
            markStartup("init-ready");
            n.LoadingScreen.show("Đang khai mở Tiên Đồ…");
            if (!coreReady) {
                markStartup("core-assets-start");
                return n.Assets.loadCore(n.LoadingScreen.phase("Đang khai mở Tiên Đồ…", 0, .45)).then(function () { n.Tileset.build(); coreReady = !0; markStartup("core-assets-ready"); });
            }
        }).then(function () {
            initializeOnce("Game.start", function () { n.Game.start(); });
            return selectEntry();
        }).then(function () {
            console.info("%c" + n.CONFIG.NAME + " v" + n.CONFIG.VERSION, "color:#9dbb87;font-weight:bold");
            console.info("Mẹo: gõ PNTT.CONFIG.DEBUG = true để xem lưới va chạm.");
        }).catch(function (error) {
            bootPromise = null;
            c();
            console.error("[PNTT] Khởi động hỏng:", error);
            n.LoadingScreen.show();
            n.LoadingScreen.fail(error && error.message || "Không mở được Tiên Đồ — thử lại sau ít giây.");
            throw error;
        });
        return bootPromise;
    }
    n.applyWorldTheme = function (e, t) { return n.Palette.setWorldTheme(e), n.Tileset.build(), n.ObjectArt.clear(), ["UUynhVucArt", "ThienDaoArt", "HuyetXichArt", "TanVienArt", "BaiDaArt", "RungTrucArt", "DuocCocArt", "MieuHoangArt", "LongUyenArt", "ThungLungArt"].forEach(function (e) { n[e] && n[e].quen && n[e].quen(); }), n.clearItemIcons && n.clearItemIcons(), t && n.Utils.store.set(n.CONFIG.THEME_KEY, e), n.Palette.WORLD_THEME; };
    var t = 4, i = 4e4, o = 0;
    function a() { var e = n.Gateway.dongNguoi; return e && Date.now() - e.luc < i ? e : null; }
    function r() { var e = a(); if (e) {
        n.LoadingScreen.visible || n.LoadingScreen.show(), n.LoadingScreen.setNotice("Đạo hữu chờ giây lát — có chỗ trống sẽ tự vào, không cần tải lại trang."), n.LoadingScreen.setPhase("Tiên giới đang đông đạo hữu" + (e.max ? " (" + e.n + "/" + e.max + ")" : "") + "…");
        var t = Math.max(0, Math.floor((Date.now() - e.tu) / 1e3));
        n.LoadingScreen.setDetail("Đã chờ " + Math.floor(t / 60) + ":" + (t % 60 < 10 ? "0" : "") + t % 60);
    } }
    function c() { o && (clearInterval(o), o = 0), n.LoadingScreen.setNotice(null), n.LoadingScreen.setDetail(""); }
    function u(e) { if (n.Gateway.connected && n.Gateway.daChao) return c(), Promise.resolve({ hasChar: n.Gateway.hasChar }); return o || (o = setInterval(r, 1e3)), n.Gateway.login(1e4).then(function (i) { return i ? (c(), i) : !a() || n.Gateway.biChan && n.Gateway.biChan() ? (c(), e >= t || n.Gateway.biChan && n.Gateway.biChan() ? null : (n.LoadingScreen.show("Chưa nối được máy chủ — đang thử lại (" + (e + 2) + "/" + (t + 1) + ")…"), u(e + 1))) : u(e); }); }
    function l() { return n.CloudSave.pull().then(function (e) { if (e.error) throw new Error(e.error); n.CloudSave.start(); return enterSelected(e.found, !1); }); }
    function h(e) { if (!n.__daXemTienTruyen && n.ScenePrologue && "undefined" != typeof location && /(?:^|[?&])tientruyen=1(?:&|$)/.test(location.search || ""))
        return n.__daXemTienTruyen = !0, n.LoadingScreen.hide(), void n.Game.changeScene(n.ScenePrologue, { cfg: n.Utils.store.get(n.CONFIG.STORAGE_KEY, null) || n.DEFAULT_CHARACTER, onDone: function () { h(e); } }, !0); if (!e)
        return n.LoadingScreen.hide(), n.Game.changeScene(n.SceneCharCreate, null, !0), void n.Assets.idle(function () { n.Assets.ensureMap(n.SceneWorld.startMapData()); }); markStartup("world-requested"); var t = n.SceneWorld.startMapData(); n.LoadingScreen.show(); var i = n.LoadingScreen.phase("Đang tới " + (t.name || "thế giới") + "…", .45, 1); return n.Assets.ensureMap(t, i, !0).then(function () { markStartup("world-assets-ready"); return n.SceneWorld.nuongNenDau(t); }).then(function () {
            // A reconnect can replace the queued server map while its images
            // are loading. SceneWorld.enter reads that newest destination too.
            var latest = n.SceneWorld.startMapData();
            if (latest && latest.id !== t.id) return h(e);
            n.LoadingScreen.hide();
            return n.Game.changeScene(n.SceneWorld, null, !0);
        }); }
    window.__PNTT_BROWSER_GUARDS__ || (window.__PNTT_BROWSER_GUARDS__ = !0, document.addEventListener("contextmenu", function (n) { (function (n) { if (!n)
        return !1; var e = String(n.tagName || "").toUpperCase(); return "INPUT" === e || "TEXTAREA" === e || "SELECT" === e || !0 === n.isContentEditable; })(n.target) || (n.preventDefault(), n.stopPropagation()); }, !0), document.addEventListener("keydown", function (n) { var e = String(n.key || "").toLowerCase(), t = n.ctrlKey || n.metaKey; ("F12" === n.code || t && n.shiftKey && -1 !== ["i", "j", "c", "k"].indexOf(e) || t && n.altKey && -1 !== ["i", "j", "c"].indexOf(e) || t && "u" === e) && (n.preventDefault(), n.stopPropagation(), n.stopImmediatePropagation()); }, !0)), n.bootEngine = e;
}(__ns_);

} catch (err) { __loi_(err); }
