// split: splits rows into units by a split rule.

use std::collections::HashSet;

use locus_kit::tunnel::Tunnel;

use super::{ComposedRow, ComposedUnit, SplitRule};

/// Split rows into units by `rule`. Rows must arrive oldest first (the order
/// `order(.., newest_first: false)` returns); each unit keeps its rows in
/// that order.
///
/// - `Whole`: one unit.
/// - `TimeGap { seconds }`: a new unit when a row's event time is more than
///   `seconds` after the previous row's.
/// - `ChainBreak { kind }`: a new unit when no `kind` tunnel, in either
///   direction, has the row and the previous row as its two ends.
/// - `RoomChange`: a new unit when the row's wing or room differs from the
///   previous row's (a room name is unique within its wing).
///
/// No rows, no units.
pub fn split(rows: &[ComposedRow], rule: SplitRule, tunnels: &[Tunnel]) -> Vec<ComposedUnit> {
    let Some(first) = rows.first() else { return Vec::new() };
    let mut joined: HashSet<(String, String)> = HashSet::new();
    if let SplitRule::ChainBreak { kind } = rule {
        for tunnel in tunnels.iter().filter(|t| t.kind == kind) {
            let (Some(s), Some(t)) = (&tunnel.source_drawer_id, &tunnel.target_drawer_id) else { continue };
            joined.insert((s.to_lowercase(), t.to_lowercase()));
            joined.insert((t.to_lowercase(), s.to_lowercase()));
        }
    }
    let mut groups: Vec<Vec<ComposedRow>> = vec![vec![first.clone()]];
    for pair in rows.windows(2) {
        let (previous, row) = (&pair[0], &pair[1]);
        let breaks = match rule {
            SplitRule::Whole {} => false,
            SplitRule::TimeGap { seconds } => row.event_time - previous.event_time > seconds,
            SplitRule::ChainBreak { .. } => !joined.contains(&(previous.id.to_lowercase(), row.id.to_lowercase())),
            SplitRule::RoomChange {} => row.wing != previous.wing || row.room != previous.room,
        };
        if breaks {
            groups.push(vec![row.clone()]);
        } else {
            groups.last_mut().expect("groups starts non-empty").push(row.clone());
        }
    }
    groups.into_iter().map(ComposedUnit::new).collect()
}
