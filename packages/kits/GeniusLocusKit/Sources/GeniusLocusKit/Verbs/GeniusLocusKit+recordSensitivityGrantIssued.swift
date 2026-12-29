// GeniusLocusKit+recordSensitivityGrantIssued.swift
//
// One sensitivity-unlock audit writer. The shared append helper and the
// audit-entry rules are in GeniusLocusKit+appendSensitivityAuditEntry.swift.

import Foundation
import LocusKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Record that a sensitivity-unlock grant was approved and is now
    /// live. `grantID` is a fresh identifier the caller mints per grant
    /// (distinct from any drawer id — there is no natural "row" for a
    /// grant event, so a synthetic id fills the `rowID` slot, exactly as
    /// `issueGrant` does for federation grants). `expiresAt` is stored in
    /// `afterValue` as epoch-milliseconds so an expiry boundary is
    /// derivable from the log alone.
    ///
    /// - Parameters:
    ///   - handle: the estate the grant applies to. Must be open in this kit.
    ///   - tier: `.restricted` or `.secret` — any other case is a caller
    ///     error but is still recorded verbatim (this method does not
    ///     validate the tier; callers are expected to pass
    ///     one of the two).
    ///   - grantID: a fresh, caller-minted identifier for this specific
    ///     grant instance — reused in a later `recordSensitivityGrantRevoked`
    ///     call for the SAME grant so the two entries correlate by `rowID`.
    ///   - expiresAt: the grant's computed expiry instant.
    ///   - now: issue instant: deterministic, supplied by the caller.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle;
    ///   `GeniusLocusKitError.underlyingEstateFailure` with reason
    ///   "no durable storage for the sensitivity audit row" if storage is missing.
    ///   `GeniusLocusKitError.counterExhausted` when the estate's audit-stamp
    ///   generator is exhausted (nothing appended).
    ///   A durable append failure also propagates to the caller.
    public func recordSensitivityGrantIssued(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        grantID: UUID,
        expiresAt: Date,
        now: Date
    ) async throws {
        _ = try estate(for: handle)
        try await appendSensitivityAuditEntry(
            verb: .sensitivityGrantIssued,
            rowID: grantID,
            fieldPath: tier.auditToken,
            before: .null,
            after: .integer(EpochMillis.from(expiresAt)),
            handle: handle,
            now: now
        )
    }
}
