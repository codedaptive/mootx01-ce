//! `EstateCoordinator::dense_consensus_boost`: N-way per-signal dense consensus fold, DENSE-STEERED
//! by `dense:<model_id>` lane weights.

use super::*;

impl EstateCoordinator {
    /// N-way per-signal dense consensus fold, DENSE-STEERED by `dense:<model_id>`
    /// lane weights.
    ///
    /// Each per-signal dense list is an INDEPENDENT RRF voter tagged by its
    /// `model_id`. For list `L` the steering weight is
    /// `w = shape.weight("dense:<model_id>")` (1.0 when `shape` is None or the key
    /// is absent). Each list's reciprocal-rank term is scaled by `w`:
    ///   - `w == 1.0` — neutral. The term is `1/(k+rank+1)`; when EVERY held signal
    ///     is 1.0 (the None-shape default and any all-ones shape) `total_rrf`,
    ///     `best_term`, and the aggregate cosine match the unweighted code BYTE-FOR-
    ///     BYTE — the back-compat contract. A single signal at 1.0 has
    ///     `total_rrf == best_term` → boost 0, so N=1 stays byte-identical.
    ///   - `w == 0`   — EXCLUDE / leave-one-out. The list is SKIPPED: no term, and
    ///     its cosine is withheld from the aggregate `dense` column.
    ///   - `w < 0`    — SUPPRESS. The weighted term is NEGATIVE → it SUBTRACTS rank
    ///     mass from `total_rrf` (a drawer this signal ranks high is demoted). A
    ///     suppressed signal does NOT raise the aggregate cosine (only `w>0`
    ///     forwarding signals do).
    ///
    /// The boost is `total_rrf − best_term` (clamped at 0), where `best_term` is the
    /// single largest WEIGHTED per-signal term — generalising the pre-steer formula
    /// to signed weights. Returns `(boost_by_id, cosine_by_id)`; `cosine_by_id` is
    /// the MAX normalized cosine across FORWARDING signals (the aggregate `dense`
    /// column).
    pub(crate) fn dense_consensus_boost(
        per_signal_lists: &[(String, Vec<(String, f32)>)],
        k: f32,
        shape: &Option<RecallShape>,
    ) -> (HashMap<String, f32>, HashMap<String, f32>) {
        // Per-id: total reciprocal-rank mass across signals, the single largest
        // weighted per-signal term, and the max cosine across forwarding signals.
        let mut total_rrf: HashMap<String, f32> = HashMap::new();
        let mut best_term: HashMap<String, f32> = HashMap::new();
        let mut cosine_by_id: HashMap<String, f32> = HashMap::new();
        for (model_id, list) in per_signal_lists {
            let w = shape
                .as_ref()
                .map(|s| s.weight(&format!("dense:{model_id}")))
                .unwrap_or(1.0);
            if w == 0.0 { continue; } // exclusion: this dense signal votes for nothing
            for (rank, (id, cosine)) in list.iter().enumerate() {
                let term = w * (1.0 / (k + rank as f32 + 1.0));
                *total_rrf.entry(id.clone()).or_insert(0.0) += term;
                let b = best_term.entry(id.clone()).or_insert(f32::NEG_INFINITY);
                if term > *b { *b = term; }
                // Only forwarding signals (w > 0) contribute their cosine to the
                // aggregate column (the weighted-combination contract).
                if w > 0.0 {
                    let c = cosine_by_id.entry(id.clone()).or_insert(0.0);
                    if *cosine > *c { *c = *cosine; }
                }
            }
        }
        let mut boost: HashMap<String, f32> = HashMap::with_capacity(total_rrf.len());
        for (id, mass) in total_rrf {
            let best = best_term.get(&id).copied().unwrap_or(0.0);
            // Extra-voter mass beyond the single best rank. 0 for a single voter.
            boost.insert(id, (mass - best).max(0.0));
        }
        (boost, cosine_by_id)
    }
}
