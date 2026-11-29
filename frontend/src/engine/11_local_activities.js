/** Controls for the server's local encounter rule set. */
(function (ns) {
    "use strict";
    var ui = ns.LocalActivityUI = {}, root, body, toggle, current = null, catalog = [], opened = false, channel = null, offset = 0;
    function node(tag, text) { var el = document.createElement(tag); if (text != null) el.textContent = text; return el; }
    function notice(text) { if (ns.HUD && ns.HUD.setCaption) ns.HUD.setCaption(text); }
    function send(command, args, done) {
        if (!ns.Gateway || !ns.Gateway.ready) return notice("Chờ kết nối máy chủ.");
        ns.Gateway.cmd(command, args || {}, function (reply) {
            if (reply && reply.activity) current = reply.activity;
            if (reply && reply.activities) catalog = reply.activities;
            if (reply && reply.serverNow) offset = reply.serverNow - Date.now();
            if (reply && !reply.ok) notice(reply.why || "Chưa thực hiện được.");
            if (done) done(reply);
            render();
        });
    }
    function button(label, fn, disabled) {
        var el = node("button", label); el.type = "button"; el.disabled = !!disabled; el.onclick = fn; return el;
    }
    function coordinates(value) { return "[" + Math.floor(Number(value.x || 0) / 32) + ", " + Math.floor(Number(value.y || 0) / 32) + "]"; }
    function distance(value) {
        var p = ns.SceneWorld && ns.SceneWorld.player;
        return p ? Math.hypot(p.x - Number(value.x), p.y - Number(value.y)) : Infinity;
    }
    function interact(value) {
        if (!current || channel) return;
        var session = current.id;
        send("activity.interact", { kind: current.kind, id: value.id, phase: "open" }, function (reply) {
            if (!reply || !reply.ok || !(reply.channel > 0)) return;
            channel = value.id;
            setTimeout(function () {
                if (current && current.active && current.id === session) send("activity.interact", { kind: current.kind, id: value.id, phase: "finish" });
                channel = null; render();
            }, reply.channel + 120);
        });
    }
    function teams() {
        if (!current || !current.guildTeams || !Array.isArray(current.teams)) return;
        body.appendChild(node("p", current.teams.map(function (team, side) {
            return (team.name || team.ten || "Tông môn") + " · " + Number((current.scores || [])[side] || 0) + " điểm";
        }).join(" — ")));
        if (Array.isArray(current.results) && current.results.length) body.appendChild(node("small", current.results.map(function (result, index) {
            return "Hiệp " + (index + 1) + ": " + (result === "hoa" ? "Hòa" : (current.teams[result === "a" ? 0 : 1] || {}).name || "—");
        }).join(" · ")));
    }
    function render() {
        if (!root) return;
        root.hidden = !opened; toggle.textContent = current && current.active ? "⚔ " + (current.name || "Bí Cảnh") : "⚔ Bí Cảnh";
        if (!opened) return;
        body.replaceChildren();
        if (current && current.active) {
            body.appendChild(node("strong", current.name));
            if (current.phase === "queue") {
                var queue = current.queue || {};
                body.appendChild(node("p", current.guildTeams ? "Đang ghép hai tông khác nhau cùng khu, mỗi tông " + Number(queue.minimumGuild || 3) + "–" + Number(queue.maximumGuild || 10) + " người thật; gom phòng trong " + Math.round(Number(queue.gatherMs || 5000) / 1000) + " giây." : "Đang ghép với người thật cùng nhóm cảnh giới trong khu này. Cần " + Number(queue.minimum || 2) + "–" + Number(queue.maximum || 16) + " người; gom phòng trong " + Math.round(Number(queue.gatherMs || 5000) / 1000) + " giây."));
                body.appendChild(node("small", current.guildTeams ? "Đang chờ chưa tiêu lượt. Hàng ghép tự hủy sau 2 phút; rời chỉ rút bản thân." : "Đang chờ chưa tiêu lượt hoặc Hư Không Lệnh. Hàng ghép tự hủy sau 2 phút."));
                body.appendChild(button(current.guildTeams ? "Rời hàng ghép" : "Hủy ghép", function () { send(current.guildTeams ? "activity.roi" : "activity.huy", { kind: current.kind }); }));
                return;
            }
            body.appendChild(node("p", current.stageName || "Đang thử luyện"));
            teams();
            if (current.guildTeams && current.spectator) body.appendChild(node("small", "Đang dự bị, chờ hiệp hoặc đã gục: không được đánh hay hỗ trợ người thi đấu."));
            var seconds = Math.max(0, Math.ceil((Number(current.end || 0) - Date.now() - offset) / 1000));
            body.appendChild(node("small", Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0") + " · " + Number(current.lives || 0) + " mạng" + (current.kind === "linhthu" ? " · " + Number(current.progress || 0) + "/600 điểm" : "")));
            if (current.kind === "chientruong") body.appendChild(node("p", "Ở trong bo quanh [64, 64] · bán kính " + Math.round(Number(current.radius || 0) / 32) + " ô."));
            if (current.kind === "linhthu") body.appendChild(node("p", "Hạ vệ binh, rồi ít nhất hai đồng môn giữ quanh [42, 13]."));
            if (current.kind === "lamlang") {
                body.appendChild(node("p", "Tông Mệnh: " + Number(current.menh == null ? 100 : current.menh) + "% · hết Tông Mệnh cả đội thua."));
                body.appendChild(node("small", "Chọn Thệ trước khi Tà Soái hiện. Cứu lồng +4, xong tuyến lồng +20, phá trụ +5 Tông Mệnh; gục mất 5."));
                [["kiem", "Liệt Kiếm", "+15% sát thương"], ["xuan", "Hồi Xuân", "+3% máu mỗi 3 giây"], ["menh", "Hộ Mệnh", "gục mất nửa Tông Mệnh"]].forEach(function (vow) {
                    body.appendChild(button(vow[1] + (current.oath === vow[0] ? " ✓" : "") + " · " + vow[2], function () {
                        send("lamlang.the", { id: vow[0] });
                    }, current.done || Number(current.stage || 1) >= 3));
                });
            }
            (current.objectives || []).filter(function (o) { return !o.done; }).forEach(function (o) {
                body.appendChild(button((channel === o.id ? "Đang niệm… " : "Tương tác: ") + o.name + " " + coordinates(o), function () { interact(o); }, !!channel || distance(o) > 100));
            });
            var targets = (current.enemies || []).slice().sort(function (a, b) { return distance(a) - distance(b); });
            if (targets.length) {
                body.appendChild(node("p", "Mục tiêu còn lại: " + targets.length));
                targets.slice(0, 5).forEach(function (enemy) { body.appendChild(node("small", (enemy.name || "Hộ Vệ") + " " + coordinates(enemy) + " · " + Math.ceil(Number(enemy.hp || 0)) + " máu")); });
            }
            if (current.done) body.appendChild(button("Nhận thưởng", function () { send("activity.nhanThuong", { kind: current.kind }); }));
            body.appendChild(button("Rời bí cảnh", function () { send("activity.roi", { kind: current.kind }); }));
        } else {
            body.appendChild(node("strong", "Bí cảnh và thử luyện"));
            body.appendChild(node("p", "Chiến Trường và Tông Môn Chiến ghép người thật. Vết Nứt và Sỹ Sách Điện dùng lịch và điều kiện riêng của máy chủ. Các lượt thử luyện còn lại dùng đối thủ do máy chủ điều khiển. Huyết Sắc có thể mở qua menu tổ đội."));
            catalog.forEach(function (activity) {
                var line = node("div"); line.className = "local-activity-row";
                line.appendChild(node("strong", activity.name));
                var people = activity.guildTeams ? "2 tông · " + activity.minimumGuild + "–" + activity.maximumGuild + " người thật/tông" : activity.raid ? activity.minimumGuild + "–" + activity.maximumGuild + " người/tông · nhiều tông tranh điện" : activity.human ? activity.minimum + (activity.maximum != null ? "–" + activity.maximum : "+") + " người thật" : activity.group ? "3+ đồng môn" : "1 người";
                line.appendChild(node("small", activity.minutes + " phút · " + activity.used + "/" + activity.daily + " lượt · " + people + (activity.fee ? " · " + activity.fee + " LT" : "")));
                line.appendChild(button(activity.guildTeams ? "Ghép hai tông" : activity.raid ? "Ghi danh tông môn" : activity.human ? activity.queue ? "Ghép người thật" : "Vào hoạt động" : "Vào thử luyện", function () {
                    var payload = { kind: activity.id };
                    if (activity.id === "linhthu" && !activity.human) payload.training = true;
                    send("activity.vao", payload);
                }, activity.used >= activity.daily));
                if (activity.id === "vetnut") line.appendChild(button("Mua Hư Không Lệnh · 300 LT", function () { send("vetnut.muaVe", {}); }));
                body.appendChild(line);
            });
            if (current && current.rewarded) { teams(); body.appendChild(node("p", (current.won ? "Lượt trước: hoàn thành." : "Lượt trước đã kết thúc.") + " Phần thưởng hợp lệ đã được lưu.")); }
        }
    }
    ui.receive = function (packet) {
        if (packet.serverNow) offset = packet.serverNow - Date.now();
        if (packet.activity) current = packet.activity;
        if (packet.act === "result") { channel = null; notice(packet.toast || (current && current.won ? "Hoàn thành bí cảnh; đã nhận phần thưởng." : "Lượt bí cảnh kết thúc.")); }
        render();
    };
    ui.open = function () { opened = true; send("activity.xem"); render(); };
    function init() {
        if (root || !document.body) return;
        var style = node("style");
        style.textContent = ".local-activity-toggle{position:fixed;left:12px;bottom:96px;z-index:145;background:#192b2d;color:#f2dba6;border:1px solid #987944;border-radius:7px;padding:8px 12px;max-width:210px}.local-activity-panel{position:fixed;left:12px;bottom:140px;z-index:146;width:min(340px,calc(100vw - 24px));max-height:65vh;overflow:auto;padding:14px;background:#112225f5;color:#eee2c7;border:1px solid #987944;border-radius:9px;font:13px/1.45 system-ui;box-shadow:0 6px 30px #0008}.local-activity-panel[hidden]{display:none}.local-activity-panel header{display:flex;justify-content:space-between;align-items:center}.local-activity-panel small{display:block;color:#bac5bb;margin:4px 0}.local-activity-panel p{margin:9px 0}.local-activity-panel button{background:#274246;color:#f2dba6;border:1px solid #6a7865;border-radius:5px;padding:7px 10px;margin:4px 4px 4px 0;cursor:pointer}.local-activity-panel button:disabled{opacity:.45;cursor:default}.local-activity-row{border-top:1px solid #41504a;padding:10px 0}.local-activity-panel strong{display:block}";
        document.head.appendChild(style);
        toggle = button("⚔ Bí Cảnh", function () { if (opened) { opened = false; render(); } else ui.open(); }); toggle.className = "local-activity-toggle";
        root = node("aside"); root.className = "local-activity-panel"; root.hidden = true; root.setAttribute("aria-label", "Bí cảnh máy chủ");
        var header = node("header"); header.appendChild(node("strong", "Bí Cảnh")); header.appendChild(button("Đóng", function () { opened = false; render(); })); root.appendChild(header); body = node("div"); root.appendChild(body);
        [root, toggle].forEach(function (el) { ["pointerdown", "mousedown", "touchstart", "keydown"].forEach(function (event) { el.addEventListener(event, function (e) { e.stopPropagation(); }); }); document.body.appendChild(el); });
        setInterval(function () { var ready = !!(ns.Gateway && ns.Gateway.ready); toggle.hidden = !ready; if (!ready) root.hidden = true; else render(); }, 1000);
    }
    if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init, { once: true }); else init();
})(window.__ns_ = window.__ns_ || {});
