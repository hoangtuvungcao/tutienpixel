//! Pure draws for the public Tông Môn Chiến schedule.
//!
//! The scheduler supplies an already shuffled admission order. No randomness,
//! room access, persistence, or rewards belong in these helpers. Standing rows
//! use `id`, `diem`, `hs` (or `ha - biHa`), `ha`, `order` (or `tham`), and
//! `luot`. Swiss rows additionally retain `byes`; the caller increments it for
//! every `(id, None)` so a guild receives no second bye while another has none.

use serde_json::Value;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAX_BRACKET: usize = 64;

fn unique_ids(ids: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    ids.iter()
        .filter(|id| !id.is_empty() && seen.insert((*id).clone()))
        .cloned()
        .collect()
}

/// Public `chiaBang`: use groups of three or four, in caller draw order.
pub(super) fn groups(ids: &[String]) -> Vec<Vec<String>> {
    let ids = unique_ids(ids);
    let n = ids.len();
    if n == 0 {
        return Vec::new();
    }
    let count = n.div_ceil(4);
    let fours = n.saturating_sub(3 * count);
    let mut at = 0;
    (0..count)
        .map(|i| {
            let size = if n < 3 * count {
                (n - at).div_ceil(count - i)
            } else if i < fours {
                4
            } else {
                3
            };
            let group = ids[at..at + size].to_vec();
            at += size;
            group
        })
        .collect()
}

/// Public `lichBang`: round is zero based and each group plays every pair once.
pub(super) fn group_pairs(groups: &[Vec<String>], round: usize) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for group in groups {
        let schedule: &[&[(usize, usize)]] = match group.len() {
            4 => &[&[(0, 1), (2, 3)], &[(0, 2), (1, 3)], &[(0, 3), (1, 2)]],
            3 => &[&[(0, 1)], &[(0, 2)], &[(1, 2)]],
            2 => &[&[(0, 1)]],
            _ => &[],
        };
        if let Some(pairs) = schedule.get(round) {
            for &(a, b) in *pairs {
                out.push((group[a].clone(), group[b].clone()));
            }
        }
    }
    out
}

#[derive(Clone, Debug)]
struct Standing {
    id: String,
    points: f64,
    diff: f64,
    kills: f64,
    order: f64,
    played: f64,
    byes: u64,
    excluded: bool,
}

fn number(row: &Value, key: &str) -> Option<f64> {
    row[key].as_f64().filter(|n| n.is_finite())
}

impl Standing {
    fn empty(id: &str, order: usize) -> Self {
        Self {
            id: id.to_owned(),
            points: 0.0,
            diff: 0.0,
            kills: 0.0,
            order: order as f64,
            played: 0.0,
            byes: 0,
            excluded: false,
        }
    }

    fn read(row: &Value, order: usize) -> Option<Self> {
        let id = row["id"].as_str().or_else(|| row["tongId"].as_str())?;
        if id.is_empty() {
            return None;
        }
        let mut out = Self::empty(id, order);
        out.points = number(row, "diem").unwrap_or(0.0);
        out.kills = number(row, "ha").unwrap_or(0.0);
        out.diff =
            number(row, "hs").unwrap_or_else(|| out.kills - number(row, "biHa").unwrap_or(0.0));
        out.order = number(row, "order")
            .or_else(|| number(row, "tham"))
            .unwrap_or(order as f64);
        out.played = number(row, "luot").unwrap_or(0.0).max(0.0);
        out.byes = row["byes"]
            .as_u64()
            .or_else(|| row["bye"].as_u64())
            .unwrap_or(u64::from(row["bye"] == true));
        out.excluded = row["loai"] == true || row["withdrawn"] == true;
        Some(out)
    }
}

fn standings(rows: &[Value]) -> Vec<Standing> {
    let mut seen = BTreeSet::new();
    rows.iter()
        .enumerate()
        .filter_map(|(order, row)| Standing::read(row, order))
        .filter(|row| !row.excluded && seen.insert(row.id.clone()))
        .collect()
}

fn ranked(a: &Standing, b: &Standing) -> Ordering {
    b.points
        .total_cmp(&a.points)
        .then_with(|| b.diff.total_cmp(&a.diff))
        .then_with(|| b.kills.total_cmp(&a.kills))
        .then_with(|| a.order.total_cmp(&b.order))
        .then_with(|| a.id.cmp(&b.id))
}

fn normalized(a: &Standing, b: &Standing) -> Ordering {
    let per = |n: f64, rounds: f64| if rounds > 0.0 { n / rounds } else { n };
    let points = per(b.points, b.played) - per(a.points, a.played);
    if points.abs() > 1e-9 {
        return points.total_cmp(&0.0);
    }
    let diff = per(b.diff, b.played) - per(a.diff, a.played);
    if diff.abs() > 1e-9 {
        return diff.total_cmp(&0.0);
    }
    a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id))
}

fn pair_key(a: &str, b: &str) -> (String, String) {
    if a < b {
        (a.to_owned(), b.to_owned())
    } else {
        (b.to_owned(), a.to_owned())
    }
}

/// Edmonds' alternating-tree matching handles odd cycles. A greedy pairing can
/// unnecessarily rematch even when a complete fresh draw exists.
struct Matching {
    graph: Vec<Vec<usize>>,
    mate: Vec<Option<usize>>,
    parent: Vec<Option<usize>>,
    base: Vec<usize>,
    used: Vec<bool>,
    blossom: Vec<bool>,
}

impl Matching {
    fn lca(&self, mut a: usize, mut b: usize) -> usize {
        let mut path = vec![false; self.graph.len()];
        loop {
            a = self.base[a];
            path[a] = true;
            let Some(mate) = self.mate[a] else { break };
            a = self.parent[mate].expect("matched tree vertex has a parent");
        }
        loop {
            b = self.base[b];
            if path[b] {
                return b;
            }
            let mate = self.mate[b].expect("alternating paths share their root");
            b = self.parent[mate].expect("matched tree vertex has a parent");
        }
    }

    fn mark_path(&mut self, mut v: usize, base: usize, mut child: usize) {
        while self.base[v] != base {
            let mate = self.mate[v].expect("non-root blossom vertex is matched");
            self.blossom[self.base[v]] = true;
            self.blossom[self.base[mate]] = true;
            self.parent[v] = Some(child);
            child = mate;
            v = self.parent[mate].expect("blossom path reaches its base");
        }
    }

    fn augment(&mut self, root: usize) -> bool {
        self.used.fill(false);
        self.parent.fill(None);
        for (i, base) in self.base.iter_mut().enumerate() {
            *base = i;
        }
        let mut queue = VecDeque::from([root]);
        self.used[root] = true;
        while let Some(v) = queue.pop_front() {
            for edge in 0..self.graph[v].len() {
                let u = self.graph[v][edge];
                if self.base[v] == self.base[u] || self.mate[v] == Some(u) {
                    continue;
                }
                if u == root || self.mate[u].is_some_and(|m| self.parent[m].is_some()) {
                    let base = self.lca(v, u);
                    self.blossom.fill(false);
                    self.mark_path(v, base, u);
                    self.mark_path(u, base, v);
                    for i in 0..self.graph.len() {
                        if self.blossom[self.base[i]] {
                            self.base[i] = base;
                            if !self.used[i] {
                                self.used[i] = true;
                                queue.push_back(i);
                            }
                        }
                    }
                } else if self.parent[u].is_none() {
                    self.parent[u] = Some(v);
                    if let Some(mate) = self.mate[u] {
                        if !self.used[mate] {
                            self.used[mate] = true;
                            queue.push_back(mate);
                        }
                    } else {
                        let mut vertex = Some(u);
                        while let Some(at) = vertex {
                            let parent = self.parent[at];
                            vertex = parent.and_then(|p| self.mate[p]);
                            self.mate[at] = parent;
                            if let Some(parent) = parent {
                                self.mate[parent] = Some(at);
                            }
                        }
                        return true;
                    }
                }
            }
        }
        false
    }
}

fn maximum_pairs(n: usize, permitted: impl Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    let mut graph = vec![Vec::new(); n];
    for a in 0..n {
        for b in a + 1..n {
            if permitted(a, b) {
                graph[a].push(b);
                graph[b].push(a);
            }
        }
    }
    for (a, neighbours) in graph.iter_mut().enumerate() {
        neighbours.sort_by_key(|&b| (a.abs_diff(b), b));
    }
    let mut matching = Matching {
        graph,
        mate: vec![None; n],
        parent: vec![None; n],
        base: (0..n).collect(),
        used: vec![false; n],
        blossom: vec![false; n],
    };
    for root in 0..n {
        if matching.mate[root].is_none() {
            matching.augment(root);
        }
    }
    matching
        .mate
        .iter()
        .enumerate()
        .filter_map(|(a, &b)| b.filter(|&b| a < b).map(|b| (a, b)))
        .collect()
}

/// Pair standings as closely as possible while maximizing fresh opponents.
/// Odd fields give the lowest-ranked guild with the fewest prior byes a bye;
/// another equally eligible bye is used if it permits more fresh opponents.
pub(super) fn swiss_pairs(
    rows: &[Value],
    played: &[(String, String)],
    round: usize,
) -> Vec<(String, Option<String>)> {
    let mut rows = standings(rows);
    rows.sort_by(ranked);
    if rows.is_empty() {
        return Vec::new();
    }
    let played: BTreeSet<_> = played.iter().map(|(a, b)| pair_key(a, b)).collect();
    let candidates: Vec<Option<usize>> = if rows.len() % 2 == 1 {
        let least = rows.iter().map(|r| r.byes).min().unwrap_or(0);
        (0..rows.len())
            .rev()
            .filter(|&i| rows[i].byes == least)
            .map(Some)
            .collect()
    } else {
        vec![None]
    };
    let mut best: Option<(Option<usize>, Vec<usize>, Vec<(usize, usize)>)> = None;
    for bye in candidates {
        let field: Vec<_> = (0..rows.len()).filter(|i| Some(*i) != bye).collect();
        let pairs = maximum_pairs(field.len(), |a, b| {
            !played.contains(&pair_key(&rows[field[a]].id, &rows[field[b]].id))
        });
        let complete = pairs.len() * 2 == field.len();
        if best
            .as_ref()
            .is_none_or(|(_, _, old)| pairs.len() > old.len())
        {
            best = Some((bye, field, pairs));
        }
        if complete {
            break;
        }
    }
    let (bye, field, mut pairs) = best.expect("nonempty field has a draw");
    let used: BTreeSet<_> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
    let unpaired: Vec<_> = (0..field.len()).filter(|i| !used.contains(i)).collect();
    for pair in unpaired.chunks_exact(2) {
        pairs.push((pair[0], pair[1]));
    }
    pairs.sort_by_key(|&(a, b)| field[a].min(field[b]));
    let mut out: Vec<_> = pairs
        .into_iter()
        .enumerate()
        .map(|(i, (a, b))| {
            let (a, b) = if (round + i) % 2 == 0 { (a, b) } else { (b, a) };
            (rows[field[a]].id.clone(), Some(rows[field[b]].id.clone()))
        })
        .collect();
    if let Some(bye) = bye {
        out.push((rows[bye].id.clone(), None));
    }
    out
}

fn direct_winner<'a>(results: &'a [Value], a: &str, b: &str) -> Option<&'a str> {
    let result = results
        .iter()
        .rev()
        .find(|r| (r["a"] == a && r["b"] == b) || (r["a"] == b && r["b"] == a))?;
    let winner = result["winner"].as_str()?;
    if winner == a || winner == b {
        Some(winner)
    } else {
        match winner {
            "a" => result["a"].as_str(),
            "b" => result["b"].as_str(),
            _ => None,
        }
    }
}

/// Full native UI rows ranked with public `xepBang` rules. The caller supplies
/// frozen group-round rows so knockout results cannot affect group rewards.
pub(super) fn group_standings(ids: &[String], rows: &[Value], results: &[Value]) -> Vec<Value> {
    let table: BTreeMap<_, _> = rows
        .iter()
        .enumerate()
        .filter_map(|(i, row)| Standing::read(row, i))
        .map(|row| (row.id.clone(), row))
        .collect();
    let mut members: Vec<_> = unique_ids(ids)
        .iter()
        .enumerate()
        .map(|(i, id)| {
            table
                .get(id)
                .cloned()
                .unwrap_or_else(|| Standing::empty(id, i))
        })
        .filter(|row| !row.excluded)
        .collect();
    members.sort_by(|a, b| {
        let points = b.points.total_cmp(&a.points);
        if points != Ordering::Equal {
            return points;
        }
        if members_with_points(ids, &table, a.points) == 2 {
            if let Some(winner) = direct_winner(results, &a.id, &b.id) {
                if winner == a.id {
                    return Ordering::Less;
                }
                if winner == b.id {
                    return Ordering::Greater;
                }
            }
        }
        ranked(a, b)
    });
    members.into_iter().enumerate().map(|(i, standing)| {
        let mut row = rows.iter().find(|row| row["id"] == standing.id || row["tongId"] == standing.id)
            .cloned().unwrap_or_else(|| serde_json::json!({
                "diem":standing.points,"ha":standing.kills,"order":standing.order,"luot":standing.played
            }));
        row["id"] = serde_json::json!(standing.id);
        row["hang"] = serde_json::json!(i + 1);
        if number(&row, "hs").is_none() {
            row["hs"] = serde_json::json!(standing.diff);
        }
        row
    }).collect()
}

/// Public `xepBang` / `chonVaoNhanh`: group winners, then best runners-up.
/// Exactly two tied on points use their direct result before kill difference;
/// three-way ties use kill difference, kills, then admission order.
pub(super) fn qualifiers(groups: &[Vec<String>], rows: &[Value], results: &[Value]) -> Vec<String> {
    let table: BTreeMap<_, _> = rows
        .iter()
        .enumerate()
        .filter_map(|(i, r)| Standing::read(r, i))
        .map(|r| (r.id.clone(), r))
        .collect();
    let mut winners = Vec::new();
    let mut runners = Vec::new();
    let mut seen = BTreeSet::new();
    for group in groups {
        let mut members: Vec<_> = group
            .iter()
            .enumerate()
            .filter(|(_, id)| !id.is_empty() && seen.insert((*id).clone()))
            .map(|(i, id)| {
                table
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| Standing::empty(id, i))
            })
            .filter(|r| !r.excluded)
            .collect();
        members.sort_by(|a, b| {
            let points = b.points.total_cmp(&a.points);
            if points != Ordering::Equal {
                return points;
            }
            if members_with_points(group, &table, a.points) == 2 {
                if let Some(winner) = direct_winner(results, &a.id, &b.id) {
                    if winner == a.id {
                        return Ordering::Less;
                    }
                    if winner == b.id {
                        return Ordering::Greater;
                    }
                }
            }
            ranked(a, b)
        });
        if let Some(winner) = members.first() {
            winners.push(winner.clone());
        }
        if let Some(runner) = members.get(1) {
            runners.push(runner.clone());
        }
    }
    if winners.is_empty() {
        return Vec::new();
    }
    let size = winners.len().next_power_of_two().clamp(4, MAX_BRACKET);
    if winners.len() > size {
        winners.sort_by(normalized);
        winners.truncate(size);
    }
    runners.sort_by(normalized);
    let fill = size.saturating_sub(winners.len());
    winners.extend(runners.into_iter().take(fill));
    winners.into_iter().map(|r| r.id).collect()
}

fn members_with_points(group: &[String], rows: &BTreeMap<String, Standing>, points: f64) -> usize {
    let mut seen = BTreeSet::new();
    group
        .iter()
        .filter(|id| seen.insert((*id).clone()))
        .filter(|id| {
            rows.get(*id)
                .map(|r| !r.excluded && r.points == points)
                .unwrap_or(points == 0.0)
        })
        .count()
}

/// Public `bocNhanh` constraints, deterministically honoring caller seed order.
/// Never produces an empty-versus-empty pair; a missing opponent is a real bye.
pub(super) fn bracket_pairs(
    seeds: &[String],
    groups: &[Vec<String>],
) -> Vec<(String, Option<String>)> {
    let mut seeds = unique_ids(seeds);
    seeds.truncate(MAX_BRACKET);
    if seeds.is_empty() {
        return Vec::new();
    }
    let minimum = if groups.is_empty() { 2 } else { 4 };
    let size = seeds.len().next_power_of_two().clamp(minimum, MAX_BRACKET);
    let needed = seeds.len().saturating_sub(size / 2);
    let group_of: BTreeMap<_, _> = groups
        .iter()
        .enumerate()
        .flat_map(|(i, ids)| ids.iter().map(move |id| (id.clone(), i)))
        .collect();
    let mut pairs = maximum_pairs(seeds.len(), |a, b| {
        match (group_of.get(&seeds[a]), group_of.get(&seeds[b])) {
            (Some(a), Some(b)) => a != b,
            _ => true,
        }
    });
    pairs.truncate(needed);
    let mut used: BTreeSet<_> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
    let remaining: Vec<_> = (0..seeds.len()).filter(|i| !used.contains(i)).collect();
    for pair in remaining.chunks_exact(2) {
        if pairs.len() == needed {
            break;
        }
        pairs.push((pair[0], pair[1]));
        used.extend([pair[0], pair[1]]);
    }
    pairs.sort_unstable();
    let mut out: Vec<_> = pairs
        .into_iter()
        .map(|(a, b)| (seeds[a].clone(), Some(seeds[b].clone())))
        .collect();
    out.extend(
        seeds
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !used.contains(i))
            .map(|(_, id)| (id, None)),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ids(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("g{i:02}")).collect()
    }

    fn rows(n: usize) -> Vec<Value> {
        ids(n)
            .into_iter()
            .enumerate()
            .map(|(i, id)| json!({"id":id,"order":i,"diem":0,"hs":0,"ha":0,"luot":0,"byes":0}))
            .collect()
    }

    fn assert_field(draw: &[(String, Option<String>)], expected: &[String]) {
        let actual: Vec<_> = draw
            .iter()
            .flat_map(|(a, b)| std::iter::once(a.clone()).chain(b.iter().cloned()))
            .collect();
        assert_eq!(actual.len(), expected.len());
        assert_eq!(
            actual.iter().collect::<BTreeSet<_>>(),
            expected.iter().collect()
        );
    }

    #[test]
    fn tmc_schedule_draw_public_group_sizes_and_all_pairs() {
        for n in 8..=128 {
            let ids = ids(n);
            let groups = groups(&ids);
            assert!(groups.iter().all(|g| (3..=4).contains(&g.len())));
            assert_eq!(groups.concat(), ids);
            let mut seen = BTreeSet::new();
            for round in 0..3 {
                let pairs = group_pairs(&groups, round);
                let mut active = BTreeSet::new();
                for (a, b) in pairs {
                    assert!(active.insert(a.clone()));
                    assert!(active.insert(b.clone()));
                    assert!(seen.insert(pair_key(&a, &b)));
                }
            }
            assert_eq!(
                seen.len(),
                groups
                    .iter()
                    .map(|g| g.len() * (g.len() - 1) / 2)
                    .sum::<usize>()
            );
            assert!(group_pairs(&groups, 3).is_empty());
        }
        assert!(groups(&[]).is_empty());
        assert_eq!(
            groups(&ids(10)).iter().map(Vec::len).collect::<Vec<_>>(),
            [4, 3, 3]
        );
    }

    #[test]
    fn tmc_schedule_draw_five_swiss_rounds_no_repeats_or_double_bye() {
        for n in 10..=20 {
            let mut rows = rows(n);
            let mut played = Vec::new();
            let mut opponents = BTreeSet::new();
            for round in 0..5 {
                let draw = swiss_pairs(&rows, &played, round);
                assert_field(&draw, &ids(n));
                assert_eq!(draw.iter().filter(|(_, b)| b.is_none()).count(), n % 2);
                for (a, b) in draw {
                    if let Some(b) = b {
                        assert!(
                            opponents.insert(pair_key(&a, &b)),
                            "repeat for {n} guilds in round {round}"
                        );
                        played.push((a, b));
                    } else {
                        let row = rows.iter_mut().find(|r| r["id"] == a).unwrap();
                        assert_eq!(row["byes"], 0);
                        row["byes"] = json!(1);
                    }
                }
            }
        }
    }

    #[test]
    fn tmc_schedule_draw_swiss_finds_augmenting_path_before_rematch() {
        let rows = rows(4);
        // Fresh graph is 0-1, 0-2, 1-3. Greedy 0-1 would force a rematch.
        let played = vec![
            ("g00".into(), "g03".into()),
            ("g01".into(), "g02".into()),
            ("g02".into(), "g03".into()),
        ];
        let draw = swiss_pairs(&rows, &played, 0);
        assert_field(&draw, &ids(4));
        for (a, b) in draw {
            let b = b.unwrap();
            assert!(!played
                .iter()
                .any(|(x, y)| pair_key(x, y) == pair_key(&a, &b)));
        }
    }

    #[test]
    fn tmc_schedule_draw_matching_contracts_odd_blossom() {
        // Two odd cycles linked by a bridge require blossom contraction for
        // this candidate order to find all three pairs.
        let edges = [(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 5), (5, 3)];
        let pairs = maximum_pairs(6, |a, b| {
            edges
                .iter()
                .any(|&(x, y)| (a == x && b == y) || (a == y && b == x))
        });
        assert_eq!(pairs.len(), 3);
    }

    #[test]
    fn tmc_schedule_draw_unavoidable_rematches_and_byes_still_cover_field() {
        let rows = rows(3);
        let played = vec![
            ("g00".into(), "g01".into()),
            ("g00".into(), "g02".into()),
            ("g01".into(), "g02".into()),
        ];
        let draw = swiss_pairs(&rows, &played, 4);
        assert_field(&draw, &ids(3));
        assert_eq!(draw.last(), Some(&("g02".into(), None)));
        let mut rows = rows;
        rows[2]["byes"] = json!(1);
        assert_ne!(swiss_pairs(&rows, &played, 4).last().unwrap().0, "g02");
    }

    #[test]
    fn tmc_schedule_draw_two_way_head_to_head_precedes_kills_only_for_two() {
        let group = groups(&ids(4));
        let mut rows = rows(4);
        rows[0] = json!({"id":"g00","diem":6,"hs":20,"ha":20,"order":0,"luot":3});
        rows[1] = json!({"id":"g01","diem":6,"hs":1,"ha":1,"order":1,"luot":3});
        let results = vec![json!({"a":"g00","b":"g01","winner":"g01"})];
        assert_eq!(qualifiers(&group, &rows, &results), ["g01", "g00"]);
        rows[2] = json!({"id":"g02","diem":6,"hs":30,"ha":30,"order":2,"luot":3});
        assert_eq!(qualifiers(&group, &rows, &results), ["g02", "g00"]);
    }

    #[test]
    fn tmc_schedule_draw_best_runner_uses_normalized_group_rates() {
        let groups = groups(&ids(9));
        let mut rows = rows(9);
        for (id, points, rounds) in [
            (0, 9, 3),
            (1, 3, 3),
            (3, 6, 2),
            (4, 4, 2),
            (6, 9, 3),
            (7, 5, 3),
        ] {
            rows[id]["diem"] = json!(points);
            rows[id]["luot"] = json!(rounds);
        }
        assert_eq!(
            qualifiers(&groups, &rows, &[]),
            ["g00", "g03", "g06", "g04"]
        );
    }

    #[test]
    fn tmc_schedule_draw_group_ui_keeps_rows_and_head_to_head_ranks() {
        let rows = vec![
            json!({"id":"red","ten":"Red guild","diem":3,"ha":20,"biHa":0,"luot":2}),
            json!({"id":"blue","ten":"Blue guild","diem":3,"ha":1,"biHa":0,"luot":2}),
            json!({"id":"green","diem":0,"ha":0,"biHa":0,"luot":2}),
        ];
        let results = vec![json!({"a":"red","b":"blue","winner":"b"})];
        let order = group_standings(
            &["red".into(), "blue".into(), "green".into()],
            &rows,
            &results,
        );
        assert_eq!(
            order
                .iter()
                .map(|r| r["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["blue", "red", "green"]
        );
        assert_eq!(order[0]["ten"], "Blue guild");
        assert_eq!(order[0]["hang"], 1);
        assert_eq!(order[0]["hs"].as_f64(), Some(1.0));
        assert!(rows[1].get("hang").is_none());
    }

    #[test]
    fn tmc_schedule_draw_group_bracket_avoids_same_group_and_double_byes() {
        for n in 8..=64 {
            let seeds = ids(n);
            let group = groups(&seeds);
            let draw = bracket_pairs(&seeds, &group);
            assert_field(&draw, &seeds);
            assert_eq!(draw.len(), n.next_power_of_two() / 2);
            for (a, b) in draw {
                if let Some(b) = b {
                    assert!(!group.iter().any(|g| g.contains(&a) && g.contains(&b)));
                }
            }
        }
    }

    #[test]
    fn tmc_schedule_draw_deduplicates_excludes_and_bounds_bracket() {
        let mut rows = rows(5);
        rows[4]["loai"] = json!(true);
        rows.push(rows[0].clone());
        assert_field(&swiss_pairs(&rows, &[], 0), &ids(4));
        let mut seeds = ids(70);
        seeds.push(seeds[0].clone());
        assert_field(&bracket_pairs(&seeds, &[]), &ids(64));
        assert!(bracket_pairs(&[], &[]).is_empty());
        assert_eq!(
            bracket_pairs(&["only".into()], &[]),
            [("only".into(), None)]
        );
        assert_eq!(
            bracket_pairs(&["final-a".into(), "final-b".into()], &[]),
            [("final-a".into(), Some("final-b".into()))]
        );
    }

    #[test]
    fn tmc_schedule_draw_matching_agrees_with_exact_small_graph_search() {
        fn exact(left: &[usize], edges: &BTreeSet<(usize, usize)>) -> usize {
            let Some((&first, rest)) = left.split_first() else {
                return 0;
            };
            let mut best = exact(rest, edges);
            for (i, &other) in rest.iter().enumerate() {
                if edges.contains(&(first.min(other), first.max(other))) {
                    let remaining: Vec<_> = rest
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| *j != i)
                        .map(|(_, &v)| v)
                        .collect();
                    best = best.max(1 + exact(&remaining, edges));
                }
            }
            best
        }
        let mut seed = 0x9841_5a71_u64;
        for n in 1..=9 {
            for _ in 0..64 {
                let mut edges = BTreeSet::new();
                for a in 0..n {
                    for b in a + 1..n {
                        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        if seed >> 61 != 0 {
                            edges.insert((a, b));
                        }
                    }
                }
                let pairs = maximum_pairs(n, |a, b| edges.contains(&(a, b)));
                assert_eq!(pairs.len(), exact(&(0..n).collect::<Vec<_>>(), &edges));
            }
        }
    }
}
