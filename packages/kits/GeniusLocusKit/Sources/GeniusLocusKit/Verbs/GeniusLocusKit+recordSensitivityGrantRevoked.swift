// GeniusLocusKit+recordSensitivityGrantRevoked.swift
//
// One sensitivity-unlock audit writer. The shared append helper and the
// audit-entry rules are in GeniusLocusKit+appendSensitivityAuditEntry.swift.

import Foundation
import LocusKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Record a manual revocation (`mootx01 lock`) of a live grant.
    /// `grantID` should be the SAME id passed to the
    /// `recordSensitivityGrantIssued` call this revokes, so the two
    /// entries correlate by `rowID` — mirrors `revokeGrant`'s treatment of
    /// federation grants exactly. Missing durable storage throws
    /// `underlyingEstateFailure`; an exhausted stamp generator throws
    /// `counterExhausted`; durable append failures also propagate.
    public func recordSensitivityGrantRevoked(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        grantID: UUID,
        now: Date
    ) async throws {
        _ = try estate(for: handle)
        try await appendSensitivityAuditEntry(
            verb: .sensitivityGrantRevoked,
            rowID: grantID,
            fieldPath: tier.auditToken,
            before: .integer(1),
            after: .null,
            handle: handle,
            now: now
        )
    }
}
