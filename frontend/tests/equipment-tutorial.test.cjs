const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

function publicTutorial() {
    const source = fs.readFileSync(path.join(__dirname, "../src/engine/02_items_skills_and_quests.js"), "utf8");
    const game = JSON.parse(fs.readFileSync(path.join(__dirname, "../../database.sql"), "utf8").split("$pixel_seed_game_data$")[1]);
    const bag = {}, equipment = {};
    const quest = { flags: {}, stage: 20, save() {} };
    const ns = {
        Progress: { realmId: "luyen_khi_4" },
        realmIndexById: id => ["pham_nhan", "luyen_khi_1", "luyen_khi_2", "luyen_khi_3", "luyen_khi_4"].indexOf(id),
        Inventory: {
            has: (id, qty = 1) => (bag[id] || 0) >= qty,
            owns: id => (bag[id] || 0) > 0 || Object.values(equipment).includes(id),
            isEquipped: id => Object.values(equipment).includes(id),
            add(id, qty) { bag[id] = (bag[id] || 0) + qty; },
            remove(id, qty) { assert.ok((bag[id] || 0) >= qty); bag[id] -= qty; return true; },
        },
        Skills: { byBook: id => Object.values(game.Skills_DEFS).find(skill => skill.book === id) },
    };
    const gates = source.slice(source.indexOf('a.BI_TICH_REALM_MIN = "luyen_khi_4"'), source.indexOf('a.NON_LA = "non_la"')).replace(/,\s*$/, ";");
    const lesson = source.slice(source.indexOf('a.PHI_DIEP = "phi_diep"'), source.indexOf("a.TU_KHI_DUOC_RECIPE =")).replace(/,\s*$/, ";");
    assert.ok(gates && lesson);
    vm.runInNewContext(gates + lesson, { a: quest, n: ns });
    return { quest, ns, bag, equipment };
}

test("public equipment lesson is realm-only and finishes on Phi Diep without a Truc Kiem gate", () => {
    const { quest, ns, bag, equipment } = publicTutorial();
    assert.equal(quest.biTichUnlocked(), true);
    assert.equal(quest.pointToTangKinh(), true);
    assert.equal(quest.flags.bi_tich_dai_phu_chi, true);
    assert.equal(quest.flags.phi_diep_da_trao, true);
    assert.equal(bag.phi_diep, 1);
    assert.equal(quest.pointToTangKinh(), false);
    assert.equal(quest.acceptEquipmentTask(), true);
    assert.equal(quest.startBiTichQuest(), false);
    assert.equal(bag.phi_diep, 1);
    bag.phi_diep--;
    equipment.phi_hanh = "phi_diep";
    assert.equal(quest.markEquipmentTutorial("phi_diep"), true);
    assert.equal(quest.equipmentTutorialComplete(), true);
    assert.equal(quest.flags.da_trang_bi_truc_kiem, undefined);
    assert.equal(quest.startBiTichQuest(), true);
    bag.manh_bi_tich_thuong = 1;
    bag.manh_bi_tich_ha = 1;
    assert.equal(quest.finishBiTichQuest("bi_tich_so_xich_chan"), true);
    assert.equal(quest.flags.bi_tich_chon, "bi_tich_so_xich_chan");
    assert.equal(quest.flags.phap_thuat_dung, ns.Skills.byBook(quest.flags.bi_tich_chon).id);
    assert.equal(bag.bi_tich_so_xich_chan, 1);
    assert.equal(quest.finishBiTichQuest("bi_tich_hoa_cau"), false);
});

test("public equipment preparation supplies one replacement only before the leaf lesson completes", () => {
    const { quest, bag, equipment } = publicTutorial();
    assert.equal(quest.acceptEquipmentTask(), true);
    delete bag.phi_diep;
    quest.acceptEquipmentTask();
    assert.equal(bag.phi_diep, 1);
    assert.equal(quest.flags.rw_cap_lai_phi_diep, true);
    delete bag.phi_diep;
    quest.acceptEquipmentTask();
    assert.equal(bag.phi_diep, undefined);
    const owned = publicTutorial();
    owned.equipment.phi_hanh = "phi_diep";
    owned.quest.acceptEquipmentTask();
    assert.equal(owned.quest.flags.phi_diep_da_trao, true);
    assert.equal(owned.quest.flags.da_trang_bi_phi_diep, true);
    assert.equal(owned.bag.phi_diep, undefined);
    delete owned.equipment.phi_hanh;
    owned.quest.acceptEquipmentTask();
    assert.equal(owned.bag.phi_diep, undefined);
    assert.equal(owned.quest.flags.rw_cap_lai_phi_diep, undefined);
    assert.deepEqual(equipment, {});
});
