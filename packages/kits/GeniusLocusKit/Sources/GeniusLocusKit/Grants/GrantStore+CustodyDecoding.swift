import Foundation

extension GrantStore {
    /// Reconstruct the custody mode from its persisted discriminant.
    ///
    /// Every mode's discriminant is persisted in `custody_mode`. Mode 3
    /// (decay-derived) issues only once IP clearance is confirmed.
    ///
    /// Mode 3 (decay-derived) is no-vault BY DESIGN (Appendix B.3 no-vault
    /// posture): the issuer derives the scope key, returns it to the caller,
    /// and retains NOTHING — the caller holds the K-of-N shares. The issuer
    /// therefore does NOT persist the threshold/totalShares/driftRate; there
    /// is no issuer-side custody record to round-trip. Mode 3 decodes with
    /// placeholder associated values because the authoritative copy lives
    /// with the caller. Custody metadata the federation/encryption track
    /// needs to retain (e.g. a share-policy descriptor) has a migration-free
    /// home in the `ext` forward-compat slot rather than new typed columns.
    ///
    /// `experimentalIPClearanceConfirmed` decodes as `true` because a
    /// persisted mode-3 grant was, by construction, issued with clearance.
    /// Security note: this flag is reconstructed, not authentic caller
    /// intent. Do NOT treat the flag on a decoded grant as an authorization
    /// decision — the IP-clearance gate must only ever key off a
    /// caller-supplied `GrantOptions`, never a decoded `Grant`.
    ///
    /// Mode 4 (`timeAging`) round-trips its decay policy through the dedicated
    /// `decay_half_life`, `decay_started_at`, and `decay_floor` columns. The
    /// legacy `"physicalDecay"` discriminant token is an alias for the same
    /// mode-4 slot and decodes into `timeAging`, so a legacy row is decoded,
    /// never refused.
    ///
    /// Documented defaults for a mode-4 row with NULL decay columns (a legacy
    /// `physicalDecay` row): the decay clock starts
    /// at the grant's `issuedAt`, the half-life is `DecayPolicy.defaultHalfLifeSeconds`
    /// (a 30-day half-life, matching the matrix-calibration default), and the
    /// floor is `0`. These reproduce the spec intent — capability attenuates
    /// from the issue instant — without fabricating an authorization-widening
    /// value.
    static func custodyMode(
        from token: String,
        halfLife: Int?,
        startedAt: Date?,
        floor: Int?,
        issuedAt: Date?
    ) throws -> CustodyMode {
        switch token {
        case "mediated":   return .mediated
        case "handedOver": return .handedOver
        case "decayDerived":
            return .decayDerived(
                threshold: 0, totalShares: 0, driftRatePerDay: .slow,
                experimentalIPClearanceConfirmed: true
            )
        case "timeAging", "physicalDecay":
            // `physicalDecay` is the legacy mode-4 token; it aliases `timeAging`.
            // Missing columns fall back to documented defaults so a legacy row
            // decodes cleanly rather than faulting.
            let policy = DecayPolicy(
                halfLifeSeconds: halfLife ?? DecayPolicy.defaultHalfLifeSeconds,
                startedAt: startedAt ?? issuedAt ?? Date(timeIntervalSinceReferenceDate: 0),
                floor: floor ?? 0
            )
            return .timeAging(policy)
        default:           throw GrantStoreError.corruptRow("unrecognized custody_mode '\(token)'")
        }
    }

    static func reSharePermission(from token: String) throws -> ReSharePermission {
        switch token {
        case "none":      return .none
        case "withAudit": return .withAudit
        case "free":      return .free
        default:          throw GrantStoreError.corruptRow("unrecognized reshare '\(token)'")
        }
    }
}
