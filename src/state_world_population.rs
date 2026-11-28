//! Additional open-world encounters, using the existing biome art and enemy balance.
//! Apply only to the captured stock spawn lists: a server's edited catalog remains
//! authoritative, including an explicitly empty enemy list. No SQL data is rewritten.
use serde_json::{json, Value};

const PREFIX: &str = "pve_v1_";

struct Expansion {
    map: &'static str,
    stock_signature: u64,
    spawns: &'static [(&'static str, i64, i64)],
}

const EXPANSIONS: &[Expansion] = &[
    Expansion {
        map: "thanh_truc_lam",
        stock_signature: 0x95f61d586bc7168d,
        spawns: &[
            ("sau_truc", 6, 16),
            ("sau_truc", 15, 15),
            ("sau_truc", 30, 18),
            ("son_chuot", 16, 11),
            ("son_chuot", 29, 15),
            ("son_chuot", 17, 23),
        ],
    },
    Expansion {
        map: "duoc_vien",
        stock_signature: 0xd03a5a36df4596fd,
        spawns: &[
            ("doc_dang_yeu", 23, 4),
            ("doc_dang_yeu", 29, 6),
            ("doc_dang_yeu", 18, 14),
            ("doc_dang_yeu", 6, 18),
            ("doc_dang_yeu", 7, 24),
            ("doc_dang_yeu", 30, 4),
            ("xich_mang_vuong", 35, 3),
        ],
    },
    Expansion {
        map: "hang_dong_co",
        stock_signature: 0x872e1454b852576a,
        spawns: &[
            ("thach_yeu", 8, 9),
            ("thach_yeu", 22, 10),
            ("thach_yeu", 15, 12),
            ("thach_yeu", 10, 12),
            ("thach_mach_vuong", 23, 9),
        ],
    },
    Expansion {
        map: "mieu_hoang",
        stock_signature: 0xe32dc3408ab1dbb4,
        spawns: &[
            ("yeu_quai_ha_pham", 5, 2),
            ("yeu_quai_ha_pham", 5, 10),
            ("yeu_quai_ha_pham", 10, 10),
        ],
    },
    Expansion {
        map: "dong_mach_ngam",
        stock_signature: 0x32d57bd699994e88,
        spawns: &[
            ("thach_quy", 7, 2),
            ("thach_quy", 22, 10),
            ("thach_quy", 2, 16),
            ("thach_quy", 25, 20),
        ],
    },
    Expansion {
        map: "bai_da_hang_gio",
        stock_signature: 0xeb612f59e62287d6,
        spawns: &[
            ("xuyen_son_giap", 7, 4),
            ("xuyen_son_giap", 16, 15),
            ("xuyen_son_giap", 27, 15),
            ("xuyen_son_giap", 36, 22),
        ],
    },
    Expansion {
        map: "mo_linh_thach",
        stock_signature: 0x40a58fde2353947a,
        spawns: &[
            ("thach_ma", 16, 10),
            ("thach_ma", 30, 19),
            ("thach_ma", 25, 22),
            // Second wave: retain the first three IDs, fill side galleries.
            ("thach_ma", 8, 17),
            ("thach_ma", 11, 21),
            ("thach_ma", 22, 8),
            ("thach_ma", 32, 5),
            ("thach_mach_vuong", 35, 6),
        ],
    },
    Expansion {
        map: "thach_phong_thung_lung",
        stock_signature: 0xfaa0bc1db0b7c46e,
        spawns: &[
            ("xuyen_son_giap", 11, 26),
            ("xuyen_son_giap", 18, 24),
            ("xuyen_son_giap", 25, 21),
            ("xuyen_son_giap", 27, 16),
            ("xuyen_son_giap", 6, 24),
            ("xuyen_son_giap", 13, 20),
            ("xuyen_son_giap", 20, 18),
            ("xuyen_son_giap", 23, 26),
        ],
    },
    Expansion {
        map: "long_uyen",
        stock_signature: 0x7544efe69fe129f6,
        spawns: &[
            ("lu_long_tich", 6, 16),
            ("lu_long_tich", 15, 10),
            ("lu_long_tich", 34, 22),
            ("u_minh_cu_mang", 34, 24),
        ],
    },
    Expansion {
        map: "hac_phong_linh",
        stock_signature: 0xd059f45153e2898a,
        spawns: &[
            ("hac_phong_ta_tu", 18, 4),
            ("hac_phong_ta_tu", 32, 18),
            ("hac_phong_ta_tu", 55, 19),
            // Use ordinary patrols; the stage-33 ambush remains untouched.
            ("hac_phong_ta_tu", 8, 17),
            ("hac_phong_ta_tu", 20, 20),
            ("hac_phong_ta_tu", 43, 19),
            ("hac_phong_ta_tu", 45, 14),
        ],
    },
    Expansion {
        map: "van_can",
        stock_signature: 0xf874dbae68519182,
        spawns: &[
            // Shore encounters only: never require flight or enter fishing water.
            ("vc_ha_giai", 5, 14),
            ("vc_thuy_xa", 10, 27),
            ("vc_thuy_yeu", 23, 3),
            ("vc_ha_giai", 45, 25),
            ("u_minh_cu_mang", 39, 3),
        ],
    },
];

// FNV-1a over serde_json's canonical key ordering, one spawn per line. This
// detects catalog customization; it is not used for any security decision.
fn signature<'a>(spawns: impl Iterator<Item = &'a Value>) -> u64 {
    let mut hash = 14_695_981_039_346_656_037u64;
    for spawn in spawns {
        for byte in spawn.to_string().bytes().chain(std::iter::once(b'\n')) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(1_099_511_628_211);
        }
    }
    hash
}

fn clear_tile(map: &Value, tx: i64, ty: i64) -> bool {
    if tx < 0
        || ty < 0
        || tx >= map["width"].as_i64().unwrap_or(0)
        || ty >= map["height"].as_i64().unwrap_or(0)
    {
        return false;
    }
    let Some(tile) = map["ground"][ty as usize]
        .as_str()
        .and_then(|row| row.chars().nth(tx as usize))
    else {
        return false;
    };
    if map["legend"][tile.to_string()]["block"].as_bool() != Some(false) {
        return false;
    }
    !["props", "decorations", "interactables", "bossBoards"]
        .iter()
        .any(|field| {
            map[field]
                .as_array()
                .into_iter()
                .flatten()
                .any(|prop| prop["tx"].as_i64() == Some(tx) && prop["ty"].as_i64() == Some(ty))
        })
}

pub(super) fn enrich(map: &mut Value) {
    if map["scope"] != "shared" || map["populationExpansion"] == false {
        return;
    }
    let Some(expansion) = EXPANSIONS.iter().find(|e| map["id"] == e.map) else {
        return;
    };
    let Some(enemies) = map["enemies"].as_array() else {
        return;
    };
    let generated = |enemy: &Value| {
        enemy["id"].as_str().is_some_and(|id| {
            (1..=expansion.spawns.len()).any(|i| id == format!("{PREFIX}{}_{i}", expansion.map))
        })
    };
    if signature(enemies.iter().filter(|enemy| !generated(enemy))) != expansion.stock_signature {
        return;
    }
    let mut additions = Vec::new();
    for (index, &(enemy_type, tx, ty)) in expansion.spawns.iter().enumerate() {
        let id = format!("{PREFIX}{}_{}", expansion.map, index + 1);
        if enemies.iter().any(|enemy| {
            enemy["id"] == id
                || (enemy["tx"].as_i64() == Some(tx) && enemy["ty"].as_i64() == Some(ty))
        }) || !clear_tile(map, tx, ty)
        {
            continue;
        }
        let mut spawn = json!({"id": id, "type": enemy_type, "tx": tx, "ty": ty});
        // Preserve the herb-valley story gate used by this existing mob family.
        if enemy_type == "doc_dang_yeu" {
            spawn["requireStage"] = json!(7);
        }
        additions.push(spawn);
    }
    if let Some(enemies) = map["enemies"].as_array_mut() {
        enemies.extend(additions);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet, VecDeque};

    fn world() -> Value {
        serde_json::from_str(crate::database::seed_document_text("world_data").unwrap()).unwrap()
    }

    #[test]
    fn stock_world_gains_fifty_six_mobs_and_five_bosses_without_changing_balance() {
        let world = world();
        let mut maps: HashMap<_, _> = world["MapData"]
            .as_object()
            .unwrap()
            .values()
            .filter_map(|map| Some((map["id"].as_str()?, map.clone())))
            .collect();
        assert_eq!(maps.len(), 39);
        let count = |maps: &HashMap<&str, Value>| -> (usize, usize) {
            let enemies: Vec<_> = maps
                .values()
                .flat_map(|m| m["enemies"].as_array().into_iter().flatten())
                .collect();
            let bosses = enemies
                .iter()
                .filter(|e| world["ENEMY_DEFS"][e["type"].as_str().unwrap()]["isBoss"] == true)
                .count();
            (enemies.len(), bosses)
        };
        assert_eq!(count(&maps), (189, 8));
        for map in maps.values_mut() {
            enrich(map);
        }
        assert_eq!(count(&maps), (250, 13));
        for expansion in EXPANSIONS {
            let map = &maps[expansion.map];
            let originals = world["MapData"]
                .as_object()
                .unwrap()
                .values()
                .find(|m| m["id"] == expansion.map)
                .unwrap();
            assert_eq!(
                map["enemies"].as_array().unwrap().len(),
                originals["enemies"].as_array().unwrap().len() + expansion.spawns.len()
            );
            for spawn in map["enemies"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["id"].as_str().unwrap().starts_with(PREFIX))
            {
                let def = &world["ENEMY_DEFS"][spawn["type"].as_str().unwrap()];
                assert!(
                    def.is_object(),
                    "missing existing enemy definition: {spawn}"
                );
                if def["isBoss"] == true {
                    assert_eq!(def["respawnSec"], 3600);
                }
            }
        }
    }

    #[test]
    fn second_wave_preserves_first_wave_ids_and_original_story_gates() {
        let world = world();
        let mut new_spawns = Vec::new();
        for (id, first_wave_count, final_count) in [
            ("mo_linh_thach", 3, 19),
            ("thach_phong_thung_lung", 4, 12),
            ("hac_phong_linh", 3, 19),
            ("van_can", 0, 26),
        ] {
            let original = world["MapData"]
                .as_object()
                .unwrap()
                .values()
                .find(|map| map["id"] == id)
                .unwrap();
            let expansion = EXPANSIONS.iter().find(|e| e.map == id).unwrap();
            let mut edited = original.clone();
            edited["enemies"][0]["requireStage"] = json!(99);
            let before = edited.clone();
            enrich(&mut edited);
            assert_eq!(edited, before, "{id}: preserve custom progression gate");
            let mut disabled = original.clone();
            disabled["populationExpansion"] = json!(false);
            let before = disabled.clone();
            enrich(&mut disabled);
            assert_eq!(disabled, before, "{id}: respect population opt-out");
            let mut map = original.clone();
            let mut previous = original["enemies"].as_array().unwrap().clone();
            for (index, &(enemy_type, tx, ty)) in
                expansion.spawns.iter().take(first_wave_count).enumerate()
            {
                previous.push(json!({
                    "id": format!("{PREFIX}{id}_{}", index + 1),
                    "type": enemy_type, "tx": tx, "ty": ty,
                }));
            }
            // A map materialized by the prior version upgrades once without
            // renumbering existing enemies or changing any story-only spawn.
            map["enemies"] = json!(previous);
            enrich(&mut map);
            let enemies = map["enemies"].as_array().unwrap();
            assert_eq!(enemies.len(), final_count);
            assert_eq!(&enemies[..previous.len()], previous.as_slice());
            new_spawns.extend_from_slice(&enemies[previous.len()..]);
            let once = map.clone();
            enrich(&mut map);
            assert_eq!(map, once);
        }
        assert_eq!(new_spawns.len(), 18);
        assert_eq!(
            new_spawns
                .iter()
                .filter(
                    |spawn| world["ENEMY_DEFS"][spawn["type"].as_str().unwrap()]["isBoss"] == true
                )
                .count(),
            2
        );
        let mut forest = world["MapData"]["THANH_TRUC_LAM"].clone();
        enrich(&mut forest);
        assert_eq!(forest["enemies"].as_array().unwrap().len(), 32);
        // Existing benchmark-forest additions and their IDs stay fixed.
        assert_eq!(
            &forest["enemies"].as_array().unwrap()[26..],
            &[
                json!({"id":"pve_v1_thanh_truc_lam_1","type":"sau_truc","tx":6,"ty":16}),
                json!({"id":"pve_v1_thanh_truc_lam_2","type":"sau_truc","tx":15,"ty":15}),
                json!({"id":"pve_v1_thanh_truc_lam_3","type":"sau_truc","tx":30,"ty":18}),
                json!({"id":"pve_v1_thanh_truc_lam_4","type":"son_chuot","tx":16,"ty":11}),
                json!({"id":"pve_v1_thanh_truc_lam_5","type":"son_chuot","tx":29,"ty":15}),
                json!({"id":"pve_v1_thanh_truc_lam_6","type":"son_chuot","tx":17,"ty":23}),
            ]
        );
    }

    #[test]
    fn additions_are_reachable_clear_and_away_from_entry_points() {
        let world = world();
        for expansion in EXPANSIONS {
            let map = world["MapData"]
                .as_object()
                .unwrap()
                .values()
                .find(|m| m["id"] == expansion.map)
                .unwrap();
            let start = (
                map["spawn"]["tx"].as_i64().unwrap(),
                map["spawn"]["ty"].as_i64().unwrap(),
            );
            // Props that are not blocking may be crossed, but never host a spawn.
            let walkable = |x: i64, y: i64| -> bool {
                if x < 0
                    || y < 0
                    || x >= map["width"].as_i64().unwrap()
                    || y >= map["height"].as_i64().unwrap()
                {
                    return false;
                }
                let Some(tile) = map["ground"][y as usize]
                    .as_str()
                    .and_then(|r| r.chars().nth(x as usize))
                else {
                    return false;
                };
                map["legend"][tile.to_string()]["block"] == false
                    && !["props", "decorations"].iter().any(|field| {
                        map[field].as_array().into_iter().flatten().any(|p| {
                            p["block"] == true
                                && p["tx"].as_i64() == Some(x)
                                && p["ty"].as_i64() == Some(y)
                        })
                    })
            };
            let mut seen = HashSet::from([start]);
            let mut queue = VecDeque::from([start]);
            while let Some((x, y)) = queue.pop_front() {
                for point in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    if walkable(point.0, point.1) && seen.insert(point) {
                        queue.push_back(point);
                    }
                }
            }
            for &(enemy_type, x, y) in expansion.spawns {
                assert!(
                    clear_tile(map, x, y),
                    "{}: blocked spawn {x},{y}",
                    expansion.map
                );
                assert!(
                    seen.contains(&(x, y)),
                    "{}: unreachable spawn {x},{y}",
                    expansion.map
                );
                let distance = if world["ENEMY_DEFS"][enemy_type]["isBoss"] == true {
                    8
                } else {
                    4
                };
                let far_from = |point: &Value| {
                    (x - point["tx"].as_i64().unwrap()).pow(2)
                        + (y - point["ty"].as_i64().unwrap()).pow(2)
                        >= distance * distance
                };
                assert!(
                    far_from(&map["spawn"]),
                    "{}: spawn too near player entry",
                    expansion.map
                );
                assert!(
                    map["portals"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .all(far_from),
                    "{}: spawn too near portal",
                    expansion.map
                );
                if world["ENEMY_DEFS"][enemy_type]["isBoss"] == true {
                    for objective in map["props"].as_array().into_iter().flatten().filter(|p| {
                        p["type"] == "npc" || p["type"] == "cave_chest" || p["chopTask"].is_string()
                    }) {
                        let dx = x - objective["tx"].as_i64().unwrap();
                        let dy = y - objective["ty"].as_i64().unwrap();
                        assert!(
                            dx * dx + dy * dy >= 81,
                            "{}: boss threatens story/profession objective {}",
                            expansion.map,
                            objective["id"]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn repeated_reads_and_map_aliases_do_not_duplicate_spawns() {
        let world = world();
        let mut aliases = HashMap::new();
        for original in world["MapData"]
            .as_object()
            .unwrap()
            .values()
            .filter(|m| m["id"].is_string())
        {
            let mut map = original.clone();
            enrich(&mut map);
            let once = map.clone();
            enrich(&mut map);
            assert_eq!(map, once);
            let id = map["id"].as_str().unwrap().to_owned();
            if let Some(previous) = aliases.insert(id, map.clone()) {
                assert_eq!(map, previous);
            }
        }
    }

    #[tokio::test]
    async fn server_rooms_materialize_added_bosses_from_existing_enemy_definitions() {
        let state = crate::state::test_support::state();
        for (map, count, boss_id, enemy_type) in [
            ("duoc_vien", 21, "pve_v1_duoc_vien_7", "xich_mang_vuong"),
            (
                "hang_dong_co",
                21,
                "pve_v1_hang_dong_co_5",
                "thach_mach_vuong",
            ),
            ("long_uyen", 12, "pve_v1_long_uyen_4", "u_minh_cu_mang"),
            (
                "mo_linh_thach",
                19,
                "pve_v1_mo_linh_thach_8",
                "thach_mach_vuong",
            ),
            ("van_can", 26, "pve_v1_van_can_5", "u_minh_cu_mang"),
        ] {
            let room = state.get_or_create_room(map, 1);
            let room = room.read().await;
            assert_eq!(room.enemies.len(), count);
            let boss = &room.enemies[boss_id];
            let def = &state.world_data["ENEMY_DEFS"][enemy_type];
            assert_eq!(boss.enemy_type, enemy_type);
            assert!(boss.is_boss);
            assert_eq!(boss.hp_max, def["hp"].as_f64().unwrap());
            assert_eq!(boss.exp, def["exp"].as_i64().unwrap());
            assert_eq!(boss.respawn_sec, 3600);
        }
    }

    #[test]
    fn custom_catalogs_opt_out_and_event_maps_remain_untouched() {
        let world = world();
        let original = world["MapData"]["DUOC_VIEN"].clone();
        let mut custom = original.clone();
        custom["populationExpansion"] = json!(false);
        let before = custom.clone();
        enrich(&mut custom);
        assert_eq!(custom, before);
        let mut custom = original.clone();
        custom["enemies"] = json!([]);
        let before = custom.clone();
        enrich(&mut custom);
        assert_eq!(custom, before);
        let mut custom = original.clone();
        custom["enemies"][0]["tx"] = json!(24);
        let before = custom.clone();
        enrich(&mut custom);
        assert_eq!(custom, before);
        let mut custom = original;
        custom["enemies"][0]["requireStage"] = json!(50);
        let before = custom.clone();
        enrich(&mut custom);
        assert_eq!(custom, before);
        for original in world["MapData"]
            .as_object()
            .unwrap()
            .values()
            .filter(|m| !EXPANSIONS.iter().any(|e| m["id"] == e.map))
        {
            let mut map = original.clone();
            enrich(&mut map);
            assert_eq!(&map, original);
        }
    }
}
