// bradley_terry.rs
//
// Bradley-Terry online preference learning per cookbook § 8.12.
//
// The Bradley-Terry model assigns each item a "strength" parameter
// w_i such that the probability that item i beats item j in a
// pairwise comparison is:
//
//   P(i beats j) = w_i / (w_i + w_j)
//
// The substrate uses BT to score ranking-relevant candidates over
// the long tail of RecallTrace feedback. Every time a CognitionKit
// primitive surfaces a candidate set and the user/agent selects
// one, the "used" candidate beats every "ignored" candidate in
// that decision instance. BT consumes those preferences online
// and produces a vector w_ranking[i] that weights how heavily the
// substrate trusts row i for future similar queries.
//
// CONSTITUTIONAL: w_ranking is a learned ranking signal, NOT a
// truth signal. It does not change which rows exist or what their
// fields say; it changes the ORDER in which candidates surface.
// Decay (cookbook § 6.8) prevents w_ranking from becoming
// dominated by ancient preferences.

mod bradley_terry_estimator;
mod bradley_terry_estimator_impl;
mod default_for_bradley_terry_estimator;
mod preference_observation;
mod preference_observation_impl;
mod sigmoid;

pub use bradley_terry_estimator::BradleyTerryEstimator;
pub use preference_observation::PreferenceObservation;

// RowId comes from substrate-types.
pub use substrate_types::RowId;

// Coupling to RecallTrace (cookbook § 11.18 + § 18.2)
//
// Every CognitionKit primitive emits a RecallTrace at completion
// with:
//
//   trace.query           — the query that produced the candidates
//   trace.candidates      — ordered list surfaced to user/agent
//   trace.used_row_id     — what they actually selected (None if abandoned)
//   trace.timestamp       — HLC at the time of decision
//
// The GeniusLocusKit end-of-day tournament (`brain::end_of_day_tournament`)
// feeds the day's observations to `observe_batch`. Each strength is stored
// in `recall_ratings`. Future recalls multiply candidate similarity by
// `strength(row_id)` to produce ranked output.
//
// Traces where used_row_id is None produce NO preference
// observation (no signal). Traces where the user explicitly
// clicked "none of these match" produce a negative observation
// for ALL candidates (all lose to a notional "absent" item with
// theta = 0). The dreaming daemon handles the "absent" case
// before calling observe().

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winner_strength_increases() {
        let mut est = BradleyTerryEstimator::default();
        let s0 = est.strength(RowId(1));
        est.observe(&PreferenceObservation::new(RowId(1), vec![RowId(2), RowId(3)]));
        let s1 = est.strength(RowId(1));
        assert!(s1 > s0);
    }

    #[test]
    fn loser_strength_decreases() {
        let mut est = BradleyTerryEstimator::default();
        let s0 = est.strength(RowId(2));
        est.observe(&PreferenceObservation::new(RowId(1), vec![RowId(2)]));
        let s1 = est.strength(RowId(2));
        assert!(s1 < s0);
    }

    #[test]
    fn repeated_wins_converge() {
        let mut est = BradleyTerryEstimator::new(0.05, 0.0);
        for _ in 0..1000 {
            est.observe(&PreferenceObservation::new(RowId(1), vec![RowId(2)]));
        }
        let p = est.probability_beats(RowId(1), RowId(2));
        // With zero regularization and 1000 wins, P should be
        // close to 1.0.
        assert!(p > 0.9, "expected P(1 beats 2) > 0.9, got {p}");
    }

    #[test]
    fn unobserved_row_is_neutral() {
        let est = BradleyTerryEstimator::default();
        let s = est.strength(RowId(42));
        assert!((s - 1.0).abs() < 1e-9);
    }
}
