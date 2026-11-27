# Pixel public auction implementation

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

Date: 2026-11-27. Implementation: `src/systems/social_auction.rs`.

This implements a complete local server lifecycle for the public auction UI. It follows the inspected client protocol and public bid arithmetic. Offer generation and backend persistence policies below are explicitly local design choices, not verified replicas of the unavailable public backend.

## Protocol boundaries

The public sources are `frontend/src/engine/03_cultivation_and_game_systems.js`, module 73 (`DauGia`), `frontend/src/engine/08_entities_network_and_gateway.js`, module 469 (`DauGiaUI`), and `data/world_data.json` → `DauGia`.

- `daugia.xem {}` returns `ok`, authoritative `bayGio`, `mo` as session ID strings, `phien`, `daChot`, and nullable `cho={stones,items:[[itemId,n]]}`.
- Each session supplies `ma,itemId,n,giaKhoi,buoc,toiThieu,batDau,ketThuc,canhGioi,khoa,trangThai,dan,cuaToi,soLan,luotGan,xong`. Bidder packets expose names and prices; private account IDs, refunds belonging to other accounts, and receipt keys are excluded.
- `daugia.tra {ma,gia,requestId}` returns the updated single `phien` on success. No packet can select the reward, quantity, binding, opening price, owner, deadline or winning account.
- `daugia.nhan {}` claims only canonical refunds and expired winning lots belonging to the authenticated account. The UI refreshes `daugia.xem` after success. Repeating a completed claim succeeds with zero newly granted rewards.
- The browser path is the existing NPC/button → `DauGiaUI.open` → `Gateway.cmd` → `handle_social_cmd` → auction handler. Auction commands acquire `market_lock` before the room lock, just like the regular player market.

`hacthi.dauGia` / `hacthi.boPhieu` are a separate sealed Hắc Phiếu auction. `daogia.buy` is the Đạo Gia formation-board exchange. Neither is implemented or represented as completed by this public-auction module.

## Public price rules implemented

- Prices are integers from 10 to 100,000,000 Linh Thạch; the server rejects malformed numbers instead of coercing them.
- Opening minimum equals the opening price. Base step is `max(1,round(opening*0.05))`.
- After a bid, the step is `max(baseStep,ceil(highestBid*0.03))`; the next bid must cover the previous bid plus that step. If the next minimum exceeds the price ceiling, further bids are refused.
- The current leader cannot bid again. Sessions reject bids before their start or at/after their authoritative deadline. Optional realm requirements are checked against the server save's `realm` progression.
- The catalog exposes a 60-second extension constant; the exact late-bid scheduling behavior of the public backend was not established. The local anti-sniping choice is described below.

## Explicit local lifecycle and economy rules

- The server creates one new system-owned lot every 30 minutes and advertises the current lot plus the next two. IDs are deterministic: `auction:public:<epoch-half-hour>`. Already saved lots retain their identity, offer and deadline across restarts.
- The fixed six-lot rotation is: ten `linh_ngu` at 1,000 LT; one `luc_tinh_thach` at 2,000; five `tu_khi_dan` at 750; three `tran_than_thach` at 1,200; five `ngu_hanh_thao` at 1,500; one `bao_menh_phu` at 2,000. All these identities exist in the shipped catalog. These quantities, prices and rotation are local choices. All current system rewards are bound; there is no extra realm gate on these six offers.
- A valid bid pays the entire stated price immediately. The previous leader's whole bid moves into a refund credit in the same transaction. Refunds are claimable immediately through `daugia.nhan`; an offline player does not need a live save mutation. A later bid does not silently net unclaimed refunds against its price.
- No bidding or refund fee is charged. The winning payment is the system sale's proceeds in the settled lot; it is not refunded when the reward is claimed. Wallets, outstanding refund credits and auction payments reconcile exactly in the conservation test.
- A bid leaves at least 60 seconds until the deadline: `end=max(oldEnd,serverNow+60000)`. Upcoming sessions keep their own deterministic schedules.
- Expiration is evaluated on each auction request using the server clock. A closed session never reopens if the supplied test clock moves backward. A winner's item becomes claimable once the lot closes. There is no need for an online winner or bidder when a session expires.
- Bid request IDs are scoped to the authenticated account and session, hashed into server receipts. Identical retries return the original successful response without another debit; reusing that key for another price fails. Receipts persist with the lot. Claim markers and refund removal make repeated/lost-ACK claims harmless without a client claim ID.
- A session accepts at most 1,024 successful bids and at most 20 nonclosed lots may exist. Old settled lots are retained for at least 24 hours; lots with any unclaimed refund or winning award are retained without a time limit. Once fully settled, an old lot can be pruned. Its expired ID cannot be regenerated by the forward rotation or used to bid again.
- Every quantity and money addition is checked. Wallets and aggregated credits must remain within JavaScript's exact integer range. A multi-item claim checks capacity sequentially on a staged save, so one free slot cannot accept several new item types. Failure leaves all credits, item claims, wallet values and receipts unchanged.
- A small client fix removes signed-32-bit coercion in the auction wallet display, so an otherwise valid balance above 2,147,483,647 is not rendered as negative.

## Durable storage and isolation

Auction rows use `MarketListing.auction: Option<Value>` and share the existing `market.json` / `market_transaction.json` redo journal. The optional field is omitted for ordinary listings, and old market saves deserialize unchanged. New auction metadata is strictly decoded and checked before use.

The handler stages a cloned save and complete auction book. A successful mutation enters `AppState::transact_market`, which serializes the account snapshot and all market/auction rows in one journal commit. Failures before publication restore both the wallet and complete escrow book. After publication, the canonical debit and receipt remain; snapshot materialization is retried before any subsequent success, including a cached bid response. Startup recovery resolves a committed journal before loading accounts and market rows. Account authentication fields are loaded after the gameplay closure, so credential rotation is preserved.

Auction rows are explicitly excluded from every ordinary-market path: availability/listing counts, browse, pending totals, direct buy, withdrawal and claims. The normal market cannot purchase a system lot at its opening price or withdraw its reward.

As with the existing market, auction transactions are currently refused when the server runs with PostgreSQL mirroring, whose independent writes do not provide this cross-collection commit boundary. This limitation is reported as an error, not a fake closed/empty successful activity.

## Tests

The Rust module includes tests for real durable view/session generation; old-save compatibility; public minimum/percentage steps and ceiling; duplicate bid/self-bid; early/expired/late-extension bids; malformed packets, catalog and money; offline refunds and winning claims across actual `AppState::new` restarts; lost ACK and post-publication journal recovery; a failure after staging but before journal publication; full-bag and monetary-overflow rollback; normal-market isolation; two rooms racing for one lot; three-player conservation; old unresolved lot retention; and credentials rotating inside a commit.

`frontend/tests/auction-protocol.test.cjs` executes the actual public `DauGia` and `DauGiaUI` modules with a DOM harness. It checks list/detail rendering, the exact bid payload, applying the leading bid, claim/refresh, pending rewards/refunds, upcoming/ceiling rules and large wallet display. These tests run under both `npm run test:auction` and `npm run test:market`.

Verification results are reported by the implementing agent after the coordinated Cargo/frontend runs; test presence alone is not evidence that they passed.
