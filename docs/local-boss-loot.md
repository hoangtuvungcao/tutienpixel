# Known public boss loot and Phong Song Dực threshold

`src/systems/combat/boss_loot.rs` restores the identity tables published by
`Loot` in module 25 of `02_items_skills_and_quests.js`. The activity panel in
`09_hud_and_modal_controllers.js` also displays these tables.

| Natural boss | Core | Additional known death rewards |
| --- | --- | --- |
| Thần Thú Xích Long | Yêu Đan Cấp 3 | One Linh Căn Tinh Hoa |
| Linh Hổ Trấn Sơn | Yêu Đan Cấp 4 | Yêu Huyết Cấp 4 at 20%; one Linh Căn Tinh Hoa; one Tam Yêu Linh Bội |
| Nhện Bạch Ngọc | Yêu Đan Cấp 5 | One Tam Yêu Linh Bội |
| Song Dực Ma Báo | Yêu Đan Cấp 6 | Yêu Huyết Cấp 6 at 20%; two Tẩy Niệm Phù; one Linh Căn Tinh Hoa; one Rương Phi Hành; one Tam Yêu Linh Bội |
| Giao Long | No core identity in these public tables | Ten Tẩy Niệm Phù; three Linh Căn Tinh Hoa |
| Ngân Mao Hống | Yêu Đan Cấp 2 | One uniform draw from the seven public guardian items |

The guardian pool is `giay_van_bo`, `giap_moc_tam`, `mu_bach_van`,
`mu_tieu_dao`, `mu_tu_lien`, `mu_nguyet_bach`, `tu_linh_ngoc_boi`. Selection
uses the complete seven-entry pool before checking catalog availability;
an unavailable selected item is suppressed without another draw.

The core helper returns the complete union of public `YEU_DAN` and
`YEU_DAN_CHOT_HA`, including the lower-grade suppliers. Its caller validates
the item catalog, substitutes the existing baseline core and checks that the
enemy is a natural spawn. It must not add a second generic core.

The extra-reward helper rejects artificial suppliers. A tiger or leopard
consumes exactly one independent blood roll, with success strictly below 0.2.
The fixed essence, cleansing, chest and talisman do not require a chance roll. Missing catalog entries
are suppressed without substitution. The helper selects the public blood
outcome before any local quantity rolls.

The configured server drop multiplier is local policy: after selecting the
public outcome, whole units scale its quantity and a fractional unit gets one
additional server roll. The multiplier must be positive and finite; quantities
cap at 1000. At multiplier 1, all documented guarantees and blood boundaries
are preserved without additional random draws.

`phong_song_duc` implements the finite public `phongSongDuc` rule for natural
Song Dực Ma Báo. It samples a threshold once per life as `0.2 + 0.2 * roll`,
retains it in `songDucMoc`, and selects one `phong_song_duc` when previous HP
is strictly above the threshold and new HP is at or below it. The
`songDucXong` marker prevents a second selection, including after a missing
catalog item or fractional multiplier miss. A lethal crossing is evaluated
before removing just these two fields; unrelated life fields are preserved.
Invalid suppliers, HP, rates and random samples cannot produce a reward.

The combat caller owns life UUIDs, atomic durable reward receipts and reset
on native respawn. Its bounded receipt ledger is separate from the helper's
two transient fields. Enemy lives are non-durable: restarting the server
starts a new full-HP fight with a new life and threshold. The helper itself
does not create receipt IDs or reset the entire life object.

The current combat transaction retains its existing ground-loot ownership,
expiry, inventory-capacity and pickup rules. Public chest/talisman rewards and
the leopard core are last-hit rewards. Public tiger/spider cores use a
contribution lottery, which this identity helper does not implement. Ground
loot remains killer-owned under the local caller's rules; public Giao Long
distribution is not reproduced by these quantity tables. Apart from the
finite Phong Song Dực threshold, this helper does not implement a general
mid-fight reward scheduler, unrelated rare equipment or private rates. This bounded
restoration is not a claim of complete public boss-loot parity.
