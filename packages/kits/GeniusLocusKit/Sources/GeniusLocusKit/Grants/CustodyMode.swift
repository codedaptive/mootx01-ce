import Foundation

/// The four custody modes (Appendix B). Mode 3 is gated behind
/// `experimentalIPClearanceConfirmed`; mode 4 is the time-aging decay policy.
///
/// Mode 4 — time-aging decay (`timeAging`). A deterministic software model of
/// the Appendix B physical SRAM-decay policy (the TARDIS technique, USENIX
/// 2012), since SRAM decay hardware is not available: the grant's effective
/// content level halves as a function of the elapsed time since
/// `DecayPolicy.startedAt`, floored at `DecayPolicy.floor`. The attenuation is computed
/// against an injected `now` (no wall-clock read), so it is reproducible.
/// See `DecayPolicy.effectiveLevel(baseLevel:now:)` for the policy.
///
/// The legacy `"physicalDecay"` discriminant token decodes into this mode;
/// a row with no `decay_*` columns receives the defaults documented in
/// `GrantStore`.
public enum CustodyMode: Sendable, Codable, Equatable {
    /// Mode 1: the scope key never leaves custody; every read is a live
    /// request; clawback is cryptographic.
    case mediated
    /// Mode 2: the scope key is derived once and handed to the
    /// recipient; offline access in window; clawback is best-effort.
    case handedOver
    /// Mode 3: decay-derived (Lagrange threshold over GF(p); "Shamir" is
    /// the same math, a naming synonym). Experimental, gated behind
    /// `experimentalIPClearanceConfirmed`.
    case decayDerived(threshold: Int, totalShares: Int,
                      driftRatePerDay: DriftRate,
                      experimentalIPClearanceConfirmed: Bool)
    /// Mode 4: time-aging decay. The grant's effective content level
    /// attenuates as a half-life function of elapsed time, floored at
    /// `floor`. Decay is deterministic in injected `now`. See
    /// `DecayPolicy` for the field semantics.
    case timeAging(DecayPolicy)

    /// The signing token: identity, grantee, scope, and all custody
    /// parameters the signature must cover. For `timeAging` the decay policy
    /// fields ride in the token so a tampered half-life, start instant, or
    /// floor breaks signature verification.
    var signingToken: String {
        switch self {
        case .mediated:     return "mediated"
        case .handedOver:   return "handedOver"
        case .decayDerived: return "decayDerived"
        case .timeAging(let policy): return "timeAging|\(policy.signingToken)"
        }
    }

    /// The bare `custody_mode` column discriminant — the persisted token
    /// without associated values. Mode 3's parameters are not persisted
    /// (no-vault posture); mode 4's live in the `decay_*` columns.
    var columnToken: String {
        switch self {
        case .mediated:     return "mediated"
        case .handedOver:   return "handedOver"
        case .decayDerived: return "decayDerived"
        case .timeAging:    return "timeAging"
        }
    }
}
