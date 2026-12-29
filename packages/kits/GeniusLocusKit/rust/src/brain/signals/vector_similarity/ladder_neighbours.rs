// brain/signals/vector_similarity/ladder_neighbours.rs — the per-probe
// neighbour list cut only on distance boundaries.

/// Ladder cut: a per-probe neighbour list whose truncation NEVER lands inside a
/// distance tie group, so the pair set is identical across estate provisionings
/// even when candidates carry byte-identical vectors (a distance+vec_hash tie
/// falls to the per-run random UUID — per-run stable, not cross-run stable;
/// REPLAY_DRIFT_RCA).
///
/// Rungs, with `units` = the caller's neighbour budget:
///   1. Fetch units×3; cut at the FIRST distance boundary at or after
///      `units` (keep everything above the cut).
///   2. No boundary there → fetch units×6; look again.
///   3. Still none → cut at the LAST distance boundary INSIDE `units`
///      (the longest determinate prefix, shorter than the budget).
///   4. No boundary anywhere (one giant tie group) → return NOTHING and
///      flag non-unique; the caller surfaces the count. Zero pairs beats
///      a run-dependent subset.
/// A pool the store exhausts (fewer rows than requested) is complete —
/// nothing was cut, so it is returned whole. Every rung is deterministic
/// because the underlying order is (distance, vec_hash, key) and cuts
/// land only on distance boundaries.
pub(super) fn ladder_neighbours<E>(
    units: usize,
    mut fetch: impl FnMut(usize) -> Result<Vec<synapsekit::VectorMatch>, E>,
) -> (Vec<synapsekit::VectorMatch>, bool) {
    for factor in [3usize, 6] {
        let limit = units * factor;
        let matches = match fetch(limit) {
            Ok(m) => m,
            Err(_) => return (Vec::new(), false),
        };
        // Exhausted pool: the store returned everything it has — the result
        // is complete, no cut happened, nothing to disambiguate.
        if matches.len() < limit {
            return (matches, false);
        }
        // First distance boundary at or after `units`.
        for i in units..matches.len() {
            if matches[i].distance != matches[i - 1].distance {
                return (matches[..i].to_vec(), false);
            }
        }
        if factor == 6 {
            // Rung 3: the longest determinate prefix INSIDE `units`.
            for i in (1..units).rev() {
                if matches[i].distance != matches[i - 1].distance {
                    return (matches[..i].to_vec(), false);
                }
            }
            // Rung 4: one giant tie group — non-unique neighbourhood.
            return (Vec::new(), true);
        }
    }
    unreachable!("the factor loop always returns on factor == 6")
}
