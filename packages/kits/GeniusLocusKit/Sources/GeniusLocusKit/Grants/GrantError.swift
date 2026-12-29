import Foundation

/// Errors raised by the grant surface.
public enum GrantError: Error, Sendable, Equatable {
    /// The grant was revoked; the scope key is no longer available.
    case grantRevoked(id: UUID)
    /// The grant's lifetime has elapsed.
    case grantExpired(id: UUID)
    /// A mode-3 (decay-derived) grant was issued without
    /// `experimentalIPClearanceConfirmed: true`.
    case experimentalModeNotActivated
    /// No grant with the given id is on record.
    case grantNotFound(id: UUID)
    /// Mode 1: the originating estate is offline so the live key
    /// request cannot be served.
    case scopeKeyUnavailable(id: UUID)
    /// Custody mode 3: the xi shares drifted past threshold K, so the
    /// decay-derived scope key is permanently unrecoverable — no partial
    /// recovery is attempted (Appendix B.7). Distinct from
    /// `UnifiedAuditVerb.keyDecayed`, the audit event.
    case keyDecayed
    /// A mode-3 (decay-derived) grant was issued with degenerate custody
    /// parameters: `threshold` must be > 0, `totalShares` must be ≥
    /// `threshold`, and `totalShares` must not exceed `maxDecayShares`
    /// (255). A zero threshold or a totalShares < threshold would let
    /// LagrangeDecayKey.reconstruct interpolate an empty point set, yielding
    /// DecayFieldElement.zero, a constant anyone can precompute. Rejected
    /// at issue by `GeniusLocusKit.gateCustody`.
    case invalidCustodyParameters
    /// A stored grant's `column` (`scope_json` or `lifetime_json`) holds a
    /// wire form written before estate format 1.17: the synthesized Swift
    /// form, or the Rust form with a numeric `until` deadline, on an estate
    /// whose format stamp is below 1.17 (or absent or unreadable). The
    /// grant is refused, never read in the old form. The 1.16 → 1.17 grant
    /// wire-form hop, which `mootx01 upgrade` runs, converts it. The fix-it
    /// text is `errorDescription`.
    case legacyWireForm(column: String)
    /// The same pre-1.17 wire form as `legacyWireForm`, on an estate already
    /// stamped at format 1.17 or later. The 1.16 → 1.17 hop has run and left
    /// grant `id` as it was (it could not convert it, or an older binary
    /// wrote it afterwards), so rerunning `mootx01 upgrade` does nothing. The
    /// grant stays refused, which fails closed (R-42); the estate owner
    /// re-issues it. The fix-it text, which names the grant, is
    /// `errorDescription`.
    case unconvertedWireForm(id: UUID, column: String)
}
