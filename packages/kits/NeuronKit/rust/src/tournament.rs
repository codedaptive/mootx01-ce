//! Bradley-Terry batch maximum-likelihood ranker.
//!
//! The tests in this module pin the rankings and strengths of the dominance
//! ladder fixture to a documented tolerance (1e-6 on the log-strength scale).
//!
//! This is the BATCH MLE form — distinct from the cookbook § 8.12
//! online-gradient `bradley_terry_update`. It shares the BT sigmoid
//! model and nothing else.
//!
//! DETERMINISM: no clock, no randomness, no unordered iteration. The
//! competitor set is a `BTreeSet` (lexicographically ordered); every
//! loop walks the resulting `Vec` by index. Tally accumulation is
//! commutative, so the result is invariant to `outcomes` order.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod bradley_terry;
mod pairwise_outcome;
mod pairwise_outcome_impl;
mod bradley_terry_score;
mod tournament_error;
mod is_strongly_connected;
mod reachable_count;

pub use bradley_terry::bradley_terry;
pub use pairwise_outcome::PairwiseOutcome;
pub use bradley_terry_score::BradleyTerryScore;
pub use tournament_error::TournamentError;

#[cfg(test)]
mod tests {
    use super::*;

    /// Strongly-connected transitive dominance ladder: A>B ×3, B>C ×3, A>C ×3, C>A ×1.
    fn dominance_ladder() -> Vec<PairwiseOutcome> {
        vec![
            PairwiseOutcome::new("A", "B", 3),
            PairwiseOutcome::new("B", "C", 3),
            PairwiseOutcome::new("A", "C", 3),
            PairwiseOutcome::new("C", "A", 1),
        ]
    }

    /// Conformance anchor: expected fit for the dominance ladder, to 1e-6.
    /// A strength=1.2240355728942105, lo=-0.9407234625180512,
    ///        hi=3.388794608306472; B strength≈0 (1.03e-9),
    ///        lo=-1.9095211749834127, hi=1.909521177047359;
    ///        C strength=-1.2240355739261835, lo=-3.388794610513182,
    ///        hi=0.940723462660815.
    #[test]
    fn conformance_matches_swift_port_to_tolerance() {
        let scores = bradley_terry(&dominance_ladder(), 1_000_000.0).unwrap();
        let tol = 1e-6;
        assert_eq!(
            scores
                .iter()
                .map(|s| s.competitor_id.as_str())
                .collect::<Vec<_>>(),
            vec!["A", "B", "C"]
        );

        assert!((scores[0].strength - 1.2240355728942105).abs() < tol);
        assert!((scores[0].confidence_low - (-0.9407234625180512)).abs() < tol);
        assert!((scores[0].confidence_high - 3.388794608306472).abs() < tol);

        assert!(scores[1].strength.abs() < tol); // B ≈ 0
        assert!((scores[1].confidence_low - (-1.9095211749834127)).abs() < tol);
        assert!((scores[1].confidence_high - 1.909521177047359).abs() < tol);

        assert!((scores[2].strength - (-1.2240355739261835)).abs() < tol);
        assert!((scores[2].confidence_low - (-3.388794610513182)).abs() < tol);
        assert!((scores[2].confidence_high - 0.940723462660815).abs() < tol);
    }

    #[test]
    fn same_inputs_produce_identical_scores() {
        assert_eq!(
            bradley_terry(&dominance_ladder(), 1_000_000.0).unwrap(),
            bradley_terry(&dominance_ladder(), 1_000_000.0).unwrap()
        );
    }

    #[test]
    fn ranking_is_invariant_to_input_order() {
        let mut reversed = dominance_ladder();
        reversed.reverse();
        assert_eq!(
            bradley_terry(&dominance_ladder(), 1_000_000.0).unwrap(),
            bradley_terry(&reversed, 1_000_000.0).unwrap()
        );
    }

    #[test]
    fn transitive_dominance_ranks_a_over_b_over_c() {
        let scores = bradley_terry(&dominance_ladder(), 1_000_000.0).unwrap();
        assert!(scores[0].strength > scores[1].strength);
        assert!(scores[1].strength > scores[2].strength);
        assert_eq!(scores[0].competitor_id, "A");
    }

    #[test]
    fn every_score_has_finite_ci_bracketing_strength() {
        for s in bradley_terry(&dominance_ladder(), 1_000_000.0).unwrap() {
            assert!(
                s.strength.is_finite()
                    && s.confidence_low.is_finite()
                    && s.confidence_high.is_finite()
            );
            assert!(s.confidence_low <= s.strength && s.strength <= s.confidence_high);
        }
    }

    #[test]
    fn symmetric_outcomes_produce_equal_strengths() {
        let symmetric = vec![
            PairwiseOutcome::single("A", "B"),
            PairwiseOutcome::single("B", "A"),
            PairwiseOutcome::single("B", "C"),
            PairwiseOutcome::single("C", "B"),
            PairwiseOutcome::single("A", "C"),
            PairwiseOutcome::single("C", "A"),
        ];
        for s in bradley_terry(&symmetric, 1_000_000.0).unwrap() {
            assert!(s.strength.abs() < 1e-9);
            assert!(s.confidence_low < 0.0 && s.confidence_high > 0.0);
        }
    }

    #[test]
    fn count_aggregation_equals_repeated_singles() {
        let aggregated = vec![
            PairwiseOutcome::new("A", "B", 5),
            PairwiseOutcome::new("B", "A", 2),
        ];
        let mut expanded = Vec::new();
        for _ in 0..5 {
            expanded.push(PairwiseOutcome::single("A", "B"));
        }
        for _ in 0..2 {
            expanded.push(PairwiseOutcome::single("B", "A"));
        }
        assert_eq!(
            bradley_terry(&aggregated, 1_000_000.0).unwrap(),
            bradley_terry(&expanded, 1_000_000.0).unwrap()
        );
    }

    #[test]
    fn self_pairing_errors() {
        let bad = vec![PairwiseOutcome::single("A", "A")];
        assert_eq!(
            bradley_terry(&bad, 1_000_000.0),
            Err(TournamentError::SelfPairing("A".to_string()))
        );
    }

    #[test]
    fn empty_input_returns_empty() {
        assert_eq!(bradley_terry(&[], 1_000_000.0).unwrap(), Vec::new());
    }

    #[test]
    fn disconnected_components_error() {
        let islands = vec![
            PairwiseOutcome::single("A", "B"),
            PairwiseOutcome::single("B", "A"),
            PairwiseOutcome::single("C", "D"),
            PairwiseOutcome::single("D", "C"),
        ];
        assert_eq!(
            bradley_terry(&islands, 1_000_000.0),
            Err(TournamentError::DisconnectedComparisonGraph)
        );
    }

    #[test]
    fn pure_transitive_is_not_finite() {
        let pure = vec![
            PairwiseOutcome::single("A", "B"),
            PairwiseOutcome::single("B", "C"),
            PairwiseOutcome::single("A", "C"),
        ];
        assert_eq!(
            bradley_terry(&pure, 1_000_000.0),
            Err(TournamentError::DisconnectedComparisonGraph)
        );
    }
}
