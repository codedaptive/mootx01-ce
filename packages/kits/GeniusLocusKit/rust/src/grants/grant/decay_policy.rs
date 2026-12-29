// decay_policy.rs — DecayPolicy, the mode-4 time-aging custody parameters, its
// signing token and the effective-level computation.

use substrate_ml::decay::decay_factor;

use super::signing_format::{format_f64_payload, reference_date_seconds};

/// Parameters of the mode-4 time-aging custody policy.
///
/// The effective content level at instant `now` (Unix epoch seconds) is
/// `max(floor, round(base_level * 0.5^(elapsed / half_life_seconds)))`
/// where `elapsed = max(0, now - started_at)`. The half-life form matches the
/// matrix-calibration decay (math treatise §8). The fraction is computed in
/// `f64` and rounded to an integer, so identical fixtures give identical
/// discrete values. `floor` is the residual capability that never ages away; a
/// grant whose effective level reaches 0 (only when `floor == 0`) is treated as
/// fully decayed and refused on the recall path.
#[derive(Debug, Clone, PartialEq)]
pub struct DecayPolicy {
    /// Half-life of the capability in whole seconds. Every `half_life_seconds`
    /// of elapsed time halves the surviving (above-floor) content level. A
    /// non-positive value is clamped to 1 by `effective_level` so the formula
    /// never divides by zero.
    pub half_life_seconds: i64,
    /// The instant decay is measured from, in Unix epoch seconds.
    /// Persisted explicitly so the decay clock is independent of `issued_at`;
    /// a legacy row with no decay columns uses `started_at = issued_at`.
    pub started_at: f64,
    /// The minimum content level the grant decays toward. `0` means the grant
    /// can decay to no access (and is refused once it reaches the floor); a
    /// positive value is a permanent residual capability.
    pub floor: i64,
}

impl DecayPolicy {
    /// Default half-life for a legacy mode-4 row with no persisted decay
    /// fields: 30 days in seconds. Matches the matrix-calibration decay default
    /// (`half_life_days = 30.0`).
    pub const DEFAULT_HALF_LIFE_SECONDS: i64 = 30 * 24 * 60 * 60;

    /// Deterministic token fragment for the signing payload. The start instant
    /// is rendered as Apple reference-date seconds, like every instant in the
    /// signing token (R-22).
    pub fn signing_token(&self) -> String {
        format!(
            "halfLife:{}|start:{}|floor:{}",
            self.half_life_seconds, format_f64_payload(reference_date_seconds(self.started_at)), self.floor
        )
    }

    /// The effective content level of a `base_level` capability at `now`.
    ///
    /// Deterministic in `now`: `elapsed` is clamped to non-negative so a `now`
    /// before `started_at` yields the undecayed `base_level`, and a non-positive
    /// `half_life_seconds` is clamped to 1. The surviving level is
    /// `base_level * 0.5^(elapsed/half_life)`, with the factor from
    /// `substrate_ml::decay::decay_factor` (the half-life formula shared by every
    /// decaying surface), rounded to the nearest integer with ties away from zero
    /// (`f64::round`), then floored.
    pub fn effective_level(&self, base_level: i64, now: f64) -> i64 {
        let elapsed = (now - self.started_at).max(0.0);
        let half_life = self.half_life_seconds.max(1) as f64;
        let surviving = base_level as f64 * decay_factor(elapsed, half_life);
        let rounded = surviving.round() as i64;
        rounded.max(self.floor)
    }
}
