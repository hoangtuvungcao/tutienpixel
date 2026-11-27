# Đại Hội backend parity

> Rà soát tiếp ngày 27/11/2026: giữ kết quả của từng mốc kiểm tra. Trạng thái sửa tiếp, nguồn public mới và hạn chế còn lại được đối chiếu tại [REMEDIATION_REVIEW_2026-11-27.md](REMEDIATION_REVIEW_2026-11-27.md). Số test cũ không phải kết quả của source mới.

Implemented in `src/systems/tournament.rs`, using public `Tournament`, `DaiHoiUI`, `BangNhanhUI`, and the exported `TamLo.chienLuc` strength formula from `game.d72f502f81ee.js` (archived as `artifacts/parity/public/tutienpixel/7b5c47a2d0ae0a31.js`).

- Vietnamese time schedule 09:16/13:16/17:16/20:16; public evening closures; 16 minute registration and 1 minute lobby.
- Realm registration, 256 player bracket cap, Luyện Khí lifetime championship cap, automatic lobby and isolated arena warps.
- Power of two knockout rounds and byes, 60 second entry deadline, 3 second countdown, 90 second match, 20 second reconnect grace, 12 second round break.
- Server recorded actual PvP damage, death/disconnect/withdrawal results, timeout scores, immediate per win currency/points and final rank gifts.
- Public weekend Trúc Cơ 3v3, stratified strength balancing and swap optimization, reserves, team elimination, friendly fire denial, public team UI fields.
- Team support skills and MP-restoring formations use the assigned tournament team in the exact match/map/khu. Old party, sect or flag relationships do not make opponents allies; spectators cannot receive team support. Ordinary non-tournament alliance behavior remains available outside isolated matches.
- Spectator private room entry and UI, spectator attack denial, automatic return after match.
- Persistent tournament registry and pending rewards. Account reward receipts make replay after interrupted settlement idempotent. Public daily gift flags, bound per session Tàn Đồ, participation/postgame quest flags.
- Persisted pending travel intents with non-consuming reads, destination-save acknowledgements, failed-ack rollback and restart recovery.
- NPC point exchange with quantity, gender, duplicate equipment, balance, binding and persistence failure handling.
- Stale combat/spectator markers clear when the persisted session no longer authorizes the match.

## Durable travel and recovery

`TournamentRegistry.warps` is serialized in `tournaments.json`; older registries without that field load with an empty queue. `pending_warp` only peeks, so reading or retrying a destination does not discard delivery work. The WebSocket transport transfers the player and successfully saves the destination account with `try_save_accounts()` before calling `ack_warp`.

`ack_warp` compares the complete expected intent before removing it. An acknowledgement for an older frame cannot erase a newer match assignment or result exit. If persisting the acknowledgement fails, the original intent is restored in memory and remains retryable. Repeated travel carries current player vitals and does not repeat tournament rewards; rewards have their own account receipts.

Each tournament tick reconstructs missing or obsolete travel from the current match ownership. Active fighters and spectators outside their assigned private map/khu receive the current entry intent. A finished match cannot revive a stale private entry, including an entry queued for an offline player. Players left in a finished private room receive an exit to the lobby while the session is active, or to town after the session. Obsolete lobby returns do not pull a finished participant back after they have left the tournament. Merely observing a live player at the destination does not acknowledge a queued intent before the account save is durable.

Registry snapshots are written only when serialized tournament state changes; transient health updates do not create idle per-tick database writes.

## Validation

The last completed focused run of `cargo test systems::tournament::tests -- --nocapture` passed **11 tests, 0 failed**. It covers schedule/gates, brackets to 256 players, registration/restart/I/O failure, solo actual damage/timeout/rewards, reconnect grace, 3v3 elimination/friendly fire, spectators/stale markers, daily/replay gifts, and bound exchange/ownership/gender. The two added delivery regressions are:

- `durable_warp_peek_requires_matching_ack_and_storage_failure_retains_it`: queue reload, repeatable peek, mismatched or outdated acknowledgements, failed persistence rollback, successful acknowledgement and compatibility with legacy registries.
- `restart_recovers_active_entry_and_spectators_but_never_reenters_finished_matches`: recovered fighter/spectator entries, missing intents, stale finished/offline entries, lobby exits, obsolete returns and session rollover to town.

Two separate regression tests in `src/systems/combat/effects.rs` cover tournament team support and MP-restoring formations, including an enemy who still shares the caster's old party/sect/flag, spectators, different private khu or matches, and unchanged ordinary alliance behavior. These are outside the 11-test tournament-focused count. This report update did not run an additional build or test suite.

## Remaining source limits

The public bundle supplies `BANG_NHO=32` and `HAN_CHOT_BANG_NHO=15 minutes` without the server transition algorithm; it also does not disclose a tie result rule. The local implementation uses one knockout bracket per realm and eliminates both sides on exactly equal timeout damage. Those details are not claimed to be verified public parity. The public team strength formula is available in the neighboring TamLo export; the private server input snapshot construction is not exposed. The durability and recovery behavior above describes the local implementation and does not establish identical private-server scheduling or a claim of 100% public parity.
