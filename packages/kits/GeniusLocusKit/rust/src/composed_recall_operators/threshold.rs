// threshold: applies membership filters to scored units, never reordering them.

use std::collections::HashSet;

use super::first_id::first_id;
use super::{ComposedRecallError, ComposedUnit, ScoreSignal, UnitThreshold};

/// The `signal` column of every unit, or a refusal naming the signal when any
/// unit lacks it.
fn column(units: &[ComposedUnit], signal: ScoreSignal) -> Result<Vec<f64>, ComposedRecallError> {
    units
        .iter()
        .map(|u| u.scores.get(signal.name()).copied().ok_or(ComposedRecallError::AbsentColumn { signal }))
        .collect()
}

/// The threshold tie order: first member id ascending, then position.
fn tie_order(units: &[ComposedUnit], a: usize, b: usize) -> std::cmp::Ordering {
    first_id(&units[a]).as_bytes().cmp(first_id(&units[b]).as_bytes()).then_with(|| a.cmp(&b))
}

/// The units at the positions `keep` names, in their original order.
fn keep_positions(units: Vec<ComposedUnit>, keep: &HashSet<usize>) -> Vec<ComposedUnit> {
    units.into_iter().enumerate().filter(|(i, _)| keep.contains(i)).map(|(_, u)| u).collect()
}

/// Apply `ops` in order, each keeping a subset of the units the previous op
/// kept; the order of the units never changes.
///
/// Errors: `AbsentColumn` when a score op names a column some unit does not
/// carry; `TimeWindowWithoutAsOf` for a `TimeWindow` op with no `as_of`.
pub fn threshold(
    units: &[ComposedUnit],
    ops: &[UnitThreshold],
    as_of: Option<i64>,
) -> Result<Vec<ComposedUnit>, ComposedRecallError> {
    let mut kept: Vec<ComposedUnit> = units.to_vec();
    for op in ops {
        match *op {
            UnitThreshold::Floor { signal, value } => {
                let scores = column(&kept, signal)?;
                let keep: HashSet<usize> = (0..kept.len()).filter(|&i| scores[i] >= value).collect();
                kept = keep_positions(kept, &keep);
            }
            UnitThreshold::TopN { signal, n } => {
                let scores = column(&kept, signal)?;
                let mut ranked: Vec<usize> = (0..kept.len()).collect();
                ranked.sort_by(|&a, &b| {
                    scores[b].partial_cmp(&scores[a]).unwrap_or(std::cmp::Ordering::Equal).then_with(|| tie_order(&kept, a, b))
                });
                let keep: HashSet<usize> = ranked.into_iter().take(n.max(0) as usize).collect();
                kept = keep_positions(kept, &keep);
            }
            UnitThreshold::TopBand { signal, fraction } => {
                let scores = column(&kept, signal)?;
                let Some(best) = scores.iter().copied().reduce(f64::max) else { continue };
                let keep: HashSet<usize> = (0..kept.len()).filter(|&i| scores[i] >= fraction * best).collect();
                kept = keep_positions(kept, &keep);
            }
            UnitThreshold::TimeWindow { seconds } => {
                let as_of = as_of.ok_or(ComposedRecallError::TimeWindowWithoutAsOf)?;
                kept.retain(|u| {
                    let age = as_of - u.last_time;
                    age >= 0 && age <= seconds
                });
            }
            UnitThreshold::LastUnits { k } => {
                let mut ranked: Vec<usize> = (0..kept.len()).collect();
                ranked.sort_by(|&a, &b| kept[b].last_time.cmp(&kept[a].last_time).then_with(|| tie_order(&kept, a, b)));
                let keep: HashSet<usize> = ranked.into_iter().take(k.max(0) as usize).collect();
                kept = keep_positions(kept, &keep);
            }
        }
    }
    Ok(kept)
}
