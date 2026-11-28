const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

test("public middle breakthrough fallback previews and pays higher grade cores one for one", () => {
    const source = fs.readFileSync(path.join(__dirname, "../src/engine/02_items_skills_and_quests.js"), "utf8");
    const section = source.indexOf("// Module #24: Breakthrough");
    const begin = source.indexOf("!function (t)", section);
    const end = source.indexOf("}(__ns_);", begin) + "}(__ns_);".length;
    assert.ok(section >= 0 && begin > section && end > begin);
    const sql = fs.readFileSync(path.join(__dirname, "../../database.sql"), "utf8");
    const game = JSON.parse(sql.split("$pixel_seed_game_data$")[1]);
    const bag = { ngung_nguyen_dan: 1, yeu_dan_cap_2: 8, yeu_dan_cap_3: 5,
        yeu_dan_cap_4: 3, yeu_dan_cap_5: 2, yeu_dan_cap_6: 2, truc_co_thao: 30, bao_menh_phu: 10, quy_dien: 1 };
    const ns = {
        BREAKTHROUGH: game.BREAKTHROUGH, ITEMS: game.ITEMS,
        Inventory: {
            count: id => bag[id] || 0,
            remove(id, n) { assert.ok((bag[id] || 0) >= n); bag[id] -= n; return true; },
        },
    };
    vm.runInNewContext(source.slice(begin, end), { __ns_: ns });
    const progress = { realmId: "truc_co_1" };
    assert.deepEqual(JSON.parse(JSON.stringify(ns.Breakthrough.layBu(progress))), [
        { id: "yeu_dan_cap_3", so: 5, thay: "yeu_dan_cap_2" },
        { id: "yeu_dan_cap_4", so: 3, thay: "yeu_dan_cap_2" },
        { id: "yeu_dan_cap_5", so: 2, thay: "yeu_dan_cap_2" },
        { id: "yeu_dan_cap_6", so: 2, thay: "yeu_dan_cap_2" },
    ]);
    ns.Breakthrough.pay(progress);
    for (const [id, n] of Object.entries(bag)) assert.equal(n, id === "quy_dien" ? 1 : 0, id);
});

test("real local activity receiver preserves the failed breakthrough result after a won duel", () => {
    const notices = [];
    const ns = { HUD: { setCaption: text => notices.push(text) } };
    const context = {
        window: { __ns_: ns },
        document: { readyState: "loading", addEventListener() {} },
    };
    vm.runInNewContext(fs.readFileSync(path.join(__dirname, "../src/engine/11_local_activities.js"), "utf8"), context);
    ns.LocalActivityUI.receive({
        act: "result", activity: { kind: "tamkiep", active: false, won: true },
        toast: "Thắng Tâm Kiếp nhưng phá quan thất bại; Định Cơ Đan đã tan, cảnh giới và tu vi giữ nguyên.",
    });
    assert.match(notices.pop(), /phá quan thất bại/);
    ns.LocalActivityUI.receive({ act: "result", activity: { kind: "tamkiep", won: false }, toast: "Thua Tâm Kiếp; giữ Định Cơ Đan và chờ 30 phút." });
    assert.match(notices.pop(), /giữ Định Cơ Đan và chờ 30 phút/);
    ns.LocalActivityUI.receive({ act: "result", activity: { kind: "huyetsac", won: true } });
    assert.equal(notices.pop(), "Hoàn thành bí cảnh; đã nhận phần thưởng.");
});
