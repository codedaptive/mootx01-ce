// GeniusLocusKit+recordSensitivityGrantDenied.swift
//
// One sensitivity-unlock audit writer. The shared append helper and the
// audit-entry rules are in GeniusLocusKit+appendSensitivityAuditEntry.swift.

import Foundation
import LocusKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Record that a sensitivity-unlock grant request was DENIED (a failed
    /// `UnlockAuthority` evaluation — wrong password, cancelled biometric
    /// prompt, etc.). There is no persisted grant to correlate, so
    /// `grantID` is a fresh id minted for the denial event itself, purely
    /// so the entry has a stable, unique identity. `afterValue` remains null.
    /// Missing durable storage throws `underlyingEstateFailure`; an exhausted
    /// stamp generator throws `counterExhausted`; durable
    /// append failures also propagate to the caller.
    public func recordSensitivityGrantDenied(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        now: Date
    ) async throws {
        _ = try estate(for: handle)
        try await appendSensitivityAuditEntry(
            verb: .sensitivityGrantDenied,
            rowID: UUID(),
            fieldPath: tier.auditToken,
            before: .null,
            after: .null,
            handle: handle,
            now: now
        )
    }
}
