// GeniusLocusKit+recordSensitivityReadUnderGrant.swift
//
// The read-under-grant audit writer. It shares GeniusLocusKit+appendSensitivityAuditEntry.swift's
// append helper (`appendSensitivityAuditEntry`) and the tier token (`auditToken`,
// AdjectiveSensitivity+auditToken.swift).

import Foundation
import LocusKit

extension GeniusLocusKit {

    /// Record that a specific drawer was read ONLY because a live
    /// sensitivity grant admitted it past the default ceiling. `rowID` is
    /// the DRAWER's own id here (not a grant id) — a read-under-grant
    /// entry is genuinely about a specific row, unlike the lifecycle writers
    /// in the GeniusLocusKit+recordSensitivityGrant*.swift files. A closed or unknown handle throws
    /// `estateNotOpen` first. A `drawerID` that is not a hyphenated UUID
    /// (8-4-4-4-12 hex, either case) throws `malformedDrawerID` and appends
    /// nothing. Then missing durable storage throws `underlyingEstateFailure`,
    /// an exhausted stamp generator throws `counterExhausted`, and append
    /// failures propagate.
    ///
    /// - Parameter drawerID: the drawer's id, as a string (matching every
    ///   other ARIA-boundary row-id representation — MCP tool args and
    ///   results carry drawer ids as strings, not `UUID`, so the caller
    ///   passes the string it already has rather than re-parsing it).
    public func recordSensitivityReadUnderGrant(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        drawerID: String,
        now: Date
    ) async throws {
        _ = try estate(for: handle)
        guard let rowUUID = UUID(uuidString: drawerID) else {
            throw GeniusLocusKitError.malformedDrawerID(drawerID: drawerID)
        }
        try await appendSensitivityAuditEntry(
            verb: .sensitivityReadUnderGrant,
            rowID: rowUUID,
            fieldPath: tier.auditToken,
            before: .null,
            after: .null,
            handle: handle,
            now: now
        )
    }
}
