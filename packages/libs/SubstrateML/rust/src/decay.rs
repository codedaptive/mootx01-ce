// decay.rs
//
// Exponential matrix decay per cookbook § 8.13 / § 6.8.
//
// Every matrix in the substrate's matrix tier (F, C, O, T,
// ActionOutcomes, calibration, w_ranking) carries a half-life
// τ that determines how quickly past evidence loses weight.
// The decay step replaces each cell `m_ij` with:
//
//   m_ij(t + Δt) = m_ij(t) * exp(-Δt * ln(2) / τ)
//
// for elapsed time Δt since the last decay step. Decay runs as
// part of the dreaming daemon (§ 15), typically every 24h on a
// background queue.
//
// Per-matrix half-lives (cookbook § 6.8 table):
//
//   F matrix         (field-presence):      τ =  90 days
//   C matrix         (correlation):         τ = 180 days
//   O matrix         (co-activation):       τ =  60 days
//   T matrix         (temporal causality):  τ =  30 days
//   ActionOutcomes:                         τ = 365 days
//   calibration:                            τ = 730 days  (slow)
//   w_ranking:                              τ =  90 days
//
// CONSTITUTIONAL: decay is monotonic non-increasing. It cannot
// add new evidence; it can only forget. The substrate adds new
// evidence ONLY through verb operations (cookbook § 10).

mod apply;
mod decay_and_add;
mod decay_factor;
mod decaying_matrix;
mod decaying_matrix_impl;

pub use apply::apply;
pub use decay_and_add::decay_and_add;
pub use decay_factor::decay_factor;
pub use decaying_matrix::DecayingMatrix;

// Recommended half-lives (cookbook § 6.8 table)
//
// These constants are illustrative; the actual half-lives live
// in the manifest under `decay_half_lives.<matrix_name>`. The daily decay pass
// that applies them is dreaming-daemon Rule 12 (cookbook § 15.1).

pub mod half_lives {
    const DAY: f64 = 86_400.0;

    pub const FIELD_PRESENCE_SECONDS:     f64 =  90.0 * DAY;
    pub const CORRELATION_SECONDS:        f64 = 180.0 * DAY;
    pub const CO_ACTIVATION_SECONDS:      f64 =  60.0 * DAY;
    pub const TEMPORAL_CAUSALITY_SECONDS: f64 =  30.0 * DAY;
    pub const ACTION_OUTCOMES_SECONDS:    f64 = 365.0 * DAY;
    pub const CALIBRATION_SECONDS:        f64 = 730.0 * DAY;
    pub const W_RANKING_SECONDS:          f64 =  90.0 * DAY;
}

// Properties
//
//   monotonic non-increasing: |m_ij(t+Δt)| ≤ |m_ij(t)| for Δt > 0.
//   half-life:                m_ij decays to half its value after
//                             exactly τ seconds.
//   commutes with addition:   decay(m + n) = decay(m) + decay(n)
//                             where decay is applied with same Δt.
//   idempotent at Δt=0:       apply(m, t) where t == last_decay_time
//                             leaves m unchanged.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decay_halves_at_one_half_life() {
        let mut m = DecayingMatrix::new(1, 1, 100.0, 0);
        m.set(0, 0, 1.0);
        apply(&mut m, 100, "", 0.0);
        // After exactly one half-life, value should be 0.5.
        assert!((m.get(0, 0) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn decay_is_noop_when_no_time_elapsed() {
        let mut m = DecayingMatrix::new(1, 1, 100.0, 50);
        m.set(0, 0, 0.7);
        apply(&mut m, 50, "", 0.0);
        assert_eq!(m.get(0, 0), 0.7);
    }

    #[test]
    fn decay_does_not_go_backward() {
        let mut m = DecayingMatrix::new(1, 1, 100.0, 100);
        m.set(0, 0, 0.7);
        apply(&mut m, 50, "", 0.0);  // earlier than last_decay_time
        assert_eq!(m.get(0, 0), 0.7);
        assert_eq!(m.last_decay_time_seconds, 100);
    }

    #[test]
    fn decay_quarters_at_two_half_lives() {
        let mut m = DecayingMatrix::new(1, 1, 100.0, 0);
        m.set(0, 0, 1.0);
        apply(&mut m, 200, "", 0.0);
        assert!((m.get(0, 0) - 0.25).abs() < 1e-12);
    }

    #[test]
    fn decay_and_add_round_trip() {
        let mut m = DecayingMatrix::new(1, 1, 100.0, 0);
        m.set(0, 0, 1.0);
        decay_and_add(&mut m, 100, 0, 0, 0.5);
        // After one half-life: 1.0 → 0.5, then +0.5 → 1.0.
        assert!((m.get(0, 0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn decay_factor_for_zero_elapsed_is_one() {
        let f = decay_factor(0.0, 100.0);
        assert_eq!(f, 1.0);
    }

    #[test]
    fn decay_factor_at_one_half_life_is_half() {
        let f = decay_factor(100.0, 100.0);
        assert!((f - 0.5).abs() < 1e-12);
    }
}
