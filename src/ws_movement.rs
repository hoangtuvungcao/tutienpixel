//! Collision checks for the positions reported by the public pixel client.
//!
//! Positions are the bottom centre of the feet, not the centre of the sprite.
//! The client moves X then Y each frame and only reports rounded positions at
//! 10 Hz. A report can therefore describe a valid bend around a corner even
//! when the chord between reports clips that corner. Charge a clear route's
//! length against the existing movement credit instead of trusting the chord.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::{inventory, social_competitions};
use serde_json::Value;
use std::borrow::Cow;

const TILE: f64 = 32.0;
const ROUNDING: f64 = 0.501;
const EPSILON: f64 = 1e-7;
const MAX_ROUTE_TILES: usize = 4096;
const MAX_ROUTE_VERTICES: usize = 128;

/// Public Mê moves toward its fixed cast-time anchor and stops within 18 px.
/// Reports are rounded and X/Y collision can block one axis independently, so
/// validate each reported axis rather than demanding a straight-line chord.
pub(super) fn control_heading_allowed(p: &OnlinePlayer, x: f64, y: f64, now: i64) -> bool {
    if !crate::systems::combat::status_active(p, "me", now) {
        return true;
    }
    if !(x.is_finite() && y.is_finite()) {
        return false;
    }
    let dx = x.round() - p.x.round();
    let dy = y.round() - p.y.round();
    if dx.abs() <= EPSILON && dy.abs() <= EPSILON {
        return true;
    }
    let status = &p.save["svCombatStatus"]["me"];
    let Some((mx, my)) = status["mx"]
        .as_f64()
        .zip(status["my"].as_f64())
        .filter(|(mx, my)| mx.is_finite() && my.is_finite())
    else {
        return false;
    };
    let ax = mx - p.x;
    let ay = my - p.y;
    if ax.hypot(ay) <= 18.0 {
        return false;
    }
    [(dx, ax), (dy, ay)].into_iter().all(|(step, toward)| {
        step.abs() <= EPSILON
            || (step * toward > 0.0 && step.abs() <= toward.abs() + 2.0 * ROUNDING)
    })
}

fn map_definition<'a>(state: &'a AppState, id: &str) -> Option<Cow<'a, Value>> {
    state
        .world_data
        .get("MapData")
        .and_then(Value::as_object)
        .and_then(|maps| {
            maps.get(id)
                .or_else(|| maps.get(&id.to_uppercase()))
                .or_else(|| maps.values().find(|map| map["id"].as_str() == Some(id)))
        })
        .map(Cow::Borrowed)
        .or_else(|| crate::systems::social_activities::map_definition(id).map(Cow::Owned))
}

fn equipped_item<'a>(state: &'a AppState, player: &OnlinePlayer, slot: &str) -> Option<&'a Value> {
    let id = player.save["equipment"][slot].as_str()?;
    let item = state.game_data["ITEMS"].get(id)?;
    if item["slot"].as_str() != Some(slot)
        || item["requireRealm"].as_str().is_some_and(|minimum| {
            !inventory::realm_at_least(
                player.save["realm"].as_str().unwrap_or("pham_nhan"),
                minimum,
            )
        })
    {
        return None;
    }
    Some(item)
}

/// Flight intent is a boolean. Equipment and realm come from server-owned save
/// data; an arbitrary client integer must never enable terrain bypass.
pub(super) fn allowed_fly(state: &AppState, player: &OnlinePlayer, requested: i64) -> i32 {
    if requested != 1
        || player.downed
        || player.map_id == "tam_ma"
        || social_competitions::has_convoy(player)
        || social_competitions::ladder_active(player)
        || map_definition(state, &player.map_id).is_some_and(|map| map["chienTruong"] == true)
    {
        return 0;
    }
    let Some(fly) = equipped_item(state, player, "phi_hanh").and_then(|item| item.get("fly"))
    else {
        return 0;
    };
    if !fly.is_object() {
        return 0;
    }
    let minimum = fly["realmMin"].as_str().unwrap_or_else(|| {
        state.game_data["CONFIG"]["FLY"]["REALM_MIN"]
            .as_str()
            .unwrap_or("luyen_khi_5")
    });
    i32::from(inventory::realm_at_least(
        player.save["realm"].as_str().unwrap_or("pham_nhan"),
        minimum,
    ))
}

fn positive_number(value: &Value, fallback: f64) -> f64 {
    value
        .as_f64()
        .filter(|number| number.is_finite() && *number > 0.0)
        .unwrap_or(fallback)
}

/// Maximum continuous speed of the public client's current ground/mount mode.
/// Haste, Phong Hành and control effects remain in combat's multiplier. The
/// packet's animation cannot prove run intent because running also uses walk.
pub(super) fn speed_per_second(state: &AppState, player: &OnlinePlayer, fly: i32) -> f64 {
    let config = &state.game_data["CONFIG"]["PLAYER"];
    let step = positive_number(&config["RUN_MULT"], 1.65)
        .max(positive_number(&config["WALK_MULT"], 1.485))
        .max(1.0);
    let base = positive_number(&config["SPEED"], 68.0) * step;
    if allowed_fly(state, player, i64::from(fly)) == 1 {
        let mount = equipped_item(state, player, "phi_hanh").unwrap();
        return base
            * positive_number(
                &mount["fly"]["speed"],
                positive_number(&state.game_data["CONFIG"]["FLY"]["SPEED_MULT"], 1.9),
            );
    }
    // Tâm Ma's public moveMult deliberately skips equipment and root bonuses.
    if player.map_id == "tam_ma" {
        return base;
    }
    let equipment_bonus: f64 = player.save["equipment"]
        .as_object()
        .into_iter()
        .flat_map(|equipment| equipment.keys())
        .filter_map(|slot| equipped_item(state, player, slot))
        .filter_map(|item| item["moveSpeedBonus"].as_f64())
        .filter(|number| number.is_finite() && *number > 0.0)
        .sum();
    let root_bonus = if inventory::realm_at_least(
        player.save["realm"].as_str().unwrap_or("pham_nhan"),
        "truc_co_1",
    ) {
        player.save["linhCan"]
            .as_str()
            .and_then(|root| state.game_data["LINH_CAN_CHI_SO"][root]["tocChay"].as_f64())
            .filter(|number| number.is_finite() && *number > 0.0)
            .unwrap_or(0.0)
    } else {
        0.0
    };
    base * (1.0 + equipment_bonus) * (1.0 + root_bonus)
}

#[derive(Clone, Copy, Default)]
struct Cell {
    walk: bool,
    fly: bool,
    drop: u8,
}

#[derive(Clone, Copy, Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn distance(self, other: Self) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }
}

#[derive(Clone, Copy)]
struct Rect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Rect {
    fn contains(self, point: Point) -> bool {
        point.x > self.left + EPSILON
            && point.x < self.right - EPSILON
            && point.y > self.top + EPSILON
            && point.y < self.bottom - EPSILON
    }

    /// Test the whole swept segment, including sub-pixel clips near corners.
    /// The open interior allows travel along a wall without treating contact
    /// with its boundary as an intersection.
    fn intersects(self, start: Point, end: Point) -> bool {
        let mut first = 0.0_f64;
        let mut last = 1.0_f64;
        for (origin, delta, low, high) in [
            (start.x, end.x - start.x, self.left, self.right),
            (start.y, end.y - start.y, self.top, self.bottom),
        ] {
            if delta.abs() < EPSILON {
                if origin <= low + EPSILON || origin >= high - EPSILON {
                    return false;
                }
            } else {
                let a = (low - origin) / delta;
                let b = (high - origin) / delta;
                first = first.max(a.min(b));
                last = last.min(a.max(b));
            }
        }
        first + EPSILON < last
    }
}

struct ConditionalProp {
    index: usize,
    definition: Value,
}

struct Geometry {
    id: String,
    width: usize,
    height: usize,
    half_width: f64,
    foot_height: f64,
    cells: Vec<Cell>,
    conditional: Vec<ConditionalProp>,
}

fn drop_mask(value: &Value) -> u8 {
    value.as_str().unwrap_or("").bytes().fold(0, |bits, ch| {
        bits | match ch {
            b'n' => 1,
            b's' => 2,
            b'w' => 4,
            b'e' => 8,
            _ => 0,
        }
    })
}

fn direction(start: Point, end: Point) -> u8 {
    let mut result = 0;
    if end.x < start.x - EPSILON {
        result |= 4;
    } else if end.x > start.x + EPSILON {
        result |= 8;
    }
    if end.y < start.y - EPSILON {
        result |= 1;
    } else if end.y > start.y + EPSILON {
        result |= 2;
    }
    result
}

fn prop_visible(prop: &Value, save: &Value) -> bool {
    if let Some(task) = prop["seedTask"].as_str() {
        let seed = &save["seedQuest"];
        return seed["active"] == true
            && seed["task"].as_str() == Some(task)
            && !prop["id"]
                .as_str()
                .is_some_and(|id| seed["collected"][id] == true);
    }
    if let Some(realm) = prop["requireRealm"].as_str() {
        return inventory::realm_at_least(save["realm"].as_str().unwrap_or("pham_nhan"), realm);
    }
    if prop["herb"] == true {
        return !prop["id"].as_str().is_some_and(|id| {
            save["harvested"][id]
                .as_i64()
                .is_some_and(|value| value != 0)
                || save["harvested"][id] == true
        });
    }
    true
}

impl Geometry {
    fn from_map(map: &Value, id: &str, half_width: f64, foot_height: f64) -> Option<Self> {
        let width = usize::try_from(map["width"].as_u64()?).ok()?;
        let height = usize::try_from(map["height"].as_u64()?).ok()?;
        if width == 0 || height == 0 || width > 512 || height > 512 {
            return None;
        }
        let mut cells = Vec::with_capacity(width * height);
        let legend = map.get("legend")?.as_object()?;
        let rows = map.get("ground")?.as_array()?;
        for y in 0..height {
            let row = rows.get(y)?.as_str()?;
            let mut chars = row.chars();
            for _ in 0..width {
                let ch = chars.next().unwrap_or('.').to_string();
                let entry = legend.get(&ch).or_else(|| legend.get("."))?;
                cells.push(Cell {
                    walk: entry["block"] == true,
                    fly: entry["flyBlock"] == true,
                    drop: drop_mask(&entry["flyDrop"]),
                });
            }
        }
        let mut conditional = Vec::new();
        for field in ["decorations", "props"] {
            for prop in map[field].as_array().into_iter().flatten() {
                let (Some(x), Some(y)) = (prop["tx"].as_u64(), prop["ty"].as_u64()) else {
                    continue;
                };
                if x >= width as u64 || y >= height as u64 {
                    continue;
                }
                if prop["block"] != true && prop["flyBlock"] != true {
                    continue;
                }
                let index = y as usize * width + x as usize;
                if field == "props"
                    && ["seedTask", "requireRealm", "herb"]
                        .iter()
                        .any(|key| !prop[*key].is_null())
                {
                    conditional.push(ConditionalProp {
                        index,
                        definition: prop.clone(),
                    });
                } else {
                    cells[index].walk |= prop["block"] == true;
                    if prop["flyBlock"] == true {
                        cells[index].fly = true;
                        cells[index].drop = 0;
                    }
                }
            }
        }
        Some(Self {
            id: id.into(),
            width,
            height,
            half_width,
            foot_height,
            cells,
            conditional,
        })
    }

    fn cell_blocked(&self, index: usize, flying: bool, movement: u8, save: &Value) -> bool {
        let cell = self.cells[index];
        let blocked = if flying {
            // Client resolves X/Y separately: all changing axes must be legal
            // to treat a diagonal segment as clear over a one-way cliff.
            cell.fly && (movement == 0 || cell.drop & movement != movement)
        } else {
            cell.walk
        };
        blocked
            || self.conditional.iter().any(|prop| {
                prop.index == index
                    && prop.definition[if flying { "flyBlock" } else { "block" }] == true
                    && prop_visible(&prop.definition, save)
            })
    }

    fn obstacle(&self, x: usize, y: usize) -> Rect {
        Rect {
            left: x as f64 * TILE - self.half_width + ROUNDING + 0.001,
            right: (x + 1) as f64 * TILE + self.half_width - ROUNDING,
            top: y as f64 * TILE + ROUNDING + 0.001,
            bottom: (y + 1) as f64 * TILE + self.foot_height - ROUNDING,
        }
    }

    fn inside(&self, point: Point) -> bool {
        point.x >= self.half_width - ROUNDING
            && point.x <= self.width as f64 * TILE - self.half_width + ROUNDING
            && point.y >= self.foot_height - ROUNDING
            && point.y < self.height as f64 * TILE
    }

    fn bounds(&self, from: Point, to: Point, extra: f64) -> (usize, usize, usize, usize) {
        let tile_x = |x: f64| ((x / TILE).floor().max(0.0) as usize).min(self.width - 1);
        let tile_y = |y: f64| ((y / TILE).floor().max(0.0) as usize).min(self.height - 1);
        (
            tile_x(from.x.min(to.x) - self.half_width - extra),
            tile_y(from.y.min(to.y) - self.foot_height - extra),
            tile_x(from.x.max(to.x) + self.half_width + extra),
            tile_y(from.y.max(to.y) + extra),
        )
    }

    fn point_blocked(&self, point: Point, flying: bool, save: &Value) -> bool {
        if !self.inside(point) {
            return true;
        }
        let (left, top, right, bottom) = self.bounds(point, point, 0.0);
        (top..=bottom).any(|y| {
            (left..=right).any(|x| {
                self.cell_blocked(y * self.width + x, flying, 0, save)
                    && self.obstacle(x, y).contains(point)
            })
        })
    }

    fn segment_clear(&self, from: Point, to: Point, flying: bool, save: &Value) -> bool {
        if !self.inside(from) || !self.inside(to) {
            return false;
        }
        let (left, top, right, bottom) = self.bounds(from, to, 0.0);
        let movement = direction(from, to);
        !(top..=bottom).any(|y| {
            (left..=right).any(|x| {
                self.cell_blocked(y * self.width + x, flying, movement, save)
                    && self.obstacle(x, y).intersects(from, to)
            })
        })
    }

    fn checked_distance(
        &self,
        from: Point,
        to: Point,
        flying: bool,
        save: &Value,
        budget: f64,
    ) -> Option<f64> {
        let direct = from.distance(to);
        if !direct.is_finite()
            || !budget.is_finite()
            || budget < 0.0
            || direct > budget + EPSILON
            || !self.inside(from)
            || !self.inside(to)
        {
            return None;
        }
        // Animation/identity updates must work while standing on a one-way
        // flying cliff or a server-provided initial position.
        if direct < EPSILON {
            return Some(0.0);
        }
        if self.segment_clear(from, to, flying, save) {
            return Some(direct);
        }
        // Use only paths whose complete length fits the speed credit. This
        // prevents tunnelling through a wall merely because both ends are free.
        // Every affordable bend is inside the ellipse with the reported
        // endpoints as its foci. Include its minor radius, including bends
        // perpendicular to an otherwise short direct displacement.
        let extra = (budget * budget - direct * direct).max(0.0).sqrt() * 0.5;
        let (left, top, right, bottom) = self.bounds(from, to, extra);
        if (right - left + 1) * (bottom - top + 1) > MAX_ROUTE_TILES {
            return None;
        }
        let mut vertices = vec![from, to];
        let mut add = |point: Point| {
            if from.distance(point) + point.distance(to) <= budget + EPSILON
                && !self.point_blocked(point, flying, save)
                && !vertices.iter().any(|p| p.distance(point) < EPSILON)
            {
                vertices.push(point);
            }
        };
        // Include the two axis bends used by the client's per-frame resolver.
        add(Point { x: to.x, y: from.y });
        add(Point { x: from.x, y: to.y });
        for y in top..=bottom {
            for x in left..=right {
                if !self.cell_blocked(y * self.width + x, flying, 0, save) {
                    continue;
                }
                let rect = self.obstacle(x, y);
                for point in [
                    Point {
                        x: rect.left,
                        y: rect.top,
                    },
                    Point {
                        x: rect.right,
                        y: rect.top,
                    },
                    Point {
                        x: rect.left,
                        y: rect.bottom,
                    },
                    Point {
                        x: rect.right,
                        y: rect.bottom,
                    },
                ] {
                    // Interior seams and straight wall edges do not create a
                    // turn in the union of expanded tile rectangles.
                    let corners = [-0.0001, 0.0001]
                        .into_iter()
                        .flat_map(|dx| [-0.0001, 0.0001].into_iter().map(move |dy| (dx, dy)))
                        .filter(|(dx, dy)| {
                            self.point_blocked(
                                Point {
                                    x: point.x + dx,
                                    y: point.y + dy,
                                },
                                flying,
                                save,
                            )
                        })
                        .count();
                    if corners == 1 || corners == 3 {
                        add(point);
                    }
                }
            }
        }
        if vertices.len() > MAX_ROUTE_VERTICES {
            return None;
        }
        let mut distances = vec![f64::INFINITY; vertices.len()];
        let mut visited = vec![false; vertices.len()];
        distances[0] = 0.0;
        loop {
            let next = (0..vertices.len())
                .filter(|i| !visited[*i] && distances[*i].is_finite())
                .min_by(|a, b| {
                    (distances[*a] + vertices[*a].distance(to))
                        .total_cmp(&(distances[*b] + vertices[*b].distance(to)))
                })?;
            if next == 1 {
                return Some(distances[next]);
            }
            visited[next] = true;
            for candidate in 1..vertices.len() {
                if visited[candidate] {
                    continue;
                }
                let distance = distances[next] + vertices[next].distance(vertices[candidate]);
                if distance + EPSILON < distances[candidate]
                    && distance + vertices[candidate].distance(to) <= budget + EPSILON
                    && self.segment_clear(vertices[next], vertices[candidate], flying, save)
                {
                    distances[candidate] = distance;
                }
            }
        }
    }
}

/// One immutable geometry cache per connection; changing maps replaces it.
#[derive(Default)]
pub(super) struct MovementGeometry {
    current: Option<Geometry>,
}

impl MovementGeometry {
    /// `fly` must be sanitized before computing the movement speed allowance.
    /// `max_distance` is the existing, server-owned accumulated speed credit.
    pub(super) fn checked_distance(
        &mut self,
        state: &AppState,
        player: &OnlinePlayer,
        x: f64,
        y: f64,
        fly: i32,
        max_distance: f64,
    ) -> Option<f64> {
        self.checked_distance_with_blocked(state, player, x, y, fly, max_distance, &[])
    }

    /// Event terrain is overlaid only for this intent. Restoring the cached
    /// cells also makes repaired bridges walkable without a stale-map cache.
    pub(super) fn checked_distance_with_blocked(
        &mut self,
        state: &AppState,
        player: &OnlinePlayer,
        x: f64,
        y: f64,
        fly: i32,
        max_distance: f64,
        blocked: &[(usize, usize)],
    ) -> Option<f64> {
        if ![player.x, player.y, x, y].into_iter().all(f64::is_finite) {
            return None;
        }
        if self.current.as_ref().map(|map| map.id.as_str()) != Some(&player.map_id) {
            let config = &state.game_data["CONFIG"]["PLAYER"];
            let half_width = config["HITBOX_W"].as_f64().unwrap_or(16.0) / 2.0;
            let foot_height = config["HITBOX_H"].as_f64().unwrap_or(12.0);
            self.current = Geometry::from_map(
                map_definition(state, &player.map_id)?.as_ref(),
                &player.map_id,
                half_width,
                foot_height,
            );
        }
        let mount = player.save["equipment"]["phi_hanh"].as_str().unwrap_or("");
        let over_terrain = allowed_fly(state, player, i64::from(fly)) == 1
            && state.game_data["ITEMS"][mount]["fly"]["art"] != "ngua";
        let overrides = crate::systems::social_activities::activity_terrain_overrides(
            &player.save,
            &player.map_id,
            AppState::now_ms(),
        )
        .unwrap_or_default();
        let geometry = self.current.as_mut()?;
        let mut restored = Vec::with_capacity(blocked.len() + overrides.len());
        for (x, y, is_blocked) in overrides {
            if x < geometry.width && y < geometry.height {
                let index = y * geometry.width + x;
                if !restored.iter().any(|(saved, _)| *saved == index) {
                    restored.push((index, geometry.cells[index]));
                }
                geometry.cells[index].walk = is_blocked;
                geometry.cells[index].fly = is_blocked;
                geometry.cells[index].drop = 0;
            }
        }
        for &(x, y) in blocked {
            if x < geometry.width && y < geometry.height {
                let index = y * geometry.width + x;
                if !restored.iter().any(|(saved, _)| *saved == index) {
                    restored.push((index, geometry.cells[index]));
                }
                geometry.cells[index].walk = true;
                geometry.cells[index].fly = true;
                geometry.cells[index].drop = 0;
            }
        }
        let result = geometry.checked_distance(
            Point {
                x: player.x,
                y: player.y,
            },
            Point { x, y },
            over_terrain,
            &player.save,
            max_distance,
        );
        for (index, cell) in restored {
            geometry.cells[index] = cell;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn charm_heading_uses_server_anchor_rounding_and_independent_collision_axes() {
        let state = crate::state::test_support::state();
        let mut p = crate::state::test_support::player(&state);
        p.x = 100.4;
        p.y = 100.6;
        p.save["svCombatStatus"] = json!({"me":{"until":2000,"ep":p.map_epoch,"mx":200,"my":200}});
        assert!(control_heading_allowed(&p, 110.0, 111.0, 1000));
        assert!(control_heading_allowed(&p, 110.0, 101.0, 1000));
        assert!(control_heading_allowed(&p, 100.0, 111.0, 1000));
        assert!(control_heading_allowed(&p, 100.0, 101.0, 1000));
        assert!(!control_heading_allowed(&p, 99.0, 110.0, 1000));
        assert!(!control_heading_allowed(&p, 110.0, 100.0, 1000));
        assert!(!control_heading_allowed(&p, 201.5, 111.0, 1000));
        assert!(control_heading_allowed(&p, 99.0, 99.0, 2000));
        p.map_epoch += 1;
        assert!(control_heading_allowed(&p, 99.0, 99.0, 1000));
    }

    #[test]
    fn charm_heading_stops_near_anchor_and_cannot_reuse_absent_coordinates() {
        let state = crate::state::test_support::state();
        let mut p = crate::state::test_support::player(&state);
        p.x = 100.0;
        p.y = 100.0;
        p.save["svCombatStatus"] = json!({"me":{"until":2000,"ep":p.map_epoch,"mx":118,"my":100}});
        assert!(control_heading_allowed(&p, 100.0, 100.0, 1000));
        assert!(!control_heading_allowed(&p, 101.0, 100.0, 1000));
        p.save["svCombatStatus"]["me"]["mx"] = Value::Null;
        assert!(!control_heading_allowed(&p, 101.0, 100.0, 1000));
        p.save["svCombatStatus"] = json!({"fear":{"until":2000,"ep":p.map_epoch}});
        assert!(
            control_heading_allowed(&p, 99.0, 100.0, 1000),
            "native fear input is already inverted before absolute position reporting"
        );
    }

    fn map(rows: &[&str]) -> Value {
        json!({
            "width":rows[0].len(),"height":rows.len(),"ground":rows,
            "legend":{
                ".":{"block":false},
                "#":{"block":true,"flyBlock":true},
                "~":{"block":true},
                "E":{"block":true,"flyBlock":true,"flyDrop":"e"}
            }
        })
    }

    fn geometry(rows: &[&str]) -> Geometry {
        Geometry::from_map(&map(rows), "test", 8.0, 12.0).unwrap()
    }

    #[test]
    fn feet_rectangle_rejects_sides_and_top_but_respects_integer_rounding() {
        let map = geometry(&["....", ".#..", "....", "...."]);
        let save = json!({});
        assert!(!map.point_blocked(Point { x: 24.0, y: 52.0 }, false, &save));
        assert!(map.point_blocked(Point { x: 25.0, y: 52.0 }, false, &save));
        assert!(!map.point_blocked(Point { x: 48.0, y: 76.0 }, false, &save));
        assert!(map.point_blocked(Point { x: 48.0, y: 75.0 }, false, &save));
        assert!(!map.point_blocked(Point { x: 48.0, y: 32.0 }, false, &save));
        assert!(map.point_blocked(Point { x: 48.0, y: 33.0 }, false, &save));
        assert!(map.point_blocked(Point { x: 4.0, y: 24.0 }, false, &save));
    }

    #[test]
    fn complete_wall_blocks_endpoints_that_are_both_walkable() {
        let map = geometry(&["..#..", "..#..", "..#..", "..#.."]);
        let start = Point { x: 48.0, y: 48.0 };
        let end = Point { x: 112.0, y: 48.0 };
        assert!(!map.point_blocked(start, false, &json!({})));
        assert!(!map.point_blocked(end, false, &json!({})));
        assert!(map
            .checked_distance(start, end, false, &json!({}), 200.0)
            .is_none());
    }

    #[test]
    fn client_corner_slide_is_accepted_and_charged_for_the_clear_detour() {
        let map = geometry(&[".....", ".#...", ".....", "....."]);
        let start = Point { x: 80.0, y: 52.0 };
        let end = Point { x: 56.0, y: 84.0 };
        assert!(!map.segment_clear(start, end, false, &json!({})));
        let distance = map
            .checked_distance(start, end, false, &json!({}), 56.0)
            .unwrap();
        assert!(distance > start.distance(end));
        assert!(distance <= 56.0);
        assert!(map
            .checked_distance(start, end, false, &json!({}), start.distance(end))
            .is_none());
    }

    #[test]
    fn sweep_catches_short_corner_clips_between_sampled_positions() {
        let map = geometry(&[".....", ".#...", ".....", "....."]);
        let obstacle = map.obstacle(1, 1);
        let start = Point {
            x: obstacle.right - 0.1,
            y: obstacle.bottom + 0.2,
        };
        let end = Point {
            x: obstacle.right + 0.2,
            y: obstacle.bottom - 0.1,
        };
        assert!(!map.point_blocked(start, false, &json!({})));
        assert!(!map.point_blocked(end, false, &json!({})));
        // The chord here stays outside; increasing the cut crosses an interior
        // smaller than a traditional one-pixel sweep sample.
        assert!(map.segment_clear(start, end, false, &json!({})));
        let end = Point {
            x: obstacle.right + 0.1,
            y: obstacle.bottom - 0.3,
        };
        assert!(!map.segment_clear(start, end, false, &json!({})));
    }

    #[test]
    fn decorations_props_and_conditional_quest_material_follow_client_tiles() {
        let mut data = map(&[".....", ".....", ".....", "....."]);
        data["decorations"] = json!([{"tx":1,"ty":1,"block":true}]);
        data["props"] = json!([
            {"id":"npc","tx":2,"ty":1,"block":true,"flyBlock":true},
            {"id":"bamboo","tx":3,"ty":1,"block":true,"seedTask":"truc_gia"}
        ]);
        let map = Geometry::from_map(&data, "test", 8.0, 12.0).unwrap();
        assert!(map.point_blocked(Point { x: 48.0, y: 48.0 }, false, &json!({})));
        assert!(map.point_blocked(Point { x: 80.0, y: 48.0 }, true, &json!({})));
        let position = Point { x: 112.0, y: 48.0 };
        assert!(!map.point_blocked(position, false, &json!({})));
        let save = json!({"seedQuest":{"active":true,"task":"truc_gia","collected":{}}});
        assert!(map.point_blocked(position, false, &save));
        let save =
            json!({"seedQuest":{"active":true,"task":"truc_gia","collected":{"bamboo":true}}});
        assert!(!map.point_blocked(position, false, &save));
    }

    #[test]
    fn flying_uses_one_way_cliffs_and_still_blocks_solid_objects() {
        let map = geometry(&[".....", ".E~..", ".....", "....."]);
        let west = Point { x: 16.0, y: 48.0 };
        let east = Point { x: 112.0, y: 48.0 };
        assert!(!map.segment_clear(west, east, false, &json!({})));
        assert!(map.segment_clear(west, east, true, &json!({})));
        assert!(!map.segment_clear(east, west, true, &json!({})));
        let north = Point { x: 16.0, y: 20.0 };
        let south = Point { x: 80.0, y: 84.0 };
        assert!(!map.segment_clear(north, south, true, &json!({})));
        let solid = geometry(&[".....", ".#...", ".....", "....."]);
        assert!(!solid.segment_clear(west, east, true, &json!({})));
    }

    #[test]
    fn invalid_coordinates_and_insufficient_credit_are_rejected() {
        let map = geometry(&["....", "....", "....", "...."]);
        let start = Point { x: 16.0, y: 32.0 };
        for end in [
            Point {
                x: f64::NAN,
                y: 32.0,
            },
            Point {
                x: f64::INFINITY,
                y: 32.0,
            },
            Point { x: 24.0, y: -1.0 },
            Point { x: 128.0, y: 32.0 },
        ] {
            assert!(map
                .checked_distance(start, end, false, &json!({}), 1000.0)
                .is_none());
        }
        assert!(map
            .checked_distance(start, Point { x: 48.0, y: 32.0 }, false, &json!({}), 31.9)
            .is_none());
        assert_eq!(
            map.checked_distance(start, Point { x: 48.0, y: 32.0 }, false, &json!({}), 32.0),
            Some(32.0)
        );
    }

    #[test]
    fn flight_requires_equipped_mount_realm_and_valid_boolean_intent() {
        let state = crate::state::test_support::state();
        let mut player = crate::state::test_support::player(&state);
        player.save["realm"] = json!("truc_co_1");
        assert_eq!(allowed_fly(&state, &player, 1), 0);
        player.save["equipment"]["phi_hanh"] = json!("phi_diep");
        assert_eq!(allowed_fly(&state, &player, 1), 1);
        for invalid in [-1, 0, 2, i64::MAX] {
            assert_eq!(allowed_fly(&state, &player, invalid), 0);
        }
        player.save["realm"] = json!("pham_nhan");
        assert_eq!(allowed_fly(&state, &player, 1), 0);
        player.save["realm"] = json!("truc_co_1");
        for map in ["tam_ma", "chien_truong"] {
            player.map_id = map.into();
            assert_eq!(allowed_fly(&state, &player, 1), 0);
        }
    }

    #[test]
    fn movement_speed_uses_ground_equipment_slots_and_realm_not_client_bonuses() {
        let state = crate::state::test_support::state();
        let mut player = crate::state::test_support::player(&state);
        player.save["equipment"] = json!({});
        player.save["linhCan"] = Value::Null;
        assert!((speed_per_second(&state, &player, 0) - 112.2).abs() < EPSILON);
        player.save["equipment"] = json!({
            "giay":"giay_lang_phong", "vu_khi":"mi_huong_linh",
            "fake_slot":"giay_lang_phong", "mu":"mi_huong_linh"
        });
        player.save["realm"] = json!("luyen_khi_1");
        assert!((speed_per_second(&state, &player, 0) - 112.2 * 1.04).abs() < EPSILON);
        player.save["realm"] = json!("truc_co_1");
        assert!((speed_per_second(&state, &player, 0) - 112.2 * 1.08).abs() < EPSILON);
        player.save["linhCan"] = json!("phong");
        let expected = 112.2 * 1.08 * 1.015;
        assert!((speed_per_second(&state, &player, 0) - expected).abs() < EPSILON);
        player.save["svTalismanStatus"] = json!({"haste":{"mult":9.0,"until":i64::MAX}});
        player.appearance["moveSpeedBonus"] = json!(999.0);
        assert!((speed_per_second(&state, &player, 0) - expected).abs() < EPSILON);
        player.save["realm"] = json!("luyen_khi_1");
        assert!((speed_per_second(&state, &player, 0) - 112.2 * 1.04).abs() < EPSILON);
    }

    #[test]
    fn flight_speed_uses_only_authorized_mount_and_tam_ma_skips_bonuses() {
        let state = crate::state::test_support::state();
        let mut player = crate::state::test_support::player(&state);
        player.save["realm"] = json!("truc_co_1");
        player.save["linhCan"] = json!("phong");
        player.save["equipment"] = json!({
            "phi_hanh":"phi_diep", "giay":"giay_lang_phong"
        });
        assert!((speed_per_second(&state, &player, 1) - 112.2 * 1.75).abs() < EPSILON);
        let ground = 112.2 * 1.04 * 1.015;
        assert!((speed_per_second(&state, &player, 0) - ground).abs() < EPSILON);
        assert!((speed_per_second(&state, &player, 2) - ground).abs() < EPSILON);
        player.save["equipment"]["phi_hanh"] = json!("ngua_hac_tho");
        assert!((speed_per_second(&state, &player, 1) - 112.2 * 1.7).abs() < EPSILON);
        player.save["realm"] = json!("pham_nhan");
        assert!((speed_per_second(&state, &player, 1) - 112.2).abs() < EPSILON);
        player.save["realm"] = json!("truc_co_1");
        player.map_id = "tam_ma".into();
        assert!((speed_per_second(&state, &player, 1) - 112.2).abs() < EPSILON);
    }

    #[test]
    fn current_catalog_maps_and_aliases_build_without_materializing_daily_spawns() {
        let state = crate::state::test_support::state();
        for (id, definition) in state.world_data["MapData"].as_object().unwrap() {
            if definition.get("ground").is_none() {
                continue;
            }
            assert!(
                Geometry::from_map(definition, id, 8.0, 12.0).is_some(),
                "{id}"
            );
            let alias = definition["id"].as_str().unwrap();
            assert!(map_definition(&state, alias).is_some(), "{alias}");
        }
    }

    #[test]
    fn native_rift_dynamic_maps_build_and_closed_doors_block_both_flight_modes() {
        let state = crate::state::test_support::state();
        let mut player = crate::state::test_support::player(&state);
        player.save["realm"] = json!("truc_co_1");
        player.save["equipment"] = json!({"phi_hanh":"phi_diep"});
        let now = AppState::now_ms();
        for number in 1..=5 {
            let id = format!("vet_nut_{number}");
            let definition =
                map_definition(&state, &id).expect("native map must reach collision resolver");
            assert_eq!(state.map_pixel_bounds(&id), Some((4096.0, 4096.0)));
            assert!(Geometry::from_map(&definition, &id, 8.0, 12.0).is_some());
            let cell = definition["vn"]["cuaSanh"][0][0].as_u64().unwrap() as usize;
            player.map_id = id.clone();
            player.x = (cell % 128) as f64 * TILE + 16.0;
            player.y = (cell / 128) as f64 * TILE + 24.0;
            player.save["svActivity"] = json!({
                "nativeRift":true,"kind":"vetnut","active":true,"done":false,
                "map":id,"end":now+60_000,"me":player.id,
                "doors":{"sanh":[0,0,0,0,0],"an":[0,0,0,0,0]},"walls":{},"riftLoot":[]
            });
            let mut cache = MovementGeometry::default();
            for fly in [0, 1] {
                assert!(
                    cache
                        .checked_distance(&state, &player, player.x + 2.0, player.y, fly, 4.0)
                        .is_none(),
                    "closed {id}, fly={fly}"
                );
            }
            player.save["svActivity"]["doors"]["sanh"][0] = json!(1);
            for fly in [0, 1] {
                assert_eq!(
                    cache.checked_distance(&state, &player, player.x + 2.0, player.y, fly, 4.0),
                    Some(2.0),
                    "opened {id}, fly={fly}"
                );
            }
            // Reclosing the same gate must not retain the previous intent's overlay.
            player.save["svActivity"]["doors"]["sanh"][0] = json!(0);
            assert!(cache
                .checked_distance(&state, &player, player.x + 2.0, player.y, 0, 4.0)
                .is_none());
        }
    }

    #[test]
    fn public_client_axis_steps_remain_valid_when_batched_into_network_reports() {
        let state = crate::state::test_support::state();
        let mut random = 0x68b7_1091_u32;
        for definition in state.world_data["MapData"].as_object().unwrap().values() {
            let Some(spawn) = definition.get("spawn") else {
                continue;
            };
            let id = definition["id"].as_str().unwrap();
            let Some(map) = Geometry::from_map(definition, id, 8.0, 12.0) else {
                continue;
            };
            let mut position = Point {
                x: spawn["tx"].as_f64().unwrap() * TILE + TILE / 2.0,
                y: spawn["ty"].as_f64().unwrap() * TILE + TILE / 2.0,
            };
            let save = json!({});
            assert!(!map.point_blocked(position, false, &save), "spawn {id}");
            for _ in 0..80 {
                let previous = Point {
                    x: position.x.round(),
                    y: position.y.round(),
                };
                // Six rendering frames per movement report, at a little less
                // than the server's accepted maximum movement speed.
                for _ in 0..6 {
                    random ^= random << 13;
                    random ^= random >> 17;
                    random ^= random << 5;
                    let dx = f64::from((random % 3) as i32 - 1) * 4.1;
                    let dy = f64::from(((random / 3) % 3) as i32 - 1) * 4.1;
                    // Exact rectBlocked checks from the public client, using
                    // its unrounded position and X-before-Y order.
                    let blocked = |point: Point| {
                        let tx0 = ((point.x - 8.0) / TILE).floor() as i64;
                        let tx1 = ((point.x + 8.0 - 0.001) / TILE).floor() as i64;
                        let ty0 = ((point.y - 12.0) / TILE).floor() as i64;
                        let ty1 = ((point.y - 0.001) / TILE).floor() as i64;
                        (ty0..=ty1).any(|y| {
                            (tx0..=tx1).any(|x| {
                                x < 0
                                    || y < 0
                                    || x >= map.width as i64
                                    || y >= map.height as i64
                                    || map.cell_blocked(
                                        y as usize * map.width + x as usize,
                                        false,
                                        0,
                                        &save,
                                    )
                            })
                        })
                    };
                    let horizontal = Point {
                        x: position.x + dx,
                        y: position.y,
                    };
                    if !blocked(horizontal) {
                        position = horizontal;
                    }
                    let vertical = Point {
                        x: position.x,
                        y: position.y + dy,
                    };
                    if !blocked(vertical) {
                        position = vertical;
                    }
                    position.x = position.x.clamp(9.0, map.width as f64 * TILE - 9.0);
                    position.y = position.y.clamp(13.0, map.height as f64 * TILE - 1.0);
                }
                let report = Point {
                    x: position.x.round(),
                    y: position.y.round(),
                };
                assert!(
                    map.checked_distance(previous, report, false, &save, 40.0)
                        .is_some(),
                    "{id}: {previous:?} -> {report:?}"
                );
            }
        }
    }

    #[test]
    fn dynamic_cut_tiles_block_crossing_and_repair_restores_cached_geometry() {
        let mut state = crate::state::test_support::state();
        let mut player = crate::state::test_support::player(&state);
        std::sync::Arc::get_mut(&mut state).unwrap().world_data["MapData"]["bridge_test"] =
            map(&[".....", ".....", ".....", "....."]);
        player.map_id = "bridge_test".into();
        player.x = 16.0;
        player.y = 48.0;
        let mut cache = MovementGeometry::default();
        assert_eq!(
            cache.checked_distance(&state, &player, 112.0, 48.0, 0, 96.0),
            Some(96.0)
        );
        assert!(
            cache
                .checked_distance_with_blocked(
                    &state,
                    &player,
                    112.0,
                    48.0,
                    0,
                    96.0,
                    &[(1, 1), (1, 1), (usize::MAX, usize::MAX)],
                )
                .is_none(),
            "cut tiles must block the swept route, including forged long jumps"
        );
        assert_eq!(
            cache.checked_distance(&state, &player, 112.0, 48.0, 0, 96.0),
            Some(96.0)
        );
        assert!(
            cache
                .checked_distance_with_blocked(&state, &player, 112.0, 48.0, 0, 200.0, &[(1, 1)],)
                .is_some(),
            "a real detour around a cut still consumes the route distance"
        );
        assert_eq!(
            cache.checked_distance(&state, &player, 112.0, 48.0, 0, 96.0),
            Some(96.0)
        );
    }

    #[test]
    fn changing_maps_replaces_the_single_connection_cache_and_horse_stays_on_ground() {
        let mut state = crate::state::test_support::state();
        let mut player = crate::state::test_support::player(&state);
        let mutable = std::sync::Arc::get_mut(&mut state).unwrap();
        mutable.world_data["MapData"]["movement_test"] = map(&[".....", ".~...", ".....", "....."]);
        player.map_id = "movement_test".into();
        player.x = 16.0;
        player.y = 48.0;
        player.save["realm"] = json!("truc_co_1");
        let mut cache = MovementGeometry::default();
        player.save["equipment"]["phi_hanh"] = json!("ngua_hac_tho");
        assert!(cache
            .checked_distance(&state, &player, 112.0, 48.0, 1, 96.0)
            .is_none());
        player.save["equipment"]["phi_hanh"] = json!("phi_diep");
        assert_eq!(
            cache.checked_distance(&state, &player, 112.0, 48.0, 1, 96.0),
            Some(96.0)
        );
        player.map_id = "tan_vien".into();
        player.x = 272.0;
        player.y = 848.0;
        assert_eq!(
            cache.checked_distance(&state, &player, 272.0, 848.0, 0, 0.0),
            Some(0.0)
        );
        assert_eq!(cache.current.as_ref().unwrap().id, "tan_vien");
    }
}
