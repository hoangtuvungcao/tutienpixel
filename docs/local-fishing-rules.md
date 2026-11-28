# Local authoritative fishing rules

The public assets expose the basic `Fishing` rates and the Hồ Tây (VanCan)
catalog/protocol, but not the original VanCan server's fish-weight distribution,
reel simulation, or reward probabilities. The local server therefore uses the
explicit policy below. These rules are not a claim of hidden-server parity.

## Public facts retained

- Basic `Fishing` in `web/js/engine-core-data.js`: three-second minimum wait,
  80% catch chance, then 5% `linh_ngu` versus 95% `ca_song` on a successful catch.
- `VanCan` in `web/js/engine-sprites-maps.js`: lake `van_can`, fishing khu 1,
  minimum realm `luyen_khi_7`, lake open all day, free `giun`, and the five paid
  bait IDs mapped to their `vc_moi_*` inventory items.
- Species/grades are record and display IDs, separate from bag item IDs. The
  complete public `CA` catalog has four `pham`, four `linh`, three `yeu`, two
  `giao`, and five `la` entries. The normal lake roll covers all 18 entries.
- `VanCanUI` in `web/js/engine-network-ui.js` sends flat `vc.xem`, `vc.vao`,
  `vc.quang {luc,moi}`, `vc.giat`, `vc.giu {g}`, `vc.thu`, and `vc.ra` commands.
  It receives `op:"vancan"` events with `act:"can"`, `"keo"`, and `"ket"`.
  Successful result fields are `ca`, `bac`, `can`, and `pho`; `can` is the
  integer weight displayed in **cân**, not grams or an item quantity.
- The quest compares the maximum numeric `flags.nguPho[species]` against 10,000.

## Local unpublished policy

- Basic fishing preserves the public 80%/5% roll. Its common catches select the
  four public `pham` fish; spirit catches select the four public `linh` fish.
  Weights are uniform integers from 1 through 9,999 cân for common fish and
  10,000 through 19,999 for spirit fish. The quest's threshold is attainable.
- Hồ Tây also uses an 80% landing roll. Given a landed catch, grade odds are
  70% pham, 20% linh, 5% yeu, 1% giao, and 4% la. Species within each grade are
  equally likely. Weight bands are respectively 1–9,999, 10,000–19,999,
  20,000–149,999, 150,001–199,999, and 1–99 cân. These unpublished numeric
  distributions are explicit local choices. Actual fish rewards use the legacy
  common/spirit bag IDs; a recovered bottle uses `vc_binh_ruou`; other junk
  yields Ngư Lân. Every landed lake catch grants 1/2/4/8/1 Ngư Lân by grade,
  following the public description that higher grades grant more scales.
- The existing authorized basic `fishing.catch` path records weights at any
  terrain location already accepted by its server water check. It still needs
  no paid bait. Client-supplied species, weight, rewards, counters, or flags have
  no effect. Hồ Tây casting additionally checks map, khu, realm, health, flight,
  actual nearby water, a finite power in [0,1], and server-owned bait inventory.
- `vc.xem` and `vc.vao` work before reaching the shore, matching the activity
  book. Remote entry uses the public map spawn (33,31); exit uses the public
  `LOI_VE` destination, `duoc_vien` (2,21). Travel is requested through the
  existing server-only warp path rather than trusting a payload destination.
- Every cast consumes one selected paid bait immediately; free giun is unlimited.
  Paid bait and rods do not change the local odds. Bait is not refunded on cancel,
  missed bite, escape, or a full bag at settlement. No cast can overlap another
  Hồ Tây cast or evade the shared three-second minimum by switching paths.
- A bite arrives after three seconds and allows ten seconds to hook. While
  reeling, three seconds of server-measured held input lands the fish, with a
  thirty-second timeout. Release pauses progress. Moving more than 48 pixels,
  changing map/khu, flying, or becoming downed cancels the cast. Server water
  tiles determine the float coordinates. The UI receives real bite, reel,
  cancel, and result events; tension is a stable display value in this local
  simulation rather than a recreation of the hidden original physics.
- The five public grade collections award exactly 10/20/40/80/10 Ngư Lân once.
  Completing all 18 entries awards the public Ngư Tiên title card; landing over
  150,000 cân awards the public Côn Bằng Khách card once. Bag capacity is checked
  for the entire fish/prize bundle before raising a record or announcing a prize.
- The first lake status request physically at Hồ Tây each VN day grants the
  public daily gift of five Ngọc Hà bait and two Linh Nhĩ bait. Full bags leave
  the gift eligible for a later request. A local cap permits 100 landed fish per
  VN day. `vc.doi` validates proximity to Lão Ngư, then uses every public QUAY
  item, exact price, amount, owned-item restriction, weekly limit, and shared
  five-per-week battle-talisman limit. The unpublished bottle-return price is
  locally five Ngư Lân per actual bottle. Payload prices/amounts never apply.
- `vc.bang` uses committed per-player largest catches, descending weight,
  earliest catch time, then account ID for ties. Current day/week and previous
  week are exposed in the public row shape. The VN Sunday 23:00 week boundary
  matches the public helper. Closed-week records are archived so playing in a
  later week cannot erase an unpaid result. Automatic online tick/status/board
  delivery uses the exact public rank 1/2/3/4–6/7–10 reward table, including the
  stones wallet, title card, and explicitly unbound Giáp Côn Bằng. Other item
  prizes are bound as the public UI specifies. Each player's week receipt and
  the whole payout commit together. Offline players receive their unpaid prize
  on their next fishing request or online tick; full bags leave it unpaid for
  retry. Closed top-ten placements freeze in a separate durable ledger before
  delivery or account deletion, so deleting a winner cannot promote another
  player into a second first prize. This local ledger retains 52 closed weeks;
  an advancing expiry floor prevents an older week from being rebuilt or paid
  again. Delivery timing and retention are local policies; the public server's
  private review workflow is not reproduced.

## Côn Bằng encounter

The `vc.con` command joins a server-owned cooperative encounter in lake khu 1.
The public times are 12:30 and 19:30 UTC+7, with a 30-second warning, a
six-minute encounter, and five seconds before reconnecting a broken line.
The source also declares a `keoDoLuc` marker 30 seconds after the start; it does
not expose a server rule attached to that marker. The local encounter permits
joining while the event is active. Realm, shore, health, flight, movement,
conflicting activity, and command input checks stay on the server.

The UI receives the public `conBao`, `con`, `conDut`, `conDon`, and `conKet`
events. `con` includes recipient-specific attachment, tension, charges,
contribution tier, and reconnect delay, alongside the shared remaining-work
meter. Normal casts and basic fishing cannot overlap an attached Côn line.
`vc.giu {g:0|1}` changes held input; `vc.thu` and `vc.ra` detach it.

The original work, tension, damage, tier thresholds, and quantities are not
public. The local defaults are configurable under
`game_data.LocalRules.vanCanCon`; values are clamped to bounded ranges in
`fishing_con.rs` and snapshotted when each round is created.

| Configuration | Local default |
| --- | --- |
| `requiredWorkMs` | 600,000 combined productive milliseconds |
| `phaseMs` | 8,000 milliseconds |
| `tensionPerSec` / `thrashTensionPerSec` / `diveTensionPerSec` | 8 / 26 / 10 |
| `releasePerSec` | 20 tension removed per second |
| `attackMs` | 20,000 milliseconds |
| `attackDamageFraction` / `attackRadius` / `attackTargets` | 0.12 maximum HP / 32 pixels / 3 players |
| `tierWorkMs` | [5,000, 30,000, 90,000] productive milliseconds |
| `tierScales` | [3, 7, 12] Ngư Lân |
| `tierBait` | [1, 2, 3] bait |
| `failureScales` | 1 Ngư Lân per contributor |
| `treasureCounts` | [1, 1, 1] independent relic drawings |

The local rhythm repeats Thở, Quẫy, Thở, Lặn, Kiệt. Held input earns
1×/0×/1×/0.4×/2× productive elapsed time in those phases; release earns none.
Tension starts at 20, rises at the configured held rate (zero while Kiệt), and
falls while released. Reaching 100 breaks the line. The next rhythm is shown
1.5 seconds ahead using the public warning constant. Ngọc rods provide one
local tension rescue; Long Cốt rods also provide one local calm-thrash charge
per round. Rods are retained. Repeated commands cannot refill charges or
manufacture elapsed time; gaps over two seconds disarm held input so absence
does not earn offline work.

At the configured attack interval, the local Bắc Minh Thủy Chưởng chooses up
to three living players, cycling deterministically through their actor IDs.
The public 500-millisecond charge and 700-millisecond flight warn of the saved
target coordinates. A player still within the configured radius at impact
takes the configured HP fraction through the ordinary combat/passive pipeline.
Moving out of that area avoids the hit. Hit receipts prevent retry damage.

The public grade identities and reward kinds are retained: Hạ gives Ngư Lân
and Ngọc Hà bait; Trung and Thượng give Ngư Lân and Linh Nhĩ bait. A failed
encounter gives contributors the local failure amount. Landing Côn also runs
three independent contribution-weighted drawings for `vc_vay_con_bang`,
`vc_rau_con_bang`, and `yeu_dan_cap_5`, so one player can win several relics.
Relics remain unbound; the tier scales and bait are bound. Thresholds, amounts,
the productive-work formula, and drawing counts above are local policy rather
than recovered private values.

Only the canonical lake-1 tick writes the `van_can_con` runtime document.
Join, hold, and cancel commands modify only their caller's normal account
draft. Durable per-member cursors reconcile a saved encounter step after an
account write failure; an immutable result fixes every entitlement before it
can be claimed. Actual items and the player's paid receipt commit together.
Full bags keep a reward unpaid for retry. A player who leaves or reconnects
receives a pending result through the ordinary online fishing tick or next
fishing request. An unpaid earlier result is retained before another round can
replace the player's personal marker.

Paid closed encounter history is retired after seven days. Unpaid awards do
not expire, including offline or full-bag awards; a player with 32 unclaimed
rounds cannot join another round until claims reduce that backlog. The current
personal cursor, unresolved results, and live history retain the receipts
needed to prevent retired rounds from being reimported. These are local
retention and admission policies.

## Authority, durability, and replay

The server rolls a catch once, verifies bag capacity, adds the actual bag fish,
increments the legacy spirit-fish counter where applicable, and raises only
that species' maximum `flags.nguPho` record. A smaller catch never lowers it.
The inventory command transaction or tick `CombatDraft` commits these changes
together before any result/state packet is published. A failed write leaves
the previous bag, record, cast progress, and outgoing packet stream unchanged
when storage rejects the write. Ambiguous acknowledgements use the existing
pending-commit recovery path and keep packets buffered until confirmation.
Command receipts use the existing server-session/rid/intent mechanism, so a
replayed cast cannot consume more bait and a replayed hold cannot land a second
fish. A completed cast is removed before its result is committed, preventing a
second tick from awarding it again. The records survive normal account reload.

Focused tests cover roll boundaries, the quest threshold, monotonic maxima,
bag-capacity rejection, terrain/cadence/bait checks, the actual cast/hook/hold
command path, rollback before publication, restart persistence, and replay or
intent substitution, public collection and weekly prizes, binding, closed-week
archival, and once-only delivery after restart. Côn tests additionally exercise
its schedule, contribution and tension phases, normal-cast exclusion, command
draft boundary, encounter document retries, damage receipts, deferred rewards,
history retention, admission limits, and the public event packet shapes.
