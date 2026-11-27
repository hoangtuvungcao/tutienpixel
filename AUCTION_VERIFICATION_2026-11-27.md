# Pixel public auction verification log

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

Date: 2026-11-27. Status: implementation integrated; coordinated tests and production frontend build passed. This log records the completed commands and their terminal result summaries; it does not claim the two games or every public feature are complete.

## Rust verification

Working directory: `tutienpixel`.

```text
cargo test --offline --bin tutienpixel-server systems::social_activities::auction -- --nocapture
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 314 filtered out; finished in 4.71s

cargo test --offline --all-targets
sync-assets: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
tutienpixel-server: test result: ok. 328 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 42.11s

rustfmt --edition 2021 --check src/systems/social_auction.rs
exit code: 0
```

The first targeted run had twelve passing tests and two fixture failures. The fixture set three online wallets to one million but had not durably published two of those baselines, and the ceiling-test bidder was below the lot's test realm gate. Both fixture setups were corrected, then the targeted fourteen-test suite and complete 328-test suite passed. These failures are not hidden or counted as passing runs.

Four compiler warnings were present in the final run: unused `territory_exp_multiplier` import, unread `EnemyInstance.name`, unused `AppState::save_market`, and unused `damage_player`. No new auction compile warning was emitted.

The fourteen auction test classes are:

1. Real persisted sessions and backward-compatible old ordinary market rows.
2. Public minimum/percentage step, self-bid rejection, account-scoped receipt replay and refund claim replay.
3. Expiry, offline refunds, winning bound items and repeated claims across actual `AppState::new` restarts.
4. Malformed packet values, request IDs, money, server clock, realm gate, price ceiling and catalog corruption.
5. Late-bid extension, precise deadline rejection and refusal to reopen a closed session after clock rewind.
6. Multi-item capacity and wallet overflow failures preserving all pending claims.
7. Isolation from normal market browse, buy, withdrawal and claim paths.
8. A journal rename failure injected after valid staged bid/debit, restoring wallet, receipt, all lots and unchanged account snapshot.
9. Published journal with blocked market snapshot, recovery at restart and original receipt replay without another debit.
10. Concurrent equal bids from two rooms yielding one leader and one debit through `handle_social_cmd` and the shared market lock.
11. Three-player, seven-bid wallet/payment/refund conservation across offline claims and restart.
12. Rotation retaining old unclaimed refunds and awards beyond two days, then pruning only after full settlement.
13. Account credential rotation during the gameplay transaction surviving both live and persisted snapshots.
14. Pending refund overflow rejecting the new debit and leader change atomically.

All test storage is freshly generated temporary fixture data. No live account files were read or modified by the tests.

## Frontend verification

Working directory: `tutienpixel/frontend`.

```text
npm run test:market
# tests 36
# pass 36
# fail 0

npm run test:auction
# tests 3
# pass 3
# fail 0

npm run build
> tsc --noEmit
vite v6.4.6 building for production...
✓ 1606 modules transformed.
✓ built in 16.09s
exit code: 0
```

The `test:market` total comprises three auction protocol/render tests, eleven formation retry tests, eight inventory retry tests, nine Lâm Lang retry tests and five regular market retry tests. The final standalone auction run includes the additional finite/safe-integer wallet display assertions and passed after that source change. The final production build also includes that change; the generated `web/js/engine-network-ui.js` was read back to confirm it.

The three new tests evaluate the actual public modules 73 (`DauGia`) and 469 (`DauGiaUI`), rather than a copied implementation. They cover real list/detail render logic, `ma/gia/requestId`, applying a leader update and disabling self-bids, the `[itemId,n]` pending reward shape, claim followed by a refresh, closed results, percentage steps, upcoming sessions, the price ceiling, and finite/nonnegative/safe-integer wallet display.

The production build validates the server-owned web resources. It printed the existing Vite notices that `/landing-assets/dang-nhap/chan-nui.webp` and `/assets/ui/hud-pixel/khung.png` remain runtime-resolved URLs; the build and resource validator completed successfully.

## Source and generated files

New files:

- `src/systems/social_auction.rs`: complete server lifecycle and fourteen Rust tests.
- `frontend/tests/auction-protocol.test.cjs`: actual public-module UI/protocol tests.
- `AUCTION_LOCAL_RULES_2026-11-27.md`: public evidence and explicit local rules.
- This verification log.

Modified source:

- `src/state.rs`: backward-compatible optional auction metadata on `MarketListing`.
- `src/database.rs`: ordinary PostgreSQL-loaded market rows explicitly have no auction metadata.
- `src/market_persistence.rs`: existing test listing initializer includes `auction: None`; journal implementation/schema is unchanged.
- `src/systems/social_market.rs`: auction rows excluded from availability, pending, listing/buy/withdraw/claim paths; ordinary listing initializer has no auction metadata.
- `src/systems/social_activities.rs`: module, command dispatch and shared-lock coverage; removes the closed public-auction stubs and preserves the separate Đạo Gia exchange.
- `frontend/src/engine/08_entities_network_and_gateway.js`: auction wallet display no longer wraps to a negative signed-32-bit value and clamps invalid/unsafe numbers.
- `frontend/package.json`: auction test script and inclusion in market tests.

`npm run build` regenerated the normal frontend output in `web/`, including the wallet fix in `web/js/engine-network-ui.js`. No admin, giftcode or rank source was changed. No live server was stopped, restarted or redeployed.

## Durable escrow and review boundaries

The existing market redo journal atomically commits the current authenticated account snapshot together with every auction lot, highest bid, previous-bid refund credit, winner-claim marker and bid receipt. Offline players are paid through their durable credit entitlement on their own claim, without overwriting another online save. Ordinary market endpoints cannot claim or purchase auction escrow. The authenticated account's canonical user ID owns bids and refunds, even if a presentation/player ID differs.

Local offer rotation, prices/quantities, all-bound system rewards, claim semantics, receipt scope, anti-sniping scheduling and retention are explicitly documented in `AUCTION_LOCAL_RULES_2026-11-27.md`; they are not advertised as recovered public backend rules. The current implementation operates in JSON-journal mode and refuses auctions under PostgreSQL mirroring. Expiration/rotation is evaluated on auction requests; no global world-chat announcement/admin auction-publishing feature was added. Hắc Thị sealed auction and Đạo Gia formation-board exchange remain separate work.

Cargo was handed back to the H5 combat agent immediately after the successful full Pixel run. This auction milestone is ready for independent review before the next Pixel feature batch.
