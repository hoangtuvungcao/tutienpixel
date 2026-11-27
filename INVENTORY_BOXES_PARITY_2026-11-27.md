# Pixel Inventory.HOP / moHop audit — 2026-11-27

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

## Scope and source

Implementation: `src/systems/inventory_boxes.rs`, loaded as the child module
`systems::inventory::boxes` by `inventory.rs`.

The authoritative local public snapshot is
`../artifacts/parity/public/tutienpixel/7b5c47a2d0ae0a31.js`, Inventory in module
`#2`. Source functions are `Inventory.HOP`, `hopPool`, `moHop`, `owns`,
`daLinhNgo`, `daoOk`, `remove`, `addBound`, `capacity`, `usedSlots` and `canFit`.
Dao rules come from `ChinhDao.khoaVat`, `ChinhDao.sapCo`, `ChinhDao.choRoi`,
and each registered dao module's `mo`/`laDo`; their public static data already
exist in `data/world_data.json`. Item/book definitions already exist in
`data/game_data.json`.

The data materializer did not export `Inventory.HOP`. `PUBLIC_HOP` is a complete
static JSON copy of all seven public entries, with the shared six-outfit arrays
expanded. A local JavaScript check evaluated the archived `c.HOP={...}`
expression using its original `u`/`m` arrays and compared JSON serialization
with `PUBLIC_HOP`: exact match. No public gameplay or authenticated endpoint was
used in this work.

## Implemented public contract

| Box | Groups and public defaults |
| --- | --- |
| Hộp Vạn Bảo | Outfit pool 6, Trúc Cơ weapon pool 14, Luyện Khí 10 weapon pool 6; one draw from each group; bound; prefer missing |
| Rương Khôi Lỗi | Pool 6; unbound; do not prefer missing |
| Rương Phi Hành | Pool 3; unbound; prefer missing |
| Hộp Quà Tân Thủ | Pool 4; do not prefer missing; any `luyen_khi_` realm prefix forces `manh_yeu_dan_cap_3`; stone outcome is uniformly 2,000–3,000 inclusive |
| Hộp Y Phục | Outfit pool 6; bound; prefer missing |
| Hộp Ngoại Trang | Outfit pool 6; unbound unless the consumed box is bound; prefer missing |
| Hộp Bí Tịch Hậu Kỳ | Pool 8 before public dao availability filtering; bound; prefer missing |

`hop.mo` opens exactly one box. The server chooses every outcome; clients do
not supply a winning item, count, pool, binding state or random sample.

`hopPool` filters missing item definitions, `requireGender`, exact public
`Inventory.daoOk`, and `ChinhDao.choRoi` for books. It intentionally does not
apply a reward's `requireRealm`, because the public `hopPool` does not. Thus a
Phàm Nhân can open a puppet box and receive a puppet which requires Trúc Cơ to
use. Box opening is not an equipment operation.

Missing-item priority counts the original bag, currently equipped copies, and
the public numeric `flags.linhNgo[item] === 1` acknowledgement. For books, it
also recognizes the existing backend's server-owned legacy boolean
`flags["learned_" + item] === true`; strings, numbers and client outcome claims
do not substitute for that boolean. This is a save compatibility adapter:
public `owns` reads the canonical numeric map, while older Rust cultivation
saves wrote only the legacy marker. The integration owner is also adding
canonical numeric writes to new learning operations. All group draws
are planned against the original save before consuming the box or adding any
of its rewards, as in public `moHop`. When every eligible item is owned, the
full eligible pool remains available and the result has `trung: true`.
Explicit `uuTienChuaCo: false` never sets that duplicate flag. A forced draw
sets `pool` to its one forced item and does not consume randomness for item
selection.

The result preserves the public shape:
`{ok:true,ket:[{ten,item,trung,pool,khoa,n}, ...]}`. Failed results contain both
the public `reason` key and a readable `why` for the online client.

## Dao helper shared with equipment

`dao_allowed(state, player, item_definition)` reproduces
`Inventory.daoOk/ChinhDao.khoaVat`. It checks actual bag relic possession via
the public `ChinhDao.DAO` and `VAT` mapping; `flags.dao` is not sufficient.
`requireDao: "chinh_ma"` accepts any carried dao relic, as the public helper
checks whether `ChinhDao.dao()` returns any dao. A known specific dao requires
its relic. An unrecognized nonempty `requireDao` follows the public
`khoaVat` behavior and has no invented restriction.

The public concepts `SAP_CO` and registered `DONG_CON` are different. An item
requiring Thể/Mị can pass `daoOk` if its relic is carried even when that
registered module's `MO` is false, since those two dao are not entries in
`SAP_CO`. Book drop filtering separately blocks the books of closed registered
dao. Nho/Huyết have public `MO: true`; Thể/Mị/Độc/Thiền have `MO: false` in this
snapshot. The eight Hậu Kỳ entries all have authoritative materialized
book-to-dao mappings, including the distinct Quỷ and Huyết books.

The public client can additionally receive server-owned `Gateway.*Mo` feature
overrides. There is no corresponding canonical runtime override structure in
the current Rust state. This implementation uses the shipped public module
`MO` values and never treats player-save flags or request data as a feature
override. If the server later exposes these gates, wire that canonical source
into `dao_open`; do not claim parity with an unknown original-server gate.

## Lossless application and integration boundary

`open_box` makes no network send. It computes all rewards, clones `p.save`,
consumes one box (including the public bound-first decrement), then preflights
and applies every grant to that clone. It assigns the clone back only after
every grant succeeds. A full bag, malformed destination count, stack overflow
or currency overflow leaves the complete original save unchanged.

Recognized positive bag entries count toward capacity. Existing canonical
server `bagSlots` is preserved within 90–300; a legacy save without that field
uses the public formula `90 + min(210, flags.oTuiThem + flags.oTuiVatPham)`.
Consuming the last box copy frees its slot before checking rewards. Existing
stacks can receive rewards without an additional slot. The public stack limit
is 9,999. The public offline `add` clamps excess counts; the server instead
rejects the whole opening before losing any box or reward. This is a deliberate
lossless server integrity rule, not evidence of the private server's full-bag
policy.

Stone rewards update `save.stones`, never `save.bag.linh_thach`, and use checked
integer addition. Binding propagation occurs only where the public group has
`khoaTheoHop: true`. A bound puppet/flying box does not bind its output.

The parent `inventory.rs` handler owns session validation, room serialization,
durable transaction commit/rollback and state/ACK ordering. It must persist the
result before sending success. Handler-level disk failure, replay and durable
journal tests are maintained by the integration owner; the pure helper suite
below does not claim to validate disk persistence by itself.

## Verification

Command:

```text
cargo test --bin tutienpixel-server systems::inventory::boxes::tests -- --nocapture
```

Result: **13 passed, 0 failed** in the integrated backend run recorded in
`../artifacts/implementation/tests-admin-timeout-2026-11-27.log`, 2026-11-27.
This includes the legacy-marker compatibility regression. That overall run
had a separate admin socket timeout, which passed when rerun on its own; the
result here is scoped to the thirteen box tests. The complete final results
are maintained in `../VERIFICATION_2026-11-27.md`.

Covered cases:

1. Complete catalogue, real definitions and the four books allowed by the public default gates.
2. Unknown/absent box rejection with unchanged save and state sequence.
3. Gender filtering, equipped ownership, missing-item priority and binding.
4. Understood-book ownership and all-owned duplicate fallback.
5. Beginner realm-prefix forced draw without RNG consumption.
6. Inclusive currency-quantity endpoints and currency kept outside the bag.
7. Exact bound-output propagation for outfit versus puppet/flying boxes.
8. Puppet duplicate policy and absence of an invented reward-realm gate.
9. Dao-token authority, ignored claimed dao and SAP_CO/DONG_CON distinction.
10. Multi-reward full-bag rollback including the box and earlier provisional grants.
11. Last-box slot reuse, canonical purchased slots and legacy flag fallback.
12. Stack and currency overflow rollback.
13. Server legacy learned-book boolean ownership, strict boolean parsing,
    missing-item priority and all-owned duplicate fallback without a numeric
    `linhNgo` map.

This branch closes the public deterministic `Inventory.HOP/moHop` helper
contract. It does not establish 100% parity for the entire game or reveal
private server feature switches.
