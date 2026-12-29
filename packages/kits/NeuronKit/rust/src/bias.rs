//! Preference lenses (SPEC § 7.3, Lens 4). `representation_bias` is the
//! DISTRIBUTIONAL half — a signed share difference, honest about being exactly
//! that. `learned_preference` is the LEARNED half — a Bradley-Terry utility
//! fitted from curation choices via the anchor reduction. Computation is pure
//! over its inputs (I-18); optional fitter telemetry uses the caller's timestamp.
//! `learned_preference` surfaces the gated `bradley_terry` fitter; it owns no
//! fitting math (I-17), only the anchor construction and baseline re-centring.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod preference_baseline;
mod max_preference_rooms;
mod category_bias;
mod preference_strength;
mod shares;
mod representation_bias;
mod learned_preference;

pub use preference_baseline::PREFERENCE_BASELINE;
pub use max_preference_rooms::MAX_PREFERENCE_ROOMS;
pub use category_bias::CategoryBias;
pub use preference_strength::PreferenceStrength;
pub use representation_bias::representation_bias;
pub use learned_preference::learned_preference;

#[cfg(test)]
use crate::tournament::TournamentError;

#[cfg(test)]
mod tests {
    // Tests assert SPEC § 7.3's claims about the preference lenses:
    // representation_bias is a signed share difference; learned_preference fits
    // a BT utility via the anchor reduction (one-sided rooms still fit, sparse
    // signal shrinks to neutral), is deterministic, total on empty input, and
    // throws SelfPairing only on the baseline sentinel name (§ 6).
    use super::*;

    fn masses(xs: &[(&str, f64)]) -> Vec<(String, f64)> {
        xs.iter().map(|(l, m)| (l.to_string(), *m)).collect()
    }
    fn records(xs: &[(&str, i64, i64)]) -> Vec<(String, i64, i64)> {
        xs.iter().map(|(l, e, d)| (l.to_string(), *e, *d)).collect()
    }

    #[test]
    fn bias_is_signed_share_difference() {
        let estate = masses(&[("work", 10.0)]);
        let reference = masses(&[("work", 5.0), ("play", 5.0)]);
        let bias = representation_bias(&estate, &reference);
        let work = bias.iter().find(|b| b.label == "work").unwrap();
        let play = bias.iter().find(|b| b.label == "play").unwrap();
        assert!((work.bias - 0.5).abs() < 1e-9);
        assert!((play.bias + 0.5).abs() < 1e-9, "avoided category negative");
        assert!((work.estate_share - 1.0).abs() < 1e-9);
        assert!(play.estate_share.abs() < 1e-9);
    }

    #[test]
    fn bias_sorted_descending_ties_by_label() {
        let estate = masses(&[("a", 1.0), ("b", 1.0), ("hot", 8.0)]);
        let reference = masses(&[("a", 1.0), ("b", 1.0), ("hot", 1.0)]);
        let bias = representation_bias(&estate, &reference);
        assert_eq!(bias[0].label, "hot");
        for pair in bias.windows(2) {
            assert!(pair[0].bias >= pair[1].bias);
        }
        let ai = bias.iter().position(|b| b.label == "a").unwrap();
        let bi = bias.iter().position(|b| b.label == "b").unwrap();
        assert!(ai < bi, "ties ascending label");
    }

    #[test]
    fn bias_total_over_edge_inputs() {
        assert!(representation_bias(&[], &[]).is_empty());
    }

    #[test]
    fn endorsed_rooms_outrank_dismissed() {
        let r = records(&[("loved", 8, 1), ("mixed", 3, 3), ("disliked", 1, 8)]);
        let prefs = learned_preference(&r, 1_000_000.0).unwrap();
        let loved = prefs.iter().find(|p| p.label == "loved").unwrap();
        let mixed = prefs.iter().find(|p| p.label == "mixed").unwrap();
        let disliked = prefs.iter().find(|p| p.label == "disliked").unwrap();
        assert!(loved.strength > 0.0);
        assert!(disliked.strength < 0.0);
        assert!(mixed.strength.abs() < loved.strength);
        assert_eq!(prefs[0].label, "loved");
        assert_eq!((loved.endorsements, loved.dismissals), (8, 1));
    }

    #[test]
    fn one_sided_rooms_still_fit() {
        let r = records(&[("alwaysKept", 5, 0), ("alwaysTossed", 0, 5)]);
        let prefs = learned_preference(&r, 1_000_000.0).unwrap();
        assert_eq!(prefs.len(), 2);
        let kept = prefs
            .iter()
            .find(|p| p.label == "alwaysKept")
            .unwrap()
            .strength;
        let tossed = prefs
            .iter()
            .find(|p| p.label == "alwaysTossed")
            .unwrap()
            .strength;
        assert!(kept > tossed);
    }

    #[test]
    fn sparse_signal_shrinks_to_neutral() {
        let r = records(&[("barelyTouched", 1, 1), ("stronglyLoved", 20, 0)]);
        let prefs = learned_preference(&r, 1_000_000.0).unwrap();
        let barely = prefs.iter().find(|p| p.label == "barelyTouched").unwrap();
        assert!(
            barely.strength.abs() < 0.5,
            "near neutral with little signal"
        );
    }

    #[test]
    fn deterministic() {
        let r = records(&[("x", 4, 2), ("y", 2, 4)]);
        assert_eq!(learned_preference(&r, 1_000_000.0), learned_preference(&r, 1_000_000.0));
    }

    #[test]
    fn empty_input_empty_output() {
        assert!(learned_preference(&[], 1_000_000.0).unwrap().is_empty());
    }

    #[test]
    fn baseline_sentinel_name_errors() {
        let r = records(&[(PREFERENCE_BASELINE, 3, 1)]);
        assert_eq!(
            learned_preference(&r, 1_000_000.0),
            Err(TournamentError::SelfPairing(
                PREFERENCE_BASELINE.to_string()
            ))
        );
    }

    // Overflow guard: negative endorsements / dismissals must not
    // produce a non-positive PairwiseOutcome count, which would defeat the
    // neutral prior and could drive BT scores to NaN/Inf.
    // max(0, x) + 1 keeps count ≥ 1 even for corrupted records.
    #[test]
    fn negative_counts_clamped_to_zero_before_adding_prior() {
        // Without the guard: endorsements + 1 = -5 + 1 = -4 (non-positive,
        // no tally weight); dismissals + 1 = -10 + 1 = -9 (same). The
        // corrupted room would have zero effective observations and could
        // produce NaN/Inf strength.
        let r = records(&[("corrupted", -5, -10), ("normal", 3, 1)]);
        let prefs = learned_preference(&r, 1_000_000.0).expect("should not error with negative counts");
        assert_eq!(prefs.len(), 2, "both rooms must appear in result");
        for p in &prefs {
            assert!(
                p.strength.is_finite(),
                "strength must be finite even with negative counts (label: {})",
                p.label
            );
            assert!(
                !p.strength.is_nan(),
                "strength must not be NaN for corrupted negative counts (label: {})",
                p.label
            );
        }
        // Raw counts are preserved in PreferenceStrength as-is (clamping is
        // internal to tally construction only).
        let corrupted = prefs.iter().find(|p| p.label == "corrupted").unwrap();
        assert_eq!(corrupted.endorsements, -5, "raw endorsement count preserved");
        assert_eq!(corrupted.dismissals, -10, "raw dismissal count preserved");
    }
}

#[cfg(test)]
mod dos_guard_tests {
    use super::*;

    #[test]
    fn learned_preference_rejects_over_cap_record_set() {
        // MAX_PREFERENCE_ROOMS + 1 distinct rooms must be refused before the
        // dense O(n²) fitter allocates — the DoS guard.
        let records: Vec<(String, i64, i64)> = (0..=MAX_PREFERENCE_ROOMS)
            .map(|i| (format!("room-{i}"), 1, 0))
            .collect();
        match learned_preference(&records, 1_000_000.0) {
            Err(TournamentError::TooManyCompetitors(n)) => {
                assert_eq!(n, MAX_PREFERENCE_ROOMS + 1);
            }
            other => panic!("expected TooManyCompetitors, got {other:?}"),
        }
    }

    #[test]
    fn learned_preference_accepts_at_cap() {
        // Exactly MAX_PREFERENCE_ROOMS must still fit.
        let records: Vec<(String, i64, i64)> = (0..MAX_PREFERENCE_ROOMS)
            .map(|i| (format!("room-{i}"), 1, 0))
            .collect();
        assert!(learned_preference(&records, 1_000_000.0).is_ok());
    }
}
