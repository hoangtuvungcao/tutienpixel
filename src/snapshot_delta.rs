//! Shared room snapshots compatible with the browser's existing SnapDelta codec.
//!
//! Compare each room once, serialize once, then add only the recipient's map epoch.
//! Top-level null in a patch means deletion in that codec. A new literal null must
//! therefore replace the whole entity via pf/ef instead of being sent as a patch.
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;

const FULL_INTERVAL_TICKS: u64 = 10;
type Entities = HashMap<String, Value>;

struct Baseline {
    sequence: u64,
    last_full_sequence: u64,
    players: Entities,
    enemies: Entities,
}

/// Cloning a staged room retains an Arc, rather than cloning its snapshot records.
#[derive(Clone, Default)]
pub(crate) struct SnapshotCache {
    previous: Option<Arc<Baseline>>,
    force_full: bool,
    settle_pending: bool,
}

/// The serialized world portion is shared across all recipients in this room.
#[derive(Clone)]
pub(crate) struct SharedSnapshot {
    pub(crate) sequence: u64,
    pub(crate) full: bool,
    // JSON object without its final }, so the epoch can be appended cheaply.
    common: Arc<str>,
}

impl SharedSnapshot {
    pub(crate) fn for_epoch(&self, epoch: u32) -> String {
        let mut packet = String::with_capacity(self.common.len() + 20);
        packet.push_str(&self.common);
        write!(&mut packet, ",\"ep\":{epoch}}}")
            .expect("formatting a snapshot into a String cannot fail");
        packet
    }
}

#[derive(Serialize)]
struct SnapshotBody<'a> {
    op: &'static str,
    full: bool,
    sq: u64,
    t: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pf: Option<Vec<&'a Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ef: Option<Vec<&'a Value>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    p: Vec<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    e: Vec<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    gp: Vec<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ge: Vec<&'a str>,
}

#[derive(Default)]
struct EntityDelta<'a> {
    full: Vec<&'a Value>,
    patches: Vec<Value>,
    gone: Vec<&'a str>,
}

impl EntityDelta<'_> {
    fn is_empty(&self) -> bool {
        self.full.is_empty() && self.patches.is_empty() && self.gone.is_empty()
    }
}

fn entities(records: Vec<Value>) -> Entities {
    let mut indexed = HashMap::with_capacity(records.len());
    for record in records {
        // These records originate from server-owned to_snap_json methods. If a
        // malformed record slips through, it cannot be addressed by the codec.
        if let Some(id) = record.get("id").and_then(Value::as_str).map(str::to_owned) {
            indexed.insert(id, record);
        }
    }
    indexed
}

fn differences<'a>(previous: &'a Entities, current: &'a Entities) -> EntityDelta<'a> {
    let mut delta = EntityDelta::default();
    for (id, record) in current {
        let Some(before) = previous.get(id) else {
            delta.full.push(record);
            continue;
        };
        if before == record {
            continue;
        }
        // Indexed records are objects because they have an `id` field.
        let before = before
            .as_object()
            .expect("snapshot record must be an object");
        let after = record
            .as_object()
            .expect("snapshot record must be an object");
        if after
            .iter()
            .any(|(key, value)| value.is_null() && before.get(key) != Some(value))
        {
            delta.full.push(record);
            continue;
        }
        let mut patch = Map::new();
        for (key, value) in after {
            if before.get(key) != Some(value) {
                patch.insert(key.clone(), value.clone());
            }
        }
        for key in before.keys() {
            if !after.contains_key(key) {
                patch.insert(key.clone(), Value::Null);
            }
        }
        if !patch.is_empty() {
            patch.insert("id".into(), Value::String(id.clone()));
            delta.patches.push(Value::Object(patch));
        }
    }
    for id in previous.keys() {
        if !current.contains_key(id) {
            delta.gone.push(id);
        }
    }
    delta
}

fn positions_changed(previous: &Entities, current: &Entities) -> bool {
    current.iter().any(|(id, record)| {
        previous.get(id).is_some_and(|before| {
            before.get("x") != record.get("x") || before.get("y") != record.get("y")
        })
    })
}

impl SnapshotCache {
    /// The caller must request this after an out-of-band initial-map/resync
    /// snapshot: that snapshot can be newer than the room's previous baseline.
    pub(crate) fn force_full(&mut self) {
        self.force_full = true;
    }

    pub(crate) fn reset(&mut self) {
        self.previous = None;
        self.force_full = false;
        self.settle_pending = false;
    }

    /// Build a snapshot, omitting it when the visible room state did not
    /// change, after one stationary sample settles the browser's last velocity.
    /// The caller may still advance its local tick counter; when a
    /// later change is observed after a skipped tick, `build` emits a full
    /// keyframe because the wire sequence has a gap.  This avoids allocating
    /// and queueing a no-op packet for every idle room tick while preserving
    /// the browser codec's contiguous-delta requirement.
    pub(crate) fn build_if_changed(
        &mut self,
        sequence: u64,
        server_time_ms: i64,
        players: Vec<Value>,
        enemies: Vec<Value>,
    ) -> Option<SharedSnapshot> {
        self.build_indexed(
            sequence,
            server_time_ms,
            entities(players),
            entities(enemies),
            true,
        )
    }

    pub(crate) fn build(
        &mut self,
        sequence: u64,
        server_time_ms: i64,
        players: Vec<Value>,
        enemies: Vec<Value>,
    ) -> SharedSnapshot {
        let players = entities(players);
        let enemies = entities(enemies);
        self.build_indexed(sequence, server_time_ms, players, enemies, false)
            .expect("regular snapshot builds never skip unchanged state")
    }

    fn build_indexed(
        &mut self,
        sequence: u64,
        server_time_ms: i64,
        players: Entities,
        enemies: Entities,
        skip_unchanged: bool,
    ) -> Option<SharedSnapshot> {
        let full = self.force_full
            || self.previous.as_ref().map_or(true, |previous| {
                previous.sequence.checked_add(1) != Some(sequence)
                    || sequence.saturating_sub(previous.last_full_sequence) >= FULL_INTERVAL_TICKS
            });
        let (player_delta, enemy_delta) = if full {
            // A skipped tick leaves a sequence gap.  Inspect the deltas before
            // forcing a keyframe so unchanged idle rooms remain silent; the
            // next actual change will still get a full snapshot.
            if skip_unchanged && !self.force_full && !self.settle_pending {
                if let Some(previous) = self.previous.as_deref() {
                    let player_delta = differences(&previous.players, &players);
                    let enemy_delta = differences(&previous.enemies, &enemies);
                    if player_delta.is_empty() && enemy_delta.is_empty() {
                        return None;
                    }
                }
            }
            (
                EntityDelta {
                    full: players.values().collect(),
                    gone: self
                        .previous
                        .as_ref()
                        .map(|before| {
                            before
                                .players
                                .keys()
                                .filter(|id| !players.contains_key(*id))
                                .map(String::as_str)
                                .collect()
                        })
                        .unwrap_or_default(),
                    ..Default::default()
                },
                EntityDelta {
                    full: enemies.values().collect(),
                    gone: self
                        .previous
                        .as_ref()
                        .map(|before| {
                            before
                                .enemies
                                .keys()
                                .filter(|id| !enemies.contains_key(*id))
                                .map(String::as_str)
                                .collect()
                        })
                        .unwrap_or_default(),
                    ..Default::default()
                },
            )
        } else {
            let previous = self
                .previous
                .as_deref()
                .expect("delta must have a baseline");
            let player_delta = differences(&previous.players, &players);
            let enemy_delta = differences(&previous.enemies, &enemies);
            if skip_unchanged
                && !self.settle_pending
                && player_delta.is_empty()
                && enemy_delta.is_empty()
            {
                return None;
            }
            (player_delta, enemy_delta)
        };
        let body = SnapshotBody {
            op: "snap2",
            full,
            sq: sequence,
            t: server_time_ms,
            pf: (full || !player_delta.full.is_empty()).then_some(player_delta.full),
            ef: (full || !enemy_delta.full.is_empty()).then_some(enemy_delta.full),
            p: player_delta.patches,
            e: enemy_delta.patches,
            gp: player_delta.gone,
            ge: enemy_delta.gone,
        };
        let mut common =
            serde_json::to_string(&body).expect("server snapshot values must serialize as JSON");
        let closing = common.pop();
        debug_assert_eq!(closing, Some('}'));
        let last_full_sequence = if full {
            sequence
        } else {
            self.previous
                .as_ref()
                .map(|p| p.last_full_sequence)
                .unwrap_or(sequence)
        };
        // The renderer estimates velocity from its last two timestamped
        // positions, including idle characters. After movement, send one
        // unchanged sample so quiet-idle suppression cannot freeze an
        // extrapolated position until the client's stale-sample timeout.
        self.settle_pending = self.previous.as_ref().is_some_and(|before| {
            positions_changed(&before.players, &players)
                || positions_changed(&before.enemies, &enemies)
        });
        self.previous = Some(Arc::new(Baseline {
            sequence,
            last_full_sequence,
            players,
            enemies,
        }));
        self.force_full = false;
        Some(SharedSnapshot {
            sequence,
            full,
            common: Arc::from(common),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[derive(Default)]
    struct BrowserCodec {
        sequence: Option<u64>,
        players: Entities,
        enemies: Entities,
    }

    impl BrowserCodec {
        // Mirrors module455's top-level merge: null deletes; pf/ef replace.
        fn apply(&mut self, packet: &Value) -> bool {
            let sequence = packet["sq"].as_u64().unwrap();
            let full = packet["full"] == true;
            if !full && self.sequence.and_then(|n| n.checked_add(1)) != Some(sequence) {
                return false;
            }
            if full {
                self.players.clear();
                self.enemies.clear();
            }
            for (records, full_key, patch_key, gone_key) in [
                (&mut self.players, "pf", "p", "gp"),
                (&mut self.enemies, "ef", "e", "ge"),
            ] {
                for id in packet[gone_key].as_array().into_iter().flatten() {
                    records.remove(id.as_str().unwrap());
                }
                for record in packet[full_key].as_array().into_iter().flatten() {
                    records.insert(record["id"].as_str().unwrap().into(), record.clone());
                }
                for patch in packet[patch_key].as_array().into_iter().flatten() {
                    let Some(record) = records.get_mut(patch["id"].as_str().unwrap()) else {
                        return false;
                    };
                    let record = record.as_object_mut().unwrap();
                    for (key, value) in patch.as_object().unwrap() {
                        if value.is_null() {
                            record.remove(key);
                        } else {
                            record.insert(key.clone(), value.clone());
                        }
                    }
                }
            }
            self.sequence = Some(sequence);
            true
        }
    }

    fn packet(snapshot: &SharedSnapshot) -> Value {
        serde_json::from_str(&snapshot.for_epoch(3)).unwrap()
    }

    #[test]
    fn delta_reconstructs_joins_leaves_null_values_and_removed_fields() {
        let mut cache = SnapshotCache::default();
        let mut browser = BrowserCodec::default();
        let first = cache.build(
            7,
            12_345,
            vec![
                json!({"id":"a","x":0,"tag":"old","optional":"present"}),
                json!({"id":"b","x":2}),
            ],
            vec![json!({"id":"e1","hp":10,"burn":1,"nested":{"x":1,"y":2}})],
        );
        let full = packet(&first);
        assert_eq!(full["op"], "snap2");
        assert_eq!(full["full"], true);
        assert_eq!(full["sq"], 7);
        assert_eq!(full["t"], 12_345);
        assert_eq!(full["ep"], 3);
        assert!(browser.apply(&full));

        let second_players = vec![
            json!({"id":"a","x":1,"optional":null}),
            json!({"id":"b","x":2}),
            json!({"id":"c","x":3}),
        ];
        let second_enemies = vec![json!({"id":"e1","hp":9,"nested":{"x":1}})];
        let delta = packet(&cache.build(8, 12_445, second_players.clone(), second_enemies.clone()));
        assert_eq!(delta["full"], false);
        assert_eq!(delta["pf"].as_array().unwrap().len(), 2);
        let enemy_patch = &delta["e"][0];
        assert_eq!(
            enemy_patch,
            &json!({"id":"e1","hp":9,"burn":null,"nested":{"x":1}})
        );
        assert!(browser.apply(&delta));
        assert_eq!(browser.players, entities(second_players));
        assert_eq!(browser.enemies, entities(second_enemies));
        assert!(browser.players["a"].get("optional").unwrap().is_null());
        assert!(browser.players["a"].get("tag").is_none());

        let third_players = vec![
            json!({"id":"a","x":1,"optional":null}),
            json!({"id":"c","x":4}),
        ];
        let third_enemies = vec![json!({"id":"e2","hp":8,"tag":null})];
        let delta = packet(&cache.build(9, 12_545, third_players.clone(), third_enemies.clone()));
        assert_eq!(delta["gp"], json!(["b"]));
        assert_eq!(delta["ge"], json!(["e1"]));
        assert_eq!(delta["p"], json!([{"id":"c","x":4}]));
        assert!(browser.apply(&delta));
        assert_eq!(browser.players, entities(third_players));
        assert_eq!(browser.enemies, entities(third_enemies));
    }

    #[test]
    fn reordered_unchanged_entities_emit_no_entity_payload() {
        let mut cache = SnapshotCache::default();
        let a = json!({"id":"a","x":1,"tag":null});
        let b = json!({"id":"b","x":2});
        cache.build(1, 100, vec![a.clone(), b.clone()], vec![]);
        let delta = packet(&cache.build(2, 200, vec![b, a], vec![]));
        assert_eq!(
            delta,
            json!({"op":"snap2","full":false,"sq":2,"t":200,"ep":3})
        );
    }

    #[test]
    fn unchanged_snapshots_can_be_skipped_without_advancing_the_baseline() {
        let mut cache = SnapshotCache::default();
        let players = vec![json!({"id":"a","x":1})];
        assert!(
            cache
                .build_if_changed(1, 100, players.clone(), vec![])
                .unwrap()
                .full
        );
        assert!(cache
            .build_if_changed(2, 200, players.clone(), vec![])
            .is_none());

        // A skipped tick creates a sequence gap, but an idle room remains
        // silent. The next actual change is a full keyframe, so the browser
        // never receives an invalid delta sequence.
        assert!(cache
            .build_if_changed(4, 400, players.clone(), vec![])
            .is_none());
        let changed = cache
            .build_if_changed(5, 500, vec![json!({"id":"a","x":2})], vec![])
            .unwrap();
        assert!(changed.full);
        assert_eq!(changed.sequence, 5);

        // A forced resync must still be sent even when entities are idle.
        cache.force_full();
        assert!(
            cache
                .build_if_changed(6, 600, vec![json!({"id":"a","x":2})], vec![])
                .unwrap()
                .full
        );
    }

    #[test]
    fn movement_stop_emits_one_stationary_sample_before_quiet_idle() {
        for move_player in [true, false] {
            let mut cache = SnapshotCache::default();
            let mut browser = BrowserCodec::default();
            let records = |x| vec![json!({"id":"moving","x":x,"y":4,"st":"idle"})];
            let mut samples = Vec::new();
            for (sequence, x) in [(1, 0), (2, 11), (3, 11)] {
                let (players, enemies) = if move_player {
                    (records(x), vec![])
                } else {
                    (vec![], records(x))
                };
                let snapshot = cache
                    .build_if_changed(sequence, sequence as i64 * 100, players, enemies)
                    .expect("moving and settling samples must be sent");
                assert!(browser.apply(&packet(&snapshot)));
                let entity = if move_player {
                    &browser.players["moving"]
                } else {
                    &browser.enemies["moving"]
                };
                samples.push((sequence * 100, entity["x"].as_i64().unwrap()));
            }
            assert_eq!(samples, vec![(100, 0), (200, 11), (300, 11)]);
            // The last two positions yield zero extrapolated velocity. All
            // subsequent idle ticks stay silent, including keyframe ticks.
            for sequence in 4..=25 {
                let (players, enemies) = if move_player {
                    (records(11), vec![])
                } else {
                    (vec![], records(11))
                };
                assert!(cache
                    .build_if_changed(sequence, sequence as i64 * 100, players, enemies)
                    .is_none());
            }
            cache.force_full();
            let (players, enemies) = if move_player {
                (records(11), vec![])
            } else {
                (vec![], records(11))
            };
            assert!(
                cache
                    .build_if_changed(26, 2600, players, enemies)
                    .unwrap()
                    .full
            );
        }
    }

    #[test]
    fn periodic_full_and_forced_resync_reset_the_baseline() {
        let mut cache = SnapshotCache::default();
        assert!(cache.build(10, 0, vec![], vec![]).full);
        for sq in 11..20 {
            assert!(!cache.build(sq, 0, vec![], vec![]).full);
        }
        assert!(cache.build(20, 0, vec![], vec![]).full);
        cache.force_full();
        let forced = cache.build(21, 0, vec![], vec![]);
        assert!(forced.full);
        assert_eq!(packet(&forced)["pf"], json!([]));
        assert_eq!(packet(&forced)["ef"], json!([]));
        assert!(!cache.build(22, 0, vec![], vec![]).full);
        cache.reset();
        assert!(cache.build(23, 0, vec![], vec![]).full);
    }

    #[test]
    fn sequence_gaps_repeats_backwards_and_wrap_force_full() {
        for next in [10, 8, 7, 0] {
            let mut cache = SnapshotCache::default();
            cache.build(8, 0, vec![], vec![]);
            assert!(cache.build(next, 0, vec![], vec![]).full);
            assert!(!cache.build(next + 1, 0, vec![], vec![]).full);
        }
        let mut cache = SnapshotCache::default();
        cache.build(u64::MAX, 0, vec![], vec![]);
        assert!(cache.build(0, 0, vec![], vec![]).full);
    }

    #[test]
    fn dropped_delta_is_rejected_until_a_full_resync() {
        let mut cache = SnapshotCache::default();
        let mut browser = BrowserCodec::default();
        assert!(browser.apply(&packet(&cache.build(
            1,
            0,
            vec![json!({"id":"a","x":1})],
            vec![]
        ))));
        cache.build(2, 0, vec![json!({"id":"a","x":2})], vec![]);
        let latest = vec![json!({"id":"a","x":3})];
        assert!(!browser.apply(&packet(&cache.build(3, 0, latest.clone(), vec![]))));
        cache.force_full();
        assert!(browser.apply(&packet(&cache.build(4, 0, latest.clone(), vec![]))));
        assert_eq!(browser.players, entities(latest));
    }

    #[test]
    fn staged_clone_keeps_baseline_shared_but_advances_independently() {
        let mut cache = SnapshotCache::default();
        cache.build(1, 0, vec![json!({"id":"a","x":1})], vec![]);
        let mut staged = cache.clone();
        assert!(Arc::ptr_eq(
            cache.previous.as_ref().unwrap(),
            staged.previous.as_ref().unwrap()
        ));
        staged.build(2, 0, vec![json!({"id":"a","x":2})], vec![]);
        assert_eq!(cache.previous.as_ref().unwrap().sequence, 1);
        assert_eq!(staged.previous.as_ref().unwrap().sequence, 2);
        let shared = cache.build(2, 0, vec![json!({"id":"a","x":3})], vec![]);
        let first = packet(&shared);
        let second: Value = serde_json::from_str(&shared.for_epoch(4)).unwrap();
        assert_eq!(first["p"], second["p"]);
        assert_eq!(first["ep"], 3);
        assert_eq!(second["ep"], 4);
        assert_eq!(shared.sequence, 2);
    }

    #[test]
    fn full_snapshots_still_announce_leaves_to_the_render_gateway() {
        for forced in [false, true] {
            let mut cache = SnapshotCache::default();
            let before = vec![json!({"id":"a","x":1}), json!({"id":"b","x":2})];
            cache.build(1, 0, before.clone(), vec![json!({"id":"e1","hp":10})]);
            let next = if forced {
                cache.force_full();
                2
            } else {
                for sq in 2..11 {
                    cache.build(sq, 0, before.clone(), vec![json!({"id":"e1","hp":10})]);
                }
                11
            };
            let full = packet(&cache.build(next, 0, vec![json!({"id":"a","x":1})], vec![]));
            assert_eq!(full["full"], true);
            assert_eq!(full["gp"], json!(["b"]));
            assert_eq!(full["ge"], json!(["e1"]));
        }
    }
}
