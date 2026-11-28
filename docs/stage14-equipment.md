# Bí Tịch equipment tutorial

The public Quest module in `frontend/src/engine/02_items_skills_and_quests.js`
opens this side quest at Luyện Khí 4, including after main stage 14. The
Gateway bindings in `07_cutscenes_and_dao_animations.js` send `bitich.point`,
`bitich.equipTask`, `bitich.start`, and `bitich.finish`.

Server actions now maintain the public saved state:

- Đại Phu's direction sets `bi_tich_dai_phu_chi` and prepares the equipment
  lesson; Tàng Kinh Lão Nhân can also prepare it directly.
- Preparation records `phi_diep_da_trao` and grants one Phi Diệp unless the
  player already owns or equips one. If lost before completing the lesson,
  exactly one replacement is guarded by `rw_cap_lai_phi_diep`.
- Successful inventory equipment actions record `da_trang_bi_truc_kiem` or
  `da_trang_bi_phi_diep` while the lesson is offered. Preparation reconciles
  already equipped items. Only the Phi Diệp flag is required to accept work.
- Completion requires an accepted quest and both actual fragments, consumes
  one of each, and grants one of the eleven public choices. It saves
  `bi_tich_chon` and the matching `phap_thuat_dung`, together with the public
  and legacy completion markers. Receiving a book does not bypass the separate
  `bitich.linhNgo` learning action.

Quest actions require the appropriate nearby NPC. Inventory capacity and stack
limits are checked before grants; completion checks capacity after fragment
consumption. Existing account and inventory transactions cover flags, items,
equipment, outgoing packets, retry, and restart. Repeated requests cannot grant
extra leaves, replacements, or reward books.

`cargo test bi_tich` covers the normal equipment command flow, every reward
choice, earlier/later progression, invalid actions, capacity limits, replay,
storage failure, retry, and restart. `node --test
frontend/tests/equipment-tutorial.test.cjs` executes the relevant actual public
Quest functions to pin the source contract.
