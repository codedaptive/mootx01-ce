// order: orders rows by event time or chain position.

use std::collections::{HashMap, HashSet};

use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;

use super::{ComposedRow, SequenceKey};

/// `rows` with each id kept once, at its first occurrence (ids compare
/// case-insensitively).
fn distinct(rows: &[ComposedRow]) -> Vec<ComposedRow> {
    let mut seen = HashSet::new();
    rows.iter().filter(|r| seen.insert(r.id.to_lowercase())).cloned().collect()
}

/// Order rows by `key`. The rows are a set: a repeated id is kept once, at
/// its first occurrence.
///
/// - `EventTime`: oldest first, or newest first when `newest_first`; ties by
///   id ascending in both directions.
/// - `ChainPosition { kind }`: a `kind` tunnel among the rows puts its
///   target before its source. Chains start at heads, the rows no in-set
///   `kind` tunnel names as a source, taken in event-time order (ties by id);
///   from each head the walk is depth first, a row's successors in event-time
///   order, a row already placed skipped. Rows on no chain are heads with no
///   successors, so they fall in by event time. Rows left unplaced (only rows
///   on a cycle) start further walks in event-time order. `newest_first`
///   reverses the result. Tunnels of other kinds, self-loops and tunnels with
///   an end outside the rows are ignored.
pub fn order(rows: &[ComposedRow], key: SequenceKey, tunnels: &[Tunnel], newest_first: bool) -> Vec<ComposedRow> {
    let mut rows = distinct(rows);
    match key {
        SequenceKey::EventTime {} => {
            rows.sort_by(|a, b| {
                let by_time = if newest_first { b.event_time.cmp(&a.event_time) } else { a.event_time.cmp(&b.event_time) };
                by_time.then_with(|| a.id.as_bytes().cmp(b.id.as_bytes()))
            });
            rows
        }
        SequenceKey::ChainPosition { kind } => {
            let mut chained = chain_order(&rows, kind, tunnels);
            if newest_first {
                chained.reverse();
            }
            chained
        }
    }
}

/// The chain-position order of distinct `rows` (see `order`).
fn chain_order(rows: &[ComposedRow], kind: TunnelKind, tunnels: &[Tunnel]) -> Vec<ComposedRow> {
    let mut by_time: Vec<usize> = (0..rows.len()).collect();
    by_time.sort_by(|&a, &b| {
        rows[a].event_time.cmp(&rows[b].event_time).then_with(|| rows[a].id.as_bytes().cmp(rows[b].id.as_bytes()))
    });
    let mut rank = vec![0usize; rows.len()];
    for (position, &index) in by_time.iter().enumerate() {
        rank[index] = position;
    }
    let index_by_id: HashMap<String, usize> =
        rows.iter().enumerate().map(|(i, r)| (r.id.to_lowercase(), i)).collect();

    let mut successors: Vec<Vec<usize>> = vec![Vec::new(); rows.len()];
    let mut has_predecessor = vec![false; rows.len()];
    for tunnel in tunnels.iter().filter(|t| t.kind == kind) {
        let source = tunnel.source_drawer_id.as_ref().and_then(|id| index_by_id.get(&id.to_lowercase()));
        let target = tunnel.target_drawer_id.as_ref().and_then(|id| index_by_id.get(&id.to_lowercase()));
        let (Some(&s), Some(&t)) = (source, target) else { continue };
        if s == t {
            continue;
        }
        successors[t].push(s);
        has_predecessor[s] = true;
    }
    for list in successors.iter_mut() {
        list.sort_by_key(|&i| rank[i]);
        list.dedup();
    }

    let mut placed = vec![false; rows.len()];
    let mut out: Vec<ComposedRow> = Vec::with_capacity(rows.len());
    // Depth first with an explicit stack: successors are pushed in reverse
    // event-time order so the earliest is popped first; a row is placed when
    // popped, and a row popped twice (two paths reach it) is placed once.
    let walk = |start: usize, placed: &mut Vec<bool>, out: &mut Vec<ComposedRow>| {
        let mut stack = vec![start];
        while let Some(index) = stack.pop() {
            if placed[index] {
                continue;
            }
            placed[index] = true;
            out.push(rows[index].clone());
            for &next in successors[index].iter().rev() {
                if !placed[next] {
                    stack.push(next);
                }
            }
        }
    };
    for &index in &by_time {
        if !has_predecessor[index] && !placed[index] {
            walk(index, &mut placed, &mut out);
        }
    }
    for &index in &by_time {
        if !placed[index] {
            walk(index, &mut placed, &mut out);
        }
    }
    out
}
