// pick: picks from units arriving newest first.

use super::{ComposedUnit, PickMode};

/// Pick from units arriving newest first.
///
/// - `Latest`: the first units with no `replaced_by`, up to `limit`.
/// - `Trace`: every unit reversed to oldest first, then the first `limit`.
/// - `Change`: the latest unit (the first with no `replaced_by`) and the unit
///   it replaced: the lowest-index unit whose `replaced_by` is the latest's
///   index, else the next older unit; the two in arrival order, then the
///   first `limit`. No living unit, nothing.
///
/// `limit == 0` picks nothing.
pub fn pick(units: &[ComposedUnit], mode: PickMode, limit: usize) -> Vec<ComposedUnit> {
    if limit == 0 {
        return Vec::new();
    }
    match mode {
        PickMode::Latest => units.iter().filter(|u| u.replaced_by.is_none()).take(limit).cloned().collect(),
        PickMode::Trace => units.iter().rev().take(limit).cloned().collect(),
        PickMode::Change => {
            let Some(latest) = units.iter().position(|u| u.replaced_by.is_none()) else { return Vec::new() };
            let mut picked = vec![latest];
            if let Some(replaced) = (0..units.len()).find(|&i| i != latest && units[i].replaced_by == Some(latest)) {
                picked.push(replaced);
            } else if latest + 1 < units.len() {
                picked.push(latest + 1);
            }
            picked.sort_unstable();
            picked.into_iter().take(limit).map(|i| units[i].clone()).collect()
        }
    }
}
