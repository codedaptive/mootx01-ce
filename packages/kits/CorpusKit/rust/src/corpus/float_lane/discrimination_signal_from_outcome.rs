use super::super::*;

/// Compute a `FloatDiscriminationSignal` from a `FloatLaneOutcome`.
///
/// Returns `Some` only for `Hits` with at least one result. The `relative_spread`
/// `(max_sim − min_sim) / max(max_sim, 0.001)` is computed from the first and last
/// elements of the already-sorted similarity list — O(1), zero extra I/O.
///
/// This function is `pub(crate)` so both `Corpus` and `CorpusContentEngine` use
/// it without duplicating the measurement logic.
pub(crate) fn discrimination_signal_from_outcome(
    outcome: &FloatLaneOutcome,
) -> Option<FloatDiscriminationSignal> {
    if let FloatLaneOutcome::Hits(hits) = outcome {
        if hits.is_empty() {
            return None;
        }
        // `hits` is sorted nearest-first (highest cosine first).
        let max_sim = hits[0].1;
        let min_sim = hits[hits.len() - 1].1;
        let spread = if max_sim > 0.001 {
            (max_sim - min_sim) / max_sim
        } else {
            0.0
        };
        Some(FloatDiscriminationSignal {
            relative_spread: spread.max(0.0),
            hit_count: hits.len(),
        })
    } else {
        None
    }
}
