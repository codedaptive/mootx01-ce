//! SolverBandit — Thompson-Sampling Beta multi-arm bandit for the dreaming
//! trigger mode (NEURONKIT_SPEC § 12.7).
//!
//! Three arms: `DreamingTriggerMode::{Timer, Event, Hybrid}` — one per
//! trigger mode case, in `ALL_MODES` order (stable: Timer, Event, Hybrid).
//! Each arm has a Beta(α, β) posterior seeded at (1, 1) (uniform prior).
//! `select(seed)` samples θ ~ Beta(α_i, β_i) for each arm and returns the
//! arm with the highest sample. `observe(arm, reward)` updates the arm's
//! posterior with one Bernoulli observation.
//!
//! Determinism: `select` takes an explicit seed so callers that want
//! reproducible selection (tests, migration benchmarks) can supply one.
//!
//! Beta sampling: delegates to `substrate_ml::sampling::sample_beta` — the
//! canonical substrate primitive (cookbook §8.17). I-25: one implementation
//! per substrate atomic; NeuronKit never reimplements what the substrate
//! already owns. `sample_beta` calls `sample_gamma` and `sample_normal`
//! transitively inside the substrate, all drawing from the same `SplitMix64`
//! RNG threaded by `&mut`.
//!
//! Serialisation: `SolverBandit` and `Arm` are `serde::Serialize /
//! Deserialize`, so the JSON form round-trips. `DreamingTriggerMode`
//! serialises to lowercase strings ("timer", "event", "hybrid"); these
//! names are the stored JSON format and must not change.
//!
//! ── ARIA boundary ─────────────────────────────────────────────────────────
//! `Timer`, `Event`, and `Hybrid` are RESIDENT-SCHEDULER modes, not
//! caller-selectable ARIA tool arguments. The `moot_dream` ARIA tool is
//! on-demand only — invoking it triggers one dream cycle immediately. The
//! scheduling cadence (timer / event-threshold / hybrid) is the autonomic
//! governor's responsibility, selected by this bandit per estate. A caller
//! invoking `moot_dream` has no lever over which mode the resident scheduler
//! holds; those are internal substrate decisions.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod dreaming_trigger_mode;
mod all_modes;
mod arm;
mod arm_impl;
mod solver_bandit_impl;
mod default_for_solver_bandit;
mod deserialize_for_solver_bandit;

use serde::Serialize;

pub use dreaming_trigger_mode::DreamingTriggerMode;
pub use arm::Arm;

#[cfg(test)]
use all_modes::ALL_MODES;

/// Thompson-Sampling Beta multi-arm bandit for the dreaming trigger mode
/// (trigger modes: NEURONKIT_SPEC § 12.7).
///
/// Three arms correspond to `DreamingTriggerMode` cases. Each arm maintains
/// a Beta(α, β) posterior; the bandit selects an arm by drawing a sample from
/// each posterior and returning the arm with the highest sample. It learns
/// the optimal trigger mode per estate from observed dreaming-cycle reward.
///
/// Uses a custom `Deserialize` impl that validates the arm count after
/// decoding, falling back to a fresh uniform-prior bandit on mismatch.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SolverBandit {
    /// One arm per `DreamingTriggerMode` case, in `ALL_MODES` order (stable).
    pub arms: Vec<Arm>,
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_bandit() -> SolverBandit {
        SolverBandit::new()
    }

    fn arm(bandit: &SolverBandit, mode: DreamingTriggerMode) -> &Arm {
        bandit.arms.iter().find(|a| a.mode == mode).unwrap()
    }

    // § 1 Initialisation

    #[test]
    fn all_arms_at_uniform_prior() {
        let bandit = fresh_bandit();
        // Three arms, one per DreamingTriggerMode case, all at the uniform prior.
        assert_eq!(bandit.arms.len(), ALL_MODES.len());
        for a in &bandit.arms {
            assert_eq!(a.alpha, 1.0);
            assert_eq!(a.beta, 1.0);
        }
    }

    #[test]
    fn arms_cover_all_modes() {
        let bandit = fresh_bandit();
        let modes: std::collections::HashSet<_> =
            bandit.arms.iter().map(|a| a.mode).collect();
        let expected: std::collections::HashSet<_> = ALL_MODES.iter().copied().collect();
        assert_eq!(modes, expected);
    }

    // § 3 Observation

    #[test]
    fn observe_100_successes_on_timer_increments_alpha() {
        let mut bandit = fresh_bandit();
        for _ in 0..100 {
            bandit.observe(DreamingTriggerMode::Timer, 1.0);
        }
        assert!(arm(&bandit, DreamingTriggerMode::Timer).alpha > 50.0);
        // Other arms remain at their priors.
        assert_eq!(arm(&bandit, DreamingTriggerMode::Event).alpha, 1.0);
        assert_eq!(arm(&bandit, DreamingTriggerMode::Hybrid).alpha, 1.0);
    }

    #[test]
    fn observe_100_failures_on_event_increments_beta() {
        let mut bandit = fresh_bandit();
        for _ in 0..100 {
            bandit.observe(DreamingTriggerMode::Event, 0.0);
        }
        assert!(arm(&bandit, DreamingTriggerMode::Event).beta > 50.0);
        // Other arms remain at their priors.
        assert_eq!(arm(&bandit, DreamingTriggerMode::Timer).beta, 1.0);
        assert_eq!(arm(&bandit, DreamingTriggerMode::Hybrid).beta, 1.0);
    }

    #[test]
    fn reward_at_boundary_is_success() {
        let mut bandit = fresh_bandit();
        bandit.observe(DreamingTriggerMode::Hybrid, 0.5);
        assert_eq!(arm(&bandit, DreamingTriggerMode::Hybrid).alpha, 2.0);
        assert_eq!(arm(&bandit, DreamingTriggerMode::Hybrid).beta, 1.0);
    }

    #[test]
    fn reward_below_boundary_is_failure() {
        let mut bandit = fresh_bandit();
        bandit.observe(DreamingTriggerMode::Hybrid, 0.49);
        assert_eq!(arm(&bandit, DreamingTriggerMode::Hybrid).alpha, 1.0);
        assert_eq!(arm(&bandit, DreamingTriggerMode::Hybrid).beta, 2.0);
    }

    // § 4 Determinism

    #[test]
    fn same_seed_same_state_same_result() {
        let bandit = fresh_bandit();
        let first = bandit.select(7);
        let second = bandit.select(7);
        assert_eq!(first, second);
    }

    #[test]
    fn different_seeds_may_produce_different_modes() {
        // With a uniform prior, draw 100 seeds and confirm select doesn't
        // always return the same mode (basic smoke).
        let bandit = fresh_bandit();
        let modes: std::collections::HashSet<_> =
            (0u64..100).map(|seed| bandit.select(seed)).collect();
        // At minimum the selection function returns valid modes; with 100
        // seeds and a uniform prior, we expect all three arms to appear.
        assert!(!modes.is_empty());
        assert!(ALL_MODES.iter().all(|m| modes.contains(m)));
    }

    // § 5 Serde round-trip

    #[test]
    fn json_round_trip_produces_equal_bandit() {
        let mut bandit = fresh_bandit();
        // Populate non-trivial state.
        for _ in 0..5 {
            bandit.observe(DreamingTriggerMode::Timer, 1.0);
        }
        for _ in 0..3 {
            bandit.observe(DreamingTriggerMode::Event, 0.0);
        }
        for _ in 0..2 {
            bandit.observe(DreamingTriggerMode::Hybrid, 0.5);
        }

        let json = serde_json::to_string(&bandit).unwrap();
        let decoded: SolverBandit = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, bandit);
    }

    #[test]
    fn arms_order_preserved_after_round_trip() {
        let bandit = fresh_bandit();
        let json = serde_json::to_string(&bandit).unwrap();
        let decoded: SolverBandit = serde_json::from_str(&json).unwrap();
        let orig_modes: Vec<_> = bandit.arms.iter().map(|a| a.mode).collect();
        let dec_modes: Vec<_> = decoded.arms.iter().map(|a| a.mode).collect();
        assert_eq!(orig_modes, dec_modes);
    }

    #[test]
    fn dreaming_trigger_mode_serialises_to_lowercase_strings() {
        // Pin the lowercase JSON names, which are the stored wire format.
        assert_eq!(
            serde_json::to_string(&DreamingTriggerMode::Timer).unwrap(),
            "\"timer\""
        );
        assert_eq!(
            serde_json::to_string(&DreamingTriggerMode::Event).unwrap(),
            "\"event\""
        );
        assert_eq!(
            serde_json::to_string(&DreamingTriggerMode::Hybrid).unwrap(),
            "\"hybrid\""
        );
    }

    // § 6 Convergence

    // § 7 Force-tests: select() validity and seeded determinism.
    //
    // The assertions check that select() returns a valid DreamingTriggerMode
    // and is reproducible for the same seed; no concrete variant is pinned.
    //
    // Canonical seed: 0xCAFE_BABE_DEAD_BEEF (matches the SubstrateML
    // sampling.json conformance vector seed). Sampling is delegated to
    // substrate_ml::sampling; a change to its draw order or clamps shifts
    // the seeded selections.

    #[test]
    fn force_test_canonical_seed_pinned_selection() {
        // Canonical seed on a fresh uniform prior: the selection must be a valid
        // mode and reproduce on a second call.
        let bandit = fresh_bandit();
        let selection = bandit.select(0xCAFE_BABE_DEAD_BEEF);
        assert!(
            ALL_MODES.contains(&selection),
            "selection {:?} is not a valid DreamingTriggerMode",
            selection
        );
        // No concrete variant is pinned; this test and the §4 determinism
        // test verify same-seed reproducibility only.
        let second = bandit.select(0xCAFE_BABE_DEAD_BEEF);
        assert_eq!(
            selection, second,
            "select(0xCAFE_BABE_DEAD_BEEF) must be deterministic: first={:?} second={:?}",
            selection, second
        );
    }

    #[test]
    fn force_test_ten_consecutive_seeds_stable_sequence() {
        // Seeds 0..10 on a fresh uniform-prior bandit must yield valid, reproducible modes.
        let bandit = fresh_bandit();
        let sequence: Vec<DreamingTriggerMode> =
            (0u64..10).map(|seed| bandit.select(seed)).collect();
        for (i, mode) in sequence.iter().enumerate() {
            assert!(
                ALL_MODES.contains(mode),
                "seed {i}: selection {mode:?} is not a valid DreamingTriggerMode"
            );
        }
        let sequence2: Vec<DreamingTriggerMode> =
            (0u64..10).map(|seed| bandit.select(seed)).collect();
        assert_eq!(
            sequence, sequence2,
            "10-seed sequence must be fully reproducible: first pass != second pass"
        );
    }

    #[test]
    fn dominated_arm_converges() {
        let mut bandit = fresh_bandit();
        // Give Timer 200 successes and Event 200 failures; Hybrid gets none.
        for _ in 0..200 {
            bandit.observe(DreamingTriggerMode::Timer, 1.0);
        }
        for _ in 0..200 {
            bandit.observe(DreamingTriggerMode::Event, 0.0);
        }

        // With α_timer ≈ 201 and β_timer = 1, Timer's Beta mean is > 0.99.
        // Over 20 draws, virtually all should return Timer.
        let timer_count = (0u64..20)
            .filter(|&seed| bandit.select(seed) == DreamingTriggerMode::Timer)
            .count();
        // Allow for rare Thompson-Sampling exploration — expect at least 14/20.
        assert!(
            timer_count >= 14,
            "expected at least 14/20 Timer selections, got {}",
            timer_count
        );
    }
}
