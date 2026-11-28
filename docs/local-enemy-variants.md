# Natural enemy variants and quest progress

Implemented on 29 November 2026. Only natural map spawns (including the guarded
stock-map population expansion) roll variants. Encounter mobs, convoy carts and
Phong Địa beacons cannot generate natural mutant quest credit or material rolls.

The bundled public world catalog supplies Xuyên Sơn Giáp and Thạch Quy variants:
20× HP, 5× damage, 5× EXP, and respectively 5 / 8 linh thạch per kill before the
configured server currency rate (absolute counts, not multipliers). The server
rolls each initial spawn and respawn, first restoring its exact base stats.
The existing client variant renderer receives the separate `mu` boolean; `bd`
continues to mean burn DPS and cannot switch monster appearance.

The public catalog omits numeric spawn rates and normal material rates. This
local implementation explicitly defaults to 5% variant spawns and 1% material
drops from ordinary specimens. Override either per enemy in `game_data`:
`LocalRules.enemyVariants.<enemy_type>.spawnChance` and
`LocalRules.enemyVariants.<enemy_type>.normalMaterialChance` (0–1, inclusive).
These are local balance choices, not verified private public-server rates.

The published mutant material rates are preserved: 10% Xuyên Sơn Giáp Phiến /
Mảnh Bia Thủy Mạc, plus an independent 5% Xích Diễm Quy Đan from mutated Thạch Quy.
These additional drops use ordinary owned ground loot and inventory pickup
rules. The configured item multiplier applies to quantity/chance, including zero.
The monster death, player rewards, quest counter and outgoing loot share one
combat commit; a failed save publishes none of them.

Real matching kills now produce the stage-23 Xích Long flag and record Linh Hồ
from stage 24 through 34. The old `ha_ma_bao` flag remains readable for old saves;
killing Song Dực Ma Báo does not substitute for this Linh Hồ objective.
At stage 28, natural mutant Xuyên Sơn Giáp kills count up to 5;
at stage 36, natural mutant Thạch Quy kills count up to 100. Encounter checkpoints
record Huyết Sắc boss, Đại Phu win, Yến Lăng tộc trưởng and Hoàng Cửu Bảo kills.
Successful Vận Tiêu deliveries count toward the early quest through stage 25;
red/gold deliveries also count toward the later three-delivery objective, as
the public quest recorders allow. No client-supplied completion flags are trusted.
