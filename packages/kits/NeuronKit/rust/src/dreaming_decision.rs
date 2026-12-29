//! The deterministic DECISION CORE of the dreaming daemon's tick
//! (steps 3-6; NEURONKIT_SPEC § 12.5).
//!
//! The dreaming daemon owns the seam I/O (recall traces, co-occurrence
//! observations, existing tunnels), dreamed-tunnel writes, proposals, the diary write,
//! and the across-cycle state. This module owns only the DECISIONS: the InfoNCE
//! contrastive score (step 3), the EWC++ consolidation blend (step 4),
//! duplicate suppression against existing tunnels + already-proposed keys
//! (step 5), and the confidence-AND-attempts gate (step 6).
//!
//! The seam I/O is estate-bound (Bucket B). The decision math is pure and
//! conformance-gated.
//!
//! ```text
//! contrastive(evidence, reward, baseline):
//!   mean = sum(reward[t] for t in evidence) / |evidence|
//!   pos  = exp(mean / temperature)     ; temperature = 0.2
//!   neg  = exp(baseline / temperature)
//!   conf = pos / (pos + neg)           ; 0 if evidence is empty
//!
//! ewc++ per key:  effective = max(raw, consolidated[key] * 0.9)
//! gate:           emit iff effective >= minConfidence AND attempts >= minAttempts
//! ```
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod temperature;
mod ewc_retention;
mod observation;
mod emitted_candidate;
mod outcome;
mod candidate_key;
mod contrastive_confidence;
mod decide;

pub use temperature::TEMPERATURE;
pub use ewc_retention::EWC_RETENTION;
pub use observation::Observation;
pub use emitted_candidate::EmittedCandidate;
pub use outcome::Outcome;
pub use candidate_key::candidate_key;
pub use contrastive_confidence::contrastive_confidence;
pub use decide::decide;

#[cfg(test)]
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod tests {
    use super::*;

    fn rewards(pairs: &[(&str, f32)]) -> BTreeMap<String, f32> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    fn obs(a: &str, b: &str, attempts: i64, evidence: &[&str]) -> Observation {
        Observation {
            endpoint_a: a.to_string(),
            endpoint_b: b.to_string(),
            attempts,
            evidence_targets: evidence.iter().map(|s| s.to_string()).collect(),
        }
    }

    // DD-1: candidate_key is order-independent (a<->b == b<->a).
    #[test]
    fn dd1_candidate_key_is_order_independent() {
        assert_eq!(candidate_key("a", "b"), "a|b");
        assert_eq!(candidate_key("b", "a"), "a|b");
        assert_eq!(candidate_key("a", "b"), candidate_key("b", "a"));
    }

    // DD-2: used evidence (reward 1) scores high (>= 0.7); fully-used scores ~= 0.88.
    #[test]
    fn dd2_used_evidence_scores_high() {
        let c = contrastive_confidence(
            &["r1".into(), "r2".into()],
            &rewards(&[("r1", 1.0), ("r2", 1.0)]),
            0.6,
        );
        assert!(c >= 0.7, "used evidence should clear the 0.7 gate, got {c}");
        assert!((c - 0.8808).abs() < 1e-3, "expected ~0.8808, got {c}");
    }

    // DD-3: unused evidence (reward 0) collapses toward 0 (< 0.1).
    #[test]
    fn dd3_unused_evidence_collapses() {
        let c = contrastive_confidence(
            &["r1".into(), "r2".into()],
            &rewards(&[("r1", 0.0), ("r2", 0.0)]),
            0.6,
        );
        assert!(c < 0.1, "unused evidence should collapse, got {c}");
    }

    // DD-4: no evidence -> guarded 0.
    #[test]
    fn dd4_empty_evidence_is_zero() {
        let c = contrastive_confidence(&[], &rewards(&[]), 0.6);
        assert_eq!(c, 0.0);
    }

    // DD-5: EWC++ keeps a prior strong association above the gate when the
    // fresh score collapses.
    #[test]
    fn dd5_ewc_preserves_prior_association() {
        // Cycle 1: strong evidence consolidates a high confidence.
        let c1 = decide(
            &[obs("a", "b", 9, &["r1", "r2"])],
            &rewards(&[("r1", 1.0), ("r2", 1.0)]),
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeMap::new(),
            0.7,
            5,
            0.6,
        );
        let key = candidate_key("a", "b");
        let first = c1.scores[&key];
        assert!(first >= 0.7);
        assert_eq!(c1.emitted.len(), 1);

        // Cycle 2: same candidate, only-unused evidence. Fresh raw
        // collapses, but effective = max(raw, retained*0.9) stays >= 0.7.
        let c2 = decide(
            &[obs("a", "b", 9, &["r1", "r2"])],
            &rewards(&[("r1", 0.0), ("r2", 0.0)]),
            &BTreeSet::new(),
            // Cycle 1 already proposed it; B-4 idempotency suppresses the
            // re-proposal but the consolidated score is still preserved.
            &c1.emitted.iter().map(|e| e.key.clone()).collect(),
            &c1.updated_consolidated,
            0.7,
            5,
            0.6,
        );
        let second = c2.scores[&key];
        let fresh_raw = contrastive_confidence(
            &["r1".into(), "r2".into()],
            &rewards(&[("r1", 0.0), ("r2", 0.0)]),
            0.6,
        );
        assert!(fresh_raw < 0.1);
        assert!(second >= 0.7, "prior preserved by EWC++, got {second}");
        assert!(second > fresh_raw);
        assert_eq!(
            c2.suppressed_duplicates, 1,
            "already-proposed key suppressed"
        );
        assert_eq!(c2.emitted.len(), 0);
    }

    // DD-6: a candidate duplicating an existing drawer-to-drawer tunnel is
    // suppressed, not emitted.
    #[test]
    fn dd6_existing_tunnel_suppresses_candidate() {
        let mut tunnels = BTreeSet::new();
        tunnels.insert(candidate_key("a", "b"));
        let out = decide(
            &[obs("a", "b", 9, &["r1", "r2"])],
            &rewards(&[("r1", 1.0), ("r2", 1.0)]),
            &tunnels,
            &BTreeSet::new(),
            &BTreeMap::new(),
            0.7,
            5,
            0.6,
        );
        assert_eq!(out.emitted.len(), 0);
        assert_eq!(out.suppressed_duplicates, 1);
    }

    // DD-7: the gate is confidence AND attempts — a high-confidence
    // candidate below min_attempts does not emit (it counts below-threshold).
    #[test]
    fn dd7_gate_requires_both_confidence_and_attempts() {
        let out = decide(
            &[obs("a", "b", 3, &["r1", "r2"])], // attempts 3 < minAttempts 5
            &rewards(&[("r1", 1.0), ("r2", 1.0)]),
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeMap::new(),
            0.7,
            5,
            0.6,
        );
        assert_eq!(out.emitted.len(), 0);
        assert_eq!(out.below_threshold, 1);
        // The score is still recorded and consolidated even when gated out.
        assert!(out.scores[&candidate_key("a", "b")] >= 0.7);
    }

    // DD-8: a within-batch duplicate pair (A<->B then B<->A) is proposed
    // exactly once; the second collapses to suppression.
    #[test]
    fn dd8_within_batch_duplicate_emitted_once() {
        let out = decide(
            &[
                obs("a", "b", 9, &["r1", "r2"]),
                obs("b", "a", 9, &["r1", "r2"]),
            ],
            &rewards(&[("r1", 1.0), ("r2", 1.0)]),
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeMap::new(),
            0.7,
            5,
            0.6,
        );
        assert_eq!(out.emitted.len(), 1, "the symmetric pair emits once");
        assert_eq!(out.suppressed_duplicates, 1);
    }
}
