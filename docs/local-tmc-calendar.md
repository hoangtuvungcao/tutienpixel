# Public Tông Môn Chiến calendar

The scheduled TMC event is independent of the manual local practice mode. Its
calendar, admission, match journal, guild credits, participant saves, and reward
receipts are maintained by the server. The ordinary TMC combat implementation
still resolves the actual duels.

## Public client contracts

These rules are visible in the bundled public client and are not inferred from
an unavailable private backend:

- Tuesday and Saturday, 21:00 Vietnam time; the information window opens at
  20:45. Tuesday lasts 30 minutes and Saturday lasts 40 minutes.
- Admission is automatic. A guild needs three authenticated online members who
  have belonged to it for at least three hours.
- A normal match contains duels 1, 2, and 3. Group matches, and knockout rounds
  larger than the last eight, contain only the melee duel 3.
- The Swiss schedule has five matches per guild. Eliminated Saturday guilds
  continue in the side pool until five total turns; the knockout bracket
  continues until a champion is determined. Saturday uses groups of three or
  four when at least eight guilds enter, followed by a bracket of at most 64.
- At most 32 matches run at once. Melee normally selects ten members, while
  knockout melee selects the full frozen guild roster.
- Personal match rewards are 10/6/3 Chiến Huân for win/draw/loss. Guild treasury
  credits are 10,000/5,000/0. Knockout renown is 150/100/60/40/20 for champion,
  finalist, last four, last eight, and earlier knockout entrants respectively.
- Group winners earn the published flying chest. Group standings retain the
  group-only scores after knockout and side-pool matches begin.

## Explicit local policies

The public client does not disclose every server algorithm. This implementation
uses the following deterministic, persisted policies in those gaps:

- Swiss draws maximize fresh pairings before accepting an unavoidable rematch.
  Byes favor guilds with fewer previous byes, then the weaker standing. A main
  Swiss bye counts as a five-point match win without a personal combat reward.
- Side-pool draws use the same fresh-pairing policy. A side-pool bye counts as a
  played turn but gives neither combat points nor personal combat rewards.
- A group-winner chest belongs to each member of the frozen admitted guild
  roster. This recipient policy is local because the exact public server rule
  is not shipped in the client.
- Knockout ties compare match score, the final melee result, standing members,
  and normalized remaining HP, then a stable event/match hash. The client
  describes a random final choice; a persisted deterministic choice makes
  retries and recovery unable to reroll it.
- Draws and pending match waves survive restarts. A match already drawn is not
  silently discarded because the 32-match concurrency limit is full.

Rewards are immutable per-account receipts. A full bag retains the entire
unclaimed reward; subsequent activity ticks retry it. Offline accounts receive
the same durable entitlement. A failed persistence transaction publishes no
admission, combat packet, guild credit, or partial reward.

These rules provide a complete local implementation of the visible scheduled
workflow. They are not evidence of byte-for-byte equivalence with the private
server.
