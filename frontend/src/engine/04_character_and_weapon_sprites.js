/**
 * Tu Tiên Pixel Online — Clean Modular Game Engine
 * File: 04_character_and_weapon_sprites.js
 * Description: Composite Character Spritesheet Builder, Weapon Art, Tileset & Object Art
 */

window.__ns_ = window.__ns_ || {};
var __ns_ = window.__ns_;
var __loi_ = window.__loi_ || function (err) { console.error("[TuTienEngine Error]", err); };
window.__loi_ = __loi_;

try {
// ============================================================================
// Module #81: Submodule_81
// ============================================================================
!function (e) {
    "use strict";
    var a = e.WeaponArt, t = e.Pixel, r = { line: "#142434", deep: "#25475a", shade: "#518297", base: "#a7dce5", hi: "#e9fcff", spark: "#ffffff", guard: "#d6ad59", grip: "#233548", wrap: "#839ea9", hollow: "#101c29", goldDeep: "#79552e", goldHi: "#fff0b5", gem: "#69d6e9", sheath: "#365e73", sheathHi: "#9ec7d5", sheathDeep: "#203647" };
    function n(e, a, r, n, h) { t.fatLine(e, Math.round(a.x), Math.round(a.y), Math.round(r.x), Math.round(r.y), n, h); }
    a.define({ id: "thanh_huyen_kiem", kind: "kiem", art: r, carryRig: { down: { grip: { x: 22, y: 26 } }, up: { grip: { x: 9, y: 26 } }, right: { grip: { x: 19, y: 26 } } }, swing: { down: { carry: [122, 32], windup: [-105, 18], strike: [30, 18], arc: [0, 180] }, up: { carry: [58, 32], windup: [-75, 18], strike: [150, 18], arc: [180, 180] }, right: { carry: [110, 29], windup: [-132, 18], strike: [70, 16], arc: [-90, 180] } }, tuning: { up: { carry: { layer: "back" }, windup: { layer: "back" }, strike: { layer: "back" } } }, render: function (a, h, d, i) { var o = h.grip, u = h.tip, l = h.angle * Math.PI / 180, p = Math.cos(l), y = Math.sin(l), g = -y, s = p; function c(e, a) { return { x: o.x + p * e + g * a, y: o.y + y * e + s * a }; } var M = "carry" === h.state, x = M ? c(h.len - 3, 0) : u; n(a, c(3, 0), x, M ? 6 : 5, r.line), n(a, c(3, 0), x, M ? 4 : 3, M ? r.sheath : r.base), n(a, c(4, -1), c(h.len - (M ? 4 : 2), -1), 1, M ? r.sheathHi : r.hi), M ? (n(a, x, c(h.len - 1, 0), 4, r.line), n(a, x, c(h.len - 1, 0), 2, r.sheathHi), n(a, c(h.len - 1, 0), c(h.len + 1, 0), 2, r.line), n(a, c(h.len - 2, 0), c(h.len, 0), 1, r.base), t.dot(a, Math.round(c(h.len + 1, 0).x), Math.round(c(h.len + 1, 0).y), r.hi), n(a, c(4, 2), c(h.len - 3, 2), 1, r.sheathDeep), n(a, c(5, -2), c(5, 2), 2, r.goldDeep), n(a, c(5, -2), c(5, 2), 1, r.guard), n(a, c(h.len - 3, -2), c(h.len - 3, 2), 2, r.goldDeep), n(a, c(h.len - 3, -2), c(h.len - 3, 2), 1, r.guard), t.dot(a, Math.round(c(8, -1).x), Math.round(c(8, -1).y), r.goldHi), t.dot(a, Math.round(c(h.len - 5, 0).x), Math.round(c(h.len - 5, 0).y), r.gem)) : (n(a, c(4, 1), c(h.len - 3, 1), 1, r.shade), t.dot(a, Math.round(u.x), Math.round(u.y), r.spark)); var f = M ? 3 : 2, k = M ? 6 : 5; if (n(a, c(2, -f), c(2, f), 3, r.goldDeep), n(a, c(2, -f), c(2, f), 1, r.guard), t.dot(a, Math.round(c(2, -f).x), Math.round(c(2, -f).y), r.goldHi), n(a, c(-k, 0), c(0, 0), 3, r.line), n(a, c(1 - k, 0), c(-1, 0), 1, r.wrap), t.blk(a, Math.round(c(-k, 0).x) - 1, Math.round(c(-k, 0).y) - 1, 2, 2, r.guard, r.goldDeep), M && "up" !== h.dir) {
            var m = c(-k, 0);
            t.line(a, Math.round(m.x), Math.round(m.y + 1), Math.round(m.x + 2 * g), Math.round(m.y + 6), r.gem), t.dot(a, Math.round(m.x + 2 * g), Math.round(m.y + 6), r.goldHi);
        } if (t.dot(a, Math.round(c(2, 0).x), Math.round(c(2, 0).y), r.gem), !M && i && e.Palette && "up" !== h.dir) {
            var w = e.Palette.pick("SKIN", i.skin, "light");
            e.CharArt.drawHandBlock(a, o.x, o.y, w, h.far);
        } }, sheath: { art: r, thick: 3, rig: { down: { mouth: { x: 22, y: 26 }, tip: { x: 5, y: 53 }, phase: "back" }, up: { mouth: { x: 9, y: 26 }, tip: { x: 26, y: 53 }, phase: "front" }, right: { mouth: { x: 19, y: 26 }, tip: { x: 9, y: 53 }, phase: "back" } }, render: function (e, a) { a.sheathed && (n(e, a.mouth, a.tip, 6, r.line), n(e, a.mouth, a.tip, 4, r.sheath), t.dot(e, a.mouth.x, a.mouth.y, r.guard)); } }, trail: { core: r.hi, glow: r.gem, radius: 130, lift: 22, life: .42, style: "thanh_huyen_kiem" } });
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #82: PhienCungNo, FAN_POSE, BOW_POSE, tip
// ============================================================================
!function (a) {
    "use strict";
    var r = a.WeaponArt, t = a.Pixel, n = a.CharArt;
    if (r && t && n) {
        var e = a.PhienCungNo = {}, i = Math.PI / 180, o = a.CONFIG && a.CONFIG.CHAR_W || 32, f = 1, c = 2, s = 3, h = 4, l = 5, u = 6, d = 7, M = 8, v = 9, p = 10, y = 11, g = 12, b = 13, x = 14, w = [];
        w[f] = "#1b2833", w[c] = "#f7f9fb", w[s] = "#d6e0e9", w[h] = "#b9c8d5", w[l] = "#7b98b0", w[u] = "#114650", w[d] = "#2fb3ad", w[M] = "#b5873c", w[v] = "#f0d48c", w[p] = "#9af2e2", w[y] = "#2a9c99", w[g] = "#ecfffb", w[b] = "#22a2a6", w[x] = "#0f5d66";
        var k = la(w, .86), m = [];
        m[c] = 1, m[s] = 1;
        var A = [[[.16, .3], [.24, .58], [.34, .5], [.31, .34], [.4, .26]], [[.56, .52], [.63, .8], [.74, .74], [.71, .58], [.82, .5]]], H = { down: { carry: { a: -118, open: 72, r: 11 }, windup: { a: -128, open: 150, r: 12.5 }, strike: { a: 38, open: 150, r: 12.5 }, sit: { at: [10, 41], a: -6, open: 12, r: 11 } }, right: { carry: { a: -64, open: 72, r: 11 }, windup: { a: -146, open: 150, r: 12.5, layer: "back" }, strike: { a: -14, open: 150, r: 12.5 }, sit: { at: [14, 41], a: -6, open: 12, r: 11 } }, up: { carry: { a: -62, open: 72, r: 11 }, windup: { a: -48, open: 150, r: 12.5 }, strike: { a: -96, open: 150, r: 12.5, layer: "back" }, sit: { at: [10, 38], a: -6, open: 12, r: 11, layer: "back" } } };
        e.FAN_POSE = H;
        var _ = new Map;
        r.define({ id: "quat_phong", kind: "quat_phong", art: r.MAT ? r.MAT.steel : null, overlay: !0, place: function (a, r, t, e, i, o) { var f, c, s = H["left" === a ? "right" : a] || H.down; return "sheathed" === e ? c = { x: ma((f = s.sit).at[0], i), y: f.at[1] + o } : (f = s[e] || s.carry, c = n.weaponHand(a, r, t)), { grip: c, angle: i ? 180 - f.a : f.a, open: f.open, r: f.r, len: f.r, mirror: i, dir: a, state: e, bob: o, held: "sheathed" !== e, far: i && "sheathed" !== e, phase: f.layer || "front" }; }, render: function (a, r, t, n) { var e, o, H, C, O, R, I; Ha(a, (e = r.grip.x + .5, o = r.grip.y + .5, H = r.angle, C = r.open, O = r.r, R = !!r.far, I = [e, o, H, C, O, R ? 1 : 0].join("|"), wa(_, I, function () { return Aa(function (a, r, t, n, e) { var o = Math.sin(t * i) < .35 && n > 20, w = Math.floor(a - e - 2), k = Math.ceil(a + e + 2), H = Math.floor(r - e - 2), _ = Math.ceil(r + Math.max(e, o ? 9.5 : 0) + 2), C = ua(function (a, r, t, n, e, o) { var f = t * i, l = n * i / 2, w = 2 * l, k = Math.cos(f), m = Math.sin(f), A = Math.max(3.2, .42 * e), H = Math.max(1, Math.round(n / 15)), _ = Math.max(2, Math.round(n / 22)), C = Math.sin(f + l) < Math.sin(f - l) ? 1 : -1; return function (t, n) { var i = t - a, f = n - r, O = Math.sqrt(i * i + f * f); if (O <= e + .35) {
                if (O < 1.3)
                    return p;
                var R = i * k + f * m, I = -i * m + f * k, P = Math.atan2(I, R), N = Math.abs(P) - l, T = .8 / O;
                if (N <= T) {
                    if (N > -T)
                        return P * C > 0 ? v : M;
                    if (O < A) {
                        var E = w / _, S = (P + l) / E;
                        return Math.abs(S - Math.round(S)) * E * O < .55 ? d : u;
                    }
                    return O > e - 1 ? h : 1 & Math.floor((P + l) / (w / H)) ? s : c;
                }
            } if (!o)
                return 0; var F = t - a, j = n - r; if (j > 1.2 && j < 3.3 && Math.abs(F) < .5)
                return y; if (F * F + (j - 3.9) * (j - 3.9) < .85)
                return g; if (j > 4.6 && j < 8.2) {
                var q = .6 + .22 * (j - 4.6);
                if (Math.abs(F) < q)
                    return F > .1 ? x : b;
            } return 0; }; }(a, r, t, n, e, o), w, H, k, _, f); if (n >= 60)
                for (var O = t * i, R = n * i / 2, I = Math.max(3.2, .42 * e), P = 0; P < A.length; P++)
                    for (var N = A[P], T = null, E = 0; E < N.length; E++) {
                        var S = -R + N[E][0] * R * 2, F = I + 1 + N[E][1] * (e - I - 2.2), j = { x: a + Math.cos(O + S) * F, y: r + Math.sin(O + S) * F };
                        T && Ma(C, T.x, T.y, j.x, j.y, l, m), T = j;
                    } return C; }(e, o, H, C, O), R ? k : w); }))), r.held && ka(a, n, r.grip, !!r.far); } });
        var C = 1, O = 2, R = 3, I = 4, P = 5, N = 6, T = 7, E = 8, S = [];
        S[C] = "#3a1d05", S[O] = "#d29716", S[R] = "#ffe35c", S[I] = "#f4c227", S[P] = "#fff4a8", S[N] = "#a3172a", S[T] = "#e3404f", S[E] = "#fff8d8";
        var F = la(S, .72), j = "#e12a3e", q = 1.45, z = 22, B = [7.8, 13.2, 18.2], G = new Map, U = { down: { carry: { a: -124, sg: -1 }, aim: { a: 0, sg: 1 }, sit: { at: [16, 41], a: 0, sg: 1 } }, right: { carry: { a: -52, sg: 1 }, aim: { a: -90, sg: 1 }, sit: { at: [18, 41], a: 0, sg: 1 } }, up: { carry: { a: -56, sg: 1 }, aim: { a: 0, sg: -1, layer: "back" }, sit: { at: [16, 38], a: 0, sg: 1, layer: "back" } } };
        e.BOW_POSE = U;
        r.define({ id: "cung_linh", kind: "cung", projectile: "bow_arrow", armRig: "bow", art: r.MAT ? r.MAT.bamboo : null, overlay: !0, place: function (a, r, t, e, i, o) { var f, c, s = U["left" === a ? "right" : a] || U.down, h = "windup" === e || "strike" === e ? n.bowRig(a, r) : null, l = null; "sheathed" === e ? c = { x: ma((f = s.sit).at[0], i), y: f.at[1] + o } : h ? (f = s.aim, c = h.bow, "windup" === e && (l = h.draw)) : (f = s.carry, c = n.weaponHand(a, r, t)); var u = { grip: c, angle: i ? 180 - f.a : f.a, sg: i ? -f.sg : f.sg, cx: c.x + .5, cy: c.y + .5, nock: l, drawHand: h ? h.draw : null, mirror: i, dir: a, state: e, bob: o, len: z, held: "sheathed" !== e, far: i && "carry" === e, phase: f.layer || "front" }; return u.tip = Ca(u, 0, 6.5), u; }, render: function (a, r, t, n) { var e, o, f, c, s, h = _a(1), l = Ca(r, -21.6, h + .1), u = Ca(r, 21.6, h + .1), d = r.far ? "#b8243c" : "#ff3452", M = !!r.mirror; if (Ha(a, (e = r.cx, o = r.cy, f = r.angle, c = r.sg, s = !!r.far, wa(G, [e, o, f, c, s ? 1 : 0].join("|"), function () { return Aa(ua(function (a, r, t, n) { var e = t * i, o = e + n * Math.PI / 2, f = Math.cos(e), c = Math.sin(e), s = Math.cos(o), h = Math.sin(o), l = 1.53; return function (t, n) { var e = t - a, i = n - r, o = e * f + i * c, u = e * s + i * h, d = Math.abs(o); if (d > 22.6)
                return 0; var M = Math.min(1, d / z), v = u - _a(M), p = (1.05 - .45 * M) * q; if (d < 3.6 && Math.abs(v) <= 2.03)
                return v > .5075 ? T : N; if (Math.abs(v) <= p)
                return M > .95 ? E : v > .1 ? R : O; if (v > 0 && v < p + 3.74 + .1)
                for (var y = (v - p) / 3.74, g = 0; g < B.length; g++) {
                    var b = d - B[g];
                    if (b >= 2.2 * l * y - l && b <= l + .4 * l * y)
                        return y > .55 ? P : I;
                } return 0; }; }(e, o, f, c), Math.floor(e - 26), Math.floor(o - 26), Math.ceil(e + 26), Math.ceil(o + 26), C), s ? F : S); }))), r.nock) {
                var v = { x: r.nock.x + .5, y: r.nock.y + .5 };
                ba(a, l, v, d, M), ba(a, v, u, d, M);
                var p = Ca(r, 0, 6.4), y = Ca(r, 0, 6.4 - 2.6);
                ba(a, v, y, "#6e3f12", M), ba(a, y, p, "#fff1b0", M);
                for (var g = v.x - y.x, b = v.y - y.y, x = Math.sqrt(g * g + b * b) || 1, w = 1.2; w < 3; w += 1.4) {
                    var k = v.x - g / x * w, m = v.y - b / x * w;
                    xa(a, { x: k - b / x, y: m + g / x }, j, M), xa(a, { x: k + b / x, y: m - g / x }, j, M);
                }
            }
            else if ("strike" === r.state) {
                var A = Ca(r, 0, h + 2);
                ba(a, l, A, d, M), ba(a, A, u, d, M);
            }
            else
                ba(a, l, u, d, M); r.held && "back" !== r.phase && (ka(a, n, r.grip, !!r.far), r.drawHand && ka(a, n, r.drawHand, !1)); } });
        var W = 1, X = 2, K = 3, Y = 4, D = 5, J = 6, L = 7, Q = 8, V = 9, Z = [];
        Z[W] = "#1c110b", Z[X] = "#5c2d18", Z[K] = "#8f4c26", Z[Y] = "#d5d9de", Z[D] = "#d9842f", Z[J] = "#d6c49b", Z[L] = "#f8f1dd", Z[Q] = "#9d8860", Z[V] = "#474c55";
        var $ = la(Z, .72), aa = 1.5, ra = 5.6 * aa, ta = .075 / aa, na = 7.6 * aa, ea = -1.6 * aa, ia = new Map, oa = { down: { carry: { a: 112, sc: .75 }, aim: { a: 90, sc: .45 }, strike: { a: 90, sc: .45 }, sit: { at: [16, 40], a: 0, sc: 1 } }, right: { carry: { a: 30, sc: 1 }, aim: { a: 0, sc: 1 }, strike: { a: -6, sc: 1 }, sit: { at: [14, 41], a: 0, sc: 1 } }, up: { carry: { a: -70, sc: .75 }, aim: { a: -90, sc: .45, layer: "back" }, strike: { a: -90, sc: .45, layer: "back" }, sit: { at: [16, 37], a: 0, sc: 1, layer: "back" } } };
        e.NO_POSE = oa;
        var fa = 2.4 * aa;
        r.define({ id: "thiet_cot_nha_no", kind: "no", projectile: "bone_bolt", armRig: "no", art: r.MAT ? r.MAT.steel : null, overlay: !0, place: function (a, r, t, e, o, f) { var c, s, h = oa["left" === a ? "right" : a] || oa.down, l = "windup" === e || "strike" === e ? n.noRig(a, r) : null, u = "sheathed" === e; u ? s = { x: ma((c = h.sit).at[0], o), y: c.at[1] + f } : l ? (c = "strike" === e ? h.strike : h.aim, s = l.grip) : (c = h.carry, s = n.weaponHand(a, r, t)); var d = o ? 180 - c.a : c.a, M = d * i, v = u ? 0 : fa, p = { grip: s, angle: d, sc: c.sc, ox: s.x + .5 + Math.cos(M) * v * c.sc, oy: s.y + .5 + Math.sin(M) * v * c.sc, lit: Math.cos(M) >= 0 ? -1 : 1, holdHand: l ? l.hold : null, cocked: "strike" !== e, loaded: "windup" === e, mirror: o, dir: a, state: e, bob: f, len: 15, held: !u, far: o && "carry" === e, phase: c.layer || "front" }; return p.tip = Oa(p, 9.4 * aa, 0), p; }, render: function (a, r, t, n) { var e, o, f, c, s, h, l = r.ox, u = r.oy, d = { ox: l, oy: u, angle: r.angle, sc: r.sc }, M = na - .3, v = 2.2395000000000014, p = Oa(d, v - .4 * aa, -M), y = Oa(d, v - .4 * aa, M), g = r.far ? "#a9a28c" : "#efe6c9", b = !!r.mirror; if (r.cocked) {
                var x = Oa(d, ea, 0);
                ba(a, p, x, g, b), ba(a, y, x, g, b);
            }
            else {
                var w = Oa(d, 7.499999999999998, 0);
                ba(a, p, w, g, b), ba(a, y, w, g, b);
            } Ha(a, (e = l, o = u, f = r.angle, c = r.sc, s = r.lit, h = !!r.far, wa(ia, [e.toFixed(3), o.toFixed(3), f, c, s, h ? 1 : 0].join("|"), function () { return Aa(ua(function (a, r, t, n, e) { var o = t * i, f = Math.cos(o), c = Math.sin(o), s = -c, h = f, l = aa, u = 1.25, d = na - 1.1 * l; return function (t, i) { var o = t - a, M = i - r, v = (o * f + M * c) / n, p = o * s + M * h, y = Math.abs(p); if (v >= -12 && v <= 7.6 * l && y <= (v < -6.75 ? 1.55 : 1.2) * u)
                return v > 9.3 ? D : v >= ea - .8 * l && v <= ea + .6 * l ? V : y < .525 && v > -5.1 && v < 9.3 ? Y : p * e > .4375 ? K : X; if (v >= ea - .8 * l && v <= ea + .6 * l && y <= 2.1875)
                return V; if (y <= 11.7) {
                var g = (v - (ra - ta * p * p)) * n, b = (y > d ? 1.15 : .85 - .025 * y / l) * u;
                if (Math.abs(g) <= b)
                    return y > d ? g > .2 ? L : Q : g > .25 ? L : J;
            } return 0; }; }(e, o, f, c, s), Math.floor(e - 18), Math.floor(o - 18), Math.ceil(e + 18), Math.ceil(o + 18), W), h ? $ : Z); }))), r.loaded && (ba(a, Oa(d, 7.9 * aa, 0), Oa(d, 8.9 * aa, 0), "#f1e9d1", b), xa(a, Oa(d, 9.4 * aa, 0), "#8dff73", b)), r.held && "back" !== r.phase && (ka(a, n, r.grip, !!r.far), r.holdHand && ka(a, n, r.holdHand, !1)); } });
        var ca = {};
        e.muzzle = function (t, e) { var i = t + "|" + e; if (ca[i])
            return ca[i]; var o = r.defOf(t); if (!o || !o.place)
            return null; var f = n.poseOf(5); f[o.armRig] = !0; var c = o.place(e, f, {}, "strike", "left" === e, 0 | f.bob), s = a.CONFIG || {}, h = s.CHAR_STRETCH_X || 1, l = s.CHAR_ANCHOR_X || 16, u = s.CHAR_ANCHOR_Y || 62, d = { x: (c.tip.x - l) * h, y: c.tip.y - u }; return ca[i] = d, d; };
    }
    function sa(a) { return ((a = Math.max(0, Math.min(255, Math.round(a)))) < 16 ? "0" : "") + a.toString(16); }
    function ha(a, r) { return "#" + sa(parseInt(a.substr(1, 2), 16) * r) + sa(parseInt(a.substr(3, 2), 16) * r) + sa(parseInt(a.substr(5, 2), 16) * r); }
    function la(a, r) { for (var t = [], n = 0; n < a.length; n++)
        t[n] = a[n] ? ha(a[n], r) : a[n]; return t; }
    function ua(a, r, t, n, e, i) { var o, f, c, s, h, l = n - r, u = e - t, d = new Uint8Array(l * u), M = new Uint8Array(16); for (f = 0; f < u; f++)
        for (o = 0; o < l; o++) {
            var v = 0;
            for (h = 0; h < 16; h++)
                M[h] = 0;
            for (s = 0; s < 4; s++)
                for (c = 0; c < 4; c++)
                    (h = a(r + o + (c + .5) / 4, t + f + (s + .5) / 4)) && (M[h]++, v++);
            if (!(v < 6)) {
                var p = 0;
                for (h = 1; h < 16; h++)
                    M[h] && M[h] >= M[p] && (p = h);
                d[f * l + o] = p;
            }
        } if (i) {
        var y = new Uint8Array(d);
        for (f = 0; f < u; f++)
            for (o = 0; o < l; o++) {
                var g = f * l + o;
                d[g] || (o > 0 && d[g - 1] || o < l - 1 && d[g + 1] || f > 0 && d[g - l] || f < u - 1 && d[g + l]) && (y[g] = i);
            }
        d = y;
    } return { x0: r, y0: t, w: l, h: u, lab: d }; }
    function da(a, r, t, n, e) { if (r -= a.x0, t -= a.y0, !(r < 0 || t < 0 || r >= a.w || t >= a.h)) {
        var i = t * a.w + r;
        e && !e[a.lab[i]] || (a.lab[i] = n);
    } }
    function Ma(a, r, t, n, e, i, o) { r = Math.floor(r), t = Math.floor(t), n = Math.floor(n), e = Math.floor(e); for (var f = Math.abs(n - r), c = -Math.abs(e - t), s = r < n ? 1 : -1, h = t < e ? 1 : -1, l = f + c, u = 0; u < 64 && (da(a, r, t, i, o), r !== n || t !== e); u++) {
        var d = 2 * l;
        d >= c && (l += c, r += s), d <= f && (l += f, t += h);
    } }
    function va(a, r, n, e, i) { e = e || 0, i = i || 0; for (var o = 0; o < r.h; o++)
        for (var f = o * r.w, c = 0; c < r.w;) {
            var s = r.lab[f + c];
            if (s) {
                for (var h = c; c < r.w && r.lab[f + c] === s;)
                    c++;
                t.r(a, r.x0 + h + e, r.y0 + o + i, c - h, 1, n[s]);
            }
            else
                c++;
        } }
    function pa(a) { return Math.round(1e5 * a) / 1e5; }
    function ya(a, r) { return a = pa(a), r ? o - 1 - Math.floor(o - a) : Math.floor(a); }
    function ga(a) { return Math.floor(pa(a)); }
    function ba(a, r, n, e, i) { t.line(a, ya(r.x, i), ga(r.y), ya(n.x, i), ga(n.y), e); }
    function xa(a, r, n, e) { t.dot(a, ya(r.x, e), ga(r.y), n); }
    function wa(a, r, t) { var n = a.get(r); return n || (a.size > 160 && a.clear(), n = t(), a.set(r, n), n); }
    function ka(r, t, e, i) { e && t && a.Palette && n.drawHandBlock && n.drawHandBlock(r, e.x, e.y, a.Palette.pick("SKIN", t.skin, "light"), i); }
    function ma(a, r) { return r ? o - 1 - a : a; }
    function Aa(a, r) { if ("undefined" == typeof document || !document.createElement)
        return { grid: a, pal: r }; var t = document.createElement("canvas"); t.width = a.w, t.height = a.h; var n = t.getContext && t.getContext("2d"); return n ? (va(n, a, r, -a.x0, -a.y0), { canvas: t, x: a.x0, y: a.y0, grid: a, pal: r }) : { grid: a, pal: r }; }
    function Ha(a, r) { r.canvas ? (a.imageSmoothingEnabled = !1, a.drawImage(r.canvas, r.x, r.y)) : va(a, r.grid, r.pal); }
    function _a(a) { return -8.4 * a * a + (a > .78 ? 3 * Math.pow((a - .78) / .22, 2) : 0); }
    function Ca(a, r, t) { var n = a.angle * i, e = n + a.sg * Math.PI / 2; return { x: a.cx + Math.cos(n) * r + Math.cos(e) * t, y: a.cy + Math.sin(n) * r + Math.sin(e) * t }; }
    function Oa(a, r, t) { var n = a.angle * i; return { x: a.ox + Math.cos(n) * r * a.sc - Math.sin(n) * t, y: a.oy + Math.sin(n) * r * a.sc + Math.cos(n) * t }; }
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #83: ThietKhi, TEX, STEPS, GEOM
// ============================================================================
!function () {
    "use strict";
    var r = __ns_.ThietKhi = {}, t = 2 * Math.PI, n = r.TEX = 2, a = r.STEPS = 96;
    r.GEOM = { kiem: { tip: 23, tail: 14.3 }, dao: { tip: 30, tail: 18 }, thuong: { tip: 48, tail: 28.4 } };
    var e = [null], u = [0];
    function f(r, t) { var n; return e.push((n = r, [parseInt(n.substr(1, 2), 16), parseInt(n.substr(3, 2), 16), parseInt(n.substr(5, 2), 16)])), u.push(t || 0), e.length - 1; }
    var i = f("#12171c"), o = f("#33200a"), l = f("#2a0a0c"), c = f("#1b110a"), s = f("#27323b", i), h = f("#475661", i), v = f("#71838e", i), p = f("#a2b4bd", i), M = f("#d2e0e6", i), d = f("#f7fcfd", i), g = f("#20272e", i), m = f("#434f59", i), w = f("#7b8a95", i), b = f("#c9d5da", i), y = f("#7b4d13", o), x = f("#b88528", o), E = f("#e6b947", o), I = f("#fff0a3", o), T = f("#58131a", l), A = f("#902420", l), k = f("#c34337", l), S = f("#3a2414", c), U = f("#5d3b21", c), P = f("#885932", c), D = f("#13252b", o), C = f("#245560", o), q = f("#9ae3dd", o), z = f("#0b0f13", 0);
    r.PALETTE = e;
    var O = {};
    function R(r, t, n) { var a, e = Math.ceil(16 * (n - t)) + 2, u = new Float32Array(e); for (a = 0; a < e; a++)
        u[a] = r(t + a / 16); return function (r) { var n = 16 * (r - t); if (n <= 0)
        return u[0]; var a = 0 | n; return a >= e - 1 ? u[e - 1] : u[a] + (u[a + 1] - u[a]) * (n - a); }; }
    function F(r) { return .042 * r * r; }
    O[1] = 1, O[9] = 1, O[18] = 1, O[22] = 1;
    var G = R(function (r) { if (r <= 17)
        return 1.86 - .014 * r; var t = (23 - r) / 6; return t <= 0 ? 0 : 1.62 * Math.pow(t, .72); }, .6, 23.1), K = [4.3, 8.65, 13, 17.35, 21.7], L = -2.5, N = 1.62, X = R(function (r) { if (r <= 21)
        return 2.1 + 2.5 * Math.pow(r / 21, 1.3); var t = (r - 21) / 9; return t >= 1 ? -2 : 6.6 * Math.pow(Math.cos(t * Math.PI / 2), .75) - 2; }, 0, 30.1), j = R(function (r) { return r <= 25 ? L : L + .5 * Math.pow((r - 25) / 5, 1.5); }, 0, 30.1), B = K[1] - K[0], H = K.length, J = 6.1, Q = [23.6, 13.1, 2.6, -7.9, -18.4], V = R(function (r) { var t = (r - 36.6) / 11.4; return t < 0 || t > 1 ? -1 : t < .3 ? 1 + 2.1 * Math.pow(t / .3, .7) : 3.1 * Math.pow((1 - t) / .7, .85); }, 36.6, 48.1), W = Math.tan(1.1), Y = J * Math.sin(1.1);
    function Z(r) { var t = null == r ? -28.4 : r, n = t + 2.8; return function (r, a) { var e = a < 0 ? -a : a; if (r < t - .05 || r > 48.05)
        return 0; if (r > 36.6)
        return e <= V(r) ? 18 : 0; if (r > 34.6)
        return e <= .95 ? 19 : 0; if (r > 33.5)
        return e <= 1.75 ? 20 : 0; if (r > 24 && e > 2 && function (r, t) { var n = r - 30.4, a = 9.3 - t; if (a <= 0)
        return !1; var e = n < 0 ? -n : n; if (e > a * W)
        return !1; var u = e / Y; u > 1 && (u = 1); var f = .95 * (1 - u * u) + .12, i = J - f, o = J + f, l = n * n + a * a; return l >= i * i && l <= o * o; }(r, e))
        return 22; if (r > 27.2)
        return e > 3.25 || r > 28.75 && r < 31.95 && e < 1.6 ? 0 : 21; if (r > n) {
        for (var u = 0; u < Q.length; u++)
            if (Q[u] > n + 1 && r > Q[u] - .5 && r < Q[u] + .5)
                return e <= 1.38 ? 24 : 0;
        return e <= 1.12 ? 23 : 0;
    } return r > t + 1.3 ? e <= 1.4 ? 25 : 0 : e <= .25 + .55 * (r - t) ? 25 : 0; }; }
    var $ = { kiem: { shape: function (r, t) { var n, a, e = t < 0 ? -t : t; if (r < -14.35 || r > 23.05)
                return 0; if (r < -9.4)
                return (n = r + 12.25) * n + t * t <= 4.2 ? 8 : r >= -10.5 && e <= 1.72 ? 7 : 0; if (r > -1.9 && r < 1.9) {
                if (r * r + t * t <= .92)
                    return 5;
                if (r * r / 3.42 + t * t / 5.52 <= 1)
                    return 4;
            } return r < -1 ? e <= 1.5 ? 6 : 0 : (a = F(t), e <= 4.6 && r >= -.95 + a && r <= .9 + a ? 2 : (n = r - F(4.6) + .02) * n + (a = e - 4.65) * a <= 1 ? 3 : r >= .6 && e <= G(r) ? 1 : 0); }, kmax: function (r) { return r < -9.4 ? 2.1 : r < -1.95 ? 1.55 : r < 2 ? 5.7 : 1.9; }, s0: -14.35, s1: 23.05 }, dao: { shape: function (r, t) { var n, a, e, u = t < 0 ? -t : t; if (r < -18.05 || r > 30.05)
                return 0; if (r < -15.4)
                return r >= -16.35 ? u <= 2 ? 17 : 0 : (n = r + 16.35) * n / 2.8 + t * t / 3 <= 1 ? 17 : 0; if (r < -4.1)
                return u <= 1.55 ? 16 : 0; if (r < -3.3)
                return u <= 1.85 ? 15 : 0; if (r < -.25)
                return u <= 2.75 ? 14 : 0; if (r > 2.2 && r < 24 && t < -.4) {
                (e = Math.round((r - K[0]) / B)) < 0 ? e = 0 : e >= H && (e = H - 1);
                var f = (n = r - K[e]) * n + (a = t - L) * a, i = N + .34;
                if (f <= N * N)
                    return f <= .5476 ? 11 : 10;
                if (f <= i * i && t > L)
                    return 11;
            } if (r < 3.7 && u > 1.4) {
                if ((n = r - 1.85) * n + (a = u - 3.05) * a <= 1.72) {
                    var o = r - 2.15, l = u - 3.25;
                    return o * o + l * l <= .2 ? 13 : 12;
                }
                if (r < .85 && u <= 3)
                    return 12;
            } return r >= 0 && t <= X(r) && t >= j(r) ? 9 : 0; }, kmax: function (r) { return r < -15.4 ? 2 : r < -4.1 ? 1.55 : r < -3.3 ? 1.85 : r < -.25 ? 2.75 : r < 3.7 ? 4.45 : 4.65; }, s0: -18.05, s1: 30.05 }, thuong: { shape: Z(null), kmax: function (r) { return r > 36.7 ? 3.15 : r > 23.8 ? 6.8 : 1.45; }, s0: -28.45, s1: 48.05 } };
    function _(r, t, n, a) { return r > .22 ? a : r < -.22 ? t : n; }
    function rr(r, t, n, a, e, u, f, i) { var o = (r * a.lu + t * a.lv) / n; return o > .62 ? i : o > .18 ? f : o < -.38 ? e : u; }
    function tr(r, t, n, a, e, u) { return _(r / t * n.lv * 1.25, a, e, u); }
    function nr(r, t, n, a) { var e = (.72 * r + t) / 1.25, u = (.72 * r - t) / 1.25, f = e - Math.floor(e), i = u - Math.floor(u); return f < .2 || i < .2 ? T : _(t / n * a.lv * 1.25 + .05, T, A, k); }
    function ar(r, t, n, a, e, u, f) { var i, o, l, c, T, A, k = n < 0 ? -n : n; switch (r) {
        case 1: return o = (i = n >= 0 ? 1 : -1) * a.lv, e ? t > 21.2 ? d : o > -.25 ? M : p : u && t < 21 ? M : t < 2.4 ? _(o, s, h, v) : _(o, h, v, p);
        case 2: return l = ((c = t - F(n) + .02) > 0 ? 1 : -1) * a.lu * .9 + n / 5 * a.lv * .45, e && c < -.35 ? l > .1 ? I : E : _(l, y, x, E);
        case 3: return rr(t - F(4.6) + .02, k - 4.65, 1, { lu: a.lu, lv: a.lv * (n < 0 ? -1 : 1) }, y, x, E, I);
        case 4: return rr(t, n, 2.4, a, y, x, E, I);
        case 5: return l = (t * a.lu + n * a.lv) / .95, e ? D : l > .3 ? q : C;
        case 6: return nr(t, n, 1.5, a);
        case 7: return tr(n, 1.72, a, y, x, E);
        case 8: return rr(t + 12.25, n, 2.05, a, g, m, w, b);
        case 9:
            var O = X(t), R = j(t);
            return o = a.lv, e ? n > (O + R) / 2 ? t > 27 ? d : o > -.3 ? M : p : -o > .25 ? p : v : n < R + .7 ? -o > .25 ? v : s : t > 2.6 && t < 23.5 && n > R + 1.25 && n < R + 1.8 ? s : n > O - 1.45 ? _(o, h, v, p) : h;
        case 10:
            for (c = t, T = n - L, A = 0; A < K.length; A++)
                if (Math.abs(t - K[A]) <= N + .1) {
                    c = t - K[A];
                    break;
                }
            return (l = (c * a.lu + T * a.lv) / N) > .5 ? M : l > .02 ? p : l < -.4 ? h : v;
        case 11: return z;
        case 12: return rr(c = t - 1.85, T = k - 3.05, 1.31, { lu: a.lu, lv: a.lv * (n < 0 ? -1 : 1) }, y, x, E, I);
        case 13: return y;
        case 14: return k > .55 && k < 1.85 && Math.floor(2 * (t + 3.3)) % 2 == 0 || e && t > -.9 ? y : tr(n, 2.75, a, y, x, E);
        case 15: return tr(n, 1.85, a, g, m, w);
        case 16: return nr(t, n, 1.55, a);
        case 17: return t >= -16.35 ? tr(n, 2, a, g, m, w) : rr(t + 16.35, n, 1.9, a, g, m, w, b);
        case 18: return o = (i = n >= 0 ? 1 : -1) * a.lv, e ? t > 46 ? d : o > -.25 ? M : p : u ? M : _(o, h, v, p);
        case 19: return tr(n, .95, a, g, m, w);
        case 20: return rr(t - 34.05, n, 1.75, a, y, x, E, I);
        case 21: return _(1.2 * (l = k >= 1.6 ? (k - 2.42) / .82 * (n < 0 ? -1 : 1) * a.lv : (t > 30.5 ? 1 : -1) * a.lu), y, x, E);
        case 22:
            i = n >= 0 ? 1 : -1, c = t - 30.4, T = k - 9.3;
            var G = Math.sqrt(c * c + T * T);
            return e ? G < J ? M : v : _(.8 * (l = -c / G * a.lu - i * (T / G) * a.lv), h, v, p);
        case 23: return _(l = n / 1.12 * a.lv * 1.25, S, U, P);
        case 24: return tr(n, 1.38, a, y, x, E);
        case 25: return tr(n, 1.4, a, g, m, w);
    } return v; }
    r.raster = function (r, t, a) { a = a || {}; var f = $[r]; if (!f)
        return null; var i = f.shape, o = f.kmax, l = f.s0, c = f.s1; "thuong" === r && null != a.butt && (i = Z(a.butt), l = a.butt - .05); var s, h = a.scale || n, v = a.mirror ? -1 : 1, p = -Math.sin(t), M = Math.cos(t), d = v * Math.cos(t), g = v * Math.sin(t), m = a.light ? a.light.x : -.6, w = a.light ? a.light.y : -.8, b = { lu: p * m + M * w, lv: d * m + g * w }, y = 0; for (s = l; s <= c; s += 1)
        y = Math.max(y, o(s)); var x, E, I = [], T = []; for (x = 0; x < 2; x++)
        for (E = 0; E < 2; E++) {
            var A = x ? c : l, k = E ? y : -y;
            I.push(A * p + k * d), T.push(A * M + k * g);
        } var S, U, P, D, C, q, z, R, F, G, K, L = Math.floor(Math.min.apply(null, I) * h) - 2, N = Math.ceil(Math.max.apply(null, I) * h) + 2, X = Math.floor(Math.min.apply(null, T) * h) - 2, j = N - L, B = Math.ceil(Math.max.apply(null, T) * h) + 2 - X, H = new Uint8Array(j * B), J = new Uint8Array(26), Q = [], V = 1 / h, W = V / 4, Y = p, _ = d; for (U = 0; U < B; U++)
        for (S = 0; S < j; S++)
            if (K = (R = (L + S + .5) * V) * _ + (F = (X + U + .5) * V) * g, !((G = R * Y + F * M) < l - .45 || G > c + .45 || (K < 0 ? -K : K) > o(G) + .45))
                if (a.exact || (z = i(G, K), i((R = (L + S) * V) * Y + (F = (X + U) * V) * M, R * _ + F * g) !== z || i((R + V) * Y + F * M, (R + V) * _ + F * g) !== z || i(R * Y + (F + V) * M, R * _ + (F + V) * g) !== z || i((R + V) * Y + (F + V) * M, (R + V) * _ + (F + V) * g) !== z)) {
                    for (C = 0, Q.length = 0, D = 0; D < 4; D++)
                        for (F = (X + U) * V + (D + .5) * W, P = 0; P < 4; P++)
                            (z = i((R = (L + S) * V + (P + .5) * W) * Y + F * M, R * _ + F * g)) && (J[z] || Q.push(z), J[z]++, C++);
                    if (C >= 6) {
                        for (q = Q[0], P = 1; P < Q.length; P++)
                            J[Q[P]] > J[q] && (q = Q[P]);
                        H[U * j + S] = q;
                    }
                    for (P = 0; P < Q.length; P++)
                        J[Q[P]] = 0;
                }
                else
                    z && (H[U * j + S] = z); var rr = new Uint8Array(j * B), tr = Math.max(Math.abs(_), Math.abs(g)) * V; for (U = 0; U < B; U++)
        for (S = 0; S < j; S++) {
            var nr = U * j + S, er = H[nr];
            if (er) {
                G = (R = (L + S + .5) * V) * Y + (F = (X + U + .5) * V) * M, K = R * _ + F * g;
                var fr = S > 0 && !H[nr - 1] || S < j - 1 && !H[nr + 1] || U > 0 && !H[nr - j] || U < B - 1 && !H[nr + j], ir = K >= 0 && K < tr;
                rr[nr] = ar(er, G, K, b, fr && O[er] ? 1 : fr ? 2 : 0, ir);
            }
        } var or = new Uint8Array(rr); for (U = 0; U < B; U++)
        for (S = 0; S < j; S++) {
            var lr = U * j + S;
            if (!rr[lr]) {
                var cr = 0;
                S > 0 && rr[lr - 1] && (cr = ur(cr, u[rr[lr - 1]])), S < j - 1 && rr[lr + 1] && (cr = ur(cr, u[rr[lr + 1]])), U > 0 && rr[lr - j] && (cr = ur(cr, u[rr[lr - j]])), U < B - 1 && rr[lr + j] && (cr = ur(cr, u[rr[lr + j]])), cr && (or[lr] = cr);
            }
        } var sr = j, hr = B, vr = -1, pr = -1; for (U = 0; U < B; U++)
        for (S = 0; S < j; S++)
            or[U * j + S] && (S < sr && (sr = S), S > vr && (vr = S), U < hr && (hr = U), U > pr && (pr = U)); vr < 0 && (sr = hr = 0, vr = pr = 0); var Mr = vr - sr + 1, dr = pr - hr + 1, gr = new Uint8ClampedArray(Mr * dr * 4), mr = new Uint8Array(Mr * dr); for (U = 0; U < dr; U++)
        for (S = 0; S < Mr; S++) {
            var wr = or[(U + hr) * j + S + sr], br = e[wr], yr = 4 * (U * Mr + S);
            mr[U * Mr + S] = wr, br && (gr[yr] = br[0], gr[yr + 1] = br[1], gr[yr + 2] = br[2], gr[yr + 3] = 255);
        } return { w: Mr, h: dr, ox: -L - sr, oy: -X - hr, data: gr, labels: mr }; };
    var er = {};
    function ur(r, t) { return t ? r ? (er[t] || 0) > (er[r] || 0) ? t : r : t : r; }
    er[i] = 4, er[o] = 3, er[l] = 2, er[c] = 1;
    var fr = new Map, ir = [], or = {}, lr = 0, cr = 0;
    function sr() { return "undefined" != typeof performance && performance.now ? performance.now() : Date.now(); }
    function hr() { var r = sr(); return r - lr > 12 && (lr = r, cr = 0), cr < 3; }
    function vr(r) { var n = Math.round(r / t * a) % a; return n < 0 ? n + a : n; }
    function pr(n, e) { var u = sr(), f = r.raster(n, e / a * t), i = { w: f.w, h: f.h, ox: f.ox, oy: f.oy, canvas: null, raster: f }; if ("undefined" != typeof document && document.createElement) {
        var o = document.createElement("canvas");
        o.width = f.w, o.height = f.h;
        var l = o.getContext && o.getContext("2d");
        if (l && l.createImageData) {
            var c = l.createImageData(f.w, f.h);
            c.data.set(f.data), l.putImageData(c, 0, 0), i.canvas = o, i.raster = null;
        }
    } return fr.set(n + "|" + e, i), cr += sr() - u, i; }
    function Mr() { for (; ir.length && hr();) {
        var r = ir.shift();
        fr.has(r[0] + "|" + r[1]) || pr(r[0], r[1]);
    } }
    function dr(r, t) { var n = fr.get(r + "|" + t); if (n)
        return n; if (function (r, t) { if (!or[r]) {
        or[r] = 1;
        for (var n = 1; n <= a / 2; n++)
            ir.push([r, (t + n) % a]), ir.push([r, (t - n + a) % a]);
    } }(r, t), hr())
        return pr(r, t); for (var e = 1; e <= 6; e++)
        if (n = fr.get(r + "|" + (t + e) % a) || fr.get(r + "|" + (t - e + a) % a))
            return n; return pr(r, t); }
    r.has = function (r) { return !!$[r]; }, r.stepOf = vr, r.sprite = dr, r.cacheSize = function () { return fr.size; }, r.clear = function () { fr.clear(), ir.length = 0, or = {}; }, r.pump = Mr, r.draw = function (r, t, a, e, u) { if (!$[t] || !r || !r.drawImage)
        return !1; var f = dr(t, vr(a)); if (Mr(), !f)
        return !1; var i = Math.round(e * n) / n, o = Math.round(u * n) / n, l = !1; if (r.getTransform) {
        var c = r.getTransform();
        l = Math.sqrt(c.a * c.a + c.b * c.b) / n < .97;
    } var s = r.imageSmoothingEnabled; if (r.imageSmoothingEnabled = l, f.canvas)
        r.drawImage(f.canvas, i - f.ox / n, o - f.oy / n, f.w / n, f.h / n);
    else if (r.fillRect && f.raster)
        for (var h = f.raster, v = h.data, p = 0; p < h.w * h.h; p++)
            v[4 * p + 3] && (r.fillStyle = "rgb(" + v[4 * p] + "," + v[4 * p + 1] + "," + v[4 * p + 2] + ")", r.fillRect(i + (p % h.w - h.ox) / n, o + ((p / h.w | 0) - h.oy) / n, 1 / n, 1 / n)); return r.imageSmoothingEnabled = s, !0; };
}();

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #84: Bo64Tay
// ============================================================================
!function () {
    "use strict";
    __ns_.Bo64Tay = { y_bao_chu_sa: [[14, 91, 18, 82, 14, 91, 14, 92, 25, 73, 23, 71, 15, 95, 15, 96, -1, -1, -1, -1, 30, 75, 31, 75, 12, 87, 22, 71], [26, 90, 13, 85, 36, 95, 38, 88, 15, 69, 8, 65, 36, 94, 33, 97, -1, -1, -1, -1, 27, 57, 29, 56, 12, 85, 8, 68], [38, 90, 51, 85, 28, 95, 26, 88, 49, 69, 56, 65, 28, 94, 31, 97, -1, -1, -1, -1, 37, 57, 36, 56, 52, 85, 56, 68], [50, 90, 51, 88, 50, 90, 51, 88, 52, 88, 54, 68, 50, 92, 50, 92, -1, -1, -1, -1, 50, 88, 50, 88, 52, 92, 55, 65]], ngan_ho_y: [[13, 91, 12, 89, 13, 91, 13, 91, 25, 69, 21, 67, 13, 91, 13, 92, -1, -1, -1, -1, 29, 72, 31, 73, 23, 81, 19, 69], [37, 95, 40, 94, 37, 96, 40, 93, 14, 68, 11, 68, 37, 96, 37, 96, -1, -1, -1, -1, 30, 64, 30, 65, 18, 72, 10, 66], [27, 95, 24, 94, 27, 96, 24, 93, 50, 68, 53, 68, 27, 96, 27, 96, -1, -1, -1, -1, 34, 64, 34, 65, 46, 72, 54, 66], [50, 84, 50, 82, 50, 84, 52, 81, 52, 61, 57, 58, 50, 84, 50, 84, -1, -1, -1, -1, 50, 82, 50, 57, 50, 82, 55, 56]], bach_van_y: [[17, 90, 20, 83, 15, 90, 16, 89, 23, 73, 24, 66, 16, 94, 16, 95, -1, -1, -1, -1, 32, 77, 32, 77, 19, 81, 23, 68], [36, 87, 43, 88, 34, 87, 49, 89, 18, 67, 10, 61, 37, 91, 36, 92, -1, -1, -1, -1, 24, 66, 20, 72, 14, 80, 9, 61], [28, 87, 21, 88, 30, 87, 15, 89, 46, 67, 54, 61, 27, 91, 28, 92, -1, -1, -1, -1, 40, 66, 44, 72, 50, 80, 55, 61], [48, 91, 47, 91, 48, 91, 47, 91, 58, 58, 58, 58, 47, 91, 47, 91, -1, -1, -1, -1, 47, 91, 47, 91, 54, 67, 56, 53]], hac_bo_y: [[16, 85, 20, 79, 16, 85, 15, 82, 24, 70, 20, 66, 15, 86, 15, 87, -1, -1, -1, -1, 33, 67, 32, 66, 13, 89, 23, 65], [37, 87, 46, 85, 39, 88, 16, 79, 14, 68, 11, 62, 33, 88, 33, 88, -1, -1, -1, -1, 21, 66, 18, 71, 17, 64, 13, 59], [25, 87, 48, 78, 30, 87, 49, 75, 46, 70, 58, 63, 26, 87, 25, 87, -1, -1, -1, -1, 26, 87, 26, 87, 46, 66, 46, 66], [48, 84, 50, 79, 48, 87, 51, 84, 52, 58, 52, 58, 50, 86, 49, 86, -1, -1, -1, -1, 50, 86, 50, 86, 50, 86, 50, 86]], bach_huyen_dao_bao: [[19, 89, 18, 88, 20, 86, 16, 90, 26, 65, 17, 65, 17, 89, 17, 90, -1, -1, -1, -1, 26, 69, 31, 70, 19, 83, 19, 83], [41, 90, 39, 88, 38, 88, 17, 82, 12, 63, 10, 54, 30, 90, 31, 90, -1, -1, -1, -1, 15, 72, 35, 62, 8, 61, 11, 55], [23, 90, 25, 88, 26, 88, 47, 82, 52, 63, 54, 54, 34, 90, 33, 90, -1, -1, -1, -1, 49, 72, 30, 62, 56, 61, 53, 55], [49, 89, 50, 88, 49, 89, 48, 89, 48, 64, 58, 58, 49, 88, 50, 89, -1, -1, -1, -1, 49, 88, 49, 88, 54, 58, 58, 59]], bach_kim_chien_bao: [[17, 88, 17, 89, 16, 88, 16, 90, 23, 72, 18, 67, 15, 91, 15, 92, -1, -1, -1, -1, 23, 64, 28, 71, 12, 85, 21, 63], [45, 89, 46, 90, 47, 91, 44, 89, 18, 63, 12, 60, 39, 90, 38, 91, -1, -1, -1, -1, 35, 58, 30, 67, 20, 75, 11, 61], [22, 79, 20, 100, 27, 98, 36, 83, 43, 78, 51, 58, 29, 91, 22, 92, -1, -1, -1, -1, 27, 91, 28, 60, 46, 74, 53, 59], [50, 90, 50, 90, 50, 90, 50, 90, 47, 54, 53, 55, 50, 88, 50, 88, -1, -1, -1, -1, 49, 76, 47, 60, 51, 78, 53, 59]], bach_uong_bang_y: [[18, 89, 16, 92, 17, 92, 16, 92, 23, 71, 23, 71, 16, 92, 16, 93, -1, -1, -1, -1, 34, 69, 34, 69, 13, 86, 21, 67], [25, 93, 34, 95, 22, 92, 27, 95, 11, 69, 8, 65, 24, 94, 24, 93, -1, -1, -1, -1, 21, 70, 13, 69, 24, 85, 5, 68], [39, 93, 30, 95, 42, 92, 37, 95, 53, 69, 56, 65, 40, 94, 40, 93, -1, -1, -1, -1, 43, 70, 51, 69, 40, 85, 59, 68], [46, 89, 48, 92, 47, 92, 48, 92, 48, 92, 48, 92, 48, 92, 48, 92, -1, -1, -1, -1, 48, 92, 48, 92, 48, 92, 48, 92]], hao_nhien_nho_bao: [[15, 88, 14, 90, 15, 88, 14, 89, 20, 83, 20, 69, 14, 91, 14, 92, -1, -1, -1, -1, 29, 71, 31, 68, 8, 90, 22, 66], [44, 94, 46, 94, 20, 89, 15, 90, 15, 86, 8, 68, 39, 94, 37, 94, -1, -1, -1, -1, 21, 71, 23, 70, 11, 88, 12, 69], [20, 94, 18, 94, 44, 89, 49, 90, 49, 86, 56, 68, 25, 94, 27, 94, -1, -1, -1, -1, 43, 71, 41, 70, 54, 88, 52, 69], [49, 90, 50, 93, 49, 90, 50, 93, 46, 86, 46, 86, 50, 91, 49, 91, -1, -1, -1, -1, 50, 91, 50, 91, 50, 91, 50, 91]], kim_cang_the_bao: [[16, 88, 15, 89, 15, 88, 14, 91, 18, 84, 17, 85, 16, 89, 16, 90, -1, -1, -1, -1, 31, 78, 31, 78, 14, 88, 16, 88], [36, 90, 47, 90, 24, 87, 15, 81, 13, 86, 19, 74, 35, 90, 33, 90, -1, -1, -1, -1, 16, 72, 15, 77, 9, 89, 6, 69], [36, 90, 14, 90, 39, 88, 47, 83, 51, 85, 50, 74, 31, 91, 31, 91, -1, -1, -1, -1, 44, 72, 45, 68, 49, 83, 52, 69], [50, 90, 51, 90, 50, 90, 51, 90, 50, 90, 50, 90, 50, 90, 49, 89, -1, -1, -1, -1, 50, 90, 50, 90, 50, 90, 50, 90]], lung_ho_y: [[13, 92, 16, 88, 11, 93, 16, 88, 18, 77, 18, 69, 11, 93, 11, 94, -1, -1, -1, -1, 29, 73, 31, 79, 13, 83, 20, 67], [21, 90, 43, 94, 27, 94, 44, 95, 16, 69, 11, 64, 37, 95, 38, 95, -1, -1, -1, -1, 25, 75, 16, 76, 12, 84, 11, 65], [43, 90, 21, 94, 37, 94, 20, 95, 48, 69, 53, 64, 27, 95, 26, 95, -1, -1, -1, -1, 39, 75, 48, 76, 52, 84, 53, 65], [52, 93, 52, 93, 52, 93, 52, 93, 58, 72, 60, 57, 52, 93, 51, 93, -1, -1, -1, -1, 52, 93, 52, 93, 58, 83, 58, 58]], minh_chung_y: [[14, 87, 15, 86, 16, 86, 15, 87, 17, 79, 20, 67, 15, 87, 15, 88, -1, -1, -1, -1, 30, 69, 30, 69, 14, 81, 21, 65], [38, 89, 43, 86, 25, 87, 42, 89, 17, 83, 7, 69, 34, 89, 34, 89, -1, -1, -1, -1, 31, 60, 28, 60, 12, 84, 9, 64], [26, 89, 21, 86, 39, 87, 22, 89, 47, 83, 57, 69, 30, 89, 30, 89, -1, -1, -1, -1, 33, 60, 36, 60, 52, 84, 55, 64], [47, 87, 50, 84, 50, 86, 49, 84, 55, 70, 55, 70, 48, 87, 48, 86, -1, -1, -1, -1, 48, 87, 48, 87, 52, 63, 52, 63]], quan_vu_y: [[15, 87, 15, 86, 17, 84, 15, 89, 14, 89, 16, 66, 12, 90, 12, 91, -1, -1, -1, -1, 29, 76, 31, 73, 14, 87, 14, 87], [36, 90, 41, 88, 32, 91, 32, 91, 10, 73, 8, 61, 31, 90, 31, 91, -1, -1, -1, -1, 21, 76, 14, 79, 10, 85, 5, 64], [22, 93, 18, 91, 36, 88, 44, 84, 53, 85, 59, 59, 25, 92, 25, 91, -1, -1, -1, -1, 42, 71, 43, 70, 53, 84, 55, 58], [52, 87, 52, 87, 52, 87, 52, 87, 60, 62, 60, 62, 52, 87, 52, 87, -1, -1, -1, -1, 52, 87, 52, 87, 58, 56, 58, 56]], tan_moc_y: [[18, 84, 17, 91, 16, 91, 17, 91, 20, 79, 19, 79, 18, 90, 18, 91, -1, -1, -1, -1, 33, 69, 33, 70, 16, 79, 19, 66], [40, 89, 40, 90, 17, 85, 42, 88, 10, 70, 8, 58, 32, 90, 32, 89, -1, -1, -1, -1, 23, 69, 22, 68, 33, 80, 8, 58], [40, 90, 43, 88, 33, 88, 50, 82, 41, 65, 51, 61, 35, 90, 34, 90, -1, -1, -1, -1, 42, 67, 42, 66, 30, 84, 57, 65], [48, 86, 48, 91, 49, 92, 48, 91, 59, 63, 59, 63, 49, 92, 48, 91, -1, -1, -1, -1, 49, 92, 49, 92, 56, 79, 60, 63]], thanh_lam_y: [[17, 86, 20, 78, 16, 85, 16, 83, 22, 70, 20, 66, 18, 88, 18, 89, -1, -1, -1, -1, 30, 64, 30, 71, 13, 83, 21, 63], [42, 87, 46, 86, 33, 86, 45, 89, 14, 67, 7, 64, 34, 88, 36, 89, -1, -1, -1, -1, 22, 69, 22, 69, 14, 80, 6, 62], [22, 87, 18, 86, 31, 86, 19, 89, 50, 67, 57, 64, 30, 88, 28, 89, -1, -1, -1, -1, 42, 69, 42, 69, 50, 80, 58, 62], [48, 83, 49, 85, 49, 86, 49, 86, 51, 64, 54, 58, 48, 85, 49, 83, -1, -1, -1, -1, 48, 85, 48, 85, 52, 59, 52, 59]], thap_lang_y: [[20, 89, 16, 90, 20, 89, 18, 85, 19, 83, 22, 67, 17, 92, 17, 93, -1, -1, -1, -1, 35, 73, 32, 71, 14, 87, 21, 67], [29, 89, 40, 91, 29, 91, 23, 89, 16, 85, 6, 72, 29, 91, 29, 91, -1, -1, -1, -1, 21, 72, 18, 71, 32, 85, 8, 72], [33, 89, 41, 87, 35, 88, 20, 90, 47, 83, 55, 69, 34, 89, 35, 88, -1, -1, -1, -1, 42, 69, 43, 70, 35, 85, 50, 67], [44, 89, 49, 91, 44, 89, 49, 91, 47, 86, 57, 70, 47, 92, 47, 91, -1, -1, -1, -1, 47, 92, 47, 92, 55, 64, 55, 64]], tieu_bach_y: [[17, 93, 16, 92, 19, 88, 21, 88, 19, 88, 18, 74, 16, 93, 16, 94, -1, -1, -1, -1, 31, 73, 31, 73, 14, 91, 21, 73], [27, 91, 28, 92, 28, 92, 36, 95, 10, 89, 6, 75, 32, 92, 35, 92, -1, -1, -1, -1, 27, 94, 25, 96, 12, 90, 6, 71], [32, 92, 29, 92, 35, 91, 42, 89, 49, 87, 54, 72, 29, 93, 29, 92, -1, -1, -1, -1, 42, 71, 44, 68, 27, 90, 54, 67], [47, 93, 48, 92, 45, 88, 44, 88, 50, 88, 53, 68, 49, 93, 48, 93, -1, -1, -1, -1, 49, 93, 49, 93, 54, 67, 54, 67]], kim_truc_y: [[14, 80, 12, 86, 17, 82, 14, 86, 22, 64, 21, 62, 14, 87, 14, 88, -1, -1, -1, -1, 28, 66, 28, 66, 18, 83, 23, 63], [43, 88, 35, 87, 42, 87, 34, 87, 17, 65, 6, 62, 41, 88, 41, 88, -1, -1, -1, -1, 20, 69, 20, 68, 23, 62, 19, 60], [21, 88, 29, 87, 22, 87, 30, 87, 47, 65, 58, 62, 23, 88, 23, 88, -1, -1, -1, -1, 44, 69, 44, 68, 41, 62, 45, 60], [49, 88, 49, 88, 48, 87, 51, 87, 52, 61, 51, 58, 50, 89, 51, 89, -1, -1, -1, -1, 32, 66, 32, 66, 51, 87, 52, 61]], tieu_truc_y: [[18, 87, 21, 78, 22, 85, 13, 91, 24, 73, 20, 67, 15, 91, 15, 92, -1, -1, -1, -1, 31, 71, 31, 71, 12, 86, 22, 65], [35, 92, 42, 89, 29, 92, 46, 90, 13, 74, 12, 67, 34, 93, 35, 92, -1, -1, -1, -1, 22, 69, 17, 67, 8, 83, 6, 62], [29, 92, 22, 89, 35, 92, 18, 90, 51, 74, 52, 67, 30, 93, 29, 92, -1, -1, -1, -1, 42, 69, 47, 67, 56, 83, 58, 62], [49, 88, 43, 78, 49, 88, 51, 91, 49, 91, 49, 91, 49, 91, 49, 91, -1, -1, -1, -1, 49, 91, 49, 91, 53, 61, 53, 61]], tu_van_dao_bao: [[19, 85, 17, 87, 18, 85, 20, 85, 24, 67, 24, 67, 18, 88, 18, 89, -1, -1, -1, -1, 28, 69, 27, 68, 20, 81, 20, 81], [40, 86, 37, 84, 31, 83, 40, 86, 19, 61, 16, 59, 37, 85, 37, 85, -1, -1, -1, -1, 23, 64, 23, 66, 17, 74, 14, 62], [27, 85, 27, 84, 25, 84, 28, 84, 41, 60, 47, 60, 28, 86, 28, 85, -1, -1, -1, -1, 40, 64, 39, 66, 45, 75, 49, 61], [45, 85, 47, 87, 46, 85, 44, 85, 47, 57, 48, 55, 46, 88, 45, 88, -1, -1, -1, -1, 46, 88, 46, 88, 50, 58, 50, 58]], vuong_lap_y: [[15, 89, 15, 86, 14, 90, 15, 89, 15, 84, 19, 66, 14, 91, 14, 92, -1, -1, -1, -1, 30, 68, 30, 68, 11, 89, 18, 64], [30, 92, 31, 91, 35, 89, 38, 92, 12, 84, 10, 71, 32, 91, 31, 91, -1, -1, -1, -1, 21, 71, 16, 76, 11, 85, 8, 66], [24, 88, 41, 87, 39, 87, 45, 85, 47, 83, 53, 66, 32, 89, 31, 88, -1, -1, -1, -1, 39, 56, 45, 74, 47, 89, 50, 65], [51, 89, 51, 91, 54, 89, 52, 88, 50, 84, 50, 84, 52, 91, 52, 90, -1, -1, -1, -1, 52, 91, 52, 91, 59, 87, 58, 56]], xich_viem_y: [[16, 88, 17, 83, 16, 86, 14, 88, 17, 86, 25, 67, 14, 89, 14, 90, -1, -1, -1, -1, 30, 69, 30, 69, 13, 86, 21, 70], [33, 91, 46, 92, 46, 93, 30, 87, 21, 85, 11, 69, 40, 92, 39, 91, -1, -1, -1, -1, 26, 71, 23, 77, 19, 85, 14, 68], [30, 88, 29, 87, 24, 91, 31, 88, 45, 84, 48, 68, 25, 90, 24, 90, -1, -1, -1, -1, 37, 70, 37, 70, 26, 86, 48, 68], [51, 91, 51, 92, 53, 92, 51, 92, 51, 88, 56, 67, 51, 92, 52, 91, -1, -1, -1, -1, 51, 92, 51, 92, 53, 80, 55, 62]], huyet_tu_dao_bao: [[20, 83, 19, 86, 16, 88, 17, 90, 20, 74, 22, 64, 17, 87, 17, 88, -1, -1, -1, -1, 29, 62, 32, 68, 18, 76, 19, 64], [46, 85, 34, 87, 17, 80, 41, 88, 12, 82, 18, 59, 33, 89, 33, 88, -1, -1, -1, -1, 27, 60, 27, 68, 12, 74, 16, 61], [18, 85, 30, 87, 47, 80, 23, 88, 52, 82, 46, 59, 31, 89, 31, 88, -1, -1, -1, -1, 37, 60, 37, 68, 52, 74, 48, 61], [49, 87, 47, 84, 49, 87, 47, 84, 49, 87, 49, 87, 49, 87, 48, 87, -1, -1, -1, -1, 36, 62, 32, 68, 57, 52, 57, 52]], huyet_tu_nu_huyet_nguyet: [[15, 85, 13, 87, 18, 81, 17, 82, 18, 78, 21, 70, 17, 88, 17, 89, -1, -1, -1, -1, 29, 62, 30, 62, 17, 79, 19, 62], [49, 87, 36, 89, 8, 78, 32, 89, 18, 79, 17, 64, 36, 89, 36, 89, -1, -1, -1, -1, 24, 62, 20, 68, 18, 78, 8, 61], [15, 87, 28, 89, 56, 78, 32, 89, 45, 79, 46, 64, 27, 89, 27, 89, -1, -1, -1, -1, 39, 62, 43, 68, 45, 78, 55, 61], [47, 85, 50, 83, 53, 83, 47, 85, 49, 73, 49, 73, 47, 85, 47, 85, -1, -1, -1, -1, 48, 72, 48, 72, 48, 80, 50, 46]], kiem_tu_nam_thanh_tieu: [[14, 83, 14, 88, 15, 87, 23, 84, 21, 81, 15, 63, 17, 86, 17, 87, -1, -1, -1, -1, 31, 66, 31, 67, 12, 78, 18, 62], [45, 86, 42, 86, 47, 85, 43, 86, 34, 80, 10, 68, 36, 88, 35, 88, -1, -1, -1, -1, 18, 68, 23, 70, 18, 80, 9, 66], [19, 86, 22, 86, 17, 85, 21, 86, 30, 80, 54, 68, 28, 88, 29, 88, -1, -1, -1, -1, 46, 68, 41, 70, 46, 80, 55, 66], [49, 88, 49, 88, 49, 88, 49, 88, 42, 76, 52, 61, 49, 88, 47, 87, -1, -1, -1, -1, 33, 66, 33, 67, 54, 57, 54, 57]], kiem_tu_nu_nguyet_lam: [[12, 82, 25, 86, 12, 82, 13, 86, 20, 81, 14, 73, 15, 89, 15, 90, -1, -1, -1, -1, 26, 65, 29, 68, 17, 80, 16, 64], [44, 90, 35, 86, 12, 78, 27, 92, 19, 78, 9, 70, 35, 90, 36, 90, -1, -1, -1, -1, 31, 54, 24, 69, 11, 80, 10, 64], [20, 90, 29, 86, 52, 78, 37, 92, 45, 78, 55, 70, 29, 90, 28, 90, -1, -1, -1, -1, 33, 54, 40, 69, 53, 80, 54, 64], [49, 82, 49, 89, 49, 82, 49, 89, 44, 77, 52, 82, 49, 89, 49, 88, -1, -1, -1, -1, 38, 65, 35, 68, 56, 58, 56, 58]], kim_van_dao_bao: [[18, 88, 21, 72, 23, 74, 23, 78, 26, 72, 15, 74, 17, 89, 17, 90, -1, -1, -1, -1, 24, 76, 24, 76, 12, 87, 20, 66], [49, 85, 34, 88, 25, 93, 32, 89, 15, 72, 7, 67, 35, 83, 35, 82, -1, -1, -1, -1, 31, 83, 29, 79, 9, 82, 8, 64], [18, 86, 31, 88, 51, 75, 32, 88, 50, 73, 57, 67, 33, 91, 30, 84, -1, -1, -1, -1, 36, 78, 41, 78, 54, 83, 57, 64], [48, 84, 48, 84, 48, 84, 48, 84, 48, 84, 48, 84, 48, 84, 48, 84, -1, -1, -1, -1, 40, 76, 40, 76, 57, 58, 57, 58]], mi_tu_diep_vu: [[14, 92, 15, 91, 14, 88, 15, 89, 16, 77, 27, 68, 13, 89, 13, 90, -1, -1, -1, -1, 30, 69, 31, 73, 15, 80, 21, 72], [49, 94, 30, 98, 10, 89, 28, 98, 13, 82, 15, 67, 36, 95, 37, 88, -1, -1, -1, -1, 31, 64, 32, 83, 12, 82, 30, 60], [15, 94, 34, 98, 54, 89, 36, 98, 51, 82, 49, 67, 28, 95, 27, 88, -1, -1, -1, -1, 33, 64, 32, 83, 52, 82, 34, 60], [53, 82, 48, 100, 48, 82, 48, 100, 49, 82, 49, 82, 51, 82, 50, 81, -1, -1, -1, -1, 52, 76, 33, 73, 51, 82, 51, 82]], mi_tu_nam_huyen_diep: [[16, 85, 16, 93, 16, 85, 16, 93, 18, 82, 16, 69, 17, 93, 17, 94, -1, -1, -1, -1, 29, 71, 29, 75, 16, 87, 17, 70], [47, 90, 35, 94, 12, 81, 32, 94, 16, 82, 10, 73, 35, 92, 35, 92, -1, -1, -1, -1, 23, 67, 23, 67, 11, 84, 11, 70], [17, 90, 29, 94, 52, 81, 32, 94, 48, 82, 54, 73, 28, 92, 28, 92, -1, -1, -1, -1, 41, 67, 41, 67, 53, 84, 53, 70], [50, 91, 48, 91, 50, 91, 48, 91, 50, 91, 50, 91, 50, 91, 50, 91, -1, -1, -1, -1, 50, 70, 50, 71, 46, 64, 46, 64]], nam_luyen_khi_thanh_van: [[21, 88, 22, 84, 18, 93, 18, 93, 24, 76, 24, 69, 17, 93, 17, 94, -1, -1, -1, -1, 31, 73, 33, 73, 12, 88, 22, 69], [38, 94, 45, 90, 36, 94, 46, 90, 16, 76, 8, 68, 36, 94, 36, 93, -1, -1, -1, -1, 25, 72, 18, 69, 7, 86, 9, 66], [28, 93, 20, 92, 28, 93, 23, 94, 47, 75, 54, 66, 30, 93, 30, 93, -1, -1, -1, -1, 39, 68, 45, 67, 54, 84, 55, 64], [46, 92, 47, 93, 46, 92, 47, 93, 50, 74, 48, 63, 47, 93, 47, 93, -1, -1, -1, -1, 33, 73, 31, 73, 47, 76, 50, 60]], nam_luyen_khi_tram_sa: [[19, 84, 19, 83, 19, 84, 20, 85, 22, 71, 18, 65, 16, 80, 16, 81, -1, -1, -1, -1, 29, 70, 29, 70, 9, 86, 19, 65], [18, 82, 46, 89, 39, 89, 16, 78, 20, 63, 10, 56, 37, 91, 37, 91, -1, -1, -1, -1, 25, 69, 18, 75, 6, 80, 9, 63], [17, 84, 18, 88, 20, 87, 17, 84, 35, 72, 56, 67, 27, 91, 28, 91, -1, -1, -1, -1, 43, 64, 45, 70, 54, 73, 52, 58], [49, 84, 50, 83, 49, 84, 50, 83, 46, 88, 46, 88, 46, 88, 46, 87, -1, -1, -1, -1, 35, 70, 35, 70, 46, 88, 46, 88]], nam_luyen_khi_thach_phong: [[23, 87, 17, 91, 23, 87, 17, 91, 17, 91, 17, 91, 17, 91, 17, 92, -1, -1, -1, -1, 33, 71, 33, 71, 33, 75, 33, 75], [34, 90, 43, 89, 26, 89, 43, 89, 14, 71, 36, 79, 34, 91, 34, 91, -1, -1, -1, -1, 22, 67, 22, 67, 26, 80, 26, 80], [30, 90, 22, 89, 38, 89, 22, 89, 50, 71, 28, 79, 30, 91, 30, 91, -1, -1, -1, -1, 42, 67, 42, 67, 38, 80, 38, 80], [41, 87, 47, 91, 41, 87, 47, 91, 47, 91, 47, 91, 47, 91, 46, 91, -1, -1, -1, -1, 31, 71, 31, 71, 47, 91, 47, 91]], nam_tan_tu_truc_co_mac_van: [[22, 84, 17, 85, 17, 86, 22, 83, 23, 70, 24, 59, 19, 86, 19, 87, -1, -1, -1, -1, 31, 66, 29, 69, 22, 77, 19, 66], [42, 87, 18, 84, 18, 85, 41, 87, 18, 70, 5, 60, 34, 89, 33, 87, -1, -1, -1, -1, 20, 64, 20, 64, 10, 75, 14, 62], [22, 87, 46, 84, 46, 85, 23, 87, 46, 70, 59, 60, 30, 89, 31, 87, -1, -1, -1, -1, 44, 64, 45, 64, 54, 75, 50, 62], [47, 88, 47, 88, 47, 88, 47, 88, 51, 70, 55, 59, 47, 88, 46, 88, -1, -1, -1, -1, 33, 66, 35, 69, 45, 81, 47, 55]], nho_tu_nu_thanh_truc: [[15, 92, 16, 91, 20, 83, 16, 92, 19, 79, 20, 68, 15, 88, 15, 89, -1, -1, -1, -1, 29, 66, 30, 69, 20, 81, 19, 65], [45, 91, 28, 88, 12, 78, 44, 89, 28, 81, 10, 72, 37, 90, 37, 90, -1, -1, -1, -1, 18, 68, 19, 68, 21, 79, 9, 64], [19, 91, 36, 88, 52, 78, 20, 89, 36, 81, 54, 72, 27, 90, 27, 90, -1, -1, -1, -1, 45, 68, 44, 68, 43, 79, 55, 64], [56, 83, 43, 83, 56, 83, 45, 83, 45, 77, 56, 84, 48, 90, 49, 88, -1, -1, -1, -1, 35, 66, 34, 69, 55, 62, 55, 62]], nu_ao_quay_den: [[17, 83, 17, 86, 17, 83, 17, 86, 18, 76, 20, 66, 18, 86, 18, 87, -1, -1, -1, -1, 29, 65, 29, 65, 18, 76, 22, 65], [46, 83, 24, 84, 18, 82, 38, 86, 18, 83, 9, 67, 39, 88, 39, 88, -1, -1, -1, -1, 28, 66, 23, 72, 19, 81, 8, 65], [17, 83, 39, 84, 45, 82, 25, 86, 45, 83, 54, 67, 24, 88, 24, 88, -1, -1, -1, -1, 35, 66, 40, 72, 44, 81, 55, 65], [47, 84, 48, 86, 48, 84, 48, 86, 42, 74, 48, 60, 47, 86, 47, 86, -1, -1, -1, -1, 47, 66, 48, 66, 48, 76, 49, 56]], quan_dui_den: [[15, 80, 17, 82, 15, 84, 17, 82, 20, 76, 20, 62, 17, 85, 17, 86, -1, -1, -1, -1, 28, 61, 29, 63, 16, 78, 17, 81], [44, 84, 36, 85, 42, 84, 35, 86, 33, 79, 9, 63, 36, 88, 36, 88, -1, -1, -1, -1, 27, 58, 20, 70, 15, 76, 9, 63], [19, 84, 27, 85, 21, 84, 28, 86, 30, 79, 54, 63, 27, 88, 27, 88, -1, -1, -1, -1, 36, 58, 43, 70, 48, 76, 54, 63], [45, 86, 45, 81, 50, 87, 45, 81, 47, 75, 49, 57, 48, 87, 48, 87, -1, -1, -1, -1, 48, 67, 47, 65, 50, 78, 51, 55]], quy_tu_nam_u_minh: [[16, 84, 13, 86, 11, 88, 17, 87, 19, 81, 15, 69, 16, 91, 16, 92, -1, -1, -1, -1, 25, 68, 29, 70, 16, 83, 18, 68], [49, 89, 31, 84, 20, 80, 36, 90, 19, 81, 6, 67, 38, 92, 38, 92, -1, -1, -1, -1, 18, 67, 23, 74, 13, 81, 5, 68], [15, 89, 33, 84, 44, 80, 28, 90, 45, 81, 58, 67, 26, 92, 26, 92, -1, -1, -1, -1, 46, 67, 41, 74, 51, 81, 59, 68], [50, 92, 52, 85, 50, 92, 52, 85, 50, 92, 50, 92, 50, 92, 50, 92, -1, -1, -1, -1, 39, 68, 35, 70, 51, 89, 51, 89]], quy_tu_nu_u_hon: [[19, 81, 16, 89, 19, 81, 16, 89, 20, 80, 20, 66, 16, 91, 16, 92, -1, -1, -1, -1, 29, 68, 29, 71, 17, 83, 18, 66], [48, 88, 30, 90, 14, 79, 39, 90, 29, 80, 10, 68, 34, 88, 35, 88, -1, -1, -1, -1, 15, 67, 19, 70, 17, 80, 14, 65], [16, 88, 34, 90, 50, 79, 25, 90, 35, 80, 54, 68, 30, 88, 29, 88, -1, -1, -1, -1, 48, 67, 45, 70, 47, 80, 50, 65], [45, 81, 49, 89, 45, 81, 48, 89, 47, 91, 47, 91, 47, 91, 48, 91, -1, -1, -1, -1, 35, 68, 35, 71, 47, 91, 47, 91]], the_tu_nu_kim_cang: [[16, 82, 18, 78, 12, 81, 14, 80, 23, 79, 18, 62, 17, 85, 17, 86, -1, -1, -1, -1, 32, 58, 32, 68, 19, 77, 17, 60], [53, 84, 29, 85, 17, 78, 28, 83, 18, 77, 8, 62, 37, 86, 37, 86, -1, -1, -1, -1, 16, 64, 21, 66, 14, 75, 6, 57], [11, 84, 35, 85, 47, 78, 36, 83, 46, 77, 56, 62, 27, 86, 28, 86, -1, -1, -1, -1, 47, 64, 42, 66, 50, 75, 58, 57], [52, 84, 49, 83, 45, 67, 45, 67, 47, 64, 49, 66, 48, 83, 48, 83, -1, -1, -1, -1, 46, 66, 44, 67, 45, 68, 45, 58]], ho_ly_trang_hong: [[15, 87, 15, 80, 15, 88, 17, 78, 22, 67, 24, 66, 16, 87, 16, 88, -1, -1, -1, -1, 29, 66, 31, 73, 23, 83, 21, 67], [12, 81, 31, 89, 12, 80, 30, 91, 13, 70, 9, 67, 35, 96, 35, 96, -1, -1, -1, -1, 23, 66, 24, 65, 19, 81, 9, 64], [51, 81, 32, 89, 51, 80, 33, 91, 50, 70, 54, 67, 28, 96, 28, 96, -1, -1, -1, -1, 40, 66, 39, 65, 44, 81, 54, 64], [50, 92, 47, 90, 50, 93, 47, 89, 48, 65, 49, 65, 50, 93, 50, 93, -1, -1, -1, -1, 45, 82, 48, 83, 45, 82, 51, 59]], dao_si_ao_xanh: [[19, 85, 20, 78, 20, 85, 15, 84, 24, 65, 20, 63, 15, 89, 15, 90, -1, -1, -1, -1, 29, 69, 29, 69, 17, 80, 19, 62], [40, 90, 44, 88, 48, 93, 44, 88, 24, 67, 8, 64, 37, 92, 39, 90, -1, -1, -1, -1, 23, 68, 19, 67, 15, 80, 7, 65], [24, 90, 20, 88, 16, 93, 20, 88, 40, 67, 56, 64, 27, 92, 25, 90, -1, -1, -1, -1, 41, 68, 45, 67, 49, 80, 57, 65], [45, 85, 52, 87, 44, 85, 52, 87, 52, 64, 55, 61, 49, 89, 49, 89, -1, -1, -1, -1, 35, 69, 35, 69, 49, 89, 49, 89]], hac_tu_kiem_tran: [[19, 86, 22, 81, 21, 89, 23, 89, 24, 73, 24, 66, 20, 91, 20, 92, -1, -1, -1, -1, 29, 74, 33, 74, 11, 90, 11, 90], [31, 88, 41, 87, 30, 88, 13, 80, 14, 69, 8, 58, 30, 88, 30, 88, -1, -1, -1, -1, 29, 61, 33, 61, 17, 67, 7, 60], [36, 90, 24, 89, 37, 87, 48, 82, 50, 71, 55, 61, 36, 90, 35, 90, -1, -1, -1, -1, 38, 64, 49, 75, 52, 70, 56, 63], [45, 86, 42, 81, 43, 89, 41, 89, 44, 91, 44, 91, 44, 91, 43, 91, -1, -1, -1, -1, 35, 74, 31, 74, 44, 91, 44, 91]], kiem_tran_toc_bac: [[18, 75, 16, 84, 14, 88, 15, 88, 21, 69, 20, 64, 17, 88, 17, 89, -1, -1, -1, -1, 29, 71, 30, 75, 20, 75, 19, 64], [40, 90, 35, 91, 45, 91, 24, 79, 15, 70, 12, 67, 37, 91, 37, 90, -1, -1, -1, -1, 24, 65, 26, 71, 11, 72, 8, 59], [24, 90, 29, 91, 19, 91, 40, 79, 49, 70, 52, 67, 27, 91, 27, 90, -1, -1, -1, -1, 40, 65, 38, 71, 53, 72, 56, 59], [46, 70, 46, 70, 46, 70, 46, 70, 45, 61, 46, 60, 46, 70, 46, 70, -1, -1, -1, -1, 35, 71, 34, 75, 45, 60, 44, 60]], truc_co_bach_kim: [[21, 77, 20, 77, 18, 78, 19, 77, 19, 76, 22, 60, 20, 78, 20, 79, -1, -1, -1, -1, 32, 65, 32, 65, 20, 79, 22, 57], [31, 89, 31, 89, 36, 90, 33, 89, 14, 65, 9, 56, 30, 86, 28, 85, -1, -1, -1, -1, 24, 62, 20, 64, 15, 65, 9, 59], [33, 89, 33, 89, 28, 90, 31, 89, 50, 65, 55, 56, 34, 86, 36, 85, -1, -1, -1, -1, 40, 62, 44, 64, 49, 65, 55, 59], [43, 77, 44, 77, 46, 78, 45, 77, 55, 75, 53, 75, 44, 79, 44, 78, -1, -1, -1, -1, 56, 77, 32, 65, 58, 64, 54, 64]], nu_bach_tu: [[18, 83, 20, 80, 15, 86, 13, 88, 20, 65, 19, 66, 14, 88, 14, 89, -1, -1, -1, -1, 27, 95, 31, 69, 13, 84, 20, 64], [37, 87, 23, 98, 23, 95, 43, 89, 14, 67, 8, 64, 36, 87, 35, 86, -1, -1, -1, -1, 35, 91, 33, 90, 10, 80, 8, 62], [26, 87, 40, 97, 39, 94, 23, 91, 50, 66, 57, 65, 26, 88, 27, 88, -1, -1, -1, -1, 32, 64, 31, 65, 51, 82, 56, 64], [46, 83, 48, 87, 49, 86, 48, 87, 52, 64, 56, 57, 49, 86, 50, 88, -1, -1, -1, -1, 37, 95, 33, 69, 56, 58, 56, 58]], nu_sung_hoa_do: [[22, 83, 21, 75, 24, 83, 16, 83, 24, 68, 21, 62, 21, 85, 21, 86, -1, -1, -1, -1, 26, 57, 26, 57, 9, 81, 9, 81], [30, 85, 36, 84, 28, 84, 39, 85, 15, 65, 11, 64, 29, 85, 31, 84, -1, -1, -1, -1, 30, 61, 30, 61, 9, 79, 7, 63], [32, 86, 22, 86, 38, 84, 45, 77, 49, 70, 32, 55, 33, 87, 33, 87, -1, -1, -1, -1, 30, 58, 35, 61, 52, 77, 57, 67], [42, 83, 43, 75, 40, 83, 48, 83, 50, 67, 50, 67, 45, 84, 43, 85, -1, -1, -1, -1, 38, 57, 38, 57, 56, 56, 56, 56]], doc_tu_nam: [[17, 88, 22, 79, 22, 77, 21, 80, 23, 68, 23, 68, 16, 89, 16, 90, -1, -1, -1, -1, 16, 89, 16, 89, 13, 82, 13, 82], [52, 86, 34, 87, 13, 78, 32, 90, 17, 67, 6, 65, 36, 90, 36, 89, -1, -1, -1, -1, 23, 67, 18, 73, 9, 79, 5, 61], [12, 86, 25, 90, 52, 74, 29, 91, 48, 68, 51, 66, 28, 91, 28, 91, -1, -1, -1, -1, 41, 67, 45, 65, 49, 78, 57, 61], [51, 87, 50, 84, 51, 81, 51, 84, 50, 65, 47, 80, 48, 89, 48, 89, -1, -1, -1, -1, 43, 63, 43, 63, 52, 63, 52, 63]], doc_tu_nu: [[21, 83, 20, 79, 17, 91, 16, 90, 24, 68, 23, 67, 16, 92, 16, 93, -1, -1, -1, -1, 32, 71, 32, 71, 13, 83, 19, 65], [39, 90, 43, 89, 18, 79, 17, 80, 17, 64, 6, 64, 36, 90, 37, 90, -1, -1, -1, -1, 23, 66, 18, 66, 8, 80, 4, 60], [22, 90, 18, 90, 48, 77, 47, 78, 48, 67, 52, 64, 27, 91, 28, 91, -1, -1, -1, -1, 40, 66, 44, 64, 49, 78, 56, 60], [49, 91, 49, 88, 49, 91, 49, 88, 46, 65, 46, 82, 49, 91, 48, 90, -1, -1, -1, -1, 32, 71, 43, 63, 52, 63, 52, 63]], the_tu_nam: [[23, 78, 14, 88, 16, 88, 17, 88, 25, 67, 25, 67, 18, 91, 18, 92, -1, -1, -1, -1, 31, 65, 34, 68, 9, 85, 9, 85], [42, 87, 48, 88, 15, 72, 10, 70, 17, 62, 10, 54, 34, 91, 34, 91, -1, -1, -1, -1, 35, 73, 18, 66, 31, 76, 20, 63], [18, 91, 14, 89, 51, 75, 54, 73, 53, 71, 53, 54, 26, 94, 28, 92, -1, -1, -1, -1, 40, 64, 44, 73, 47, 69, 59, 61], [42, 81, 44, 80, 42, 82, 49, 88, 45, 68, 46, 69, 47, 91, 46, 91, -1, -1, -1, -1, 45, 71, 30, 68, 46, 69, 46, 63]], the_tu_nu_toc_dai: [[23, 78, 16, 86, 23, 74, 17, 87, 18, 74, 23, 60, 17, 86, 17, 87, -1, -1, -1, -1, 22, 73, 21, 74, 14, 78, 14, 78], [45, 87, 48, 86, 15, 77, 14, 80, 13, 66, 6, 59, 34, 87, 36, 87, -1, -1, -1, -1, 22, 52, 19, 64, 11, 58, 5, 57], [22, 86, 14, 86, 50, 77, 49, 79, 52, 66, 52, 58, 31, 88, 30, 88, -1, -1, -1, -1, 45, 65, 42, 52, 54, 57, 52, 57], [50, 85, 48, 83, 50, 85, 48, 83, 44, 67, 50, 56, 45, 87, 47, 86, -1, -1, -1, -1, 45, 68, 47, 67, 46, 63, 49, 57]], bach_kim_khong_vong: [[15, 75, 17, 79, 17, 72, 30, 80, 15, 77, 19, 66, 19, 89, 19, 90, -1, -1, -1, -1, 18, 80, 17, 85, 9, 84, 14, 71], [36, 83, 23, 82, 32, 80, 46, 91, 15, 71, 6, 64, 39, 98, 33, 79, -1, -1, -1, -1, 32, 67, 32, 67, 12, 79, 5, 62], [52, 82, 31, 99, 28, 78, 18, 93, 46, 69, 59, 65, 36, 90, 28, 73, -1, -1, -1, -1, 30, 82, 38, 79, 52, 80, 56, 62], [48, 94, 46, 85, 48, 94, 55, 83, 43, 60, 50, 78, 46, 82, 49, 97, -1, -1, -1, -1, 49, 97, 49, 97, 53, 60, 53, 60]], bich_mi_linh_ton: [[22, 85, 22, 81, 18, 85, 17, 83, 22, 68, 19, 66, 20, 87, 19, 87, -1, -1, -1, -1, 30, 71, 30, 71, 9, 84, 19, 65], [23, 82, 45, 86, 26, 86, 44, 91, 14, 68, 6, 69, 28, 86, 30, 86, -1, -1, -1, -1, 23, 70, 18, 68, 8, 84, 6, 68], [36, 82, 44, 82, 45, 79, 30, 88, 53, 69, 59, 64, 34, 88, 34, 88, -1, -1, -1, -1, 44, 69, 44, 66, 55, 82, 59, 63], [42, 85, 42, 81, 46, 85, 47, 83, 44, 87, 44, 87, 44, 87, 45, 87, -1, -1, -1, -1, 34, 71, 34, 71, 58, 62, 58, 62]], nam_do_den: [[20, 86, 21, 78, 19, 90, 13, 87, 24, 71, 19, 66, 17, 91, 17, 92, -1, -1, -1, -1, 30, 76, 30, 76, 10, 85, 10, 85], [30, 88, 12, 79, 30, 88, 39, 87, 13, 65, 8, 64, 30, 89, 32, 90, -1, -1, -1, -1, 21, 68, 21, 68, 8, 81, 6, 60], [25, 88, 17, 86, 43, 83, 15, 85, 48, 67, 58, 63, 35, 88, 37, 88, -1, -1, -1, -1, 41, 69, 41, 69, 53, 84, 58, 61], [51, 87, 43, 78, 51, 87, 51, 87, 59, 60, 59, 60, 47, 91, 47, 91, -1, -1, -1, -1, 34, 76, 34, 76, 57, 56, 57, 56]], nu_thanh_ngoc: [[18, 93, 21, 81, 22, 91, 15, 92, 20, 64, 18, 66, 16, 92, 16, 93, -1, -1, -1, -1, 20, 65, 20, 65, 14, 85, 22, 65], [35, 94, 45, 91, 28, 93, 47, 92, 15, 69, 9, 67, 35, 92, 36, 92, -1, -1, -1, -1, 35, 65, 35, 66, 15, 81, 6, 67], [29, 94, 19, 91, 36, 93, 18, 92, 48, 68, 53, 68, 30, 92, 30, 92, -1, -1, -1, -1, 30, 66, 30, 67, 49, 82, 56, 66], [49, 92, 48, 92, 49, 92, 48, 92, 45, 66, 45, 65, 48, 92, 48, 91, -1, -1, -1, -1, 45, 66, 44, 66, 44, 64, 53, 64]], nu_tim_den: [[20, 85, 22, 77, 18, 84, 30, 94, 26, 67, 23, 62, 20, 85, 20, 86, -1, -1, -1, -1, 26, 59, 26, 59, 13, 78, 33, 86], [40, 86, 30, 62, 31, 62, 30, 62, 14, 69, 5, 62, 34, 87, 33, 87, -1, -1, -1, -1, 31, 62, 33, 62, 10, 77, 4, 59], [28, 86, 33, 63, 37, 85, 33, 62, 47, 68, 55, 63, 32, 86, 33, 86, -1, -1, -1, -1, 33, 61, 32, 61, 43, 86, 56, 59], [45, 89, 46, 89, 45, 89, 46, 89, 46, 89, 46, 89, 46, 89, 45, 89, -1, -1, -1, -1, 38, 59, 38, 59, 46, 89, 46, 89]], mai_ngung_y: [[16, 93, 23, 79, 16, 93, 23, 79, 23, 72, 23, 72, 16, 92, 16, 93, -1, -1, -1, -1, 16, 93, 16, 93, 10, 86, 10, 86], [37, 89, 49, 87, 20, 86, 11, 81, 13, 74, 5, 65, 34, 93, 35, 93, -1, -1, -1, -1, 20, 67, 20, 67, 27, 79, 4, 61], [25, 91, 16, 88, 43, 87, 16, 88, 52, 74, 58, 64, 32, 92, 31, 91, -1, -1, -1, -1, 44, 70, 45, 67, 52, 80, 60, 62], [48, 93, 50, 84, 48, 93, 50, 84, 48, 67, 57, 60, 48, 93, 48, 92, -1, -1, -1, -1, 48, 93, 48, 93, 49, 78, 55, 60]], phai_linh_y: [[17, 86, 17, 86, 22, 77, 23, 76, 23, 75, 20, 65, 16, 90, 16, 91, -1, -1, -1, -1, 16, 90, 16, 90, 16, 90, 16, 90], [32, 88, 23, 75, 17, 81, 14, 78, 12, 71, 5, 63, 32, 91, 33, 90, -1, -1, -1, -1, 20, 68, 17, 68, 8, 83, 27, 79], [33, 87, 40, 74, 47, 82, 55, 74, 48, 74, 59, 61, 30, 90, 29, 90, -1, -1, -1, -1, 43, 68, 46, 72, 52, 81, 32, 80], [49, 87, 49, 88, 49, 87, 49, 88, 47, 88, 47, 88, 47, 88, 47, 88, -1, -1, -1, -1, 47, 88, 47, 88, 50, 57, 50, 57]], nam_luyen_khi_thanh_lam: [[15, 93, 15, 90, 15, 93, 15, 90, 30, 80, 30, 80, 15, 93, 15, 94, -1, -1, -1, -1, 32, 66, 32, 66, 26, 63, 26, 63], [31, 90, 36, 97, 48, 92, 16, 89, 37, 99, 37, 99, 37, 99, 37, 99, -1, -1, -1, -1, 18, 62, 18, 62, 9, 58, 9, 58], [15, 90, 24, 96, 35, 89, 31, 94, 46, 59, 60, 66, 28, 96, 28, 96, -1, -1, -1, -1, 46, 61, 46, 63, 46, 58, 53, 59], [49, 93, 51, 95, 51, 93, 51, 95, 51, 94, 51, 94, 51, 94, 51, 94, -1, -1, -1, -1, 32, 66, 32, 66, 52, 93, 52, 93]], than_su_phap_bao: [[18, 87, 21, 79, 21, 86, 15, 84, 25, 73, 22, 66, 15, 90, 15, 91, -1, -1, -1, -1, 33, 72, 33, 72, 10, 84, 22, 64], [31, 92, 39, 91, 27, 93, 42, 92, 10, 73, 10, 67, 31, 94, 32, 94, -1, -1, -1, -1, 20, 68, 15, 67, 7, 83, 5, 63], [35, 92, 24, 90, 37, 91, 21, 93, 53, 74, 58, 68, 33, 92, 35, 92, -1, -1, -1, -1, 46, 70, 51, 66, 58, 86, 36, 82], [47, 91, 48, 91, 49, 89, 49, 92, 48, 91, 48, 91, 48, 91, 49, 91, -1, -1, -1, -1, 31, 72, 43, 62, 51, 58, 51, 58]], ly_hoa_y: [[20, 90, 20, 82, 24, 88, 16, 94, 26, 75, 26, 75, 19, 92, 19, 93, -1, -1, -1, -1, 18, 92, 18, 92, 12, 89, 12, 89], [37, 90, 44, 88, 29, 91, 46, 91, 15, 74, 34, 83, 33, 91, 35, 91, -1, -1, -1, -1, 17, 77, 17, 77, 10, 87, 31, 83], [29, 89, 24, 88, 35, 87, 22, 89, 52, 74, 27, 81, 33, 90, 33, 90, -1, -1, -1, -1, 33, 90, 33, 90, 55, 84, 37, 81], [48, 90, 48, 90, 48, 90, 48, 90, 48, 66, 48, 66, 48, 90, 50, 89, -1, -1, -1, -1, 48, 90, 48, 90, 51, 60, 51, 60]], nam_luyen_khi_hoang_lam: [[19, 86, 23, 78, 23, 84, 23, 78, 26, 69, 20, 69, 17, 91, 17, 92, -1, -1, -1, -1, 32, 73, 33, 73, 13, 88, 21, 67], [36, 93, 41, 84, 33, 93, 41, 83, 12, 72, 11, 68, 35, 93, 34, 94, -1, -1, -1, -1, 35, 67, 20, 70, 9, 83, 4, 65], [26, 92, 23, 81, 35, 90, 23, 81, 50, 70, 55, 66, 29, 92, 28, 91, -1, -1, -1, -1, 27, 65, 29, 65, 54, 81, 56, 63], [50, 90, 50, 90, 50, 90, 50, 90, 50, 90, 50, 90, 50, 90, 50, 90, -1, -1, -1, -1, 32, 73, 31, 73, 54, 60, 54, 60]], bach_hoa_y: [[16, 87, 23, 85, 23, 87, 13, 84, 26, 69, 23, 84, 16, 87, 16, 88, -1, -1, -1, -1, 32, 62, 32, 62, 25, 77, 21, 61], [34, 86, 25, 71, 30, 86, 26, 71, 11, 70, 6, 59, 24, 69, 24, 70, -1, -1, -1, -1, 33, 61, 33, 61, 10, 72, 11, 54], [32, 87, 37, 72, 32, 86, 24, 86, 52, 69, 58, 60, 30, 86, 30, 87, -1, -1, -1, -1, 28, 60, 29, 59, 54, 57, 39, 55], [48, 88, 48, 87, 48, 87, 48, 87, 44, 61, 46, 61, 49, 87, 49, 87, -1, -1, -1, -1, 37, 58, 37, 58, 48, 87, 44, 60]], hac_y_mach_bac: [[18, 85, 21, 76, 17, 85, 15, 86, 24, 72, 20, 65, 15, 91, 15, 92, -1, -1, -1, -1, 33, 70, 32, 70, 11, 87, 21, 65], [32, 86, 41, 86, 32, 87, 41, 85, 12, 73, 6, 65, 32, 90, 31, 89, -1, -1, -1, -1, 20, 69, 15, 69, 6, 80, 6, 62], [32, 89, 20, 83, 25, 87, 22, 83, 55, 71, 58, 64, 33, 90, 33, 89, -1, -1, -1, -1, 43, 66, 46, 67, 56, 83, 58, 61], [49, 87, 48, 82, 47, 87, 48, 82, 49, 56, 49, 56, 50, 87, 50, 89, -1, -1, -1, -1, 31, 70, 33, 70, 57, 58, 57, 58]], hoa_lap_y: [[20, 86, 16, 83, 25, 69, 18, 86, 24, 68, 22, 64, 23, 84, 23, 85, -1, -1, -1, -1, 32, 67, 31, 70, 13, 80, 21, 64], [24, 88, 37, 89, 25, 91, 12, 80, 17, 73, 6, 64, 26, 87, 26, 88, -1, -1, -1, -1, 25, 68, 20, 64, 12, 81, 9, 67], [40, 88, 51, 73, 43, 89, 50, 74, 49, 74, 58, 64, 38, 87, 38, 88, -1, -1, -1, -1, 40, 66, 42, 72, 53, 83, 58, 64], [47, 92, 48, 92, 47, 92, 48, 92, 51, 72, 54, 60, 47, 91, 47, 91, -1, -1, -1, -1, 49, 77, 49, 77, 54, 90, 59, 66]], huyet_ngoc_tu_y: [[20, 82, 22, 73, 24, 80, 11, 87, 26, 66, 22, 63, 17, 87, 17, 88, -1, -1, -1, -1, 33, 64, 33, 65, 10, 82, 22, 62], [30, 89, 39, 84, 28, 89, 11, 76, 11, 65, 11, 61, 31, 88, 30, 88, -1, -1, -1, -1, 22, 62, 15, 63, 18, 82, 12, 61], [31, 86, 19, 85, 47, 85, 57, 77, 53, 68, 53, 61, 37, 87, 35, 86, -1, -1, -1, -1, 44, 63, 48, 62, 40, 81, 56, 60], [50, 85, 48, 86, 50, 90, 48, 86, 51, 66, 52, 68, 48, 87, 47, 87, -1, -1, -1, -1, 50, 68, 50, 68, 44, 68, 56, 54]], tu_lam_thien_y: [[21, 81, 23, 75, 19, 81, 30, 79, 24, 68, 22, 57, 17, 83, 17, 84, -1, -1, -1, -1, 30, 66, 33, 70, 13, 78, 22, 60], [34, 85, 43, 85, 30, 85, 14, 82, 16, 65, 11, 55, 31, 85, 33, 85, -1, -1, -1, -1, 24, 63, 16, 64, 18, 63, 9, 57], [34, 85, 22, 85, 36, 84, 50, 78, 48, 67, 52, 55, 34, 85, 34, 85, -1, -1, -1, -1, 40, 63, 44, 62, 44, 64, 53, 62], [50, 83, 46, 81, 48, 84, 47, 82, 49, 72, 52, 64, 48, 83, 47, 83, -1, -1, -1, -1, 48, 68, 48, 68, 46, 70, 55, 52]], tu_si_thuong_co: [[18, 88, 18, 82, 21, 89, 14, 87, 23, 76, 18, 69, 20, 90, 20, 91, -1, -1, -1, -1, 31, 70, 33, 71, 11, 84, 19, 66], [37, 89, 53, 85, 32, 89, 53, 88, 16, 68, 7, 62, 35, 90, 36, 89, -1, -1, -1, -1, 32, 58, 34, 54, 10, 78, 7, 60], [27, 92, 18, 88, 34, 89, 17, 90, 49, 67, 58, 64, 29, 90, 28, 91, -1, -1, -1, -1, 32, 60, 31, 59, 54, 79, 30, 79], [46, 87, 49, 84, 48, 88, 49, 84, 49, 67, 53, 62, 45, 89, 46, 90, -1, -1, -1, -1, 33, 70, 31, 71, 52, 60, 52, 60]], rau_trang_lao_to: [[19, 84, 14, 85, 13, 85, 18, 85, 21, 68, 16, 63, 12, 85, 12, 86, -1, -1, -1, -1, 30, 66, 31, 74, 11, 85, 22, 62], [32, 84, 36, 83, 30, 84, 20, 75, 17, 64, 12, 60, 32, 84, 32, 84, -1, -1, -1, -1, 21, 63, 16, 63, 14, 78, 11, 62], [32, 87, 25, 87, 31, 87, 14, 85, 44, 68, 46, 66, 31, 87, 31, 87, -1, -1, -1, -1, 40, 63, 45, 74, 36, 84, 52, 64], [44, 93, 51, 77, 47, 92, 47, 94, 44, 91, 44, 93, 47, 92, 45, 93, -1, -1, -1, -1, 46, 94, 45, 94, 43, 93, 43, 93]], vuong_lam_hac_bao: [[19, 82, 20, 72, 23, 82, 14, 79, 23, 64, 19, 64, 16, 89, 16, 90, -1, -1, -1, -1, 30, 68, 30, 68, 12, 80, 21, 64], [31, 90, 41, 85, 29, 89, 13, 82, 13, 66, 7, 64, 34, 90, 32, 91, -1, -1, -1, -1, 23, 67, 19, 68, 11, 80, 6, 60], [35, 87, 22, 87, 39, 83, 47, 76, 47, 66, 55, 61, 32, 88, 33, 88, -1, -1, -1, -1, 42, 65, 43, 63, 54, 78, 55, 59], [47, 85, 47, 85, 47, 85, 47, 85, 47, 85, 47, 85, 47, 85, 46, 85, -1, -1, -1, -1, 34, 68, 34, 68, 47, 85, 47, 85]], dao_truong_toc_bac: [[15, 87, 20, 78, 20, 74, 19, 77, 17, 72, 19, 65, 18, 89, 18, 90, -1, -1, -1, -1, 29, 74, 29, 71, 11, 81, 18, 66], [11, 75, 39, 88, 11, 75, 39, 88, 10, 70, 4, 65, 31, 92, 31, 93, -1, -1, -1, -1, 25, 68, 16, 66, 6, 80, 4, 64], [18, 92, 32, 88, 53, 76, 47, 82, 52, 75, 59, 63, 33, 92, 33, 93, -1, -1, -1, -1, 40, 63, 49, 76, 56, 86, 59, 62], [49, 87, 44, 78, 44, 74, 45, 77, 46, 89, 46, 89, 46, 89, 46, 90, -1, -1, -1, -1, 35, 74, 35, 71, 46, 89, 46, 89]], nam_luyen_khi_huyet_anh: [[18, 85, 24, 80, 22, 84, 24, 80, 27, 68, 22, 64, 18, 89, 18, 90, -1, -1, -1, -1, 31, 70, 31, 70, 11, 85, 20, 65], [42, 90, 44, 87, 31, 89, 15, 71, 18, 67, 6, 63, 35, 89, 37, 89, -1, -1, -1, -1, 25, 66, 19, 67, 10, 79, 30, 78], [45, 83, 17, 86, 39, 88, 48, 73, 49, 66, 59, 62, 30, 89, 30, 89, -1, -1, -1, -1, 42, 66, 46, 64, 52, 82, 57, 62], [46, 84, 49, 85, 46, 84, 49, 85, 48, 63, 48, 63, 46, 87, 45, 85, -1, -1, -1, -1, 33, 70, 33, 70, 49, 82, 51, 56]], nam_luyen_khi_bach_y: [[22, 88, 20, 78, 23, 88, 15, 90, 23, 70, 19, 67, 15, 92, 15, 93, -1, -1, -1, -1, 32, 74, 32, 74, 10, 89, 20, 66], [33, 94, 45, 90, 31, 94, 13, 79, 15, 71, 11, 67, 33, 93, 33, 94, -1, -1, -1, -1, 22, 70, 18, 68, 10, 83, 7, 62], [30, 91, 18, 88, 34, 92, 52, 76, 49, 70, 55, 66, 29, 92, 29, 92, -1, -1, -1, -1, 42, 70, 44, 68, 34, 77, 57, 62], [48, 91, 48, 91, 48, 91, 48, 91, 47, 59, 47, 59, 48, 91, 48, 91, -1, -1, -1, -1, 48, 91, 48, 91, 54, 60, 54, 60]], nam_luyen_khi_tu_quang: [[19, 84, 20, 83, 18, 80, 16, 91, 23, 67, 18, 66, 17, 89, 17, 90, -1, -1, -1, -1, 30, 72, 30, 72, 10, 86, 21, 65], [37, 91, 48, 88, 26, 90, 12, 72, 16, 65, 6, 64, 38, 91, 37, 91, -1, -1, -1, -1, 23, 67, 18, 66, 10, 81, 7, 61], [28, 88, 21, 86, 35, 88, 54, 77, 52, 63, 58, 62, 30, 89, 30, 89, -1, -1, -1, -1, 44, 67, 48, 67, 55, 80, 59, 63], [45, 85, 46, 82, 45, 85, 46, 82, 41, 87, 41, 87, 45, 85, 46, 86, -1, -1, -1, -1, 41, 90, 41, 90, 45, 85, 45, 85]], nu_luyen_khi_hac_y: [[18, 80, 21, 72, 22, 80, 13, 87, 21, 69, 16, 66, 16, 89, 16, 90, -1, -1, -1, -1, 29, 68, 29, 68, 12, 83, 19, 64], [30, 91, 44, 85, 26, 89, 14, 76, 14, 71, 5, 64, 31, 90, 29, 90, -1, -1, -1, -1, 21, 66, 16, 74, 7, 79, 5, 63], [32, 86, 19, 84, 37, 87, 49, 70, 48, 67, 58, 60, 35, 87, 35, 87, -1, -1, -1, -1, 41, 62, 47, 61, 54, 79, 58, 58], [47, 80, 47, 86, 42, 80, 47, 86, 47, 89, 47, 89, 47, 89, 48, 89, -1, -1, -1, -1, 47, 89, 47, 89, 47, 86, 49, 57]], nu_luyen_khi_thanh_y: [[17, 89, 21, 76, 17, 89, 21, 76, 21, 73, 22, 68, 18, 89, 18, 90, -1, -1, -1, -1, 32, 74, 30, 73, 10, 87, 20, 67], [36, 91, 44, 87, 31, 92, 11, 82, 13, 70, 8, 64, 34, 91, 35, 91, -1, -1, -1, -1, 21, 68, 17, 68, 10, 84, 7, 62], [34, 89, 22, 87, 34, 89, 51, 73, 51, 69, 59, 60, 34, 89, 34, 88, -1, -1, -1, -1, 43, 66, 43, 66, 55, 80, 38, 77], [48, 89, 49, 82, 49, 86, 49, 82, 50, 58, 50, 58, 46, 89, 46, 88, -1, -1, -1, -1, 46, 89, 46, 89, 51, 57, 51, 57]], nu_luyen_khi_y_nu: [[17, 85, 15, 74, 15, 86, 15, 84, 23, 68, 22, 62, 16, 84, 16, 85, -1, -1, -1, -1, 30, 68, 30, 68, 30, 61, 17, 71], [33, 88, 43, 79, 30, 82, 24, 80, 16, 61, 7, 62, 33, 82, 34, 88, -1, -1, -1, -1, 16, 71, 28, 64, 7, 82, 7, 59], [31, 87, 21, 78, 35, 86, 42, 77, 50, 61, 57, 62, 31, 87, 30, 81, -1, -1, -1, -1, 41, 74, 37, 62, 51, 80, 55, 60], [47, 84, 48, 84, 47, 84, 48, 84, 46, 56, 46, 56, 47, 84, 45, 77, -1, -1, -1, -1, 34, 68, 34, 68, 47, 84, 47, 84]], nu_luyen_khi_y_nu_kem_reu: [[20, 78, 23, 75, 20, 78, 23, 75, 24, 66, 20, 67, 17, 90, 17, 91, -1, -1, -1, -1, 29, 73, 30, 71, 12, 86, 19, 65], [36, 92, 43, 89, 28, 91, 16, 80, 16, 62, 5, 64, 35, 92, 35, 92, -1, -1, -1, -1, 23, 69, 17, 68, 8, 83, 5, 63], [30, 91, 21, 88, 34, 91, 51, 79, 50, 64, 56, 65, 30, 91, 30, 91, -1, -1, -1, -1, 46, 69, 46, 69, 55, 83, 56, 63], [46, 90, 46, 90, 46, 90, 46, 90, 46, 90, 46, 90, 46, 90, 47, 89, -1, -1, -1, -1, 35, 73, 34, 71, 46, 90, 46, 90]], nu_luyen_khi_y_nu_vang_cam: [[14, 77, 16, 79, 14, 79, 15, 85, 19, 75, 16, 72, 17, 82, 17, 83, -1, -1, -1, -1, 17, 82, 17, 82, 12, 83, 16, 73], [35, 83, 45, 82, 31, 81, 21, 82, 16, 66, 6, 60, 36, 87, 35, 81, -1, -1, -1, -1, 30, 55, 28, 62, 9, 78, 6, 57], [30, 88, 22, 79, 30, 89, 22, 79, 50, 67, 37, 61, 30, 88, 31, 82, -1, -1, -1, -1, 36, 58, 39, 64, 47, 73, 35, 77], [47, 78, 52, 72, 48, 74, 52, 72, 47, 57, 51, 58, 49, 83, 48, 77, -1, -1, -1, -1, 50, 63, 50, 63, 49, 77, 51, 54]], nu_luyen_khi_y_nu_xanh_ngoc: [[17, 83, 18, 77, 22, 71, 14, 87, 23, 70, 20, 66, 17, 88, 17, 89, -1, -1, -1, -1, 31, 70, 31, 70, 9, 86, 20, 64], [35, 90, 44, 88, 30, 89, 13, 83, 13, 73, 6, 65, 35, 89, 36, 89, -1, -1, -1, -1, 21, 68, 16, 65, 8, 81, 6, 62], [30, 86, 19, 86, 29, 86, 19, 86, 49, 68, 58, 63, 28, 86, 28, 86, -1, -1, -1, -1, 36, 55, 46, 64, 55, 78, 35, 53], [47, 83, 46, 77, 42, 71, 50, 87, 48, 88, 48, 88, 48, 88, 47, 88, -1, -1, -1, -1, 33, 70, 33, 70, 51, 61, 51, 61]], toc_truong_hoa_vu: [[14, 88, 17, 85, 21, 76, 16, 86, 23, 70, 20, 65, 16, 88, 16, 87, -1, -1, -1, -1, 16, 88, 16, 88, 16, 88, 16, 88], [44, 84, 12, 66, 7, 68, 14, 69, 13, 65, 5, 60, 30, 87, 32, 87, -1, -1, -1, -1, 30, 87, 30, 87, 30, 87, 30, 87], [19, 85, 50, 71, 53, 69, 50, 71, 51, 70, 58, 61, 36, 85, 36, 84, -1, -1, -1, -1, 36, 85, 36, 85, 36, 85, 36, 85], [50, 88, 47, 85, 43, 76, 48, 86, 48, 88, 48, 88, 48, 88, 48, 87, -1, -1, -1, -1, 48, 88, 48, 88, 48, 88, 48, 88]], toc_truong_lam_vu: [[18, 83, 19, 84, 23, 70, 18, 83, 25, 68, 19, 62, 20, 84, 20, 84, -1, -1, -1, -1, 20, 84, 20, 84, 20, 84, 20, 84], [46, 84, 12, 69, 9, 72, 13, 74, 13, 69, 6, 63, 34, 86, 34, 87, -1, -1, -1, -1, 34, 86, 34, 86, 34, 86, 34, 86], [22, 84, 50, 68, 52, 72, 49, 71, 49, 66, 56, 60, 32, 84, 31, 83, -1, -1, -1, -1, 32, 84, 32, 84, 32, 84, 32, 84], [46, 83, 45, 84, 41, 70, 46, 83, 44, 84, 44, 84, 44, 84, 44, 84, -1, -1, -1, -1, 44, 84, 44, 84, 44, 84, 44, 84]], toc_truong_thach_vu: [[15, 81, 17, 78, 21, 65, 18, 76, 22, 66, 21, 59, 17, 82, 16, 82, -1, -1, -1, -1, 17, 82, 17, 82, 17, 82, 17, 82], [44, 83, 13, 73, 9, 75, 13, 75, 13, 65, 6, 61, 30, 87, 31, 86, -1, -1, -1, -1, 30, 87, 30, 87, 30, 87, 30, 87], [15, 84, 51, 69, 54, 70, 51, 74, 52, 68, 54, 61, 35, 84, 35, 84, -1, -1, -1, -1, 35, 84, 35, 84, 35, 84, 35, 84], [49, 81, 47, 78, 43, 65, 46, 76, 47, 82, 47, 82, 47, 82, 48, 82, -1, -1, -1, -1, 47, 82, 47, 82, 47, 82, 47, 82]] };
}();

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #85: SpriteFactory, used, frame, at
// ============================================================================
!function (t) {
    "use strict";
    var e = t.CONFIG, s = t.SpriteFactory = {}, a = new Map, n = 0, u = 0, o = [], r = [], i = new Set, h = null, l = null, _ = new Map, c = { builds: 0, slices: 0, evicted: 0, refused: 0, tight: 0, sync: 0 }, p = 0, f = 0, m = 1;
    function g() { var t = 0 | e.SPRITE_CACHE_MB || 96; return 1048576 * Math.max(16, t * m); }
    function y(t) { var e = t && t.canvas; return e ? (0 | e.width) * (0 | e.height) * 4 : 0; }
    function d(t) { return t.used = ++u, t.frame = p, t.at = E(), t.sheet; }
    function v(t, e) { return t.frame >= p - 2 && e - t.at < 1e3; }
    function b() { for (var t = new Set, e = function (e) { e && t.add(e); }, s = 0; s < o.length; s++)
        try {
            o[s](e);
        }
        catch (t) { } return t; }
    function w() { if (!(n <= g()))
        for (var t = b(), e = E(); n > g();) {
            var s = null;
            if (a.forEach(function (a, n) { t.has(n) || v(a, e) || (!s || a.used < s.used) && (s = a); }), !s)
                return void c.tight++;
            a.delete(s.key), n -= s.bytes, c.evicted++;
        } }
    function k(t, e) { var s = { key: t, sheet: e, bytes: y(e), used: ++u, frame: p, at: E() }, o = a.get(t); return o && (n -= o.bytes), a.set(t, s), n += s.bytes, w(), e; }
    function A() { if (n + (t = C(), e.CHAR_W * e.SHEET_COLS * t * e.CHAR_H * e.SHEET_ROWS * t * 4) <= g())
        return !0; var t, s = b(), u = E(), o = !1; return a.forEach(function (t, e) { s.has(e) || v(t, u) || (o = !0); }), o; }
    function C() { return Math.max(1, 0 | s.SHEET_DENSITY || 0 | e.GFX || 1); }
    s.SHEET_DENSITY = 1;
    var W = {};
    function H(e, s, a) { var n = W[e]; return n ? (n.canvas.width = s, n.canvas.height = a, n) : n = W[e] = t.Utils.canvas(s, a); }
    function O(s, a, n, u, o) { var r = C(), i = H("frame", e.CHAR_W, e.CHAR_H); !function (e, s, a, n, u) { var o = t.CharArt.poseOf(a); u = u || {}, o.bow = !(!n || "cung_linh" !== n.weapon), o.no = !(!n || "thiet_cot_nha_no" !== n.weapon), o.liem = !(!n || "huyet_ma_liem" !== n.weapon), o.flute = !(!n || "sao_ngoc_luu" !== n.weapon && "truc_tieu" !== n.weapon), o.dual = !(!n || "xich_viem_song_kich" !== n.weapon), u.mirror && (o.mirror = !0), o.atk && void 0 !== u.attackArm && (o.attackArm = u.attackArm, o.armed = !!u.armed); var r = !u.skipWeapon && t.WeaponArt && !t.WeaponArt.overlayOf(n); r && t.WeaponArt.draw(e, s, o, n, "back"), t.CharArt.drawLayers(e, s, o, n, a), r && t.WeaponArt.draw(e, s, o, n, "front"); }(i.ctx, a, n, u, o), s.imageSmoothingEnabled = !1, s.drawImage(i.canvas, 0, 0, e.CHAR_W, e.CHAR_H, 0, 0, e.CHAR_W * r, e.CHAR_H * r); }
    function E() { return "undefined" != typeof performance && performance.now ? performance.now() : Date.now(); }
    function S(t, e) { _.has(t) || (_.size >= 256 && _.delete(_.keys().next().value), _.set(t, e)); }
    function x() { return l || (l = D(t.DEFAULT_CHARACTER || { gender: "male" })), l; }
    s.keyOf = function (t) { return (s.laBo64(t) ? st(t.outfit, t) : null) || [t.gender, t.skin, t.outfit, t.hair, t.hairColor, t.aura, t.weapon || "none", t.bag, t.eyeColor, t.shoes, t.accessory, t.beard || "none"].join("|"); }, s.get = function (t) { var e = s.keyOf(t), n = a.get(e); return n ? d(n) : (c.sync++, k(e, D(t))); }, s.request = function (t) { var e = s.keyOf(t), n = a.get(e); return n ? { key: e, sheet: d(n), pending: !1 } : !A() || r.length >= 48 ? (c.refused++, S(e, t), { key: e, sheet: x(), pending: !0, degraded: !0 }) : (i.has(e) || h && h.key === e || (r.push(new N(t, e)), i.add(e)), { key: e, sheet: x(), pending: !0 }); }, s.enqueue = function (t) { var e = s.keyOf(t), n = a.get(e); return n ? (d(n), !0) : !A() || r.length >= 48 ? (S(e, t), !1) : (i.has(e) || h && h.key === e || (r.push(new N(t, e)), i.add(e)), !1); }, s.spareIfBuilt = function () { return l; }, s.getPose = function (e, n, u) { var o = s.keyOf(e), r = a.get(o); if (r)
        return d(r); if (Z(o))
        return s.get(e); var i = o + "|r" + (n |= 0) + ":" + u.join(","), h = a.get(i); if (h)
        return d(h); for (var l = new N(e, i), _ = 0, p = 0; p < u.length; p++)
        _ = Math.max(_, 0 | u[p]); for (var f = t.Utils.canvas((_ + 1) * l.fw * l.ss, (n + 1) * l.fh * l.ss), m = null, g = 0; g < M.length; g++)
        M[g].row === n && (m = M[g]); for (p = 0; p < u.length; p++)
        m ? U(f.ctx, m, 0 | u[p], e, l) : P(f.ctx, 0 | u[p], e, l); return c.sync++, k(i, { canvas: f.canvas, fw: l.fw, fh: l.fh, cols: l.cols, rows: l.rows, ss: l.ss }); }, s.peek = function (t) { var e = a.get(t); return e ? d(e) : null; }, s.pump = function (t) { var e = t > 0 ? t : 4, s = E(); for (p++, h || r.length || function (t) { if (_.size && !(t - f < 500)) {
        f = t;
        var e = b();
        if (_.forEach(function (t, s) { e.has(s) && !a.has(s) || _.delete(s); }), _.size && A()) {
            var s = _.entries().next().value;
            _.delete(s[0]), r.push(new N(s[1], s[0])), i.add(s[0]);
        }
    } }(s); (h || r.length) && (h || (h = r.shift(), i.delete(h.key)), h.step(1), c.slices++, h.ready && !h.published && (h.published = !0, k(h.key, h.sheet)), h.done && (h = null, c.builds++), !(E() - s >= e));)
        ; }, s.hold = function (t) { "function" == typeof t && o.push(t); }, s.stats = function () { return { sheets: a.size, bytes: n + y(l), budget: g(), queued: r.length + (h ? 1 : 0), wants: _.size, builds: c.builds, sync: c.sync, slices: c.slices, evicted: c.evicted, refused: c.refused, tight: c.tight }; }, s.shrink = function () { return m = Math.max(1 / 8, m / 2), w(), g(); }, s.clear = function () { a = new Map, n = 0, r = [], i = new Set, _ = new Map, h = null, l = null; }, s.getPale = function (t) { var e = s.get(t); return e.paleView || (e.paleView = { canvas: e.canvas, fw: e.fw, fh: e.fh, cols: e.cols, rows: e.rows, ss: e.ss, paleOf: e, cells: Object.create(null) }), e.paleView; };
    var R, I, T, M = [{ row: 0, dir: "down" }, { row: 2, dir: "right" }, { row: 3, dir: "up" }], q = (R = e.ANIM || {}, I = [], T = {}, ["walk", "attack", "idle"].forEach(function (t) { (R[t] && R[t].cols || []).forEach(function (t) { T[t] || (T[t] = 1, I.push(t)); }); }), I), B = e.ANIM && e.ANIM.idle && e.ANIM.idle.cols && e.ANIM.idle.cols[0] || 0;
    function N(t, a) { this.cfg = t, this.key = a || s.keyOf(t), this.fw = e.CHAR_W, this.fh = e.CHAR_H, this.ss = C(), this.cols = e.SHEET_COLS, this.rows = e.SHEET_ROWS, this.pad = null, this.i = 0, this.total = 4 * this.cols, this.done = !1, this.ready = !1, this.sheet = null; var n, u, o = {}, r = []; for (u = 0; u < q.length; u++)
        q[u] < this.cols && (o[q[u]] = 1); for (n = 0; n < 4; n++)
        for (u = 0; u < this.cols; u++)
            o[u] && r.push(n * this.cols + u); for (this.readyAt = r.length, n = 0; n < 4; n++)
        for (u = 0; u < this.cols; u++)
            o[u] || r.push(n * this.cols + u); this.order = r, this.bo64 = Z(this.key), this.bo64 && (this.readyAt = this.total), this.built = new Uint8Array(this.rows * this.cols); }
    function U(e, s, a, n, u) { var o = u.fw, r = u.fh, i = u.ss, h = a * o * i, l = s.row * r * i; e.save(), e.beginPath(), e.rect(h, l, o * i, r * i), e.clip(), e.translate(h, l); var _ = !(!t.WeaponArt || !(t.WeaponArt.trenTay ? t.WeaponArt.trenTay(n) : t.WeaponArt.has(n))); O(e, s.dir, a, n, { armed: _, attackArm: _ ? t.CharArt.weaponArm(s.dir) : 1 }), e.restore(); }
    function P(e, s, a, n) { var u = n.fw, o = n.fh, r = n.ss, i = H("left", u * r, o * r), h = !(!t.WeaponArt || !(t.WeaponArt.trenTay ? t.WeaponArt.trenTay(a) : t.WeaponArt.has(a))); O(i.ctx, "right", s, a, { skipWeapon: !0, mirror: !0, armed: h, attackArm: h ? t.CharArt.weaponArm("left") : 1 }); var l = t.CharArt.poseOf(s); e.save(), e.beginPath(), e.rect(s * u * r, o * r, u * r, o * r), e.clip(), e.translate(s * u * r, o * r), e.scale(r, r), e.imageSmoothingEnabled = !1, t.WeaponArt && !t.WeaponArt.overlayOf(a) && t.WeaponArt.draw(e, "left", l, a, "back"), e.restore(), e.save(), e.translate((s + 1) * u * r, 1 * o * r), e.scale(-1, 1), e.drawImage(i.canvas, 0, 0), e.restore(), e.save(), e.beginPath(), e.rect(s * u * r, o * r, u * r, o * r), e.clip(), e.translate(s * u * r, o * r), e.scale(r, r), e.imageSmoothingEnabled = !1, t.WeaponArt && !t.WeaponArt.overlayOf(a) && t.WeaponArt.draw(e, "left", l, a, "front"), e.restore(); }
    function D(t) { var e = new N(t); return e.step(e.total), e.sheet; }
    N.prototype.step = function (e) { this.pad || (this.pad = t.Utils.canvas(this.fw * this.cols * this.ss, this.fh * this.rows * this.ss)); for (var s = this.bo64 ? this.total : Math.min(this.total, this.i + (e > 0 ? e : 8)); this.i < s; this.i++) {
        var a = this.order[this.i], n = a / this.cols | 0, u = a % this.cols, o = n < 3 ? M[n].row : 1;
        this.bo64 ? _t(this.pad.ctx, this.key, o, u, u * this.fw * this.ss, o * this.fh * this.ss, this.ss) : n < 3 ? U(this.pad.ctx, M[n], u, this.cfg, this) : P(this.pad.ctx, u, this.cfg, this), this.built[o * this.cols + u] = 1;
    } return !this.sheet && this.i >= this.readyAt && (this.sheet = { canvas: this.pad.canvas, fw: this.fw, fh: this.fh, cols: this.cols, rows: this.rows, ss: this.ss, built: this.built }, this.ready = !0), this.i >= this.total && (this.done = !0, delete this.sheet.built), this.done; };
    var F = ["down", "left", "right", "up"];
    function G(e, s, a) { var n = t.CharArt.poseOf(s); return n.flute = !(!a || "sao_ngoc_luu" !== a.weapon && "truc_tieu" !== a.weapon), n.dual = !(!a || "xich_viem_song_kich" !== a.weapon), "left" !== e && (n.bow = !(!a || "cung_linh" !== a.weapon), n.no = !(!a || "thiet_cot_nha_no" !== a.weapon), n.liem = !(!a || "huyet_ma_liem" !== a.weapon), n.atk && (n.attackArm = t.CharArt.weaponArm(e), n.armed = !0)), n; }
    function z(e, s, a, n, u, o, r, i) { var h = F[s] || "down", l = G(h, a, n); e.save(), e.translate(0 | u, 0 | o), 1 !== r && e.scale(r, r), e.imageSmoothingEnabled = !1, t.WeaponArt.draw(e, h, l, n, i), e.restore(); }
    var L = { y_bao_chu_sa: "assets/sprites/costumes/chu-sa-y-64/full-sheet.png", ngan_ho_y: "assets/sprites/costumes/ngan-ho-y-64/full-sheet.png", bach_van_y: "assets/sprites/costumes/bach-y-64/full-sheet.png", hac_bo_y: "assets/sprites/costumes/hac-y-64/full-sheet.png", bach_huyen_dao_bao: "assets/sprites/costumes/bach-huyen-dao-bao-64/full-sheet.png", bach_kim_chien_bao: "assets/sprites/costumes/bach-kim-chien-bao-128/full-sheet.png", bach_uong_bang_y: "assets/sprites/costumes/bach-uong-bang-y-64/full-sheet.png", hao_nhien_nho_bao: "assets/sprites/costumes/hao-nhien-nho-bao-64/full-sheet.png", kim_cang_the_bao: "assets/sprites/costumes/kim-cang-the-bao-64/full-sheet.png", lung_ho_y: "assets/sprites/costumes/lung-ho-y-64/full-sheet.png", minh_chung_y: "assets/sprites/costumes/minh-chung-y-64/full-sheet.png", quan_vu_y: "assets/sprites/costumes/quan-vu-y-64/full-sheet.png", tan_moc_y: "assets/sprites/costumes/tan-moc-y-64/full-sheet.png", thanh_lam_y: "assets/sprites/costumes/thanh-lam-y-64/full-sheet.png", thap_lang_y: "assets/sprites/costumes/thap-lang-y-64/full-sheet.png", tieu_bach_y: "assets/sprites/costumes/tieu-bach-y-64/full-sheet.png", tieu_truc_y: "assets/sprites/costumes/tieu-truc-y-64/full-sheet.png", kim_truc_y: "assets/sprites/costumes/kim-truc-y-64/full-sheet.png", tu_van_dao_bao: "assets/sprites/costumes/tu-van-dao-bao-64/full-sheet.png", vuong_lap_y: "assets/sprites/costumes/vuong-lap-y-64/full-sheet.png", xich_viem_y: "assets/sprites/costumes/xich-viem-y-64/full-sheet.png", huyet_tu_dao_bao: "assets/sprites/costumes/huyet-tu-dao-bao-64/full-sheet.png", huyet_tu_nu_huyet_nguyet: "assets/sprites/costumes/huyet-tu-nu-huyet-nguyet-64/full-sheet.png", kiem_tu_nam_thanh_tieu: "assets/sprites/costumes/kiem-tu-nam-thanh-tieu-64/full-sheet.png", kiem_tu_nu_nguyet_lam: "assets/sprites/costumes/kiem-tu-nu-nguyet-lam-64/full-sheet.png", kim_van_dao_bao: "assets/sprites/costumes/kim-van-dao-bao-64/full-sheet.png", mi_tu_diep_vu: "assets/sprites/costumes/mi-tu-diep-vu-64/full-sheet.png", mi_tu_nam_huyen_diep: "assets/sprites/costumes/mi-tu-nam-huyen-diep-64/full-sheet.png", nam_luyen_khi_thanh_van: "assets/sprites/costumes/nam-luyen-khi-thanh-van-64/full-sheet.png", nam_luyen_khi_tram_sa: "assets/sprites/costumes/nam-luyen-khi-tram-sa-64/full-sheet.png", nam_luyen_khi_thach_phong: "assets/sprites/costumes/nam-luyen-khi-thach-phong-64/full-sheet.png", nam_tan_tu_truc_co_mac_van: "assets/sprites/costumes/nam-tan-tu-truc-co-mac-van-64/full-sheet.png", nho_tu_nu_thanh_truc: "assets/sprites/costumes/nho-tu-nu-thanh-truc-64/full-sheet.png", nu_ao_quay_den: "assets/sprites/costumes/nu-ao-quay-den-64/full-sheet.png", quan_dui_den: "assets/sprites/costumes/quan-dui-den-64/full-sheet.png", quy_tu_nam_u_minh: "assets/sprites/costumes/quy-tu-nam-u-minh-64/full-sheet.png", quy_tu_nu_u_hon: "assets/sprites/costumes/quy-tu-nu-u-hon-64/full-sheet.png", the_tu_nu_kim_cang: "assets/sprites/costumes/the-tu-nu-kim-cang-64/full-sheet.png", ho_ly_trang_hong: "assets/sprites/costumes/ho-ly-trang-hong-64/full-sheet.png", dao_si_ao_xanh: "assets/sprites/costumes/dao-si-ao-xanh-64/full-sheet.png", truc_co_bach_kim: "assets/sprites/costumes/truc-co-bach-kim-64/full-sheet.png", nu_bach_tu: "assets/sprites/costumes/nu-bach-tu-64/full-sheet.png", nu_sung_hoa_do: "assets/sprites/costumes/nu-sung-hoa-do-64/full-sheet.png", doc_tu_nam: "assets/sprites/costumes/doc-tu-nam-64/full-sheet.png", doc_tu_nu: "assets/sprites/costumes/doc-tu-nu-64/full-sheet.png", the_tu_nam: "assets/sprites/costumes/the-tu-nam-64/full-sheet.png", the_tu_nu_toc_dai: "assets/sprites/costumes/the-tu-nu-toc-dai-64/full-sheet.png", bach_kim_khong_vong: "assets/sprites/costumes/bach-kim-khong-vong-64/full-sheet.png", bich_mi_linh_ton: "assets/sprites/bich-mi-linh-ton-64/full-sheet.png", nam_do_den: "assets/sprites/costumes/nam-do-den-64/full-sheet.png", nu_thanh_ngoc: "assets/sprites/costumes/nu-thanh-ngoc-64/full-sheet.png", nu_tim_den: "assets/sprites/costumes/nu-tim-den-64/full-sheet.png", mai_ngung_y: "assets/sprites/costumes/mai-ngung-y-64/full-sheet.png", phai_linh_y: "assets/sprites/costumes/phai-linh-y-64/full-sheet.png", nam_luyen_khi_thanh_lam: "assets/sprites/costumes/nam-luyen-khi-thanh-lam-64/full-sheet.png", than_su_phap_bao: "assets/sprites/costumes/than-su-phap-bao-64/full-sheet.png", ly_hoa_y: "assets/sprites/costumes/ly-hoa-y-64/full-sheet.png", nam_luyen_khi_hoang_lam: "assets/sprites/costumes/nam-luyen-khi-hoang-lam-64/full-sheet.png", bach_hoa_y: "assets/sprites/costumes/bach-hoa-y-64/full-sheet.png", hac_y_mach_bac: "assets/sprites/costumes/hac-y-mach-bac-64/full-sheet.png", hoa_lap_y: "assets/sprites/costumes/hoa-lap-y-64/full-sheet.png", huyet_ngoc_tu_y: "assets/sprites/costumes/huyet-ngoc-tu-y-64/full-sheet.png", tu_lam_thien_y: "assets/sprites/costumes/tu-lam-thien-y-64/full-sheet.png", tu_si_thuong_co: "assets/sprites/costumes/tu-si-thuong-co-64/full-sheet.png", rau_trang_lao_to: "assets/sprites/costumes/rau-trang-lao-to-64/full-sheet.png", vuong_lam_hac_bao: "assets/sprites/costumes/vuong-lam-hac-bao-64/full-sheet.png", dao_truong_toc_bac: "assets/sprites/costumes/dao-truong-toc-bac-64/full-sheet.png", nam_luyen_khi_huyet_anh: "assets/sprites/costumes/nam-luyen-khi-huyet-anh-64/full-sheet.png", nam_luyen_khi_bach_y: "assets/sprites/costumes/nam-luyen-khi-bach-y-64/full-sheet.png", nam_luyen_khi_tu_quang: "assets/sprites/costumes/nam-luyen-khi-tu-quang-64/full-sheet.png", nu_luyen_khi_hac_y: "assets/sprites/costumes/nu-luyen-khi-hac-y-64/full-sheet.png", nu_luyen_khi_thanh_y: "assets/sprites/costumes/nu-luyen-khi-thanh-y-64/full-sheet.png", nu_luyen_khi_y_nu: "assets/sprites/costumes/nu-luyen-khi-y-nu-64/full-sheet.png", nu_luyen_khi_y_nu_kem_reu: "assets/sprites/costumes/nu-luyen-khi-y-nu-kem-reu-64/full-sheet.png", nu_luyen_khi_y_nu_vang_cam: "assets/sprites/costumes/nu-luyen-khi-y-nu-vang-cam-64/full-sheet.png", nu_luyen_khi_y_nu_xanh_ngoc: "assets/sprites/costumes/nu-luyen-khi-y-nu-xanh-ngoc-64/full-sheet.png", kiem_tran_toc_bac: "assets/sprites/costumes/kiem-tran-toc-bac-128/full-sheet.png", hac_tu_kiem_tran: "assets/sprites/costumes/hac-tu-kiem-tran-64/full-sheet.png", toc_truong_hoa_vu: "assets/sprites/costumes/toc-truong-hoa-vu-64/full-sheet.png", toc_truong_lam_vu: "assets/sprites/costumes/toc-truong-lam-vu-64/full-sheet.png", toc_truong_thach_vu: "assets/sprites/costumes/toc-truong-thach-vu-64/full-sheet.png" }, V = { 22: 8, 23: 9, 24: 10, 25: 10, 26: 11, 27: 11, 28: 12, 29: 12, 30: 13, 31: 13, 32: 4, 33: 4, 34: 5, 35: 5 }, j = { kiem_tran_toc_bac: { fw: 128, fh: 160, ox: -16, oy: -16 }, bach_kim_chien_bao: { fw: 128, fh: 160, ox: -16, oy: -16 } }, K = { fw: 64, fh: 128, ox: 0, oy: 0 };
    function X(t) { return j[t] || K; }
    function Y(t, s, a) { var n = X(s), u = t && (t.naturalWidth || t.width) === n.fw * e.SHEET_COLS; return a >= 0 && a < (u ? e.SHEET_COLS : 14) ? 0 | a : void 0 === V[a] ? B : V[a]; }
    s.bo64Khung = function (t) { return s.laBo64(t) ? X(t.outfit) : null; };
    var J = {}, Q = {};
    function Z(t) { return Object.prototype.hasOwnProperty.call(L, t); }
    function $(e) { var s = L[e], a = t.Assets, n = a && a.get ? a.get(s) : null; return !n && a && a.loadImage && !J[e] && (J[e] = 1, a.loadImage(s)), n && (n.width || n.naturalWidth) ? n : null; }
    s.laBo64 = function (t) { return !!t && Z(t.outfit); }, s.bo64Duong = function (t) { return Z(t) ? [L[t], L[t].replace("full-sheet.png", "tay.png")] : []; }, s.bo64SanSang = function (t) { return s.laBo64(t) && !!$(t.outfit); };
    var tt = { male: "quan_dui_den", female: "nu_ao_quay_den" }, et = null;
    function st(e, s) { if ($(e))
        return e; var a = tt[function (e, s) { if (!et && t.ITEMS)
        for (var a in et = {}, t.ITEMS) {
            var n = t.ITEMS[a];
            n && n.outfitArt && n.requireGender && Z(n.outfitArt) && (et[n.outfitArt] = n.requireGender);
        } return et && et[e] || (s && "female" === s.gender ? "female" : "male"); }(e, s)]; return a !== e && $(a) ? a : null; }
    s.bo64MaVe = function (t) { return s.laBo64(t) ? st(t.outfit, t) : null; };
    var at = {}, nt = { y_bao_chu_sa: 1, ngan_ho_y: 1, bach_van_y: 1, bach_huyen_dao_bao: 1, bach_kim_chien_bao: 1, bach_uong_bang_y: 1, hao_nhien_nho_bao: 1, lung_ho_y: 1, thap_lang_y: 1, tieu_bach_y: 1, tieu_truc_y: 1, kim_truc_y: 1, tu_van_dao_bao: 1, vuong_lap_y: 1, xich_viem_y: 1, huyet_tu_dao_bao: 1, huyet_tu_nu_huyet_nguyet: 1, kiem_tu_nam_thanh_tieu: 1, kiem_tu_nu_nguyet_lam: 1, kim_van_dao_bao: 1, mi_tu_diep_vu: 1, mi_tu_nam_huyen_diep: 1, nam_tan_tu_truc_co_mac_van: 1, nho_tu_nu_thanh_truc: 1, quy_tu_nam_u_minh: 1, quy_tu_nu_u_hon: 1, the_tu_nu_kim_cang: 1, ho_ly_trang_hong: 1, dao_si_ao_xanh: 1, hac_tu_kiem_tran: 1, kiem_tran_toc_bac: 1, truc_co_bach_kim: 1, nu_bach_tu: 1, nu_sung_hoa_do: 1, doc_tu_nam: 1, doc_tu_nu: 1, the_tu_nu_toc_dai: 1, bach_kim_khong_vong: 1, bich_mi_linh_ton: 1, nam_do_den: 1, nu_thanh_ngoc: 1, nu_tim_den: 1, mai_ngung_y: 1, phai_linh_y: 1, nam_luyen_khi_thanh_lam: 1, than_su_phap_bao: 1, ly_hoa_y: 1, nam_luyen_khi_hoang_lam: 1, bach_hoa_y: 1, hac_y_mach_bac: 1, hoa_lap_y: 1, huyet_ngoc_tu_y: 1, tu_lam_thien_y: 1, rau_trang_lao_to: 1, vuong_lam_hac_bao: 1, dao_truong_toc_bac: 1, nam_luyen_khi_bach_y: 1, nu_luyen_khi_thanh_y: 1, toc_truong_hoa_vu: 1, toc_truong_lam_vu: 1, toc_truong_thach_vu: 1 }, ut = { kiem: 1, dao: 1, huyet_kiem: 1, con: 1, sao: 1, cham: 1, luc_doc_cham: 1, roi: 1, but: 1, tran: 1 };
    function ot(e, s, a, n, u) { if (!(u && t.WeaponArt && t.WeaponArt.has(u) && t.CharArt))
        return null; var o = F[s], r = G(o, n, u); r.tayGan = !0; var i = t.WeaponArt.defOf(u), h = 10 === a || 11 === a || a >= 24 && a <= 27; h && i && ut[i.kind] && (r.gocNeo = 90); var l = t.Bo64Tay && t.Bo64Tay[e], _ = l && l[s], c = null; if (_ && _[2 * a] >= 0) {
        var p = t.CharArt.weaponHand(o, r, u);
        c = { x: _[2 * a] / 2 - p.x, y: _[2 * a + 1] / 2 - p.y };
    } return { dir: o, col: n, pose: r, lech: c, ketAn: h, tay: !!c && t.WeaponArt.trenTay(u) }; }
    s.lechVuKhi = function (t, e, a) { if (!s.laBo64(t))
        return null; var n = e >= 0 && e < 4 ? 0 | e : 0, u = st(t.outfit, t) || t.outfit, o = ot(u, n, Y($(u), u, a), a, t); return o ? o.lech : null; }, s.veVuKhiNeoTay = function (s, a, n, u, o, r, i) { if (a && r && t.WeaponArt && t.WeaponArt.has(a) && t.CharArt) {
        var h = F[n] || "down", l = G(h, B, a);
        l.tayGan = !0;
        var _ = t.CharArt.weaponHand(h, l, a), c = { dir: h, col: B, pose: l, lech: { x: r[0] / 2 - _.x, y: r[1] / 2 - _.y } };
        if (!t.WeaponArt.overlayOf(a) && t.Utils && t.Utils.canvas) {
            var p = ht(c, a, i, "tay");
            p && s.drawImage(p, 0, 0, e.CHAR_W, e.CHAR_H, Math.round(u + c.lech.x), Math.round(o + c.lech.y), e.CHAR_W, e.CHAR_H);
        }
        else
            s.save(), s.translate(Math.round(u + c.lech.x), Math.round(o + c.lech.y)), s.imageSmoothingEnabled = !1, t.WeaponArt.draw(s, h, l, a, i, "tay"), s.restore();
    } };
    var rt = new Map, it = 800;
    function ht(s, a, n, u) { var o, r = a.weapon + "|" + (a.skin || "") + "|" + (a.gender || "") + "|" + s.dir + "|" + s.col + "|" + n + "|" + (u || ""), i = rt.get(r); if (i) {
        if (i.v)
            return i.v;
        if ((o = Date.now()) - i.t < 1e3)
            return null;
    }
    else
        o = Date.now(); !i && rt.size >= it && rt.clear(); var h = t.Utils.canvas(e.CHAR_W, e.CHAR_H), l = h.ctx, _ = !0; l.imageSmoothingEnabled = !1, t.WeaponArt.draw(l, s.dir, s.pose, a, n, u); try {
        var c = l.getImageData(0, 0, e.CHAR_W, e.CHAR_H).data;
        _ = !1;
        for (var p = 3; p < c.length; p += 4)
            if (c[p]) {
                _ = !0;
                break;
            }
    }
    catch (t) {
        _ = !0;
    } return rt.set(r, { v: _ ? h.canvas : null, t: o }), _ ? h.canvas : null; }
    function lt(s, a, n, u, o, r, i) { if (!t.WeaponArt.overlayOf(n) && t.Utils && t.Utils.canvas) {
        var h, l, _, c, p = a.lech ? ["bao_than", "tay"] : [void 0];
        for (h = 0; h < p.length; h++)
            (l = ht(a, n, i, p[h])) && (_ = "tay" === p[h] ? a.lech.x : 0, c = "tay" === p[h] ? a.lech.y : 0, s.drawImage(l, 0, 0, e.CHAR_W, e.CHAR_H, u + _ * r, o + c * r, e.CHAR_W * r, e.CHAR_H * r));
    }
    else
        s.save(), s.translate(u, o), 1 !== r && s.scale(r, r), s.imageSmoothingEnabled = !1, a.lech ? (t.WeaponArt.draw(s, a.dir, a.pose, n, i, "bao_than"), s.translate(a.lech.x, a.lech.y), t.WeaponArt.draw(s, a.dir, a.pose, n, i, "tay")) : t.WeaponArt.draw(s, a.dir, a.pose, n, i), s.restore(); }
    function _t(e, s, a, n, u, o, r, i, h) { if (!(s = st(s, h)))
        return !1; var l = $(s), _ = a >= 0 && a < 4 ? 0 | a : 0, c = Y(l, s, n), p = Math.round(u), f = Math.round(o), m = X(s), g = m.fw, y = m.fh, d = p + m.ox * r, v = f + m.oy * r, b = ot(s, _, c, n, h), w = !!b && 3 === _ && (1 === nt[s] || b.ketAn); b && lt(e, b, h, p, f, r, "back"), w && lt(e, b, h, p, f, r, "front"); var k = e.imageSmoothingEnabled; if (e.imageSmoothingEnabled = !1, i ? e.drawImage(function (e, s, a, n) { var u = s + ":" + a + ":" + n, o = Q[u]; if (o)
        return o; var r = X(s), i = r.fw, h = r.fh, l = t.Utils.canvas(i, h), _ = l.ctx; return _.drawImage(e, n * i, a * h, i, h, 0, 0, i, h), _.globalCompositeOperation = "saturation", _.fillStyle = "#808080", _.fillRect(0, 0, i, h), _.globalCompositeOperation = "multiply", _.fillStyle = "rgb(104,100,112)", _.fillRect(0, 0, i, h), _.globalCompositeOperation = "lighter", _.fillStyle = "rgb(8,8,12)", _.fillRect(0, 0, i, h), _.globalCompositeOperation = "destination-in", _.drawImage(e, n * i, a * h, i, h, 0, 0, i, h), _.globalCompositeOperation = "source-over", Q[u] = l.canvas, l.canvas; }(l, s, _, c), 0, 0, g, y, d, v, g / 2 * r, y / 2 * r) : e.drawImage(l, c * g, _ * y, g, y, d, v, g / 2 * r, y / 2 * r), b) {
        w || lt(e, b, h, p, f, r, "front");
        var A = b.tay && !i ? function (e) { var s = L[e].replace("full-sheet.png", "tay.png"), a = t.Assets, n = a && a.get ? a.get(s) : null; return !n && a && a.loadImage && !at[e] && (at[e] = 1, a.loadImage(s)), n && (n.width || n.naturalWidth) ? n : null; }(s) : null;
        A && (A.naturalWidth || A.width) >= (c + 1) * g && e.drawImage(A, c * g, _ * y, g, y, d, v, g / 2 * r, y / 2 * r);
    } return e.imageSmoothingEnabled = k, !0; }
    s.drawFrame = function (e, a, n, u, o, r, i, h) { if (i = i || 1, !s.laBo64(h) || !_t(e, h.outfit, n, u, o, r, i, !(!a || !a.paleOf), h)) {
        var l = a.ss || 1, _ = a.built || a.paleOf && a.paleOf.built;
        _ && !_[n * a.cols + u] && (u = B);
        var c = !!(h && t.WeaponArt && t.WeaponArt.overlayOf(h));
        c && z(e, n, u, h, o, r, i, "back"), a.paleOf ? e.drawImage(function (e, s, a) { var n = s + ":" + a, u = e.cells[n]; if (u)
            return u; var o = e.ss || 1, r = e.fw * o, i = e.fh * o, h = t.Utils.canvas(r, i), l = h.ctx; return l.drawImage(e.paleOf.canvas, a * r, s * i, r, i, 0, 0, r, i), l.globalCompositeOperation = "saturation", l.fillStyle = "#808080", l.fillRect(0, 0, r, i), l.globalCompositeOperation = "multiply", l.fillStyle = "rgb(158,153,168)", l.fillRect(0, 0, r, i), l.globalCompositeOperation = "lighter", l.fillStyle = "rgb(10,10,16)", l.fillRect(0, 0, r, i), l.globalCompositeOperation = "destination-in", l.drawImage(e.paleOf.canvas, a * r, s * i, r, i, 0, 0, r, i), l.globalCompositeOperation = "source-over", e.cells[n] = h.canvas, h.canvas; }(a, n, u), 0, 0, a.fw * l, a.fh * l, 0 | o, 0 | r, a.fw * i, a.fh * i) : e.drawImage(a.canvas, u * a.fw * l, n * a.fh * l, a.fw * l, a.fh * l, 0 | o, 0 | r, a.fw * i, a.fh * i), c && z(e, n, u, h, o, r, i, "front");
    } }, s.drawBody = function (a, n, u, o, r, i, h, l) { var _ = e.CHAR_STRETCH_X || 1, c = l ? 0 | l.x : 0, p = l ? 0 | l.y : 0; if (!s.laBo64(h) || !_t(a, h.outfit, u, o, r, i, 1, !(!n || !n.paleOf), h))
        if (1 !== _ || l) {
            var f = e.CHAR_ANCHOR_X, m = i + (e.CHAR_NECK_CUT || 23), g = h && t.WeaponArt && t.WeaponArt.overlayOf(h) && (t.WeaponArt.defOf(h).overlayWhole || !!l), y = g ? null : h;
            if (g) {
                var d = n.built || n.paleOf && n.paleOf.built, v = d && !d[u * n.cols + o] ? B : o;
                a.save(), a.translate(r + f + c, 0), a.scale(_, 1), z(a, u, v, h, -f, i + p, 1, "back"), a.restore();
            }
            a.save(), a.beginPath(), a.rect(r - 64, i - 128, 160, m - (i - 128)), a.clip(), s.drawFrame(a, n, u, o, r, i, 1, y), a.restore(), a.save(), a.beginPath(), a.rect(r - 64, m, 160, 192), a.clip(), a.translate(r + f, 0), a.scale(_, 1), s.drawFrame(a, n, u, o, -f, i, 1, y), a.restore(), g && (a.save(), a.translate(r + f + c, 0), a.scale(_, 1), z(a, u, v, h, -f, i + p, 1, "front"), a.restore());
        }
        else
            s.drawFrame(a, n, u, o, r, i, 1, h); }, s.drawPortrait = function (e, a, n, u, o) { var r = s.laBo64(a) ? st(a.outfit, a) : null, i = r ? $(r) : null; if (i) {
        e.imageSmoothingEnabled = !1;
        var h = X(r);
        e.drawImage(i, 6 * h.fw + 10 - 2 * h.ox, 14 - 2 * h.oy, 44, 48, n, u, o, o);
    }
    else {
        var l = s.get(a), _ = l.ss || 1, c = { x: (6 * l.fw + 6) * _, y: Math.max(0, t.CharArt.RIG.HEAD_Y - 4) * _, w: 20 * _, h: 22 * _ };
        e.imageSmoothingEnabled = !1, e.drawImage(l.canvas, c.x, c.y, c.w, c.h, n, u, o, o);
    } };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #86: Tileset, EDGE_VARIANTS, edgeName, EXTRA
// ============================================================================
!function (r) {
    "use strict";
    var a = r.Pixel, e = r.Utils, n = r.Tileset = { SIZE: 32, COLS: 8, ROWS: 36, atlas: null, ctx: null, index: {}, _cursor: 0 };
    n.EDGE_VARIANTS = 4;
    var t = n.EDGE_VARIANTS;
    function o(r, a) { return 0 === a ? r : r + (a + 1); }
    function f(r, a, t) { a = a || 1; var o = n._cursor % n.COLS; o + a > n.COLS && (n._cursor += n.COLS - o, o = 0); for (var f = Math.floor(n._cursor / n.COLS), s = 0; s < a; s++) {
        var l = (o + s) * n.SIZE, i = f * n.SIZE;
        n.ctx.save(), n.ctx.beginPath(), n.ctx.rect(l, i, n.SIZE, n.SIZE), n.ctx.clip(), t(n.ctx, l, i, e.rng(e.hash2(31 * r.length + s, 7 * f + o)), s), n.ctx.restore();
    } n.index[r] = { col: o, row: f, frames: a }, n._cursor += a; }
    n.edgeName = function (r, a) { return o(r, (a % t + t) % t); }, n.EXTRA = [], n.addTile = function (r, a, e) { n.EXTRA.push([r, a || 1, e]); }, n.addTile("cave_floor2", 1, function (r, e, n, t) { b(r, e, n, t); for (var o = 0; o < 3; o++) {
        var f = e + 3 + (24 * t() | 0), s = n + 5 + (22 * t() | 0);
        a.ellipse(r, f, s, 4 + (4 * t() | 0), 2, "rgba(136,103,82,0.13)", null);
    } a.line(r, e + 3, n + 25, e + 11, n + 27, "#332831"); }), n.addTile("cave_floor3", 1, function (r, e, n, t) { b(r, e, n, t); for (var o = 0; o < 3; o++) {
        var f = e + 5 + (22 * t() | 0), s = n + 2 + (24 * t() | 0);
        a.ellipse(r, f, s, 3 + (5 * t() | 0), 2, "rgba(71,119,119,0.12)", null);
    } a.line(r, e + 21, n + 4, e + 27, n + 9, "#292430"); }), n.addTile("cave_void2", 1, function (r, e, n, t) { h(r, e, n, t), a.ellipse(r, e + 12, n + 19, 8, 3, "rgba(52,94,117,0.10)", null); }), n.addTile("cave_void3", 1, function (r, e, n, t) { h(r, e, n, t), a.line(r, e + 5, n + 8, e + 15, n + 5, "#202039"), t() > .45 && a.dot(r, e + 24, n + 24, "rgba(120,190,210,0.22)"); });
    var s = null;
    function l(r) { return function (e, n, t, o) { a.r(e, n, t, 32, 32, s.grass.base), a.noise(e, n, t, 32, 32, o, [s.grass.d1, s.grass.d2], .22); var f, l = 2 + r; for (f = 0; f < l; f++) {
        var i = n + (28 * o() | 0), d = t + (30 * o() | 0);
        a.r(e, i, d, 3 + (3 * o() | 0), 1, s.grass.d1);
    } for (f = 0; f < 3 + r; f++)
        a.grassTuft(e, n + 2 + (28 * o() | 0), t + 3 + (26 * o() | 0), s.grass.d1, s.grass.d3); }; }
    function i(r, e, n, t) { l(1)(r, e, n, t); for (var o = 0; o < 4; o++) {
        var f = e + 3 + (26 * t() | 0), i = n + 3 + (26 * t() | 0), d = s.flower[t() * s.flower.length | 0];
        a.r(r, f, i, 1, 1, d), a.r(r, f - 1, i + 1, 3, 1, d), a.r(r, f, i + 2, 1, 2, s.grass.d1);
    } }
    function d(r, e, n, t) { l(0)(r, e, n, t); for (var o = 0; o < 7; o++) {
        var f = e + 2 + (28 * t() | 0), i = n + 10 + (18 * t() | 0), d = 5 + (5 * t() | 0);
        a.r(r, f, i - d, 1, d, s.grass.d1), a.r(r, f + 1, i - d + 1, 1, d - 1, s.grass.d3);
    } }
    function c(r) { return function (e, n, t, o) { a.r(e, n, t, 32, 32, s.dirt.base), a.noise(e, n, t, 32, 32, o, [s.dirt.d1, s.dirt.d2, s.dirt.d3], .26); for (var f = 0; f < 2 + r; f++) {
        var l = n + 2 + (27 * o() | 0), i = t + 2 + (28 * o() | 0);
        a.r(e, l, i, 2, 1, s.stone.d2), a.r(e, l, i + 1, 2, 1, s.stone.d1);
    } }; }
    function u(r, e, n, t) { c(0)(r, e, n, t); for (var o = 0; o < 6; o++) {
        var f = e + 2 + (27 * t() | 0), l = n + 2 + (27 * t() | 0);
        a.blk(r, f, l, 2 + (2 * t() | 0), 2, s.stone.d3, s.stone.line);
    } }
    function b(r, e, n, t) { a.r(r, e, n, 32, 32, "#4d3b3b"), a.noise(r, e, n, 32, 32, t, ["#60494a", "#3b3039", "#70534d", "#2e2731"], .3); for (var o = 0; o < 2; o++) {
        var f = e + 4 + (24 * t() | 0), s = n + 4 + (24 * t() | 0);
        a.ellipse(r, f, s, 5 + (4 * t() | 0), 2 + (3 * t() | 0), "rgba(92,132,132,0.10)", null);
    } for (var l = 0; l < 5; l++) {
        var i = e + 2 + (27 * t() | 0), d = n + 2 + (27 * t() | 0), c = 2 + (3 * t() | 0);
        a.r(r, i, d, c, 1, t() > .42 ? "#9b7b69" : "#29232d"), t() > .55 && a.dot(r, i + 1, d - 1, "#c0a285"), t() > .7 && a.line(r, i + c, d, i + c + 2, d + 2, "#332832");
    } }
    function h(r, e, n, t) { a.r(r, e, n, 32, 32, "#0c1019"), a.noise(r, e, n, 32, 32, t, ["#151a27", "#080b12", "#21182b"], .22); for (var o = 0; o < 2; o++)
        if (!(t() > .48)) {
            var f = e + 4 + (22 * t() | 0), s = n + 4 + (22 * t() | 0);
            a.ellipse(r, f, s, 4 + (4 * t() | 0), 2, "rgba(68,112,130,0.12)", null), t() > .62 && a.dot(r, f + 2, s - 1, "rgba(142,211,221,0.28)");
        } if (t() > .45) {
        var l = e + (24 * t() | 0), i = n + (24 * t() | 0);
        a.line(r, l, i, l + (t() > .5 ? 5 : -5), i + 3, "#252239");
    } }
    function v(r, e, n, t) { a.r(r, e, n, 32, 32, s.stone.d1); for (var o = 0; o < 2; o++)
        for (var f = 0; f < 2; f++) {
            var l = e + 16 * f + 1, i = n + 16 * o + 1;
            a.r(r, l, i, 14, 14, s.stone.base), a.r(r, l, i, 14, 1, s.stone.d3), a.noise(r, l, i, 14, 14, t, [s.stone.d2, s.stone.d1], .14);
        } a.noise(r, e, n, 32, 32, t, [s.grass.d1], .03); }
    function g(r, e, n, t) { a.r(r, e, n, 32, 32, s.pebble.base), a.noise(r, e, n, 32, 32, t, [s.pebble.d1, s.pebble.d2], .2); for (var o = 0; o < 9; o++) {
        var f = e + 1 + (28 * t() | 0), l = n + 1 + (29 * t() | 0), i = 2 + (2 * t() | 0);
        a.r(r, f, l, i, 2, s.pebble.d3), a.r(r, f, l + 2, i, 1, s.pebble.d1);
    } }
    function _(e, n, t, o, f) { var l, i, d, c, u, b = r.Utils.rng(20970), h = 8 * f; for (a.r(e, n, t, 32, 32, s.water.base), l = 0; l < 18; l++)
        i = 30 * b() | 0, d = ((32 * b() | 0) + h) % 32, c = 3 + (6 * b() | 0), u = b() > .45 ? s.water.d1 : s.water.d2, a.r(e, n + i, t + d, Math.min(c, 32 - i), 1, u), i + c < 31 && a.r(e, n + i + c, t + (d + 1) % 32, 2, 1, u); for (l = 0; l < 7; l++)
        i = 29 * b() | 0, d = ((32 * b() | 0) + h) % 32, a.r(e, n + i, t + d, 2, 1, s.water.d3), a.dot(e, n + i + 2, t + d, s.water.d2); }
    function w(e, n, t) { return function (o, f, s, l, i) { var d = r.Utils.rng(29440 + e.length), c = 8 * (0 | i); a.r(o, f, s, 32, 32, e); for (var u = 0; u < 16; u++) {
        var b = 29 * d() | 0, h = ((32 * d() | 0) - c + 32) % 32, v = 2 + (6 * d() | 0);
        a.r(o, f + b, s + h, Math.min(v, 32 - b), 1, u % 3 ? n : t);
    } for (u = 0; u < 4; u++)
        b = 28 * d() | 0, h = ((32 * d() | 0) - 2 * c + 64) % 32, a.r(o, f + b, s + h, 3, 2, n); }; }
    function p(r, e, n) { return function (t, o, f, s) { a.r(t, o, f, 32, 32, r), a.noise(t, o, f, 32, 32, s, [e, n], .13); for (var l = 0; l < 3; l++) {
        var i = o + 3 + (25 * s() | 0), d = f + 4 + (23 * s() | 0);
        a.line(t, i, d, i + 3 + (4 * s() | 0), d + (s() > .5 ? 2 : -2), n);
    } }; }
    function M(r, e, n, t, o) { var f = 1 === o || 2 === o; a.r(r, e, n, 32, 32, "#315e72"), a.ellipse(r, e + 16, n + 16, 13, 13, "#38bdf8", "#d8f7ff"), a.ellipse(r, e + 16, n + 16, f ? 8 : 7, f ? 8 : 7, "#163f64", "#a7f3d0"), a.line(r, e + 8, n + 16, e + 24, n + 16, "#e2f8ff"), a.line(r, e + 16, n + 8, e + 16, n + 24, "#e2f8ff"); }
    function S(r) { return function (e, n, t, o) { a.r(e, n, t, 32, 32, s.wood.line); for (var f = 0; f < 4; f++) {
        var l, i, d = 8 * f, c = f % 2 == 0 ? s.wood.base : s.wood.d2;
        if (r)
            for (a.r(e, n, t + d + 1, 32, 6, c), a.r(e, n, t + d + 1, 32, 1, s.wood.d3), a.r(e, n, t + d + 6, 32, 1, s.wood.d1), l = 0; l < 2; l++)
                i = n + (24 * o() | 0), a.r(e, i, t + d + 3 + (2 * o() | 0), 4 + (5 * o() | 0), 1, s.wood.d1);
        else
            for (a.r(e, n + d + 1, t, 6, 32, c), a.r(e, n + d + 1, t, 1, 32, s.wood.d3), a.r(e, n + d + 6, t, 1, 32, s.wood.d1), l = 0; l < 2; l++)
                i = t + (24 * o() | 0), a.r(e, n + d + 3 + (2 * o() | 0), i, 1, 4 + (5 * o() | 0), s.wood.d1);
    } }; }
    function E(r) { return function (e, n, t) { function o(o, f, s, l, i) { o < -4 || o > 35 || ("n" === r ? a.r(e, n + o, t + f, s, l, i) : "s" === r ? a.r(e, n + o, t + 31 - f - (l - 1), s, l, i) : "w" === r ? a.r(e, n + f, t + o, l, s, i) : a.r(e, n + 31 - f - (l - 1), t + o, l, s, i)); } var f, l, i; for (o(0, 0, 32, 9, s.shadow), o(0, 0, 32, 5, s.shadow), o(0, 9, 32, 1, s.wood.d1), o(0, 10, 32, 1, s.wood.line), f = 0; f < 32; f++) {
        i = Math.sin(f / 32 * Math.PI);
        var d = 1 + Math.round(3.4 * i);
        o(f, d, 1, 1, f % 3 == 0 ? s.thatch.d3 : s.thatch.base), o(f, d + 1, 1, 1, s.thatch.d1), o(f, 6 + Math.round(2.2 * i), 1, 1, f % 3 == 1 ? s.thatch.base : s.thatch.d1);
    } for (l = 0; l < 2; l++) {
        var c = 32 * l;
        o(c - 2, 0, 5, 3, s.wood.line), o(c - 1, 0, 3, 1, s.wood.d2), o(c - 1, 1, 3, 1, s.wood.base), o(c - 1, 0, 1, 2, s.wood.d3), o(c - 2, 3, 5, 7, s.wood.line), o(c - 1, 3, 2, 7, s.wood.base), o(c - 1, 3, 1, 7, s.wood.d3), o(c - 2, 5, 5, 1, s.thatch.d1), o(c - 1, 6, 3, 1, s.thatch.base);
    } }; }
    function x(r) { return function (e, n, t, o) { a.r(e, n, t, 32, 32, s.cliff.base), a.noise(e, n, t, 32, 32, o, [s.cliff.d1, s.cliff.d2], .24); for (var f = 0; f < 2 + r; f++) {
        var l = n + 3 + (26 * o() | 0), i = t + (10 * o() | 0), d = 8 + (16 * o() | 0);
        a.line(e, l, i, l + (o() > .5 ? 2 : -2), i + d, s.cliff.line);
    } a.r(e, n, t, 32, 2, s.cliff.d3), a.r(e, n, t + 2, 32, 1, s.cliff.d2); }; }
    function I(r, e) { return function (n, t, o, f) { for (var l = 0; l < 32; l++)
        for (var i = l + 32 * e, d = 2.4 * Math.sin(.04909 * i) + 1.7 * Math.sin(.09817 * i + 1.7) + 1.1 * Math.sin(.3927 * i + .6), c = Math.max(2, Math.round(6 + d + (1.6 * f() - .8))), u = 0; u < c; u++) {
            var b = u === c - 1 ? s.grass.line : u === c - 2 ? s.grass.d1 : f() > .62 ? s.grass.d2 : s.grass.base;
            "t" === r && a.r(n, t + l, o + u, 1, 1, b), "b" === r && a.r(n, t + l, o + 31 - u, 1, 1, b), "l" === r && a.r(n, t + u, o + l, 1, 1, b), "r" === r && a.r(n, t + 31 - u, o + l, 1, 1, b);
        } }; }
    function T(r, e, n, t) { return function (o, f, l, i) { for (var d = Math.min(32, Math.ceil(n + t) + 2), c = 6.283 * i(), u = 0; u < d; u++)
        for (var b = 0; b < d; b++) {
            var h = Math.sqrt(b * b + u * u), v = Math.atan2(u, b), g = n + Math.sin(3 * v + c) * t * .6 + i() * t * .5;
            if (!(h > g)) {
                var _ = h > g - 1.2 ? s.grass.line : h > g - 2.4 ? s.grass.d1 : i() > .62 ? s.grass.d2 : s.grass.base;
                a.r(o, f + (r ? 31 - b : b), l + (e ? 31 - u : u), 1, 1, _);
            }
        } }; }
    function m(r, e, n, t, o, f, s) { o < 0 || o > 31 || f < 0 || f > 31 || ("t" === t ? a.r(r, e + o, n + f, 1, 1, s) : "b" === t ? a.r(r, e + o, n + 31 - f, 1, 1, s) : "l" === t ? a.r(r, e + f, n + o, 1, 1, s) : a.r(r, e + 31 - f, n + o, 1, 1, s)); }
    function Z(r) { return 3.4 * Math.sin(.04909 * r) + 2.6 * Math.sin(.09817 * r + 2.3) + 1.9 * Math.sin(.19635 * r + 1.1) + 1 * Math.sin(.3927 * r + .4); }
    function R(r, a, e) { var n, t = 6.283 * r(), o = new Array(32); for (n = 0; n < 32; n++) {
        var f = Math.sin(.36 * n + t) * e + Math.sin(.81 * n + 1.7 * t) * e * .45;
        o[n] = Math.max(0, Math.round(a + f + (1.2 * r() - .6)));
    } return o; }
    function A(r, a) { if (r < 0 || r >= a)
        return null; var n = r / a; return n < .34 ? e.alpha(s.water.d3, .38 - .45 * n) : n < .7 ? e.alpha(s.water.d2, .3 - .28 * n) : e.alpha(s.water.d2, .14 * (1 - n)); }
    function O(r, a) { return function (n, t, o, f) { for (var l = R(f, 8, 2.6), i = 0; i < 32; i++) {
        var d, c, u = Math.round(Z(i + 32 * a)), b = Math.max(0, u), h = Math.max(4, l[i]);
        for (d = 0; d < b; d++)
            m(n, t, o, r, i, d, e.alpha(s.pebble.d2, d === b - 1 ? .45 : .8));
        for (d = b; d < 32 && (c = A(d - u, h)); d++)
            m(n, t, o, r, i, d, c);
        u >= 0 && f() > .62 && m(n, t, o, r, i, u, e.alpha("#eafaff", .45));
    } }; }
    function L(r, a) { return function (n, t, o, f) { for (var l = R(f, 7, 2.6), i = R(f, 8, 2.6), d = 0; d < 32; d++) {
        var c, u, b, h, v = Math.max(0, -Math.round(Z(d + 32 * a))), g = Math.max(v + 4, v + l[d]), _ = Math.max(4, i[d]);
        for (c = v; c < g; c++)
            u = (c - v) / (g - v), m(n, t, o, r, d, c, e.alpha(s.pebble.line, .34 * (1 - u)));
        for (c = 0; c < v; c++)
            b = v - 1 - c, m(n, t, o, r, d, c, e.alpha(s.water.base, .74 - .05 * b)), (h = A(b, _)) && m(n, t, o, r, d, c, h);
        v > 0 && f() > .68 && m(n, t, o, r, d, v - 1, e.alpha("#eafaff", .45)), f() > .9 && m(n, t, o, r, d, v + 1 + (3 * f() | 0), e.alpha(s.pebble.d3, .7));
    } }; }
    function k(r, a) { var n = "t" === r ? 11 : 7, t = "t" === r ? .58 : .34; return function (o, f, s, l) { for (var i = R(l, n, 1.8), d = 0; d < 32; d++)
        for (var c = Math.max(0, Math.round(Z(d + 32 * a))), u = Math.max(2, i[d]), b = 0; b < u; b++) {
            var h = b / u;
            m(o, f, s, r, d, c + b, e.alpha("#07131c", t * (1 - h) * (1 - .55 * h)));
        } }; }
    function C(r) { return function (a, e, n, t) { P(a, e, n, r, 0, t, 11, [[0, "#07131c", .5], [.26, "#07131c", .38], [.46, "#07131c", .26], [.64, "#07131c", .16], [.8, "#07131c", .08]]); }; }
    function P(r, n, t, o, f, s, l, i) { for (var d = 6.283 * s(), c = Math.ceil(l) + 3, u = 0; u < c; u++)
        for (var b = 0; b < c; b++) {
            var h = Math.sqrt(b * b + u * u), v = l + 1.5 * Math.sin(3 * Math.atan2(u, b) + d) + .8 * s();
            if (!(h > v)) {
                for (var g = h / v, _ = null, w = 0; w < i.length; w++)
                    g >= i[w][0] && (_ = i[w]);
                _ && a.r(r, n + (o ? 31 - b : b), t + (f ? 31 - u : u), 1, 1, e.alpha(_[1], _[2]));
            }
        } }
    function W(r, a) { return function (e, n, t, o) { P(e, n, t, r, a, o, 11, [[0, s.pebble.d2, .5], [.18, s.water.d3, .34], [.46, s.water.d2, .24], [.74, s.water.d2, .12]]); }; }
    function X(r, a) { return function (e, n, t, o) { P(e, n, t, r, a, o, 7, [[0, s.water.base, .55], [.62, "#eafaff", .34], [.76, s.pebble.line, .26]]); }; }
    function N(r, e, n, t) { for (var o = 0; o < 3; o++) {
        var f = e + 9 + 6 * o + (3 * t() | 0), l = n + 20 + (6 * t() | 0), i = 4 + (4 * t() | 0);
        a.line(r, f, l, f - 1, l - i, s.grass.d1), a.line(r, f + 1, l, f + 2, l - i + 1, s.grass.d3), a.dot(r, f, l - i, s.grass.d2);
    } }
    function D(r, e, n, t) { for (var o = 0; o < 2; o++) {
        var f = e + 8 + 12 * o + (4 * t() | 0), l = n + 12 + (12 * t() | 0), i = s.flower[t() * s.flower.length | 0];
        a.r(r, f, l + 1, 1, 3, s.grass.d1), a.dot(r, f, l, i), a.dot(r, f - 1, l, i), a.dot(r, f + 1, l, i), a.dot(r, f, l - 1, i);
    } }
    function U(r, e, n, t) { for (var o = 0; o < 4; o++) {
        var f = e + 4 + (24 * t() | 0), l = n + 6 + (22 * t() | 0), i = 2 + (3 * t() | 0);
        a.r(r, f, l + 1, i, 1, s.pebble.d1), a.r(r, f, l, i, 1, s.pebble.d3);
    } }
    function q(r, e, n, t) { var o = e + 11 + (8 * t() | 0), f = n + 22 + (4 * t() | 0); a.r(r, o, f - 4, 1, 5, s.grass.d1), a.ellipse(r, o - 2, f - 5, 2, 1, s.grass.d2, null), a.ellipse(r, o + 2, f - 5, 2, 1, s.grass.d2, null), a.ellipse(r, o, f - 7, 1, 2, s.grass.d3, null), a.ellipse(r, e + 5 + (6 * t() | 0), n + 9 + (6 * t() | 0), 2, 1, s.thatch.d1, null); }
    function y(r) { return function (e, n, t, o) { x(r % 2)(e, n, t, o); for (var f = 0; f < 32; f++) {
        var l = f + 32 * r, i = 26 + Math.round(2.6 * Math.sin(.04909 * l) + 1.8 * Math.sin(.09817 * l + 2) + .9 * Math.sin(.3927 * l + .7));
        a.r(e, n + f, t + i, 1, 32 - i, s.cliff.d1), a.r(e, n + f, t + i, 1, 1, s.cliff.line);
        for (var d = 0; d < 6; d++)
            o() > .42 - .05 * d || a.r(e, n + f, t + i + 1 + d, 1, 1, o() > .5 ? s.grass.d1 : s.grass.base);
    } }; }
    n.build = function () { s = r.Palette.WORLD; var a, m = e.canvas(n.COLS * n.SIZE, n.ROWS * n.SIZE); for (n.atlas = m.canvas, n.ctx = m.ctx, n._cursor = 0, n.index = {}, f("grass", 1, l(0)), f("grass2", 1, l(1)), f("grass3", 1, l(2)), f("grass_flower", 1, i), f("grass_tall", 1, d), f("dirt", 1, c(0)), f("dirt2", 1, c(1)), f("dirt_pebble", 1, u), f("cave_floor", 1, b), f("cave_void", 1, h), f("stone_floor", 1, v), f("pebble", 1, g), f("bridge", 1, S(!1)), f("bridge_v", 1, S(!0)), f("rail_n", 1, E("n")), f("rail_s", 1, E("s")), f("rail_w", 1, E("w")), f("rail_e", 1, E("e")), f("water", 4, _), f("cliff", 1, x(0)), f("cliff2", 1, x(1)), a = 0; a < t; a++)
        f(o("cliff_base", a), 1, y(a)); for (a = 0; a < t; a++)
        f(o("edge_t", a), 1, I("t", a)), f(o("edge_b", a), 1, I("b", a)), f(o("edge_l", a), 1, I("l", a)), f(o("edge_r", a), 1, I("r", a)); for (f("edge_ctl", 1, T(0, 0, 11.5, 3.4)), f("edge_ctr", 1, T(1, 0, 11.5, 3.4)), f("edge_cbl", 1, T(0, 1, 11.5, 3.4)), f("edge_cbr", 1, T(1, 1, 11.5, 3.4)), f("corner_tl", 1, T(0, 0, 8, 2.6)), f("corner_tr", 1, T(1, 0, 8, 2.6)), f("corner_bl", 1, T(0, 1, 8, 2.6)), f("corner_br", 1, T(1, 1, 8, 2.6)), a = 0; a < t; a++)
        f(o("shore_t", a), 1, O("t", a)), f(o("shore_b", a), 1, O("b", a)), f(o("shore_l", a), 1, O("l", a)), f(o("shore_r", a), 1, O("r", a)); for (f("shore_dtl", 1, W(0, 0)), f("shore_dtr", 1, W(1, 0)), f("shore_dbl", 1, W(0, 1)), f("shore_dbr", 1, W(1, 1)), a = 0; a < t; a++)
        f(o("wshade_t", a), 1, k("t", a)), f(o("wshade_l", a), 1, k("l", a)), f(o("wshade_r", a), 1, k("r", a)); for (f("wshade_capl", 1, C(0)), f("wshade_capr", 1, C(1)), a = 0; a < t; a++)
        f(o("bank_t", a), 1, L("t", a)), f(o("bank_b", a), 1, L("b", a)), f(o("bank_l", a), 1, L("l", a)), f(o("bank_r", a), 1, L("r", a)); f("bank_dtl", 1, X(0, 0)), f("bank_dtr", 1, X(1, 0)), f("bank_dbl", 1, X(0, 1)), f("bank_dbr", 1, X(1, 1)), f("decal_tuft", 1, N), f("decal_flower", 1, D), f("decal_pebble", 1, U), f("decal_sprout", 1, q); var Z = r.Assets.get(r.PATHS.TILESET); for (var R in Z && (n.ctx.clearRect(0, 0, n.atlas.width, n.atlas.height), n.ctx.drawImage(Z, 0, 0)), n.ctx.imageSmoothingEnabled = !1, n.index) {
        var A = r.Assets.tile(R);
        if (A) {
            var P = n.index[R], G = n.SIZE * (P.frames || 1);
            n.ctx.clearRect(P.col * n.SIZE, P.row * n.SIZE, G, n.SIZE), n.ctx.drawImage(A, P.col * n.SIZE, P.row * n.SIZE, G, n.SIZE);
        }
    } f("jade_floor", 1, p("#dbe5e8", "#f8ffff", "#94a3b8")), f("rift_stone", 1, p("#556476", "#76859a", "#2e3949")), f("abyss_stone", 1, p("#18181b", "#34343d", "#09090b")), f("water_white", 4, w("#38bdf8", "#e2f8ff", "#1684b7")), f("water_green", 4, w("#34d399", "#b8ffe1", "#147a62")), f("water_purple", 4, w("#6d36b5", "#c39aff", "#35145f")), f("lava_purple", 4, w("#7f1d1d", "#f97316", "#450a0a")), f("wind_pad", 4, M); for (var V = 0; V < n.EXTRA.length; V++)
        f(n.EXTRA[V][0], n.EXTRA[V][1], n.EXTRA[V][2]); return n._cursor > n.ROWS * n.COLS && console.error("[PNTT] Atlas tile tràn: cần " + n._cursor + " ô, chỉ có " + n.ROWS * n.COLS + ". Tăng Tileset.ROWS."), n; }, n.draw = function (r, a, e, t, o) { var f = n.index[a]; if (f) {
        var s = f.col + (f.frames > 1 ? (0 | o) % f.frames : 0);
        r.drawImage(n.atlas, s * n.SIZE, f.row * n.SIZE, n.SIZE, n.SIZE, 0 | e, 0 | t, n.SIZE, n.SIZE);
    } };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #87: Terrace, tho, rockHi, rockL
// ============================================================================
!function (r) {
    "use strict";
    var a = r.Terrace = {}, t = 32;
    a.tho = {};
    var e = new Uint8Array(512), n = new Float32Array(256), o = -1;
    function i(r) { if (o !== r) {
        o = r;
        var a, t = 2654435761 * r >>> 0 || 1;
        for (a = 0; a < 256; a++)
            e[a] = a, n[a] = 2 * l() - 1;
        for (a = 255; a > 0; a--) {
            var i = l() * (a + 1) | 0, f = e[a];
            e[a] = e[i], e[i] = f;
        }
        for (a = 0; a < 256; a++)
            e[a + 256] = e[a];
    } function l() { return t ^= t << 13, t >>>= 0, t ^= t >>> 17, t ^= t << 5, (t >>>= 0) / 4294967296; } }
    function f(r, a) { return n[e[e[255 & r] + a & 255]]; }
    function l(r, a) { var t = Math.floor(r), e = Math.floor(a), n = r - t, o = a - e; n = n * n * (3 - 2 * n), o = o * o * (3 - 2 * o); var i = f(t, e), l = f(t + 1, e), s = f(t, e + 1); return i + (l - i) * n + (s - i) * o + (i - l - s + f(t + 1, e + 1)) * n * o; }
    function s(r, a) { return .62 * l(r, a) + .28 * l(2.03 * r + 17.3, 2.03 * a + 9.1) + .1 * l(4.11 * r + 3.7, 4.11 * a + 41.9); }
    function c(r, a, t) { var e = 374761393 * r + 668265263 * a + 2147483647 * (0 | t) + 1442695041 * o | 0; return e = Math.imul(e ^ e >>> 13, 1274126177), ((e ^= e >>> 16) >>> 0) / 4294967296; }
    function v(r) { var a = parseInt(r.slice(1), 16); return [a >> 16 & 255, a >> 8 & 255, 255 & a]; }
    function u(r, a, t) { return [r[0] + (a[0] - r[0]) * t, r[1] + (a[1] - r[1]) * t, r[2] + (a[2] - r[2]) * t]; }
    function h(r, a) { return [r[0] * a, r[1] * a, r[2] * a]; }
    function g() { var a = r.Palette.WORLD, t = { grass: v(a.grass.base), grassD: v(a.grass.d1), grassL: v(a.grass.d2), grassH: v(a.grass.d3), grassLine: v(a.grass.line), dirt: v(a.dirt.base), dirtD: v(a.dirt.d1), dirtL: v(a.dirt.d2), dirtH: v(a.dirt.d3), dirtLine: v(a.dirt.line), peb: v(a.pebble.base), pebD: v(a.pebble.d1), pebL: v(a.pebble.d2), pebH: v(a.pebble.d3), pebLine: v(a.pebble.line), cliff: v(a.cliff.base), cliffD: v(a.cliff.d1), cliffL: v(a.cliff.d2), cliffH: v(a.cliff.d3), line: v(a.cliff.line) }; return t.rockHi = u(t.pebH, t.dirtH, .25), t.rockL = u(t.pebL, t.cliffH, .35), t.rockM = u(t.peb, t.cliffL, .45), t.rockD = u(t.pebD, t.cliff, .55), t.rockDD = u(t.cliff, t.cliffD, .6), t.crev = u(t.line, t.cliffD, .25), t; }
    function d(r, a, t) { var e, n, o, i = 1.41421, f = new Float32Array(a * t); for (e = 0; e < f.length; e++)
        f[e] = r[e] ? 0 : 1e9; for (o = 0; o < t; o++)
        for (n = 0; n < a; n++) {
            var l = f[e = o * a + n];
            n > 0 && f[e - 1] + 1 < l && (l = f[e - 1] + 1), o > 0 && (f[e - a] + 1 < l && (l = f[e - a] + 1), n > 0 && f[e - a - 1] + i < l && (l = f[e - a - 1] + i), n < a - 1 && f[e - a + 1] + i < l && (l = f[e - a + 1] + i)), f[e] = l;
        } for (o = t - 1; o >= 0; o--)
        for (n = a - 1; n >= 0; n--) {
            var s = f[e = o * a + n];
            n < a - 1 && f[e + 1] + 1 < s && (s = f[e + 1] + 1), o < t - 1 && (f[e + a] + 1 < s && (s = f[e + a] + 1), n < a - 1 && f[e + a + 1] + i < s && (s = f[e + a + 1] + i), n > 0 && f[e + a - 1] + i < s && (s = f[e + a - 1] + i)), f[e] = s;
        } return f; }
    function M(r, a, t, e) { var n, o, i, f, l, s = new Float32Array(r.length), c = new Float32Array(r.length); for (o = 0; o < t; o++)
        for (n = 0; n < a; n++) {
            for (f = 0, l = 0, i = -e; i <= e; i++) {
                var v = n + i;
                v < 0 || v >= a || (f += r[o * a + v], l++);
            }
            s[o * a + n] = f / l;
        } for (o = 0; o < t; o++)
        for (n = 0; n < a; n++) {
            for (f = 0, l = 0, i = -e; i <= e; i++) {
                var u = o + i;
                u < 0 || u >= t || (f += s[u * a + n], l++);
            }
            c[o * a + n] = f / l;
        } return c; }
    var w = "tham_nui_co_bui", m = { img: null, cells: null };
    function y() { var a = r.Assets && r.Assets.object ? r.Assets.object(w) : null; if (!a || !a.width || !a.height)
        return null; if (m.img === a)
        return m.cells; m.img = a, m.cells = null; try {
        var t = r.Utils.canvas(a.width, a.height);
        t.ctx.imageSmoothingEnabled = !1, t.ctx.drawImage(a, 0, 0);
        for (var e = t.ctx.getImageData(0, 0, a.width, a.height).data, n = Math.floor(a.width / 4), o = Math.floor(a.height / 4), i = [], f = 0; f < 4; f++)
            for (var l = 0; l < 4; l++) {
                var s, c, v = n, u = o, h = -1, g = -1;
                for (c = 0; c < o; c++)
                    for (s = 0; s < n; s++)
                        e[4 * ((f * o + c) * a.width + l * n + s) + 3] < 24 || (s < v && (v = s), s > h && (h = s), c < u && (u = c), c > g && (g = c));
                h < v || g < u || i.push({ img: a, sx: l * n + v, sy: f * o + u, w: h - v + 1, h: g - u + 1 });
            }
        m.cells = i.length ? i : null;
    }
    catch (r) {
        console.warn("[PNTT] Không cắt được tấm " + w + ":", r), m.cells = null;
    } return m.cells; }
    function b(r, a, t, e, n, o) { var i, f, l, s = []; for (f = 6; f < n - 6; f += 6)
        for (i = 6; i < e - 6; i += 6)
            1 === t[f * e + i] && s.push(f * e + i); if (s.length) {
        for (l = s.length - 1; l > 0; l--) {
            var v = c(l, o, 81) * (l + 1) | 0, u = s[l];
            s[l] = s[v], s[v] = u;
        }
        for (var h = [], g = [110, 72, 46, 26, 0], d = 0; d < a.length; d++)
            for (var M = a[d], w = !1, m = 0; m < g.length && !w; m++)
                for (var y = g[m], b = 0; b < s.length; b++) {
                    var p = s[b], k = p % e, D = p / e | 0;
                    if (U(k, D, M)) {
                        var A = !0;
                        for (l = 0; l < h.length; l++) {
                            var x = h[l].x - k, L = h[l].y - D;
                            if (x * x + L * L < y * y) {
                                A = !1;
                                break;
                            }
                        }
                        if (A) {
                            h.push({ x: k, y: D, c: M }), s.splice(b, 1), w = !0;
                            break;
                        }
                    }
                }
        for (h.sort(function (r, a) { return r.y - a.y; }), r.imageSmoothingEnabled = !1, l = 0; l < h.length; l++) {
            var H = h[l], I = H.c;
            r.drawImage(I.img, I.sx, I.sy, I.w, I.h, H.x - (I.w >> 1), H.y - I.h, I.w, I.h);
        }
    } function U(r, a, n) { if (a - n.h < 0 || r - (n.w >> 1) < 0 || r + (n.w >> 1) >= e)
        return !1; var o = a * e + r - (n.w >> 1), i = a * e + r + (n.w >> 1); return !!t[a * e + r] && !!t[o] && !!t[i]; } }
    function p(a) { var e = a.terrace, n = a.width, o = a.height, f = n * t, v = o * t, w = e.rise || 26, m = e.step || 60, p = e.maxLevel || 6, k = e.southPad || 16, D = p * w + 8, U = v + D, F = e.mountain || "C", P = y(), N = null != e.contourNoise ? e.contourNoise : 30, C = null != e.edgeNoise ? e.edgeNoise : 4, j = e.water || "", O = !!e.rockTop, S = e.grassBias || 0; i(e.seed || 7); var E, R, W, _, K, q = g(), B = new Uint8Array(n * o); for (K = 0; K < o; K++) {
        var z = a.ground[K] || "";
        for (_ = 0; _ < n; _++) {
            var G = z.charAt(_);
            B[K * n + _] = F.indexOf(G) >= 0 ? 1 : j && j.indexOf(G) >= 0 ? 2 : 0;
        }
    } function J(r, a) { var e = Math.min(n - 1, Math.max(0, Math.floor(r / t))), i = Math.min(o - 1, Math.max(0, Math.floor(a / t))), f = B[i * n + e]; return 2 === f || 0 === f && i > 0 && 2 === B[(i - 1) * n + e]; } function Q(r, a) { var e = Math.min(n - 1, Math.max(0, Math.floor(r / t))), i = Math.min(o - 1, Math.max(0, Math.floor(a / t))); return B[i * n + e]; } var V = f / 4, X = Math.ceil(U / 4), Y = new Uint8Array(V * X), Z = new Uint8Array(V * X); for (R = 0; R < X; R++)
        for (E = 0; E < V; E++) {
            var $ = Q(4 * E + 2, 4 * R + 2 - D);
            Y[R * V + E] = $, Z[R * V + E] = $ ? 0 : 1;
        } var rr = d(Z, V, X), ar = d(Y, V, X), tr = new Float32Array(V * X); for (W = 0; W < tr.length; W++)
        tr[W] = Y[W] ? 4 * (rr[W] - .5) : 4 * -(ar[W] - .5); tr = M(M(tr, V, X, 2), V, X, 2); var er = new Float32Array(V * X); for (R = 1; R < X - 1; R++)
        for (E = 1; E < V - 1; E++) {
            var nr = tr[(W = R * V + E) + 1] - tr[W - 1], or = tr[W + V] - tr[W - V];
            er[W] = or / (Math.sqrt(nr * nr + or * or) + .001);
        } er = M(M(er, V, X, 4), V, X, 4); var ir = e.crest || 3, fr = e.ridgeStep || m, lr = -D, sr = Math.ceil((U + 40 * p + 8) / 4) + 2, cr = V + 2; function vr(r) { for (var a = new Float32Array(cr * sr), t = 0; t < sr; t++)
        for (var e = 0; e < cr; e++)
            a[t * cr + e] = r(4 * e, 4 * t + lr); return function (r, t) { var e = r / 4, n = (t - lr) / 4, o = Math.floor(e), i = Math.floor(n); o < 0 ? o = 0 : o > cr - 2 && (o = cr - 2), i < 0 ? i = 0 : i > sr - 2 && (i = sr - 2); var f = e - o, l = n - i, s = i * cr + o, c = a[s], v = a[s + 1], u = a[s + cr]; return c + (v - c) * f + (u - c) * l + (c - v - u + a[s + cr + 1]) * f * l; }; } var ur = vr(function (r, a) { return s(r / 70, a / 70); }), hr = vr(function (r, a) { return s(r / 13 + 7.7, a / 13); }), gr = vr(function (r, a) { return s(r / 7 + 1.3, a / 7); }), dr = new Float32Array(V * X), Mr = new Float32Array(V * X), wr = new Float32Array(V * X); for (R = 0; R < X; R++) {
        var mr = 4 * R + 2 - D;
        for (E = 0; E < V; E++) {
            var yr = 4 * E + 2;
            dr[W = R * V + E] = tr[W] - (l(yr / 9, mr / 9) * C + 1), Mr[W] = tr[W] + s(yr / 84 + 3.1, mr / 84) * N + l(yr / 21 + 50, mr / 21) * N / 5, wr[W] = !1 === e.ridge ? -1 : er[W] - .3 - .1 * l(yr / 40, mr / 40);
        }
    } var br = new Int32Array(f), pr = new Int32Array(f), kr = new Float32Array(f); for (E = 0; E < f; E++) {
        var Dr = E / 4 - .5, Ar = Math.floor(Dr);
        kr[E] = Dr - Ar, br[E] = Math.min(V - 1, Math.max(0, Ar)), pr[E] = Math.min(V - 1, Math.max(0, Ar + 1));
    } for (var xr = new Int8Array(f * U), Lr = 0; Lr < U; Lr++) {
        var Hr = Lr / 4 - .5, Ir = Math.floor(Hr), Ur = Hr - Ir, Tr = Math.min(X - 1, Math.max(0, Ir)) * V, Fr = Math.min(X - 1, Math.max(0, Ir + 1)) * V, Pr = Lr * f;
        for (E = 0; E < f; E++) {
            var Nr = Tr + br[E], Cr = Tr + pr[E], jr = Fr + br[E], Or = Fr + pr[E], Sr = kr[E], Er = dr[Nr] + (dr[Cr] - dr[Nr]) * Sr;
            if (Er + (dr[jr] + (dr[Or] - dr[jr]) * Sr - Er) * Ur <= 0)
                xr[Pr + E] = -1;
            else {
                var Rr = Mr[Nr] + (Mr[Cr] - Mr[Nr]) * Sr, Wr = Rr + (Mr[jr] + (Mr[Or] - Mr[jr]) * Sr - Rr) * Ur, _r = wr[Nr] + (wr[Cr] - wr[Nr]) * Sr, Kr = _r + (wr[jr] + (wr[Or] - wr[jr]) * Sr - _r) * Ur > 0 ? ir - Math.floor(Wr / fr) : 1 + Math.floor(Wr / m);
                xr[Pr + E] = Kr < 1 ? 1 : Kr > p ? p : Kr;
            }
        }
    } if (j && !1 !== e.waterSink)
        for (Lr = 0; Lr < U; Lr++)
            for (E = 0; E < f; E++)
                xr[W = Lr * f + E] > 0 && J(E, Lr - D) && (xr[W] -= 1); for (E = 0; E < f; E++) {
        var qr = -1e9;
        for (Lr = 0; Lr < U; Lr++)
            if (xr[W = Lr * f + E] < 0)
                qr = Lr;
            else {
                var Br = Math.floor((Lr - qr - k) / w);
                Br < xr[W] && (xr[W] = Br < 0 ? 0 : Br);
            }
    } var zr = f * v, Gr = new Uint8Array(zr), Jr = new Int8Array(zr), Qr = new Int16Array(zr), Vr = new Uint8Array(zr), Xr = new Uint8Array(zr), Yr = new Int16Array(zr); for (Lr = 0; Lr < U; Lr++) {
        var Zr = Lr - D;
        for (E = 0; E < f; E++) {
            var $r = xr[Lr * f + E];
            if (!($r < 0)) {
                var ra = Zr - $r * w;
                if (!(ra >= v)) {
                    ra >= 0 && (Gr[W = ra * f + E] = $r > 0 ? 1 : 3, Jr[W] = $r, Qr[W] = Zr);
                    var aa = Lr > 0 ? xr[(Lr - 1) * f + E] : $r;
                    if (aa < 0 && (aa = 0), $r > 0 && aa < $r && (!j || !J(E, Zr)))
                        for (var ta = Math.min(13, 6 + 3 * ($r - aa)), ea = 1; ea <= ta; ea++) {
                            var na = ra - ea;
                            na < 0 || na >= v || 1 === Gr[W = na * f + E] && Jr[W] >= $r || (Gr[W] = 4, Jr[W] = $r, Vr[W] = ea, Xr[W] = ta);
                        }
                    var oa = Lr + 1 < U ? xr[(Lr + 1) * f + E] : $r;
                    if (oa < 0 && (oa = 0), oa < $r)
                        for (var ia = Math.min(v - 1, Zr - oa * w), fa = Math.min(255, ($r - oa) * w), la = Math.max(0, ra + 1); la <= ia; la++)
                            Gr[W = la * f + E] = 2, Jr[W] = $r, Vr[W] = Math.min(255, la - ra), Xr[W] = fa, Yr[W] = Zr;
                }
            }
        }
    } for (R = 0; R < v; R++)
        for (E = 0; E < f; E++)
            !Gr[W = R * f + E] && Q(E, R) && (Gr[W] = 3, Jr[W] = 0, Qr[W] = R); var sa = [], ca = new Uint8ClampedArray(4 * zr), va = new Uint8Array(zr); function ua(r, a, t) { var e = 4 * r; ca[e] = a[0], ca[e + 1] = a[1], ca[e + 2] = a[2], ca[e + 3] = null == t ? 255 : t; } function ha(r, a) { return r < 0 || a < 0 || r >= f || a >= v ? 255 : Gr[a * f + r]; } function ga(r, a) { return r < 0 || a < 0 || r >= f || a >= v ? 99 : Jr[a * f + r]; } var da = new Uint8Array(zr); for (E = 0; E < f; E++)
        for (R = v - 2; R >= 0; R--) {
            var Ma = Gr[(W = R * f + E) + f];
            da[W] = 2 === Ma ? 1 : (1 === Ma || 3 === Ma) && da[W + f] && da[W + f] < 250 ? da[W + f] + 1 : 0;
        } var wa, ma, ya, ba, pa, ka, Da = new Float32Array(f); function Aa(r) { var a, t, e = r * f, n = 0, o = 0; for (a = 0; a < f; a++)
        Da[a] = 0; for (a = 0; a < f; a++)
        if (t = Gr[e + a] ? Jr[e + a] : -1, 0 !== a && t === (Gr[e + a - 1] ? Jr[e + a - 1] : -1) || (n = a, o = a > 0 ? Gr[e + a - 1] ? Jr[e + a - 1] : -1 : t), t >= 1 && o < t) {
            var i = Math.min(16, 8 + 5 * (t - Math.max(o, 0))), l = a - n + 1;
            l <= i && (Da[a] = l / i * .999 + .001);
        } for (a = f - 1; a >= 0; a--)
        if (t = Gr[e + a] ? Jr[e + a] : -1, a !== f - 1 && t === (Gr[e + a + 1] ? Jr[e + a + 1] : -1) || (n = a, o = a < f - 1 ? Gr[e + a + 1] ? Jr[e + a + 1] : -1 : t), t >= 1 && o < t) {
            var s = Math.min(16, 8 + 5 * (t - Math.max(o, 0))), c = n - a + 1;
            if (c <= s) {
                var v = c / s * .999 + .001;
                (!Da[a] || v < Da[a]) && (Da[a] = -v);
            }
        } } for (R = 0; R < v; R++)
        for (Aa(R), E = 0; E < f; E++) {
            var xa = Gr[W = R * f + E];
            if (xa) {
                var La, Ha = Jr[W];
                if (j && (2 === xa ? J(E, Yr[W]) : 4 === xa ? R + Vr[W] < v && 2 !== Gr[W + Vr[W] * f] && J(E, Qr[W + Vr[W] * f]) : (1 === xa || 3 === xa) && J(E, Qr[W]))) {
                    if (4 === xa) {
                        sa.push(W, 0, R, 0);
                        continue;
                    }
                    sa.push(W, 2 === xa ? 1 : 0, 2 === xa ? Vr[W] : Qr[W], 2 === xa ? Xr[W] : 0);
                }
                else {
                    if (2 === xa)
                        La = A(E, Vr[W], Xr[W], Ha, q, ja(E, R - Vr[W]));
                    else if (4 === xa)
                        La = x(E, Vr[W], Xr[W], q);
                    else {
                        var Ia = Qr[W], Ua = ur(E, Ia + 37 * Ha) + (3 === xa ? -.38 : .2) + S;
                        da[W] && da[W] <= 8 && (Ua -= .42 * (1 - (da[W] - 1) / 8));
                        var Ta = Ua + .14 * (c(E, Ia, 3) - .5) > 0;
                        va[W] = Ta ? 1 : 0, La = 3 !== xa || Ta ? O && !Ta ? H(E, Ia, hr(E, Ia), q) : L(E, Ia, Ta, hr(E, Ia), q) : I(E, Ia, gr(E, Ia), q), 2 === ha(E, R + 1) && ga(E, R + 1) === Ha ? La = Ta ? q.grassH : u(q.rockHi, q.dirtH, .4) : 2 === ha(E, R + 2) && ga(E, R + 2) === Ha && (La = u(La, Ta ? q.grassL : q.rockL, .55));
                        var Fa = ha(E, R - 1), Pa = ga(E, R - 1);
                        if (4 === Fa && Pa === Ha)
                            La = Ta ? q.grassH : q.rockHi;
                        else if (255 !== Fa && (0 === Fa || (1 === Fa || 3 === Fa) && Pa < Ha))
                            La = q.crev;
                        else {
                            var Na = ha(E, R - 2);
                            255 !== Na && (0 === Na || (1 === Na || 3 === Na) && ga(E, R - 2) < Ha) && (La = Ta ? q.grassH : q.rockHi);
                        }
                        Ha >= 1 && Da[E] && (La = Ca(0, R, Da[E], q));
                    }
                    ua(W, La);
                }
            }
        } function Ca(r, a, t, e) { var n = t > 0, o = Math.abs(t), i = A(a + 911, Math.max(1, Math.round(14 * (1 - o))), 16, 3, e, !1); return i = h(i, n ? 1.06 : .8), o > .9 ? i = n ? e.rockHi : u(e.rockL, e.rockHi, .3) : o < .1 && (i = e.crev), i; } function ja(r, a) { return !(a < 0 || a >= v || !va[a * f + r]); } for (E = 0; E < f; E++)
        for (R = 0; R < v - 1; R++)
            if (2 === Gr[W = R * f + E] && 2 !== Gr[W + f])
                for (var Oa = 1; Oa <= 11; Oa++) {
                    var Sa = R + Oa;
                    if (Sa >= v)
                        break;
                    var Ea = Sa * f + E;
                    if (2 === Gr[Ea])
                        break;
                    _a(Ea, .5 * Math.pow(1 - (Oa - 1) / 11, 1.6) * (.8 + .2 * l(E / 6, Sa / 6)));
                } for (R = 0; R < v; R++)
        for (E = 1; E < f - 1; E++)
            if (!Gr[W = R * f + E]) {
                for (var Ra = 99, Wa = 1; Wa <= 4; Wa++)
                    if (E - Wa >= 0 && Gr[W - Wa] || E + Wa < f && Gr[W + Wa]) {
                        Ra = Wa;
                        break;
                    }
                Ra < 99 && _a(W, .2 * (1 - (Ra - 1) / 4));
            } function _a(r, a) { var t = 4 * r; if (0 === ca[t + 3])
        ca[t] = 18, ca[t + 1] = 22, ca[t + 2] = 14, ca[t + 3] = Math.round(255 * a);
    else if (ca[t + 3] < 255)
        ca[t + 3] = Math.min(255, ca[t + 3] + Math.round(255 * a * (1 - ca[t + 3] / 255)));
    else {
        var e = 1 - .85 * a;
        ca[t] *= e, ca[t + 1] *= e, ca[t + 2] *= e;
    } } function Ka(r, a, t, e) { if (!(r < 0 || a < 0 || r >= f || a >= v)) {
        var n = a * f + r;
        e && !Gr[n] || ua(n, t);
    } } function qa(r, a, t) { r < 0 || a < 0 || r >= f || a >= v || _a(a * f + r, t); } function Ba(r, a, t, e, n) { var o, i; for (o = -t - 1; o <= t + 2; o++)
        for (i = 0; i <= 2; i++) {
            var f = o / (t + 2) * (o / (t + 2)) + i / 2.5 * (i / 2.5);
            f <= 1 && qa(r + o + 1, a + e + i, .32 * (1 - f));
        } for (i = -e; i <= e; i++)
        for (o = -t; o <= t; o++) {
            var l = o * o / (t * t) + i * i / (e * e);
            if (!(l > 1)) {
                var s = l > .62, v = (o + .8 * i) / (t + e), h = v < -.35 ? q.rockHi : v < .05 ? q.rockL : v < .4 ? q.rockM : q.rockD;
                s && (o > 0 || i > 0) && (h = q.rockDD), l > .86 && (h = q.crev), c(r + o, a + i, n) < .08 && (h = u(h, q.rockDD, .5)), Ka(r + o, a + i, h, !0);
            }
        } t >= 4 && c(r, a, n + 1) < .5 && (Ka(r + 1, a - 1, q.crev, !0), Ka(r + 1, a, q.crev, !0), Ka(r + 2, a + 1, q.rockDD, !0)); } function za(r, a, t, e) { var n, o, i = [[0, 0, t], [.7 * -t, 1, .72 * t], [.75 * t, 1.5, .68 * t]]; for (c(r, a, e) < .5 && i.push([.2 * t, .55 * -t, .66 * t]), n = -t - 3; n <= t + 3; n++)
        for (o = 0; o <= 3; o++) {
            var f = n / (t + 3) * (n / (t + 3)) + o / 3.2 * (o / 3.2);
            f <= 1 && qa(r + n + 2, a + .6 * t + o, .34 * (1 - f));
        } function l(r, a) { for (var t = 0; t < i.length; t++) {
        var e = r - i[t][0], n = a - i[t][1], o = i[t][2];
        if (e * e + n * n * 1.25 <= o * o)
            return t + 1;
    } return 0; } var s = Math.ceil(1.9 * t); for (o = -s; o <= s; o++)
        for (n = -s; n <= s; n++)
            if (l(n, o)) {
                var v = !(l(n - 1, o) && l(n + 1, o) && l(n, o - 1) && l(n, o + 1)), u = (n + o) / (2.2 * t), h = u < -.45 ? q.grassH : u < -.05 ? q.grassL : u < .4 ? q.grass : q.grassD, g = c(r + n, a + o, e + 7);
                g < .12 ? h = q.grassD : g > .93 && u < .2 && (h = q.grassH), v && (h = q.grassLine), Ka(r + n, a + o, h, !0);
            } } function Ga(r, a, t) { for (var e = 3 + (3 * c(r, a, t) | 0), n = 0; n < e; n++)
        for (var o = n - (e >> 1), i = 2 + (3 * c(r + n, a, t) | 0), f = 0; f < i; f++)
            Ka(r + o + (o < 0 && f > 1 ? -1 : o > 0 && f > 1 ? 1 : 0), a - f, f === i - 1 ? q.grassH : f ? q.grassL : q.grassD, !0); } for (ma = 0; ma < v; ma += 18)
        for (wa = 0; wa < f; wa += 18)
            if (ka = c(wa, ma, 11), ya = wa + (14 * c(wa, ma, 12) | 0), ba = ma + (14 * c(wa, ma, 13) | 0), !(ya >= f || ba >= v)) {
                var Ja = Gr[pa = ba * f + ya];
                3 === Ja && ka < .62 ? Ba(ya, ba, 3 + (5 * c(wa, ma, 14) | 0), 2 + (3 * c(wa, ma, 15) | 0), 20) : 1 === Ja && ka < (va[pa] ? .05 : .12) && Ba(ya, ba, 3 + (4 * c(wa, ma, 14) | 0), 2 + (2 * c(wa, ma, 15) | 0), 21);
            } for (E = 0; E < f; E += 3)
        for (R = 1; R < v - 3; R++)
            if (2 === Gr[W = R * f + E] && 2 !== Gr[W + f] && c(E, R, 31) < .16) {
                var Qa = R + 2 + (4 * c(E, R, 32) | 0);
                Qa < v && Gr[Qa * f + E] && 2 !== Gr[Qa * f + E] && Ba(E, Qa, 1 + (3 * c(E, R, 33) | 0), 1 + (2 * c(E, R, 34) | 0), 22);
            } if (!P)
        for (ma = 0; ma < v; ma += 30)
            for (wa = 0; wa < f; wa += 30)
                if (ya = wa + (26 * c(wa, ma, 41) | 0), ba = ma + (26 * c(wa, ma, 42) | 0), !(ya >= f || ba >= v) && 1 === Gr[pa = ba * f + ya]) {
                    for (var Va = !1, Xa = 2; Xa <= 12; Xa++)
                        if (ba + Xa < v && 2 === Gr[(ba + Xa) * f + ya]) {
                            Va = !0;
                            break;
                        }
                    var Ya = (va[pa] ? .16 : .06) + (Va ? .34 : 0);
                    if (!(c(wa, ma, 43) >= Ya))
                        for (var Za = 1 + (3 * c(wa, ma, 46) | 0), $a = 0; $a < Za; $a++) {
                            var rt = ya + ($a ? (18 * c(wa + $a, ma, 47) | 0) - 9 : 0), at = ba + ($a ? (8 * c(wa, ma + $a, 48) | 0) - 3 : 0);
                            rt < 0 || at < 0 || rt >= f || at >= v || 1 !== Gr[at * f + rt] || za(rt, at, ($a ? 3 : 5) + (5 * c(wa + $a, ma + $a, 44) | 0), 45 + $a);
                        }
                } if (!P)
        for (ma = 0; ma < v; ma += 11)
            for (wa = 0; wa < f; wa += 11)
                ya = wa + (9 * c(wa, ma, 51) | 0), ba = ma + (9 * c(wa, ma, 52) | 0), ya >= f || ba >= v || (1 === Gr[pa = ba * f + ya] || 3 === Gr[pa]) && va[pa] && c(wa, ma, 53) < .45 && Ga(ya, ba, 54); for (R = 0; R < v - 1; R++)
        for (E = 0; E < f; E++)
            if (1 === Gr[W = R * f + E] && va[W] && 2 === Gr[W + f] && !(c(E, R, 61) > .34))
                for (var tt = 1 + (4 * c(E, R, 62) | 0), et = 1; et <= tt && !(R + et >= v || 2 !== Gr[W + et * f]); et++)
                    ua(W + et * f, et === tt ? q.grassD : 1 === et ? q.grass : q.grassL); var nt = r.Utils.canvas(f, v), ot = nt.ctx.createImageData(f, v); return ot.data.set(ca), nt.ctx.putImageData(ot, 0, 0), P && b(nt.ctx, P, Gr, f, v, e.seed || 7), { canvas: nt.canvas, cell: B, width: n, water: sa.length ? T(sa, Gr, f, v) : null }; }
    var k = 15, D = 10;
    function A(r, a, t, e, n, o) { a <= 0 && (a = 1); for (var i = a + 2.2 * Math.sin(.043 * r + 1.7 * e) + .9 * Math.sin(.17 * r + e), f = r / k, s = i / D, v = Math.floor(f), g = Math.floor(s), d = 9, M = 9, w = 0, m = 0, y = 0, b = -1; b <= 1; b++)
        for (var p = -1; p <= 1; p++) {
            var A = v + p, x = g + b, L = A + .15 + .7 * c(A, 31 * x + e, 71), H = x + .15 + .7 * c(A, 31 * x + e, 72), I = (f - L) * k, U = (s - H) * D, T = Math.sqrt(I * I + U * U * 1.3);
            T < d ? (M = d, d = T, w = I, m = U, y = 7919 * A + 104729 * x + e) : T < M && (M = T);
        } var F, P = M - d, N = c(y, e, 73), C = N < .22 ? n.rockD : N < .6 ? n.rockM : N < .9 ? n.rockL : n.rockHi, j = -(.75 * w + m) / (.9 * k); F = P < 1.3 ? n.crev : P < 2.6 ? j > .05 ? u(C, n.rockHi, .5) : u(C, n.crev, .55) : j > .35 ? u(C, n.rockHi, .35) : j > .05 ? u(C, n.rockL, .2) : j < -.45 ? u(C, n.rockDD, .5) : j < -.15 ? u(C, n.rockD, .3) : C, c(r, 13 * a + e, 24) < .04 && (F = u(F, n.rockDD, .6)), 1 === a ? F = h(F, .5) : 2 === a ? F = h(F, .68) : 3 === a && (F = h(F, .85)), o && a <= 8 && P > 1.3 && l(r / 5, 9 * e + a / 3) > .15 - .05 * a && (F = u(F, a < 4 ? n.grassD : n.grass, .7)); var O = a / (t || 1); return F = h(F, 1 - .38 * O * O), h(F, 1 + .05 * (c(r, 7 * a + e, 11) - .5)); }
    function x(r, a, t, e) { return a === t ? u(e.rockL, e.rockHi, .4) : a <= 1 ? e.crev : h(A(r + 577, t - a + 1, t, 5, e, !1), .72); }
    function L(r, a, t, e, n) { var o, i = c(r, a, 1); return e += .18 * (c(r, a, 4) - .5), t ? (o = e > .3 ? n.grassL : e < -.32 ? n.grassD : n.grass, i < .035 ? o = n.grassD : i > .975 && (o = n.grassH)) : (o = e > .3 ? n.dirtL : e < -.32 ? n.dirtD : n.dirt, i < .025 ? o = n.dirtLine : i > .97 ? o = n.pebH : i > .94 && (o = n.pebL)), o; }
    function H(r, a, t, e) { var n = c(r, a, 7), o = (t += .2 * (c(r, a, 8) - .5)) > .28 ? e.rockHi : t < -.3 ? e.rockM : e.rockL; return n < .05 ? o = e.rockD : n > .96 && (o = u(e.rockHi, e.pebH, .5)), o; }
    function I(r, a, t, e) { var n = c(r, a, 2), o = (t += .2 * (c(r, a, 5) - .5)) > .28 ? e.pebL : t < -.28 ? e.pebD : e.peb; return o = u(o, e.dirt, .4), n < .05 ? o = e.pebLine : n > .95 && (o = e.pebH), o; }
    var U = 8;
    function T(a, t, e, n) { var o, i, f, l, s = r.Palette.WORLD.water, g = v(s.base), d = v(s.d1), M = v(s.d2), w = v(s.d3), m = [236, 250, 255], y = e, b = n, p = 0, k = 0, D = []; for (o = 0; o < a.length; o += 4)
        if ((f = (i = a[o]) % e) < y && (y = f), f > p && (p = f), (l = i / e | 0) < b && (b = l), l > k && (k = l), 1 === a[o + 1] && l + 1 < n && !t[i + e])
            for (var A = 1; A <= 7 && l + A < n && !t[i + A * e]; A++)
                D.push(i + A * e, A), l + A > k && (k = l + A); for (var x = p - y + 1, L = k - b + 1, H = [], I = 0; I < U; I++) {
        var T = r.Utils.canvas(x, L), P = T.ctx.createImageData(x, L), N = P.data;
        for (o = 0; o < a.length; o += 4) {
            var C;
            if (f = (i = a[o]) % e, 1 === a[o + 1]) {
                var j = a[o + 2], O = a[o + 3] || 1, S = c(f, 5, 91), E = j + (32 * c(f, 7, 92) | 0) - 5 * I & 31;
                C = u(M, w, .35 + .4 * S), S < .18 && (C = u(g, M, .5)), E < 4 + (4 * S | 0) ? C = u(C, m, .75) : E > 26 && (C = u(C, g, .35)), j <= 2 ? C = m : j >= O - 3 && (C = u(C, m, .6 + .1 * (j + I & 1))), C = h(C, 1 - j / O * .18 * (1 - S));
            }
            else {
                var R = a[o + 2], W = R + (.45 * f | 0) - 2 * I & 15;
                C = c(f, R, 93) < .5 ? g : u(g, M, .5), W < 2 ? C = u(C, w, .65) : W > 12 && (C = u(C, d, .4)), c(f, R, 94) > .985 && (C = m);
            }
            F(N, x, i % e - y, (i / e | 0) - b, C, 255);
        }
        for (o = 0; o < D.length; o += 2) {
            var _ = D[o + 1], K = D[o], q = Math.round(235 * (1 - (_ - 1) / 7) * (.7 + .3 * c(K + 131 * I, _, 95)));
            F(N, x, K % e - y, (K / e | 0) - b, _ <= 2 ? m : u(m, w, .4), q);
        }
        T.ctx.putImageData(P, 0, 0), H.push(T.canvas);
    } return { x: y, y: b, w: x, h: L, frames: H }; }
    function F(r, a, t, e, n, o) { var i = 4 * (e * a + t); r[i] = n[0], r[i + 1] = n[1], r[i + 2] = n[2], r[i + 3] = o; }
    var P = { data: null, pal: null, sheet: null, layer: null };
    a.layerFor = function (t) { var e = t && t.data; if (!(e && e.terrace && r.Utils && r.Utils.canvas))
        return null; var n = r.Palette && r.Palette.WORLD, o = r.Assets && r.Assets.object ? r.Assets.object(w) : null; if (P.data !== e || P.pal !== n || P.sheet !== o) {
        if (N.layer && N.data === e && N.pal === n && N.sheet === o)
            return P = N, N = { data: null, pal: null, sheet: null, layer: null }, P.layer;
        P.data = e, P.pal = n, P.sheet = o, P.layer = null;
        try {
            P.layer = (a.tho[e.id] || p)(e);
        }
        catch (r) {
            console.error("[PNTT] Không dựng được núi bậc thang cho " + e.id + ":", r);
        }
    } return P.layer; };
    var N = { data: null, pal: null, sheet: null, layer: null };
    a.nuongTruoc = function (t) { if (!(t && t.terrace && r.Utils && r.Utils.canvas))
        return !1; var e = r.Palette && r.Palette.WORLD, n = r.Assets && r.Assets.object ? r.Assets.object(w) : null; if (P.data === t && P.pal === e && P.sheet === n && P.layer)
        return !0; if (N.data === t && N.pal === e && N.sheet === n && N.layer)
        return !0; N = { data: t, pal: e, sheet: n, layer: null }; try {
        N.layer = (a.tho[t.id] || p)(t);
    }
    catch (r) {
        return N = { data: null, pal: null, sheet: null, layer: null }, console.error("[PNTT] Không nướng trước được núi bậc thang cho " + t.id + ":", r), !1;
    } return !0; }, a.isMountain = function (r, a, t) { return !!r.cell[t * r.width + a]; }, a.draw = function (r, a, t, e, n, o) { var i = a.canvas, f = Math.max(0, Math.floor(t)), l = Math.max(0, Math.floor(e)), s = Math.min(i.width, Math.ceil(t + n) + 1), c = Math.min(i.height, Math.ceil(e + o) + 1); if (!(s <= f || c <= l)) {
        r.drawImage(i, f, l, s - f, c - l, f - t | 0, l - e | 0, s - f, c - l);
        var v = a.water;
        if (v && v.x < s && v.x + v.w > f && v.y < c && v.y + v.h > l) {
            var u = Math.floor(Date.now() / 85) % U;
            r.drawImage(v.frames[u], v.x - t | 0, v.y - e | 0);
        }
        a.ve && a.ve(r, t, e, n, o);
    } }, a._bake = p, a.kit = { T: t, seedNoise: i, vnoise: l, fbm: s, hash: c, rgb: v, mix: u, mul: h, palette: g, chamfer: d, boxBlur: M, sheetCells: y, danIcon: b, faceColor: A, backColor: x, topColor: L, rockTopColor: H, screeColor: I, SHEET: w };
}(__ns_ = __ns_ || {});

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #88: Chasm, layerFor, data, layer
// ============================================================================
!function (a) {
    "use strict";
    var r = a.Chasm = {}, t = 32;
    function n(a, r, t) { var n = 374761393 * a + 668265263 * r + 2147483647 * (0 | t) | 0; return n = Math.imul(n ^ n >>> 13, 1274126177), ((n ^= n >>> 16) >>> 0) / 4294967296; }
    function o(a) { var r = parseInt(a.slice(1), 16); return [r >> 16 & 255, r >> 8 & 255, 255 & r]; }
    function i(a, r, t) { return [a[0] + (r[0] - a[0]) * t, a[1] + (r[1] - a[1]) * t, a[2] + (r[2] - a[2]) * t]; }
    function v(a, r) { return [a[0] * r, a[1] * r, a[2] * r]; }
    var e = { hi: o("#7b848f"), lt: o("#646c77"), md: o("#4f5660"), dk: o("#3a4049"), dd: o("#2a2f36"), crev: o("#171b21"), abyss: o("#070a10"), glow: o("#2d7f97"), wood: o("#6b4a2c"), woodL: o("#8a6338"), woodD: o("#3d2a18") };
    function c(a, r, t) { for (var o = 0, c = 0, f = 0; o < 10 && !(c + (f = 9 + (5 * n(o, 3, 1) | 0)) > r); o++)
        c += f; var d = r - c, l = 40 * n(o, 7, 2) | 0, h = 12 + (12 * n(o, 5, 3) | 0), u = Math.floor((a + l) / h), s = a + l - u * h, w = n(131 * o + 7, u, 4), m = w < .22 ? e.dk : w < .6 ? e.md : w < .9 ? e.lt : e.hi, M = m; 0 === d ? M = e.crev : 1 === d ? M = i(m, e.hi, .45) : d >= f - 2 && (M = i(m, e.dd, .55)), 0 === s ? M = e.crev : 1 === s && d > 0 ? M = i(M, e.hi, .3) : s === h - 1 && d > 0 && (M = i(M, e.dd, .6)), (s <= 1 || s >= h - 2) && (d <= 1 || d >= f - 2) && (M = e.crev), n(a, r, 5) < .05 && (M = i(M, e.dd, .6)), r <= 1 ? M = v(M, .55) : 2 === r && (M = v(M, .75)); var g = r / t; if (g > .35) {
        var y = Math.min(1, (g - .35) / .65);
        M = i(M, i(e.abyss, e.glow, .12 * (1 - y)), y * y * .95 + .05 * y);
    } return v(M, 1 + .06 * (n(a, r, 6) - .5)); }
    function f(r) { var n = r.chasm, o = r.width, i = r.height, v = o * t, f = i * t, d = n.vuc || "#", l = n.cau || "=", h = n.wall || 56; function u(a, t) { return a < 0 || t < 0 || a >= o || t >= i ? "" : (r.ground[t] || "").charAt(a); } var s = new Uint8ClampedArray(v * f * 4); function w(a, r, t) { var n = 4 * a; s[n] = r[0], s[n + 1] = r[1], s[n + 2] = r[2], s[n + 3] = null == t ? 255 : t; } function m(a, r) { var t = 4 * a; if (0 === s[t + 3])
        s[t] = 4, s[t + 1] = 6, s[t + 2] = 10, s[t + 3] = Math.round(255 * r);
    else {
        var n = 1 - r;
        s[t] *= n, s[t + 1] *= n, s[t + 2] *= n;
    } } for (var M = new Uint8Array(v * f), g = 0; g < o; g++)
        for (var y = 1; y < i; y++)
            if (u(g, y) === d) {
                var b = u(g, y - 1);
                if (b !== d) {
                    for (var T = y * t, U = 0, x = y; x < i && u(g, x) === d; x++)
                        U += t;
                    for (var D = g * t; D < g * t + t; D++) {
                        var I = Math.round(1.2 * Math.sin(.29 * D) + 1.3 * Math.sin(.11 * D + 1.3));
                        if (b !== l) {
                            for (var k = Math.min(U, h + I), p = 0; p < k; p++) {
                                var A = (T + p) * v + D;
                                w(A, c(D, p + 1, h)), M[A] = 1;
                            }
                            for (var N = k; N < Math.min(U, k + 10); N++)
                                m((T + N) * v + D, .4 * (1 - (N - k) / 10));
                        }
                        else {
                            for (var P = 0; P < 5 && P < U; P++)
                                w((T + P) * v + D, 0 === P ? e.woodL : P < 3 ? e.wood : e.woodD);
                            for (var C = 5; C < 18 && C < U; C++)
                                m((T + C) * v + D, .55 * (1 - (C - 5) / 13));
                        }
                    }
                }
            } for (var L = 0; L < f; L++)
        for (var F = 0; F < v; F++) {
            var K = L * v + F;
            if (M[K]) {
                var _ = F > 0 && M[K - 1], j = F < v - 1 && M[K + 1];
                if (_ && j) {
                    if (F > 1 && !M[K - 2] || F < v - 2 && !M[K + 2]) {
                        var q = 4 * K;
                        s[q] *= .72, s[q + 1] *= .72, s[q + 2] *= .72;
                    }
                }
                else {
                    var z = 4 * K;
                    s[z] *= .45, s[z + 1] *= .45, s[z + 2] *= .45;
                }
            }
        } var B = a.Utils.canvas(v, f), E = B.ctx.createImageData(v, f); return E.data.set(s), B.ctx.putImageData(E, 0, 0), { canvas: B.canvas }; }
    var d = { data: null, layer: null };
    r.layerFor = function (r) { var t = r && r.data; if (!(t && t.chasm && a.Utils && a.Utils.canvas))
        return null; if (d.data !== t) {
        d.data = t, d.layer = null;
        try {
            d.layer = f(t);
        }
        catch (a) {
            console.error("[PNTT] Không dựng được vách vực cho " + t.id + ":", a);
        }
    } return d.layer; }, r.draw = function (a, r, t, n, o, i) { var v = r.canvas, e = Math.max(0, Math.floor(t)), c = Math.max(0, Math.floor(n)), f = Math.min(v.width, Math.ceil(t + o) + 1), d = Math.min(v.height, Math.ceil(n + i) + 1); f <= e || d <= c || a.drawImage(v, e, c, f - e, d - c, e - t | 0, c - n | 0, f - e, d - c); }, r._bake = f;
}(__ns_ = __ns_ || {});

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #89: ObjectArt, fitExternal, sourceCrop, campfire_6
// ============================================================================
!function (a) {
    "use strict";
    var e = a.Pixel, r = a.Utils, l = a.ObjectArt = { cache: {}, defs: {} }, n = null;
    function t(a, r, l, n) { for (var t = [], i = 0; i < n.length; i++)
        t.push([{ sx: l[0], sy: l[1], sw: l[2], sh: l[3], dx: -13, dy: -11 }, { sx: n[i][0], sy: n[i][1], sw: n[i][2], sh: n[i][3], dx: n[i][4], dy: n[i][5] }]); return { w: 26, h: a, ax: 13, ay: r, variants: 3, animated: !0, fps: 6.5, sourceFrames: t, draw: function (a, l, n) { var t = r - 2; e.line(a, 4, t, 21, t + 6, "#5a321d"), e.line(a, 21, t, 4, t + 6, "#744326"), e.ellipse(a, 13 + (1 === n ? 1 : 0), r - 13, 7, 13, "#e84312", "#7f1d0b"), e.ellipse(a, 13 + (2 === n ? -1 : 0), r - 10, 4, 9, "#ffb20d", null), e.ellipse(a, 13, r - 7, 2, 5, "#fff06a", null); } }; }
    function i(a, r, l, t, i) { return { w: a, h: r, ax: l, ay: t, variants: 1, draw: function (d) { "tree" === i ? (e.blk(d, l - 3, t - Math.round(.55 * r), 6, Math.round(.55 * r), n.bark.base, n.bark.line), e.ellipse(d, l, Math.round(.3 * r), Math.max(7, l - 2), Math.max(6, Math.round(.24 * r)), n.pine.base, n.pine.line)) : "well" === i ? (e.blk(d, 3, t - 15, a - 6, 14, n.stone.base, n.stone.line), e.blk(d, 8, 4, 3, t - 18, n.wood.base, n.wood.line), e.blk(d, a - 11, 4, 3, t - 18, n.wood.base, n.wood.line), e.blk(d, 5, 3, a - 10, 3, n.wood.base, n.wood.line)) : "plant" === i ? e.ellipse(d, l, t - 6, Math.max(6, l - 2), 6, n.grass.d3, n.grass.d1) : "log" === i ? e.blk(d, 1, t - 6, a - 2, 6, n.bark.base, n.bark.line) : e.ellipse(d, l, t - Math.max(3, r / 3), Math.max(5, l - 1), Math.max(3, Math.round(r / 3)), n.stone.base, n.stone.line); } }; }
    function d(a, e, r) { for (var l = [], n = 0; n < r; n++)
        l.push([{ sx: n * a, sy: 0, sw: a, sh: e, dx: -Math.round(a / 2), dy: -e }]); return l; }
    function s(a, e, r) { var l = i(a, e, Math.round(a / 2), e, "tree"); return l.fitExternal = !0, l.sourceCrop = r, l; }
    function o(a, e, r) { var l = i(a, e, Math.round(a / 2), e, "plant"); return l.fitExternal = !0, l.sourceCrop = r, l; }
    function f(a, r, l, t) { return { w: a, h: r, ax: Math.round(a / 2), ay: r, variants: 1, fitExternal: !0, sourceCrop: l, draw: function (l) { var i = n.wood; t ? (e.blk(l, 4, 0, 4, r, i.base, i.line), e.blk(l, a - 8, 0, 4, r, i.d1, i.line), e.blk(l, 4, 4, a - 8, 3, i.d2, i.line), e.blk(l, 4, r - 8, a - 8, 3, i.base, i.line)) : (e.blk(l, 2, 0, 4, r, i.base, i.line), e.blk(l, a - 6, 0, 4, r, i.d1, i.line), e.blk(l, 2, 4, a - 4, 3, i.d2, i.line), e.blk(l, 2, r - 6, a - 4, 3, i.base, i.line)); } }; }
    l.defs.campfire_6 = t(44, 30, [46, 0, 26, 25], [[31, 0, 15, 28, -7, -28], [16, 0, 15, 29, -7, -29], [0, 0, 16, 30, -8, -29]]), l.defs.campfire_7 = t(48, 33, [54, 0, 26, 25], [[0, 0, 18, 35, -9, -33], [18, 0, 18, 35, -10, -33], [36, 0, 18, 33, -9, -31]]), l.defs.campfire_8 = t(57, 43, [22, 44, 26, 25], [[0, 0, 22, 44, -9, -43], [22, 0, 23, 44, -11, -43], [0, 44, 22, 41, -10, -40]]), l.defs.village_well = i(48, 47, 24, 47, "well"), l.defs.tan_vien_lantern_banner = { w: 46, h: 64, ax: 23, ay: 62, variants: 1, fitExternal: !0, draw: function (a) { var r = n.wood; e.blk(a, 19, 7, 5, 53, r.base, r.line), e.blk(a, 3, 10, 39, 5, r.base, r.line), e.blk(a, 33, 14, 5, 16, r.d1, r.line), e.r(a, 27, 18, 9, 26, "#a5352c"), e.ellipse(a, 37, 25, 5, 7, "#ffcf6a", "#6b4025"); } }, l.defs.tan_vien_stele = { w: 52, h: 56, ax: 26, ay: 56, variants: 1, fitExternal: !0, draw: function (a) { var r = n.stone; e.blk(a, 7, 39, 38, 11, r.d1, r.line), e.blk(a, 16, 9, 21, 33, r.base, r.line), e.ellipse(a, 26, 10, 11, 7, r.base, r.line), e.r(a, 25, 18, 3, 15, r.d2); } }, l.defs.tan_vien_scarecrow = { w: 44, h: 60, ax: 22, ay: 58, variants: 1, fitExternal: !0, draw: function (a) { var r = n.wood; e.blk(a, 20, 11, 4, 47, r.base, r.line), e.blk(a, 5, 14, 34, 4, r.base, r.line), e.blk(a, 10, 17, 24, 18, "#6b7f81", "#263b42"), e.r(a, 13, 9, 18, 8, "#c59d4d"); } }, l.defs.tan_vien_log_pile = { w: 58, h: 48, ax: 29, ay: 46, variants: 1, fitExternal: !0, draw: function (a) { var r = n.wood; e.ellipse(a, 29, 39, 26, 7, r.d1, r.line), e.blk(a, 7, 19, 43, 19, r.base, r.line), e.ellipse(a, 12, 28, 7, 8, r.d2, r.line), e.ellipse(a, 46, 27, 7, 8, r.d2, r.line), e.line(a, 14, 21, 47, 21, r.d2); } }, l.defs.tan_vien_blue_banner = { w: 36, h: 64, ax: 18, ay: 62, variants: 1, fitExternal: !0, draw: function (a) { var r = n.wood; e.blk(a, 7, 5, 4, 56, r.base, r.line), e.blk(a, 7, 8, 24, 4, r.base, r.line), e.r(a, 10, 12, 20, 42, "#315d8f"), e.r(a, 16, 25, 8, 17, "#d7ecf6"); } }, l.defs.tan_vien_fence_lamp = { w: 62, h: 50, ax: 31, ay: 48, variants: 1, fitExternal: !0, draw: function (a) { var r = n.wood; e.blk(a, 5, 13, 5, 34, r.base, r.line), e.blk(a, 48, 10, 5, 37, r.d1, r.line), e.blk(a, 6, 22, 46, 4, r.d2, r.line), e.blk(a, 6, 34, 46, 4, r.base, r.line), e.ellipse(a, 50, 14, 6, 8, "#ffd46a", "#6b4025"); } }, l.defs.tan_vien_flower_bush = { w: 56, h: 54, ax: 28, ay: 52, variants: 1, fitExternal: !0, draw: function (a) { var r = n.grass; e.ellipse(a, 28, 37, 24, 14, r.d1, r.line), e.ellipse(a, 16, 31, 10, 11, r.base, r.line), e.ellipse(a, 39, 31, 11, 12, r.base, r.line), e.dot(a, 16, 25, "#fff7e5"), e.dot(a, 16, 25, "#d9943b"), e.dot(a, 35, 23, "#fff7e5"), e.dot(a, 35, 23, "#d9943b"), e.dot(a, 44, 34, "#fff7e5"), e.dot(a, 44, 34, "#d9943b"); } }, l.defs.foothill_rock_small_grey = i(26, 15, 13, 15, "rock"), l.defs.foothill_rock_grey = i(32, 29, 16, 29, "rock"), l.defs.fallen_log = i(25, 10, 13, 10, "log"), l.defs.foothill_rock_gold = i(31, 23, 16, 23, "rock"), l.defs.foothill_stone_gold_flat = i(15, 7, 8, 7, "rock"), l.defs.ground_plant = i(28, 17, 14, 17, "plant"), l.defs.ground_shrub = i(26, 19, 13, 19, "plant"), l.defs.foothill_stone_gold = i(15, 13, 8, 13, "rock"), l.defs.mountain_moss = { w: 28, h: 22, ax: 14, ay: 22, variants: 3, noExternal: !0, draw: function (a, r, l) { var t = n.grass, i = n.cliff, d = 0 === l ? 12 : 1 === l ? 16 : 10, s = 1 === l ? 2 : 0; e.ellipse(a, d, 18, 9 + l, 3, t.d1, null), e.r(a, d - 7, 17, 3, 2, t.base), e.r(a, d + 5, 18, 4, 1, t.d2), e.dot(a, d - 3, 15, t.d3), e.dot(a, d + 3, 16, t.d2), e.line(a, d - 5, 13, d - 6, 19, t.d1), e.line(a, d - 1, 12, d - 1 - s, 20, t.base), e.line(a, d + 3, 13, d + 4, 18, t.d2), 1 !== l && e.line(a, d + 7, 15, d + 8, 20, t.d1), e.r(a, d - 8, 20, 4, 1, i.d2), r() > .35 && e.dot(a, d + 8, 16, i.d3); } }, l.defs.mountain_fern = { w: 26, h: 24, ax: 13, ay: 24, variants: 3, noExternal: !0, draw: function (a, r, l) { var t = n.grass, i = 0 === l ? 12 : 1 === l ? 14 : 10, d = 0 === l ? -2 : 2 === l ? 2 : 0, s = t.d1; e.r(a, i, 16, 1, 8, s), e.line(a, i, 19, i - 7 + d, 12, t.base), e.line(a, i, 21, i + 7 + d, 13, t.d2), e.line(a, i, 17, i - 4 + d, 9, t.d2), e.line(a, i, 18, i + 4 + d, 8, t.d3), e.r(a, i - 7 + d, 11, 3, 1, t.d1), e.r(a, i + 5 + d, 12, 3, 1, t.base), e.r(a, i - 4 + d, 8, 2, 1, t.d1), e.r(a, i + 3 + d, 7, 2, 1, t.d2), e.ellipse(a, i, 23, 7, 2, t.line, null), r() > .4 && e.dot(a, i - 8, 18, t.d3); } }, l.defs.bamboo_wanted_board = { w: 112, h: 112, ax: 56, ay: 112, variants: 1, fitExternal: !0, draw: function (a) { var l = r.canvas(96, 96), n = l.ctx, t = "#2a1a12", i = "#8b4e2c"; e.ellipse(n, 48, 92, 35, 5, "#1b1714", null), e.blk(n, 15, 10, 66, 68, i, t), e.blk(n, 20, 15, 56, 55, "#d9b77a", t), e.blk(n, 25, 20, 46, 39, "#b98c59", "#5b3422"), e.r(n, 30, 25, 36, 2, "#f0d89d"), e.r(n, 30, 62, 36, 2, "#7b4b2e"), e.blk(n, 22, 76, 10, 18, i, t), e.blk(n, 64, 76, 10, 18, i, t), e.r(n, 17, 8, 62, 3, "#c17a43"), a.imageSmoothingEnabled = !1, a.drawImage(l.canvas, 0, 0, 96, 96, 0, 0, 112, 112); } }, l.defs.kpah_reed = i(34, 91, 17, 91, "plant"), l.defs.kpah_lakeside_rest = i(83, 45, 42, 45, "log"), l.defs.forest_tree_round = s(60, 64, [148, 118, 960, 966]), l.defs.forest_tree_lean = s(64, 68, [120, 90, 1082, 1086]), l.defs.forest_tree_tall = s(44, 92, [212, 74, 612, 1378]), l.defs.forest_tree_windswept_fork = s(66, 70, [144, 91, 1024, 1059]), l.defs.forest_tree_ancient_wide = s(72, 68, [62, 99, 1126, 1045]), l.defs.bich_ngoc_co_moc_tang = s(64, 85, [208, 109, 840, 1115]), l.defs.bich_ngoc_co_moc_cao = s(66, 90, [184, 39, 871, 1188]), l.defs.huyet_moc = s(92, 92, [0, 0, 341, 317]), l.defs.cay_la_do = s(78, 78, [0, 0, 429, 310]), l.defs.quang_huyet_tinh = s(72, 68, [0, 0, 393, 273]), l.defs.linh_duoc_do = s(76, 76, [0, 0, 349, 328]), l.defs.huyet_lien = s(78, 64, [0, 0, 322, 279]), l.defs.day_gai_do = s(78, 70, [0, 0, 275, 253]), l.defs.nam_phat_sang = s(74, 78, [0, 0, 283, 340]), l.defs.ho_huyet_ngoc = s(92, 76, [0, 0, 463, 350]), l.defs.da_te_co_dai = s(70, 76, [0, 0, 338, 350]), l.defs.forest_bush_dense = o(30, 24, [276, 242, 824, 648]), l.defs.forest_bush_spread = o(32, 25, [134, 178, 1016, 780]), l.defs.forest_bush_cardamom = o(30, 25, [226, 200, 860, 712]), l.defs.fence_horizontal = f(32, 16, [128, 240, 1279, 553], !1), l.defs.fence_vertical = f(16, 32, [406, 106, 403, 925], !0);
    var h = i(42, 46, 21, 46, "plant");
    function b(a) { var e = n.pine, l = n.thatch; return 1 === a ? { line: r.mix(e.line, e.dark, .35), dark: r.mix(e.base, l.d1, .15), base: r.mix(e.light, l.d2, .25), light: r.mix(e.hi, l.d2, .42), hi: r.mix(e.hi, l.d3, .55) } : { line: e.line, dark: e.dark, base: e.base, light: e.light, hi: e.hi }; }
    function c(a, r, l, n) { var t, i; for (t = 0; t < l.length; t++)
        i = l[t], e.ellipse(a, i[0], i[1], i[2] + 1, i[3] + 1, n.line, null); for (t = 0; t < l.length; t++)
        i = l[t], e.ellipse(a, i[0], i[1], i[2], i[3], n.dark, null); for (t = 0; t < l.length; t++)
        i = l[t], e.ellipse(a, i[0] - 1, i[1] - 2, Math.max(2, i[2] - 3), Math.max(1, i[3] - 2), n.base, null); for (t = 0; t < l.length; t++)
        0 !== (i = l[t])[4] && e.ellipse(a, i[0] - 3, i[1] - 4, Math.max(2, i[2] - 8), Math.max(1, i[3] - 5), n.light, null); var d = 0; for (t = 0; t < l.length; t++)
        d = Math.max(d, l[t][1] + l[t][3]); for (t = 0; t < l.length; t++)
        (i = l[t])[1] + i[3] < d - 5 || e.ellipse(a, i[0] + 1, i[1] + Math.round(.62 * i[3]), Math.max(2, i[2] - 3), Math.max(1, Math.round(.34 * i[3])), n.dark, null); for (t = 0; t < l.length; t++) {
        i = l[t];
        for (var s = 0; s < 14; s++) {
            var o = 6.283 * r(), f = .88 + .22 * r(), h = Math.round(i[0] + Math.cos(o) * i[2] * f) - 1, b = Math.round(i[1] + Math.sin(o) * i[3] * f) - 1;
            e.r(a, h, b, 2, 2, Math.sin(o) < -.35 ? n.base : n.dark);
        }
        if (0 !== i[4])
            for (s = 0; s < 4; s++)
                e.dot(a, i[0] - i[2] + (r() * i[2] | 0), i[1] - i[3] + (r() * i[3] * .7 | 0), n.hi);
    } }
    function u(a, r, l, t, i, d, s, o) { var f, h, b = n.bark; for (f = t - 1; f >= d; f--) {
        var c = (t - f) / (t - d), u = c < .2 ? Math.round(14 * (.2 - c)) : 0, v = Math.max(2, Math.round(s + (o - s) * c) + u), p = Math.round(l + (i - l) * c * c);
        e.r(a, p - (v >> 1), f, v, 1, b.base), e.r(a, p - (v >> 1), f, 1, 1, b.line), e.r(a, p + (v >> 1) - 1, f, 1, 1, b.shade), e.r(a, p - (v >> 1) + 1, f, 1, 1, b.hi);
    } for (h = 0; h < 4; h++) {
        var x = d + (r() * (t - d - 6) | 0), w = (t - x) / (t - d), _ = Math.round(l + (i - l) * w * w);
        e.r(a, _ + (r() > .5 ? 1 : -1), x, 1, 3 + (4 * r() | 0), b.shade);
    } }
    function v(a, r, l, t, i) { var d, s = n.grass; for (e.ellipse(a, l, t - 3, i, 3, s.d1, null), e.ellipse(a, l - 2, t - 4, Math.max(3, i - 4), 2, s.base, null), d = 0; d < i; d++) {
        var o = l - i + (r() * i * 2 | 0), f = 2 + (4 * r() | 0);
        e.r(a, o, t - 4 - f, 1, f, r() > .5 ? s.d3 : s.d2);
    } }
    function p(a, e) { for (var r = 0; r < e.length; r++)
        a.clearRect(e[r][0], e[r][1], e[r][2], e[r][3]); }
    function x(a, r, l, n, t, i) { var d, s; for (d = 0; d < t; d++)
        s = Math.max(1, Math.round(n * (d + 1) / t)), e.r(a, r - s, l + d, 2 * s, 1, d < .45 * t ? i.base : i.dark), s > 3 && e.r(a, r - s + 1, l + d, Math.max(1, s - 3), 1, i.light); for (d = -n; d <= n; d += 2)
        e.r(a, r + d, l + t, 1, Math.abs(d) % 3 == 0 ? 2 : 1, i.dark); }
    function w(a, r, l, n, t, i) { for (var d = Math.max(6, Math.round(Math.max(Math.abs(n), Math.abs(t)))), s = 0; s <= d; s++) {
        var o = s / d, f = Math.round(r + n * o), h = Math.round(l + t * o + o * o * 14), b = Math.round(6 * Math.sin(o * Math.PI)) + 1;
        e.r(a, f - b, h, 2 * b, 1, o < .5 ? i.base : i.dark), e.r(a, f - b, h, Math.max(1, b), 1, i.light), s % 3 == 0 && (e.r(a, f - b - 1, h, 1, 2, i.dark), e.r(a, f + b, h, 1, 2, i.dark)), e.dot(a, f, h, i.line);
    } }
    h.variants = 9, h.sourceFrames = [[{ sx: 0, sy: 0, sw: 42, sh: 42, dx: -21, dy: -42 }], [{ sx: 41, sy: 0, sw: 42, sh: 42, dx: -21, dy: -42 }], [{ sx: 82, sy: 0, sw: 42, sh: 42, dx: -21, dy: -42 }], [{ sx: 0, sy: 42, sw: 42, sh: 44, dx: -21, dy: -44 }], [{ sx: 41, sy: 42, sw: 42, sh: 44, dx: -21, dy: -44 }], [{ sx: 82, sy: 42, sw: 42, sh: 44, dx: -21, dy: -44 }], [{ sx: 0, sy: 84, sw: 42, sh: 46, dx: -21, dy: -46 }], [{ sx: 41, sy: 84, sw: 42, sh: 46, dx: -21, dy: -46 }], [{ sx: 82, sy: 84, sw: 42, sh: 46, dx: -21, dy: -46 }]], l.defs.garden_crop_cluster = h, l.defs.cave_wall = { w: 54, h: 78, ax: 27, ay: 78, variants: 3, noExternal: !0, draw: function (a, r, l) { var n = "#111d25", t = "#1d333c", i = 1 === l ? -3 : 2 === l ? 3 : 0; e.ellipse(a, 27, 72, 24, 6, "#1a2227", n), e.polygon(a, [[10 + i, 68], [13 + i, 26], [17 + i, 16], [22 + i, 6], [29 + i, 4], [37 + i, 12], [42 + i, 28], [43 + i, 68]], t, n), e.polygon(a, [[17 + i, 64], [18 + i, 28], [23 + i, 12], [29 + i, 7], [34 + i, 17], [36 + i, 64]], "#2e5058", null), e.polygon(a, [[22 + i, 58], [23 + i, 24], [28 + i, 10], [31 + i, 19], [31 + i, 58]], "#466e70", null), e.r(a, 22 + i, 14, 3, 37, "#6c8580"), e.r(a, 26 + i, 10, 3, 43, "#8b8f7d"), e.r(a, 29 + i, 8, 2, 38, "#c6b789"), e.r(a, 32 + i, 15, 2, 28, "#d7c793"); for (var d = 0; d < 8; d++) {
            var s = 17 + (46 * r() | 0), o = 10 + i + (31 * r() | 0);
            e.r(a, o, s, 5 + (8 * r() | 0), 2, r() > .5 ? t : "#3b646a"), e.r(a, o + 1, s, 3, 1, "#718984");
        } } }, l.defs.cave_entrance = { w: 96, h: 94, ax: 48, ay: 94, variants: 1, fitExternal: !0, draw: function (a) { e.ellipse(a, 38, 75, 31, 7, "#15141d", null), e.ellipse(a, 38, 48, 31, 35, "#203b42", "#10191e"), e.ellipse(a, 38, 53, 23, 30, "#0e1018", "#17272b"), e.blk(a, 7, 50, 12, 27, "#315761", "#17272b"), e.blk(a, 57, 46, 12, 31, "#315761", "#17272b"), e.blk(a, 18, 18, 13, 23, "#3d6368", "#17272b"), e.blk(a, 45, 14, 14, 27, "#3d6368", "#17272b"), e.blk(a, 29, 7, 18, 18, "#4c6e70", "#17272b"), e.r(a, 22, 25, 5, 2, "#8f8067"), e.r(a, 48, 20, 5, 2, "#b39a70"), e.r(a, 12, 57, 4, 2, "#6e7d73"), e.r(a, 61, 52, 4, 2, "#6e7d73"); } }, l.defs.cave_pillar = { w: 48, h: 72, ax: 24, ay: 72, variants: 1, fitExternal: !0, draw: function (a) { var r = "#18202a", l = "#34434a", n = "#d4a63d"; e.ellipse(a, 24, 69, 20, 4, "#171a20", null), e.blk(a, 8, 54, 32, 13, l, r), e.blk(a, 14, 11, 20, 45, "#626c6d", r), e.r(a, 18, 15, 5, 37, "#c4b99b"), e.r(a, 25, 12, 4, 40, "#8b8c83"), e.r(a, 14, 8, 20, 5, l), e.r(a, 17, 7, 14, 2, n), e.taper(a, 24, 2, 8, 15, 7, l, r), e.r(a, 22, 2, 4, 4, n); } }, l.defs.karst_pillar = { w: 58, h: 110, ax: 29, ay: 108, variants: 4, noExternal: !0, draw: function (a, r, l) { var n = 1.2 * (l - 1.5); e.ellipse(a, 29, 104, 23, 5, "#252b2c", null), e.polygon(a, [[9 + n, 101], [7 + n, 82], [12 + n, 64], [10 + n, 45], [15 + n, 28], [19 + n, 13], [29 + n, 4], [36 + n, 12], [45 + n, 24], [48 + n, 45], [44 + n, 65], [50 + n, 84], [48 + n, 101]], "#66655d", "#41433f"), e.polygon(a, [[10 + n, 99], [9 + n, 79], [15 + n, 62], [13 + n, 44], [18 + n, 27], [21 + n, 14], [29 + n, 7], [32 + n, 28], [30 + n, 51], [34 + n, 75], [31 + n, 100]], "#c6bca6", null), e.polygon(a, [[32 + n, 28], [36 + n, 14], [44 + n, 26], [47 + n, 46], [42 + n, 67], [48 + n, 86], [46 + n, 100], [31 + n, 100], [34 + n, 75], [30 + n, 51]], "#858378", null), e.polygon(a, [[18 + n, 28], [22 + n, 14], [29 + n, 7], [35 + n, 15], [31 + n, 23], [26 + n, 21]], "#e0d5bd", null), e.r(a, 14 + n, 43, 3, 21, "#d0c5af"), e.r(a, 18 + n, 32, 2, 9, "#e2d7c1"), e.r(a, 34 + n, 39, 4, 2, "#77766c"), e.r(a, 36 + n, 57, 5, 2, "#5d5d56"), e.line(a, 29 + n, 27, 25 + n, 42, "#686960"), e.line(a, 25 + n, 42, 28 + n, 52, "#686960"), e.line(a, 39 + n, 70, 35 + n, 82, "#595b56"); for (var t = 0; t < 7; t++) {
            var i = 13 + (31 * r() | 0), d = 36 + (58 * r() | 0);
            e.r(a, i, d, 2 + (3 * r() | 0), 1, r() > .5 ? "#d5ccb7" : "#5f625c");
        } } }, l.defs.cave_crystal = { w: 34, h: 32, ax: 17, ay: 32, variants: 3, noExternal: !0, draw: function (a, r, l) { var n = l - 1; e.ellipse(a, 17, 29, 15, 4, "#18232b", null), e.ellipse(a, 17, 20, 15, 10, "rgba(74,177,206,0.10)", null), e.blk(a, 5, 18, 8, 11, "#397aa2", "#17384d"), e.blk(a, 13 + n, 7, 8, 22, "#4b9bd0", "#17384d"), e.blk(a, 22, 14, 7, 15, "#2f75aa", "#17384d"), e.r(a, 15 + n, 9, 2, 16, "#9de7ff"), e.r(a, 7, 19, 2, 7, "#70c9ed"), e.r(a, 24, 16, 1, 9, "#79ccf2"), e.dot(a, 10, 12, "#d9f7ff"), r() > .4 && e.dot(a, 29, 9, "#86dcff"); } }, l.defs.cave_ore = { w: 38, h: 23, ax: 19, ay: 23, variants: 3, noExternal: !0, draw: function (a, r, l) { e.ellipse(a, 19, 19, 17, 6, "#30292b", "#1b1a20"), e.ellipse(a, 12, 15, 8, 6, "#756446", "#302820"), e.ellipse(a, 24, 14, 10, 7, "#907748", "#302820"), e.ellipse(a, 29, 17, 6, 4, "#6c5b3d", "#302820"), e.r(a, 8, 12, 5, 2, "#d9c372"), e.r(a, 21, 10, 7, 2, 2 === l ? "#ead78c" : "#c7aa5c"), e.dot(a, 28, 13, "#fff0ad"), r() > .5 && e.dot(a, 15, 17, "#dbc77c"); } }, l.defs.cave_rock = { w: 30, h: 22, ax: 15, ay: 22, variants: 3, noExternal: !0, draw: function (a, r, l) { e.ellipse(a, 15, 18, 13, 6, "#23373d", "#132229"), e.blk(a, 5 + l, 10, 18, 8, "#3c5b5d", "#172b31"), e.r(a, 8 + l, 10, 11, 2, "#70847a"), e.r(a, 10, 17, 10, 2, "#23353b"), e.line(a, 13 + l, 12, 10 + l, 16, "#2a4144"), r() > .45 && e.r(a, 20, 13, 4, 1, "#a19274"); } }, l.defs.cave_bones = { w: 30, h: 14, ax: 15, ay: 14, variants: 3, noExternal: !0, draw: function (a, r, l) { var n = "#c8b995", t = "#5b5142"; e.line(a, 4, 11, 24, 4 + l, t), e.line(a, 4, 10, 24, 3 + l, n), e.ellipse(a, 4, 10, 2, 2, n, t), e.ellipse(a, 25, 3 + l, 2, 2, n, t), r() > .35 && (e.line(a, 12, 12, 20, 10, n), e.dot(a, 11, 12, "#e0d3af")); } }, l.defs.cave_chest = { w: 42, h: 34, ax: 21, ay: 34, variants: 2, noExternal: !0, draw: function (a, r, l) { var n = "#24170f"; e.ellipse(a, 21, 31, 18, 5, "#201916", null), e.blk(a, 4, 17, 34, 15, "#7b4928", n), e.r(a, 7, 20, 28, 3, "#b2763c"), e.r(a, 7, 27, 28, 2, "#4c2a1b"), 0 === l ? (e.blk(a, 5, 8, 32, 11, "#925b31", n), e.r(a, 8, 9, 26, 3, "#c38749")) : (e.blk(a, 5, 1, 32, 10, "#6d3d24", n), e.r(a, 8, 3, 26, 2, "#b2763c"), e.r(a, 8, 14, 26, 4, "#f0d27a"), e.dot(a, 12, 12, "#d9fff7"), e.dot(a, 30, 13, "#c9a0e8")), e.blk(a, 18, 18, 7, 9, "#d9b34c", "#5b431b"), e.r(a, 20, 20, 3, 4, "#f2d489"); } }, l.defs.tree_pine = { w: 54, h: 88, ax: 27, ay: 88, variants: 3, draw: function (a, r, l) { var t, i, d, s = n.bark, o = n.pine; for (t = 87; t >= 44; t--) {
            var f = (88 - t) / 44, h = Math.max(4, Math.round(11 - 6 * f)), b = 27 + Math.round(3 * Math.sin(2.2 * f + l));
            e.r(a, b - (h >> 1), t, h, 1, s.base), e.r(a, b - (h >> 1), t, 1, 1, s.line), e.r(a, b + (h >> 1) - 1, t, 1, 1, s.shade), t % 7 == 0 && e.r(a, b - (h >> 1) + 1, t, h - 2, 1, s.shade);
        } e.r(a, 17, 83, 7, 3, s.shade), e.r(a, 30, 83, 7, 3, s.shade), e.r(a, 19, 86, 17, 2, s.line); var c = [[46, 23, 8], [30, 19, 7], [15, 14, 6]]; for (i = 0; i < c.length; i++) {
            var u = c[i][0], v = c[i][1], p = c[i][2], x = 27 + (1 === i ? 2 : 2 === i ? -1 : 0) + (l - 1);
            for (e.ellipse(a, x, u, v, p, o.dark, o.line), e.ellipse(a, x, u - 1, Math.max(2, v - 3), Math.max(1, p - 1), o.base, null), e.ellipse(a, x - 3, u - 3, Math.max(2, v - 8), Math.max(1, p - 3), o.light, null), d = 0; d < 16; d++) {
                var w = x - v + (r() * v * 2 | 0), _ = u - p + (r() * p * 2 | 0);
                e.dot(a, w, _, r() > .5 ? o.hi : o.dark);
            }
        } } }, l.defs.oak_tree = { w: 52, h: 56, ax: 26, ay: 56, variants: 2, draw: function (a, r, l) { var t = b(l); u(a, r, 28, 54, 22, 22, 10, 5), e.line(a, 25, 30, 16, 25, n.bark.shade), e.line(a, 25, 28, 35, 24, n.bark.shade), c(a, r, [[26, 22, 16, 11, 1], [13, 26, 10, 8, 1], [39, 26, 10, 8, 1], [21, 13, 11, 7, 1], [35, 16, 9, 6, 1], [30, 30, 11, 7, 0], [16, 32, 8, 5, 0]], t), v(a, r, 26, 56, 11); } }, l.defs.oak_tree_grand = { w: 76, h: 76, ax: 38, ay: 76, variants: 1, draw: function (a, r) { var l = b(1); u(a, r, 39, 74, 33, 34, 13, 6), e.line(a, 35, 44, 20, 36, n.bark.base), e.line(a, 35, 45, 20, 37, n.bark.shade), e.line(a, 36, 42, 54, 32, n.bark.base), e.line(a, 36, 43, 54, 33, n.bark.shade), e.line(a, 35, 40, 40, 24, n.bark.shade), c(a, r, [[38, 30, 22, 14, 1], [17, 36, 13, 10, 1], [59, 35, 13, 10, 1], [29, 16, 15, 9, 1], [51, 20, 13, 8, 1], [40, 46, 17, 10, 0], [16, 50, 10, 6, 0], [60, 48, 11, 7, 0]], l), p(a, [[35, 37, 3, 4]]), v(a, r, 38, 76, 16); } }, l.defs.co_thu_linh_moc = { w: 148, h: 172, ax: 74, ay: 172, variants: 1, draw: function (a, l) { var t, i, d = n.bark, s = b(0), o = 168, f = "#7fdcb0", h = "#e8fff4"; function u(a) { return Math.round(70 + 8 * Math.sin(1.5 * a)); } var x = [[-30, 8], [-18, 11], [-7, 13], [9, 13], [20, 11], [31, 8]]; for (t = 0; t < x.length; t++)
            e.taper(a, 70 + x[t][0], o - x[t][1] - 3, 5, 14, x[t][1] + 4, d.base, d.line), e.r(a, 70 + x[t][0] - 1, o - x[t][1] - 3, 2, 4, d.shade); for (i = o; i >= 68; i--) {
            var w = (o - i) / 100, _ = w < .22 ? Math.round(92 * (.22 - w)) : 0, k = Math.max(11, Math.round(30 - 17 * w) + _), y = u(w);
            e.r(a, y - (k >> 1), i, k, 1, d.base), e.r(a, y - (k >> 1), i, 2, 1, d.line), e.r(a, y + (k >> 1) - 2, i, 2, 1, d.shade), e.r(a, y - (k >> 1) + 3, i, 2, 1, d.hi);
        } for (t = 0; t < 12; t++) {
            var m = 68 + (88 * l() | 0), g = (o - m) / 100;
            e.r(a, u(g) + (20 * l() | 0) - 10, m, 1, 5 + (11 * l() | 0), d.shade);
        } e.ellipse(a, 78, 120, 6, 9, d.line, null), e.ellipse(a, 78, 119, 4, 7, "#150c05", null); var M = [[66, 110, 20, 68, 7], [75, 106, 124, 66, 7], [66, 90, 34, 49, 5], [74, 88, 110, 46, 5], [71, 79, 67, 35, 5]]; for (t = 0; t < M.length; t++) {
            var E = M[t];
            e.fatLine(a, E[0], E[1], E[2], E[3], E[4], d.base), e.fatLine(a, E[0], E[1] + 2, E[2], E[3] + 2, Math.max(1, E[4] - 3), d.shade), e.fatLine(a, E[0], E[1] - 1, E[2], E[3] - 1, 1, d.hi);
        } var I = [[43, 66], [99, 64], [27, 44]]; for (c(a, l, [[74, 49, 38, 24, 1], [29, 62, 24, 17, 1], [119, 60, 24, 17, 1], [49, 28, 25, 15, 1], [101, 30, 22, 14, 1], [74, 18, 20, 12, 1], [18, 82, 17, 11, 0], [130, 79, 17, 11, 0], [45, 87, 26, 14, 0], [103, 89, 26, 14, 0], [74, 97, 30, 15, 0]], s), p(a, [[I[0][0], I[0][1], 4, 6], [I[1][0], I[1][1], 4, 5], [I[2][0], I[2][1], 3, 4]]), t = 0; t < I.length; t++) {
            var F = I[t][0] + 1, P = I[t][1];
            e.r(a, F, P - 1, 2, 3, r.alpha(h, .55)), e.r(a, F, P - 5, 1, 3, r.alpha(f, .4)), e.dot(a, F, P - 8, r.alpha(f, .26));
        } for (t = 0; t < 26; t++) {
            var A = 10 + (128 * l() | 0), R = 12 + (88 * l() | 0);
            e.dot(a, A, R, l() > .72 ? r.alpha(h, .42 + .3 * l()) : r.alpha(f, .34 + .3 * l()));
        } for (t = 0; t < 7; t++) {
            var S = 156 - (44 * l() | 0), T = (o - S) / 100;
            e.r(a, u(T) + (18 * l() | 0) - 9, S, 1, 3 + (5 * l() | 0), r.alpha(f, .45));
        } v(a, l, 74, 172, 25); } }, l.defs.pine_small = { w: 34, h: 56, ax: 17, ay: 56, variants: 2, draw: function (a, r, l) { var t, i, d = n.bark, s = n.pine; e.blk(a, 15, 30, 5, 25, d.base, d.line), e.r(a, 15, 30, 1, 25, d.shade); var o = [[32, 15, 6], [19, 11, 5]]; for (t = 0; t < o.length; t++) {
            var f = o[t][0], h = o[t][1], b = o[t][2];
            for (e.ellipse(a, 17 + l, f, h, b, s.dark, s.line), e.ellipse(a, 17 + l, f - 1, h - 3, b - 1, s.base, null), e.ellipse(a, 15 + l, f - 2, Math.max(2, h - 7), Math.max(1, b - 3), s.light, null), i = 0; i < 10; i++)
                e.dot(a, 17 + l - h + (r() * h * 2 | 0), f - b + (r() * b * 2 | 0), r() > .5 ? s.hi : s.dark);
        } } }, l.defs.pine_fir = { w: 68, h: 104, ax: 34, ay: 104, variants: 5, draw: function (a, l, t) { var i, d, s = n.bark, o = n.pine, f = t - 2, h = 6 + t % 3, b = { base: o.base, dark: o.dark, light: o.light, line: o.line }, c = { base: r.mix(o.base, s.base, .5), dark: r.mix(o.dark, s.shade, .5), light: r.mix(o.light, s.hi, .45) }; function u(a) { return 34 + Math.round(f * a * a * 3); } for (i = 99; i >= 12; i--) {
            var p = (100 - i) / 88, w = Math.max(3, Math.round(9 - 6 * p)), _ = u(p);
            e.r(a, _ - (w >> 1), i, w, 1, s.base), e.r(a, _ - (w >> 1), i, 1, 1, s.line), e.r(a, _ + (w >> 1) - 1, i, 1, 1, s.shade), i % 9 == 0 && e.r(a, _ - (w >> 1) + 1, i, Math.max(1, w - 2), 1, s.shade);
        } for (e.r(a, 25, 96, 8, 3, s.shade), e.r(a, 36, 96, 8, 3, s.shade), d = 0; d < h; d++) {
            var k = d / (h - 1), y = Math.round(86 - 64 * k), m = Math.round(27 - 20 * k), g = Math.round(9 - 4 * k);
            x(a, u(k) + (d % 2 ? 1 : -1), y, m, g, (d + t) % 4 == 1 ? c : b);
        } e.taper(a, u(1), 10, 1, 9, 10, b.dark, b.line), e.taper(a, u(1) - 1, 12, 1, 5, 7, b.base, null), v(a, l, 34, 104, 12); } }, l.defs.palm_tree = { w: 84, h: 130, ax: 42, ay: 130, variants: 5, shadow: { rx: 11, ry: 4 }, draw: function (a, r, l) { var t, i, d = n.thatch, s = n.pine, o = l % 3 - 1, f = { base: s.light, dark: s.base, light: s.hi, line: s.line }, h = { base: s.base, dark: s.dark, light: s.light, line: s.line }; function b(a) { return 42 + Math.round(o * a * a * 7); } for (t = 127; t >= 42; t--) {
            var c = (128 - t) / 86, u = Math.max(4, Math.round(9 - 4 * c)), v = b(c);
            e.r(a, v - (u >> 1), t, u, 1, d.base), e.r(a, v - (u >> 1), t, 1, 1, d.line), e.r(a, v - (u >> 1) + 1, t, 1, 1, d.d3), e.r(a, v + (u >> 1) - 1, t, 1, 1, d.d1), (128 - t) % 8 == 0 && e.r(a, v - (u >> 1), t, u, 1, d.d1);
        } e.ellipse(a, 42, 128, 10, 3, d.d1, d.line); var p = b(1); for (i = 0; i < 3; i++) {
            var x = p - 8 + 8 * i, _ = 48 + i % 2 * 3;
            e.ellipse(a, x, _, 3, 4, "#3b4a6b", "#1d2438"), e.dot(a, x - 1, _ - 2, "#6b7ea8");
        } var k = [[-34, -6], [-27, -18], [-14, -26], [-3, -30], [10, -28], [22, -20], [31, -8], [26, 2], [-30, 4]]; for (i = 0; i < k.length; i++) {
            var y = k[i], m = .82 + (i + l) % 3 * .12;
            w(a, p, 42, Math.round(y[0] * m), Math.round(y[1] * m), i % 2 ? f : h);
        } e.taper(a, p, 28, 1, 5, 13, f.base, f.line); } };
    var _ = { base: "#e2ded0", hi: "#f6f3e8", shade: "#b3ae9c", line: "#6f6b5d", mark: "#3a382f" };
    function k(a, l, n, t, i, d) { var s, o, f, h = Math.max(2, Math.round(.55 * t)), b = d ? "#2b6038" : "#234f36", c = d ? "#4a8a4e" : "#3d7746", u = d ? "#67ab63" : "#589a58", v = d ? "#8ccf85" : "#7cbf78"; for (e.ellipse(a, l, n + 2, t, h, r.alpha("#0b2a3a", .3), null), e.ellipse(a, l, n, t, h, c, b), e.ellipse(a, l, n - 1, t - 2, Math.max(1, h - 2), u, null), e.ellipse(a, l, n + h - 1, Math.max(1, t - 4), 1, r.alpha(b, .5), null), s = 0; s < 7; s++)
        f = s / 7 * 6.283 + .4, e.line(a, l, n, Math.round(l + Math.cos(f) * (t - 2)), Math.round(n + Math.sin(f) * (h - 1)), r.alpha(v, .45)); e.dot(a, l, n, v); var p = Math.cos(i), x = .55 * Math.sin(i), w = -Math.sin(i), _ = .55 * Math.cos(i); for (s = 0; s <= t; s++) {
        var k = .4 + .14 * s;
        for (o = -k; o <= k; o += .5)
            a.clearRect(Math.round(l + p * s + w * o), Math.round(n + x * s + _ * o), 1, 1);
        e.dot(a, Math.round(l + p * s + w * (k + .8)), Math.round(n + x * s + _ * (k + .8)), b), e.dot(a, Math.round(l + p * s - w * (k + .8)), Math.round(n + x * s - _ * (k + .8)), b);
    } }
    function y(a, r, l, n, t, i, d, s, o) { for (var f = Math.sin(n), h = -Math.cos(n), b = -h, c = f, u = 0; u <= t; u++)
        for (var v = u / t, p = i * Math.sin(Math.min(1, 1.12 * v) * Math.PI) * .5 + .4, x = -p - .8; x <= p + .8; x += .5)
            e.dot(a, Math.round(r + f * u + b * x), Math.round(l + h * u + c * x), Math.abs(x) > p ? o : v > .6 ? s : d); }
    l.defs.birch_tree = { w: 56, h: 96, ax: 28, ay: 96, variants: 10, shadow: { rx: 9, ry: 4 }, draw: function (a, r, l) { var n, t, i = _, d = b(l % 2), s = .8 * (l % 5 - 2), o = 13 + l % 4; function f(a) { return 28 + Math.round(s * a * a * 4); } for (n = 93; n >= 14; n--) {
            var h = (94 - n) / 80, u = Math.max(2, Math.round(6 - 3 * h)), p = f(h);
            e.r(a, p - (u >> 1), n, u, 1, i.base), e.r(a, p - (u >> 1), n, 1, 1, i.line), e.r(a, p - (u >> 1) + 1, n, 1, 1, i.hi), e.r(a, p + (u >> 1) - 1, n, 1, 1, i.shade);
        } for (t = 0; t < 9; t++) {
            var x = 20 + (68 * r() | 0), w = (94 - x) / 80;
            e.r(a, f(w) - 2 + (3 * r() | 0), x, 1 + (2 * r() | 0), 1, i.mark);
        } for (t = 0; t < 4; t++) {
            var k = 24 + 14 * t, y = (94 - k) / 80, m = t % 2 ? 1 : -1;
            e.line(a, f(y), k, f(y) + m * (7 + t), k - 6, i.shade);
        } var g = []; for (t = 0; t < o; t++) {
            var M = t / o, E = 17 - 12 * Math.abs(M - .45);
            g.push([Math.round(f(1 - M) + (2 * r() - 1) * E), Math.round(20 + 54 * M), 4 + (4 * r() | 0), 3 + (3 * r() | 0), r() > .35 ? 1 : 0]);
        } for (c(a, r, g, d), t = 0; t < 3; t++) {
            var I = 26 + 20 * t, F = (94 - I) / 80, P = Math.max(2, Math.round(6 - 3 * F));
            e.r(a, f(F) - (P >> 1), I, P, 7, i.base), e.r(a, f(F) - (P >> 1), I, 1, 7, i.line), e.r(a, f(F) - (P >> 1) + 1, I + 2, 1, 3, i.mark);
        } v(a, r, 28, 96, 8); } }, l.defs.oak_broad = { w: 76, h: 66, ax: 38, ay: 66, variants: 10, draw: function (a, r, l) { var t, i = b(l % 2), d = l % 5 - 2; u(a, r, 38, 64, 34 + d, 30, 15, 7), u(a, r, 40, 58, 52 + d, 34, 9, 4), e.line(a, 36, 40, 22, 32, n.bark.base), e.line(a, 36, 41, 22, 33, n.bark.shade), e.line(a, 44, 40, 58, 34, n.bark.shade); var s = [[38, 22, 20, 12, 1], [16, 28, 13, 9, 1], [60, 27, 13, 9, 1], [26, 15, 13, 8, 1], [50, 16, 12, 8, 1], [40, 34, 16, 9, 0], [18, 38, 10, 6, 0], [58, 37, 11, 6, 0]], o = []; for (t = 0; t < s.length; t++) {
            var f = s[t];
            o.push([f[0] + Math.round(4 * (2 * r() - 1)) + d, f[1] + Math.round(3 * (2 * r() - 1)), f[2] + (3 * r() | 0) - 1, f[3] + (3 * r() | 0) - 1, f[4]]);
        } c(a, r, o, i), p(a, [[34 + d, 30, 3, 5], [50, 26, 2, 4]]), v(a, r, 38, 66, 15); } }, l.defs.bush = { w: 28, h: 24, ax: 14, ay: 24, variants: 3, draw: function (a, r, l) { var t, i = n.pine; for (e.ellipse(a, 14, 15, 13, 8, i.dark, i.line), e.ellipse(a, 13 - l, 13, 10, 6, i.base, null), e.ellipse(a, 11 - l, 11, 6, 4, i.light, null), t = 0; t < 22; t++)
            e.dot(a, 2 + (24 * r() | 0), 6 + (15 * r() | 0), r() > .6 ? i.hi : i.dark); if (2 === l)
            for (t = 0; t < 4; t++)
                e.r(a, 5 + (18 * r() | 0), 9 + (9 * r() | 0), 2, 2, "#a3453b"); } }, l.defs.rock_big = { w: 40, h: 32, ax: 20, ay: 32, variants: 4, sourceFrames: d(40, 32, 4), draw: function (a, r, l) { var t, i = n.stone; for (e.ellipse(a, 20, 26, 17 + l, 6, i.d1, i.line), e.ellipse(a, 20, 19, 15 + l, 10, i.base, i.line), e.ellipse(a, 17, 14, 10, 6, i.d2, null), e.ellipse(a, 15, 12, 6, 4, i.d3, null), e.noise(a, 6, 8, 28, 20, r, [i.d1, i.d2], .09), t = 0; t < 2; t++) {
            var d = 13 + (14 * r() | 0);
            e.line(a, d, 12 + (4 * r() | 0), d + 2 + (3 * r() | 0), 25, i.line);
        } for (t = 0; t < 12; t++)
            e.dot(a, 9 + (22 * r() | 0), 9 + (6 * r() | 0), n.grass.d1); } }, l.defs.rock_small = { w: 18, h: 14, ax: 9, ay: 14, variants: 4, sourceFrames: d(18, 14, 4), draw: function (a, r, l) { var t = n.stone; e.blk(a, 3, 5, 11 + l, 7, t.base, t.line), e.r(a, 4, 5, 7, 2, t.d3), e.r(a, 3, 11, 11 + l, 1, t.d1), e.noise(a, 3, 5, 11 + l, 7, r, [t.d2, t.d1], .12); } }, l.defs.reed = { w: 24, h: 32, ax: 12, ay: 32, variants: 2, draw: function (a, r) { var l, t = n.bamboo, i = n.thatch; for (l = 0; l < 8; l++) {
            var d = 3 + 2 * l + (2 * r() | 0), s = 15 + (13 * r() | 0), o = (l % 2 ? 1 : -1) * (1 + (2 * r() | 0));
            e.line(a, d, 31, d + o, 31 - s, t.base), e.line(a, d + 1, 31, d + o + 1, 31 - s, t.d1), e.r(a, d + o, 31 - s - 4, 2, 5, i.d2), e.r(a, d + o, 31 - s - 4, 1, 2, i.d3);
        } } }, l.defs.stele = { w: 26, h: 48, ax: 13, ay: 48, variants: 1, draw: function (a, l) { var t, i = n.stone; e.blk(a, 2, 39, 22, 7, i.d1, i.line), e.r(a, 2, 39, 22, 2, i.d3), e.blk(a, 6, 8, 14, 32, i.base, i.line), e.ellipse(a, 13, 8, 7, 5, i.base, i.line), e.r(a, 7, 5, 12, 2, i.d3), e.noise(a, 6, 4, 14, 36, l, [i.d1, i.d2], .09); var d = [[".###.", "..#..", "#####", ".#.#."], ["#####", "..#..", ".###.", "#...#"], [".#.#.", "#####", "..#..", ".###."]]; for (t = 0; t < 3; t++)
            e.art(a, 8, 12 + 8 * t, d[t], { "#": i.line }), e.art(a, 8, 13 + 8 * t, d[t], { "#": r.alpha(i.d3, .5) }); for (t = 0; t < 14; t++)
            e.dot(a, 3 + (20 * l() | 0), 34 + (10 * l() | 0), n.grass.d1); } }, l.defs.hut = { w: 100, h: 88, ax: 50, ay: 88, variants: 3, draw: function (r, l, t) { var i, d, s = n.thatch, o = n.bamboo, f = n.wood, h = n.stone, b = 2 === t; if (e.blk(r, 10, 80, 80, 6, h.base, h.line), e.noise(r, 10, 80, 80, 6, l, [h.d1, h.d2], .2), b) {
            for (e.blk(r, 14, 46, 72, 34, h.base, h.line), d = 0; d < 5; d++) {
                var c = d % 2 * 6;
                for (i = 0; c + 12 * i < 72; i++) {
                    var u = 14 + c + 12 * i, v = 46 + 7 * d, p = Math.min(11, 86 - u);
                    p < 3 || e.blk(r, u, v, p, 6, l() < .25 ? h.d3 : h.d2, h.line);
                }
            }
            e.blk(r, 15, 46, 5, 34, f.base, f.line), e.blk(r, 80, 46, 5, 34, f.base, f.line);
        }
        else {
            for (e.blk(r, 14, 46, 72, 34, o.base, o.line), i = 0; i < 12; i++)
                e.r(r, 15 + 6 * i, 46, 1, 34, o.d1);
            e.noise(r, 14, 46, 72, 34, l, [o.d1, o.d2], .07);
        } for (e.blk(r, 40, 54, 20, 26, f.d1, f.line), e.r(r, 41, 55, 18, 25, f.base), i = 0; i < 4; i++)
            e.r(r, 42 + 4 * i, 55, 1, 25, f.d1); for (e.r(r, 56, 66, 2, 2, a.Palette.UI.gold), e.blk(r, 20 + 2 * t, 54, 14, 12, f.d1, f.line), e.r(r, 21 + 2 * t, 55, 12, 10, "#2a2419"), e.r(r, 26 + 2 * t, 55, 1, 10, f.base), e.r(r, 21 + 2 * t, 59, 12, 1, f.base), d = 0; d < 46; d++) {
            var x = d / 45, w = Math.round(26 + 72 * x), _ = Math.round(50 - w / 2), k = d < 3 ? s.d3 : d % 6 < 2 ? s.d1 : s.base;
            e.r(r, _, d, w, 1, k), e.r(r, _, d, 1, 1, s.line), e.r(r, _ + w - 1, d, 1, 1, s.line);
        } for (e.blk(r, 36, 0, 28, 4, s.d3, s.line), i = 0; i < 26; i++) {
            var y = 3 + (94 * l() | 0);
            e.r(r, y, 45, 1, 2 + (3 * l() | 0), s.d1);
        } } }, l.defs.fence = { w: 32, h: 30, ax: 16, ay: 30, variants: 1, draw: function (a) { var r = n.bamboo; e.blk(a, 3, 6, 4, 23, r.base, r.line), e.blk(a, 25, 6, 4, 23, r.base, r.line), e.r(a, 3, 13, 4, 1, r.d1), e.r(a, 25, 13, 4, 1, r.d1), e.blk(a, 0, 11, 32, 3, r.d2, r.line), e.blk(a, 0, 21, 32, 3, r.d1, r.line); } }, l.defs.ruined_wall = { w: 32, h: 18, ax: 16, ay: 18, variants: 3, draw: function (a, l, t) { var i = n.stone, d = "#5f7a44", s = "#41562f"; e.r(a, 1, 15, 30, 3, r.alpha("#2a2318", .35)), e.blk(a, 1, 8, 30, 8, i.base, i.line), e.r(a, 1, 8, 30, 1, i.d3), e.r(a, 1, 14, 30, 2, i.d1), e.r(a, 8, 9, 1, 5, i.line), e.r(a, 17, 9, 1, 5, i.line), e.r(a, 25, 9, 1, 5, i.line), e.r(a, 4, 12, 24, 1, i.line), 0 === t ? (e.r(a, 3, 8, 7, 2, n.grass.base), e.blk(a, 12, 5, 8, 4, i.base, i.line), e.r(a, 12, 5, 8, 1, i.d3)) : 1 === t ? (e.blk(a, 3, 5, 9, 4, i.base, i.line), e.r(a, 3, 5, 9, 1, i.d3), e.r(a, 21, 8, 8, 2, n.grass.base)) : (e.blk(a, 6, 4, 6, 5, i.base, i.line), e.r(a, 6, 4, 6, 1, i.d3), e.blk(a, 20, 6, 7, 3, i.base, i.line), e.r(a, 20, 6, 7, 1, i.d3)), e.dot(a, 5, 13, d), e.dot(a, 6, 14, s), e.dot(a, 19, 13, d), e.dot(a, 27, 14, s), e.ellipse(a, 4 + (6 * l() | 0), 16, 2, 1, i.d1, i.line), e.ellipse(a, 24 + (5 * l() | 0), 17, 2, 1, i.d1, i.line); } }, l.defs.stump = { w: 24, h: 18, ax: 12, ay: 18, variants: 1, draw: function (a, r) { var l = n.bark; e.blk(a, 3, 6, 18, 10, l.base, l.line), e.ellipse(a, 12, 6, 9, 4, l.hi, l.line), e.ellipse(a, 12, 6, 6, 2, l.base, null), e.ellipse(a, 12, 6, 2, 1, l.shade, null), e.noise(a, 3, 8, 18, 8, r, [l.shade, l.line], .1); } }, l.defs.herb = { w: 36, h: 28, ax: 18, ay: 28, variants: 2, sourceFrames: d(36, 28, 2), draw: function (a, l, n) { var t, i = "#8dbb6d", d = "#e4f0d6", s = "#2f4a24", o = 4 + n; for (t = 0; t < o; t++) {
            var f = 6 + 6 * t + (2 * l() | 0), h = 25 - (3 * l() | 0), b = 8 + (5 * l() | 0);
            e.r(a, f, h - b, 1, b, "#4a6e38"), e.ellipse(a, f, h - b - 2, 3, 2, i, s), e.ellipse(a, f - 3, h - b + 1, 2, 2, i, s), e.ellipse(a, f + 3, h - b + 1, 2, 2, i, s), e.r(a, f - 1, h - b - 3, 2, 1, "#b6d99a"), e.dot(a, f - 3, h - b - 1, d), e.dot(a, f + 3, h - b - 1, d);
        } e.ellipse(a, 18, 26, 10, 2, r.alpha("#5b4a30", .5), null); } }, l.defs.ling_chi_prop = { w: 28, h: 22, ax: 14, ay: 22, variants: 3, draw: function (a, l, n) { var t = ["#9f352b", "#b44335", "#873127"][n % 3], i = 2 + n % 2; e.ellipse(a, 14, 20, 9, 2, r.alpha("#4b3525", .45), null); for (var d = 0; d < i; d++) {
            var s = 8 + 7 * d + (2 * l() | 0), o = 7 + (4 * l() | 0);
            e.r(a, s, 19 - o, 2, o, "#d7bd83"), e.r(a, s + 1, 19 - o + 2, 1, o - 2, "#8b7145"), e.ellipse(a, s + 1, 19 - o, 5, 3, t, "#5b201c"), e.r(a, s - 2, 17 - o, 5, 1, "#e78a62"), e.dot(a, s + 1, 16 - o, "#f0b08a");
        } } }, l.defs.dan_lo_thang_long = { w: 64, h: 80, ax: 32, ay: 80, variants: 12, animated: !0, fps: 11, sourceFrames: d(64, 80, 12), draw: function (a) { e.ellipse(a, 32, 56, 20, 14, "#4a4a52", "#16161b"), e.blk(a, 14, 40, 36, 4, "#6d6d78", "#16161b"); } }, l.defs.cauldron = { w: 42, h: 48, ax: 21, ay: 48, variants: 1, draw: function (a, r) { var l, t = n.stone, i = n.wood, d = "#4a4a52", s = "#6d6d78", o = "#2c2c33", f = "#16161b"; for (e.blk(a, 8, 34, 26, 12, t.d1, t.line), e.noise(a, 8, 34, 26, 12, r, [t.base, t.d2], .18), e.r(a, 8, 34, 26, 2, t.d3), e.blk(a, 15, 38, 12, 8, "#1a1410", f), l = 0; l < 7; l++)
            e.r(a, 16 + (10 * r() | 0), 40 + (5 * r() | 0), 2, 1, r() > .5 ? "#c9552e" : "#e8913f"); for (e.ellipse(a, 21, 26, 15, 9, d, f), e.ellipse(a, 21, 23, 13, 6, s, null), e.ellipse(a, 21, 29, 12, 4, o, null), e.blk(a, 6, 17, 30, 3, s, f), e.r(a, 8, 18, 26, 1, d), e.blk(a, 3, 20, 3, 6, o, f), e.blk(a, 36, 20, 3, 6, o, f), l = 0; l < 4; l++)
            e.r(a, 10 + 7 * l, 25, 4, 1, s); e.line(a, 2, 46, 10, 42, i.d1), e.line(a, 3, 47, 12, 44, i.base); } }, l.defs.forge = { w: 46, h: 50, ax: 23, ay: 50, variants: 1, draw: function (a, r) { var l, t = n.stone, i = n.wood, d = "#16161b", s = "#8a5344", o = "#43241d"; for (e.blk(a, 24, 2, 9, 26, "#6b4034", d), e.noise(a, 24, 2, 9, 26, r, [s, o], .22), e.r(a, 24, 2, 9, 2, s), l = 0; l < 5; l++)
            e.r(a, 24, 6 + 5 * l, 9, 1, o); for (e.blk(a, 4, 26, 30, 20, t.d1, t.line), e.noise(a, 4, 26, 30, 20, r, [t.base, t.d2], .2), e.r(a, 4, 26, 30, 3, t.d3), e.blk(a, 10, 32, 16, 11, "#1a1006", d), l = 0; l < 12; l++)
            e.r(a, 11 + (14 * r() | 0), 34 + (7 * r() | 0), 2, 1, r() > .55 ? "#c9552e" : "#e8913f"); e.dot(a, 15, 36, "#ffd98a"), e.dot(a, 21, 39, "#ffb35c"), e.r(a, 10, 31, 16, 1, "#a8532a"), e.blk(a, 0, 34, 5, 8, i.d1, d), e.r(a, 1, 36, 3, 4, "#7a5230"), e.line(a, 5, 38, 9, 38, "#4a4a52"); } }, l.defs.smith_anvil = { w: 30, h: 20, ax: 15, ay: 18, variants: 1, noExternal: !0, draw: function (a) { var r = "#15161b", l = "#4a4a52"; e.blk(a, 8, 12, 14, 7, "#644328", r), e.blk(a, 5, 7, 20, 5, l, r), e.r(a, 3, 7, 24, 2, "#8b909b"), e.r(a, 1, 8, 7, 2, l), e.dot(a, 1, 9, r), e.blk(a, 10, 11, 10, 3, "#2b2d35", r); } }, l.defs.spring = { w: 38, h: 36, ax: 19, ay: 36, variants: 1, draw: function (a, r) { var l, t = n.stone, i = n.bamboo, d = n.water; for (e.ellipse(a, 19, 22, 16, 11, t.base, t.line), e.ellipse(a, 15, 16, 10, 6, t.d3, null), e.noise(a, 5, 12, 28, 18, r, [t.d1, t.d2], .14), l = 0; l < 22; l++)
            e.dot(a, 6 + (26 * r() | 0), 12 + (10 * r() | 0), r() > .5 ? n.grass.d1 : n.grass.base); for (e.blk(a, 17, 20, 14, 4, i.base, i.line), e.r(a, 17, 20, 14, 1, i.d2), e.r(a, 24, 20, 1, 4, i.d1), l = 0; l < 9; l++)
            e.r(a, 30 + (2 * r() | 0), 24 + l, 1, 1, l % 3 == 0 ? d.d3 : d.d2); e.ellipse(a, 29, 33, 8, 3, t.d1, t.line), e.ellipse(a, 29, 32, 6, 2, d.d2, null), e.dot(a, 27, 32, d.d3); } }, l.defs.meditate_stone = { w: 48, h: 24, ax: 24, ay: 20, variants: 1, draw: function (a, r) { var l, t = n.stone; for (e.ellipse(a, 24, 13, 21, 8, t.d1, t.line), e.ellipse(a, 24, 11, 19, 7, t.base, null), e.ellipse(a, 22, 10, 15, 5, t.d2, null), e.ellipse(a, 21, 9, 9, 3, t.d3, null), e.noise(a, 6, 6, 36, 12, r, [t.d1, t.d2], .1), l = 0; l < 20; l++) {
            var i = r() * Math.PI * 2;
            e.dot(a, 24 + 19 * Math.cos(i), 12 + 7 * Math.sin(i), n.grass.d1);
        } for (l = 0; l < 14; l++) {
            var d = l / 14 * Math.PI * 2;
            e.dot(a, 23 + 8 * Math.cos(d), 11 + 3 * Math.sin(d), t.line);
        } } }, l.defs.bamboo_tall = { w: 48, h: 84, ax: 24, ay: 84, variants: 5, draw: function (a, l, n) { var t, i, d, s = "#6b9e52", o = "#456e34", f = "#8ec971", h = "#2a441f", b = "#568b3f", c = "#82bd64", u = "#325723"; for (3 === n ? (s = "#5d8247", o = "#38552d", f = "#9bd477", h = "#213819", b = "#47763b", c = "#8fca6d", u = "#2c5228") : 4 === n && (s = "#78944a", o = "#425729", f = "#b2d875", h = "#34451c", b = "#5c8f3e", c = "#a9d36b", u = "#3f652b"), e.ellipse(a, 24, 80, 18, 5, r.alpha("#3a2c1d", .4), null), t = 0; t < 14; t++)
            e.dot(a, 10 + (28 * l() | 0), 78 + (5 * l() | 0), l() > .5 ? "#987d46" : "#776235"); var v = [{ x: 18 + n % 2, h: 76, thick: 3 }, { x: 25 - (1 === n ? 1 : 0), h: 80, thick: 3 }, { x: 32 + (2 === n ? 1 : 0), h: 72, thick: 2 }]; for (1 === n && v.push({ x: 12, h: 64, thick: 2 }), 3 === n && (v[0].x = 16, v[0].h = 70, v[1].x = 24, v[1].h = 78, v[2].x = 31, v[2].h = 66, v.push({ x: 38, h: 58, thick: 2 })), 4 === n && (v[0].x = 14, v[0].h = 66, v[1].x = 22, v[1].h = 76, v[2].x = 29, v[2].h = 70, v.push({ x: 36, h: 62, thick: 2 })), t = 0; t < v.length; t++) {
            var p = v[t], x = 84 - p.h;
            for (d = 80; d >= x; d--)
                e.r(a, p.x, d, p.thick, 1, s), e.r(a, p.x, d, 1, 1, f), e.r(a, p.x + p.thick - 1, d, 1, 1, o), (80 - d) % 11 == 0 && (e.r(a, p.x - 1, d, p.thick + 2, 1, h), e.dot(a, p.x, d - 1, f));
        } var w = [[16, 22, 12], [28, 16, 14], [34, 28, 10], [22, 36, 13], [12, 44, 9], [32, 46, 11]]; for (3 === n && w.push([41, 38, 8], [8, 29, 8]), 4 === n && w.push([40, 20, 8], [7, 51, 10]), t = 0; t < w.length; t++) {
            var _ = w[t][0] + (2 === n ? 2 : 0) + (3 === n ? -1 : 0) + (4 === n ? 1 : 0), k = w[t][1], y = w[t][2];
            for (i = 0; i < (n >= 3 ? 7 : 6); i++) {
                var m = _ - y / 2 + l() * y, g = k + 6 * l();
                e.line(a, m, g, m + (l() > .5 ? 4 : -4), g + 3 + 3 * l(), b), e.dot(a, m, g, c), e.dot(a, m + 1, g + 2, u);
            }
        } if (3 === n || 4 === n) {
            var M = 3 === n ? 39 : 8;
            for (t = 0; t < 4; t++) {
                var E = 31 + 8 * t, I = 3 === n ? 1 : -1;
                e.line(a, M, E, M + I * (5 + t % 2 * 2), E + 5, b), e.dot(a, M + 2 * I, E + 1, c), e.dot(a, M + 5 * I, E + 5, u);
            }
        } } }, l.defs.bamboo_small = { w: 32, h: 56, ax: 16, ay: 56, variants: 4, draw: function (a, l, n) { var t, i, d = "#6b9e52", s = "#8ec971", o = "#2a441f", f = "#568b3f", h = "#82bd64"; 2 === n ? (d = "#5f8a49", s = "#9bd477", o = "#253f20", f = "#477d3d", h = "#91cf72") : 3 === n && (d = "#78994e", s = "#b3d87b", o = "#34451e", f = "#629345", h = "#b2dc79"), e.ellipse(a, 16, 53, 11, 3, r.alpha("#3a2c1d", .35), null); var b = 3 === n ? [10, 16, 22] : [13 + n, 19 - n]; for (i = 0; i < b.length; i++) {
            var c = b[i], u = 3 === n ? 40 + 6 * i : 48 + 5 * i;
            for (t = 53; t >= 53 - u; t--)
                e.r(a, c, t, 2, 1, d), e.r(a, c, t, 1, 1, s), (53 - t) % 10 == 0 && e.r(a, c - 1, t, 4, 1, o);
        } for (i = 0; i < (n >= 2 ? 22 : 16); i++) {
            var v = (3 === n ? 4 : 6) + (l() * (3 === n ? 24 : 20) | 0), p = (3 === n ? 5 : 8) + (l() * (3 === n ? 28 : 22) | 0);
            e.line(a, v, p, v + (l() > .5 ? 3 : -3), p + 3, f), e.dot(a, v, p, h);
        } 2 !== n && 3 !== n || (e.line(a, 2 === n ? 7 : 24, 33, 2 === n ? 3 : 29, 39, f), e.dot(a, 2 === n ? 3 : 29, 39, h)); } }, l.defs.bamboo_clump = { w: 40, h: 62, ax: 20, ay: 62, variants: 4, draw: function (a, l, n) { var t, i, d = [{ stalk: "#6b9e52", shade: "#456e34", hi: "#8ec971", node: "#2a441f", leaf: "#568b3f", leafHi: "#82bd64", leafSh: "#325723" }, { stalk: "#5c8748", shade: "#385d2f", hi: "#9ad477", node: "#24411f", leaf: "#477d3e", leafHi: "#8fca6d", leafSh: "#2e5a2b" }, { stalk: "#78954b", shade: "#4a632e", hi: "#b2d875", node: "#34451e", leaf: "#5e9141", leafHi: "#a8d36b", leafSh: "#3d652c" }, { stalk: "#668b59", shade: "#3d5937", hi: "#a8d388", node: "#29432a", leaf: "#4f824c", leafHi: "#9ed17f", leafSh: "#2e5f37" }][n % 4], s = [[{ x: 11, h: 42, thick: 2, sway: -2 }, { x: 18, h: 54, thick: 3, sway: 0 }, { x: 25, h: 48, thick: 2, sway: 2 }, { x: 31, h: 36, thick: 2, sway: 4 }], [{ x: 9, h: 36, thick: 2, sway: -4 }, { x: 16, h: 49, thick: 2, sway: -1 }, { x: 23, h: 56, thick: 3, sway: 2 }, { x: 30, h: 44, thick: 2, sway: 5 }], [{ x: 7, h: 49, thick: 2, sway: -5 }, { x: 14, h: 40, thick: 2, sway: -2 }, { x: 21, h: 53, thick: 3, sway: 0 }, { x: 28, h: 40, thick: 2, sway: 4 }, { x: 32, h: 31, thick: 2, sway: 6 }], [{ x: 10, h: 32, thick: 2, sway: -2 }, { x: 16, h: 42, thick: 3, sway: -1 }, { x: 22, h: 50, thick: 3, sway: 1 }, { x: 28, h: 44, thick: 2, sway: 3 }, { x: 32, h: 34, thick: 2, sway: 5 }]][n % 4]; for (e.ellipse(a, 20, 59, 15, 4, r.alpha("#3a2c1d", .36), null), t = 0; t < 10; t++)
            e.dot(a, 8 + (25 * l() | 0), 56 + (4 * l() | 0), l() > .5 ? "#987d46" : "#776235"); for (t = 0; t < s.length; t++) {
            var o = s[t], f = 59 - o.h;
            for (i = 59; i >= f; i--) {
                var h = Math.round((59 - i) / o.h * o.sway), b = o.x + h;
                e.r(a, b, i, o.thick, 1, d.stalk), e.r(a, b, i, 1, 1, d.hi), e.r(a, b + o.thick - 1, i, 1, 1, d.shade), (59 - i) % 10 == 0 && (e.r(a, b - 1, i, o.thick + 2, 1, d.node), e.dot(a, b, i - 1, d.hi));
            }
        } for (t = 0; t < s.length; t++) {
            var c = s[t], u = c.x + c.sway, v = 59 - c.h + 1, p = t % 2 ? 1 : -1;
            e.line(a, u, v + 2, u + 5 * p, v + 5, d.leaf), e.dot(a, u + 3 * p, v + 4, d.leafHi), e.line(a, u, v + 2, u - 4 * p, v + 6, d.leafSh);
        } for (t = 0; t < 9 + 2 * n; t++) {
            var x = 7 + (26 * l() | 0), w = 12 + (32 * l() | 0), _ = l() > .5 ? 1 : -1;
            e.line(a, x, w, x + _ * (3 + t % 2), w + 3, d.leaf), e.dot(a, x, w, d.leafHi), t % 3 == 0 && e.dot(a, x + 2 * _, w + 2, d.leafSh);
        } } }, l.defs.seed_bamboo_prop = { w: l.defs.bamboo_small.w, h: l.defs.bamboo_small.h, ax: l.defs.bamboo_small.ax, ay: l.defs.bamboo_small.ay, variants: l.defs.bamboo_small.variants, draw: function (a, r, n) { l.defs.bamboo_small.draw(a, r, n), e.r(a, 9 + n % 2 * 5, 38, 5, 2, "#b34532"), e.r(a, 10 + n % 2 * 5, 38, 3, 1, "#ef8a67"); } }, l.defs.dry_branch = { w: 30, h: 26, ax: 15, ay: 26, variants: 3, draw: function (a, l, t) { var i = n.bark; e.ellipse(a, 15, 24, 11, 3, r.alpha("#241708", .3), null), e.fatLine(a, 3, 21, 26, 14 - t, 3, i.shade), e.fatLine(a, 4, 20, 25, 13 - t, 1, i.hi), e.line(a, 12, 18, 8, 7 + t, i.shade), e.line(a, 13, 18, 9, 7 + t, i.base), e.line(a, 19, 16, 24, 6 + t, i.shade), e.line(a, 18, 16, 15, 8, i.base), e.dot(a, 8, 7 + t, i.hi), e.dot(a, 24, 6 + t, i.hi), e.dot(a, 10, 10 + t, "#a98a4a"), e.dot(a, 22, 9 + t, "#8f7a3c"); } }, l.defs.bamboo_shoot = { w: 20, h: 20, ax: 10, ay: 20, variants: 2, draw: function (a, l, n) { var t = "#5b3d22", i = "#835c34", d = "#8ec971"; e.ellipse(a, 10, 18, 7, 2, r.alpha("#332516", .4), null), e.taper(a, 10, 10, 8, 8, 3, i, t), e.line(a, 10, 4, 10, 14, "#a87c4d"), e.dot(a, 10, 3, d), e.dot(a, 10, 2, "#b2ea92"), 1 === n && (e.taper(a, 15, 13, 5, 5, 2, i, t), e.dot(a, 15, 7, d)); } }, l.defs.bamboo_shoot_prop = l.defs.bamboo_shoot, l.defs.clue_prop = { w: 22, h: 20, ax: 11, ay: 20, variants: 3, draw: function (a, l, t) { var i = "#e6d9a8", d = "#a3453b", s = n.stone; e.ellipse(a, 11, 18, 7, 2, r.alpha("#332516", .4), null), e.blk(a, 6, 6, 9, 11, i, "#6b5c38"), e.r(a, 6, 6, 9, 1, "#f4ecc9"), e.r(a, 6, 14, 9, 3, "#c2b184"), e.dot(a, 6 + (8 * l() | 0), 17, i), e.dot(a, 6 + (8 * l() | 0), 17, i), e.r(a, 10, 8, 1, 7, d), 0 === t && (e.r(a, 8, 9, 5, 1, d), e.r(a, 9, 12, 3, 1, d)), 1 === t && (e.r(a, 8, 10, 5, 1, d), e.dot(a, 8, 13, d), e.dot(a, 12, 13, d)), 2 === t && (e.r(a, 9, 8, 3, 1, d), e.r(a, 8, 13, 5, 1, d)), e.blk(a, 12, 13, 6, 4, s.base, s.line), e.r(a, 13, 13, 3, 1, s.d3); } }, l.defs.bi_tich_prop = { w: 24, h: 22, ax: 12, ay: 22, variants: 1, draw: function (a) { var l = "#e6d9a8", t = "#f4ecc9", i = "#c2b184", d = "#a3453b", s = "#6b5c38", o = n.stone; e.ellipse(a, 12, 20, 8, 3, r.alpha("#332516", .4), null), e.blk(a, 4, 15, 16, 4, o.base, o.line), e.r(a, 4, 15, 16, 1, o.d3), e.blk(a, 6, 11, 13, 4, i, s), e.blk(a, 6, 9, 13, 4, l, s), e.r(a, 6, 9, 13, 1, t), e.r(a, 6, 9, 2, 6, "#2f4a63"), e.dot(a, 7, 10, "#d9b04a"), e.dot(a, 7, 13, "#d9b04a"), e.r(a, 10, 10, 1, 4, d), e.r(a, 13, 10, 1, 3, d), e.r(a, 16, 10, 1, 4, d), e.dot(a, 18, 13, i), e.dot(a, 17, 14, l), e.dot(a, 19, 12, t), e.dot(a, 16, 14, i), e.dot(a, 12, 7, r.alpha("#bff3d8", .8)), e.dot(a, 15, 6, r.alpha("#bff3d8", .5)); } }, l.defs.stone_table = { w: 48, h: 36, ax: 24, ay: 36, variants: 1, draw: function (a, l) { var t = n.stone; e.ellipse(a, 24, 32, 21, 6, r.alpha("#221c15", .35), null), e.ellipse(a, 8, 26, 6, 3, t.d1, t.line), e.ellipse(a, 8, 24, 5, 2, t.d3, null), e.ellipse(a, 40, 26, 6, 3, t.d1, t.line), e.ellipse(a, 40, 24, 5, 2, t.d3, null), e.blk(a, 20, 20, 8, 10, t.d1, t.line), e.ellipse(a, 24, 18, 17, 8, t.base, t.line), e.ellipse(a, 24, 16, 15, 7, t.d3, null); for (var i = 14; i <= 18; i += 2)
            e.line(a, 21, i, 27, i, t.d1); for (var d = 21; d <= 27; d += 2)
            e.line(a, d, 14, d, 18, t.d1); e.ellipse(a, 24, 13, 2, 2, "#855938", "#402410"), e.dot(a, 21, 14, "#c9d8c5"), e.dot(a, 27, 14, "#c9d8c5"); } }, l.defs.lotus = { w: 34, h: 34, ax: 17, ay: 30, variants: 6, layout: [{ x: 15, y: 20, r: 10, cut: .55, pad2: [27, 13, 5], fl: 1, flx: 22, fly: 12 }, { x: 20, y: 22, r: 8, cut: 2.7, pad2: [9, 14, 6], fl: 0 }, { x: 12, y: 18, r: 11, cut: -.4, pad2: null, fl: 2, flx: 23, fly: 19 }, { x: 22, y: 19, r: 7, cut: 3.05, pad2: [11, 24, 8], fl: 0 }, { x: 16, y: 23, r: 9, cut: 1.05, pad2: [27, 16, 5], fl: 1, flx: 9, fly: 15 }, { x: 11, y: 21, r: 6, cut: -.75, pad2: [23, 20, 9], fl: 0 }], draw: function (a, l, n) { var t = this.layout[n % this.layout.length]; t.pad2 && k(a, t.pad2[0], t.pad2[1], t.pad2[2], 2.2 - .3 * n, !0), k(a, t.x, t.y, t.r, t.cut, !(1 & n)), e.ellipse(a, t.x + 1, t.y + t.r - 2, t.r + 2, Math.max(2, Math.round(.36 * t.r)), null, r.alpha("#bfeaf2", .28)); for (var i = 0; i < 3; i++)
            e.dot(a, 3 + (28 * l() | 0), 6 + (24 * l() | 0), r.alpha("#79b877", .55)); t.fl && function (a, l, n, t) { var i, d = "#a8536e", s = "#e58fb0", o = "#f7b9cf", f = "#fff2f7"; if (e.r(a, l, n, 1, 4, "#4c8a4f"), t) {
            for (i = -2; i <= 2; i++)
                i && y(a, l, n, .66 * i, 5, 2.6, s, o, d);
            for (i = -1; i <= 1; i++)
                y(a, l, n - 1, .46 * i, 6, 2.2, o, f, d);
            e.r(a, l - 1, n - 3, 3, 2, "#f6dc78"), e.dot(a, l, n - 4, "#fff3b0"), e.dot(a, l - 1, n - 2, "#c9a63f");
        }
        else
            y(a, l, n, 0, 8, 2.6, o, f, d), y(a, l, n, -.4, 5, 1.9, s, o, d), y(a, l, n, .4, 5, 1.9, s, o, d); e.dot(a, l, n + 5, r.alpha("#f7b9cf", .35)); }(a, t.flx, t.fly, 1 === t.fl); } };
    var m = [{ stem: "#4a7a34", leaf: "#7fc05c", hi: "#b6e79a", line: "#2c4a1f", bloom: "#d8f2b0" }, { stem: "#7a3128", leaf: "#b2483a", hi: "#e0705c", line: "#42160f", bloom: "#ff9b7a" }, { stem: "#4d7a6a", leaf: "#78b39c", hi: "#b6ddcd", line: "#2a4a3f", bloom: "#eaf6ff" }, { stem: "#2f7a5e", leaf: "#54c49a", hi: "#8fe6c4", line: "#194a38", bloom: "#f0d27a" }, { stem: "#8a4415", leaf: "#e08a3c", hi: "#ffd9a0", line: "#4a2109", bloom: "#fff0c4" }, { stem: "#256a86", leaf: "#4fb6d8", hi: "#8fe0f5", line: "#123c4e", bloom: "#eafcff" }, { stem: "#5e1310", leaf: "#c0392f", hi: "#f3a58c", line: "#2c0806", bloom: "#ffd27a" }, { stem: "#6f7d24", leaf: "#b8c956", hi: "#eef5b0", line: "#3a4210", bloom: "#fff7c8" }, { stem: "#553416", leaf: "#8a6a34", hi: "#d8b37a", line: "#2c1a08", bloom: "#ffb347" }, { stem: "#3a6d58", leaf: "#63c99a", hi: "#f4e78b", line: "#173b35", bloom: "#f4d76e" }];
    l.defs.herb_plot = { w: 32, h: 42, ax: 16, ay: 36, variants: 62, noExternal: !0, glow: ["#7fe9e0", "#ff6a5a", "#eaf6ff", "#7fc8ff", "#ffb04a", "#7fe6b0", "#ff5a4a", "#f4dc6a", "#ff9a86", "#f4e78b"], sheet: "herb_plot_sheet", assetForVariant: function (e) { var r = e % a.CONFIG.PLOT_WET_VARIANT; return 9 == (r > 0 ? (r - 1) / 3 | 0 : -1) ? "nguhanhthao_plot" : null; }, sourceFramesForVariant: function (e) { var r = e % a.CONFIG.PLOT_WET_VARIANT, l = r > 0 ? (r - 1) % 3 : 0; return [[{ sx: 32 * (0 === l ? 0 : 1 === l ? 3 : 5), sy: 0, sw: 32, sh: 34, dx: -16, dy: -28 }]]; }, draw: function (e, r, l) { var n = a.CONFIG.PLOT_WET_VARIANT, t = l >= n, i = l % n, d = t ? "#5c4526" : "#8b7350", s = t ? "#3f2f19" : "#6a573a", o = t ? "#6e5530" : "#a99070"; e.save(), e.translate(0, 8), this.drawPlot(e, r, l, t, i, d, s, o), e.restore(); }, drawPlot: function (l, t, i, d, s, o, f, h) { var b; for (e.ellipse(l, 16, 24, 13, 5, o, "#4b3b22"), e.ellipse(l, 16, 23, 11, 4, h, null), b = 0; b < 3; b++)
            e.r(l, 6 + 7 * b, 22, 4, 1, f); if (e.noise(l, 5, 20, 22, 7, t, [f, h], .12), e.r(l, 4, 18, 1, 7, n.bamboo.d1), e.r(l, 27, 18, 1, 7, n.bamboo.d1), 0 !== s) {
            var c = (s - 1) / 3 | 0, u = c < 9 && a.Assets && a.Assets.object(this.sheet);
            if (u)
                return l.drawImage(u, 32 * (3 * c + (s - 1) % 3), 0, 32, 32, 0, -7, 32, 32), e.ellipse(l, 16, 23, 6, 2, o, null), e.ellipse(l, 16, 22, 4, 1, h, null), e.dot(l, 12, 23, f), void e.dot(l, 20, 23, f);
            var v = m[(s - 1) / 3 | 0] || m[0], p = (s - 1) % 3;
            if (0 === p)
                return e.r(l, 16, 19, 1, 4, v.stem), e.ellipse(l, 14, 19, 2, 1, v.leaf, v.line), e.ellipse(l, 18, 19, 2, 1, v.leaf, v.line), void e.dot(l, 16, 17, v.hi);
            var x = 2 === p ? 14 : 9, w = 2 === p ? 6 : 4;
            for (b = -1; b <= 1; b++) {
                var _ = 16 + b * w, k = x - 3 * Math.abs(b);
                e.r(l, _, 23 - k, 1, k, v.stem), e.ellipse(l, _, 23 - k - 1, 3, 2, v.leaf, v.line), e.ellipse(l, _ - 2, 23 - k + 2, 2, 1, v.leaf, v.line), e.ellipse(l, _ + 2, 23 - k + 2, 2, 1, v.leaf, v.line), e.dot(l, _, 23 - k - 2, v.hi);
            }
            2 === p && (e.ellipse(l, 16, 7, 3, 3, v.bloom, v.line), e.ellipse(l, 16, 7, 1, 1, v.hi, null), e.dot(l, 10, 11, r.alpha(v.bloom, .8)), e.dot(l, 22, 13, r.alpha(v.bloom, .8)), e.dot(l, 13, 16, r.alpha(v.bloom, .6)));
        }
        else
            e.ellipse(l, 16, 23, 3, 1, f, null); } }, l.defs.long_uyen_dragon_statue = { w: 64, h: 96, ax: 32, ay: 96, variants: 1, fitExternal: !0, draw: function (a) { var r = "#121d2a", l = "#253746", n = "#566b78", t = "#9eb0b2", i = "#66833f", d = "#7ce8ef"; e.ellipse(a, 32, 91, 25, 5, "#18202a", null), e.blk(a, 18, 58, 28, 30, l, r), e.blk(a, 22, 19, 20, 51, n, r), e.r(a, 26, 25, 5, 40, t), e.r(a, 34, 21, 3, 44, "#728a90"), e.ellipse(a, 32, 18, 17, 15, n, r), e.taper(a, 32, 3, 7, 18, 8, l, r), e.r(a, 24, 12, 4, 8, t), e.r(a, 36, 11, 4, 9, t), e.dot(a, 27, 18, d), e.dot(a, 37, 18, d), e.line(a, 20, 47, 12, 61, t), e.line(a, 44, 46, 51, 59, t), e.r(a, 15, 52, 5, 4, i), e.r(a, 43, 61, 7, 3, i), e.r(a, 24, 77, 5, 3, i), e.r(a, 39, 82, 6, 3, i), e.r(a, 12, 88, 40, 5, n, r); } }, l.defs.long_uyen_banner = { w: 42, h: 96, ax: 21, ay: 96, variants: 1, fitExternal: !0, draw: function (a) { var r = "#151826", l = "#d7a94c", n = "#1d426d"; e.ellipse(a, 21, 93, 11, 3, "#1a2026", null), e.r(a, 19, 7, 4, 86, "#4b3024", r), e.r(a, 20, 9, 2, 83, "#8c5e38"), e.ellipse(a, 21, 6, 5, 5, l, r), e.r(a, 5, 14, 31, 45, n, r), e.r(a, 8, 17, 25, 2, "#5d86a1"), e.r(a, 8, 56, 25, 2, l), e.taper(a, 5, 59, 31, 10, 14, n, r), e.r(a, 19, 27, 4, 24, "#b9d8da"), e.r(a, 13, 35, 16, 4, "#b9d8da"), e.r(a, 7, 68, 8, 2, l), e.r(a, 27, 68, 8, 2, l), e.r(a, 17, 69, 8, 2, l); } }, l.defs.long_uyen_brazier = { w: 56, h: 60, ax: 28, ay: 60, variants: 1, fitExternal: !0, draw: function (a) { var r = "#1c1b20", l = "#f04416"; e.ellipse(a, 28, 56, 19, 4, "#1a2025", null), e.r(a, 17, 31, 22, 21, "#4d5861", r), e.r(a, 12, 48, 32, 7, "#38434a", r), e.r(a, 15, 50, 26, 3, "#9a9b8c"), e.r(a, 10, 28, 36, 6, "#b8792e", r), e.r(a, 15, 24, 26, 7, "#2e2420", r), e.ellipse(a, 28, 19, 8, 19, l, null), e.taper(a, 28, 1, 8, 22, 6, "#ffc33d", l), e.r(a, 26, 9, 4, 12, "#fff2a3"), e.r(a, 20, 36, 16, 3, "#7a8580"), e.r(a, 19, 44, 18, 3, "#2c3439"); } }, l.defs.long_uyen_moss_rocks = { w: 88, h: 58, ax: 44, ay: 58, variants: 1, fitExternal: !0, draw: function (a) { var r = "#202a31", l = "#7b8580", n = "#c2c1aa", t = "#58763b", i = "#719c49"; e.ellipse(a, 44, 54, 37, 5, "#25302d", null), e.ellipse(a, 44, 29, 22, 22, "#4a5860", r), e.r(a, 31, 20, 20, 6, l), e.r(a, 38, 15, 9, 4, n), e.ellipse(a, 68, 42, 14, 11, l, r), e.r(a, 63, 36, 10, 3, n), e.ellipse(a, 19, 46, 12, 9, l, r), e.r(a, 14, 41, 9, 3, n), e.line(a, 12, 40, 2, 23, i), e.line(a, 14, 44, 7, 27, t), e.line(a, 17, 46, 25, 26, i), e.line(a, 47, 52, 42, 39, i), e.line(a, 52, 53, 58, 38, t), e.line(a, 75, 50, 82, 33, i), e.r(a, 25, 35, 12, 4, t), e.r(a, 48, 31, 10, 4, t), e.dot(a, 61, 25, n), e.dot(a, 64, 24, n); } }, l.defs.long_uyen_da_buoc = { w: 32, h: 32, ax: 16, ay: 32, variants: 3, noExternal: !0, draw: function (a, r, l) { for (var n = [[[9, 11, 8, 5], [22, 20, 7, 5], [11, 25, 6, 4]], [[16, 9, 7, 5], [8, 20, 8, 5], [23, 25, 6, 4]], [[10, 14, 9, 6], [23, 9, 6, 4], [19, 25, 8, 5]]][l % 3], t = 0; t < n.length; t++) {
            var i = n[t], d = i[0], s = i[1], o = i[2], f = i[3];
            e.ellipse(a, d, s + 2, o + 2, f + 1, "rgba(226, 244, 255, 0.55)", null), e.ellipse(a, d, s + 1, o, f, "#4c5a5c", "#1f2a2e"), e.ellipse(a, d, s - 1, o - 1, f - 1, "#8a9690", null), e.r(a, d - o + 3, s - f + 1, Math.max(2, o - 2), 1, "#c9cfbf"), r() > .45 && e.r(a, d + 1, s, Math.max(2, o - 4), 2, "#6f8f45");
        } } }, l.defs.long_uyen_cua_hang = { w: 120, h: 88, ax: 74, ay: 88, variants: 1, noExternal: !0, noShadow: !0, density: 2, draw: function (e) { var r = a.Palette.WORLD; function l(a) { var e = parseInt(a.slice(1), 16); return [e >> 16 & 255, e >> 8 & 255, 255 & e]; } function n(a, e, r) { return [a[0] + (e[0] - a[0]) * r, a[1] + (e[1] - a[1]) * r, a[2] + (e[2] - a[2]) * r]; } var t = l(r.pebble.base), i = l(r.pebble.d1), d = l(r.pebble.d2), s = l(r.pebble.d3), o = l(r.dirt.d3), f = l(r.cliff.base), h = l(r.cliff.d1), b = l(r.cliff.d2), c = l(r.cliff.d3), u = l(r.cliff.line), v = { hi: n(s, o, .25), l: n(d, c, .35), m: n(t, b, .45), d: n(i, f, .55), dd: n(f, h, .6), crev: n(u, h, .25) }, p = [l(r.grass.d1), l(r.grass.base)], x = [8, 7, 10], w = [23, 20, 26], _ = n(v.dd, x, .7), k = n(v.d, x, .55), y = 240, m = 176, g = 60, M = e.createImageData(y, m), E = M.data; function I(a, e) { if (e >= 42)
            return a >= 17 && a <= 103; var r = (a - g) / 43, l = (e - 42) / 38; return r * r + l * l <= 1; } function F(a, e) { return a < 17 ? e >= 50 + 1.25 * (17 - a) : a > 103 && e >= 50 + 1.25 * (a - 89 - 14); } function P(a, e) { if (e >= 46)
            return a >= 39.5 && a <= 80.5; var r = (a - g) / 21, l = (e - 46) / 27; return r * r + l * l <= 1; } function A(a, e) { var r = 73856093 * a ^ 19349663 * e; return ((r ^= r >>> 13) >>> 0) % 997; } for (var R = [{ x0: 0, x1: 8, cuts: [58, 72, 88] }, { x0: 8, x1: 17, cuts: [50, 62, 75, 88] }, { x0: 17, x1: 28, cuts: [44, 57, 71, 88] }, { x0: 28, x1: 39.5, cuts: [44, 53, 64, 76, 88] }, { x0: 80.5, x1: 92, cuts: [44, 56, 67, 88] }, { x0: 92, x1: 103, cuts: [44, 52, 63, 75, 88] }, { x0: 103, x1: 112, cuts: [50, 63, 76, 88] }, { x0: 112, x1: 120, cuts: [58, 73, 88] }], S = new Int16Array(y * m), T = new Array(y * m), L = new Uint8Array(y * m), O = 0; O < m; O++)
            for (var V = 0; V < y; V++) {
                var C = (V + .5) / 2, N = (O + .5) / 2, D = O * y + V;
                S[D] = -1;
                var H = I(C, N), W = !H && F(C, N);
                if (H || W)
                    if (H && P(C, N))
                        L[D] = 2;
                    else {
                        var j, q, G, U, z;
                        if (L[D] = 1, H && N < 44) {
                            var B = Math.atan2(N - 44, C - g), J = Math.min(.9999, Math.max(0, (B + Math.PI) / Math.PI));
                            z = Math.floor(7 * J);
                            var K = Math.sqrt(Math.pow((C - g) / 21, 2) + Math.pow((N - 46) / 27, 2)), Q = Math.sqrt(Math.pow((C - g) / 43, 2) + Math.pow((N - 42) / 38, 2));
                            j = (K - 1) / Math.max(1e-6, K - 1 + (1 - Q)) * 2 - 1, q = 2 * (7 * J - z) - 1;
                            var X = Math.cos(B), Y = Math.sin(B);
                            G = j * X - q * Y, U = j * Y + q * X;
                        }
                        else {
                            var Z, $ = null;
                            for (Z = 0; Z < R.length; Z++)
                                if (C >= R[Z].x0 && C < R[Z].x1) {
                                    $ = R[Z];
                                    break;
                                }
                            if (!$) {
                                S[D] = -2;
                                continue;
                            }
                            for (var aa = 0; aa < $.cuts.length - 2 && N >= $.cuts[aa + 1];)
                                aa++;
                            z = 100 + 10 * Z + aa, G = j = (C - $.x0) / ($.x1 - $.x0) * 2 - 1, U = q = (N - $.cuts[aa]) / ($.cuts[aa + 1] - $.cuts[aa]) * 2 - 1;
                        }
                        var ea = j * j * j * j + q * q * q * q;
                        if (ea > 1)
                            S[D] = -2;
                        else {
                            S[D] = z;
                            var ra = A(131 * z + 7, 977) / 997, la = ra < .22 ? v.d : ra < .6 ? v.m : ra < .9 ? v.l : v.hi, na = -(.75 * G + U) / 1.6, ta = na > .35 ? n(la, v.hi, .35) : na > .05 ? n(la, v.l, .2) : na < -.45 ? n(la, v.dd, .5) : na < -.15 ? n(la, v.d, .3) : la;
                            ea > .55 && (ta = na > .05 ? n(la, v.hi, .5) : n(la, v.crev, .55));
                            var ia = A(V, O);
                            ia % 25 == 0 && (ta = n(ta, v.dd, .6)), z < 7 && U < -.72 && ia % 13 < 2 && (ta = n(ta, p[ia % 2], .75)), W && (ta = n(ta, v.dd, Math.min(.45, Math.abs(C - g) / 60 - .72))), T[D] = ta;
                        }
                    }
                else
                    L[D] = 0;
            } for (O = 0; O < m; O++)
            for (V = 0; V < y; V++) {
                var da = 4 * (D = O * y + V), sa = null;
                if (0 !== L[D]) {
                    if (2 === L[D])
                        C = (V + .5) / 2, sa = x, (N = (O + .5) / 2) > 80 ? sa = k : N > 73 ? sa = _ : P(C - 2.2, N) && P(C + 2.2, N) && P(C, N - 2.2) || (sa = w), N > 75 && A(V, O) % 31 == 0 && (sa = v.d);
                    else if (S[D] < 0)
                        sa = v.crev;
                    else {
                        var oa = S[D];
                        sa = V + 1 >= y || S[D + 1] !== oa || V - 1 < 0 || S[D - 1] !== oa || O + 1 >= m || S[D + y] !== oa || O - 1 < 0 || S[D - y] !== oa ? v.crev : T[D];
                    }
                    E[da] = 0 | sa[0], E[da + 1] = 0 | sa[1], E[da + 2] = 0 | sa[2], E[da + 3] = 255;
                }
                else
                    E[da + 3] = 0;
            } e.putImageData(M, 0, 0); for (var fa = [[20, 12], [31, 5], [55, 4], [66, 9], [80, 20]], ha = 0; ha < fa.length; ha++)
            for (var ba = 2 * (fa[ha][0] + 14), ca = 2 * fa[ha][1], ua = -2; ua <= 2; ua++) {
                var va = 5 + (3 * ha + 7 * ua + 11) % 5;
                e.fillStyle = r.grass[ua % 2 ? "d1" : "base"], e.fillRect(ba + 2 * ua, ca - va + 2, 1, va);
            } } }, l.defs.long_uyen_dragon_relief = { w: 284, h: 238, ax: 142, ay: 238, variants: 1, fitExternal: !0, draw: function (a) { var r = "#a2d3dc"; e.ellipse(a, 142, 119, 124, 103, "#234b6b", null), e.ellipse(a, 142, 119, 106, 86, "#4f88aa", null), e.line(a, 72, 141, 121, 70, r), e.line(a, 121, 70, 190, 132, r), e.line(a, 190, 132, 122, 180, r), e.line(a, 122, 180, 72, 141, r), e.ellipse(a, 142, 119, 11, 8, r, null), e.r(a, 136, 115, 12, 2, "#e4f7ef"); } }, l.get = function (e, t) { n || (n = a.Palette.WORLD); var i = l.defs[e]; if (!i)
        return null; var d = e + "#" + (t = ((0 | t) % (i.variants || 1) + (i.variants || 1)) % (i.variants || 1)), s = l.cache[d]; if (s)
        return s.luot = l.luot, s; var o = i.assetForVariant ? i.assetForVariant(t) : i.noExternal ? null : e, f = o ? a.Assets.object(o) : null; if (f) {
        if (i.fitExternal) {
            var h = r.canvas(i.w, i.h), b = !(f.width === i.w && f.height === i.h) && i.sourceCrop || [0, 0, f.width, f.height];
            h.ctx.drawImage(f, b[0], b[1], b[2], b[3], 0, 0, i.w, i.h), l.cache[d] = { canvas: h.canvas, ax: i.ax, ay: i.ay, w: i.w, h: i.h, luot: l.luot };
        }
        else if (i.sourceFrames || i.sourceFramesForVariant) {
            for (var c = r.canvas(i.w, i.h), u = i.sourceFramesForVariant ? i.sourceFramesForVariant(t) : i.sourceFrames, v = u[t] || u[0], p = 0; p < v.length; p++) {
                var x = v[p];
                c.ctx.drawImage(f, x.sx, x.sy, x.sw, x.sh, i.ax + x.dx, i.ay + x.dy, x.sw, x.sh);
            }
            l.cache[d] = { canvas: c.canvas, ax: i.ax, ay: i.ay, w: i.w, h: i.h, luot: l.luot };
        }
        else
            l.cache[d] = { canvas: f, ax: i.ax, ay: i.ay, w: i.w, h: i.h, luot: l.luot };
        return l.cache[d];
    } var w = i.density > 1 ? 0 | i.density : 1, _ = r.canvas(i.w * w, i.h * w); i.draw(_.ctx, r.rng(r.hash2(977 * e.length + t, i.w + i.h)), t), i.tongTranh && a.Palette && a.Palette.tongCanvas && a.Palette.tongCanvas(_.ctx, i.w * w, i.h * w); var k = { canvas: _.canvas, ax: i.ax, ay: i.ay, w: i.w, h: i.h, density: w, luot: l.luot }; return l.cache[d] = k, k; };
    var g = { herb: 1, lotus: 1, spring: 1, meditate_stone: 1, herb_plot: 1, bamboo_shoot: 1, bamboo_clump: 1, stone_table: 1, fence: 1, dry_branch: 1, campfire_6: 1, campfire_7: 1, campfire_8: 1, fallen_log: 1, ground_plant: 1, ground_shrub: 1, foothill_rock_small_grey: 1, foothill_stone_gold_flat: 1, foothill_stone_gold: 1, long_uyen_dragon_relief: 1, long_uyen_moss_rocks: 1, long_uyen_da_buoc: 1, tgt_cot_phu_van: 1, kpah_reed: 1, kpah_lakeside_rest: 1, tam_gioi_cloud: 1, tam_tang_chain: 1, tam_tang_wind: 1, tam_tang_rift: 1, tam_tang_cable: 1 };
    function M(a, e, r, l) { return { w: 192, h: 154, ax: 96, ay: 150, variants: 1, draw: function (n) { function t(a, e, r, l, t) { n.fillStyle = t, n.fillRect(a, e, r, l); } t(14, 143, 164, 7, "#36343d"), t(20, 136, 152, 7, r), t(29, 73, 134, 63, e), t(34, 78, 124, 4, r); for (var i = 37; i <= 151; i += 38)
            t(i, 81, 6, 55, "#60332f"), t(i, 81, 2, 55, r); t(82, 96, 29, 40, "#252530"), t(96, 97, 2, 39, r); for (var d = 48; d < 140; d += 76)
            t(d, 94, 18, 25, "#353d46"), t(d + 8, 94, 2, 25, r), t(d, 105, 18, 2, r); for (var s = 0; s < l; s++) {
            var o = 18 + 36 * s, f = 22 * (l - 1 - s);
            t(40 + f, o + 7, 112 - 2 * f, 29, e);
            for (var h = 0; h < 8; h++) {
                var b = 38 + f - 4 * h;
                t(b, o + 4 * h, 192 - 2 * b, 4, h % 2 ? a : r);
            }
            t(9 + f, o + 29, 174 - 2 * f, 5, "#433942"), t(9 + f, o + 25, 7, 4, r), t(176 - f, o + 25, 7, 4, r);
        } t(73, 81, 48, 11, "#382b30"), t(77, 83, 40, 2, r), t(87, 87, 20, 2, r), t(69, 137, 55, 3, "#c7b89a"), t(65, 141, 63, 3, "#a69b88"); for (var c = 25; c < 170; c += 138)
            t(c + 4, 77, 2, 12, r), t(c, 89, 10, 15, "#a52d39"), t(c + 3, 90, 3, 12, "#ed9360"), t(c + 4, 104, 2, 7, r); } }; }
    l.shadowOf = function (a) { var e = l.defs[a]; if (!e || g[a] || e.noShadow)
        return null; if (e.h < 18)
        return null; var r = Math.max(4, Math.round(.3 * e.w)); return { rx: r, ry: Math.max(2, Math.round(.36 * r)) }; }, l.clear = function () { l.cache = {}, n = null; }, l.luot = 0, l.lamNongDan = function (a, e, r) { var n, t = [], i = {}; for (n = 0; n < a.length; n++) {
        var d = a[n];
        if (d && d.name && l.defs[d.name]) {
            var s = d.name + "#" + (0 | d.variant);
            i[s] || l.cache[s] || (i[s] = 1, t.push(d));
        }
    } if (!t.length)
        return 0; null != e && null != r && t.sort(function (a, l) { var n = 32 * a.tx - e, t = 32 * a.ty - r, i = 32 * l.tx - e, d = 32 * l.ty - r; return n * n + t * t - (i * i + d * d); }); var o = l.luot, f = 0, h = function () { return "undefined" != typeof performance ? performance.now() : Date.now(); }; return function a() { if (l.luot === o) {
        for (var e = h() + 4; f < t.length;) {
            var r = t[f++];
            try {
                l.get(r.name, r.variant);
            }
            catch (a) { }
            if (h() > e)
                break;
        }
        f < t.length && setTimeout(a, 16);
    } }(), t.length; }, l.donTheoMap = function () { var a = l.luot, e = 0; for (var r in l.luot++, l.cache) {
        var n = l.cache[r];
        (!n || (0 | n.luot) < a) && (delete l.cache[r], e++);
    } return e; }, l.forget = function (a) { if (!a)
        return 0; var e = a + "#", r = 0; for (var n in l.cache)
        0 === n.indexOf(e) && (delete l.cache[n], r++); return r; }, l.defs.tam_gioi_white = M("#b9d4d8", "#ece8d9", "#fbf7df", 2), l.defs.tam_gioi_dark = M("#482331", "#35303d", "#b15b52", 2), l.defs.tam_gioi_hall = M("#35636b", "#c3a37a", "#e6c67e", 2), l.defs.tam_gioi_market = M("#98603e", "#b08b65", "#dec291", 2), l.defs.tam_gioi_lantern = { w: 24, h: 58, ax: 12, ay: 56, variants: 1, draw: function (a) { a.fillStyle = "#493942", a.fillRect(10, 8, 4, 48), a.fillRect(6, 53, 12, 4), a.fillStyle = "#d6aa60", a.fillRect(3, 7, 19, 3), a.fillRect(18, 10, 1, 6), a.fillStyle = "#a52a3e", a.fillRect(13, 15, 10, 16), a.fillStyle = "#f3b16d", a.fillRect(17, 17, 3, 12), a.fillRect(17, 31, 2, 7); } }, l.defs.tam_gioi_cloud = { w: 142, h: 60, ax: 71, ay: 48, variants: 3, noExternal: !0, draw: function (a, r, l) { a.save(), a.globalAlpha = .72; var n = 5 * l; e.ellipse(a, 67 + n, 35, 57, 16, "#d9e2de", null), e.ellipse(a, 42 + n, 27, 29, 19, "#edf1e9", null), e.ellipse(a, 76 + n, 20, 35, 22, "#eef3ed", null), e.ellipse(a, 105 - n, 31, 27, 16, "#dfe7e2", null), e.line(a, 18, 45, 119, 45, "#b6c9c7"), a.restore(); } }, l.defs.tam_tang_spire = { w: 52, h: 112, ax: 26, ay: 108, variants: 2, noExternal: !0, draw: function (a, r, l) { var n = l ? "#58c7b0" : "#e2e8f0"; e.blk(a, 17, 39, 18, 66, "#52677a", "#172334"), e.blk(a, 21, 43, 10, 58, n, "#2f465c"), e.taper(a, 26, 11, 3, 40, 27, "#0e7490", "#0f2a3d"), e.line(a, 11, 39, 41, 39, "#facc15"), e.line(a, 16, 63, 36, 63, "#facc15"), e.r(a, 23, 70, 6, 15, "#143046"), e.dot(a, 25, 28, "#fff7ad"); } }, l.defs.tam_tang_chain = { w: 132, h: 38, ax: 66, ay: 25, variants: 2, noExternal: !0, draw: function (a, r, l) { for (var n = 4; n < 128; n += 8) {
            var t = Math.round(Math.sin(n / 132 * Math.PI) * (l ? 12 : 8));
            e.ellipse(a, n, 8 + t, 5, 3, "#b45309", "#4c2a12"), e.dot(a, n - 1, 6 + t, "#f59e0b");
        } } }, l.defs.tam_tang_wind = { w: 62, h: 96, ax: 31, ay: 88, variants: 3, noExternal: !0, draw: function (a, r, l) { a.save(), a.globalAlpha = .78; for (var n = 12; n < 82; n += 11) {
            var t = Math.round(12 * Math.sin(.18 * (n + 9 * l)));
            e.line(a, 31 + t, n, 31 - t, n + 8, n % 22 ? "#38bdf8" : "#a7f3d0");
        } e.ellipse(a, 31, 85, 24, 7, "#278aac", "#dffcff"), e.ellipse(a, 31, 83, 13, 4, "#b7f9ed", null), a.restore(); } }, l.defs.tam_tang_rift = { w: 104, h: 104, ax: 52, ay: 88, variants: 2, noExternal: !0, draw: function (a, r, l) { a.save(), a.globalAlpha = .82; for (var n = ["#8b5cf6", "#38bdf8", "#e879f9"], t = 0; t < 11; t++) {
            var i = 8 + 7 * t, d = Math.round(18 * Math.sin(1.8 * t + l));
            e.line(a, 52 + d, i, 52 - d, i + 12, n[t % n.length]), e.dot(a, 30 + (44 * r() | 0), i + 3, "#eafcff");
        } a.restore(); } }, l.defs.tam_tang_cable = { w: 126, h: 72, ax: 63, ay: 61, variants: 1, noExternal: !0, draw: function (a) { for (var r = 3; r < 123; r++) {
            var l = 8 + Math.round(27 * Math.sin(r / 126 * Math.PI));
            e.dot(a, r, l, r % 5 ? "#684522" : "#c17b33");
        } e.line(a, 51, 35, 51, 53, "#33271f"), e.line(a, 75, 35, 75, 53, "#33271f"), e.blk(a, 48, 52, 30, 13, "#74452a", "#241a18"), e.r(a, 53, 55, 20, 6, "#aa7040"); } }, l.defs.tam_tang_bone = { w: 176, h: 84, ax: 88, ay: 79, variants: 2, noExternal: !0, draw: function (a, r, l) { var n = l ? "#c9b991" : "#dfd2ac", t = "#665d50"; e.ellipse(a, 134, 49, 29, 25, n, t), e.ellipse(a, 143, 45, 13, 11, "#18181b", t); for (var i = 0; i < 5; i++)
            e.taper(a, 117 + 13 * i, 64, 8, 2, 17, n, t); for (e.fatLine(a, 19, 65, 118, 51, 8, n), i = 0; i < 7; i++)
            e.line(a, 34 + 12 * i, 61, 28 + 12 * i, 37 - i % 2 * 7, t), e.fatLine(a, 33 + 12 * i, 59, 28 + 12 * i, 39 - i % 2 * 7, 4, n); } };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #90: lineCap, TamGioiSky, tgt_lau_ngoc, tgt_dinh_ngoc
// ============================================================================
!function (a) {
    "use strict";
    var r = a.Pixel, e = a.Tileset, l = a.ObjectArt, n = "#eaf7ff", t = "#ffffff", f = "#8daecb", i = "#5d7896", d = "#f6cf68", o = "#64748b", s = "#94a3b8", b = "#3f4b5c", c = "#78350f", v = "#fbbf24", u = "#0f172a", h = "#3f3f46", g = "#a78bfa", p = "thien_dao_khuyet", w = {}, _ = [{ sx: 33, sy: 266, sw: 631, sh: 242 }, { sx: 703, sy: 260, sw: 687, sh: 272 }, { sx: 1418, sy: 209, sw: 733, sh: 342 }], x = [[7, -.6, 0, .72, 1], [20, -1.5, 1, .64, .86], [34, -.2, 2, .7, .94], [49, -1.3, 0, .66, 1.08], [64, -.4, 2, .72, .92], [79, -1.6, 1, .64, 1.05], [93, -.3, 0, .69, .88]], y = [[3, 12, 2, .18, .72], [18, 13.4, 0, .15, .66], [36, 11.8, 1, .17, .78], [53, 13.3, 2, .16, .7], [70, 12.1, 0, .18, .74], [87, 13.6, 1, .15, .62]];
    function k(e, l, n, t, f, i, d, o) { var s = a.CONFIG.TILE, b = _[d[2] % _.length], c = Math.round(.5 * b.sw), v = Math.round(.5 * b.sh), u = (l.data.width || 100) * s + c, h = 2.6 * Math.max(0, o || 0) * d[4] % u, g = ((d[0] * s - h + c / 2) % u + u) % u - c / 2, p = d[1] * s, x = Math.round(g - n - c / 2), y = Math.round(p - t - v / 2); if (!(x + c < -16 || x > f + 16 || y + v < -16 || y > i + 16)) {
        var k = a.Assets && a.Assets.get ? a.Assets.get("assets/objects/tam_gioi_clouds.png") : null;
        k ? (e.save(), e.globalAlpha = d[3], e.drawImage(k, b.sx, b.sy, b.sw, b.sh, x, y, c, v), e.restore()) : function (a, e, l, n, t, f, i, d) { var o = function (a, e, l, n) { var t = (a = Math.max(96, Math.round(a))) + ":" + (e = Math.max(42, Math.round(e))) + ":" + l + ":" + n; if (w[t])
            return w[t]; var f = document.createElement("canvas"); f.width = a, f.height = e; var i = f.getContext("2d"); i.imageSmoothingEnabled = !1; var d = n ? "#8ebed8" : "#9cc9e1", o = n ? "#d6eff9" : "#e2f5fb", s = 10 + l % 7; r.ellipse(i, .5 * a, .66 * e, .44 * a, .24 * e, d, null), r.ellipse(i, .48 * a, .55 * e, .47 * a, .25 * e, o, null); for (var b = 0; b < s; b++) {
            var c = .71 * l + 2.399 * b, v = a * (.1 + b / Math.max(1, s - 1) * .8) + Math.sin(c) * a * .045, u = e * (.48 + .16 * Math.sin(1.73 * c)), h = a * (.065 + (l + 7 * b) % 9 * .006), g = e * (.19 + (l + 5 * b) % 7 * .018);
            r.ellipse(i, v, u + .07 * e, 1.05 * h, g, d, null), r.ellipse(i, v, u, h, g, o, null), r.ellipse(i, v - .18 * h, u - .22 * g, .62 * h, .48 * g, "#ffffff", null);
        } for (b = 0; b < 8; b++) {
            var p = a * (.14 + .105 * b) + 7 * Math.sin(l + b), _ = a * (.055 + b % 3 * .012);
            r.ellipse(i, p, e * (.75 + b % 2 * .06), _, .08 * e, b % 2 ? "#b9deec" : "#cae8f2", null);
        } return w[t] = f, f; }(n, t, f, d); a.save(), a.globalAlpha = i, a.drawImage(o, Math.round(e - o.width / 2), Math.round(l - o.height / 2)), a.restore(); }(e, g - n, p - t, c, v, 400 + d[2], d[3], d[2] % 2);
    } }
    var m = [[-2, 0, .88], [1, -1, 1.02], [3, 1, .82], [-1, 2, 1.12], [2, -2, .94], [0, 1, 1.18]], M = {};
    function T(a, e) { var l = a + ":" + e; if (M[l])
        return M[l]; var n = document.createElement("canvas"); n.width = 48, n.height = 48; var t = n.getContext("2d"); t.imageSmoothingEnabled = !1; var f = m[e]; function i(a, e, l, n, f) { r.ellipse(t, a, e + 2, 1.08 * l, 1.05 * n, "rgba(111,175,207,0.42)", null), r.ellipse(t, a, e, l, n, f ? "rgba(250,254,255,0.88)" : "rgba(210,237,247,0.84)", null), r.ellipse(t, a - .16 * l, e - .22 * n, .55 * l, .42 * n, "rgba(255,255,255,0.72)", null); } function d(a, r) { for (var l = 0; l < 3; l++)
        i(12 + 12 * l + f[0] * (l - 1), a + r * (f[1] + l % 2 * 2), (7 + (e + l) % 3 * 2) * f[2], 4 + (e + l) % 2 * 2, 1 === l); } function o(a, r) { for (var l = 0; l < 3; l++) {
        var n = 12 + 12 * l + f[1] * (l - 1);
        i(a + r * (f[0] + l % 2 * 2), n, 4 + (e + l) % 2 * 2, (7 + (e + l) % 3 * 2) * f[2], 1 === l);
    } } function s(a, l) { var n = -l, i = 4 + e % 3, d = a + n * (i + f[1]), o = a + n * (i + 3 - f[1]), s = a + n * (i + 1 + .45 * f[0]); t.beginPath(), t.moveTo(5, d), t.bezierCurveTo(14, o, 20, s, 27, o), t.bezierCurveTo(34, d, 39, s, 44, o), t.strokeStyle = "#506b7b", t.lineWidth = 7, t.lineCap = "round", t.stroke(), t.strokeStyle = "#a9c4cc", t.lineWidth = 2, t.stroke(); for (var b = 0; b < 3; b++) {
        var c = 10 + 13 * b + (e + b) % 3 - 1, v = (1 === b ? s : d) + 2 * n;
        r.ellipse(t, c, v, 3 + (b + e) % 3, 2 + b % 2, "#78939d", "#405b6b");
    } } function b(a, l) { var n = -l, i = 4 + e % 3, d = a + n * (i + f[0]), o = a + n * (i + 3 - f[0]), s = a + n * (i + 1 + .45 * f[1]); t.beginPath(), t.moveTo(d, 5), t.bezierCurveTo(o, 14, s, 20, o, 27), t.bezierCurveTo(d, 34, s, 39, o, 44), t.strokeStyle = "#506b7b", t.lineWidth = 7, t.lineCap = "round", t.stroke(), t.strokeStyle = "#a9c4cc", t.lineWidth = 2, t.stroke(); for (var b = 0; b < 3; b++) {
        var c = 10 + 13 * b + (e + b) % 3 - 1, v = (1 === b ? s : d) + 2 * n;
        r.ellipse(t, v, c, 2 + b % 2, 3 + (b + e) % 3, "#78939d", "#405b6b");
    } } return 1 & a && (s(8, -1), d(8, -1)), 2 & a && (s(40, 1), d(40, 1)), 4 & a && (b(8, -1), o(8, -1)), 8 & a && (b(40, 1), o(40, 1)), 1 & a && 4 & a && i(7, 7, 9 + e % 3, 8, !0), 1 & a && 8 & a && i(41, 7, 8 + e % 3, 9, !0), 2 & a && 4 & a && i(7, 41, 9 + e % 2, 8, !1), 2 & a && 8 & a && i(41, 41, 8 + e % 2, 9, !1), M[l] = n, n; }
    function E(a, e, l, n, t, f, i, d) { var o = Math.max(6, .42 * n); r.taper(a, e, l, o, n, t, f, d), r.r(a, e - o / 2, l, o, 2, i); var s = n / 2; r.r(a, e - s - 4, l + t - 3, 6, 3, f), r.r(a, e - s - 5, l + t - 6, 3, 4, i), r.r(a, e + s - 2, l + t - 3, 6, 3, f), r.r(a, e + s + 2, l + t - 6, 3, 4, i); for (var b = 1; b < 5; b++) {
        var c = b / 5, v = o + (n - o) * c;
        r.r(a, e - v / 2, l + t * c, v, 1, d);
    } }
    a.TamGioiSky = { drawBack: function (e, l, n, t, f, i, d) { if (l && l.data) {
            var o = a.CONFIG.TILE;
            if (l.data.id !== p)
                ;
            else {
                var s = e.createLinearGradient(0, 0, 0, i);
                s.addColorStop(0, "#69b9ef"), s.addColorStop(.48, "#9bd4f3"), s.addColorStop(1, "#d8eef7"), e.fillStyle = s, e.fillRect(0, 0, f, i), e.save(), e.globalAlpha = .18, r.ellipse(e, 84 * o - n, 2 * o - t, 110, 110, "#fff7c7", null), e.restore();
                for (var b = 0; b < x.length; b++)
                    k(e, l, n, t, f, i, x[b], d);
            }
        } }, drawEdges: function (r, e, l, n, t, f) { if (a.DaiTanArt && a.DaiTanArt.draw(r, e, l, n, t, f), e && e.data) {
            var i = a.CONFIG.TILE, d = e.data, o = Math.max(0, Math.floor(l / i) - 2), s = Math.max(0, Math.floor(n / i) - 2), b = Math.min(d.width - 1, Math.ceil((l + t) / i) + 2), c = Math.min(d.height - 1, Math.ceil((n + f) / i) + 2);
            if (d.id === p) {
                if (a.ThienDaoArt && a.ThienDaoArt.dangDung(e))
                    return;
                function x(a, r) { return a < 0 || r < 0 || a >= d.width || r >= d.height || "." === (d.ground[r] || "").charAt(a); }
                for (var v = s; v <= c; v++)
                    for (var u = d.ground[v] || "", h = o; h <= b; h++) {
                        var g = u.charAt(h);
                        if ("k" === g || "j" === g) {
                            var w = (x(h, v - 1) ? 1 : 0) | (x(h, v + 1) ? 2 : 0) | (x(h - 1, v) ? 4 : 0) | (x(h + 1, v) ? 8 : 0);
                            if (w) {
                                var _ = T(w, a.Utils.hash2(h + 317, v + 761) % m.length);
                                r.drawImage(_, Math.round(h * i - l - 8), Math.round(v * i - n - 8));
                            }
                        }
                    }
                return;
            }
        } }, drawFront: function (r, e, l, n, t, f, i) { if (e && e.data)
            if (a.CONFIG.TILE, e.data.id !== p)
                "u_uynh_vuc" === e.data.id && a.UUynhVucArt && a.UUynhVucArt.drawFront && a.UUynhVucArt.drawFront(r, e, l, n, t, f, i);
            else {
                if (a.ThienDaoArt && a.ThienDaoArt.dangDung(e))
                    return void a.ThienDaoArt.drawFront(r, e, l, n, t, f, i);
                for (var d = 0; d < y.length; d++)
                    k(r, e, l, n, t, f, y[d], i);
            } } }, e.addTile("tgt_may", 1, function (a, r, e) { a.clearRect(r, e, 32, 32); }), e.addTile("tgt_davoi", 1, function (a, e, l, n) { r.r(a, e, l, 32, 32, "#9aa3ae"), r.noise(a, e, l, 32, 32, n, ["#b3bcc6", "#7c858f"], .2); for (var t = 0; t < 3; t++) {
        var f = l + 5 + (22 * n() | 0);
        r.r(a, e, f, 32, 1, "#7c858f"), r.r(a, e, f + 1, 32, 1, "#aab3bd");
    } for (t = 0; t < 4; t++)
        r.dot(a, e + (31 * n() | 0), l + (31 * n() | 0), "#6c757f"); }), e.addTile("tgt_vachden", 1, function (a, e, l, n) { r.r(a, e, l, 32, 32, "#0a070b"), r.blk(a, e + 2, l + 2, 28, 28, "#120d14", "#2b111b"), r.r(a, e + 3, l + 26, 26, 4, "#070509"), r.noise(a, e + 3, l + 3, 26, 22, n, ["#1f151f", "#09070c"], .26); for (var t = 0; t < 2; t++) {
        var f = e + 4 + (22 * n() | 0), i = l + 5 + (17 * n() | 0);
        r.line(a, f, i, f + 3 + (5 * n() | 0), i + 3 + (4 * n() | 0), "#3f1b27");
    } if (n() > .35) {
        var d = e + 4 + (22 * n() | 0), o = l + 6 + (17 * n() | 0);
        r.line(a, d, o, d + 3, o + 5, "#7f1d1d"), r.dot(a, d + 1, o + 2, "#f97316");
    } }), e.addTile("tgt_cauxich", 1, function (a, e, l) { r.r(a, e, l, 32, 32, "#9aa6b8"), r.r(a, e, l + 10, 32, 12, "#8794a8"); for (var n = 0; n < 5; n++) {
        var t = l + 3 + 6 * n;
        r.r(a, e + 1, t, 30, 4, "#7a5a30"), r.r(a, e + 1, t, 30, 1, "#96733f"), r.r(a, e + 1, t + 3, 30, 1, "#4a3419");
    } for (var f = 0; f < 2; f++) {
        var i = f ? e + 27 : e + 1;
        r.r(a, i, l, 4, 32, "#4a3419");
        for (var d = 0; d < 5; d++)
            r.blk(a, i, l + 7 * d, 4, 5, "#8a6a33", "#3a2a12"), r.r(a, i + 1, l + 7 * d + 1, 1, 3, "#b09055");
    } }), e.addTile("tgt_caotreo", 1, function (a, e, l, n) { r.r(a, e, l, 32, 32, "rgba(0,0,0,0)"), r.r(a, e + 2, l, 3, 32, "#6b5533"), r.r(a, e + 27, l, 3, 32, "#6b5533"); for (var t = 0; t < 5; t++) {
        var f = l + 2 + 6 * t + (2 * n() | 0), i = (3 * n() | 0) - 1;
        r.blk(a, e + 3 + i, f, 26, 4, "#8a6740", "#4a3520"), r.r(a, e + 3 + i, f, 26, 1, "#a67f4f");
    } }), l.defs.tgt_lau_ngoc = { w: 168, h: 116, ax: 84, ay: 116, variants: 3, draw: function (a, e, l) { var o = 104 + 6 * l; r.blk(a, 84 - o / 2, 58, o, 46, n, i); for (var s = 0; s < 4; s++) {
            var b = 84 - o / 2 + 10 + s * ((o - 20) / 3);
            r.r(a, b - 3, 58, 6, 46, t), r.r(a, b - 3, 58, 2, 46, f);
        } r.blk(a, 70, 74, 28, 30, "#5b6b80", i), r.r(a, 70, 74, 28, 2, d), E(a, 84, 18, 150, 42, n, t, f), E(a, 84, 4, 78, 20, n, t, f), r.r(a, 82, 0, 4, 6, d), r.r(a, 40, 104, 88, 4, f), r.r(a, 46, 108, 76, 4, i), r.noise(a, 84 - o / 2, 58, o, 46, e, [t, f], .06); } }, l.defs.tgt_dinh_ngoc = { w: 112, h: 82, ax: 56, ay: 82, variants: 4, noExternal: !0, draw: function (a, e, l) { var o = 56 + 4 * l; r.ellipse(a, 56, 76, 34, 7, "rgba(23,48,74,0.28)", null), r.blk(a, 56 - o / 2, 40, o, 30, "#cfe6e5", i); for (var s = 0; s < 3; s++) {
            var b = 56 - o / 2 + 8 + s * ((o - 16) / 2);
            r.r(a, b - 2, 40, 4, 30, t), r.r(a, b - 2, 40, 1, 30, f);
        } r.blk(a, 46, 52, 20, 18, "#536b83", "#31475d"), r.r(a, 44, 38, 24, 2, d), E(a, 56, 18, 84, 25, n, t, f), E(a, 56, 7, 48, 14, n, t, f), r.r(a, 54, 1, 4, 7, d), r.r(a, 28, 70, 56, 3, f); var c = ["#e8b65c", "#8bd0d4", "#d98b87", "#b7d98b"][l]; r.r(a, 17, 30, 2, 41, "#70543a"), r.r(a, 19, 32, 18, 10, c), r.r(a, 20, 33, 16, 2, "#fff5d3"), r.noise(a, 56 - o / 2, 40, o, 30, e, [t, f], .05); } }, l.defs.tgt_hanh_lang = { w: 176, h: 48, ax: 88, ay: 48, variants: 3, noExternal: !0, draw: function (a, e, l) { var n = 1 === l ? "#b7d3de" : "#dbe9e5"; r.ellipse(a, 88, 42, 76, 5, "rgba(23,48,74,0.20)", null), r.r(a, 8, 24, 160, 12, "#b8cfcf"), r.r(a, 8, 24, 160, 3, "#f3fff1"), r.r(a, 8, 34, 160, 3, "#718ba1"); for (var t = 0; t < 9; t++) {
            var f = 14 + 19 * t;
            r.r(a, f, 11, 3, 29, n), r.r(a, f + 1, 9, 1, 5, d);
        } for (r.line(a, 9, 14, 167, 14, n), r.line(a, 9, 20, 167, 20, "#7896ab"), t = 0; t < 4; t++) {
            var i = 32 + (112 * e() | 0);
            r.ellipse(a, i, 43, 8, 3, "rgba(226,244,255,0.38)", null);
        } } }, l.defs.tgt_bia_quai = { w: 40, h: 68, ax: 20, ay: 68, variants: 8, draw: function (a, e, l) { r.ellipse(a, 20, 63, 15, 5, "rgba(15,23,42,0.30)", null), r.blk(a, 6, 52, 28, 10, s, u), r.r(a, 7, 53, 26, 2, "#c3ccd6"), r.taper(a, 20, 14, 16, 24, 38, o, u), r.taper(a, 20, 14, 12, 19, 38, s, null); for (var n = 0; n < 3; n++) {
            var t = 22 + 8 * n;
            l >> n & 1 ? (r.r(a, 12, t, 7, 3, v), r.r(a, 22, t, 7, 3, v)) : r.r(a, 12, t, 17, 3, v);
        } r.blk(a, 14, 6, 12, 8, "#c9d3de", u), r.r(a, 17, 2, 6, 5, v); } }, l.defs.tgt_pho_lau = { w: 176, h: 96, ax: 88, ay: 96, variants: 4, draw: function (a, e, l) { var n = 88 + 16 * l, t = 88 - n / 2; r.blk(a, t, 54, n, 34, "#7d8792", "#454e59"), r.noise(a, t, 54, n, 34, e, ["#98a2ad", "#5d6672"], .16), r.blk(a, t + 4, 36, n - 8, 20, "#8a6740", "#412d18"); for (var f = 0; f < 4; f++) {
            var i = t + 12 + f * ((n - 32) / 3);
            r.blk(a, i, 40, 12, 11, "#2f3a48", "#5b4326"), r.r(a, i + 1, 41, 10, 4, "#4a5a6d");
        } r.blk(a, 78, 66, 20, 22, "#3a4450", "#242c36"), r.r(a, 78, 66, 20, 2, v), E(a, 88, 8, n + 26, 30, "#5b6675", "#8d99a8", "#2b333d"); var d = ["#c2410c", "#0e7490", "#7c2d12", "#4d7c0f"][l]; r.r(a, t + 6, 38, 3, 22, "#412d18"), r.r(a, t + 9, 40, 12, 9, d), r.r(a, t + 6, 86, n - 12, 3, "#5d6672"); } }, l.defs.tgt_dai_dien = { w: 360, h: 200, ax: 180, ay: 200, variants: 1, draw: function (a, e) { r.blk(a, 52, 112, 256, 74, "#e2e8f0", b); for (var l = 0; l < 8; l++) {
            var n = 68 + 32 * l;
            r.r(a, n - 4, 112, 8, 74, "#f6f9fc"), r.r(a, n - 4, 112, 3, 74, o);
        } r.blk(a, 152, 132, 56, 54, "#43506a", u), r.r(a, 152, 132, 56, 3, v), r.ellipse(a, 180, 108, 74, 40, "rgba(251,191,36,0.20)", null), r.ellipse(a, 180, 108, 58, 30, "rgba(255,232,150,0.28)", null), E(a, 180, 54, 300, 58, v, "#ffe9a6", c), E(a, 180, 22, 158, 36, v, "#ffe9a6", c), E(a, 180, 4, 70, 20, v, "#ffe9a6", c), r.r(a, 176, 0, 8, 8, "#fff3c4"), r.r(a, 40, 186, 280, 5, s), r.r(a, 50, 191, 260, 5, o), r.r(a, 60, 196, 240, 4, b), r.noise(a, 52, 112, 256, 74, e, ["#ffffff", s], .05); } }, l.defs.tgt_tru_thap = { w: 72, h: 216, ax: 36, ay: 216, variants: 2, draw: function (a, e, l) { r.taper(a, 36, 24, 20, 40, 192, i, "#3b4657"), r.taper(a, 36, 24, 14, 30, 192, s, null); for (var o = 0; o < 9; o++) {
            var b = o / 9, c = 20 + 20 * b;
            r.r(a, 36 - c / 2, 24 + 192 * b, c, 2, "#4d5a6d");
        } for (o = 0; o < 3; o++)
            E(a, 36, 34 + 56 * o, 56 - 4 * o, 16, n, t, f); E(a, 36, 8, 44, 18, d, "#ffe9a6", "#a8733d"), r.r(a, 34, 0, 4, 10, d), r.noise(a, 26, 40, 20, 170, e, [f, "#4d5a6d"], .08 + .02 * l); } }, l.defs.tgt_khi_bong = { w: 72, h: 140, ax: 36, ay: 140, variants: 3, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 36, 132, 26, 8, "rgba(56,189,248,0.22)", null), r.ellipse(a, 36, 132, 17, 5, "rgba(167,243,208,0.30)", null); for (var n = 0; n < 34; n++) {
            var t = n / 34, f = 26 - 12 * t + 3 * Math.sin(.9 * n + l), i = 130 - 3.7 * n, d = .3 - .24 * t;
            r.r(a, 36 - f / 2, i, f, 3, "rgba(56,189,248," + d.toFixed(3) + ")"), n % 3 == 0 && r.r(a, 36 - f / 4, i, f / 2, 2, "rgba(216,247,255," + (d + .16).toFixed(3) + ")");
        } for (n = 0; n < 7; n++) {
            var o = 36 + (22 * e() | 0) - 11, s = 20 + (100 * e() | 0);
            r.dot(a, o, s, "#d8f7ff"), r.dot(a, o + 1, s + 1, "#a7f3d0");
        } } }, l.defs.tgt_van_son = { w: 224, h: 236, ax: 112, ay: 224, variants: 4, noExternal: !0, draw: function (a, e, l) { function n(r, e) { a.beginPath(), a.moveTo(r[0][0], r[0][1]); for (var l = 1; l < r.length; l++)
            a.lineTo(r[l][0], r[l][1]); a.closePath(), a.fillStyle = e, a.fill(); } function t(e, l, t, f, i) { var d = l - t; n([[e - f, l], [e - .72 * f, l - .3 * t], [e - .48 * f, l - .38 * t], [e - .23 * f, l - .73 * t], [e + i, d], [e + .22 * f, l - .7 * t], [e + .48 * f, l - .52 * t], [e + .72 * f, l - .24 * t], [e + f, l]], "#44677b"), n([[e - f, l], [e - .48 * f, l - .38 * t], [e + i, d], [e - 2, l - .38 * t], [e + .08 * f, l]], "#7398a6"), n([[e + i, d], [e + .22 * f, l - .7 * t], [e + .48 * f, l - .52 * t], [e + .2 * f, l]], "#2f5369"), n([[e + i, d], [e - .13 * f, l - .73 * t], [e - .01 * f, l - .77 * t], [e + .1 * f, l - .65 * t], [e + .2 * f, l - .7 * t]], "#d9edf0"); for (var o = 0; o < 4; o++) {
            var s = l - t * (.14 + .13 * o), b = f * (.64 - .08 * o);
            r.line(a, e - b, s, e + .72 * b, s - 5, "rgba(190,220,225,0.48)");
        } } function f(e, l, n, t) { r.r(a, e - Math.max(1, .1 * n), l, Math.max(2, .2 * n), .65 * n, "#60482f"), r.ellipse(a, e, l - .08 * n, .42 * n, .32 * n, "#1f6f62", null), r.ellipse(a, e - .22 * n, l + .12 * n, .38 * n, .3 * n, "#2f8b70", null), r.ellipse(a, e + .2 * n, l + .14 * n, .36 * n, .28 * n, t, null), r.ellipse(a, e - .1 * n, l - .18 * n, .24 * n, .18 * n, "#73bd91", null); } t(53 + 3 * l, 205, 112 + 5 * l, 48, 2 * l - 4), t(166 - 4 * l, 211, 92 + 6 * (3 - l), 44, 5 - l), t(111, 218, 176 - 7 * l, 70, 3 * l - 4); for (var i = ["#3aa978", "#4bb58c", "#278b70", "#65bd83"][l], o = 0; o < 9; o++)
            f(34 + (43 * o + 17 * l) % 155, 155 + (19 * o + 11 * l) % 45, 15 + o % 3 * 4, i); if (1 === l || 3 === l) {
            var s = 46 + 3 * l;
            r.r(a, 105, s + 11, 14, 10, "#dbeff0"), r.r(a, 107, s + 11, 2, 10, "#b48745"), r.taper(a, 112, s, 7, 30, 12, "#e9f7f3", "#7799ab"), r.r(a, 110, s - 4, 4, 5, d);
        } for (o = 0; o < 9; o++) {
            var b = 20 + 23 * o + 8 * Math.sin(2.1 * o + l), c = 205 + o % 3 * 8;
            r.ellipse(a, b, c, 28 + o % 2 * 8, 12 + o % 3 * 3, o % 2 ? "rgba(229,246,250,0.92)" : "rgba(184,222,235,0.86)", null), r.ellipse(a, b - 4, c - 4, 18, 7, "rgba(255,255,255,0.82)", null);
        } } }, l.defs.tgt_tien_thu = { w: 128, h: 142, ax: 64, ay: 134, variants: 4, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 64, 126, 49, 12, "rgba(218,242,248,0.88)", null), r.ellipse(a, 42, 119, 27, 10, "rgba(255,255,255,0.82)", null), r.ellipse(a, 88, 121, 31, 11, "rgba(187,224,237,0.86)", null), r.taper(a, 64, 74, 28 + 3 * l, 76, 50, "#527487", "#294b60"), r.taper(a, 58, 78, 13, 34, 42, "#83a5ad", null); for (var n = 0; n < 3 + l % 2; n++) {
            var t = 35 + 20 * n + l % 2 * 5, f = 70 - n % 2 * 14;
            r.r(a, t - 2, f, 4, 43, "#61472c"), r.ellipse(a, t, f - 8, 22 + n % 2 * 5, 17, "#226f5b", null), r.ellipse(a, t - 8, f, 18, 14, "#32906b", null), r.ellipse(a, t + 9, f + 1, 17, 13, l % 2 ? "#61b680" : "#49a87d", null), r.ellipse(a, t - 5, f - 13, 12, 8, "#91cea0", null);
        } for (n = 0; n < 8; n++) {
            var i = 27 + (29 * n + 13 * l) % 74, d = 35 + (17 * n + 7 * l) % 55;
            r.dot(a, i, d, n % 2 ? "#fff0a8" : "#b8fff0");
        } } }, l.defs.tgt_bo_da_may = { w: 100, h: 42, ax: 50, ay: 36, variants: 6, noExternal: !0, draw: function (a, e, l) { var n = 4 + l % 3; r.ellipse(a, 50, 32, 43, 7, "rgba(57,87,103,0.24)", null); for (var t = 0; t < n; t++) {
            var f = 10 + t * (79 / Math.max(1, n - 1)) + 5 * Math.sin(3 * l + t), i = 22 + (7 * t + 3 * l) % 10, d = 7 + (t + l) % 4 * 2, o = 5 + (2 * t + l) % 3;
            r.ellipse(a, f, i, d, o, "#607f8d", "#385667"), r.ellipse(a, f - 2, i - 2, .55 * d, .38 * o, "#a8c1c5", null), (t + l) % 2 == 0 && (r.r(a, f - 2, i - o - 4, 3, 5, "#347b64"), r.dot(a, f + 2, i - o - 3, "#72b88a"));
        } } }, l.defs.tgt_hang_rao_da = { w: 136, h: 58, ax: 68, ay: 54, variants: 4, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 68, 51, 57, 5, "rgba(41,70,86,0.22)", null), r.r(a, 10, 32, 116, 6, "#d8ebeb"), r.r(a, 10, 32, 116, 2, "#ffffff"), r.r(a, 10, 38, 116, 3, "#6f91a1"); for (var n = 0; n < 5; n++) {
            var t = 11 + 29 * n, f = 17 + (n + l) % 2 * 3;
            r.blk(a, t, f, 8, 31 - (f - 17), "#c7dddd", "#668697"), r.r(a, t + 1, f + 1, 5, 2, "#f6ffff"), r.taper(a, t + 4, f - 5, 3, 12, 6, "#e8f5ef", "#7898a4"), r.r(a, t + 2, 44, 12, 4, "#91aeb5");
        } for (n = 0; n < 4; n++) {
            var i = 25 + 28 * n + l % 2 * 4;
            r.r(a, i, 38, 2, 8, "#397762"), r.dot(a, i - 2, 41, "#72b78d");
        } } }, l.defs.tgt_den_duoc_co = { w: 40, h: 82, ax: 20, ay: 78, variants: 4, animated: !0, fps: 6, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 20, 75, 13, 4, "rgba(38,58,70,0.26)", null), r.blk(a, 11, 68, 18, 7, "#728d98", "#344f5e"), r.r(a, 17, 29, 6, 40, "#765331"), r.r(a, 18, 30, 2, 38, "#b98a48"), r.r(a, 10, 25, 20, 5, "#4b3a2b"), r.r(a, 12, 7, 3, 19, "#7d5b35"), r.r(a, 25, 7, 3, 19, "#7d5b35"), r.r(a, 12, 7, 16, 3, "#d2a454"), r.r(a, 12, 22, 16, 4, "#4b3a2b"); var n = [-2, 1, 2, -1][l % 4]; r.ellipse(a, 20, 17, 10, 12, "rgba(255,183,66,0.22)", null), r.taper(a, 20 + n, 4, 3, 13, 16, "#ffb53f", "#c75c22"), r.taper(a, 20 + n, 8, 2, 7, 9, "#fff1a6", null), r.dot(a, 20 - n, 2 + l % 2, "#fff8cf"); } }, l.defs.tgt_hoa_co_may = { w: 74, h: 38, ax: 37, ay: 34, variants: 6, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 37, 31, 29, 4, "rgba(42,83,70,0.18)", null); for (var n = ["#ffd66b", "#f49aaa", "#a9d8ff", "#d8a7ff", "#ffefad", "#8fe0c2"], t = 0; t < 9; t++) {
            var f = 7 + (19 * t + 11 * l) % 61, i = 19 + (7 * t + 3 * l) % 12, d = 5 + (t + l) % 5;
            r.line(a, f, i + 6, f + 2 * (t % 3 - 1), i - d, "#32785b"), r.line(a, f, i + 1, f - 4, i - 2, "#55a071"), (t + l) % 2 == 0 ? (r.dot(a, f - 1, i - d - 1, n[(l + t) % n.length]), r.dot(a, f + 1, i - d, "#fff6ce")) : r.ellipse(a, f, i - d, 3, 2, "#69b17c", null);
        } } }, l.defs.tgt_thac_may = { w: 80, h: 96, ax: 40, ay: 96, variants: 3, draw: function (a, e, l) { for (var n = 0; n < 7; n++) {
            var t = 12 + (56 * e() | 0), f = 10 + (30 * e() | 0), i = 9 + (8 * e() | 0);
            r.ellipse(a, t, f, i, .66 * i, "rgba(232,238,248,0.85)", null), r.ellipse(a, t - 2, f - 2, .55 * i, .38 * i, "rgba(255,255,255,0.9)", null);
        } for (n = 0; n < 12; n++) {
            var d = 8 + (62 * e() | 0), o = 34 + (12 * e() | 0), s = 18 + (40 * e() | 0), b = (.42 - .02 * n).toFixed(3);
            r.r(a, d, o, 3 + (3 * e() | 0), s, "rgba(214,224,238," + b + ")");
        } r.noise(a, 4, 40, 72, 52, e, ["#dfe6f2", "#b9c4d6"], .05 + .01 * l); } }, l.defs.tgt_da_troi = { w: 44, h: 52, ax: 22, ay: 52, variants: 3, draw: function (a, e, l) { r.ellipse(a, 22, 46, 11, 3, "rgba(139,92,246,0.20)", null); var n = 20 + 3 * l; r.blk(a, 12, n, 20, 14, o, b), r.r(a, 13, n + 1, 18, 4, s), r.noise(a, 12, n, 20, 14, e, [s, b], .2); for (var t = 0; t < 4; t++) {
            var f = 8 + (28 * e() | 0), i = n + 18 + (16 * e() | 0);
            r.dot(a, f, i, "#8b5cf6");
        } for (t = 0; t < 3; t++)
            r.r(a, 14 + 7 * t, n - 8 - t, 2, 6, "rgba(167,139,250,0.55)"); } }, l.defs.tgt_cay_nghieng = { w: 80, h: 60, ax: 40, ay: 60, variants: 3, draw: function (a, e, l) { r.fatLine(a, 12, 46, 62, 22 + 2 * l, 5, "#5a4029"), r.fatLine(a, 12, 46, 62, 22 + 2 * l, 2, "#75563a"); for (var n = 0; n < 3; n++) {
            var t = 26 + 12 * n, f = 40 - 5 * n;
            r.line(a, t, f, t + 8, f - 10, "#5a4029");
        } var i = ["#34d399", "#2f8f6b", "#5fe3ac"]; for (n = 0; n < 22; n++) {
            var d = 34 + (40 * e() | 0), o = 6 + (30 * e() | 0);
            r.r(a, d, o, 4, 3, i[3 * e() | 0]);
        } r.ellipse(a, 58, 20, 16, 12, "rgba(52,211,153,0.18)", null); } }, l.defs.tgt_xuong_thu = { w: 116, h: 72, ax: 58, ay: 72, variants: 3, draw: function (a, e, l) { var n = "#d8d4c8", t = "#a19c8c", f = "#6d6a5e"; r.ellipse(a, 58, 60, 44, 9, "rgba(0,0,0,0.35)", null); for (var i = 0; i < 11; i++) {
            var d = i / 10, o = 12 + 90 * d, s = 46 - 16 * Math.sin(d * Math.PI);
            r.blk(a, o - 4, s - 4, 9, 9, n, f), r.r(a, o - 2, s - 2, 4, 3, "#f2efe6"), i % 2 == 0 && (r.line(a, o, s + 4, o - 6 - l, s + 20, t), r.line(a, o + 1, s + 4, o + 7 + l, s + 20, t));
        } r.blk(a, 4, 34, 22, 18, n, f), r.taper(a, 15, 52, 8, 18, 8, t, f), r.r(a, 8, 39, 5, 5, "#1b1226"), r.r(a, 17, 39, 5, 5, "#1b1226"), r.dot(a, 10, 41, g), r.dot(a, 19, 41, g), r.noise(a, 4, 34, 22, 18, e, [t, "#f2efe6"], .1); } }, l.defs.tgt_den_do = { w: 28, h: 58, ax: 14, ay: 58, variants: 3, draw: function (a, e, l) { r.r(a, 13, 0, 2, 16, "#3f3f46"), r.r(a, 8, 15, 12, 3, h), r.ellipse(a, 14, 30, 9, 12, "#ef4444", "#7f1d1d"), r.ellipse(a, 11, 26, 3, 5, "#f472b6", null), r.r(a, 8, 41, 12, 3, h); for (var n = 0; n < 3; n++)
            r.r(a, 11 + 3 * n, 44, 1, 6 + (4 * e() | 0), "#b91c1c"); r.ellipse(a, 14, 30, 15 + l, 18, "rgba(239,68,68,0.13)", null); } }, l.defs.tgt_nac_da = { w: 112, h: 56, ax: 56, ay: 56, variants: 1, draw: function (a, e) { for (var l = 0; l < 5; l++) {
            var n = 100 - 12 * l;
            r.blk(a, 56 - n / 2, 8 + 9 * l, n, 9, l < 3 ? "#9aa3ae" : "#6b7480", l < 3 ? "#6c757f" : "#3f4b5c"), r.r(a, 56 - n / 2, 8 + 9 * l, n, 2, l < 3 ? "#b3bcc6" : "#7c858f");
        } r.noise(a, 6, 8, 100, 45, e, ["#b3bcc6", "#5b6470"], .12), r.r(a, 30, 52, 52, 4, "#18181b"); } }, l.defs.tgt_cot_cap = { w: 52, h: 80, ax: 26, ay: 80, variants: 2, draw: function (a, e, l) { r.blk(a, 21, 10, 10, 66, "#6d4f2e", "#3a2714"), r.r(a, 22, 10, 3, 66, "#8a6740"), r.line(a, 26, 16, 4 + l, 40, "#6b5533"), r.line(a, 26, 16, 48 - l, 40, "#6b5533"), r.r(a, 14, 22, 24, 4, "#4a3520"), r.blk(a, 10, 74, 32, 6, b, "#25303f"), r.noise(a, 21, 10, 10, 66, e, ["#a07c52", "#4a3520"], .12); } }, l.defs.tgt_cong_thanh = { w: 116, h: 108, ax: 58, ay: 108, variants: 1, draw: function (a, e) { r.blk(a, 8, 34, 22, 74, o, u), r.blk(a, 86, 34, 22, 74, o, u), r.r(a, 9, 34, 20, 3, s), r.r(a, 87, 34, 20, 3, s), r.blk(a, 8, 20, 100, 16, s, u), E(a, 58, 0, 112, 22, v, "#ffe9a6", c), r.blk(a, 40, 22, 36, 12, "#2b3547", v); for (var l = 0; l < 3; l++)
            r.r(a, 45 + 10 * l, 25, 6, 6, v); r.noise(a, 8, 34, 22, 74, e, [s, b], .1), r.noise(a, 86, 34, 22, 74, e, [s, b], .1); } }, l.defs.tgt_thap_canh_ma = { w: 56, h: 170, ax: 28, ay: 165, variants: 3, draw: function (a, e, l) { r.ellipse(a, 28, 160, 24, 6, "rgba(0,0,0,0.5)", null), r.taper(a, 28, 28, 16, 36, 134, "#191222", "#09060d"), r.taper(a, 28, 28, 10, 24, 134, "#261c33", null); for (var n = 0; n < 7; n++) {
            var t = 40 + 16 * n, f = 16 + n / 7 * 20;
            r.r(a, 28 - f / 2, t, f, 2, "#0f0a15"), n % 2 == 0 && (r.dot(a, 27 + (n + l) % 3 * 2 - 2, t - 6, "#dc2626"), r.line(a, 27, t - 8, 29, t - 3, "#7f1d1d"));
        } r.r(a, 14, 26, 28, 4, "#382a47"), r.r(a, 18, 14, 20, 12, "#150f1d"), E(a, 28, 4, 38, 12, "#581223", "#831e36", "#2a0811"); var i = 1 === l ? "#a855f7" : "#06b6d4", d = 1 === l ? "#f3e8ff" : "#cffafe"; r.ellipse(a, 28, 18, 9, 14, "rgba(6,182,212,0.22)", null), r.ellipse(a, 28, 19, 5, 8, i, null), r.dot(a, 28, 17, d); } }, l.defs.tgt_cot_phu_van = { w: 72, h: 152, ax: 36, ay: 144, variants: 4, draw: function (a, e, l) { a.save(), a.scale(2, 2), r.blk(a, 6, 60, 24, 10, "#1c1524", "#0d0912"), r.taper(a, 18, 12, 14, 20, 48, "#261c30", "#100b16"), r.r(a, 11, 10, 14, 3, "#3d2c4d"); var n = l % 2 == 0 ? "#dc2626" : "#a855f7", t = l % 2 == 0 ? "#fca5a5" : "#e9d5ff"; r.r(a, 16, 20, 4, 6, n), r.dot(a, 17, 22, t), r.line(a, 14, 32, 22, 32, n), r.line(a, 18, 30, 18, 42, n), r.dot(a, 16, 48, n), r.dot(a, 19, 52, n), r.line(a, 8, 54, 26, 62, "#57534e"), r.line(a, 26, 56, 8, 64, "#57534e"), a.restore(); } }, l.defs.tgt_cay_kho_ma = { w: 96, h: 86, ax: 48, ay: 82, variants: 4, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 48, 79, 28, 5, "rgba(0,0,0,0.4)", null), r.line(a, 48, 75, 26 + 3 * l, 82, "#1c1917"), r.line(a, 48, 75, 68 - 2 * l, 82, "#1c1917"), r.line(a, 46, 75, 40, 84, "#292524"), r.fatLine(a, 48, 76, 44 + l % 2 * 6, 42, 6, "#1c1917"), r.fatLine(a, 48, 76, 44 + l % 2 * 6, 42, 2, "#44403c"), r.fatLine(a, 45, 46, 22, 26, 4, "#1c1917"), r.line(a, 22, 26, 12, 18, "#292524"), r.line(a, 28, 32, 24, 18, "#1c1917"), r.fatLine(a, 47, 44, 72, 28, 4, "#1c1917"), r.line(a, 72, 28, 86, 18, "#292524"), r.line(a, 64, 34, 76, 20, "#1c1917"), r.fatLine(a, 45, 42, 48 - l % 3 * 4, 12, 3, "#1c1917"), r.line(a, 48, 16, 56, 6, "#292524"); for (var n = l % 2 == 0 ? "#dc2626" : "#a855f7", t = [[20, 24], [26, 18], [14, 16], [74, 26], [84, 16], [54, 8], [48, 14]], f = 0; f < t.length; f++)
            r.dot(a, t[f][0], t[f][1], n); } }, l.defs.tgt_nam_ma_hoa = { w: 70, h: 36, ax: 35, ay: 32, variants: 6, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 35, 30, 26, 4, "rgba(0,0,0,0.3)", null); for (var n = ["#06b6d4", "#a855f7", "#10b981", "#f43f5e", "#8b5cf6", "#38bdf8"], t = n[l % n.length], f = 0; f < 4; f++) {
            var i = 16 + 11 * f + (7 * l + 13 * f) % 9, d = 22 + f % 2 * 5, o = 7 + (l + f) % 4 * 2;
            r.r(a, i - 1, d - o, 2, o, "#475569"), r.ellipse(a, i, d - o, 4 + f % 2, 3, t, null), r.dot(a, i, d - o - 1, "#ffffff");
        } for (var s = 0; s < 3; s++) {
            var b = 22 + 16 * s + (11 * l + 7 * s) % 7, c = 20 + (l + s) % 3 * 4;
            r.line(a, b, c, b - 3, c - 6, "#991b1b"), r.line(a, b, c, b + 3, c - 6, "#991b1b"), r.line(a, b, c, b, c - 8, "#b91c1c"), r.dot(a, b - 4, c - 7, "#ef4444"), r.dot(a, b + 4, c - 7, "#ef4444"), r.dot(a, b, c - 9, "#f87171");
        } } }, l.defs.tgt_vac_ma_hoa = { w: 42, h: 54, ax: 21, ay: 50, variants: 4, animated: !0, fps: 6, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 21, 48, 16, 4, "rgba(0,0,0,0.45)", null), r.r(a, 11, 40, 4, 10, "#1c1917"), r.r(a, 27, 40, 4, 10, "#1c1917"), r.r(a, 19, 42, 4, 8, "#292524"), r.ellipse(a, 21, 35, 14, 10, "#262626", "#0a0a0a"), r.ellipse(a, 21, 28, 13, 5, "#171717", "#404040"), r.ellipse(a, 21, 28, 9, 3, "#7f1d1d", null); var n = [-2, 1, 2, -1][l % 4], t = l % 2 == 0 ? "#a855f7" : "#ef4444", f = l % 2 == 0 ? "#e9d5ff" : "#fef08a"; r.ellipse(a, 21, 22, 10, 12, "rgba(168,85,247,0.22)", null), r.taper(a, 21 + n, 8, 3, 14, 18, t, "#701a75"), r.taper(a, 21 + n, 13, 2, 7, 10, f, null), r.dot(a, 21 - n, 6 + l % 2, "#ffffff"); } }, l.defs.tgt_bo_da_vuc = { w: 92, h: 46, ax: 46, ay: 40, variants: 6, noExternal: !0, draw: function (a, e, l) { r.ellipse(a, 46, 38, 40, 6, "rgba(0,0,0,0.35)", null); for (var n = 4 + l % 3, t = 0; t < n; t++) {
            var f = 14 + t * (64 / Math.max(1, n - 1)) + 4 * Math.sin(2 * l + t), i = 26 + (5 * t + 3 * l) % 8, d = 8 + (t + l) % 4 * 2, o = 6 + (t + l) % 3;
            r.ellipse(a, f, i, d, o, "#181320", "#0a070e"), r.ellipse(a, f - 1, i - 1, .6 * d, .5 * o, "#2e233d", null), (t + l) % 2 == 0 ? (r.dot(a, f, i - 1, "#dc2626"), r.dot(a, f - 1, i - 2, "#ef4444")) : r.dot(a, f, i - 1, "#7e22ce");
        } } };
}(__ns_);

} catch (err) { __loi_(err); }

try {
// ============================================================================
// Module #91: UUynhVucArt, cls, loai, sdfNen
// ============================================================================
!function (a) {
    "use strict";
    var r = "u_uynh_vuc", t = 32, n = 256, o = 2.5, e = a.UUynhVucArt = {};
    function f(a, r, t) { var n = Math.imul(0 | a, 374761393) ^ Math.imul(0 | r, 668265263) ^ Math.imul(40503 + (0 | t), 1274126177); return ((n = Math.imul(n ^ n >>> 13, 1274126177)) ^ n >>> 16) >>> 0; }
    function i(a, r, t) { return f(a, r, t) / 4294967296; }
    function h(a) { return a < 0 ? 0 : a > 1 ? 1 : a; }
    function c(a, r, t) { return a < r ? r : a > t ? t : a; }
    function l(a, r, t) { var n = h((t - a) / (r - a)); return n * n * (3 - 2 * n); }
    var u = 512, v = 511, s = null, M = null, x = null, y = null, m = null, g = null, d = null, w = null;
    function T(a) { for (var r = new Float32Array(u * u), t = 0; t < a.length; t++) {
        for (var n = a[t][0], o = a[t][1], e = u / n, f = new Float32Array(e * e), h = 0; h < f.length; h++)
            f[h] = 2 * i(h, 7 * t + 3, n) - 1;
        for (var c = 0; c < u; c++) {
            var l = c / n, v = 0 | l, s = l - v;
            s = s * s * (3 - 2 * s);
            for (var M = v % e * e, x = (v + 1) % e * e, y = 0; y < u; y++) {
                var m = y / n, g = 0 | m, d = m - g;
                d = d * d * (3 - 2 * d);
                var w = g % e, T = (g + 1) % e, A = f[M + w], b = f[M + T], p = f[x + w], W = f[x + T];
                r[c * u + y] += o * (A + (b - A) * d + (p - A) * s + (A - b - p + W) * d * s);
            }
        }
    } return r; }
    function A(a, r) { return s[(r & v) << 9 | a & v]; }
    function b(a, r) { return M[(r & v) << 9 | a & v]; }
    function p(a, r) { return d[(63 & r) << 6 | 63 & a]; }
    function W(a, r) { return w[(63 & r) << 6 | 63 & a]; }
    var F = 0, H = 0, N = 0, U = 0;
    function _(a, r) { var t = (r & v) << 9 | a & v; F = .125 * x[t], H = y[t], N = m[t], U = g[t]; }
    var I = 0, E = 0, k = new Float32Array(64), P = new Float32Array(64);
    function D(a, r, t, n, o, e) { var f = .25 * (15 & t), i = function (a, r) { var t = (a < 0 ? -a : a) + (r < 0 ? -r : r); if (0 === t)
        return 0; var n = r / t; return a >= 0 ? n < 0 ? 4 + n : n : 2 - n; }(a, r) + f; i >= 4 && (i -= 4); var h = 4 / n, c = i / h | 0, l = (c + .5) * h - f; l < 0 && (l += 4); var u = 16 * l & 63, v = o * (.72 + .1 * (t >> c % 6 * 2 & 3)); I = k[u] * v, E = P[u] * v + e; }
    function q(a, r, t) { var n, o, e, f, i = 1.41421, h = new Float32Array(r * t); for (n = 0; n < h.length; n++)
        h[n] = a[n] ? 0 : 1e9; for (e = 0; e < t; e++)
        for (o = 0; o < r; o++)
            f = h[n = e * r + o], o > 0 && h[n - 1] + 1 < f && (f = h[n - 1] + 1), e > 0 && (h[n - r] + 1 < f && (f = h[n - r] + 1), o > 0 && h[n - r - 1] + i < f && (f = h[n - r - 1] + i), o < r - 1 && h[n - r + 1] + i < f && (f = h[n - r + 1] + i)), h[n] = f; for (e = t - 1; e >= 0; e--)
        for (o = r - 1; o >= 0; o--)
            f = h[n = e * r + o], o < r - 1 && h[n + 1] + 1 < f && (f = h[n + 1] + 1), e < t - 1 && (h[n + r] + 1 < f && (f = h[n + r] + 1), o < r - 1 && h[n + r + 1] + i < f && (f = h[n + r + 1] + i), o > 0 && h[n + r - 1] + i < f && (f = h[n + r - 1] + i)), h[n] = f; return h; }
    function L(a, r, t, n) { var o, e, f, i, h, c, l = new Float32Array(a.length), u = new Float32Array(a.length); for (e = 0; e < t; e++) {
        var v = e * r;
        for (f = 0, i = 0, o = 0; o <= n && o < r; o++)
            f += a[v + o], i++;
        for (o = 0; o < r; o++)
            l[v + o] = f / i, c = o - n, (h = o + n + 1) < r && (f += a[v + h], i++), c >= 0 && (f -= a[v + c], i--);
    } for (o = 0; o < r; o++) {
        for (f = 0, i = 0, e = 0; e <= n && e < t; e++)
            f += l[e * r + o], i++;
        for (e = 0; e < t; e++)
            u[e * r + o] = f / i, c = e - n, (h = e + n + 1) < t && (f += l[h * r + o], i++), c >= 0 && (f -= l[c * r + o], i--);
    } return u; }
    function S(a, r, t) { for (var n = new Uint8Array(a.length), o = 0; o < a.length; o++)
        n[o] = a[o] ? 0 : 1; var e = q(n, r, t), f = q(a, r, t), i = new Float32Array(a.length); for (o = 0; o < i.length; o++)
        i[o] = a[o] ? 4 * -(e[o] - .5) : 4 * (f[o] - .5); return L(L(i, r, t, 1), r, t, 1); }
    !function () { for (var a = 0; a < 64; a++) {
        var r, t, n = (a + .5) / 16;
        n < 1 ? (r = 1 - n, t = n) : r = n < 2 ? -(1 - (t = 2 - n)) : n < 3 ? -(1 + (t = 2 - n)) : 1 + (t = n - 4);
        var o = Math.sqrt(r * r + t * t);
        k[a] = r / o, P[a] = t / o;
    } }();
    var X = 0, R = 0, V = 0;
    function K(a, r, t) { var n = (r + .5) / 4 - .5, o = (t + .5) / 4 - .5, e = Math.floor(n), f = Math.floor(o); R = n - e, V = o - f, e < 0 ? (e = 0, R = 0) : e > a.gw - 2 && (e = a.gw - 2, R = 1), f < 0 ? (f = 0, V = 0) : f > a.gh - 2 && (f = a.gh - 2, V = 1), X = f * a.gw + e; }
    function B(a, r) { var t = a[X], n = a[X + 1], o = a[X + r], e = a[X + r + 1]; return t + (n - t) * R + (o - t) * V + (t - n - o + e) * R * V; }
    var C = [[[0, 2], [7, 3], [12, 6], [15, 10], [20, 14], [27, 17]], [[48, 0], [49, 2], [50, 5]], [[99, 1], [94, 3], [90, 7], [86, 11], [79, 16]], [[34, 12], [31, 15], [28, 18]], [[64, 12], [69, 15], [74, 18]], [[28, 0], [32, 3], [36, 6]], [[55, 0], [58, 3], [61, 6]], [[88, 0], [85, 3], [82, 6]]], G = [{ x: 34, y: 12, dx: -.55, dy: .83 }, { x: 64, y: 12, dx: .62, dy: .78 }, { x: 50, y: 5, dx: 0, dy: 1 }], Q = [{ x: 134.4, w: 15, y0: 152 }, { x: 681.6, w: 13 }, { x: 947.2, w: 12 }, { x: 2284.8, w: 13 }, { x: 2566.4, w: 14 }, { x: 3139.2, w: 11 }, { x: 435.2, w: 4 }, { x: 1417.6, w: 5 }, { x: 1654.4, w: 4 }, { x: 1766.4, w: 5 }, { x: 2451.2, w: 4 }, { x: 2921.6, w: 5 }], O = [{ x: 330, y: -10, w: 78, h: 60, nham: 1 }, { x: 2600, y: -8, w: 86, h: 52 }, { x: 2915, y: 4, w: 52, h: 64 }], j = [{ x: 2050, y: 64, s: 1 }, { x: 498, y: 44, s: .64 }], z = [{ x: 832, y: 10, n: 6, mau: 0 }, { x: 1116, y: 8, n: 6, mau: 1 }, { x: 1428, y: 3, n: 3, mau: 1 }, { x: 2266, y: 4, n: 2, mau: 0 }], J = [{ x: 272, y: 185, rx: 30, ry: 11, mat: 13 }], Y = [{ x0: 38, x1: 42, y0: 0, y1: 5 }];
    function Z(a, r) { switch (a) {
        case "o":
        case "u":
        case "v":
        case "#":
        case "-":
        case "*":
        case "s":
        case "d": return 1;
        case "l": return r >= 9 ? 2 : 3;
        case "L": return 4;
        case ".": return 5;
        default: return 2;
    } }
    function $(a) { !function () { if (!s) {
        s = T([[128, .5], [64, .3], [32, .2]]), M = T([[16, .5], [8, .3], [4, .2]]), function () { var a, r, t = 32, n = new Float32Array(t * t), o = new Float32Array(t * t); for (a = 0; a < t; a++)
            for (r = 0; r < t; r++)
                n[a * t + r] = 16 * (r + .14 + .72 * i(r, a, 11)), o[a * t + r] = 16 * (a + .14 + .72 * i(r, a, 12)); x = new Uint8Array(u * u), y = new Int8Array(u * u), m = new Int8Array(u * u), g = new Uint16Array(u * u); for (var e = new Float32Array(9), h = new Float32Array(9), c = new Int32Array(9), l = 0; l < u; l++)
            for (var v = l / 16 | 0, s = 0; s < u; s++) {
                for (var M = s / 16 | 0, d = 0, w = 1e9, T = 0, A = -1; A <= 1; A++)
                    for (var b = -1; b <= 1; b++) {
                        var p = M + b, W = v + A, F = 0, H = 0;
                        p < 0 ? (p += t, F = -u) : p >= t && (p -= t, F = u), W < 0 ? (W += t, H = -u) : W >= t && (W -= t, H = u);
                        var N = W * t + p;
                        e[d] = n[N] + F, h[d] = o[N] + H, c[d] = N;
                        var U = s + .5 - e[d], _ = l + .5 - h[d], I = U * U + _ * _;
                        I < w && (w = I, T = d), d++;
                    }
                for (var E = e[T], k = h[T], P = 1e9, D = 0; D < d; D++)
                    if (D !== T) {
                        var q = e[D] - E, L = h[D] - k, S = Math.sqrt(q * q + L * L);
                        if (!(S < .001)) {
                            var X = (.5 * (e[D] + E) - (s + .5)) * q / S + (.5 * (h[D] + k) - (l + .5)) * L / S;
                            X < P && (P = X);
                        }
                    }
                var R = l * u + s;
                x[R] = Math.min(255, Math.max(0, Math.round(8 * P))), y[R] = Math.max(-127, Math.min(127, Math.round(s + .5 - E))), m[R] = Math.max(-127, Math.min(127, Math.round(l + .5 - k))), g[R] = 65535 & f(c[T], 77, 5);
            } }(), d = new Float32Array(4096), w = new Float32Array(4096);
        for (var a = 0; a < 4096; a++)
            d[a] = i(a, 5, 91), w[a] = i(a, 6, 92);
    } }(); var r, n, e = a.width, c = a.height, l = e * t, v = c * t, p = { data: a, TW: e, TH: c, W: l, H: v, gw: l / 4, gh: v / 4 }, W = p.cls = new Uint8Array(e * c), F = p.loai = new Uint8Array(e * c); for (n = 0; n < c; n++) {
        var H = a.ground[n] || "";
        for (r = 0; r < e; r++) {
            var N = H.charAt(r);
            W[n * e + r] = Z(N, n), F[n * e + r] = "u" === N ? 1 : "v" === N ? 2 : "#" === N ? 3 : "-" === N ? 4 : 0;
        }
    } Y.forEach(function (a) { for (var r = a.y0; r <= a.y1; r++)
        for (var t = a.x0; t <= a.x1; t++)
            1 === W[r * e + t] && 0 === F[r * e + t] && (F[r * e + t] = 2); }); var U = p.gw, _ = p.gh, I = new Uint8Array(U * _), E = new Uint8Array(U * _); for (n = 0; n < _; n++)
        for (r = 0; r < U; r++) {
            var k = W[(4 * n >> 5) * e + (4 * r >> 5)];
            I[n * U + r] = 1 === k ? 1 : 0, E[n * U + r] = 3 === k || 4 === k ? 1 : 0;
        } p.sdfNen = S(I, U, _), p.sdfNham = S(E, U, _); var P = p.lnh = new Uint8Array(e * c), D = G[2]; for (n = 0; n < c; n++)
        for (r = 0; r < e; r++) {
            for (var q = 0, X = -1; X <= 1 && !q; X++)
                for (var R = -1; R <= 1; R++) {
                    var V = r + R, K = n + X;
                    if (!(V < 0 || K < 0 || V >= e || K >= c || 4 !== W[K * e + V])) {
                        q = Math.abs(V - D.x) <= 4 && Math.abs(K - D.y) <= 2 ? 2 : 1;
                        break;
                    }
                }
            P[n * e + r] = q;
        } p.beX0 = 1e9, p.beX1 = -1, J.forEach(function (a) { p.beX0 = Math.min(p.beX0, Math.floor(a.x - a.rx - 1)), p.beX1 = Math.max(p.beX1, Math.ceil(a.x + a.rx + 1)); }); var B = new Float32Array(e), O = new Uint8Array(e), $ = new Float32Array(e); for (r = 0; r < e; r++) {
        var aa = 0, ra = 0, ta = -1;
        for (n = 0; n < c; n++)
            1 === W[n * e + r] && (aa += (n + .5) * t, ra++, ta = n);
        ra && (B[r] = aa / ra, O[r] = 1, $[r] = (ta + 1) * t);
    } for (r = 0; r < e; r++)
        if (!O[r]) {
            for (var oa = r - 1, ia = r + 1; oa >= 0 && !O[oa];)
                oa--;
            for (; ia < e && !O[ia];)
                ia++;
            B[r] = oa < 0 && ia >= e ? .45 * v : oa < 0 ? B[ia] : ia >= e ? B[oa] : B[oa] + (B[ia] - B[oa]) * (r - oa) / (ia - oa), $[r] = B[r];
        } for (p.chanTroi = new Float32Array(l), p.matHo = new Float32Array(l), r = 0; r < l; r++) {
        var ha = r / t - .5, ca = Math.max(0, Math.min(e - 2, Math.floor(ha))), la = h(ha - ca);
        p.chanTroi[r] = B[ca] + (B[ca + 1] - B[ca]) * la + 10 * A(r, 900);
        var ua = 54 + 30 * A(r >> 1, 311) + 3 * b(r, 57);
        p.matHo[r] = Math.max($[r >> 5] + ua, 404 + 12 * A(r, 1200) + 2 * b(r, 1201));
    } return function (a) { var r = []; C.forEach(function (a, n) { for (var o = 0, e = 0; e < a.length - 1; e++) {
        var f = (a[e][0] + .5) * t, i = (a[e][1] + .5) * t, h = (a[e + 1][0] + .5) * t, c = (a[e + 1][1] + .5) * t, l = Math.sqrt((h - f) * (h - f) + (c - i) * (c - i));
        r.push({ ax: f, ay: i, dx: (h - f) / l, dy: (c - i) / l, len: l, u0: o + 4096 * n }), o += l;
    } }), a.doan = r; }(p), function (a) { a.thac = Q.map(function (r) { var n = Math.round(r.x), o = n >> 5, e = r.y0; if (void 0 === e) {
        e = -1;
        for (var f = a.TH - 1; f >= 0; f--)
            if (1 === a.cls[f * a.TW + o]) {
                e = (f + 1) * t + 3;
                break;
            }
        e < 0 && (e = a.chanTroi[n] + 4);
    } return { x: n, w: r.w, y0: e, y1: a.matHo[n] + 2, lon: r.w >= 10 }; }), a.thacCot = new Int8Array(a.W).fill(-1), a.thac.forEach(function (r, t) { for (var n = Math.ceil(.5 * r.w + 5), o = Math.max(0, r.x - n); o <= Math.min(a.W - 1, r.x + n); o++)
        a.thacCot[o] = t; }); }(p), function (a) { var r, n, e, f = a.gw, i = a.gh, h = new Float32Array(f * i); for (n = 0; n < i; n++)
        for (r = 0; r < f; r++) {
            e = n * f + r;
            var c = 4 * r + 2, l = 4 * n + 2;
            a.sdfNham[e] < -o && !ea(c, l) ? h[e] = 1 : l >= a.matHo[c] ? h[e] = 1.1 : 2 === na(a, c, l) && (h[e] = 1.25);
        } var u = L(L(h, f, i, 2), f, i, 2), v = L(L(h, f, i, 7), f, i, 7), s = L(L(h, f, i, 22), f, i, 22), M = L(L(h, f, i, 5), f, i, 5), x = a.L6 = new Float32Array(f * i * 6); for (a.NW = new Float32Array(f * i), n = 0; n < i; n++)
        for (r = 0; r < f; r++) {
            var y = .85 * u[e = n * f + r] + 1.1 * v[e] + .95 * s[e];
            y /= 1 + .3 * y, a.NW[e] = y;
            var m = 0, g = 1;
            if (r > 0 && r < f - 1 && n > 0 && n < i - 1) {
                var d = M[e + 1] - M[e - 1], w = M[e + f] - M[e - f], T = Math.sqrt(d * d + w * w);
                T > 1e-5 && (m = d / T, g = w / T);
            }
            x[6 * e] = y, x[6 * e + 1] = m, x[6 * e + 2] = g;
        } a.den = [], (a.data.decorations || []).forEach(function (r) { var n = (r.tx + .5) * t, o = (r.ty + 1) * t, e = r.variant || 0; switch (r.name) {
        case "uuv_den_long":
            fa(a, n, o - 30, 60, [1, .16, .18], .65);
            break;
        case "uuv_vac_lua":
            fa(a, n, o - 22, 50, [.7, .26, 1], .55);
            break;
        case "tgt_te_dan_ma":
            fa(a, n, o - 26, 76, e ? [.66, .28, 1] : [1, .2, .22], .5);
            break;
        case "uuv_thap_canh":
            fa(a, n, o - 170, 86, 1 === e ? [.7, .3, 1] : [.2, .85, 1], .8);
            break;
        case "tgt_van_ma_dien":
            fa(a, n, o - 46, 140, [.72, .22, .9], .45);
            break;
        case "tgt_ma_lau":
            fa(a, n, o - 28, 56, 1 === e ? [.7, .3, 1] : 2 === e ? [.25, .8, 1] : [1, .25, .2], .4);
            break;
        case "tgt_u_ma_nhai":
            fa(a, n - 34, o - 86, 60, [1, .2, .2], .55), fa(a, n + 34, o - 86, 60, [1, .2, .2], .55), fa(a, n, o - 150, 70, [1, .55, .25], .55), fa(a, n, o - 210, 60, [1, .55, .25], .45);
            break;
        case "uuv_tinh_the":
            fa(a, n, o - 16, 60, e % 2 ? [.25, .8, 1] : [.72, .3, 1], .75);
            break;
        case "uuv_nam": fa(a, n, o - 8, 36, e % 3 == 1 ? [.3, .9, 1] : e % 3 == 2 ? [1, .35, .8] : [.7, .35, 1], .32);
    } }), j.forEach(function (r) { fa(a, r.x - 17 * r.s, r.y - 6 * r.s, 34 * r.s, [1, .2, .15], .5), fa(a, r.x + 17 * r.s, r.y - 6 * r.s, 34 * r.s, [1, .2, .15], .5), fa(a, r.x, r.y + 66 * r.s, 96 * r.s, [1, .45, .16], .6); }), z.forEach(function (r) { fa(a, r.x, r.y + 6 * r.n, 30 + 4 * r.n, r.mau ? [.7, .3, 1] : [1, .25, .2], .35); }); }(p), p; }
    var aa = 0, ra = 0;
    function ta(a, r, t) { for (var n = 1e18, o = a.doan, e = 0; e < o.length; e++) {
        var f = o[e], i = r - f.ax, h = t - f.ay, c = i * f.dx + h * f.dy;
        c < 0 ? c = 0 : c > f.len && (c = f.len);
        var l = i - f.dx * c, u = h - f.dy * c, v = l * l + u * u;
        v < n && (n = v, aa = f.u0 + c, ra = i * -f.dy + h * f.dx);
    } }
    function na(a, r, t) { var n = a.thacCot[r]; if (n < 0)
        return 0; var o = a.thac[n]; if (t < o.y0 || t >= o.y1)
        return 0; var e = .5 * o.w + b(37 * n + 5, t) * (o.lon ? 1.6 : .8) + Math.min(3, .08 * (t - o.y0)), f = Math.abs(r - o.x); return f <= e - 1 ? 2 : f <= e + .5 ? 1 : 0; }
    var oa = 0;
    function ea(a, r) { for (var t = 0; t < J.length; t++) {
        var n = J[t], o = (a - n.x) / n.rx;
        if (!(o <= -1 || o >= 1)) {
            var e = Math.sqrt(1 - o * o) * n.ry, f = r - n.y;
            if (oa = o, f >= -e && f <= e)
                return 1;
            if (f > e && f <= e + n.mat + 2 * b(a, 7))
                return 2;
        }
    } return 0; }
    function fa(a, r, t, n, o, e) { for (var f = a.gw, i = a.gh, h = a.L6, c = Math.max(0, Math.floor((r - n) / 4)), l = Math.min(f - 1, Math.ceil((r + n) / 4)), u = Math.max(0, Math.floor((t - n) / 4)), v = Math.min(i - 1, Math.ceil((t + n) / 4)), s = u; s <= v; s++)
        for (var M = c; M <= l; M++) {
            var x = 4 * M + 2 - r, y = 1.25 * (4 * s + 2 - t), m = Math.sqrt(x * x + y * y) / n;
            if (!(m >= 1)) {
                var g = (1 - m) * (1 - m) * e, d = 6 * (s * f + M);
                h[d + 3] += o[0] * g, h[d + 4] += o[1] * g, h[d + 5] += o[2] * g;
            }
        } a.den.push({ x: r, y: t, r: n, col: o, k: e }); }
    function ia(a) { var r = parseInt(a.slice(1), 16); return [r >> 16 & 255, r >> 8 & 255, 255 & r]; }
    function ha(a) { return a.map(ia); }
    var ca = { da: { lanh: ha(["#040306", "#09070c", "#100c14", "#18121d", "#211a28", "#2b2233", "#372c40", "#44384f", "#544760", "#665872"]), nong: ha(["#0b0404", "#190706", "#290b08", "#3b100a", "#50170c", "#691f0e", "#852911", "#a53714", "#c64a18", "#e6621e"]) }, nen: { lanh: ha(["#09080b", "#121014", "#1b181d", "#252127", "#302b32", "#3c363e", "#49424b", "#575059", "#665e68", "#776e78"]), nong: ha(["#110605", "#1f0b08", "#2f110a", "#41180c", "#55210e", "#6b2a11", "#843614", "#9f4418", "#bb551d", "#d76a25"]) }, tro: { lanh: ha(["#0b0708", "#140e0f", "#1e1516", "#291d1e", "#352627", "#423030", "#503a3a", "#5f4645", "#6f5351", "#80615e"]), nong: ha(["#120505", "#210907", "#320e09", "#46150b", "#5b1c0d", "#732510", "#8c3013", "#a73c17", "#c34c1c", "#df6022"]) }, xuong: { lanh: ha(["#0e0c0c", "#1b1818", "#2a2625", "#3a3533", "#4c4642", "#5f5852", "#736b63", "#888075", "#9e9587", "#b5ab9a"]), nong: ha(["#140806", "#27100a", "#3b1a0f", "#522516", "#6b321c", "#864124", "#a3532e", "#c0663a", "#dc7b48", "#f49258"]) } }, la = ha(["#150403", "#300805", "#5c0e06", "#962008", "#ce3a0a", "#f26612", "#fc9d2c", "#fed662", "#fff6ce"]), ua = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    function va(a, r, t, n, o) { var e = h(t) * (la.length - 1), f = 0 | e; e - f > function (a, r) { return (ua[(3 & r) << 2 | 3 & a] + .5) / 16; }(n, o) && f < la.length - 1 && f++; var i = la[f]; a[r] = i[0], a[r + 1] = i[1], a[r + 2] = i[2], a[r + 3] = 255; }
    function sa(a, r, t) { var n = A(1.2 * a | 0, 2 * r + 300 | 0), o = A(2.6 * a + 800 | 0, 3.4 * r | 0), e = b(1.4 * a | 0, 1.8 * r + 90 | 0), f = .6 + .2 * n + .1 * o + .05 * e; Math.abs(o - .35 * n) < .04 && (f += .16); var i = A(.35 * a + 2200 | 0, 5.5 * r + 1300 | 0); i < -.22 ? f -= .17 : i > .3 && (f += .07); var c = A(.9 * a + 5e3 | 0, 1.5 * r + 800 | 0) + .15 * e, l = .38 - .46 * h((22 - t) / 22); return c > l ? f = .18 + .06 * e + (c - l < .035 ? .36 : 0) : c > l - .05 && (f = Math.min(f, .44)), t < 4.5 && (f -= .08 * (4.5 - t)), f; }
    function Ma(a, r) { var t = 1.4 * r, n = A(.5 * a | 0, .5 * t + 1500 | 0), o = A(1 * a + 400 | 0, 1.1 * t | 0), e = b(0 | a, t + 60 | 0), f = .64 + .17 * n + .08 * o + .04 * e; Math.abs(o - .3 * n) < .035 && (f += .15); var i = A(.5 * a + 3300 | 0, 3.2 * t + 700 | 0); i < -.24 ? f -= .16 : i > .32 && (f += .06); var h = .85 * A(1 * a + 900 | 0, .8 * t + 2100 | 0) + .25 * o; return h > .4 ? f = .17 + .06 * e : h > .35 ? f = .42 : h > .31 && (f = Math.max(f, .86)), f; }
    function xa(a, r) { var t = .76 + .15 * A(6 * a + 40 | 0, .5 * r | 0) + .06 * b(3 * a | 0, r), n = Math.abs(a) / 16; return t - n * n * .3; }
    function ya(a, r, t, n, o, e, f) { if (t |= 0, !((r |= 0) < 0 || t < 0 || r >= a.W || t >= a.H)) {
        var i = t * a.W + r;
        a.FM[i] = n, a.FV[i] = o < 0 ? 0 : o > 255 ? 255 : 0 | o, a.FN[i] = function (a, r) { return Math.round(7.5 * (c(a, -1, 1) + 1)) << 4 | Math.round(7.5 * (c(r, -1, 1) + 1)); }(e || 0, f || 0);
    } }
    function ma(a, r, t) { var n = r >> 5, o = t >> 5; return n < 0 || o < 0 || n >= a.TW || o >= a.TH ? 0 : a.cls[o * a.TW + n]; }
    function ga(a, r, t, n, o, e, i) { for (var h = .78 * n, c = 65535 & f(i, 3, 7), l = Math.floor(t - h - 1); l <= Math.ceil(t + h + 2); l++)
        for (var u = Math.floor(r - n - 1); u <= Math.ceil(r + n + 1); u++) {
            var v = (u + .5 - r) / n, s = (l + .5 - t) / h, M = v * v + s * s;
            M < 1 ? (D(v, s, c, n > 3 ? 5 : 3, .8, -.05), ya(a, u, l, o, 255 * (e + (M > .7 ? -.08 : 0)), I, E)) : s > .2 && M < 1.7 && a.FM[l * a.W + u] !== o && ya(a, u, l, 4, 150, 0, 0);
        } }
    var da = ["..xxxxx..", ".xxxxxxx.", "xxxxxxxxx", "xo.xxx.ox", "xo.xxx.ox", "xxxx.xxxx", ".xxxxxxx.", "..x.x.x.."];
    function wa(a, r, t, n) { for (var o = 0; o < da.length; o++)
        for (var e = 0; e < 9; e++) {
            var f = da[o].charAt(n ? 8 - e : e), i = r + e - 4, h = t + o - 4;
            "x" === f ? ya(a, i, h, 5, o < 3 ? 235 : 200, .12 * (e - 4), .12 * (o - 3)) : "o" !== f && "." !== f || o >= 3 && o <= 5 && e > 0 && e < 8 && ya(a, i, h, 6, 30, 0, 0);
        } for (var c = -3; c <= 4; c++)
        ya(a, r + c, t + 5, 4, 130, 0, 0); }
    function Ta(a, r, t, n, o) { for (var e = Math.cos(n), f = .6 * Math.sin(n), i = -o / 2; i <= o / 2; i += .5)
        ya(a, r + e * i, t + f * i, 5, 210, 0, -.3), ya(a, r + e * i, t + f * i + 1, 4, 140, 0, 0); [-1, 1].forEach(function (n) { var i = r + e * o / 2 * n, h = t + f * o / 2 * n; ya(a, i, h - 1, 5, 230, 0, -.5), ya(a, i + 1, h, 5, 190, .4, 0), ya(a, i - 1, h, 5, 190, -.4, 0); }); }
    function Aa(a, r, t, n, o) { for (var e = i(o, 9, 81) < .12, f = 4 * (i(o, 8, 81) - .5), h = 0; h < n; h++)
        for (var c = h / n, l = t * Math.pow(1 - c, .9) + (h < 3 ? 1.5 : 0), u = r + f * c * c, v = Math.floor(u - l); v <= Math.ceil(u + l); v++) {
            var s, M, x, y = (v + .5 - u) / Math.max(.8, l);
            y < -1.05 || y > 1.05 || (y < -.3 ? (s = -.7, M = .2, x = .86) : y > .35 ? (s = .75, M = .25, x = .6) : (s = .05, M = .4, x = .96), c > .72 && (M = .85, s *= .4, x = 1), Math.abs(y) > .84 && (x = .16), ya(a, v, h, 2, 255 * (x += .05 * b(3 * v, 3 * h)), s, M));
        } if (e) {
        var m = Math.round(r + f);
        ya(a, m, n, 1, 255, 0, 0), ya(a, m, n + 1, 1, 200, 0, 0), ya(a, m, n + 3 + 7 * o % 5, 1, 170, 0, 0);
    } }
    function ba(a, r) { this.w = a, this.h = r, this.hf = new Float32Array(a * r), this.dac = new Uint8Array(a * r); }
    ba.prototype.elip = function (a, r, t, n, o) { for (var e = Math.max(0, Math.floor(r - n)); e <= Math.min(this.h - 1, Math.ceil(r + n)); e++)
        for (var f = Math.max(0, Math.floor(a - t)); f <= Math.min(this.w - 1, Math.ceil(a + t)); f++) {
            var i = (f + .5 - a) / t, h = (e + .5 - r) / n, c = i * i + h * h;
            if (!(c >= 1)) {
                var l = o * Math.sqrt(1 - c), u = e * this.w + f;
                l > this.hf[u] && (this.hf[u] = l);
            }
        } }, ba.prototype.ong = function (a, r, t, n, o, e, f) { for (var i = t - a, c = n - r, l = i * i + c * c || 1, u = Math.max(o, e), v = Math.max(0, Math.floor(Math.min(r, n) - u)); v <= Math.min(this.h - 1, Math.ceil(Math.max(r, n) + u)); v++)
        for (var s = Math.max(0, Math.floor(Math.min(a, t) - u)); s <= Math.min(this.w - 1, Math.ceil(Math.max(a, t) + u)); s++) {
            var M = ((s + .5 - a) * i + (v + .5 - r) * c) / l, x = a + i * (M = h(M)) - s - .5, y = r + c * M - v - .5, m = Math.sqrt(x * x + y * y), g = o + (e - o) * M;
            if (!(m >= g)) {
                var d = f * Math.sqrt(1 - m / g * (m / g)), w = v * this.w + s;
                d > this.hf[w] && (this.hf[w] = d);
            }
        } }, ba.prototype.khoet = function (a, r, t, n, o, e) { for (var f = Math.max(0, Math.floor(r - n)); f <= Math.min(this.h - 1, Math.ceil(r + n)); f++)
        for (var i = Math.max(0, Math.floor(a - t)); i <= Math.min(this.w - 1, Math.ceil(a + t)); i++) {
            var h = (i + .5 - a) / t, c = (f + .5 - r) / n;
            if (!(h * h + c * c >= 1)) {
                var l = f * this.w + i;
                this.hf[l] = Math.min(this.hf[l], o), e && (this.dac[l] = e);
            }
        } }, ba.prototype.rang = function (a, r, t, n, o) { for (var e = 0; e < n; e++)
        for (var f = t * (1 - e / n) * .5, i = Math.round(r + e * o), h = Math.floor(a - f); h <= Math.ceil(a + f); h++)
            if (!(h < 0 || i < 0 || h >= this.w || i >= this.h)) {
                var c = i * this.w + h;
                this.dac[c] = 3, this.hf[c] = 3 - .1 * e;
            } }, ba.prototype.dong = function (a, r, t, n) { for (var o = this.w, e = this.h, f = this.hf, i = this.dac, h = 0; h < e; h++)
        for (var c = 0; c < o; c++) {
            var l = h * o + c, u = f[l], v = i[l];
            if (!(u <= .05) || v) {
                var s = r + c, M = t + h;
                if (2 === ma(a, s, M)) {
                    var x = .34 * -((c < o - 1 ? f[l + 1] : u) - (c > 0 ? f[l - 1] : u)), y = .34 * -((h < e - 1 ? f[l + o] : u) - (h > 0 ? f[l - o] : u));
                    1 === v ? ya(a, s, M, 6, 22, 0, 0) : 2 === v ? ya(a, s, M, 8, 255, 0, 0) : 3 === v ? ya(a, s, M, 5, 175 + 12 * u, x, y) : 4 === v ? ya(a, s, M, 1, 235, 0, 0) : ya(a, s, M, 2, 255 * (n + .02 * u - (h < e - 1 && f[l + o] <= .05 || c < o - 1 && f[l + 1] <= .05 ? .18 : 0)), x, y);
                }
            }
        } };
    var pa = 0, Wa = 0;
    function Fa(a, r, t, n) { if (n > 8)
        return pa = n, void (Wa = n); var o = n + 2.6 * b(r + 211, t + 97) + 2.2 * A(3 * r, 3 * t); pa = o; var e = a.lnh[(t >> 5) * a.TW + (r >> 5)]; 1 === e ? o += 4 + 5 * Math.max(0, A(2 * r + 77, 2 * t + 33)) + 1.5 * b(3 * r, 3 * t + 5) : 2 === e && (o += 3), Wa = o; }
    function Ha(a, r) { for (; !Na(a, r, 0);)
        ; }
    function Na(r, t, e) { if (r.xong[t])
        return !0; var f = t * n, i = Math.min(r.W, f + n), c = r.H, u = r.W, v = i - f; r.anh[t] || (r.anh[t] = r.ctx.createImageData(v, c), r.cot[t] = f); for (var s = r.anh[t].data, M = r.cSN, x = r.cSL, y = r.cSM, m = r.cNen, g = r.cLen, d = r.cXuong, w = r.cNLen, T = r.cNXuong, W = r.cBe, k = r.cL, P = r.gw, q = r.FM, L = r.FV, S = r.FN, R = r.L6, V = 6 * P, C = r.beX0, G = r.beX1, Q = r.cot[t]; Q < i; Q++) {
        var O;
        if (e && !(1 & Q) && Q > r.cot[t] && Ga() > e)
            return r.cot[t] = Q, !1;
        var j = Q >= C && Q <= G;
        for (O = 0; O < c; O++) {
            K(r, Q, O);
            var z = B(r.sdfNen, P);
            z > -8 && z < 8 && (z += 3 * b(Q + 40, O + 17) + 3.2 * A(2 * Q, 2 * O + 400)), Fa(r, Q, O, B(r.sdfNham, P));
            var J = j ? ea(Q, O) : 0;
            W[O] = J, J && (pa = 9, Wa = 9), M[O] = z, x[O] = pa, y[O] = Wa, m[O] = z < 0 && pa >= 0 && !J ? 1 : 0;
        }
        var Y = -1e5, Z = -1;
        for (O = 0; O < c; O++)
            m[O] ? (Y = O, w[O] = Z < 0 ? 1e4 : O - Z) : (Z = O, w[O] = 0), g[O] = O - Y;
        var $ = 1e5;
        for (Z = -1, O = c - 1; O >= 0; O--)
            m[O] ? ($ = O, T[O] = Z < 0 ? 1e4 : Z - O) : (Z = O, T[O] = 0), d[O] = $ - O;
        var aa = r.chanTroi[Q], ra = r.matHo[Q], ta = !(1 & Q);
        for (O = 0; O < c; O++) {
            var oa = 6 * (O >> 1);
            if (ta && !(1 & O)) {
                K(r, Q, O);
                var fa = 6 * X;
                k[oa] = Ia(R, fa, V, 0), k[oa + 1] = Ia(R, fa, V, 1), k[oa + 2] = Ia(R, fa, V, 2), k[oa + 3] = Ia(R, fa, V, 3), k[oa + 4] = Ia(R, fa, V, 4), k[oa + 5] = Ia(R, fa, V, 5);
            }
            var ia = 4 * (O * v + (Q - f)), ha = x[O];
            if (y[O] < -o)
                s[ia + 3] = 0;
            else {
                var ua = O * u + Q, va = q[ua], sa = ca.da, Ma = 0, xa = null, ya = !1;
                if (qa = 0, ha < 0) {
                    var ma = y[O] + o;
                    2 === r.lnh[(O >> 5) * r.TW + (Q >> 5)] ? (_(5100 + (1.4 * Q | 0), 5100 + (1.4 * O | 0)), ka = .72 + .12 * ((255 & U) / 255 - .5), Pa = 0, Da = -.2, F < .7 && (ka = .36), ma < 1 && (ka = .3, Da = .5), sa = ca.nen) : (_(6100 + (1.1 * Q | 0), 6100 + (1.1 * O | 0)), ka = .3 + (255 & U) / 255 * .1 + .06 * b(Q + 5, O + 9), D(H, N, U, 4, .5, .1), Pa = I, Da = E, ma < 1.3 ? Ma = .62 - .25 * ma : F < .8 && ma < 7 ? Ma = .55 - .05 * ma : p(3 * Q, O) < .03 && (Ma = .45));
                }
                else if (W[O])
                    Ka(Q, O, W[O]);
                else if (m[O])
                    Sa(r, Q, O, w[O], T[O], M[O], ha), sa = La ? ca.tro : ca.nen;
                else {
                    var ga, da = g[O], wa = d[O], Ta = da < 1e4, Aa = wa < 1e4;
                    ga = Aa && !Ta ? 1 : Ta && !Aa ? 2 : Ta && Aa ? da + wa <= 110 ? 3 : da < wa ? 2 : 1 : O < aa ? 1 : 2;
                    var ba = na(r, Q, O);
                    if (2 === ba) {
                        s[ia + 3] = 0;
                        continue;
                    }
                    if (2 === ga) {
                        if (O >= ra + 3) {
                            s[ia + 3] = 0;
                            continue;
                        }
                        O >= ra ? (ka = .3, Pa = 0, Da = .5, Ma = p(Q, 5 * O) < .45 ? .55 + .12 * (O - ra) : .25) : Ra(Q, O, Ta ? da : O - aa, ra - O);
                    }
                    else
                        1 === ga ? Xa(Q, O, Aa ? wa : Math.max(0, aa - O)) : Va(Q, O, da, wa);
                    1 === ba && (ka = .32, Pa = 0, Da = .3, Ma = .45), ha < 7 && (ka *= .8 + .03 * ha);
                }
                if (Ma = Math.max(Ma, qa), va) {
                    var Ha = L[ua] / 255;
                    if (1 === va)
                        Ma = Math.max(Ma, Ha);
                    else if (2 === va || 3 === va || 5 === va) {
                        var Na = S[ua];
                        ka = Ha, Pa = (Na >> 4) / 7.5 - 1, Da = (15 & Na) / 7.5 - 1, sa = 5 === va ? ca.xuong : 3 === va ? sa === ca.tro ? ca.tro : ca.nen : ca.da;
                    }
                    else
                        4 === va ? ka *= Ha : 6 === va ? (ya = !0, ka = Ha) : 7 === va ? xa = S[ua] >> 4 >= 11 ? Ua[1] : Ua[0] : 8 === va && (xa = _a);
                }
                var Ba = k[oa], Ca = k[oa + 1], Qa = k[oa + 2], Oa = k[oa + 3], ja = k[oa + 4], za = k[oa + 5];
                if (ya)
                    s[ia] = 10 + .35 * ka + 30 * Oa, s[ia + 1] = 6 + .2 * ka + 12 * ja, s[ia + 2] = 14 + .45 * ka + 30 * za, s[ia + 3] = 255;
                else if (xa)
                    s[ia] = xa[Q + O & 1][0], s[ia + 1] = xa[Q + O & 1][1], s[ia + 2] = xa[Q + O & 1][2], s[ia + 3] = 255;
                else {
                    var Ja = Pa, Ya = Da, Za = 1 - Ja * Ja - Ya * Ya, $a = Za > 0 ? Math.sqrt(Za) : 0, ar = -.38 * Ja + -.5 * Ya + .78 * $a;
                    ar = ar < 0 ? .28 : .28 + .72 * ar;
                    var rr = .55, tr = (Ja * Ca + Ya * Qa + $a * rr) * (1 / Math.sqrt(Ca * Ca + Qa * Qa + rr * rr));
                    tr = tr < 0 ? .1 : .1 + 1 * tr;
                    var nr = .74 * (.45 + .55 * l(0, 150, O)) * ar, or = Ba * tr;
                    Ea(s, ia, sa, ka * (nr + 1.05 * or), or / (nr + or + 1e-4), Q, O);
                    var er = 140 * ka;
                    if (Oa + ja + za > .01 && (s[ia] = Math.min(255, s[ia] + Oa * er), s[ia + 1] = Math.min(255, s[ia + 1] + ja * er), s[ia + 2] = Math.min(255, s[ia + 2] + za * er)), Ma > 0) {
                        var fr = h(Ma), ir = la[Math.min(8, 3 + (5.4 * fr | 0))];
                        s[ia] = s[ia] * (1 - fr) + ir[0] * fr, s[ia + 1] = s[ia + 1] * (1 - fr) + ir[1] * fr, s[ia + 2] = s[ia + 2] * (1 - fr) + ir[2] * fr;
                    }
                }
            }
        }
    } return a.Palette && a.Palette.tongAnh && a.Palette.tongAnh(r.anh[t].data), r.ctx.putImageData(r.anh[t], f, 0), r.anh[t] = null, r.xong[t] = 1, !0; }
    var Ua = [[ia("#ff5a3a"), ia("#ff9a5a")], [ia("#b26bff"), ia("#dcb0ff")]], _a = [ia("#ff3b1f"), ia("#ffb347")];
    function Ia(a, r, t, n) { var o = a[r + n], e = a[r + 6 + n], f = a[r + t + n], i = a[r + t + 6 + n]; return o + (e - o) * R + (f - o) * V + (o - e - f + i) * R * V; }
    function Ea(a, r, t, n, o, e, f) { var i = 9 * h(n), c = 0 | i; i - c > p(e, f) && c < 9 && c++; var l = 3 * h(o), u = 0 | l; l - u > W(e, f) && u < 3 && u++; var v = u / 3, s = t.lanh[c], M = t.nong[c]; a[r] = s[0] + (M[0] - s[0]) * v, a[r + 1] = s[1] + (M[1] - s[1]) * v, a[r + 2] = s[2] + (M[2] - s[2]) * v, a[r + 3] = 255; }
    var ka = 0, Pa = 0, Da = 0, qa = 0, La = 0;
    function Sa(a, r, t, n, o, e, f) { var i = r >> 5, h = t >> 5, c = a.loai[h * a.TW + i]; qa = 0, La = 0; var l = .66 + .07 * A(r, t + 5e3) + .04 * A(2 * r + 300, 2 * t + 300); _((.36 * r | 0) + (10 * A(r + 70, t) | 0) + 300, (.4 * t | 0) + (10 * A(r, t + 90) | 0) + 100); var u = F / .38; l += .1 * ((255 & U) / 255 - .5); var v = .3 * ((U >> 8 & 15) / 15 - .5), s = .3 * ((U >> 4 & 15) / 15 - .5), M = A(2 * r + 17 | 0, 2 * t + 71 | 0) > .02; if (u < 1.05 && M ? (l = .36, v = 0, s = 0) : u < 2.1 && M && (l -= .06), l += .05 * (W(5 * r + 3, 3 * t + 1) - .5), 1 === c || 0 === c) {
        var x = 1 === c;
        if (x)
            A(3 * r, 3 * t + 222) < -.38 && (x = !1);
        else {
            var y = a.loai[h * a.TW + Math.max(0, i - 1)], m = a.loai[h * a.TW + Math.min(a.TW - 1, i + 1)], g = a.loai[Math.max(0, h - 1) * a.TW + i], d = a.loai[Math.min(a.TH - 1, h + 1) * a.TW + i];
            (1 === y && (31 & r) < 12 || 1 === m && (31 & r) > 20 || 1 === g && (31 & t) < 12 || 1 === d && (31 & t) > 20) && A(3 * r, 3 * t + 222) > -.05 && (x = !0);
        }
        x && (La = 1, l = .6 + .1 * b(2 * r, 2 * t) + .08 * A(2 * r, 2 * t + 50), v = .3 * b(3 * r + 7, 3 * t), s = .3 * b(3 * r, 3 * t + 7), p(7 * r + 1, 5 * t + 2) > .985 && (l = .34));
    }
    else if (2 === c) {
        var w = (t + 3) % 10;
        l = .66 + .05 * b(2 * r, t), v = 0, s = 0, 0 === w ? (l = .84, s = -.35) : w >= 8 && (l = .38, s = .45), r + 6 & 15 || (l *= .8);
    }
    else if (4 === c) {
        var T = t % 7;
        l = 0 === T ? .3 : .6 + .08 * b(r, 4 * t), v = 0, s = 1 === T ? -.3 : 0;
        var H = r - 2112 & 31;
        (H < 3 || H > 28) && (l *= .7);
    } n < 16 && (l *= .5 + n / 16 * .5), o < 1.5 ? (l *= .55, s = .6) : o < 4 && (l += .12, s = .35), e > -2.5 && n > 3 && o > 4 && (l *= .82), f < 8 && (l *= .72 + .035 * f), ka = l, Pa = v, Da = s; }
    function Xa(a, r, t) { qa = 0, _((.3 * a | 0) + (12 * A(a + 333, r + 7) | 0) + 700, (.19 * r | 0) + (10 * A(a + 9, r + 333) | 0) + 1400); var n, o, e = H / .3, f = N / .19, i = F / .25, h = .62 + .22 * ((255 & U) / 255 - .5); e * e + f * f * .5 < 110 ? (n = 0, o = .16) : (D(e, .6 * f, U, 6, .8, .14), n = I, o = E), i < 2.2 ? (h = .12, n = 0, o = 0) : i < 4 && (h *= .74), _(911 + (.95 * a | 0), 77 + (.42 * r | 0)), F < .6 && (7 & U) < 3 && (h *= .5), h += .04 * b(2 * a, 2 * r + 5), h *= .3 + .7 * l(0, 72, r), t < 4 && (h *= .72), ka = h, Pa = c(n, -.95, .95), Da = c(o, -.95, .95); }
    function Ra(a, r, t, n) { qa = 0, _((.62 * a | 0) + (7 * A(a + 91, r) | 0) + 2300, 500 + (.2 * r | 0)); var o = F / .5, e = .56 + .2 * ((255 & U) / 255 - .5); D(H / .62, N / .2 * .25, U, 4, .85, .28); var f = I, i = E; if (o < 1.6 && (e = .15, f = 0, i = .3), 0 == ((r + (12 * A(a, 700) | 0)) % 17 + 17) % 17 && (e *= .66), t < 2 ? (e = .76, f = 0, i = -.5) : t < 8 && (e *= .3 + .08 * (t - 2)), ka = e, Pa = c(f, -.9, .9), Da = c(i, -.9, .9), n < 6) {
        var h = W(3 * a, 2 * r);
        (n < 2.5 || h < .35) && (qa = .3 + .08 * (6 - n));
    } }
    function Va(a, r, t, n) { qa = 0, _(3100 + (1.2 * a | 0), 3100 + (1.2 * r | 0)); var o = F / 1.2, e = U; D(H, N, e, 5, .7, 0); var f, i = I, h = E; n < 12 ? (f = .36 + .12 * ((255 & e) / 255 - .5), h = .5, i *= .5, o < .8 && (f = .14)) : (f = .64 + .18 * ((255 & e) / 255 - .5), o < .7 && (f = .2, i = 0, h = 0), t < 2 && (f += .12, h = -.4)), ka = f, Pa = c(i, -.9, .9), Da = c(h, -.9, .9); }
    function Ka(a, r, t) { qa = 0, La = 0, _(4400 + (.9 * a | 0), 4400 + (1.3 * r | 0)), 1 === t ? (ka = .66 + .12 * ((255 & U) / 255 - .5), Pa = 0, Da = -.1, F < .7 && (ka = .34)) : (ka = .44 + .1 * ((255 & U) / 255 - .5), Pa = .6 * oa, Da = .55, F < .6 && (ka = .2)); }
    function Ba(a, r) { for (var n = null, o = 1e18, e = 0; e < G.length; e++) {
        var f = G[e], i = a - (f.x + .5) * t, h = r - (f.y + .5) * t, c = i * i + h * h;
        c < o && (o = c, n = f);
    } return o < 4e4 ? n : null; }
    var Ca = { data: null, layer: null, loi: !1 };
    function Ga() { return "undefined" != typeof performance ? performance.now() : Date.now(); }
    function Qa(r, e) { var c = Ga(), l = $(r), u = a.Utils.canvas(l.W, l.H); l.canvas = u.canvas, l.ctx = u.ctx, l.FM = new Uint8Array(l.W * l.H), l.FV = new Uint8Array(l.W * l.H), l.FN = new Uint8Array(l.W * l.H), l.cSN = new Float32Array(l.H), l.cSL = new Float32Array(l.H), l.cSM = new Float32Array(l.H), l.cBe = new Uint8Array(l.H), l.cNen = new Uint8Array(l.H), l.cLen = new Float32Array(l.H), l.cXuong = new Float32Array(l.H), l.cNLen = new Float32Array(l.H), l.cNXuong = new Float32Array(l.H), l.cL = new Float32Array(6 * Math.ceil(l.H / 2)), l.soDai = Math.ceil(l.W / n), l.xong = new Uint8Array(l.soDai), l.anh = [], l.cot = []; var v = null == e ? l.W / 2 : e; l.thuTu = []; for (var s = 0; s < l.soDai; s++)
        l.thuTu.push(s); return l.thuTu.sort(function (a, r) { return Math.abs((a + .5) * n - v) - Math.abs((r + .5) * n - v); }), l.viec = [function () { !function (a) { var r, n, o = a.W, e = a.H; for (n = 6; n < e; n += 12)
            for (r = 6; r < o; r += 12) {
                var f = r + 10 * (i(r, n, 101) - .5), h = n + 10 * (i(r, n, 102) - .5), c = f >> 5, l = h >> 5;
                if (1 === ma(a, f, h)) {
                    var u = a.loai[l * a.TW + c];
                    if (2 !== u && 4 !== u) {
                        var v = 1 === u ? .22 : .11;
                        i(r, n, 103) > v || ga(a, f, h, 1.2 + 1.8 * i(r, n, 104), 3, .72 + .12 * i(r, n, 105), 31 * r + n);
                    }
                }
            } for (var s = 1; s < a.TH; s++)
            for (var M = 0; M < a.TW; M++)
                if (1 === a.cls[s * a.TW + M] && 2 === a.cls[(s - 1) * a.TW + M])
                    for (var x = 3 + 3 * i(M, s, 111) | 0, y = 0; y < x; y++) {
                        var m = M * t + 3 + 26 * i(M, 7 * s + y, 112), g = 2 + 4.5 * i(M, 7 * s + y, 113);
                        ga(a, m, s * t - 1 + 5 * i(M, 7 * s + y, 114) - .2 * g, g, 2, .6 + .15 * i(M, y, 115), 97 * M + 13 * s + y);
                    } for (var d = 0; d < a.TH; d++)
            for (var w = 0; w < a.TW; w++)
                if (1 === a.loai[d * a.TW + w] && 1 === a.cls[d * a.TW + w]) {
                    var T = i(w, d, 121), A = w * t + 6 + 20 * i(w, d, 122), b = d * t + 8 + 18 * i(w, d, 123);
                    T < .16 ? wa(a, 0 | A, 0 | b, i(w, d, 124) < .5) : T < .42 && Ta(a, A, b, i(w, d, 125) * Math.PI, 5 + 5 * i(w, d, 126));
                } }(l), function (a) { function r(r, t, n, o, e, f) { var i = n - r, h = o - t, c = Math.sqrt(i * i + h * h); if (!(c < 1))
            for (var l = -h / c, u = i / c, v = 0; v <= c; v += .5) {
                var s = v / c, M = 8 * A((3 * v | 0) + 37 * f, 53 * f) + 2.2 * b(2 * v | 0, 11 * f), x = Math.round(r + i * s + l * M), y = Math.round(t + h * s + u * M);
                if (1 === ma(a, x, y)) {
                    var m = e * (.7 + .3 * b(3 * x, 3 * y)), g = y * a.W + x;
                    1 === a.FM[g] && a.FV[g] >= 255 * m || (ya(a, x, y, 1, 255 * m, 0, 0), e > .6 && 1 !== a.FM[g + a.W] && ya(a, x, y + 1, 4, 120, 0, 0));
                }
            } } a.doan.forEach(function (t, n) { for (var o = Math.ceil(t.len / 16), e = 0; e < o; e++) {
            var f = e * t.len / o, i = (e + 1) * t.len / o, h = t.ax + t.dx * (f + i) * .5, c = t.ay + t.dy * (f + i) * .5;
            1 === ma(a, h, c) && r(t.ax + t.dx * f, t.ay + t.dy * f, t.ax + t.dx * i, t.ay + t.dy * i, .9, 5 * n + e);
        } }), G.forEach(function (a, n) { for (var o = (a.x + .5) * t, e = (a.y + .5) * t, f = 0; f < 7; f++) {
            var h = i(n, f, 31) * Math.PI * 2, c = 64 + 26 * i(n, f, 32), l = c + 24 + 48 * i(n, f, 33);
            r(o + Math.cos(h) * c, e + Math.sin(h) * c * .55, o + Math.cos(h) * l, e + Math.sin(h) * l * .55, .62, 100 + 13 * n + f);
        } }); }(l), function (a) { for (var r = 1; r < a.W - 2;) {
            var t = 2.5 + 6.5 * i(r, 1, 81), n = 5 + 20 * i(r, 2, 81);
            i(r, 3, 81) < .2 && (n += 16 + 34 * i(r, 4, 81));
            for (var o = r + t, e = !0, f = -t; f <= t; f += 2) {
                var h = ma(a, o + f, 1), c = ma(a, o + f, Math.min(n, 60));
                if (2 !== h || 2 !== c && 3 !== c) {
                    e = !1;
                    break;
                }
            }
            e && Aa(a, o, t, n, r), r += 2 * t + 1 + 9 * i(r, 5, 81);
        } }(l), function (a) { O.forEach(function (r, t) { for (var n = r.w / 2, o = Math.max(0, r.y); o < r.y + r.h + 4; o++)
            for (var e = Math.floor(r.x - n - 5); e <= Math.ceil(r.x + n + 5); e++) {
                var f = (o - r.y) / r.h, i = n * Math.sqrt(h(1 - .92 * Math.pow(1 - f, 2))) + 3.5 * b(2 * o + 50 * t, 7 & e);
                f > 1 && (i = n * (1 - 4 * (f - 1)));
                var c = Math.abs(e + .5 - r.x) - i;
                if (!(f < 0))
                    if (c < 0) {
                        var l = 18 + f * f * 26;
                        r.nham && f > .6 ? ya(a, e, o, 1, 380 * (f - .6) * (.6 + .4 * b(2 * e, 2 * o)), 0, 0) : ya(a, e, o, 6, l, 0, 0);
                    }
                    else if (c < 3.5) {
                        var u = e < r.x ? 1 : -1;
                        ya(a, e, o, 2, 255 * (.66 - .06 * c), .55 * u, .35);
                    }
            } }); }(l), function (a) { j.forEach(function (r) { var t = function (a) { var r = Math.round(124 * a), t = Math.round(128 * a), n = new ba(r, t), o = r / 2, e = t / 2 + 6 * a; [-1, 1].forEach(function (r) { n.ong(o + 20 * r * a, e - 24 * a, o + 34 * r * a, e - 42 * a, 8 * a, 6.5 * a, 5), n.ong(o + 34 * r * a, e - 42 * a, o + 48 * r * a, e - 50 * a, 6.5 * a, 4.5 * a, 5), n.ong(o + 48 * r * a, e - 50 * a, o + 55 * r * a, e - 64 * a, 4.5 * a, 1.2 * a, 4.6); for (var t = 0; t < 4; t++) {
            var f = .2 + .22 * t;
            n.elip(o + r * (22 + 30 * f) * a, e - (27 + 26 * f) * a, 3.2 * a, 2.4 * a, 5.8);
        } }), n.elip(o, e - 6 * a, 34 * a, 36 * a, 3), n.elip(o - 27 * a, e + 10 * a, 12 * a, 18 * a, 3.4), n.elip(o + 27 * a, e + 10 * a, 12 * a, 18 * a, 3.4), n.ong(o - 31 * a, e - 23 * a, o - 7 * a, e - 12 * a, 6.5 * a, 5 * a, 5.6), n.ong(o + 31 * a, e - 23 * a, o + 7 * a, e - 12 * a, 6.5 * a, 5 * a, 5.6), n.elip(o, e - 26 * a, 9 * a, 7 * a, 4.2), n.khoet(o - 17 * a, e - 5 * a, 9 * a, 5.5 * a, .6, 1), n.khoet(o + 17 * a, e - 5 * a, 9 * a, 5.5 * a, .6, 1), n.khoet(o - 17 * a, e - 5 * a, 4.5 * a, 2.6 * a, .6, 2), n.khoet(o + 17 * a, e - 5 * a, 4.5 * a, 2.6 * a, .6, 2), n.elip(o, e + 12 * a, 11 * a, 24 * a, 4.6), n.khoet(o - 5 * a, e + 28 * a, 3 * a, 2.2 * a, 1, 1), n.khoet(o + 5 * a, e + 28 * a, 3 * a, 2.2 * a, 1, 1), n.elip(o, e + 58 * a, 27 * a, 7 * a, 3), n.khoet(o, e + 45 * a, 24 * a, 10 * a, .1, 1); for (var f = -3; f <= 3; f++)
            n.rang(o + 6.8 * f * a, e + 36 * a, (-2 === f || 2 === f ? 5 : 3.6) * a, (-2 === f || 2 === f ? 11 : 6) * a, 1); for (var i = -2; i <= 2; i++)
            n.rang(o + 8 * i * a + 3 * a, e + 54 * a, 3.2 * a, 5 * a, -1); return [[-10, 50, 16], [4, 52, 22], [13, 50, 12]].forEach(function (f) { for (var i = 0; i < f[2] * a; i++) {
            var h = Math.round(o + f[0] * a), c = Math.round(e + f[1] * a + i);
            c < t && (n.dac[c * r + h] = 4);
        } }), n; }(r.s); t.dong(a, Math.round(r.x - t.w / 2), Math.round(r.y - t.h / 2), .84); }); }(l), function (a) { z.forEach(function (r, t) { for (var n = 0; n < r.n; n++) {
            for (var o = r.x - 3, e = r.y + 12 * n, i = 31 * t + n, h = [], c = 3 + f(i, 1, 5) % 3, l = 0; l < c; l++) {
                var u = f(i, l, 6) % 5;
                0 === u ? h.push([3, 0, 3, 8]) : 1 === u ? h.push([0, f(i, l, 7) % 3 * 4, 6, f(i, l, 7) % 3 * 4]) : 2 === u ? h.push([0, 0, 6, 8]) : 3 === u ? h.push([6, 0, 0, 8]) : h.push([1, 2, 5, 2]);
            }
            h.forEach(function (t) { for (var n = t[2] - t[0], f = t[3] - t[1], i = Math.max(Math.abs(n), Math.abs(f)) || 1, h = 0; h <= i; h++) {
                var c = Math.round(o + t[0] + n * h / i), l = Math.round(e + t[1] + f * h / i);
                2 === ma(a, c, l) && (ya(a, c, l, 7, 255, r.mau, 0), 7 !== a.FM[(l + 1) * a.W + c] && ya(a, c, l + 1, 2, 56.1, 0, -.5));
            } });
        } }); }(l); }, function () { !function (a) { for (var r = {}, n = [], e = a.gw, f = 0; f < a.TH; f++)
            for (var i = 0; i < a.TW; i++) {
                var h = a.cls[f * a.TW + i];
                if (3 === h || 4 === h)
                    for (var c = -1; c <= 1; c++)
                        for (var l = -1; l <= 1; l++) {
                            var u = i + l, v = f + c;
                            if (!(u < 0 || v < 0 || u >= a.TW || v >= a.TH)) {
                                var s = v * a.TW + u;
                                r[s] || (r[s] = 1, n.push(s));
                            }
                        }
            } var M = []; n.forEach(function (r) { for (var n = r % a.TW, f = r / a.TW | 0, i = [], h = 0; h < t; h++)
            for (var c = 0; c < t; c++) {
                var l = n * t + c, u = f * t + h;
                ea(l, u) || (K(a, l, u), Fa(a, l, u, B(a.sdfNham, e)), Wa < -o && i.push(c, h, Wa));
            } if (i.length) {
            var v = M.length;
            M.push({ tx: n, ty: f, sx: v % 32 * t, sy: (v / 32 | 0) * t, pts: i });
        } }); var x = Math.max(1, Math.ceil(M.length / 32)) * t; a.atlasTam = { slots: M, AW: 1024, AH: x, img: a.ctx.createImageData(1024, 8 * x), toi: 0 }; }(l); }, function () { return function (r) { for (var n = r.atlasTam, e = n.img.data, f = n.AW, i = n.AH, h = Math.min(n.slots.length, n.toi + 20), c = n.toi; c < h; c++) {
            for (var l = n.slots[c], u = l.pts, v = r.lnh[l.ty * r.TW + l.tx] > 0 && 3 !== r.cls[l.ty * r.TW + l.tx], s = 0; s < u.length; s += 3) {
                var M, x, y = u[s], m = u[s + 1], g = -u[s + 2] - o, d = l.tx * t + y, w = l.ty * t + m, T = v ? Ba(d, w) : null;
                if (T) {
                    var A = d - (T.x + .5) * t, b = w - (T.y + .5) * t;
                    M = .8 * (A * T.dx + b * T.dy), x = .8 * (A * -T.dy + b * T.dx);
                }
                else
                    ta(r, d, w), M = aa, x = ra;
                for (var p = 0; p < 8; p++) {
                    var W = p / 8, F = (W + .5) % 1, H = 1 - Math.abs(2 * W - 1), N = sa(M - 14 * W, x, g) * H + sa(M - 14 * F + 157, x + 23, g) * (1 - H);
                    va(e, 4 * ((p * i + l.sy + m) * f + l.sx + y), N, d, w);
                }
            }
            l.pts = null;
        } if (n.toi = h, h < n.slots.length)
            return !1; var U = a.Utils.canvas(f, 8 * i); return a.Palette && a.Palette.tongAnh && a.Palette.tongAnh(n.img.data), U.ctx.putImageData(n.img, 0, 0), r.atlas = { canvas: U.canvas, slots: n.slots, h: i }, r.atlasTam = null, !0; }(l); }, function () { return function (r) { var t, n, o = r.W, e = r.H; if (!r.hoTam) {
            var f = e;
            for (t = 0; t < o; t++)
                r.matHo[t] < f && (f = r.matHo[t]);
            f = Math.max(0, Math.floor(f) - 4), r.hoTam = { top: f, w: 1024, h: Math.max(1, e - f), y: 0 }, r.hoTam.img = r.ctx.createImageData(r.hoTam.w, r.hoTam.h);
        } var i = r.hoTam, h = i.img.data, c = i.w, l = Math.min(i.h, i.y + 28); for (n = i.y; n < l; n++)
            for (t = 0; t < c; t++)
                va(h, 4 * (n * c + t), Ma(t, n + i.top), t, n + i.top); if (i.y = l, l < i.h)
            return !1; var u = a.Utils.canvas(c, i.h); return a.Palette && a.Palette.tongAnh && a.Palette.tongAnh(i.img.data), u.ctx.putImageData(i.img, 0, 0), r.ho = { canvas: u.canvas, top: i.top, w: c, h: i.h }, r.hoTam = null, !0; }(l); }, function () { !function (r) { var n, o, e = r.W, f = 1024, h = a.Utils.canvas(32, f), c = h.ctx.createImageData(32, f), l = c.data; for (o = 0; o < f; o++)
            for (n = 0; n < 32; n++)
                va(l, 4 * (32 * o + n), xa(n - 15.5, o), n, o); a.Palette && a.Palette.tongAnh && a.Palette.tongAnh(c.data), h.ctx.putImageData(c, 0, 0), r.tamThac = { canvas: h.canvas, w: 32, h: f }; var u = []; for (r.thac.forEach(function (a) { u.push(a.x, a.y1 - 2, a.lon ? 3 : 1); }), n = 40; n < e; n += 70)
            u.push(n + (40 * i(n, 1, 51) | 0), r.matHo[n] + 6 + 30 * i(n, 2, 51), 1); G.forEach(function (a) { u.push((a.x + .5) * t, (a.y + .5) * t, 2); }), r.doan.forEach(function (a) { var t = a.ax + a.dx * a.len * .5, n = a.ay + a.dy * a.len * .5; 3 === ma(r, t, n) && u.push(t, n, 1); }), r.noiTan = u; }(l), function (r) { for (var t = r.gw, n = r.gh, o = a.Utils.canvas(t, n), e = o.ctx.createImageData(t, n), f = e.data, i = 0; i < t * n; i++) {
            var c = h(.75 * (r.NW[i] - .18));
            f[4 * i] = 255, f[4 * i + 1] = 116, f[4 * i + 2] = 40, f[4 * i + 3] = 255 * c | 0;
        } o.ctx.putImageData(e, 0, 0), r.quang = o.canvas; }(l); }], l.msKhung = Ga() - c, l; }
    function Oa(a, r) { for (; a.viec.length;)
        if (!1 !== a.viec[0]() && a.viec.shift(), r && Ga() > r)
            return !a.viec.length; return !0; }
    function ja(a, r) { for (var t = 0; t < a.thuTu.length; t++) {
        var n = a.thuTu[t];
        if (!a.xong[n]) {
            if (!Na(a, n, r))
                return !1;
            if (za(a), r && Ga() > r)
                return !1;
        }
    } return !0; }
    function za(a) { for (var r = 0; r < a.soDai; r++)
        if (!a.xong[r])
            return; a.FM = a.FV = a.FN = null, a.cSN = a.cSL = a.cSM = a.cBe = a.cNen = a.cLen = a.cXuong = a.cNLen = a.cNXuong = null, a.msTong = Ga() - a.batDau; }
    function Ja() { return !(!a.Utils || !a.Utils.canvas || "undefined" == typeof document); }
    function Ya(a, r) { Ca.data = a, Ca.layer = null, Ca.loi = !1; try {
        Ca.layer = Qa(a, r), Ca.layer.batDau = Ga() - Ca.layer.msKhung;
    }
    catch (a) {
        Ca.loi = !0, console.error("[PNTT] Không dựng được nền Ma Động:", a);
    } }
    function Za() { return a.Game && a.Game.time || Ga() / 1e3; }
    e.chuanBiTruoc = function (a, t) { a && a.id === r && Ja() && (Ca.data === a && Ca.layer || (Ca.data = a, Ca.layer = null, Ca.loi = !1, setTimeout(function r() { if (Ca.data === a && !Ca.loi) {
        var n = Ca.layer;
        try {
            if (!n)
                return Ya(a, t), void setTimeout(r, 0);
            if (n.dangHien)
                return;
            var o = Ga() + 12;
            Oa(n, o) && ja(n, o) || setTimeout(r, 0);
        }
        catch (a) {
            Ca.loi = !0, console.error("[PNTT] Không dựng được nền Ma Động:", a);
        }
    } }, 0))); }, e.quen = function () { Ca.layer = null, Ca.loi = !1; }, e.choXong = function (a) { if (!a || Ca.data !== a)
        return !0; if (Ca.loi)
        return !0; var r = Ca.layer; if (r && r.dangHien)
        return !0; if (!r || r.viec.length)
        return !1; for (var t = 0; t < r.soDai; t++)
        if (!r.xong[t])
            return !1; return !0; }, e.nha = function (a, r) { r && Ca.layer && Ca.layer.dangHien || Ca.data && Ca.data !== a && (Ca.data = null, Ca.layer = null, Ca.loi = !1); }, e.layerFor = function (a) { var t = a && a.data; if (!t || t.id !== r)
        return Ca.data && (Ca.data = null, Ca.layer = null), null; if (!Ja())
        return null; if (Ca.data === t && (Ca.layer || Ca.loi) || Ya(t, null), Ca.loi)
        return null; try {
        Oa(Ca.layer, 0);
    }
    catch (a) {
        return Ca.loi = !0, console.error("[PNTT] Không dựng được nền Ma Động:", a), null;
    } return Ca.layer; }, e.nuongTiep = function (a) { return !!a && (Oa(a, 0), !ja(a, Ga() + 50)); }, e.draw = function (r, o, e, f, h, c) { var l = o.W, u = o.H, v = Math.max(0, Math.floor(e)), s = Math.max(0, Math.floor(f)), M = Math.min(l, Math.ceil(e + h) + 1), x = Math.min(u, Math.ceil(f + c) + 1); if (!(M <= v || x <= s)) {
        o.dangHien = !0;
        var y, m = Math.floor(v / n), g = Math.floor((M - 1) / n);
        for (y = m; y <= g; y++)
            o.xong[y] || (Ha(o, y), za(o));
        o.FM && ja(o, Ga() + 3);
        var d = (a.Quality ? a.Quality.tier : 2) > 0, w = d ? Za() : 0, T = o.ho;
        if (T && x > T.top)
            for (var A = Math.max(s, T.top), b = x, p = Math.floor(5 * w), W = v; W < M;) {
                var F = ((W + p) % T.w + T.w) % T.w, H = Math.min(T.w - F, M - W);
                r.drawImage(T.canvas, F, A - T.top, H, b - A, W - e | 0, A - f | 0, H, b - A), W += H;
            }
        var N = o.tamThac;
        if (N)
            for (var U = Math.floor(34 * w), _ = 0; _ < o.thac.length; _++) {
                var I = o.thac[_], E = 5 + (I.w >> 1), k = Math.max(v, I.x - E), P = Math.min(M, I.x + E), D = Math.max(s, I.y0 - 2), q = Math.min(x, I.y1 + 2);
                if (!(P <= k || q <= D))
                    for (var L = Math.max(0, Math.min(N.w - 1, 16 - (I.x - k))), S = Math.min(P - k, N.w - L), X = D; X < q;) {
                        var R = ((X - U - 157 * _) % N.h + N.h) % N.h, V = Math.min(N.h - R, q - X);
                        r.drawImage(N.canvas, L, R, S, V, k - e | 0, X - f | 0, S, V), X += V;
                    }
            }
        var K = o.atlas;
        if (K && K.slots.length)
            for (var B = (d ? Math.floor(5 * w) % 8 : 0) * K.h, C = 0; C < K.slots.length; C++) {
                var G = K.slots[C], Q = G.tx * t, O = G.ty * t;
                if (!(Q + t <= v || Q >= M || O + t <= s || O >= x)) {
                    var j = Math.max(Q, v), z = Math.max(O, s), J = Math.min(Q + t, M), Y = Math.min(O + t, x);
                    r.drawImage(K.canvas, G.sx + j - Q, B + G.sy + z - O, J - j, Y - z, j - e | 0, z - f | 0, J - j, Y - z);
                }
            }
        d && o.noiTan && function (a, r, t, n, o, e, f, h, c) { for (var l = r.noiTan, u = 0; u < l.length; u += 3)
            for (var v = 0; v < l[u + 2]; v++) {
                var s = 7 * u + 13 * v, M = 2.2 + 2.6 * i(s, 1, 61), x = (c + i(s, 2, 61) * M) % M / M;
                if (!(x < .72)) {
                    var y = (x - .72) / .28, m = l[u] + 28 * (i(s, 3, 61) - .5), g = l[u + 1] + 12 * (i(s, 4, 61) - .5);
                    if (!(m < o - 6 || m > f + 6 || g < e - 6 || g > h + 6)) {
                        var d = 1 + 3 * y, w = Math.round(m - t), T = Math.round(g - n);
                        a.fillStyle = y < .8 ? "#fed662" : "#fc9d2c", y < .8 ? (a.fillRect(w - d, T - 1, 2 * d, 1), a.fillRect(w - d + 1, T - 2, 2 * d - 2, 1), a.fillStyle = "#fff6ce", a.fillRect(w - 1, T - 2, 1, 1)) : (a.fillRect(w - d - 1, T - 3, 1, 1), a.fillRect(w + d, T - 4, 1, 1), a.fillRect(w, T - 5, 1, 1));
                    }
                }
            } }(r, o, e, f, v, s, M, x, w), r.drawImage(o.canvas, v, s, M - v, x - s, v - e | 0, s - f | 0, M - v, x - s);
    } }, e.drawFront = function (r, t, n, o, e, f, h) { var c = Ca.layer; if (c && Ca.data === (t && t.data)) {
        var l = h || Za();
        if (c.quang) {
            r.save(), r.globalCompositeOperation = "lighter", r.globalAlpha = .2 + .03 * Math.sin(1.3 * l) + .015 * Math.sin(3.1 * l), r.imageSmoothingEnabled = !0;
            var u = Math.max(0, Math.floor(n / 4)), v = Math.max(0, Math.floor(o / 4)), s = Math.min(c.gw, Math.ceil((n + e) / 4) + 1), M = Math.min(c.gh, Math.ceil((o + f) / 4) + 1);
            s > u && M > v && r.drawImage(c.quang, u, v, s - u, M - v, 4 * u - n, 4 * v - o, 4 * (s - u), 4 * (M - v)), r.restore();
        }
        for (var x = 0; x < c.thac.length; x++) {
            var y = c.thac[x];
            if (y.lon && !(y.x < n - 60 || y.x > n + e + 60 || y.y1 < o - 80 || y.y1 - 90 > o + f))
                for (var m = 0; m < 4; m++) {
                    var g = (.32 * l + .25 * m + .13 * x) % 1, d = 5 + 16 * g, w = .16 * (1 - g), T = y.x + 6 * Math.sin(.8 * l + 1.7 * m + x) * g - n, A = y.y1 - 4 - 70 * g - o;
                    r.fillStyle = "rgba(214,160,138," + w.toFixed(3) + ")", a.Pixel.ellipse(r, T, A, d, .7 * d, r.fillStyle, null);
                }
        }
        var b = c.noiTan;
        if (b)
            for (var p = 0; p < b.length; p += 3)
                for (var W = 2 + b[p + 2], F = 0; F < W; F++) {
                    var H = 11 * p + 5 * F, N = 2.6 + 2.8 * i(H, 1, 71), U = (l + i(H, 2, 71) * N) % N / N, _ = b[p] + 40 * (i(H, 3, 71) - .5) + 6 * Math.sin(l * (1.1 + i(H, 4, 71)) + H) * U - n, I = b[p + 1] - U * (70 + 90 * i(H, 5, 71)) - o;
                    if (!(_ < -4 || _ > e + 4 || I < -4 || I > f + 4)) {
                        var E = U < .35 ? "#fed662" : U < .7 ? "#fc9d2c" : "#ce3a0a";
                        r.fillStyle = E;
                        var k = U < .5 && 1 & F ? 2 : 1;
                        r.fillRect(Math.round(_), Math.round(I), k, k);
                    }
                }
    } }, e._taoLop = Qa;
}(__ns_);

} catch (err) { __loi_(err); }

