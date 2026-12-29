// GeniusLocusKit+recordSensitivityGrantDenialsSuppressed.swift
//
// One sensitivity-unlock audit writer. The shared append helper and the
// audit-entry rules are in GeniusLocusKit+appendSensitivityAuditEntry.swift.

import Foundation
import LocusKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Record the start of a window in which denial rows are suppressed.
    /// Uses `sensitivityGrantDenied` with a fresh row id, the tier token,
    /// null `beforeValue`, and integer `afterValue` carrying `windowEndsAt`
    /// as epoch-milliseconds. An ordinary denial keeps `afterValue` null.
    /// Missing durable storage throws `underlyingEstateFailure`; an exhausted
    /// stamp generator throws `counterExhausted`; durable
    /// append failures also propagate to the caller.
    public func recordSensitivityGrantDenialsSuppressed(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        windowEndsAt: Date,
        now: Date
    ) async throws {
        _ = try estate(for: handle)
        try await appendSensitivityAuditEntry(
            verb: .sensitivityGrantDenied,
            rowID: UUID(),
            fieldPath: tier.auditToken,
            before: .null,
            after: .integer(EpochMillis.from(windowEndsAt)),
            handle: handle,
            now: now
        )
    }
}
