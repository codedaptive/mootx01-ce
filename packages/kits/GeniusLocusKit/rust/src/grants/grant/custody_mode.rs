// custody_mode.rs — CustodyMode, the four custody modes, with their signing and
// column tokens.

use super::{DecayPolicy, DriftRate};

/// The four custody modes (Appendix B). Modes 1 and 2 are production; mode 3
/// is experimental gated behind `experimental_ip_clearance_confirmed`; mode 4
/// is the time-aging decay policy.
///
/// Mode 4 — time-aging decay (`TimeAging`). Appendix B's mode 4 modelled
/// physical SRAM decay (TARDIS technique, USENIX 2012): a grant's capability
/// attenuates over time the way data in an unpowered SRAM cell decays. SRAM
/// hardware is not available on the shipped surfaces, so the policy is a
/// deterministic software model with the same semantics: the grant's effective
/// content level decays as a half-life function of elapsed time since
/// `started_at`, floored at `floor`. The attenuation is computed against an
/// injected `now` (no wall-clock read), so it is reproducible.
///
/// The legacy `"physicalDecay"` token decodes into this variant.
#[derive(Debug, Clone, PartialEq)]
pub enum CustodyMode {
    /// Mode 1: scope key held in vault, never leaves custody.
    Mediated,
    /// Mode 2: scope key derived once and handed to the recipient.
    HandedOver,
    /// Mode 3: decay-derived via Lagrange threshold over GF(p).
    /// Experimental (ENC-02); gated by `experimental_ip_clearance_confirmed`.
    DecayDerived {
        threshold: usize,
        total_shares: usize,
        drift_rate: DriftRate,
        experimental_ip_clearance_confirmed: bool,
    },
    /// Mode 4: time-aging decay. The grant's effective content level
    /// attenuates as a half-life function of elapsed time, floored at the
    /// policy floor. Decay is deterministic in injected `now`.
    TimeAging(DecayPolicy),
}

impl CustodyMode {
    /// Signing token: identity, grantee, scope, and all custody parameters the
    /// signature must cover. For `TimeAging` the decay-policy fields ride in the
    /// token so a tampered half-life, start instant, or floor breaks signature
    /// verification.
    pub fn signing_token(&self) -> String {
        match self {
            CustodyMode::Mediated => "mediated".to_string(),
            CustodyMode::HandedOver => "handedOver".to_string(),
            CustodyMode::DecayDerived { .. } => "decayDerived".to_string(),
            CustodyMode::TimeAging(policy) => format!("timeAging|{}", policy.signing_token()),
        }
    }

    /// The bare `custody_mode` column discriminant — the persisted token without
    /// associated values. Mode 3's parameters (GRT-01 non-persistence) and mode
    /// 4's decay policy (the `decay_*` columns) live outside the token, so the
    /// column stores only the discriminant.
    pub fn column_token(&self) -> &'static str {
        match self {
            CustodyMode::Mediated => "mediated",
            CustodyMode::HandedOver => "handedOver",
            CustodyMode::DecayDerived { .. } => "decayDerived",
            CustodyMode::TimeAging(_) => "timeAging",
        }
    }
}
